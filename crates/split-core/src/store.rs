//! The file adapter, and the only I/O in split-core: read and write the
//! training log as `split.json`. The phone app and the `split` CLI both use it.

use std::path::{Path, PathBuf};

use crate::log::{ApiError, TrainingLog};

/// The save file's name.
pub const FILE: &str = "split.json";

/// The log at `path`. `Ok(None)` if there is no file yet; a v1 `career.json`
/// next to it is migrated.
pub fn load(path: &Path) -> Result<Option<TrainingLog>, ApiError> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(_) => match std::fs::read_to_string(path.with_file_name("career.json")) {
            Ok(text) => text,
            Err(_) => return Ok(None),
        },
    };
    TrainingLog::from_json(&text).map(Some)
}

/// Write atomically (temp file + rename), so a crash never leaves half a log.
pub fn save(path: &Path, log: &TrainingLog) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    // One temp file per writer, so the app and the CLI never rename each other's half-written file.
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_nanos());
    let tmp = path.with_extension(format!("json.tmp-{}-{nanos}", std::process::id()));
    std::fs::write(&tmp, log.to_json() + "\n")?;
    std::fs::rename(&tmp, path)
}

/// Move an unreadable file aside (`split.json.unreadable-<unix secs>`) instead of overwriting it.
pub fn quarantine(path: &Path) -> PathBuf {
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let aside = path.with_extension(format!("json.unreadable-{stamp}"));
    let _ = std::fs::rename(path, &aside);
    aside
}

pub fn now() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64())
}
