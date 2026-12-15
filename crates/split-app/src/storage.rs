//! Local-only persistence: one JSON file in the app's Documents folder.
//! No accounts, no sync, no backend.

use std::path::PathBuf;

use split_core::Career;

fn path() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("GVS_DATA_DIR") {
        return Some(PathBuf::from(dir).join("career.json"));
    }
    // On iOS, HOME is the app's sandbox container.
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Documents").join("career.json"))
}

pub fn load() -> Option<Career> {
    let text = std::fs::read_to_string(path()?).ok()?;
    serde_json::from_str(&text).ok()
}

/// Write atomically (temp file + rename) so a crash never leaves half a career.
pub fn save(career: &Career) {
    let Some(path) = path() else { return };
    let Ok(json) = serde_json::to_vec_pretty(career) else { return };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let tmp = path.with_extension("json.tmp");
    if std::fs::write(&tmp, json).is_ok() {
        let _ = std::fs::rename(&tmp, &path);
    }
}
