use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Badge {
    Rustacean,
    OnFire,
    Committed,
    BugHunter,
    Polyglot,
    SpeedDemon,
    Survivor,
    Scribe,
}

impl Badge {
    pub fn display_name(&self) -> &'static str {
        match self {
            Badge::Rustacean => "🦀 Rustacean",
            Badge::OnFire => "🔥 On Fire",
            Badge::Committed => "📅 Committed",
            Badge::BugHunter => "🐛 Bug Hunter",
            Badge::Polyglot => "🌐 Polyglot",
            Badge::SpeedDemon => "⚡ Speed Demon",
            Badge::Survivor => "💀 Survivor",
            Badge::Scribe => "✍️  Scribe",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            Badge::Rustacean => "Reach level 10 in Rust",
            Badge::OnFire => "20-question streak without a wrong answer",
            Badge::Committed => "7-day daily streak",
            Badge::BugHunter => "Correctly spot 50 bugs",
            Badge::Polyglot => "Reach level 5 in all 4 languages",
            Badge::SpeedDemon => "Answer 10 questions in under 5 seconds each",
            Badge::Survivor => "Finish Survival with all 3 lives",
            Badge::Scribe => "Submit 100 correct Code Completion answers",
        }
    }
}
