//! Where the phone keeps the training log: `split.json` in the app's
//! Documents folder (`$GVS_DATA_DIR` overrides). Reading and writing is
//! `split_core::store`, the same code the `split` CLI uses. No accounts, no
//! sync, no backend.

use std::path::PathBuf;

use split_core::{TrainingLog, store};

pub fn path() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("GVS_DATA_DIR") {
        return Some(PathBuf::from(dir).join(store::FILE));
    }
    // On iOS, HOME is the app's sandbox container.
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Documents").join(store::FILE))
}

/// The saved log. A file that can't be parsed is moved aside, never overwritten.
pub fn load() -> Option<TrainingLog> {
    let path = path()?;
    match store::load(&path) {
        Ok(log) => log,
        Err(_) => {
            store::quarantine(&path);
            None
        }
    }
}

pub fn save(log: &TrainingLog) {
    if let Some(path) = path() {
        let _ = store::save(&path, log);
    }
}
