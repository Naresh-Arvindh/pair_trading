//! Fast, dependency-free deterministic risk gate.
//!
//! The old local Qwen/Candle inference path loaded hundreds of megabytes and
//! could take minutes on CPU. This replacement makes no model downloads or
//! inference calls. Known material events veto; explicitly routine headlines
//! may clear; all uncertainty and missing news return REVIEW (which blocks a
//! new entry). The legacy `/api/slm-test` HTTP route now calls this deterministic
//! engine and labels its response accordingly.

use crate::pair_math::PairSignal;
use crate::risk_rules::{RuleDecision, classify_headline};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::time::Instant;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RiskVerdict {
    pub veto: bool,
    /// STRUCTURAL, NOISE, or REVIEW.
    pub catalyst_type: String,
    pub reason: String,
    #[serde(default)]
    pub is_fallback: bool,
    #[serde(default)]
    /// Measured deterministic risk-evaluation time, with sub-millisecond precision.
    pub latency_ms: f64,
    #[serde(default)]
    pub decision_status: String,
    /// RULE, DETERMINISTIC, or FALLBACK. SLM is retained for old saved data.
    #[serde(default)]
    pub decision_source: String,
    #[serde(default)]
    pub review_required: bool,
    #[serde(default)]
    pub matched_rule: Option<String>,
    /// Always None for the deterministic provider.
    #[serde(default)]
    pub raw_model_output: Option<String>,
}

pub fn evaluate_catalyst(pair_name: &str, _signal: &PairSignal, headlines: &[&str]) -> RiskVerdict {
    let started = Instant::now();
    if headlines.is_empty() {
        return review(
            "No relevant headline data was retrieved; missing news is not evidence of low risk.",
            started,
            Some("NO_NEWS_DATA"),
        );
    }

    // Evaluate each unique headline once. A high-confidence event always
    // takes precedence over routine stories and duplicate RSS entries.
    let mut seen = HashSet::new();
    let mut had_relevant = false;
    let mut had_review = false;
    let mut noise_rules = Vec::new();
    for headline in headlines {
        let key = headline.trim().to_lowercase();
        if key.is_empty() || !seen.insert(key) {
            continue;
        }
        match classify_headline(pair_name, headline) {
            Some(item) => match item.decision {
                RuleDecision::Structural => {
                    return verdict(
                        true,
                        "STRUCTURAL",
                        "VETO",
                        &item.reason,
                        "RULE",
                        false,
                        Some(item.rule_id),
                        started,
                    );
                }
                RuleDecision::Review => {
                    had_relevant = true;
                    had_review = true;
                    noise_rules.push(item);
                }
                RuleDecision::Noise => {
                    had_relevant = true;
                    noise_rules.push(item);
                }
                RuleDecision::NotRelevant => {}
            },
            None => {
                had_relevant = true;
                had_review = true;
            }
        }
    }
    if !had_relevant {
        return review(
            "Retrieved headlines could not be confirmed as relevant to either pair constituent.",
            started,
            Some("NO_RELEVANT_HEADLINES"),
        );
    }
    if had_review {
        if let Some(rule) = noise_rules
            .iter()
            .find(|item| item.decision == RuleDecision::Review)
        {
            return review(&rule.reason, started, Some(rule.rule_id));
        }
        return review(
            "At least one pair-related headline is ambiguous or lacks enough context; manual review is required.",
            started,
            Some("AMBIGUOUS_OR_UNCLASSIFIED_HEADLINE"),
        );
    }
    let reason = "All unique pair-related headlines matched explicit routine-news rules; no explicit structural event was identified.";
    let rule = noise_rules
        .first()
        .map(|r| r.rule_id)
        .unwrap_or("ROUTINE_NEWS");
    verdict(
        false,
        "NOISE",
        "CLEAR",
        reason,
        "RULE",
        false,
        Some(rule),
        started,
    )
}

fn review(reason: &str, started: Instant, rule: Option<&str>) -> RiskVerdict {
    verdict(
        true,
        "REVIEW",
        "REVIEW",
        reason,
        "DETERMINISTIC",
        true,
        rule,
        started,
    )
}

fn verdict(
    veto: bool,
    catalyst: &str,
    status: &str,
    reason: &str,
    source: &str,
    fallback: bool,
    rule: Option<&str>,
    started: Instant,
) -> RiskVerdict {
    RiskVerdict {
        veto,
        catalyst_type: catalyst.to_string(),
        reason: reason.to_string(),
        is_fallback: fallback,
        latency_ms: started.elapsed().as_secs_f64() * 1_000.0,
        decision_status: status.to_string(),
        decision_source: source.to_string(),
        review_required: status == "REVIEW",
        matched_rule: rule.map(str::to_string),
        raw_model_output: None,
    }
}

#[cfg(test)]
mod tests {
    use super::evaluate_catalyst;
    use crate::pair_math::PairSignal;

    fn signal() -> PairSignal {
        PairSignal {
            latest_ratio: 1.0,
            mean: 1.0,
            std_dev: 1.0,
            z_score: 0.0,
            action: "HOLD".to_string(),
            hedge_ratio: 1.0,
            half_life_bars: 10.0,
        }
    }

    #[test]
    fn missing_news_is_review() {
        assert_eq!(
            evaluate_catalyst("PEP-KO", &signal(), &[]).decision_status,
            "REVIEW"
        );
    }

    #[test]
    fn pep_largest_customer_and_guidance_is_not_cleared() {
        let h = "[PEP] PepsiCo unexpectedly withdraws its annual forecast after losing its largest customer.";
        let result = evaluate_catalyst("PEP-KO", &signal(), &[h]);
        assert!(result.veto && result.review_required);
        assert_eq!(result.decision_status, "REVIEW");
        assert_eq!(
            result.matched_rule.as_deref(),
            Some("GUIDANCE_WITHDRAWAL_REVIEW")
        );
    }

    #[test]
    fn explicit_routine_item_clears() {
        let result = evaluate_catalyst("PEP-KO", &signal(), &["[PEP] Analyst trims price target"]);
        assert_eq!(result.decision_status, "CLEAR");
        assert!(!result.veto);
    }
}
