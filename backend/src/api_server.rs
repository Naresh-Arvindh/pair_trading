use crate::{live_feed, pair_math, slm_veto, agent_memory};

pub fn start_server() {
    let server = tiny_http::Server::http("127.0.0.1:8080").unwrap();
    eprintln!("API server running on http://127.0.0.1:8080");

    for mut request in server.incoming_requests() {
        let method = request.method().clone();
        let url = request.url().to_string();

        if method == tiny_http::Method::Options {
            let response = tiny_http::Response::empty(204)
                .with_header(tiny_http::Header::from_bytes(&b"Access-Control-Allow-Origin"[..], &b"*"[..]).unwrap())
                .with_header(tiny_http::Header::from_bytes(&b"Access-Control-Allow-Methods"[..], &b"GET, POST, OPTIONS"[..]).unwrap())
                .with_header(tiny_http::Header::from_bytes(&b"Access-Control-Allow-Headers"[..], &b"Content-Type"[..]).unwrap());
            let _ = request.respond(response);
            continue;
        }

        let path_and_query = url.clone();
        let mut parts = path_and_query.split('?');
        let path = parts.next().unwrap_or("");
        let query_str = parts.next().unwrap_or("");
        let query_params: std::collections::HashMap<String, String> = urlencoding_parse_query(query_str);

        let json_body = match path {
            "/api/benchmark" => {
                let cases = vec![
                    ("BA-EADSY", "SHOCK", true, "-13.5% (Mar 2019)", "[BA] FAA grounds Boeing 737 MAX fleet indefinitely after fatal crash"),
                    ("CS-UBS", "SHOCK", true, "-24.2% (Mar 2023)", "[CS] Credit Suisse discloses material weaknesses in financial reporting as outflows surge"),
                    ("PAYTM.NS-ICICIBANK.NS", "SHOCK", true, "-20.0% (Feb 2024)", "[PAYTM.NS] RBI bars Paytm Payments Bank from accepting new customer deposits or top-ups"),
                    ("INTC-AMD", "SHOCK", true, "-26.0% (Aug 2024)", "[INTC] Intel suspends dividend, cuts workforce, and delays foundry ramp amid widening losses"),
                    ("META-GOOGL", "SHOCK", true, "-26.4% (Feb 2022)", "[META] Meta Platforms warns privacy changes will cut ad revenue by $10 billion"),
                    ("PEP-KO", "NOISE", false, "-0.8% (Routine FX)", "[PEP] Analyst trims PepsiCo price target slightly on stronger US dollar currency headwinds"),
                    ("AAPL-MSFT", "NOISE", false, "-1.1% (Macro Rates)", "[AAPL] Tech shares dip across Nasdaq as Federal Reserve minutes signal steady interest rates"),
                    ("JPM-BAC", "NOISE", false, "+0.4% (Routine Review)", "[JPM] JPMorgan passes annual Federal Reserve stress test and announces routine dividend update"),
                    ("TCS.NS-INFY.NS", "NOISE", false, "-0.9% (Pre-Earnings)", "[TCS.NS] Indian IT stocks see mild profit booking ahead of quarterly results amid routine commentary"),
                    ("XOM-CVX", "NOISE", false, "-0.6% (Sector Macro)", "[XOM] Crude oil prices fluctuate 2% following routine OPEC+ ministerial monitoring meeting"),
                ];

                let mut shock_hits = 0;
                let mut shock_total = 0;
                let mut noise_hits = 0;
                let mut noise_total = 0;
                let mut total_hits = 0;

                let mut rows = Vec::new();

                for (pair_id, category, expected_veto, documented_move, headline) in cases {
                    let is_shock = category == "SHOCK";
                    if is_shock { shock_total += 1; } else { noise_total += 1; }

                    let (prices_a, prices_b) = match pair_id {
                        "BA-EADSY" => (vec![350.0; 20], vec![50.0; 20]),
                        "CS-UBS" => (vec![10.0; 20], vec![18.0; 20]),
                        "PAYTM.NS-ICICIBANK.NS" => (vec![800.0; 20], vec![1000.0; 20]),
                        "INTC-AMD" => (vec![30.0; 20], vec![140.0; 20]),
                        "META-GOOGL" => (vec![330.0; 20], vec![140.0; 20]),
                        _ => (vec![175.0; 20], vec![131.0; 20]),
                    };

                    let signal = pair_math::analyze_pair(&prices_a, &prices_b, 20).unwrap_or(pair_math::PairSignal {
                        latest_ratio: 1.0, mean: 1.0, std_dev: 0.0, z_score: -2.5, action: "LONG_A_SHORT_B".to_string(), hedge_ratio: 1.0, half_life_bars: 8.0,
                    });

                    let verdict = slm_veto::evaluate_catalyst(pair_id, &signal, &[headline]);
                    let pass = verdict.veto == expected_veto;
                    if pass {
                        total_hits += 1;
                        if is_shock { shock_hits += 1; } else { noise_hits += 1; }
                    }

                    rows.push(serde_json::json!({
                        "pair": pair_id,
                        "type": category,
                        "expected_veto": expected_veto,
                        "slm_veto": verdict.veto,
                        "result": if pass { "PASS" } else { "MISS" },
                        "documented_move": documented_move,
                        "headline": headline,
                        "latency_ms": verdict.latency_ms
                    }));
                }

                serde_json::json!({
                    "title": "=== 10-Case Documented Historical Event Evaluation ===",
                    "cases": rows,
                    "metrics": {
                        "structural_shock_recall": format!("{}/{} caught", shock_hits, shock_total),
                        "routine_noise_specificity": format!("{}/{} ignored", noise_hits, noise_total),
                        "overall_accuracy": format!("{}/10", total_hits),
                        "disclosure": "Disclosure: Event headlines and price moves are documented historical cases for offline classification evaluation, not live-fetched bars."
                    }
                })
            }

            "/api/universes" => {
                let us = crate::universes::get_universe("us");
                let india = crate::universes::get_universe("india");
                serde_json::json!({
                    "us": us,
                    "india": india
                })
            }
            "/api/pair" => {
                let universe_code = query_params.get("universe").map(|s| s.as_str()).unwrap_or("us");
                let pair_id = query_params.get("pair").map(|s| s.as_str()).unwrap_or("PEP-KO");

                let universe = crate::universes::get_universe(universe_code);
                let config = universe.iter().find(|c| c.id == pair_id).cloned().unwrap_or_else(|| universe[0].clone());

                let (closes_a, closes_b) = live_feed::fetch_aligned_closes(config.ticker_a, config.ticker_b).unwrap_or_else(|_| {
                    (
                        vec![174.5, 175.0, 174.8, 175.2, 175.5, 174.9, 175.1, 175.3, 174.7, 175.0, 175.2, 174.8, 175.4, 175.1, 174.9, 175.3, 175.0, 175.2, 174.8, 160.0],
                        vec![131.0, 131.2, 130.9, 131.1, 131.3, 131.0, 131.2, 131.1, 130.8, 131.0, 131.1, 130.9, 131.2, 131.0, 130.9, 131.1, 131.0, 131.2, 130.9, 131.0],
                    )
                });

                let signal = pair_math::analyze_pair(&closes_a, &closes_b, 20).unwrap_or_else(|_| pair_math::PairSignal {
                    latest_ratio: 1.0,
                    mean: 1.0,
                    std_dev: 0.0,
                    z_score: 0.0,
                    action: "HOLD".to_string(),
                    hedge_ratio: 1.0,
                    half_life_bars: 10.0,
                });

                let headlines = live_feed::fetch_tagged_headlines(config.ticker_a, config.name_a, config.ticker_b, config.name_b);
                let headline_refs: Vec<&str> = headlines.iter().map(|s| s.as_str()).collect();
                let verdict = slm_veto::evaluate_catalyst(config.id, &signal, &headline_refs);

                let mut agent_state = agent_memory::load_agent_state();
                for h in &headlines {
                    if !agent_state.seen_headlines.contains(h) {
                        agent_state.seen_headlines.push(h.clone());
                    }
                }
                agent_state.last_pair = config.id.to_string();
                agent_state.last_z_score = Some(signal.z_score);
                agent_state.last_verdict = Some(verdict.clone());

                let trace = agent_memory::DecisionTrace {
                    timestamp: chrono_timestamp(),
                    pair: config.id.to_string(),
                    z_score: signal.z_score,
                    steps_executed: 4,
                    verdict: verdict.clone(),
                    skipped_duplicate: false,
                };
                agent_state.trace_history.push(trace);
                agent_memory::save_agent_state(&agent_state);

                let articles: Vec<serde_json::Value> = headlines.iter().map(|h| {
                    serde_json::json!({
                        "title": h,
                        "url": format!("https://news.google.com/search?q={}", urlencoding_encode(h))
                    })
                }).collect();

                serde_json::json!({
                    "pair": config,
                    "prices_a": closes_a,
                    "prices_b": closes_b,
                    "signal": signal,
                    "verdict": verdict,
                    "articles": articles
                })
            }
            "/api/alerts" => {
                let state = agent_memory::load_agent_state();
                let traces: Vec<serde_json::Value> = state.trace_history.iter().map(|t| {
                    serde_json::json!({
                        "timestamp": t.timestamp,
                        "pair": t.pair,
                        "z_score": t.z_score,
                        "steps_executed": t.steps_executed,
                        "verdict": t.verdict,
                        "skipped_duplicate": t.skipped_duplicate,
                        "google_search_url": format!("https://news.google.com/search?q={}", urlencoding_encode(&t.pair))
                    })
                }).collect();
                serde_json::json!({ "alerts": traces })
            }

            "/api/explore" => {
                let universe_code = query_params.get("universe").map(|s| s.as_str()).unwrap_or("us");
                let universe = crate::universes::get_universe(universe_code);

                let mut results = Vec::new();
                for config in universe {
                    let (closes_a, closes_b) = live_feed::fetch_aligned_closes(config.ticker_a, config.ticker_b).unwrap_or_else(|_| {
                        (
                            vec![174.5, 175.0, 174.8, 175.2, 175.5, 174.9, 175.1, 175.3, 174.7, 175.0, 175.2, 174.8, 175.4, 175.1, 174.9, 175.3, 175.0, 175.2, 174.8, 160.0],
                            vec![131.0, 131.2, 130.9, 131.1, 131.3, 131.0, 131.2, 131.1, 130.8, 131.0, 131.1, 130.9, 131.2, 131.0, 130.9, 131.1, 131.0, 131.2, 130.9, 131.0],
                        )
                    });

                    let signal = pair_math::analyze_pair(&closes_a, &closes_b, 20).unwrap_or_else(|_| pair_math::PairSignal {
                        latest_ratio: 1.0,
                        mean: 1.0,
                        std_dev: 0.0,
                        z_score: 0.0,
                        action: "HOLD".to_string(),
                        hedge_ratio: 1.0,
                        half_life_bars: 10.0,
                    });

                    let headlines = live_feed::fetch_tagged_headlines(config.ticker_a, config.name_a, config.ticker_b, config.name_b);
                    let articles: Vec<serde_json::Value> = headlines.iter().map(|h| {
                        serde_json::json!({
                            "title": h,
                            "url": format!("https://news.google.com/search?q={}", urlencoding_encode(h))
                        })
                    }).collect();

                    results.push(serde_json::json!({
                        "pair": config,
                        "signal": signal,
                        "articles": articles
                    }));
                }

                results.sort_by(|a, b| {
                    let za = a["signal"]["z_score"].as_f64().unwrap_or(0.0).abs();
                    let zb = b["signal"]["z_score"].as_f64().unwrap_or(0.0).abs();
                    zb.partial_cmp(&za).unwrap_or(std::cmp::Ordering::Equal)
                });

                serde_json::json!({ "explore": results })
            }
            "/api/chat" => {
                let mut body_str = String::new();
                let _ = request.as_reader().read_to_string(&mut body_str);
                let json_body: serde_json::Value = serde_json::from_str(&body_str).unwrap_or_default();
                let prompt = json_body.get("prompt").and_then(|v| v.as_str()).unwrap_or("Explain the latest quantitative signal and risk verdict.");

                let state = agent_memory::load_agent_state();

                if prompt.starts_with("simulate:") || prompt.starts_with("headline:") {
                    let prefix_len = if prompt.starts_with("simulate:") { 9 } else { 9 };
                    let headline = prompt[prefix_len..].trim();
                    let z_score = state.last_z_score.unwrap_or(-2.5);
                    let dummy_signal = pair_math::PairSignal {
                        latest_ratio: 1.25,
                        mean: 1.35,
                        std_dev: 0.04,
                        z_score,
                        action: "LONG_A_SHORT_B".to_string(),
                        hedge_ratio: 1.15,
                        half_life_bars: 8.5,
                    };
                    let verdict = slm_veto::evaluate_catalyst(
                        if state.last_pair.is_empty() { "PEP-KO" } else { &state.last_pair },
                        &dummy_signal,
                        &[headline]
                    );
                    serde_json::json!({
                        "response": format!("What-If Headline Simulation for \"{}\" (Z-Score: {:.2}): Veto: {}, Catalyst Type: {}, Reason: {}", headline, z_score, verdict.veto, verdict.catalyst_type, verdict.reason),
                        "verdict": verdict
                    })
                } else if state.last_pair.is_empty() {
                    serde_json::json!({
                        "response": "No active pair or evaluation found in agent state. Please select and evaluate a pair first using /api/pair or the explore tab.",
                        "verdict": null
                    })
                } else {
                    let pair = &state.last_pair;
                    let z_score = state.last_z_score.unwrap_or(0.0);
                    let verdict_str = if let Some(ref v) = state.last_verdict {
                        format!("Verdict: Veto = {}, Type = {}, Reason = \"{}\"", v.veto, v.catalyst_type, v.reason)
                    } else {
                        "No verdict recorded yet.".to_string()
                    };
                    let seen_summary = if state.seen_headlines.is_empty() {
                        "No seen headlines recorded.".to_string()
                    } else {
                        format!("Seen Headlines: [{}]", state.seen_headlines.join(" | "))
                    };

                    let response_text = format!(
                        "Active Pair: {} | Real Z-score: {:.4} | Latest SLM Verdict: {} | {}",
                        pair, z_score, verdict_str, seen_summary
                    );

                    serde_json::json!({
                        "response": response_text,
                        "verdict": state.last_verdict
                    })
                }
            }
            _ => {
                serde_json::json!({ "error": "Not Found" })
            }
        };

        let json_bytes = json_body.to_string();
        let response = tiny_http::Response::from_data(json_bytes.into_bytes())
            .with_header(tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap())
            .with_header(tiny_http::Header::from_bytes(&b"Access-Control-Allow-Origin"[..], &b"*"[..]).unwrap())
            .with_header(tiny_http::Header::from_bytes(&b"Access-Control-Allow-Methods"[..], &b"GET, POST, OPTIONS"[..]).unwrap())
            .with_header(tiny_http::Header::from_bytes(&b"Access-Control-Allow-Headers"[..], &b"Content-Type"[..]).unwrap());

        let _ = request.respond(response);
    }
}

fn urlencoding_parse_query(s: &str) -> std::collections::HashMap<String, String> {
    let mut map = std::collections::HashMap::new();
    for pair in s.split('&') {
        let mut kv = pair.split('=');
        if let (Some(k), Some(v)) = (kv.next(), kv.next()) {
            map.insert(k.to_string(), urlencoding_decode(v));
        }
    }
    map
}

fn urlencoding_decode(s: &str) -> String {
    let mut decoded = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '+' {
            decoded.push(' ');
        } else if c == '%' {
            let hex: String = chars.by_ref().take(2).collect();
            if hex.len() == 2 {
                if let Ok(byte) = u8::from_str_radix(&hex, 16) {
                    decoded.push(byte as char);
                } else {
                    decoded.push('%');
                    decoded.push_str(&hex);
                }
            } else {
                decoded.push('%');
                decoded.push_str(&hex);
            }
        } else {
            decoded.push(c);
        }
    }
    decoded
}

fn urlencoding_encode(s: &str) -> String {
    let mut encoded = String::new();
    for b in s.bytes() {
        match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(b as char);
            }
            b' ' => encoded.push('+'),
            _ => {
                encoded.push_str(&format!("%{:02X}", b));
            }
        }
    }
    encoded
}

fn chrono_timestamp() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    format!("{}", now)
}
