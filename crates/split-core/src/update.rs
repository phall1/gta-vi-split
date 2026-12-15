//! `update(state, intent) -> effects`: the only place state changes.
//!
//! Intents come from taps (the Rune view) and from the host (HealthKit
//! answers, clock ticks). Effects are descriptions of work for an adapter to
//! perform: persist, talk to HealthKit, buzz. The core performs none of it,
//! which is why every screen state is a plain value a test can build.

use serde::{Deserialize, Serialize};

use crate::program::{self, MISSIONS};
use crate::state::*;

#[derive(Clone, Debug, PartialEq)]
pub enum Intent {
    /// The adapter's clock. Drives the rest timer and the wanted level.
    Tick(f64),
    StartGame,
    OpenPhone,
    OpenMissions,
    OpenRapSheet,
    OpenHealth,
    Select(usize),
    StartMission,
    LoadStep(f32),
    RepsStep(i8),
    CompleteSet,
    SkipRest,
    ExtendRest,
    FinishEarly,
    BailAsk,
    BailCancel,
    BailConfirm,
    /// Leave MISSION PASSED / WASTED.
    Continue,
    NextStation,
    NextTip,
    ConnectHealth,
    OpenHealthSettings,
    Host(HostEvent),
}

/// What the native host reports back.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum HostEvent {
    HealthAccess { access: HealthAccess },
    HealthData { data: HealthData },
    WorkoutSaved { ok: bool, message: String },
}

/// Haptics by meaning; the adapter maps them to the platform.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Buzz {
    Tap,
    Step,
    Set,
    Success,
    Warning,
    Failure,
}

/// The workout we hand to HealthKit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkoutExport {
    pub title: String,
    pub start: f64,
    pub end: f64,
    pub kcal: f64,
    pub sets: u32,
    pub reps: u32,
    pub volume_lb: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Effect {
    Persist { career: Career },
    RequestHealthAccess,
    ReadHealth,
    SaveWorkout { workout: WorkoutExport },
    OpenSettings,
    Haptic { buzz: Buzz },
}

fn buzz(b: Buzz) -> Effect {
    Effect::Haptic { buzz: b }
}

pub fn update(s: &mut State, intent: Intent) -> Vec<Effect> {
    match intent {
        Intent::Tick(now) => tick(s, now),
        Intent::StartGame | Intent::OpenPhone => go(s, Screen::Phone),
        Intent::OpenMissions => go(s, Screen::Missions),
        Intent::OpenRapSheet => go(s, Screen::RapSheet),
        Intent::OpenHealth => open_health(s),
        Intent::Select(i) => select(s, i),
        Intent::StartMission => start_mission(s),
        Intent::LoadStep(d) => with_session(s, |w| w.load = (w.load + d).clamp(0.0, 1500.0)),
        Intent::RepsStep(d) => with_session(s, |w| w.reps = (i16::from(w.reps) + i16::from(d)).clamp(1, 99) as u8),
        Intent::CompleteSet => complete_set(s),
        Intent::SkipRest => end_rest(s),
        Intent::ExtendRest => with_session(s, |w| {
            if let Some(r) = w.rest.as_mut() {
                r.ends_at += 30.0;
            }
        }),
        Intent::FinishEarly => finish_early(s),
        Intent::BailAsk => set_bail(s, true),
        Intent::BailCancel => set_bail(s, false),
        Intent::BailConfirm => bail(s),
        Intent::Continue => go(s, Screen::Phone),
        Intent::NextStation => next_station(s),
        Intent::NextTip => {
            s.tip = (s.tip + 1) % crate::copy::LOADING_TIPS.len();
            vec![]
        }
        Intent::ConnectHealth => connect_health(s),
        Intent::OpenHealthSettings => vec![Effect::OpenSettings],
        Intent::Host(event) => host(s, event),
    }
}

fn go(s: &mut State, screen: Screen) -> Vec<Effect> {
    s.screen = screen;
    vec![buzz(Buzz::Tap)]
}

fn tick(s: &mut State, now: f64) -> Vec<Effect> {
    s.now = now;
    let due = s.session.as_ref().and_then(|w| w.rest).is_some_and(|r| now >= r.ends_at);
    if due { end_rest(s) } else { vec![] }
}

fn with_session(s: &mut State, f: impl FnOnce(&mut Session)) -> Vec<Effect> {
    match s.session.as_mut() {
        Some(w) => {
            f(w);
            vec![buzz(Buzz::Step)]
        }
        None => vec![],
    }
}

fn select(s: &mut State, i: usize) -> Vec<Effect> {
    s.selected = i % MISSIONS.len();
    s.screen = Screen::Briefing;
    vec![buzz(Buzz::Tap)]
}

fn start_mission(s: &mut State) -> Vec<Effect> {
    let mission = program::mission(s.selected);
    let first = &mission.exercises[0];
    s.session = Some(Session {
        mission: s.selected,
        started_at: s.now,
        exercise: 0,
        set: 0,
        load: s.career.load_for(first),
        reps: first.reps,
        log: Vec::new(),
        rest: None,
        confirm_bail: false,
    });
    s.save = SaveStatus::Idle;
    s.screen = Screen::Workout;
    vec![buzz(Buzz::Success)]
}

fn complete_set(s: &mut State) -> Vec<Effect> {
    let Some(w) = s.session.as_mut() else { return vec![] };
    if w.rest.is_some() {
        return vec![];
    }
    let ex = w.current();
    w.log.push(SetLog { exercise: w.exercise, load: w.load, reps: w.reps });
    s.career.loads.insert(ex.id.to_string(), w.load);
    w.set += 1;
    if w.set >= ex.sets && !advance_exercise(w, &s.career) {
        return pass(s);
    }
    w.rest = Some(Rest { started_at: s.now, ends_at: s.now + f64::from(ex.rest_secs) });
    // Loads are career data: save them now, not only when the mission ends.
    vec![buzz(Buzz::Set), Effect::Persist { career: s.career.clone() }]
}

/// Move to the next exercise; false when the mission has none left.
fn advance_exercise(w: &mut Session, career: &Career) -> bool {
    let exercises = w.mission().exercises;
    if w.exercise + 1 >= exercises.len() {
        return false;
    }
    w.exercise += 1;
    w.set = 0;
    let next = &exercises[w.exercise];
    w.load = career.load_for(next);
    w.reps = next.reps;
    true
}

fn end_rest(s: &mut State) -> Vec<Effect> {
    match s.session.as_mut().and_then(|w| w.rest.take()) {
        Some(_) => vec![buzz(Buzz::Warning)],
        None => vec![],
    }
}

fn finish_early(s: &mut State) -> Vec<Effect> {
    match &s.session {
        Some(w) if !w.log.is_empty() => pass(s),
        Some(_) => bail(s),
        None => vec![],
    }
}

fn set_bail(s: &mut State, on: bool) -> Vec<Effect> {
    with_session(s, |w| w.confirm_bail = on)
}

/// Cash: one dollar per pound moved, plus a completion bonus.
pub fn payout(volume_lb: f64, sets: u32) -> u64 {
    volume_lb.round() as u64 + u64::from(sets) * 25
}

/// A coarse, honest estimate for HealthKit: ~6 kcal/min of resistance
/// training plus a little for the work itself.
pub fn energy_kcal(minutes: f64, volume_lb: f64) -> f64 {
    (minutes * 6.0 + volume_lb * 0.002).round()
}

fn close_run(s: &mut State, passed: bool) -> Option<Run> {
    let w = s.session.take()?;
    let ended_at = s.now.max(w.started_at);
    let volume = w.volume();
    let minutes = (ended_at - w.started_at) / 60.0;
    let sets = w.sets_done();
    Some(Run {
        mission: w.mission,
        started_at: w.started_at,
        ended_at,
        sets,
        reps: w.log.iter().map(|l| u32::from(l.reps)).sum(),
        volume_lb: volume,
        energy_kcal: energy_kcal(minutes, volume),
        cash: if passed { payout(volume, sets) } else { 0 },
        passed,
    })
}

fn pass(s: &mut State) -> Vec<Effect> {
    let Some(run) = close_run(s, true) else { return vec![] };
    let c = &mut s.career;
    c.cash += run.cash;
    c.respect += 10 + run.sets;
    c.passed += 1;
    c.next_mission = (run.mission + 1) % MISSIONS.len();
    c.runs.push(run.clone());
    s.selected = c.next_mission;
    s.screen = Screen::Passed;
    let mut fx = vec![buzz(Buzz::Success), Effect::Persist { career: s.career.clone() }];
    fx.extend(save_workout(s, &run));
    s.last_run = Some(run);
    fx
}

fn save_workout(s: &mut State, run: &Run) -> Option<Effect> {
    if s.health != HealthAccess::Authorized {
        s.save = SaveStatus::Skipped;
        return None;
    }
    s.save = SaveStatus::Saving;
    Some(Effect::SaveWorkout {
        workout: WorkoutExport {
            title: format!("{}: {}", crate::brand::APP_NAME, program::mission(run.mission).title),
            start: run.started_at,
            end: run.ended_at,
            kcal: run.energy_kcal,
            sets: run.sets,
            reps: run.reps,
            volume_lb: run.volume_lb,
        },
    })
}

fn bail(s: &mut State) -> Vec<Effect> {
    let Some(run) = close_run(s, false) else { return vec![] };
    s.career.wasted += 1;
    s.career.runs.push(run.clone());
    s.last_run = Some(run);
    s.screen = Screen::Wasted;
    vec![buzz(Buzz::Failure), Effect::Persist { career: s.career.clone() }]
}

fn next_station(s: &mut State) -> Vec<Effect> {
    s.station = (s.station + 1) % crate::copy::STATIONS.len();
    s.song = (s.song + 1) % 3;
    vec![buzz(Buzz::Step)]
}

fn open_health(s: &mut State) -> Vec<Effect> {
    s.screen = Screen::Health;
    let mut fx = vec![buzz(Buzz::Tap)];
    if s.health == HealthAccess::Authorized {
        fx.push(Effect::ReadHealth);
    }
    fx
}

fn connect_health(s: &mut State) -> Vec<Effect> {
    if matches!(s.health, HealthAccess::Unavailable | HealthAccess::Requesting) {
        return vec![];
    }
    s.health = HealthAccess::Requesting;
    vec![buzz(Buzz::Tap), Effect::RequestHealthAccess]
}

fn host(s: &mut State, event: HostEvent) -> Vec<Effect> {
    match event {
        // A late launch-time "Unknown" must not cancel a request in flight.
        HostEvent::HealthAccess { access: HealthAccess::Unknown } if s.health == HealthAccess::Requesting => vec![],
        HostEvent::HealthAccess { access } => {
            s.health = access;
            if access == HealthAccess::Authorized { vec![Effect::ReadHealth] } else { vec![] }
        }
        HostEvent::HealthData { data } => {
            s.health_data = Some(data);
            vec![]
        }
        HostEvent::WorkoutSaved { ok, message } => workout_saved(s, ok, message),
    }
}

fn workout_saved(s: &mut State, ok: bool, message: String) -> Vec<Effect> {
    // Only the run currently waiting on HealthKit takes the answer.
    if s.save != SaveStatus::Saving {
        return vec![];
    }
    if ok {
        s.save = SaveStatus::Saved;
        vec![buzz(Buzz::Success), Effect::ReadHealth]
    } else {
        s.save = SaveStatus::Failed(message);
        vec![buzz(Buzz::Warning)]
    }
}
