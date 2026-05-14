use anyhow::Result;
use std::path::PathBuf;
use crate::config::athena_dir;
use crate::model::PlayerProfile;

fn profile_path() -> PathBuf {
    athena_dir().join("profile.json")
}

pub fn load_profile() -> Result<PlayerProfile> {
    let path = profile_path();
    if path.exists() {
        let content = std::fs::read_to_string(&path)?;
        match serde_json::from_str::<PlayerProfile>(&content) {
            Ok(profile) => Ok(profile),
            Err(e) => {
                // Back up corrupted file
                let backup = athena_dir().join("profile.json.bak");
                eprintln!("Warning: Profile corrupted ({}), backing up to {:?}", e, backup);
                let _ = std::fs::copy(&path, &backup);
                Ok(PlayerProfile::default())
            }
        }
    } else {
        Ok(PlayerProfile::default())
    }
}

pub fn save_profile(profile: &PlayerProfile) -> Result<()> {
    let dir = athena_dir();
    std::fs::create_dir_all(&dir)?;
    let path = profile_path();
    let content = serde_json::to_string_pretty(profile)?;
    std::fs::write(&path, content)?;
    Ok(())
}
