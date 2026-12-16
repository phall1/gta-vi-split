use crate::scenes::{SCENES, T0, scene};
use crate::*;

fn launch() -> State {
    State::new(Career::default(), T0)
}

fn run(s: &mut State, intents: impl IntoIterator<Item = Intent>) -> Vec<Effect> {
    intents.into_iter().flat_map(|i| update(s, i)).collect()
}

#[test]
fn every_scene_builds_and_names_are_unique() {
    let mut names: Vec<_> = SCENES.iter().map(|(n, _)| *n).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), SCENES.len());
    for (name, f) in SCENES {
        let _ = f();
        assert!(scene(name).is_some());
    }
}

#[test]
fn scenes_land_on_the_screens_they_claim() {
    let want = [
        ("gym-first-launch", Screen::Gym),
        ("gym-rest", Screen::Gym),
        ("home", Screen::Home),
        ("texts", Screen::Texts),
        ("summary", Screen::Summary),
        ("record-empty", Screen::Record),
        ("health-denied", Screen::Health),
    ];
    for (name, screen) in want {
        assert_eq!(scene(name).unwrap().screen, screen, "{name}");
    }
    assert!(scene("gym-rest").unwrap().session.unwrap().rest.is_some());
    assert!(scene("gym-first-launch").unwrap().notice.is_some());
    assert!(scene("gym").unwrap().notice.is_none());
    assert_eq!(scene("health-denied").unwrap().health, HealthAccess::Denied);
    assert_eq!(scene("summary-offline").unwrap().save, SaveStatus::Skipped);
    assert_eq!(scene("summary").unwrap().save, SaveStatus::Saved);
    assert_eq!(scene("gym-five-stars").unwrap().wanted(), 5);
    assert_eq!(scene("texts").unwrap().career.unread, 0);
}

/// Done criterion 9, at the core: cold launch is already on today's lift,
/// and ONE intent (one tap) logs a prefilled set and starts the rest timer.
#[test]
fn cold_launch_to_a_logged_set_is_one_tap() {
    let mut s = launch();
    assert_eq!(s.screen, Screen::Gym, "the phone opens on the Gym app");
    let w = s.session.as_ref().expect("today's session is already open");
    assert_eq!((w.day, w.load, w.reps), (0, 135.0, 5), "prefilled: Day 1 bench 135 × 5");
    let taps = [Intent::LogSet];
    run(&mut s, taps.clone());
    let w = s.session.as_ref().unwrap();
    assert_eq!(w.sets_done(), 1);
    assert!(w.rest.is_some_and(|r| r.ends_at == T0 + 150.0), "rest timer running");
    assert_eq!(taps.len(), 1);
}

#[test]
fn a_set_persists_weights_and_logging_during_rest_ends_it() {
    let mut s = launch();
    let fx = update(&mut s, Intent::LogSet);
    assert_eq!(fx[0], Effect::Haptic { buzz: Buzz::Set });
    assert!(matches!(&fx[1], Effect::Persist { career } if career.last["1/bench"] == LastSet { load: 135.0, reps: 5 }));
    // Went early: the next tap logs set two and restarts the timer.
    s.now += 40.0;
    update(&mut s, Intent::LogSet);
    let w = s.session.as_ref().unwrap();
    assert_eq!(w.sets_done(), 2);
    assert_eq!(w.rest.unwrap().ends_at, T0 + 40.0 + 150.0);
    update(&mut s, Intent::ExtendRest);
    let ends = s.session.as_ref().unwrap().rest.unwrap().ends_at;
    assert!(update(&mut s, Intent::Tick(ends - 1.0)).is_empty());
    assert_eq!(update(&mut s, Intent::Tick(ends)), vec![Effect::Haptic { buzz: Buzz::Warning }]);
    assert!(s.session.as_ref().unwrap().rest.is_none());
}

#[test]
fn weight_and_reps_are_prefilled_from_last_time() {
    let mut s = launch();
    run(&mut s, [Intent::LoadStep(10.0), Intent::RepsStep(-1), Intent::LogSet, Intent::Finish]);
    // Next week, Day 1 again: 145 × 4 is waiting.
    let mut c = s.career.clone();
    c.next_day = 0;
    let w = State::new(c, T0 + 7.0 * DAY).session.unwrap();
    assert_eq!((w.load, w.reps), (145.0, 4));
    // Day 4 benches for 10s: it takes the lift's last weight but its own reps.
    let (load, reps) = s.career.prefill(program::day(3), &program::day(3).exercises[0]);
    assert_eq!((load, reps), (145.0, 10));
}

#[test]
fn undo_takes_back_the_last_set_without_a_dialog() {
    let mut s = launch();
    for _ in 0..5 {
        run(&mut s, [Intent::LogSet]);
    }
    assert_eq!(s.session.as_ref().unwrap().current().id, "row", "bench done, rows next");
    run(&mut s, [Intent::UndoSet]);
    let w = s.session.as_ref().unwrap();
    assert_eq!((w.current().id, w.set, w.sets_done(), w.load), ("bench", 4, 4, 135.0));
    assert!(w.rest.is_none());
}

#[test]
fn finishing_saves_texts_and_writes_health_only_when_authorized() {
    let mut s = launch();
    assert!(update(&mut s, Intent::Finish).is_empty(), "nothing to save before the first set");
    s.now += 600.0;
    let fx = run(&mut s, [Intent::LogSet, Intent::Finish]);
    assert_eq!(s.screen, Screen::Summary);
    assert_eq!(s.save, SaveStatus::Skipped);
    assert!(!fx.iter().any(|e| matches!(e, Effect::SaveWorkout { .. })));
    assert_eq!(s.career.next_day, 1);
    assert_eq!(s.notice.as_ref().unwrap().from, "Coach");
    assert_eq!(s.career.unread, 2, "hello + the post-session text");

    let mut s = launch();
    update(&mut s, Intent::Host(HostEvent::HealthAccess { access: HealthAccess::Authorized }));
    let fx = run(&mut s, [Intent::LogSet, Intent::Finish]);
    let saved = fx.iter().find_map(|e| match e {
        Effect::SaveWorkout { workout } => Some(workout.clone()),
        _ => None,
    });
    assert_eq!(saved.unwrap().title, "GTA VI Split: Day 1 · Bench");
    assert_eq!(s.save, SaveStatus::Saving);
    run(&mut s, [Intent::NextDay]);
    assert_eq!((s.screen, s.session.as_ref().unwrap().day), (Screen::Gym, 1));
}

#[test]
fn a_full_day_finishes_itself_on_the_last_set() {
    let mut s = launch();
    let total = program::day(0).total_sets();
    for _ in 0..total {
        update(&mut s, Intent::LogSet);
    }
    assert_eq!(s.screen, Screen::Summary);
    assert_eq!(s.last_run.unwrap().sets, total);
}

#[test]
fn the_day_locks_after_the_first_set() {
    let mut s = launch();
    run(&mut s, [Intent::PickDay(2)]);
    assert_eq!(s.session.as_ref().unwrap().current().id, "squat");
    run(&mut s, [Intent::LogSet, Intent::PickDay(4)]);
    assert_eq!(s.session.as_ref().unwrap().day, 2);
}

#[test]
fn notices_expire_and_absence_texts_come_once() {
    let mut s = launch();
    assert!(s.notice.is_some());
    update(&mut s, Intent::Tick(T0 + NOTICE_SECS));
    assert!(s.notice.is_none());

    let career = scenes::veteran_career();
    let texts = career.texts.len();
    let s = State::new(career, T0 + 3.0 * DAY);
    assert_eq!(s.wanted(), 3);
    assert_eq!(s.career.texts.len(), texts + 1);
    let again = State::new(s.career.clone(), T0 + 3.5 * DAY);
    assert_eq!(again.career.texts.len(), texts + 1, "no second nag for the same absence");
}

#[test]
fn stale_host_answers_are_ignored() {
    let mut s = launch();
    update(&mut s, Intent::ConnectHealth);
    update(&mut s, Intent::Host(HostEvent::HealthAccess { access: HealthAccess::Unknown }));
    assert_eq!(s.health, HealthAccess::Requesting);
    update(&mut s, Intent::Host(HostEvent::WorkoutSaved { ok: true, message: String::new() }));
    assert_eq!(s.save, SaveStatus::Idle);
}

#[test]
fn old_save_files_still_load() {
    let old = r#"{"cash":5,"respect":3,"next_mission":2,"loads":{"bench":140},"runs":[{"mission":1,"passed":true,"cash":9}]}"#;
    let career: Career = serde_json::from_str(old).unwrap();
    assert_eq!((career.next_day, career.runs[0].day, career.loads["bench"]), (2, 1, 140.0));
}

#[test]
fn effects_and_host_events_round_trip_as_json() {
    let fx = Effect::SaveWorkout {
        workout: WorkoutExport { title: "t".into(), start: 1.0, end: 2.0, kcal: 3.0, sets: 4, reps: 5, volume_lb: 6.0 },
    };
    let json = serde_json::to_string(&fx).unwrap();
    assert!(json.contains("\"type\":\"save_workout\""));
    let ev: HostEvent = serde_json::from_str(r#"{"type":"health_access","access":"Authorized"}"#).unwrap();
    assert_eq!(ev, HostEvent::HealthAccess { access: HealthAccess::Authorized });
    let ev: HostEvent = serde_json::from_str(r#"{"type":"health_data","data":{"heart_rate_bpm":71}}"#).unwrap();
    assert!(matches!(ev, HostEvent::HealthData { data } if data.heart_rate_bpm == Some(71.0)));
    let career = scenes::veteran_career();
    let back: Career = serde_json::from_str(&serde_json::to_string(&career).unwrap()).unwrap();
    assert_eq!(back, career);
}

#[test]
fn the_program_is_a_real_six_day_split() {
    assert_eq!(program::DAYS.len(), 6);
    for d in &program::DAYS {
        assert!((10..=20).contains(&d.total_sets()), "{} has {} sets", d.name, d.total_sets());
        assert!((25..=75).contains(&d.eta_minutes()), "{} takes {} min", d.name, d.eta_minutes());
    }
}

#[test]
fn the_default_split_is_six_lifts_on_three_pieces_of_gear() {
    let lifts: Vec<&str> = program::LIFTS.iter().map(|l| l.id).collect();
    assert_eq!(lifts, ["squat", "bench", "deadlift", "pullup", "swing", "row"]);
    let gear: Vec<&str> = program::EQUIPMENT.iter().map(|e| e.id).collect();
    assert_eq!(gear, ["barbell", "kettlebell", "pull-up-bar"]);
    let mut used = std::collections::BTreeSet::new();
    for d in &program::DAYS {
        for e in d.exercises {
            let lift = program::LIFTS.iter().find(|l| l.id == e.id).unwrap_or_else(|| panic!("{} is not in LIFTS", e.id));
            assert_eq!(e.equipment, lift.equipment);
            assert!(program::EQUIPMENT.contains(&e.equipment), "{} uses gear outside EQUIPMENT", e.id);
            used.insert(e.id);
        }
    }
    assert_eq!(used.len(), program::LIFTS.len(), "every headline lift appears in the split");
}

#[test]
fn the_catalog_can_grow() {
    static BOX: program::Equipment = program::Equipment { id: "box", name: "Plyo box" };
    static JUMP: program::Lift = program::Lift { id: "boxjump", name: "Box Jump", equipment: &BOX, start_lb: 0.0 };
    let e = program::ex(&JUMP, 3, 5, 60);
    assert_eq!((e.id, e.equipment.id, e.sets), ("boxjump", "box", 3));
}
