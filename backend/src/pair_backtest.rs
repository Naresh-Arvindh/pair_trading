use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct BacktestMetrics {
    pub bars: usize,
    pub out_of_sample_bars: usize,
    pub trades: usize,
    pub win_rate: Option<f64>,
    pub cumulative_return_pct: f64,
    pub annualized_sharpe: Option<f64>,
    pub max_drawdown_pct: f64,
    pub transaction_cost_bps_per_leg: f64,
    pub lookback: usize,
    pub status: String,
}

/// Causal rolling spread replay: at each bar, fit beta and spread statistics
/// only on earlier observations, then apply the resulting position to the
/// next close-to-close return. Returns are research metrics, not accuracy.
pub fn evaluate(
    a: &[f64],
    b: &[f64],
    lookback: usize,
    cost_bps_per_leg: f64,
) -> Result<BacktestMetrics, String> {
    if a.len() != b.len() || a.len() < lookback.saturating_add(3) || lookback < 10 {
        return Err("equal price arrays with at least lookback + 3 observations are required (lookback >= 10)".into());
    }
    if !a.iter().chain(b).all(|x| x.is_finite() && *x > 0.0)
        || !cost_bps_per_leg.is_finite()
        || cost_bps_per_leg < 0.0
    {
        return Err(
            "prices must be finite and positive; cost must be finite and non-negative".into(),
        );
    }
    let mut position = 0_i8;
    let mut entry_equity = 0.0;
    let mut trade_returns = Vec::new();
    let mut daily = Vec::new();
    let mut equity = 1.0;
    let mut peak = 1.0_f64;
    let mut max_dd = 0.0_f64;
    let mut bars = 0;
    let mut prev_pos = 0_i8;
    for i in lookback..a.len() {
        let hist_a = &a[i - lookback..i];
        let hist_b = &b[i - lookback..i];
        let ma = hist_a.iter().sum::<f64>() / lookback as f64;
        let mb = hist_b.iter().sum::<f64>() / lookback as f64;
        let cov = (0..lookback)
            .map(|k| (hist_a[k] - ma) * (hist_b[k] - mb))
            .sum::<f64>();
        let var = (0..lookback).map(|k| (hist_b[k] - mb).powi(2)).sum::<f64>();
        if var <= f64::EPSILON {
            continue;
        }
        let beta = cov / var;
        if !beta.is_finite() || beta <= 0.0 {
            continue;
        }
        let spreads: Vec<f64> = (0..lookback)
            .map(|k| hist_a[k] - beta * hist_b[k])
            .collect();
        let mean = spreads.iter().sum::<f64>() / lookback as f64;
        let sd = (spreads.iter().map(|s| (s - mean).powi(2)).sum::<f64>() / lookback as f64).sqrt();
        if sd <= f64::EPSILON {
            continue;
        }
        let z = (a[i - 1] - beta * b[i - 1] - mean) / sd;
        let next_pos = if position == 0 {
            if z <= -2.0 {
                1
            } else if z >= 2.0 {
                -1
            } else {
                0
            }
        } else if z.abs() <= 0.5 {
            0
        } else {
            position
        };
        // Position selected using close i-1, P&L on close i versus i-1.
        let ret_a = a[i] / a[i - 1] - 1.0;
        let ret_b = b[i] / b[i - 1] - 1.0;
        let gross = next_pos as f64 * (a[i - 1] * ret_a - beta * b[i - 1] * ret_b)
            / (a[i - 1] + beta.abs() * b[i - 1]);
        let turnover = (next_pos - prev_pos).unsigned_abs() as f64;
        let net = gross - turnover * cost_bps_per_leg * 2.0 / 10_000.0;
        daily.push(net);
        equity *= 1.0 + net;
        peak = peak.max(equity);
        max_dd = max_dd.max((peak - equity) / peak);
        bars += 1;
        if position == 0 && next_pos != 0 {
            entry_equity = equity;
        }
        if position != 0 && next_pos == 0 {
            trade_returns.push(equity / entry_equity - 1.0);
        }
        position = next_pos;
        prev_pos = next_pos;
    }
    if position != 0 && entry_equity > 0.0 {
        trade_returns.push(equity / entry_equity - 1.0);
    }
    let mean = if daily.is_empty() {
        0.0
    } else {
        daily.iter().sum::<f64>() / daily.len() as f64
    };
    let sd = if daily.len() < 2 {
        0.0
    } else {
        (daily.iter().map(|r| (r - mean).powi(2)).sum::<f64>() / (daily.len() - 1) as f64).sqrt()
    };
    Ok(BacktestMetrics {
        bars,
        out_of_sample_bars: bars,
        trades: trade_returns.len(),
        win_rate: if trade_returns.is_empty() {
            None
        } else {
            Some(
                trade_returns.iter().filter(|r| **r > 0.0).count() as f64
                    / trade_returns.len() as f64,
            )
        },
        cumulative_return_pct: (equity - 1.0) * 100.0,
        annualized_sharpe: if sd > 0.0 {
            Some(mean / sd * 252.0_f64.sqrt())
        } else {
            None
        },
        max_drawdown_pct: max_dd * 100.0,
        transaction_cost_bps_per_leg: cost_bps_per_leg,
        lookback,
        status: if trade_returns.is_empty() {
            "NO_COMPLETED_TRADES"
        } else {
            "RESEARCH_ONLY"
        }
        .into(),
    })
}
