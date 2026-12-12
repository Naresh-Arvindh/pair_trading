use reqwest::blocking::Client;
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(2);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(7);
static HTTP_CLIENT: OnceLock<Client> = OnceLock::new();

fn client() -> Result<&'static Client, String> {
    if let Some(client) = HTTP_CLIENT.get() {
        return Ok(client);
    }
    let built = Client::builder()
        .user_agent("PairEngine/0.2 (+https://github.com/)")
        .connect_timeout(CONNECT_TIMEOUT)
        .timeout(REQUEST_TIMEOUT)
        .build()
        .map_err(|e| format!("HTTP client setup failed: {e}"))?;
    let _ = HTTP_CLIENT.set(built);
    HTTP_CLIENT
        .get()
        .ok_or_else(|| "HTTP client initialization failed".to_string())
}

#[derive(Debug)]
pub struct PairInputs {
    pub closes_a: Vec<f64>,
    pub closes_b: Vec<f64>,
    pub latest_timestamp: i64,
    pub headlines: Vec<String>,
    pub market_data_ms: u128,
    pub news_fetch_ms: u128,
    pub news_errors: Vec<String>,
}

/// Fetch prices and headlines concurrently. Individual ticker/feed requests
/// also run concurrently and share the process-wide connection pool.
pub fn fetch_pair_inputs(
    a: &str,
    name_a: &str,
    b: &str,
    name_b: &str,
) -> Result<PairInputs, String> {
    let price_a = a.to_owned();
    let price_b = b.to_owned();
    let news_ticker_a = a.to_owned();
    let news_ticker_b = b.to_owned();
    let title_a = name_a.to_owned();
    let title_b = name_b.to_owned();
    let prices = std::thread::spawn(move || {
        let started = Instant::now();
        let result = fetch_aligned_closes(&price_a, &price_b);
        (result, started.elapsed().as_millis())
    });
    let news = std::thread::spawn(move || {
        let started = Instant::now();
        let result = fetch_headlines(&title_a, &news_ticker_a, &title_b, &news_ticker_b);
        (result, started.elapsed().as_millis())
    });

    let (price_result, market_data_ms) = prices
        .join()
        .map_err(|_| "market-data worker panicked".to_string())?;
    let (news_result, news_fetch_ms) = news
        .join()
        .map_err(|_| "news worker panicked".to_string())?;
    let (closes_a, closes_b, latest_timestamp) = price_result?;
    let (headlines, news_errors) = news_result;
    Ok(PairInputs {
        closes_a,
        closes_b,
        latest_timestamp,
        headlines,
        market_data_ms,
        news_fetch_ms,
        news_errors,
    })
}

fn fetch_aligned_closes(a: &str, b: &str) -> Result<(Vec<f64>, Vec<f64>, i64), String> {
    let ca = a.to_owned();
    let cb = b.to_owned();
    let ha = std::thread::spawn(move || fetch_ticker(&ca));
    let hb = std::thread::spawn(move || fetch_ticker(&cb));
    let map_a = ha
        .join()
        .map_err(|_| format!("price worker panicked for {a}"))??;
    let map_b = hb
        .join()
        .map_err(|_| format!("price worker panicked for {b}"))??;
    let mut x = Vec::new();
    let mut y = Vec::new();
    let mut newest = None;
    for (timestamp, price) in &map_a {
        if let Some(other) = map_b.get(timestamp) {
            x.push(*price);
            y.push(*other);
            newest = Some(*timestamp);
        }
    }
    if x.len() < 20 {
        return Err(format!(
            "only {} overlapping valid 5-minute bars for {a}/{b}; at least 20 required",
            x.len()
        ));
    }
    let start = x.len().saturating_sub(60);
    let timestamp = newest.ok_or_else(|| "no aligned market timestamps".to_string())?;
    Ok((x[start..].to_vec(), y[start..].to_vec(), timestamp))
}

fn fetch_ticker(ticker: &str) -> Result<BTreeMap<i64, f64>, String> {
    let url =
        format!("https://query1.finance.yahoo.com/v8/finance/chart/{ticker}?interval=5m&range=5d");
    let response = client()?
        .get(url)
        .send()
        .map_err(|e| format!("Yahoo request failed for {ticker}: {e}"))?
        .error_for_status()
        .map_err(|e| format!("Yahoo response error for {ticker}: {e}"))?;
    let json: Value = response
        .json()
        .map_err(|e| format!("invalid Yahoo JSON for {ticker}: {e}"))?;
    if !json["chart"]["error"].is_null() {
        return Err(format!(
            "Yahoo chart error for {ticker}: {}",
            json["chart"]["error"]
        ));
    }
    let result = json["chart"]["result"]
        .as_array()
        .and_then(|x| x.first())
        .ok_or_else(|| format!("Yahoo response has no chart result for {ticker}"))?;
    let timestamps = result["timestamp"]
        .as_array()
        .ok_or_else(|| format!("Yahoo response has no timestamps for {ticker}"))?;
    let closes = result["indicators"]["quote"]
        .as_array()
        .and_then(|x| x.first())
        .and_then(|x| x["close"].as_array())
        .ok_or_else(|| format!("Yahoo response has no closes for {ticker}"))?;
    let mut prices = BTreeMap::new();
    for (timestamp, price) in timestamps.iter().zip(closes) {
        if let (Some(t), Some(p)) = (timestamp.as_i64(), price.as_f64()) {
            if p.is_finite() && p > 0.0 {
                prices.insert(t, p);
            }
        }
    }
    if prices.is_empty() {
        return Err(format!("Yahoo returned no valid closes for {ticker}"));
    }
    Ok(prices)
}

/// Fetch split/dividend-adjusted daily closes for reproducible historical
/// research. The caller should align two returned maps by date before replay.
pub fn fetch_daily_adjusted_closes(ticker: &str) -> Result<BTreeMap<i64, f64>, String> {
    let url = format!(
        "https://query1.finance.yahoo.com/v8/finance/chart/{ticker}?interval=1d&range=2y&events=div%2Csplits"
    );
    let response = client()?
        .get(url)
        .send()
        .map_err(|e| format!("Yahoo request failed for {ticker}: {e}"))?
        .error_for_status()
        .map_err(|e| format!("Yahoo response error for {ticker}: {e}"))?;
    let json: Value = response
        .json()
        .map_err(|e| format!("invalid Yahoo JSON for {ticker}: {e}"))?;
    if !json["chart"]["error"].is_null() {
        return Err(format!(
            "Yahoo chart error for {ticker}: {}",
            json["chart"]["error"]
        ));
    }
    let result = json["chart"]["result"]
        .as_array()
        .and_then(|x| x.first())
        .ok_or_else(|| format!("Yahoo returned no chart result for {ticker}"))?;
    let timestamps = result["timestamp"]
        .as_array()
        .ok_or_else(|| format!("Yahoo returned no timestamps for {ticker}"))?;
    let adjusted = result["indicators"]["adjclose"]
        .as_array()
        .and_then(|x| x.first())
        .and_then(|x| x["adjclose"].as_array());
    let closes = result["indicators"]["quote"]
        .as_array()
        .and_then(|x| x.first())
        .and_then(|x| x["close"].as_array())
        .ok_or_else(|| format!("Yahoo returned no closes for {ticker}"))?;
    let values = adjusted.unwrap_or(closes);
    let mut prices = BTreeMap::new();
    for (t, p) in timestamps.iter().zip(values) {
        if let (Some(t), Some(p)) = (t.as_i64(), p.as_f64()) {
            if p.is_finite() && p > 0.0 {
                prices.insert(t, p);
            }
        }
    }
    if prices.len() < 30 {
        return Err(format!(
            "Yahoo returned only {} adjusted daily closes for {ticker}",
            prices.len()
        ));
    }
    Ok(prices)
}

fn fetch_headlines(
    name_a: &str,
    ticker_a: &str,
    name_b: &str,
    ticker_b: &str,
) -> (Vec<String>, Vec<String>) {
    let mut handles = Vec::new();
    for (name, ticker) in [
        (name_a.to_owned(), ticker_a.to_owned()),
        (name_b.to_owned(), ticker_b.to_owned()),
    ] {
        handles.push(std::thread::spawn(move || fetch_news(&name, &ticker)));
    }
    let mut headlines = Vec::new();
    let mut errors = Vec::new();
    for handle in handles {
        match handle.join() {
            Ok(Ok(mut found)) => headlines.append(&mut found),
            Ok(Err(e)) => errors.push(e),
            Err(_) => errors.push("news feed worker panicked".into()),
        }
    }
    headlines.sort();
    headlines.dedup();
    (headlines, errors)
}

fn fetch_news(name: &str, ticker: &str) -> Result<Vec<String>, String> {
    let query = format!("{name} stock");
    let url = format!(
        "https://news.google.com/rss/search?q={}&hl=en-US&gl=US&ceid=US:en",
        encode(&query)
    );
    let xml = client()?
        .get(url)
        .send()
        .map_err(|e| format!("news request failed for {ticker}: {e}"))?
        .error_for_status()
        .map_err(|e| format!("news response error for {ticker}: {e}"))?
        .text()
        .map_err(|e| format!("could not read news for {ticker}: {e}"))?;
    Ok(parse_rss_titles(&xml, 4)
        .into_iter()
        .map(|title| format!("[{ticker}] {title}"))
        .collect())
}

fn parse_rss_titles(xml: &str, limit: usize) -> Vec<String> {
    let mut titles = Vec::new();
    let mut rest = xml;
    while titles.len() < limit {
        let Some(start) = rest.find("<item>") else {
            break;
        };
        rest = &rest[start..];
        let Some(item_end) = rest.find("</item>") else {
            break;
        };
        let item = &rest[..item_end];
        let Some(title_start) = item.find("<title>") else {
            rest = &rest[item_end + 7..];
            continue;
        };
        let content_start = title_start + 7;
        let Some(title_end) = item[content_start..].find("</title>") else {
            rest = &rest[item_end + 7..];
            continue;
        };
        let title = item[content_start..content_start + title_end]
            .trim()
            .trim_start_matches("<![CDATA[")
            .trim_end_matches("]]>");
        let title = decode_xml(title);
        if title.chars().count() >= 15 && !title.contains("Google News") {
            titles.push(title);
        }
        rest = &rest[item_end + 7..];
    }
    titles
}

fn decode_xml(value: &str) -> String {
    value
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
}

fn encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

pub fn timestamp_age_seconds(timestamp: i64) -> Option<u64> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs() as i64;
    Some(now.saturating_sub(timestamp).max(0) as u64)
}
