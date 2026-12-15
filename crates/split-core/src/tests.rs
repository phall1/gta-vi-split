use crate::scenes::{SCENES, T0, scene};
use crate::*;

fn started(mission: usize) -> State {
    let mut s = State::new(Career::default(), T0);
    for i in [Intent::StartGame, Intent::Select(mission), Intent::StartMission] {
        update(&mut s, i);
    }
    s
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
        ("boot", Screen::Boot),
        ("phone", Screen::Phone),
        ("workout", Screen::Workout),
        ("rest", Screen::Workout),
        ("passed", Screen::Passed),
        ("wasted", Screen::Wasted),
        ("health-denied", Screen::Health),
        ("rap-sheet-empty", Screen::RapSheet),
    ];
    for (name, screen) in want {
        assert_eq!(scene(name).unwrap().screen, screen, "{name}");
    }
    assert!(scene("rest").unwrap().session.unwrap().rest.is_some());
    assert!(scene("bail-confirm").unwrap().session.unwrap().confirm_bail);
    assert_eq!(scene("health-denied").unwrap().health, HealthAccess::Denied);
    assert_eq!(scene("passed-offline").unwrap().save, SaveStatus::Skipped);
    assert_eq!(scene("passed").unwrap().save, SaveStatus::Saved);
    assert_eq!(scene("phone-five-stars").unwrap().wanted(), 5);
}

#[test]
fn a_set_logs_volume_then_rests_and_the_clock_ends_the_rest() {
    let mut s = started(0);
    let fx = update(&mut s, Intent::CompleteSet);
    assert_eq!(fx[0], Effect::Haptic { buzz: Buzz::Set });
    assert!(matches!(&fx[1], Effect::Persist { career } if career.loads["bench"] == 135.0));
    let w = s.session.as_ref().unwrap();
    assert_eq!(w.sets_done(), 1);
    assert_eq!(w.volume(), 135.0 * 8.0);
    let ends = w.rest.unwrap().ends_at;
    assert_eq!(ends, T0 + 120.0);
    // Can't log a set while resting.
    assert!(update(&mut s, Intent::CompleteSet).is_empty());
    update(&mut s, Intent::ExtendRest);
    assert_eq!(s.session.as_ref().unwrap().rest.unwrap().ends_at, ends + 30.0);
    assert!(update(&mut s, Intent::Tick(ends + 29.0)).is_empty());
    assert_eq!(update(&mut s, Intent::Tick(ends + 30.0)), vec![Effect::Haptic { buzz: Buzz::Warning }]);
    assert!(s.session.as_ref().unwrap().rest.is_none());
}

#[test]
fn finishing_every_set_passes_persists_and_writes_health_only_when_authorized() {
    for authorized in [false, true] {
        let mut s = started(2);
        if authorized {
            update(&mut s, Intent::Host(HostEvent::HealthAccess { access: HealthAccess::Authorized }));
        }
        let total = s.session.as_ref().unwrap().mission().total_sets();
        let mut last = vec![];
        for i in 0..total {
            update(&mut s, Intent::Tick(T0 + 120.0 * f64::from(i + 1)));
            update(&mut s, Intent::SkipRest);
            last = update(&mut s, Intent::CompleteSet);
        }
        assert_eq!(s.screen, Screen::Passed);
        assert!(s.session.is_none());
        assert!(last.iter().any(|e| matches!(e, Effect::Persist { .. })));
        let save = last.iter().find_map(|e| match e {
            Effect::SaveWorkout { workout } => Some(workout.clone()),
            _ => None,
        });
        assert_eq!(save.is_some(), authorized);
        if let Some(w) = save {
            assert_eq!(w.sets, total);
            assert!(w.end > w.start && w.kcal > 0.0);
            assert!(w.title.contains(brand::APP_NAME));
        }
        assert_eq!(s.career.passed, 1);
        assert_eq!(s.career.next_mission, 3);
        assert!(s.career.cash > 0);
    }
}

#[test]
fn bailing_is_wasted_pays_nothing_and_writes_no_workout() {
    let mut s = started(0);
    update(&mut s, Intent::CompleteSet);
    update(&mut s, Intent::BailAsk);
    update(&mut s, Intent::BailCancel);
    assert_eq!(s.screen, Screen::Workout);
    let fx = update(&mut s, Intent::BailConfirm);
    assert_eq!(s.screen, Screen::Wasted);
    assert!(!fx.iter().any(|e| matches!(e, Effect::SaveWorkout { .. })));
    assert_eq!(s.career.wasted, 1);
    assert_eq!(s.career.cash, 0);
}

#[test]
fn finish_early_with_no_sets_counts_as_wasted() {
    let mut s = started(0);
    update(&mut s, Intent::FinishEarly);
    assert_eq!(s.screen, Screen::Wasted);
}

#[test]
fn loads_carry_over_between_sessions() {
    let mut s = started(0);
    update(&mut s, Intent::LoadStep(10.0));
    update(&mut s, Intent::CompleteSet);
    update(&mut s, Intent::BailConfirm);
    update(&mut s, Intent::Continue);
    update(&mut s, Intent::Select(0));
    update(&mut s, Intent::StartMission);
    assert_eq!(s.session.unwrap().load, 145.0);
}

#[test]
fn health_flow_requests_then_reads_and_denial_is_a_state_not_an_error() {
    let mut s = State::new(Career::default(), T0);
    assert_eq!(update(&mut s, Intent::OpenHealth), vec![Effect::Haptic { buzz: Buzz::Tap }]);
    let fx = update(&mut s, Intent::ConnectHealth);
    assert!(fx.contains(&Effect::RequestHealthAccess));
    assert_eq!(s.health, HealthAccess::Requesting);
    // A second tap while the sheet is up does nothing.
    assert!(update(&mut s, Intent::ConnectHealth).is_empty());
    let fx = update(&mut s, Intent::Host(HostEvent::HealthAccess { access: HealthAccess::Denied }));
    assert!(fx.is_empty());
    let fx = update(&mut s, Intent::Host(HostEvent::HealthAccess { access: HealthAccess::Authorized }));
    assert_eq!(fx, vec![Effect::ReadHealth]);
    assert_eq!(update(&mut s, Intent::OpenHealthSettings), vec![Effect::OpenSettings]);
}

#[test]
fn stale_host_answers_are_ignored() {
    let mut s = State::new(Career::default(), T0);
    update(&mut s, Intent::ConnectHealth);
    update(&mut s, Intent::Host(HostEvent::HealthAccess { access: HealthAccess::Unknown }));
    assert_eq!(s.health, HealthAccess::Requesting);
    update(&mut s, Intent::Host(HostEvent::WorkoutSaved { ok: true, message: String::new() }));
    assert_eq!(s.save, SaveStatus::Idle);
}

#[test]
fn old_save_files_missing_new_fields_still_load() {
    let career: Career = serde_json::from_str(r#"{"cash":5,"runs":[{"mission":1,"passed":true}]}"#).unwrap();
    assert_eq!(career.runs[0].mission, 1);
}

#[test]
fn wanted_level_climbs_one_star_per_lazy_day() {
    let mut s = State::new(scenes::veteran_career(), T0);
    let last = s.career.last_run_at().unwrap();
    s.now = last + 0.5 * state::DAY;
    assert_eq!(s.wanted(), 0);
    s.now = last + 3.2 * state::DAY;
    assert_eq!(s.wanted(), 3);
    s.now = last + 40.0 * state::DAY;
    assert_eq!(s.wanted(), 5);
    assert_eq!(State::new(Career::default(), T0).wanted(), 2);
}

#[test]
fn heat_rises_during_a_mission() {
    let mut s = started(0);
    assert_eq!(s.session.as_ref().unwrap().heat(), 0);
    update(&mut s, Intent::CompleteSet);
    assert_eq!(s.session.as_ref().unwrap().heat(), 1);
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
    assert_eq!(program::MISSIONS.len(), 6);
    for m in &program::MISSIONS {
        assert!((14..=20).contains(&m.total_sets()), "{} has {} sets", m.title, m.total_sets());
        assert!((25..=75).contains(&m.eta_minutes()), "{} takes {} min", m.title, m.eta_minutes());
    }
}
