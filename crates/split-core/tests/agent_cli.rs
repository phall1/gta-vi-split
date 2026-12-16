//! Done criterion 10: an agent logs a set and reads today's plan and history
//! through the documented interface, the `split` CLI, without the UI.

use std::process::Command;

use serde_json::Value;

fn split(dir: &std::path::Path, args: &[&str]) -> (bool, Value) {
    let out = Command::new(env!("CARGO_BIN_EXE_split")).arg("--file").arg(dir.join("split.json")).args(args).output().unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    (out.status.success(), serde_json::from_str(&text).unwrap_or(Value::String(text)))
}

#[test]
fn an_agent_logs_a_set_and_reads_today_and_history_through_the_cli() {
    let dir = std::env::temp_dir().join(format!("split-cli-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);

    let (ok, today) = split(&dir, &["today"]);
    assert!(ok);
    assert_eq!(today["title"], "Day 1 · Bench");
    assert_eq!((&today["next"]["lift"], &today["next"]["load"], &today["next"]["reps"]), (&"bench".into(), &135.0.into(), &5.into()));

    let (ok, logged) = split(&dir, &["log-set"]);
    assert!(ok);
    assert_eq!((&logged["set"]["load"], &logged["set_no"], &logged["of"]), (&135.0.into(), &1.into(), &5.into()));
    let rest = logged["rest_until"].as_f64().unwrap() - logged["set"]["at"].as_f64().unwrap();
    assert_eq!(rest, 150.0, "the rest timer the phone would start");

    let (ok, logged) = split(&dir, &["log-set", "--load", "140", "--reps", "4"]);
    assert!(ok);
    assert_eq!((&logged["set"]["load"], &logged["set"]["reps"], &logged["set_no"]), (&140.0.into(), &4.into(), &2.into()));

    let (_, today) = split(&dir, &["today"]);
    assert_eq!((&today["sets_done"], &today["next"]["set"], &today["next"]["load"]), (&2.into(), &3.into(), &140.0.into()));

    let (ok, err) = split(&dir, &["pick-day", "3"]);
    assert!(!ok);
    assert_eq!(err["error"], "day_locked");

    let (ok, done) = split(&dir, &["finish"]);
    assert!(ok);
    assert_eq!(done["sets"].as_array().unwrap().len(), 2);

    let (ok, history) = split(&dir, &["history"]);
    assert!(ok);
    assert_eq!((&history["total_sets"], &history["sessions"][0]["day"], &history["prs"][0]["lift"]), (&2.into(), &1.into(), &"bench".into()));
    assert_eq!(history["open"], Value::Null);

    // The file is the documented format: it parses as a v2 training log.
    let file = std::fs::read_to_string(dir.join("split.json")).unwrap();
    let log = split_core::TrainingLog::from_json(&file).unwrap();
    assert_eq!((log.version, log.next_day, log.sessions.len()), (2, 2, 1));

    // Export, then import into a fresh file: the log round-trips.
    let (_, export) = split(&dir, &["export"]);
    let copy = dir.join("copy.json");
    std::fs::write(&copy, export.to_string()).unwrap();
    let other = dir.join("other");
    let (ok, _) = split(&other, &["import", copy.to_str().unwrap()]);
    assert!(ok);
    assert_eq!(split(&other, &["history"]).1["total_sets"], 2);

    let (ok, err) = split(&dir, &["log-set", "--lod", "999"]);
    assert!(!ok && err["error"] == "bad_argument", "a typo'd flag logs nothing");
    let (ok, err) = split(&dir, &["log-set", "--load", "nan"]);
    assert!(!ok && err["error"] == "bad_number");
    assert_eq!(split(&dir, &["today"]).1["sets_done"], 0, "nothing was logged by the bad calls");
    let (ok, err) = split(&dir, &["fly"]);
    assert!(!ok && err["error"] == "usage");
    std::fs::remove_dir_all(&dir).unwrap();
}
