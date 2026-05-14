use serde::{Deserialize, Serialize};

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
}

impl Default for TopicProgress {
    fn default() -> Self {
        Self {
            skill: 50.0,
            seen: Vec::new(),
            wrong: Vec::new(),
            flagged: Vec::new(),
        }
    }
}
