use serde::Deserialize;

/// Language metadata from `_meta.toml`.
#[derive(Debug, Clone, Deserialize)]
pub struct LanguageMeta {
    #[serde(default)]
    pub schema_version: Option<u32>,
    pub language: LanguageInfo,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LanguageInfo {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub topic_order: Vec<String>,
}
