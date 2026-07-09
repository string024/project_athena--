use serde::Deserialize;

/// The kind of challenge — determines which input widget is used.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChallengeType {
    Mcq,
    FillBlank,
    CodeCompletion,
    Output,
    BugSpot,
    Ordering,
}

/// Flexible answer representation — MCQ uses index, text types use string,
/// bug_spot/ordering use arrays.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum Answer {
    Index(usize),
    Text(String),
    Lines(Vec<usize>),
}

/// A single question entry, deserialized from TOML.
#[derive(Debug, Clone, Deserialize)]
pub struct Question {
    pub id: String,
    pub language: String,
    pub topic: String,
    pub difficulty: u8,
    #[serde(rename = "type")]
    pub challenge_type: ChallengeType,
    pub question: String,
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub options: Vec<String>,
    pub answer: Answer,
    #[serde(default)]
    pub accepted_answers: Vec<String>,
    #[serde(default = "default_true")]
    pub case_sensitive: bool,
    #[serde(default)]
    pub accepted_aliases: Vec<String>,
    #[serde(default)]
    pub hint: String,
    #[serde(default)]
    pub explanation: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub cross_lang_id: String,
}

fn default_true() -> bool {
    true
}

/// The user's submission for a question.
#[derive(Debug, Clone)]
pub enum Submission {
    /// MCQ: selected option index (0-3)
    SelectedIndex(usize),
    /// Fill in the blank / Output predictor: typed text
    TypedText(String),
    /// Code completion: typed multi-line code
    TypedCode(String),
    /// Bug spotter: marked line numbers
    MarkedLines(Vec<usize>),
    /// Code ordering: submitted line order (indices)
    LineOrder(Vec<usize>),
}

/// Result of evaluating an answer.
#[derive(Debug, Clone)]
pub struct AnswerResult {
    pub correct: bool,
    pub canonical_answer: String,
    pub explanation: String,
    pub xp_earned: i32,
    /// For ordering questions: the user's submitted code lines in their order
    pub ordering_user_lines: Option<Vec<String>>,
    /// For ordering questions: the correct code lines in proper order
    pub ordering_correct_lines: Option<Vec<String>>,
}

/// Wrapper for deserializing a TOML file containing `[[questions]]`.
#[derive(Debug, Deserialize)]
pub struct QuestionFile {
    #[serde(default)]
    pub schema_version: Option<u32>,
    pub questions: Vec<Question>,
}
