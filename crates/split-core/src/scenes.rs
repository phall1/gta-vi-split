//! Every screen state as a named value, reached by replaying real intents
//! (not by poking fields), so a scene can only show a state the app can reach.
//! The snapshot tests, the headless `--scene` renders, the README screenshots
//! and the App Store screenshots all come from this list.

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
    State::new(Career::default(), T0)
}

/// A lifter with a few weeks of history.
pub fn veteran_career() -> Career {
    let mut s = fresh();
    s.screen = Screen::Phone;
    let mut t = T0 - 12.0 * DAY;
    for m in 0..5 {
        s.now = t;
        run(&mut s, [Intent::Select(m), Intent::StartMission]);
        complete_mission(&mut s, t);
        t += 2.0 * DAY;
    }
    s.now = t;
    run(&mut s, [Intent::Select(5), Intent::StartMission, Intent::CompleteSet, Intent::BailConfirm]);
    s.career.cash += 48_000; // a side hustle we don't ask about
    s.career
}

/// Complete every set of the running mission, one minute per set plus rests.
fn complete_mission(s: &mut State, start: f64) {
    let mut t = start;
    while s.session.is_some() {
        t += 60.0;
        run(s, [Intent::Tick(t), Intent::LoadStep(5.0), Intent::CompleteSet]);
        if let Some(r) = s.session.as_ref().and_then(|w| w.rest) {
            t = r.ends_at;
            run(s, [Intent::Tick(t)]);
        }
    }
}

fn veteran() -> State {
    let mut s = State::new(veteran_career(), T0);
    s.screen = Screen::Phone;
    s
}

fn authorized(s: &mut State) {
    run(s, [Intent::ConnectHealth, Intent::Host(HostEvent::HealthAccess { access: HealthAccess::Authorized })]);
}

pub fn health_fixture() -> HealthData {
    HealthData {
        workouts: vec![
            HealthWorkout { name: "GTA VI Split: Swamp Run".into(), start: T0 - 4.0 * DAY, minutes: 52.0, kcal: 341.0, ours: true },
            HealthWorkout { name: "Outdoor Walk".into(), start: T0 - 3.0 * DAY, minutes: 31.0, kcal: 128.0, ours: false },
            HealthWorkout { name: "GTA VI Split: Yacht Party Pump".into(), start: T0 - 6.0 * DAY, minutes: 47.0, kcal: 298.0, ours: true },
        ],
        heart_rate_bpm: Some(118.0),
        resting_hr_bpm: Some(58.0),
        active_kcal_today: Some(412.0),
        body_mass_kg: Some(84.2),
        steps_today: Some(9_412.0),
    }
}

/// Mid-mission: Rooftop Getaway, two exercises in.
fn mid_workout(health: bool) -> State {
    let mut s = veteran();
    if health {
        authorized(&mut s);
    }
    run(&mut s, [Intent::Select(1), Intent::StartMission]);
    let mut t = T0;
    for _ in 0..4 {
        t += 75.0;
        run(&mut s, [Intent::Tick(t), Intent::CompleteSet, Intent::SkipRest]);
    }
    run(&mut s, [Intent::Tick(t + 40.0), Intent::LoadStep(5.0), Intent::RepsStep(-1)]);
    s
}

fn finished(health: bool) -> State {
    let mut s = mid_workout(health);
    let t = s.now;
    complete_mission(&mut s, t);
    s
}

pub type Scene = (&'static str, fn() -> State);

pub static SCENES: &[Scene] = &[
    ("boot", || fresh()),
    ("phone-new", || {
        let mut s = fresh();
        run(&mut s, [Intent::StartGame]);
        s
    }),
    ("phone", veteran),
    ("phone-five-stars", || {
        let mut s = veteran();
        run(&mut s, [Intent::Tick(T0 + 9.0 * DAY), Intent::NextStation, Intent::NextStation]);
        s
    }),
    ("missions", || {
        let mut s = veteran();
        run(&mut s, [Intent::OpenMissions]);
        s
    }),
    ("briefing", || {
        let mut s = veteran();
        run(&mut s, [Intent::OpenMissions, Intent::Select(2)]);
        s
    }),
    ("workout-start", || {
        let mut s = fresh();
        run(&mut s, [Intent::StartGame, Intent::OpenMissions, Intent::Select(0), Intent::StartMission]);
        s
    }),
    ("workout", || mid_workout(true)),
    ("rest", || {
        let mut s = mid_workout(true);
        let t = s.now + 20.0;
        run(&mut s, [Intent::CompleteSet, Intent::Tick(t)]);
        s
    }),
    ("bail-confirm", || {
        let mut s = mid_workout(true);
        run(&mut s, [Intent::BailAsk]);
        s
    }),
    ("passed", || {
        let mut s = finished(true);
        run(&mut s, [Intent::Host(HostEvent::WorkoutSaved { ok: true, message: String::new() })]);
        s
    }),
    ("passed-saving", || finished(true)),
    ("passed-offline", || finished(false)),
    ("passed-save-failed", || {
        let mut s = finished(true);
        run(&mut s, [Intent::Host(HostEvent::WorkoutSaved { ok: false, message: "Health data is locked while the phone is locked.".into() })]);
        s
    }),
    ("wasted", || {
        let mut s = mid_workout(true);
        run(&mut s, [Intent::BailAsk, Intent::BailConfirm]);
        s
    }),
    ("rap-sheet-empty", || {
        let mut s = fresh();
        run(&mut s, [Intent::StartGame, Intent::OpenRapSheet]);
        s
    }),
    ("rap-sheet", || {
        let mut s = veteran();
        run(&mut s, [Intent::OpenRapSheet]);
        s
    }),
    ("health-connect", || {
        let mut s = veteran();
        run(&mut s, [Intent::OpenHealth]);
        s
    }),
    ("health-requesting", || {
        let mut s = veteran();
        run(&mut s, [Intent::OpenHealth, Intent::ConnectHealth]);
        s
    }),
    ("health-denied", || {
        let mut s = veteran();
        run(&mut s, [Intent::OpenHealth, Intent::ConnectHealth, Intent::Host(HostEvent::HealthAccess { access: HealthAccess::Denied })]);
        s
    }),
    ("health-unavailable", || {
        let mut s = veteran();
        run(&mut s, [Intent::Host(HostEvent::HealthAccess { access: HealthAccess::Unavailable }), Intent::OpenHealth]);
        s
    }),
    ("health-empty", || {
        let mut s = fresh();
        run(&mut s, [Intent::StartGame, Intent::OpenHealth]);
        authorized(&mut s);
        run(&mut s, [Intent::Host(HostEvent::HealthData { data: HealthData::default() })]);
        s
    }),
    ("health", || {
        let mut s = veteran();
        run(&mut s, [Intent::OpenHealth]);
        authorized(&mut s);
        run(&mut s, [Intent::Host(HostEvent::HealthData { data: health_fixture() })]);
        s
    }),
];

pub fn scene(name: &str) -> Option<State> {
    SCENES.iter().find(|(n, _)| *n == name).map(|(_, f)| f())
}
