//! `update(state, intent) -> effects`: the only place state changes.
//!
//! Intents come from taps (the Rune view) and from the host (HealthKit
//! answers, clock ticks). Effects are descriptions of work for an adapter to
//! perform: persist, talk to HealthKit, buzz. The core performs none of it,
//! which is why every screen state is a plain value a test can build.

use serde::{Deserialize, Serialize};

use crate::copy::{COACH, COACH_DONE, pick};
use crate::program::{self, DAYS};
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

fn persist(s: &State) -> Effect {
    Effect::Persist { career: s.career.clone() }
}

pub fn update(s: &mut State, intent: Intent) -> Vec<Effect> {
    match intent {
        Intent::Tick(now) => tick(s, now),
        Intent::Home => go(s, Screen::Home),
        Intent::Open(app) => open(s, app),
        Intent::PickDay(i) => pick_day(s, i),
        Intent::LoadStep(d) => with_session(s, |w| w.load = (w.load + d).clamp(0.0, 1500.0)),
        Intent::RepsStep(d) => with_session(s, |w| w.reps = (i16::from(w.reps) + i16::from(d)).clamp(1, 99) as u8),
        Intent::LogSet => log_set(s),
        Intent::UndoSet => undo_set(s),
        Intent::SkipRest => end_rest(s),
        Intent::ExtendRest => with_session(s, |w| {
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
            s.career.skin = skin;
            vec![buzz(Buzz::Step), persist(s)]
        }
        Intent::ConnectHealth => connect_health(s),
        Intent::OpenHealthSettings => vec![Effect::OpenSettings],
        Intent::Host(event) => host(s, event),
    }
}

fn reply(s: &mut State, i: usize) -> Vec<Effect> {
    let body = crate::copy::REPLIES[i % crate::copy::REPLIES.len()].to_string();
    s.career.texts.push(Text { from: "Me".into(), body, at: s.now, mine: true });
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
            if s.session.is_none() {
                s.session = Some(Session::start(&s.career, s.career.next_day, s.now));
            }
            go(s, Screen::Gym)
        }
        App::Texts => {
            s.career.unread = 0;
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
    let due = s.session.as_ref().and_then(|w| w.rest).is_some_and(|r| now >= r.ends_at);
    if due {
        end_rest(s)
    } else {
        vec![]
    }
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

/// Switch days. Once a set is logged the day is locked in: finish it first.
fn pick_day(s: &mut State, i: usize) -> Vec<Effect> {
    let i = i % DAYS.len();
    let locked = s.session.as_ref().is_some_and(|w| !w.log.is_empty() && w.day != i);
    if locked {
        return vec![buzz(Buzz::Warning)];
    }
    if s.session.as_ref().is_none_or(|w| w.day != i) {
        s.session = Some(Session::start(&s.career, i, s.now));
    }
    vec![buzz(Buzz::Tap)]
}

fn log_set(s: &mut State) -> Vec<Effect> {
    let now = s.now;
    let Some(w) = s.session.as_mut() else { return vec![] };
    w.rest = None;
    let day = w.plan();
    let ex = w.current();
    w.log.push(SetLog { exercise: w.exercise, load: w.load, reps: w.reps });
    s.career.loads.insert(ex.id.to_string(), w.load);
    s.career.last.insert(slot_key(day, ex), LastSet { load: w.load, reps: w.reps });
    w.set += 1;
    if w.set >= ex.sets && !advance_exercise(w, &s.career) {
        return finish(s);
    }
    w.rest = Some(Rest { started_at: now, ends_at: now + f64::from(ex.rest_secs) });
    // Weights are career data: save them now, not only when the session ends.
    vec![buzz(Buzz::Set), persist(s)]
}

/// Move to the next exercise; false when the day has none left.
fn advance_exercise(w: &mut Session, career: &Career) -> bool {
    let day = w.plan();
    if w.exercise + 1 >= day.exercises.len() {
        return false;
    }
    w.exercise += 1;
    w.set = 0;
    (w.load, w.reps) = career.prefill(day, &day.exercises[w.exercise]);
    true
}

fn undo_set(s: &mut State) -> Vec<Effect> {
    let Some(w) = s.session.as_mut() else { return vec![] };
    let Some(last) = w.log.pop() else { return vec![] };
    w.exercise = last.exercise;
    w.set = w.log.iter().filter(|l| l.exercise == last.exercise).count() as u8;
    w.load = last.load;
    w.reps = last.reps;
    w.rest = None;
    vec![buzz(Buzz::Step)]
}

fn end_rest(s: &mut State) -> Vec<Effect> {
    match s.session.as_mut().and_then(|w| w.rest.take()) {
        Some(_) => vec![buzz(Buzz::Warning)],
        None => vec![],
    }
}

/// A coarse, honest estimate for HealthKit: ~6 kcal/min of resistance
/// training plus a little for the work itself.
pub fn energy_kcal(minutes: f64, volume_lb: f64) -> f64 {
    (minutes * 6.0 + volume_lb * 0.002).round()
}

fn finish(s: &mut State) -> Vec<Effect> {
    if s.session.as_ref().is_none_or(|w| w.log.is_empty()) {
        return vec![];
    }
    let Some(w) = s.session.take() else { return vec![] };
    let ended_at = s.now.max(w.started_at);
    let volume = w.volume();
    let run = Run {
        day: w.day,
        started_at: w.started_at,
        ended_at,
        sets: w.sets_done(),
        reps: w.log.iter().map(|l| u32::from(l.reps)).sum(),
        volume_lb: volume,
        energy_kcal: energy_kcal((ended_at - w.started_at) / 60.0, volume),
    };
    s.career.next_day = (run.day + 1) % DAYS.len();
    s.career.runs.push(run.clone());
    let line = pick(&COACH_DONE, u64::from(run.sets) + s.career.runs.len() as u64)
        .replace("{sets}", &run.sets.to_string())
        .replace("{lb}", &format!("{:.0}", run.volume_lb));
    s.receive(COACH, line);
    s.screen = Screen::Summary;
    let mut fx = vec![buzz(Buzz::Success), buzz(Buzz::Notify), persist(s)];
    fx.extend(save_workout(s, &run));
    s.last_run = Some(run);
    fx
}

fn next_day(s: &mut State) -> Vec<Effect> {
    s.session = Some(Session::start(&s.career, s.career.next_day, s.now));
    s.save = SaveStatus::Idle;
    go(s, Screen::Gym)
}

fn save_workout(s: &mut State, run: &Run) -> Option<Effect> {
    if s.health != HealthAccess::Authorized {
        s.save = SaveStatus::Skipped;
        return None;
    }
    s.save = SaveStatus::Saving;
    Some(Effect::SaveWorkout {
        workout: WorkoutExport {
            title: format!("{}: {}", crate::brand::APP_NAME, program::day(run.day).title()),
            start: run.started_at,
            end: run.ended_at,
            kcal: run.energy_kcal,
            sets: run.sets,
            reps: run.reps,
            volume_lb: run.volume_lb,
        },
    })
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
    }
}

fn workout_saved(s: &mut State, ok: bool, message: String) -> Vec<Effect> {
    // Only the session currently waiting on HealthKit takes the answer.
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
