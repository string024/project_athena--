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
            Ok(mut profile) => {
                profile.migrate();
                Ok(profile)
            }
            Err(e) => {
                // Back up corrupted file
                let backup = athena_dir().join("profile.json.bak");
                eprintln!("Warning: Profile corrupted ({}), backing up to {:?}", e, backup);
                let _ = std::fs::copy(&path, &backup);
                let mut default_profile = PlayerProfile::default();
                default_profile.is_corrupted = true;
                Ok(default_profile)
            }
        }
    } else {
        Ok(PlayerProfile::default())
    }
}

pub fn save_profile(profile: &PlayerProfile) -> Result<()> {
    if profile.is_corrupted {
        // Do not overwrite the file with a corrupted/reset profile state
        return Ok(());
    }

    let dir = athena_dir();
    std::fs::create_dir_all(&dir)?;
    let path = profile_path();
    let content = serde_json::to_string_pretty(profile)?;
    std::fs::write(&path, content)?;
    Ok(())
}
