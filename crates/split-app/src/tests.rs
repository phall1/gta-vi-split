use super::*;

#[test]
fn scene_table_matches_the_core_scene_list() {
    let app: Vec<_> = SCENE_TABLE.iter().map(|(n, _)| *n).collect();
    let core: Vec<_> = split_core::scenes::SCENES.iter().map(|(n, _)| *n).collect();
    assert_eq!(app, core);
}

/// The iOS Shortcuts door: same requests as the CLI, against the app's own file.
#[test]
fn the_agent_door_logs_a_set_in_the_apps_file() {
    let dir = std::env::temp_dir().join(format!("split-agent-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    // SAFETY: no other test in this binary reads GVS_DATA_DIR.
    unsafe { std::env::set_var("GVS_DATA_DIR", &dir) };
    let today: serde_json::Value = serde_json::from_str(&crate::agent::call(r#"{"cmd":"today"}"#)).unwrap();
    assert_eq!(today["ok"]["next"]["lift"], "bench");
    let logged: serde_json::Value = serde_json::from_str(&crate::agent::call(r#"{"cmd":"log_set","reps":4}"#)).unwrap();
    assert_eq!((&logged["ok"]["set"]["reps"], &logged["ok"]["set"]["load"]), (&4.into(), &135.0.into()));
    assert!(matches!(crate::host::drain().as_slice(), [split_core::HostEvent::Log { .. }]), "an open app reloads");
    assert_eq!(crate::storage::load().unwrap().open.unwrap().sets.len(), 1);
    let bad: serde_json::Value = serde_json::from_str(&crate::agent::call(r#"{"cmd":"fly"}"#)).unwrap();
    assert_eq!(bad["error"], "bad_request");
    std::fs::remove_dir_all(&dir).unwrap();
}
