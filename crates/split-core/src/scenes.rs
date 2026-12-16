//! Every screen state as a named value, reached by replaying real intents
//! (not by poking fields), so a scene can only show a state the app can reach.
//! The snapshot tests, the headless `--scene` renders, the README screenshots
//! and the App Store screenshots all come from this list.

use crate::log::TrainingLog;
use crate::state::*;
use crate::update::{HostEvent, Intent, update};

/// A fixed clock: Tue 15 Dec 2026, 18:00 UTC. Snapshots never depend on the wall clock.
pub const T0: f64 = 1_797_357_600.0;

fn run(s: &mut State, intents: impl IntoIterator<Item = Intent>) {
    for i in intents {
        update(s, i);
    }
}

fn fresh() -> State {
    State::new(TrainingLog::default(), T0)
}

/// Log every set of the open session, a minute of work plus the full rest each.
fn complete_session(s: &mut State) {
    let mut t = s.now;
    while s.gym.is_some() && s.screen == Screen::Gym {
        t += 60.0;
        run(s, [Intent::Tick(t), Intent::LoadStep(5.0), Intent::LogSet]);
        if let Some(r) = s.gym.as_ref().and_then(|w| w.rest) {
            t = r.ends_at;
            run(s, [Intent::Tick(t)]);
        }
    }
}

/// A lifter with two weeks of history: all six days, twice, every other day
/// or so, the last one yesterday. Their phone has the coach's texts on it.
pub fn veteran_log() -> TrainingLog {
    let mut s = State::new(TrainingLog::default(), T0 - 23.0 * DAY);
    for i in 0..12 {
        s.now = T0 - 23.0 * DAY + f64::from(i) * 2.0 * DAY;
        run(&mut s, [Intent::NextDay]);
        complete_session(&mut s);
    }
    s.log.unread = 0;
    s.log
}

fn veteran() -> State {
    State::new(veteran_log(), T0)
}

fn authorized(s: &mut State) {
    run(s, [Intent::Host(HostEvent::HealthAccess { access: HealthAccess::Authorized })]);
}

pub fn health_fixture() -> HealthData {
    HealthData {
        workouts: vec![
            HealthWorkout { name: "GTA VI Split: Day 5 · Hinge".into(), start: T0 - 4.0 * DAY, minutes: 52.0, kcal: 341.0, ours: true },
            HealthWorkout { name: "Outdoor Walk".into(), start: T0 - 3.0 * DAY, minutes: 31.0, kcal: 128.0, ours: false },
            HealthWorkout { name: "GTA VI Split: Day 4 · Volume".into(), start: T0 - 6.0 * DAY, minutes: 47.0, kcal: 298.0, ours: true },
        ],
        heart_rate_bpm: Some(118.0),
        resting_hr_bpm: Some(58.0),
        active_kcal_today: Some(412.0),
        body_mass_kg: Some(84.2),
        steps_today: Some(9_412.0),
    }
}

/// Day 2 under way: pull-ups done, deadlifts started, weight nudged up.
fn mid_session(health: bool) -> State {
    let mut s = veteran();
    if health {
        authorized(&mut s);
    }
    let mut t = T0;
    for _ in 0..6 {
        t += 75.0;
        run(&mut s, [Intent::Tick(t), Intent::LogSet, Intent::SkipRest]);
    }
    run(&mut s, [Intent::Tick(t + 40.0), Intent::LoadStep(5.0)]);
    s
}

fn finished(health: bool) -> State {
    let mut s = mid_session(health);
    let t = s.now + 30.0;
    run(&mut s, [Intent::Tick(t), Intent::LogSet, Intent::Finish]);
    s
}

pub type Scene = (&'static str, fn() -> State);

pub static SCENES: &[Scene] = &[
    // Cold launch on a new phone: straight into Gym, the coach's first text on top.
    ("gym-first-launch", fresh),
    ("gym", veteran),
    ("gym-rest", || {
        let mut s = veteran();
        run(&mut s, [Intent::LogSet, Intent::Tick(T0 + 20.0)]);
        s
    }),
    ("gym-mid", || mid_session(true)),
    ("gym-five-stars", || State::new(veteran_log(), T0 + 6.0 * DAY)),
    ("home", || {
        let mut s = veteran();
        run(&mut s, [Intent::Home]);
        s
    }),
    ("home-unread", || {
        let mut s = fresh();
        run(&mut s, [Intent::Home]);
        s
    }),
    ("texts", || {
        let mut s = State::new(veteran_log(), T0 + 3.0 * DAY);
        run(&mut s, [Intent::Home, Intent::Open(App::Texts)]);
        s
    }),
    ("summary", || {
        let mut s = finished(true);
        run(&mut s, [Intent::Host(HostEvent::WorkoutSaved { ok: true, message: String::new() })]);
        s
    }),
    ("summary-saving", || finished(true)),
    ("summary-offline", || finished(false)),
    ("summary-save-failed", || {
        let mut s = finished(true);
        run(&mut s, [Intent::Host(HostEvent::WorkoutSaved { ok: false, message: "Health data is locked while the phone is locked.".into() })]);
        s
    }),
    ("record-empty", || {
        let mut s = fresh();
        run(&mut s, [Intent::DismissNotice, Intent::Home, Intent::Open(App::Record)]);
        s
    }),
    ("record", || {
        let mut s = veteran();
        run(&mut s, [Intent::Home, Intent::Open(App::Record)]);
        s
    }),
    ("health-connect", || {
        let mut s = veteran();
        run(&mut s, [Intent::Home, Intent::Open(App::Health)]);
        s
    }),
    ("health-requesting", || {
        let mut s = veteran();
        run(&mut s, [Intent::Home, Intent::Open(App::Health), Intent::ConnectHealth]);
        s
    }),
    ("health-denied", || {
        let mut s = veteran();
        run(&mut s, [Intent::Home, Intent::Open(App::Health), Intent::ConnectHealth, Intent::Host(HostEvent::HealthAccess { access: HealthAccess::Denied })]);
        s
    }),
    ("health-unavailable", || {
        let mut s = veteran();
        run(&mut s, [Intent::Host(HostEvent::HealthAccess { access: HealthAccess::Unavailable }), Intent::Home, Intent::Open(App::Health)]);
        s
    }),
    ("health-empty", || {
        let mut s = fresh();
        run(&mut s, [Intent::DismissNotice, Intent::Home, Intent::Open(App::Health)]);
        authorized(&mut s);
        run(&mut s, [Intent::Host(HostEvent::HealthData { data: HealthData::default() })]);
        s
    }),
    ("health", || {
        let mut s = veteran();
        run(&mut s, [Intent::Home, Intent::Open(App::Health)]);
        authorized(&mut s);
        run(&mut s, [Intent::Host(HostEvent::HealthData { data: health_fixture() })]);
        s
    }),
    ("home-candy-shell", || {
        let mut s = veteran();
        run(&mut s, [Intent::SetSkin(Skin::CandyShell), Intent::Home]);
        s
    }),
    ("home-tile", || {
        let mut s = veteran();
        run(&mut s, [Intent::SetSkin(Skin::Tile), Intent::Home]);
        s
    }),
    ("skins", || {
        let mut s = veteran();
        run(&mut s, [Intent::Home, Intent::Open(App::Skins)]);
        s
    }),
];

pub fn scene(name: &str) -> Option<State> {
    SCENES.iter().find(|(n, _)| *n == name).map(|(_, f)| f())
}
