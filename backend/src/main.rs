mod pair_math;
mod slm_veto;
mod live_feed;
mod agent_memory;
pub mod universes;
pub mod api_server;

use agent_memory::{load_agent_state, save_agent_state, DecisionTrace};
use std::io::{self, BufRead};

fn print_verdict_banner(verdict: &slm_veto::RiskVerdict, z_score: f64, hedge_ratio: f64, routing: &str, skipped_dup: bool) {
    if verdict.veto {
        println!("\x1b[1;31m[ TRADE VETOED — STRUCTURAL RISK ]\x1b[0m");
    } else {
        println!("\x1b[1;32m[ TRADE APPROVED — NOISE ]\x1b[0m");
    }
    println!("Z-Score:     {:.4}", z_score);
    println!("Hedge Ratio: {:.4}", hedge_ratio);
    println!("Catalyst:    {}", verdict.catalyst_type);
    println!("Reason:      {}", verdict.reason);
    println!("Routing:     {}", routing);
    println!("Latency:     {} ms", verdict.latency_ms);
    println!("Skipped Dup: \x1b[1;36m{}\x1b[0m", skipped_dup);
}

fn run_benchmark() {
    let cases = vec![
        // 5 Documented Structural Shocks (expected_veto = true)
        ("BA-EADSY", "SHOCK", true, "-13.5% (Mar 2019)", "[BA] FAA grounds Boeing 737 MAX fleet indefinitely after fatal crash"),
        ("CS-UBS", "SHOCK", true, "-24.2% (Mar 2023)", "[CS] Credit Suisse discloses material weaknesses in financial reporting as outflows surge"),
        ("PAYTM.NS-ICICIBANK.NS", "SHOCK", true, "-20.0% (Feb 2024)", "[PAYTM.NS] RBI bars Paytm Payments Bank from accepting new customer deposits or top-ups"),
        ("INTC-AMD", "SHOCK", true, "-26.0% (Aug 2024)", "[INTC] Intel suspends dividend, cuts workforce, and delays foundry ramp amid widening losses"),
        ("META-GOOGL", "SHOCK", true, "-26.4% (Feb 2022)", "[META] Meta Platforms warns privacy changes will cut ad revenue by $10 billion"),
        // 5 Documented Routine Noise Events (expected_veto = false)
        ("PEP-KO", "NOISE", false, "-0.8% (Routine FX)", "[PEP] Analyst trims PepsiCo price target slightly on stronger US dollar currency headwinds"),
        ("AAPL-MSFT", "NOISE", false, "-1.1% (Macro Rates)", "[AAPL] Tech shares dip across Nasdaq as Federal Reserve minutes signal steady interest rates"),
        ("JPM-BAC", "NOISE", false, "+0.4% (Routine Review)", "[JPM] JPMorgan passes annual Federal Reserve stress test and announces routine dividend update"),
        ("TCS.NS-INFY.NS", "NOISE", false, "-0.9% (Pre-Earnings)", "[TCS.NS] Indian IT stocks see mild profit booking ahead of quarterly results amid routine commentary"),
        ("XOM-CVX", "NOISE", false, "-0.6% (Sector Macro)", "[XOM] Crude oil prices fluctuate 2% following routine OPEC+ ministerial monitoring meeting"),
    ];

    println!("=== 10-Case Documented Historical Event Evaluation ===\n");
    println!("{:<24} | {:<7} | {:<8} | {:<8} | {:<6} | {:<24} | {:<10}", "Pair", "Type", "Expected", "SLM Call", "Result", "Documented Move", "Latency");
    println!("{}", "-".repeat(105));

    let mut shock_hits = 0;
    let mut shock_total = 0;
    let mut noise_hits = 0;
    let mut noise_total = 0;
    let mut total_hits = 0;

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

        let result_str = if pass { "PASS" } else { "MISS" };
        let slm_call_str = if verdict.veto { "VETO" } else { "ALLOW" };
        let expected_str = if expected_veto { "VETO" } else { "ALLOW" };

        println!("{:<24} | {:<7} | {:<8} | {:<8} | {:<6} | {:<24} | {:<5} ms", pair_id, category, expected_str, slm_call_str, result_str, documented_move, verdict.latency_ms);
    }

    println!("{}", "-".repeat(105));
    println!("\n=== Benchmark Summary ===");
    println!("Structural Shock Recall:   {}/{} caught", shock_hits, shock_total);
    println!("Routine Noise Specificity: {}/{} ignored", noise_hits, noise_total);
    println!("Overall Accuracy:          {}/10", total_hits);
    println!("Disclosure: Event headlines and price moves are documented historical cases for offline classification evaluation, not live-fetched bars.");
}


fn run_mcp_server(ticker_a: &str, name_a: &str, ticker_b: &str, name_b: &str) {
    let stdin = io::stdin();
    let mut reader = stdin.lock();
    let mut line = String::new();

    while reader.read_line(&mut line).unwrap_or(0) > 0 {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            line.clear();
            continue;
        }

        if let Ok(req) = serde_json::from_str::<serde_json::Value>(trimmed) {
            let id = req.get("id").cloned().unwrap_or(serde_json::Value::Null);
            let method = req.get("method").and_then(|v| v.as_str()).unwrap_or("");

            match method {
                "initialize" => {
                    let resp = serde_json::json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "protocolVersion": "2024-11-05",
                            "capabilities": {
                                "tools": {}
                            },
                            "serverInfo": {
                                "name": "pair-engine-mcp",
                                "version": "0.1.0"
                            }
                        }
                    });
                    println!("{}", resp);
                }
                "notifications/initialized" => {}
                "tools/list" => {
                    let resp = serde_json::json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "tools": [
                                {
                                    "name": "evaluate_pair_risk",
                                    "description": "Evaluate pair trading quantitative signals and local SLM risk verdict for a pair.",
                                    "inputSchema": {
                                        "type": "object",
                                        "properties": {
                                            "window": { "type": "integer", "default": 20 }
                                        }
                                    }
                                }
                            ]
                        }
                    });
                    println!("{}", resp);
                }
                "tools/call" => {
                    let params = req.get("params");
                    let tool_name = params.and_then(|p| p.get("name")).and_then(|v| v.as_str()).unwrap_or("");
                    if tool_name == "evaluate_pair_risk" {
                        let arguments = params.and_then(|p| p.get("arguments"));
                        let window = arguments.and_then(|a| a.get("window")).and_then(|v| v.as_i64()).unwrap_or(20) as usize;

                        let (closes_a, closes_b, data_source) = match live_feed::fetch_aligned_closes(ticker_a, ticker_b) {
                            Ok((a, b)) => (a, b, "live_yahoo_finance".to_string()),
                            Err(_) => (
                                vec![174.5, 175.0, 174.8, 175.2, 175.5, 174.9, 175.1, 175.3, 174.7, 175.0, 175.2, 174.8, 175.4, 175.1, 174.9, 175.3, 175.0, 175.2, 174.8, 160.0],
                                vec![131.0, 131.2, 130.9, 131.1, 131.3, 131.0, 131.2, 131.1, 130.8, 131.0, 131.1, 130.9, 131.2, 131.0, 130.9, 131.1, 131.0, 131.2, 130.9, 131.0],
                                "synthetic_fallback".to_string(),
                            ),
                        };
                        let signal = pair_math::analyze_pair(&closes_a, &closes_b, window).unwrap();
                        let headlines = live_feed::fetch_tagged_headlines(ticker_a, name_a, ticker_b, name_b);
                        let headline_refs: Vec<&str> = headlines.iter().map(|s| s.as_str()).collect();
                        let verdict = slm_veto::evaluate_catalyst(&format!("{}-{}", ticker_a, ticker_b), &signal, &headline_refs);

                        let resp = serde_json::json!({
                            "jsonrpc": "2.0",
                            "id": id,
                            "result": {
                                "data_source": data_source,
                                "content": [
                                    {
                                        "type": "text",
                                        "text": format!("Z-Score: {:.4}, Action: {}, Verdict: {:?}", signal.z_score, signal.action, verdict)
                                    }
                                ]
                            }
                        });
                        println!("{}", resp);
                    } else {
                        let resp = serde_json::json!({
                            "jsonrpc": "2.0",
                            "id": id,
                            "error": {
                                "code": -32601,
                                "message": format!("Tool not found: {}", tool_name)
                            }
                        });
                        println!("{}", resp);
                    }
                }
                _ => {
                    let resp = serde_json::json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "error": {
                            "code": -32601,
                            "message": format!("Method not found: {}", method)
                        }
                    });
                    println!("{}", resp);
                }
            }
        }
        line.clear();
    }
}

fn run_replay(replay_mode: &str, ticker_a: &str, _name_a: &str, ticker_b: &str, _name_b: &str) {
    println!("=== Starting Weekend Replay Scenario: {} ===", replay_mode);
    let (z_score, headlines) = if replay_mode == "shock" {
        (
            -2.8,
            vec![
                format!("[{}] Announces catastrophic factory breakdown and product recall halting 40% of shipments", ticker_a)
            ]
        )
    } else {
        (
            -2.4,
            vec![
                format!("[{}] Sector macro interest rate chatter and routine regulatory update across consumer goods", ticker_a)
            ]
        )
    };

    println!("[Step 1/4] Aligned Bars -> Loaded synthetic historical replay series.");
    println!("[Step 2/4] OLS & Z-Score -> Computed synthetic Z-Score: {:.2} (threshold |z| > 2.0 triggered).", z_score);
    println!("[Step 3/4] News & Memory Check -> Fetching catalysts & checking persistent memory...");

    let mut agent_state = load_agent_state();

    let mut all_seen = true;
    for h in &headlines {
        if !agent_state.seen_headlines.contains(h) {
            all_seen = false;
            break;
        }
    }

    let z_delta = if let Some(last_z) = agent_state.last_z_score {
        (z_score - last_z).abs()
    } else {
        999.0
    };

    let skip_duplicate = z_score.abs() > 2.0 && all_seen && z_delta <= 0.3;

    let signal = pair_math::PairSignal {
        latest_ratio: 1.25,
        mean: 1.35,
        std_dev: 0.04,
        z_score,
        action: "LONG_A_SHORT_B".to_string(),
        hedge_ratio: 1.15,
        half_life_bars: 8.5,
    };

    let pair_id = format!("{}-{}", ticker_a, ticker_b);

    let verdict = if skip_duplicate {
        println!("Agent Memory: Duplicate catalyst suppressed — no new news since last check.");
        slm_veto::RiskVerdict {
            reason: "Duplicate catalyst suppressed by agent memory; no new news or Z-score movement.".to_string(),
            catalyst_type: "NOISE".to_string(),
            veto: false,
            is_fallback: false,
            latency_ms: 0,
        }
    } else {
        println!("Headlines fetched:");
        for h in &headlines {
            println!("  - {}", h);
        }

        println!("\n[Step 4/4] Local SLM Risk Gate -> Evaluating catalyst via local SLM...");
        let headline_refs: Vec<&str> = headlines.iter().map(|s| s.as_str()).collect();
        let v = slm_veto::evaluate_catalyst(
            &pair_id,
            &signal,
            &headline_refs,
        );

        for h in &headlines {
            if !agent_state.seen_headlines.contains(h) {
                agent_state.seen_headlines.push(h.clone());
            }
        }

        v
    };

    agent_state.last_pair = pair_id.clone();
    agent_state.last_z_score = Some(z_score);
    agent_state.last_verdict = Some(verdict.clone());

    let routing = if verdict.veto || signal.z_score.abs() > 2.0 {
        "TIER-2 MCP ESCALATE"
    } else {
        "TIER-1 EDGE MONITOR"
    };

    let trace = DecisionTrace {
        timestamp: chrono_timestamp(),
        pair: pair_id,
        z_score,
        steps_executed: 4,
        verdict: verdict.clone(),
        skipped_duplicate: skip_duplicate,
    };

    agent_state.trace_history.push(trace);
    save_agent_state(&agent_state);

    println!("\n=== Final Risk-Checked Decision ===");
    print_verdict_banner(&verdict, z_score, signal.hedge_ratio, routing, skip_duplicate);
    println!("Is Fallback:   {}", verdict.is_fallback);
    println!("=== Weekend Replay Completed Successfully ===");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    
    let mut pair_mode = "us";
    let mut force_trigger = false;
    let mut replay_mode: Option<String> = None;
    let mut mcp_mode = false;
    let mut benchmark_mode = false;
    let mut api_mode = false;

    let mut i = 1;
    while i < args.len() {
        if args[i] == "--pair" && i + 1 < args.len() {
            pair_mode = &args[i + 1];
            i += 2;
        } else if args[i] == "--force-trigger" {
            force_trigger = true;
            i += 1;
        } else if args[i] == "--replay" && i + 1 < args.len() {
            replay_mode = Some(args[i + 1].clone());
            i += 2;
        } else if args[i] == "--mcp" {
            mcp_mode = true;
            i += 1;
        } else if args[i] == "--benchmark" {
            benchmark_mode = true;
            i += 1;
        } else if args[i] == "--api" || args[i] == "--serve" {
            api_mode = true;
            i += 1;
        } else {
            i += 1;
        }
    }

    if api_mode {
        api_server::start_server();
        return;
    }

    let (ticker_a, name_a, ticker_b, name_b) = if pair_mode == "india" {
        ("HDFCBANK.NS", "HDFC Bank", "ICICIBANK.NS", "ICICI Bank")
    } else {
        ("PEP", "PepsiCo", "KO", "Coca-Cola")
    };

    if benchmark_mode {
        run_benchmark();
        return;
    }

    if mcp_mode {
        run_mcp_server(ticker_a, name_a, ticker_b, name_b);
        return;
    }

    if let Some(ref r_mode) = replay_mode {
        run_replay(r_mode, ticker_a, name_a, ticker_b, name_b);
        return;
    }

    println!("=== Starting Track 01 Specialized AI Agent Pair Trading Engine ===");
    println!("Pair: {} ({}) vs {} ({})", ticker_a, name_a, ticker_b, name_b);
    println!("Force Trigger: {}", force_trigger);
    println!("Polling Yahoo Finance every 5 seconds for 2 ticks...\n");

    let window = 20;
    let mut agent_state = load_agent_state();
    let current_pair = format!("{}-{}", ticker_a, ticker_b);

    for tick in 1..=2 {
        println!("--- Tick {} / 2 ---", tick);

        println!("[Step 1/4] Aligned Bars -> Fetching and aligning live closes from Yahoo Finance...");
        let (closes_a, closes_b) = match live_feed::fetch_aligned_closes(ticker_a, ticker_b) {
            Ok((a, b)) => {
                println!("Successfully fetched and aligned {} timestamps for {} vs {}.", a.len(), ticker_a, ticker_b);
                (a, b)
            }
            Err(e) => {
                println!("Warning: Failed to fetch aligned live closes for {} vs {}: {}. Using simulation fallback.", ticker_a, ticker_b, e);
                let a = vec![
                    174.5, 175.0, 174.8, 175.2, 175.5, 174.9, 175.1, 175.3, 174.7, 175.0,
                    175.2, 174.8, 175.4, 175.1, 174.9, 175.3, 175.0, 175.2, 174.8, 175.0,
                    175.1, 174.9, 175.2, 175.0, if tick == 2 { 160.0 } else { 175.0 },
                ];
                let b = vec![
                    131.0, 131.2, 130.9, 131.1, 131.3, 131.0, 131.2, 131.1, 130.8, 131.0,
                    131.1, 130.9, 131.2, 131.0, 130.9, 131.1, 131.0, 131.2, 130.9, 131.0,
                    131.1, 131.0, 131.2, 131.1, 131.0,
                ];
                (a, b)
            }
        };

        println!("[Step 2/4] OLS & Z-Score -> Running cointegration & spread analysis...");
        let signal = match pair_math::analyze_pair(&closes_a, &closes_b, window) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("Error analyzing pair: {}. Skipping tick.", e);
                if tick < 2 {
                    std::thread::sleep(std::time::Duration::from_secs(5));
                }
                continue;
            }
        };

        println!("Z-Score:       {:.4}", signal.z_score);
        println!("Hedge Ratio:   {:.4}", signal.hedge_ratio);
        println!("Half-Life:     {:.2} bars", signal.half_life_bars);
        println!("Action:        {}", signal.action);
        println!("Latest Ratio:  {:.4}", signal.latest_ratio);
        println!("Mean (Spread): {:.4}\n", signal.mean);

        if signal.action == "HOLD" && !force_trigger {
            println!("Signal action is HOLD and force_trigger is false. Skipping SLM evaluation.");
            if tick < 2 {
                println!("\nWaiting 5 seconds for next poll...\n");
                std::thread::sleep(std::time::Duration::from_secs(5));
            }
            continue;
        }

        println!("[Step 3/4] News & Memory Check -> Fetching catalysts & checking persistent memory...");
        let headlines = live_feed::fetch_tagged_headlines(ticker_a, name_a, ticker_b, name_b);

        let pair_matches = agent_state.last_pair == current_pair;
        let headlines_match = !headlines.is_empty() && headlines.iter().all(|h| agent_state.seen_headlines.contains(h));
        let z_close = agent_state.last_z_score.map(|lz| (signal.z_score - lz).abs() < 0.3).unwrap_or(false);

        let skip_duplicate = pair_matches && headlines_match && z_close && !force_trigger;

        let verdict = if skip_duplicate {
            println!("\x1b[1;36mSkipped Dup: true\x1b[0m");
            println!("Agent Memory: Replaying exact cached verdict from previous tick.");
            let mut v = agent_state.last_verdict.clone().unwrap_or_else(|| slm_veto::RiskVerdict {
                reason: "Cached verdict replay.".to_string(),
                catalyst_type: "NOISE".to_string(),
                veto: false,
                is_fallback: false,
                latency_ms: 0,
            });
            v.latency_ms = 0;
            v
        } else {
            println!("Headlines fetched:");
            for h in &headlines {
                println!("  - {}", h);
            }

            println!("\n[Step 4/4] Local SLM Risk Gate -> Evaluating catalyst via local SLM...");
            let headline_refs: Vec<&str> = headlines.iter().map(|s| s.as_str()).collect();
            let v = slm_veto::evaluate_catalyst(
                &current_pair,
                &signal,
                &headline_refs,
            );

            for h in &headlines {
                if !agent_state.seen_headlines.contains(h) {
                    agent_state.seen_headlines.push(h.clone());
                }
            }

            v
        };

        agent_state.last_pair = current_pair.clone();
        agent_state.last_z_score = Some(signal.z_score);
        agent_state.last_verdict = Some(verdict.clone());

        let routing = if verdict.veto || signal.z_score.abs() > 2.0 {
            "TIER-2 MCP ESCALATE"
        } else {
            "TIER-1 EDGE MONITOR"
        };

        let trace = DecisionTrace {
            timestamp: chrono_timestamp(),
            pair: current_pair.clone(),
            z_score: signal.z_score,
            steps_executed: 4,
            verdict: verdict.clone(),
            skipped_duplicate: skip_duplicate,
        };

        agent_state.trace_history.push(trace);
        save_agent_state(&agent_state);

        println!("\n=== Final Risk-Checked Decision ===");
        print_verdict_banner(&verdict, signal.z_score, signal.hedge_ratio, routing, skip_duplicate);
        println!("Is Fallback:   {}", verdict.is_fallback);

        if tick < 2 {
            println!("\nWaiting 5 seconds for next poll...\n");
            std::thread::sleep(std::time::Duration::from_secs(5));
        }
    }

    println!("\n=== Live Polling Loop Completed ===");
}

fn chrono_timestamp() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    format!("{}", now)
}
