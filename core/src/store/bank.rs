use anyhow::Result;
use include_dir::{include_dir, Dir};
use std::collections::HashMap;
use crate::model::{Question, LanguageInfo};
use crate::store::loader;

/// Bundled question files, compiled into the binary.
static QUESTIONS_DIR: Dir = include_dir!("$CARGO_MANIFEST_DIR/questions");

/// The loaded question bank.
#[derive(Debug)]
pub struct QuestionBank {
    pub languages: HashMap<String, LanguageInfo>,
    pub questions: Vec<Question>,
}

impl QuestionBank {
    /// Load questions from the bundled directory (and optionally user dir).
    pub fn load(user_dir: Option<&std::path::Path>) -> Result<Self> {
        let mut languages = HashMap::new();
        let mut questions = Vec::new();
        let mut seen_ids = std::collections::HashSet::new();

        // Load from bundled directory
        loader::load_from_include_dir(&QUESTIONS_DIR, &mut languages, &mut questions, &mut seen_ids)?;

        // Load from user directory if it exists
        if let Some(dir) = user_dir {
            if dir.exists() {
                loader::load_from_fs_dir(dir, &mut languages, &mut questions, &mut seen_ids)?;
            }
        }

        if questions.is_empty() {
            anyhow::bail!("No valid questions found! Check your questions/ directory.");
        }

        Ok(Self { languages, questions })
    }

    /// Get questions filtered by language and optionally topic/difficulty.
    pub fn filter(
        &self,
        language: &str,
        topic: Option<&str>,
        difficulty: Option<u8>,
    ) -> Vec<&Question> {
        self.questions
            .iter()
            .filter(|q| {
                q.language == language
                    && topic.map_or(true, |t| q.topic == t)
                    && difficulty.map_or(true, |d| q.difficulty <= d)
            })
            .collect()
    }

    /// Get all topics for a given language.
    pub fn topics_for(&self, language: &str) -> Vec<String> {
        let mut topics: Vec<String> = self.questions
            .iter()
            .filter(|q| q.language == language)
            .map(|q| q.topic.clone())
            .collect::<std::collections::HashSet<_>>()
            .into_iter()
            .collect();

        // Sort by language's topic_order if available
        if let Some(lang_info) = self.languages.get(language) {
            topics.sort_by_key(|t| {
                lang_info.topic_order.iter().position(|o| o == t).unwrap_or(usize::MAX)
            });
        } else {
            topics.sort();
        }
        topics
    }

    /// Get all language IDs that have questions.
    pub fn available_languages(&self) -> Vec<String> {
        let mut langs: Vec<String> = self.questions
            .iter()
            .map(|q| q.language.clone())
            .collect::<std::collections::HashSet<_>>()
            .into_iter()
            .collect();
        langs.sort();
        langs
    }

    /// Get display name for a language.
    pub fn language_display_name(&self, lang_id: &str) -> String {
        self.languages
            .get(lang_id)
            .map(|l| format!("{} {}", l.icon, l.name))
            .unwrap_or_else(|| lang_id.to_string())
    }
}
