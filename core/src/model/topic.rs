use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Per-topic player skill tracking.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopicProgress {
    pub skill: f64,
    #[serde(default)]
    pub seen: Vec<String>,
    #[serde(default)]
    pub wrong: Vec<String>,
    #[serde(default)]
    pub flagged: Vec<String>,
    #[serde(default)]
    pub solved: Vec<String>,
    #[serde(default)]
    pub attempts: HashMap<String, u32>,
}

impl Default for TopicProgress {
    fn default() -> Self {
        Self {
            skill: 50.0,
            seen: Vec::new(),
            wrong: Vec::new(),
            flagged: Vec::new(),
            solved: Vec::new(),
            attempts: HashMap::new(),
        }
    }
}
