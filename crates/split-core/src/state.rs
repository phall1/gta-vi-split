//! Everything the UI draws. Plain data: no clocks, no I/O, no platform types.

use serde::{Deserialize, Serialize};

use crate::log::{Session, TrainingLog};
use crate::program::{self, Day, Exercise};

pub const DAY: f64 = 86_400.0;

/// How long an in-game notification banner stays up.
pub const NOTICE_SECS: f64 = 4.0;

/// The in-game phone's screens. Home is the app grid; every app is one tap
/// from it and one tap back. The phone boots straight into Gym.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    /// The phone's home screen: wallpaper, HUD and the app grid.
    Home,
    /// Today's lift: weight, reps, LOG SET and the rest timer.
    Gym,
    /// A finished session, saved.
    Summary,
    /// Text threads: the coach.
    Texts,
    /// Past sessions and totals.
    Record,
    /// HealthKit: connect, denied, unavailable, or your numbers.
    Health,
    /// Phone skins.
    Skins,
}

/// An app on the home grid, in grid order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum App {
    Gym,
    Texts,
    Record,
    Health,
    Skins,
}

impl App {
    pub const ALL: [App; 5] = [App::Gym, App::Texts, App::Record, App::Health, App::Skins];
}

/// The phone's look. Changes the shell, wallpaper and icons, never the features.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub enum Skin {
    /// Glossy early-smartphone: graphite body, silver rim, shiny icons.
    #[default]
    Chrome,
    /// Coloured plastic: coral shell, warm wallpaper, flat washed icons.
    CandyShell,
    /// Flat blocks on black.
    Tile,
}

impl Skin {
    pub const ALL: [Skin; 3] = [Skin::Chrome, Skin::CandyShell, Skin::Tile];

    pub fn name(self) -> &'static str {
        match self {
            Skin::Chrome => "Chrome",
            Skin::CandyShell => "Candy Shell",
            Skin::Tile => "Tile",
        }
    }
}

/// One text message in a thread.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default)]
pub struct Text {
    pub from: String,
    pub body: String,
    pub at: f64,
    /// Sent by the phone's owner (right-hand bubble).
    pub mine: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rest {
    pub started_at: f64,
    pub ends_at: f64,
}

/// The Gym app's own state: the steppers' values for the next set and the
/// rest timer. Where you are in the day lives in the training log.
#[derive(Clone, Debug, PartialEq)]
pub struct Gym {
    pub load: f32,
    pub reps: u8,
    pub rest: Option<Rest>,
}

impl Gym {
    /// Prefilled from the log's next set.
    pub fn new(log: &TrainingLog) -> Self {
        let next = log.today().next;
        Gym { load: next.load, reps: next.reps, rest: None }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum HealthAccess {
    /// Never asked.
    #[default]
    Unknown,
    /// The system sheet is up.
    Requesting,
    Authorized,
    /// The person said no (or HealthKit refuses writes).
    Denied,
    /// No HealthKit here (an iPad without Health, or a macOS headless run).
    Unavailable,
}

/// A workout read back from HealthKit (written by us or by anything else).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HealthWorkout {
    pub name: String,
    pub start: f64,
    pub minutes: f64,
    pub kcal: f64,
    pub ours: bool,
}

/// What the host read from HealthKit. Every field is optional because any
/// type can be individually denied or simply empty.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HealthData {
    pub workouts: Vec<HealthWorkout>,
    pub heart_rate_bpm: Option<f64>,
    pub resting_hr_bpm: Option<f64>,
    pub active_kcal_today: Option<f64>,
    pub body_mass_kg: Option<f64>,
    pub steps_today: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum SaveStatus {
    #[default]
    Idle,
    Saving,
    Saved,
    /// HealthKit was off, so nothing was written.
    Skipped,
    Failed(String),
}

/// An in-game notification banner across the top of the phone.
#[derive(Clone, Debug, PartialEq)]
pub struct Notice {
    pub from: String,
    pub body: String,
    pub until: f64,
}

/// The whole app.
#[derive(Clone, Debug, PartialEq)]
pub struct State {
    pub screen: Screen,
    /// Unix seconds, supplied by `Intent::Tick`. The core never reads a clock.
    pub now: f64,
    /// The spine: everything persisted. Changed only through its own API.
    pub log: TrainingLog,
    /// The Gym app's steppers and rest timer. `None` only on Summary.
    pub gym: Option<Gym>,
    /// The session the Summary screen shows.
    pub last: Option<Session>,
    pub notice: Option<Notice>,
    /// Seconds east of UTC, from the host, for the phone's clock.
    pub utc_offset: f64,
    /// The app the home screen's selection ring is on.
    pub focus: App,
    pub health: HealthAccess,
    pub health_data: Option<HealthData>,
    pub save: SaveStatus,
}

impl State {
    /// Cold launch: the phone wakes up in Gym on today's lift.
    pub fn new(log: TrainingLog, now: f64) -> Self {
        let mut gym = Gym::new(&log);
        // A session left open (app killed, or logged from a Shortcut) carries on.
        gym.rest = log.rest().filter(|&(_, end)| end > now).map(|(started_at, ends_at)| Rest { started_at, ends_at });
        let mut s = State {
            screen: Screen::Gym,
            now,
            log,
            gym: Some(gym),
            last: None,
            notice: None,
            utc_offset: 0.0,
            focus: App::Gym,
            health: HealthAccess::Unknown,
            health_data: None,
            save: SaveStatus::Idle,
        };
        s.greet();
        s
    }

    /// The coach texts on a first launch, and once per absence of two or more days.
    fn greet(&mut self) {
        let body = if self.log.texts.is_empty() && self.log.sessions.is_empty() && self.log.open.is_none() {
            Some(crate::copy::COACH_HELLO.to_string())
        } else {
            self.absence_text()
        };
        if let Some(body) = body {
            self.receive(crate::copy::COACH, body);
        }
    }

    fn absence_text(&self) -> Option<String> {
        let days = self.days_off();
        let since_run = self.log.last_session_at()?;
        let already = self.log.texts.last().is_some_and(|t| t.at > since_run + DAY);
        (days >= 2 && !already).then(|| crate::copy::COACH_ABSENT[(days.min(5) - 2) as usize].to_string())
    }

    /// A text arrives: it goes in the thread and pops a banner.
    pub fn receive(&mut self, from: &str, body: String) {
        self.notice = Some(Notice { from: from.into(), body: body.clone(), until: self.now + NOTICE_SECS });
        self.log.text(from, body, self.now);
    }

    /// Whole days since the last session (0 for a brand-new phone).
    pub fn days_off(&self) -> u64 {
        self.log.last_session_at().map_or(0, |t| ((self.now - t) / DAY).floor().max(0.0) as u64)
    }

    /// The phone's clock, like "TUE 18:00".
    pub fn clock(&self) -> String {
        let t = (self.now + self.utc_offset).max(0.0) as u64;
        let (days, secs) = (t / 86_400, t % 86_400);
        // 1 Jan 1970 was a Thursday.
        let day = ["THU", "FRI", "SAT", "SUN", "MON", "TUE", "WED"][(days % 7) as usize];
        format!("{day} {:02}:{:02}", secs / 3600, secs % 3600 / 60)
    }

    /// Today's day of the split.
    pub fn plan(&self) -> &'static Day {
        program::by_number(self.log.current_day())
    }

    /// (exercise index, sets done of it) in today's session.
    pub fn position(&self) -> (usize, u8) {
        self.log.open.as_ref().and_then(Session::position).unwrap_or((0, 0))
    }

    pub fn current(&self) -> &'static Exercise {
        &self.plan().exercises[self.position().0]
    }

    pub fn sets_done(&self) -> u32 {
        self.log.open.as_ref().map_or(0, |o| o.sets.len() as u32)
    }

    /// HUD stars: one per day off, capped at five.
    pub fn wanted(&self) -> u8 {
        self.days_off().min(5) as u8
    }
}

impl Default for State {
    fn default() -> Self {
        State::new(TrainingLog::default(), crate::scenes::T0)
    }
}
