use std::fs;
use std::path::Path;
use std::thread;
use std::time::{Duration, SystemTime};

// a rebuild takes seconds, so checking twice a second is quick enough
const INTERVAL: Duration = Duration::from_millis(500);

// the latest save time of each watched part, kept apart so a write by amane itself
// can be told from a save by the user
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Snapshot {
    pub source: Option<SystemTime>,
    pub manifest: Option<SystemTime>,
    pub lock: Option<SystemTime>,
}

pub fn wait_for_change(config: &Path, before: &Snapshot) {
    loop {
        if &snapshot(config) != before {
            return;
        }

        thread::sleep(INTERVAL);
    }
}

pub fn snapshot(config: &Path) -> Snapshot {
    Snapshot {
        source: snapshot_folder(&config.join("src")),
        manifest: modified(&config.join("Cargo.toml")),
        lock: modified(&config.join("Cargo.lock")),
    }
}

fn snapshot_folder(folder: &Path) -> Option<SystemTime> {
    // folders count too, since adding or removing a file only changes its folder's time
    let mut latest = modified(folder);

    let Ok(entries) = fs::read_dir(folder) else {
        return latest;
    };

    for entry in entries.flatten() {
        let path = entry.path();

        let time = if path.is_dir() {
            snapshot_folder(&path)
        } else {
            modified(&path)
        };

        latest = Option::max(latest, time);
    }

    latest
}

fn modified(path: &Path) -> Option<SystemTime> {
    fs::metadata(path)
        .and_then(|metadata| metadata.modified())
        .ok()
}
