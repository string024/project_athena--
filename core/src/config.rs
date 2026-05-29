use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub ui: UiConfig,
    #[serde(default)]
    pub session: SessionConfig,
    #[serde(default)]
    pub input: InputConfig,
    #[serde(default)]
    pub questions: QuestionConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiConfig {
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_true")]
    pub show_timer: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionConfig {
    #[serde(default = "default_session_length")]
    pub default_length: usize,
    #[serde(default = "default_auto_advance")]
    pub auto_advance_delay_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputConfig {
    #[serde(default = "default_up")]
    pub up: String,
    #[serde(default = "default_down")]
    pub down: String,
    #[serde(default = "default_select")]
    pub select: String,
    #[serde(default = "default_mark")]
    pub mark: String,
    #[serde(default = "default_hint")]
    pub hint: String,
    #[serde(default = "default_flag")]
    pub flag: String,
    #[serde(default = "default_quit")]
    pub quit: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestionConfig {
    #[serde(default)]
    pub user_questions_dir: Option<String>,
}

fn default_theme() -> String { "native_theme".to_string() }
fn default_true() -> bool { true }
fn default_session_length() -> usize { 10 }
fn default_auto_advance() -> u64 { 1500 }
fn default_up() -> String { "k".to_string() }
fn default_down() -> String { "j".to_string() }
fn default_select() -> String { "enter".to_string() }
fn default_mark() -> String { "space".to_string() }
fn default_hint() -> String { "h".to_string() }
fn default_flag() -> String { "f".to_string() }
fn default_quit() -> String { "q".to_string() }

impl Default for UiConfig {
    fn default() -> Self { Self { theme: default_theme(), show_timer: true } }
}

impl Default for SessionConfig {
    fn default() -> Self { Self { default_length: 10, auto_advance_delay_ms: 1500 } }
}

impl Default for InputConfig {
    fn default() -> Self {
        Self {
            up: "k".into(), down: "j".into(), select: "enter".into(),
            mark: "space".into(), hint: "h".into(), flag: "f".into(), quit: "q".into(),
        }
    }
}

impl Default for QuestionConfig {
    fn default() -> Self { Self { user_questions_dir: None } }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            ui: UiConfig::default(),
            session: SessionConfig::default(),
            input: InputConfig::default(),
            questions: QuestionConfig::default(),
        }
    }
}

/// Returns the path to `~/.athena/`.
pub fn athena_dir() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".athena")
}

impl AppConfig {
    pub fn load() -> Result<Self> {
        let config_path = athena_dir().join("config.toml");
        if config_path.exists() {
            let content = std::fs::read_to_string(&config_path)?;
            Ok(toml::from_str(&content)?)
        } else {
            Ok(Self::default())
        }
    }

    pub fn save(&self) -> Result<()> {
        let dir = athena_dir();
        if !dir.exists() {
            std::fs::create_dir_all(&dir)?;
        }
        let config_path = dir.join("config.toml");
        let content = toml::to_string_pretty(self)?;
        std::fs::write(config_path, content)?;
        Ok(())
    }
}
