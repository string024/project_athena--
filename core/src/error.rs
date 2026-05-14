use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Crossterm error: {0}")]
    Crossterm(String),
    #[error("JSON serialization error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Question bank loading error: {0}")]
    QuestionBank(String),
    #[error("Profile corrupted: {0}")]
    ProfileCorrupted(String),
    #[error("Unknown error: {0}")]
    Unknown(#[from] anyhow::Error),
}
