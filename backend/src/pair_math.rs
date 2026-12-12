//! OLS hedge ratio and spread statistics. These calculations are not a
//! cointegration test and do not establish that a pair is mean reverting.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PairSignal {
    pub latest_ratio: f64,
    pub mean: f64,
    pub std_dev: f64,
    pub z_score: f64,
    pub action: String,
    pub hedge_ratio: f64,
    pub half_life_bars: f64,
}

pub fn analyze_pair(a: &[f64], b: &[f64], window: usize) -> Result<PairSignal, String> {
    if window < 4 {
        return Err("window must contain at least 4 bars".into());
    }
    if a.len() != b.len() {
        return Err("price series must have equal lengths".into());
    }
    if a.len() < window {
        return Err(format!("need {window} bars, received {}", a.len()));
    }
    let a = &a[a.len() - window..];
    let b = &b[b.len() - window..];
    if a.iter().chain(b).any(|x| !x.is_finite() || *x <= 0.0) {
        return Err("prices must be finite and greater than zero".into());
    }

    let mean_a = mean(a);
    let mean_b = mean(b);
    let covariance: f64 = a
        .iter()
        .zip(b)
        .map(|(x, y)| (x - mean_a) * (y - mean_b))
        .sum();
    let variance_b: f64 = b.iter().map(|y| (y - mean_b).powi(2)).sum();
    if variance_b <= f64::EPSILON {
        return Err("second price series has no variance".into());
    }
    let hedge = covariance / variance_b;
    if !hedge.is_finite() || hedge <= 0.0 {
        return Err("estimated hedge ratio is not positive and finite".into());
    }
    let spread: Vec<f64> = a.iter().zip(b).map(|(x, y)| x - hedge * y).collect();

    // Use only earlier bars to set the current observation's reference mean
    // and scale, avoiding the latest bar partially normalizing itself.
    let baseline = &spread[..spread.len() - 1];
    let spread_mean = mean(baseline);
    let variance = baseline
        .iter()
        .map(|x| (x - spread_mean).powi(2))
        .sum::<f64>()
        / baseline.len() as f64;
    let std_dev = variance.sqrt();
    if !std_dev.is_finite() || std_dev <= f64::EPSILON {
        return Err("historical spread variance is too small for a stable z-score".into());
    }
    let z_score = (spread[spread.len() - 1] - spread_mean) / std_dev;
    // Zero means the mean-reversion coefficient did not support a finite
    // positive half-life estimate; do not replace that with a fabricated 10.
    let half_life = estimate_half_life(&spread, spread_mean)
        .map(|value| value.clamp(0.25, 10_000.0))
        .unwrap_or(0.0);
    let action = if z_score <= -2.0 {
        "LONG_A_SHORT_B"
    } else if z_score >= 2.0 {
        "SHORT_A_LONG_B"
    } else {
        "HOLD"
    };
    let latest_ratio = a[a.len() - 1] / b[b.len() - 1];
    Ok(PairSignal {
        latest_ratio,
        mean: spread_mean,
        std_dev,
        z_score,
        action: action.into(),
        hedge_ratio: hedge,
        half_life_bars: half_life,
    })
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

fn estimate_half_life(spread: &[f64], center: f64) -> Option<f64> {
    let mut xx = 0.0;
    let mut xy = 0.0;
    for pair in spread.windows(2) {
        let lag = pair[0] - center;
        xx += lag * lag;
        xy += lag * (pair[1] - pair[0]);
    }
    if xx <= f64::EPSILON {
        return None;
    }
    let lambda = xy / xx;
    if lambda >= 0.0 || !lambda.is_finite() {
        return None;
    }
    let half_life = -std::f64::consts::LN_2 / lambda;
    (half_life.is_finite() && half_life > 0.0).then_some(half_life)
}

#[cfg(test)]
mod tests {
    use super::analyze_pair;
    #[test]
    fn rejects_bad_prices_and_insufficient_data() {
        assert!(analyze_pair(&[1.0], &[1.0], 4).is_err());
        assert!(analyze_pair(&[1.0, 2.0, f64::NAN, 4.0], &[1.0, 2.0, 3.0, 4.0], 4).is_err());
    }
    #[test]
    fn computes_finite_signal_for_correlated_prices() {
        let a = [100.0, 101.0, 99.8, 102.0, 101.5, 103.0, 102.3, 104.0];
        let b = [50.0, 50.5, 49.9, 51.0, 50.8, 51.5, 51.2, 52.0];
        let result = analyze_pair(&a, &b, 8).unwrap();
        assert!(result.z_score.is_finite());
        assert!(result.hedge_ratio > 0.0);
    }
}
