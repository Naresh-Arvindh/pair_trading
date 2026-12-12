#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PairSignal {
    pub latest_ratio: f64,
    pub mean: f64,
    #[allow(dead_code)]
    pub std_dev: f64,
    pub z_score: f64,
    pub action: String,
    pub hedge_ratio: f64,
    pub half_life_bars: f64,
}

pub fn analyze_pair(prices_a: &[f64], prices_b: &[f64], window: usize) -> Result<PairSignal, String> {
    if prices_a.is_empty() {
        return Err("prices_a cannot be empty".to_string());
    }
    if prices_b.is_empty() {
        return Err("prices_b cannot be empty".to_string());
    }
    if prices_a.len() != prices_b.len() {
        return Err(format!(
            "prices_a and prices_b must have the same length (got {} vs {})",
            prices_a.len(),
            prices_b.len()
        ));
    }
    if window == 0 {
        return Err("window must be greater than 0".to_string());
    }

    let len = prices_a.len();
    if len < window {
        return Err(format!(
            "Insufficient data length ({}) for requested window ({})",
            len, window
        ));
    }

    let actual_window = std::cmp::min(window, len);
    let start_idx = len - actual_window;

    let sub_a = &prices_a[start_idx..len];
    let sub_b = &prices_b[start_idx..len];

    let mean_a: f64 = sub_a.iter().sum::<f64>() / actual_window as f64;
    let mean_b: f64 = sub_b.iter().sum::<f64>() / actual_window as f64;

    let mut num = 0.0;
    let mut den = 0.0;
    for i in 0..actual_window {
        let da = sub_a[i] - mean_a;
        let db = sub_b[i] - mean_b;
        num += da * db;
        den += db * db;
    }

    let hedge_ratio = if den == 0.0 { 1.0 } else { num / den };

    let mut spreads = Vec::with_capacity(actual_window);
    for i in 0..actual_window {
        spreads.push(sub_a[i] - hedge_ratio * sub_b[i]);
    }

    let latest_ratio = if *sub_b.last().unwrap_or(&1.0) == 0.0 {
        0.0
    } else {
        sub_a.last().unwrap_or(&0.0) / sub_b.last().unwrap_or(&1.0)
    };

    let spread_sum: f64 = spreads.iter().sum();
    let spread_mean = spread_sum / actual_window as f64;

    let variance_sum: f64 = spreads.iter().map(|s| {
        let diff = s - spread_mean;
        diff * diff
    }).sum();

    let std_dev = if actual_window <= 1 {
        0.0
    } else {
        (variance_sum / actual_window as f64).sqrt()
    };

    let latest_spread = *spreads.last().unwrap_or(&0.0);
    let z_score = if std_dev == 0.0 {
        0.0
    } else {
        (latest_spread - spread_mean) / std_dev
    };

    let mut half_life_bars = 10.0;
    if actual_window > 3 {
        let mut sum_s_lag_sq = 0.0;
        let mut sum_s_lag_d_s = 0.0;
        for i in 1..actual_window {
            let s_lag = spreads[i - 1] - spread_mean;
            let d_s = spreads[i] - spreads[i - 1];
            sum_s_lag_sq += s_lag * s_lag;
            sum_s_lag_d_s += s_lag * d_s;
        }
        if sum_s_lag_sq > 0.0 {
            let lambda = sum_s_lag_d_s / sum_s_lag_sq;
            if lambda < 0.0 {
                half_life_bars = -(2.0_f64.ln()) / lambda;
                if half_life_bars.is_nan() || half_life_bars.is_infinite() || half_life_bars <= 0.0 {
                    half_life_bars = 10.0;
                }
            }
        }
    }

    let action = if z_score < -2.0 {
        "LONG_A_SHORT_B".to_string()
    } else if z_score > 2.0 {
        "SHORT_A_LONG_B".to_string()
    } else {
        "HOLD".to_string()
    };

    Ok(PairSignal {
        latest_ratio,
        mean: spread_mean,
        std_dev,
        z_score,
        action,
        hedge_ratio,
        half_life_bars,
    })
}


