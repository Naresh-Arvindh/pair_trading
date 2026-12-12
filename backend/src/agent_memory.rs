use crate::risk_engine::RiskVerdict;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use std::sync::Mutex;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DecisionTrace {
    pub timestamp: String,
    pub pair: String,
    pub z_score: f64,
    pub steps_executed: usize,
    pub verdict: RiskVerdict,
    pub skipped_duplicate: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct AgentState {
    #[serde(default)]
    pub last_pair: String,
    #[serde(default)]
    pub last_z_score: Option<f64>,
    #[serde(default)]
    pub last_verdict: Option<RiskVerdict>,
    #[serde(default)]
    pub seen_headlines: Vec<String>,
    #[serde(default)]
    pub trace_history: Vec<DecisionTrace>,
}

const STATE_FILE: &str = "agent_state.json";
static STATE_LOCK: Mutex<()> = Mutex::new(());

pub fn load_agent_state() -> AgentState {
    let Ok(_guard) = STATE_LOCK.lock() else {
        return AgentState::default();
    };
    if !Path::new(STATE_FILE).exists() {
        return AgentState::default();
    }
    fs::read_to_string(STATE_FILE)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn save_agent_state(state: &AgentState) {
    let Ok(_guard) = STATE_LOCK.lock() else {
        return;
    };
    let Ok(json) = serde_json::to_vec_pretty(state) else {
        return;
    };
    let temporary = format!("{STATE_FILE}.tmp");
    if fs::write(&temporary, json).is_ok() {
        let _ = fs::rename(temporary, STATE_FILE);
    }
}

pub fn timestamp() -> String {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        .to_string()
}
