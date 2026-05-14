use anyhow::Result;
use include_dir::Dir;
use std::collections::{HashMap, HashSet};
use crate::model::{Question, QuestionFile, LanguageMeta, LanguageInfo};

pub fn load_from_include_dir(
    dir: &Dir,
    languages: &mut HashMap<String, LanguageInfo>,
    questions: &mut Vec<Question>,
    seen_ids: &mut HashSet<String>,
) -> Result<()> {
    for lang_dir in dir.dirs() {
        let lang_name = lang_dir
            .path()
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();

        if let Some(meta_file) = lang_dir.get_file(lang_dir.path().join("_meta.toml")) {
            if let Ok(content) = std::str::from_utf8(meta_file.contents()) {
                match toml::from_str::<LanguageMeta>(content) {
                    Ok(meta) => { languages.insert(lang_name.clone(), meta.language); }
                    Err(e) => { eprintln!("Warning: Failed to parse _meta.toml for {}: {}", lang_name, e); }
                }
            }
        }

        for file in lang_dir.files() {
            let fname = file.path().file_name().and_then(|n| n.to_str()).unwrap_or("");
            if fname == "_meta.toml" || !fname.ends_with(".toml") {
                continue;
            }

            if let Ok(content) = std::str::from_utf8(file.contents()) {
                match toml::from_str::<QuestionFile>(content) {
                    Ok(qf) => {
                        for q in qf.questions {
                            if seen_ids.contains(&q.id) {
                                eprintln!("Warning: Duplicate question ID '{}', skipping", q.id);
                                continue;
                            }
                            seen_ids.insert(q.id.clone());
                            questions.push(q);
                        }
                    }
                    Err(e) => {
                        eprintln!("Warning: Failed to parse {}: {}", file.path().display(), e);
                    }
                }
            }
        }
    }
    Ok(())
}

pub fn load_from_fs_dir(
    dir: &std::path::Path,
    languages: &mut HashMap<String, LanguageInfo>,
    questions: &mut Vec<Question>,
    seen_ids: &mut HashSet<String>,
) -> Result<()> {
    let entries = std::fs::read_dir(dir)?;
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }

        let lang_name = path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();

        let meta_path = path.join("_meta.toml");
        if meta_path.exists() {
            if let Ok(content) = std::fs::read_to_string(&meta_path) {
                match toml::from_str::<LanguageMeta>(&content) {
                    Ok(meta) => { languages.insert(lang_name.clone(), meta.language); }
                    Err(e) => { eprintln!("Warning: {}: {}", meta_path.display(), e); }
                }
            }
        }

        if let Ok(files) = std::fs::read_dir(&path) {
            for file_entry in files.flatten() {
                let fpath = file_entry.path();
                let fname = fpath.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if fname == "_meta.toml" || !fname.ends_with(".toml") {
                    continue;
                }
                if let Ok(content) = std::fs::read_to_string(&fpath) {
                    match toml::from_str::<QuestionFile>(&content) {
                        Ok(qf) => {
                            for q in qf.questions {
                                if seen_ids.contains(&q.id) {
                                    eprintln!("Warning: Duplicate question ID '{}', skipping", q.id);
                                    continue;
                                }
                                seen_ids.insert(q.id.clone());
                                questions.push(q);
                            }
                        }
                        Err(e) => {
                            eprintln!("Warning: {}: {}", fpath.display(), e);
                        }
                    }
                }
            }
        }
    }
    Ok(())
}
