use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DecisionTrace {
    pub timestamp: String,
    pub pair: String,
    pub z_score: f64,
    pub steps_executed: usize,
    pub verdict: crate::slm_veto::RiskVerdict,
    pub skipped_duplicate: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct AgentState {
    #[serde(default)]
    pub last_pair: String,
    pub last_z_score: Option<f64>,
    #[serde(default)]
    pub last_verdict: Option<crate::slm_veto::RiskVerdict>,
    #[serde(default)]
    pub seen_headlines: Vec<String>,
    #[serde(default)]
    pub trace_history: Vec<DecisionTrace>,
}

const STATE_FILE: &str = "agent_state.json";

pub fn load_agent_state() -> AgentState {
    if Path::new(STATE_FILE).exists() {
        if let Ok(content) = fs::read_to_string(STATE_FILE) {
            if let Ok(state) = serde_json::from_str(&content) {
                return state;
            }
        }
    }
    AgentState::default()
}

pub fn save_agent_state(state: &AgentState) {
    if let Ok(json) = serde_json::to_string_pretty(state) {
        let _ = fs::write(STATE_FILE, json);
    }
}
