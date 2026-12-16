//! `update(state, intent) -> effects`: the only place state changes.
//!
//! Intents come from taps (the Rune view) and from the host (HealthKit
//! answers, clock ticks). Effects are descriptions of work for an adapter to
//! perform: persist, talk to HealthKit, buzz. The core performs none of it,
//! which is why every screen state is a plain value a test can build.

use serde::{Deserialize, Serialize};

use crate::copy::{COACH, COACH_DONE, pick};
use crate::log::{HealthSync, Session, TrainingLog};
use crate::program::DAYS;
use crate::state::*;

#[derive(Clone, Debug, PartialEq)]
pub enum Intent {
    /// The adapter's clock. Drives the rest timer, banners and the HUD.
    Tick(f64),
    /// The phone's home button: back to the app grid.
    Home,
    Open(App),
    /// Switch the Gym app to another day of the split (only before the first set).
    PickDay(usize),
    LoadStep(f32),
    RepsStep(i8),
    /// The one-tap action: log the prefilled set and start the rest timer.
    /// During a rest it ends the rest and logs the next set.
    LogSet,
    /// Take back the last set (no confirmation dialogs anywhere; undo instead).
    UndoSet,
    SkipRest,
    ExtendRest,
    /// End today's session and save it. Does nothing before the first set.
    Finish,
    /// From the saved-session screen to the next day in Gym.
    NextDay,
    DismissNotice,
    /// Send one of the pre-written replies in the coach thread.
    Reply(usize),
    SetSkin(Skin),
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
    /// The phone's time zone, as seconds east of UTC.
    Clock { utc_offset: f64 },
    /// An agent changed the log on disk (a Shortcuts action): take its copy.
    Log { log: Box<TrainingLog> },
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
    /// A text arrived.
    Notify,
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
    /// Write the training log to disk.
    Persist { log: TrainingLog },
    RequestHealthAccess,
    ReadHealth,
    SaveWorkout { workout: WorkoutExport },
    OpenSettings,
    Haptic { buzz: Buzz },
}

fn buzz(b: Buzz) -> Effect {
    Effect::Haptic { buzz: b }
}

fn persist(s: &State) -> Effect {
    Effect::Persist { log: s.log.clone() }
}

pub fn update(s: &mut State, intent: Intent) -> Vec<Effect> {
    match intent {
        Intent::Tick(now) => tick(s, now),
        Intent::Home => go(s, Screen::Home),
        Intent::Open(app) => open(s, app),
        Intent::PickDay(i) => pick_day(s, i),
        Intent::LoadStep(d) => with_gym(s, |w| w.load = (w.load + d).clamp(0.0, 1500.0)),
        Intent::RepsStep(d) => with_gym(s, |w| w.reps = (i16::from(w.reps) + i16::from(d)).clamp(1, 99) as u8),
        Intent::LogSet => log_set(s),
        Intent::UndoSet => undo_set(s),
        Intent::SkipRest => end_rest(s),
        Intent::ExtendRest => with_gym(s, |w| {
            if let Some(r) = w.rest.as_mut() {
                r.ends_at += 30.0;
            }
        }),
        Intent::Finish => finish(s),
        Intent::NextDay => next_day(s),
        Intent::DismissNotice => {
            s.notice = None;
            vec![]
        }
        Intent::Reply(i) => reply(s, i),
        Intent::SetSkin(skin) => {
            s.log.skin = skin;
            vec![buzz(Buzz::Step), persist(s)]
        }
        Intent::ConnectHealth => connect_health(s),
        Intent::OpenHealthSettings => vec![Effect::OpenSettings],
        Intent::Host(event) => host(s, event),
    }
}

fn reply(s: &mut State, i: usize) -> Vec<Effect> {
    let body = crate::copy::REPLIES[i % crate::copy::REPLIES.len()].to_string();
    s.log.texts.push(Text { from: "Me".into(), body, at: s.now, mine: true });
    vec![buzz(Buzz::Tap), persist(s)]
}

fn go(s: &mut State, screen: Screen) -> Vec<Effect> {
    s.screen = screen;
    vec![buzz(Buzz::Tap)]
}

fn open(s: &mut State, app: App) -> Vec<Effect> {
    s.focus = app;
    match app {
        App::Skins => go(s, Screen::Skins),
        App::Gym => {
            if s.gym.is_none() {
                s.gym = Some(Gym::new(&s.log));
            }
            go(s, Screen::Gym)
        }
        App::Texts => {
            s.log.unread = 0;
            s.notice = None;
            let mut fx = go(s, Screen::Texts);
            fx.push(persist(s));
            fx
        }
        App::Record => go(s, Screen::Record),
        App::Health => {
            let mut fx = go(s, Screen::Health);
            if s.health == HealthAccess::Authorized {
                fx.push(Effect::ReadHealth);
            }
            fx
        }
    }
}

fn tick(s: &mut State, now: f64) -> Vec<Effect> {
    s.now = now;
    if s.notice.as_ref().is_some_and(|n| now >= n.until) {
        s.notice = None;
    }
    let due = s.gym.as_ref().and_then(|w| w.rest).is_some_and(|r| now >= r.ends_at);
    if due {
        end_rest(s)
    } else {
        vec![]
    }
}

fn with_gym(s: &mut State, f: impl FnOnce(&mut Gym)) -> Vec<Effect> {
    match s.gym.as_mut() {
        Some(w) => {
            f(w);
            vec![buzz(Buzz::Step)]
        }
        None => vec![],
    }
}

/// Switch days. Once a set is logged the day is locked in: finish it first.
fn pick_day(s: &mut State, i: usize) -> Vec<Effect> {
    let day = (i % DAYS.len()) as u8 + 1;
    if day == s.log.current_day() {
        return vec![buzz(Buzz::Tap)];
    }
    if s.log.pick_day(day).is_err() {
        return vec![buzz(Buzz::Warning)];
    }
    s.gym = Some(Gym::new(&s.log));
    vec![buzz(Buzz::Tap), persist(s)]
}

/// The one tap: log the set through the training log's API, then start the
/// rest it prescribes. The day's last set finishes the session.
fn log_set(s: &mut State) -> Vec<Effect> {
    let Some(g) = s.gym.as_ref() else { return vec![] };
    let logged = s.log.log_set(s.now, Some(g.load), Some(g.reps));
    if let Some(done) = logged.finished {
        return finished(s, done);
    }
    let mut g = Gym::new(&s.log);
    g.rest = logged.rest_until.map(|ends_at| Rest { started_at: s.now, ends_at });
    s.gym = Some(g);
    vec![buzz(Buzz::Set), persist(s)]
}

fn undo_set(s: &mut State) -> Vec<Effect> {
    let Ok(set) = s.log.undo_set() else { return vec![] };
    s.gym = Some(Gym { load: set.load, reps: set.reps, rest: None });
    vec![buzz(Buzz::Step), persist(s)]
}

fn end_rest(s: &mut State) -> Vec<Effect> {
    match s.gym.as_mut().and_then(|w| w.rest.take()) {
        Some(_) => vec![buzz(Buzz::Warning)],
        None => vec![],
    }
}

fn finish(s: &mut State) -> Vec<Effect> {
    match s.log.finish(s.now) {
        Ok(done) => finished(s, done),
        Err(_) => vec![],
    }
}

/// A session just finished: the coach texts, Summary shows it, Health gets it.
fn finished(s: &mut State, done: Session) -> Vec<Effect> {
    s.gym = None;
    let sets = done.sets.len() as u64;
    let line = pick(&COACH_DONE, sets + s.log.sessions.len() as u64)
        .replace("{sets}", &sets.to_string())
        .replace("{lb}", &format!("{:.0}", done.volume_lb()));
    s.receive(COACH, line);
    s.screen = Screen::Summary;
    let save = save_workout(s, &done);
    let mut fx = vec![buzz(Buzz::Success), buzz(Buzz::Notify), persist(s)];
    fx.extend(save);
    s.last = Some(done);
    fx
}

fn next_day(s: &mut State) -> Vec<Effect> {
    s.gym = Some(Gym::new(&s.log));
    s.save = SaveStatus::Idle;
    go(s, Screen::Gym)
}

fn save_workout(s: &mut State, done: &Session) -> Option<Effect> {
    if s.health != HealthAccess::Authorized {
        s.save = SaveStatus::Skipped;
        return None;
    }
    s.save = SaveStatus::Saving;
    set_health(s, done.started_at, HealthSync::Pending);
    Some(Effect::SaveWorkout {
        workout: WorkoutExport {
            title: format!("{}: {}", crate::brand::APP_NAME, done.plan().title()),
            start: done.started_at,
            end: done.ended_at.unwrap_or(done.started_at),
            kcal: done.energy_kcal,
            sets: done.sets.len() as u32,
            reps: done.reps(),
            volume_lb: done.volume_lb(),
        },
    })
}

/// Record Health sync state on the finished session that started at `started_at`.
fn set_health(s: &mut State, started_at: f64, sync: HealthSync) {
    if let Some(done) = s.log.sessions.iter_mut().rev().find(|x| x.started_at == started_at) {
        done.health = sync;
    }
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
        HostEvent::Clock { utc_offset } => {
            s.utc_offset = utc_offset;
            vec![]
        }
        HostEvent::WorkoutSaved { ok, message } => workout_saved(s, ok, message),
        HostEvent::Log { log } => reload(s, *log),
    }
}

/// Take the log an agent wrote. The Gym app follows it, keeping a running rest.
fn reload(s: &mut State, log: TrainingLog) -> Vec<Effect> {
    s.log = log;
    if s.gym.is_some() {
        let mut g = Gym::new(&s.log);
        g.rest = s.log.rest().filter(|&(_, end)| end > s.now).map(|(started_at, ends_at)| Rest { started_at, ends_at });
        s.gym = Some(g);
    }
    vec![]
}

fn workout_saved(s: &mut State, ok: bool, message: String) -> Vec<Effect> {
    // The log records the answer even if the Summary screen has moved on.
    let pending = s.log.sessions.iter().rev().find(|x| x.health == HealthSync::Pending).map(|x| x.started_at);
    if let Some(started) = pending.filter(|_| s.save != SaveStatus::Saving) {
        set_health(s, started, if ok { HealthSync::Saved } else { HealthSync::Failed });
        return vec![persist(s)];
    }
    // Only the session currently waiting on HealthKit updates the screen.
    if s.save != SaveStatus::Saving {
        return vec![];
    }
    let started = s.last.as_ref().map_or(f64::NAN, |l| l.started_at);
    if ok {
        s.save = SaveStatus::Saved;
        set_health(s, started, HealthSync::Saved);
        vec![buzz(Buzz::Success), Effect::ReadHealth, persist(s)]
    } else {
        s.save = SaveStatus::Failed(message);
        set_health(s, started, HealthSync::Failed);
        vec![buzz(Buzz::Warning), persist(s)]
    }
}
