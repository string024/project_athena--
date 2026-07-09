use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use super::topic::TopicProgress;
use super::badge::Badge;

/// Per-language progress.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LanguageProgress {
    pub level: u32,
    pub xp: u64,
    #[serde(default)]
    pub topics: HashMap<String, TopicProgress>,
}

/// Full player profile — serialized to `~/.athena/profile.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerProfile {
    #[serde(default = "default_schema")]
    pub schema_version: u32,
    pub total_xp: u64,
    pub streak_days: u32,
    #[serde(default)]
    pub last_played: String,
    #[serde(default)]
    pub badges: Vec<Badge>,
    #[serde(default)]
    pub languages: HashMap<String, LanguageProgress>,
    #[serde(default, alias = "total_questions_answered", alias = "total_attempts")]
    pub total_submissions: u64,
    #[serde(default)]
    pub total_correct: u64,
    #[serde(skip)]
    pub is_corrupted: bool,
}

fn default_schema() -> u32 { 1 }

impl Default for PlayerProfile {
    fn default() -> Self {
        Self {
            schema_version: 1,
            total_xp: 0,
            streak_days: 0,
            last_played: String::new(),
            badges: Vec::new(),
            languages: HashMap::new(),
            total_submissions: 0,
            total_correct: 0,
            is_corrupted: false,
        }
    }
}

impl PlayerProfile {
    pub fn migrate(&mut self) {
        for lang_prog in self.languages.values_mut() {
            for topic in lang_prog.topics.values_mut() {
                if topic.solved.is_empty() {
                    for id in &topic.seen {
                        if !topic.wrong.contains(id) {
                            topic.solved.push(id.clone());
                        }
                    }
                }
                if topic.attempts.is_empty() {
                    for id in &topic.seen {
                        topic.attempts.insert(id.clone(), 1);
                    }
                }
            }
        }
    }

    pub fn language_level(&self, lang: &str) -> u32 {
        self.languages.get(lang).map_or(0, |l| l.level)
    }

    pub fn language_xp(&self, lang: &str) -> u64 {
        self.languages.get(lang).map_or(0, |l| l.xp)
    }

    pub fn topic_skill(&self, lang: &str, topic: &str) -> f64 {
        self.languages
            .get(lang)
            .and_then(|l| l.topics.get(topic))
            .map_or(50.0, |t| t.skill)
    }

    pub fn ensure_language(&mut self, lang: &str) {
        self.languages
            .entry(lang.to_string())
            .or_default();
    }

    pub fn ensure_topic(&mut self, lang: &str, topic: &str) {
        self.ensure_language(lang);
        self.languages
            .get_mut(lang)
            .unwrap()
            .topics
            .entry(topic.to_string())
            .or_default();
    }
}
