use std::{
    env,
    fs::{self},
    io::Write,
    os::unix::fs::OpenOptionsExt,
    path::PathBuf,
};

use crate::services::clipboard::MAX_ENTRIES;

fn path() -> Option<PathBuf> {
    let state = match env::var_os("XDG_STATE_HOME") {
        Some(dir) => PathBuf::from(dir),
        None => PathBuf::from(env::var_os("HOME")?).join(".local/state"),
    };

    Some(state.join("amane").join("clipboard.json"))
}

pub fn load() -> Vec<String> {
    let Some(path) = path() else {
        return vec![];
    };

    let Ok(text) = fs::read_to_string(path) else {
        return vec![];
    };

    let entries: Vec<String> = serde_json::from_str(&text).unwrap_or_default();

    entries.into_iter().take(MAX_ENTRIES).collect()
}

pub fn save(items: &[String]) {
    let Some(path) = path() else {
        return;
    };
    let Some(dir) = path.parent() else {
        return;
    };

    let Ok(text) = serde_json::to_string(&items) else {
        return;
    };

    let Ok(_) = fs::create_dir_all(dir) else {
        return;
    };

    let temp = path.with_extension("tmp");

    let Some(mut file) = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .truncate(true)
        .mode(0o600)
        .open(&temp)
        .ok()
    else {
        return;
    };

    if file.write_all(&text.as_bytes()).is_ok() {
        let _ = fs::rename(temp, path);
    }
}
