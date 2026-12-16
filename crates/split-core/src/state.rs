//! Everything the UI draws. Plain data: no clocks, no I/O, no platform types.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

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
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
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
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Text {
    pub from: String,
    pub body: String,
    pub at: f64,
    /// Sent by the phone's owner (right-hand bubble).
    pub mine: bool,
}

/// The last weight and reps logged for one lift on one day of the split.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LastSet {
    pub load: f32,
    pub reps: u8,
}

/// What survives restarts; the only thing persisted.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Career {
    /// Index of the day the split expects next.
    #[serde(alias = "next_mission")]
    pub next_day: usize,
    /// Last load used per lift id, across days.
    pub loads: BTreeMap<String, f32>,
    /// Last weight and reps per `"<day>/<lift>"`, so a set is prefilled from last time.
    pub last: BTreeMap<String, LastSet>,
    /// Newest last.
    pub runs: Vec<Run>,
    /// The coach thread, newest last.
    pub texts: Vec<Text>,
    /// Texts not yet seen in the Texts app.
    pub unread: u32,
    pub skin: Skin,
}

/// The key a day's lift is remembered by.
pub fn slot_key(day: &Day, e: &Exercise) -> String {
    format!("{}/{}", day.number, e.id)
}

impl Career {
    pub fn last_run_at(&self) -> Option<f64> {
        self.runs.iter().map(|r| r.ended_at).fold(None, |a, t| Some(a.map_or(t, |a: f64| a.max(t))))
    }

    /// Weight and reps to prefill: last time on this day, else this lift's
    /// last load with today's prescribed reps, else the starting load.
    pub fn prefill(&self, day: &Day, e: &Exercise) -> (f32, u8) {
        if let Some(l) = self.last.get(&slot_key(day, e)) {
            return (l.load, l.reps);
        }
        (self.loads.get(e.id).copied().unwrap_or(e.start_lb), e.reps)
    }

    pub fn total_volume(&self) -> f64 {
        self.runs.iter().fold(0.0, |a, r| a + r.volume_lb)
    }

    pub fn total_sets(&self) -> u32 {
        self.runs.iter().map(|r| r.sets).sum()
    }

    /// Sessions finished in the seven days before `now`.
    pub fn sessions_this_week(&self, now: f64) -> usize {
        self.runs.iter().filter(|r| now - r.ended_at < 7.0 * DAY).count()
    }

    /// Append an incoming text and count it unread.
    pub fn text(&mut self, from: &str, body: String, at: f64) {
        self.texts.push(Text { from: from.into(), body, at, mine: false });
        self.unread += 1;
        let extra = self.texts.len().saturating_sub(60);
        self.texts.drain(..extra);
    }
}

/// One finished session.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Run {
    #[serde(alias = "mission")]
    pub day: usize,
    pub started_at: f64,
    pub ended_at: f64,
    pub sets: u32,
    pub reps: u32,
    pub volume_lb: f64,
    pub energy_kcal: f64,
}

impl Run {
    pub fn minutes(&self) -> f64 {
        ((self.ended_at - self.started_at) / 60.0).max(0.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SetLog {
    pub exercise: usize,
    pub load: f32,
    pub reps: u8,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rest {
    pub started_at: f64,
    pub ends_at: f64,
}

/// Today's session in the Gym app.
#[derive(Clone, Debug, PartialEq)]
pub struct Session {
    pub day: usize,
    pub started_at: f64,
    /// Index into the day's exercises.
    pub exercise: usize,
    /// Sets already done of the current exercise.
    pub set: u8,
    pub load: f32,
    pub reps: u8,
    pub log: Vec<SetLog>,
    pub rest: Option<Rest>,
}

impl Session {
    /// A fresh session on `day`, prefilled from last time.
    pub fn start(career: &Career, day: usize, now: f64) -> Self {
        let day = day % program::DAYS.len();
        let d = program::day(day);
        let (load, reps) = career.prefill(d, &d.exercises[0]);
        Session { day, started_at: now, exercise: 0, set: 0, load, reps, log: Vec::new(), rest: None }
    }

    pub fn plan(&self) -> &'static Day {
        program::day(self.day)
    }

    pub fn current(&self) -> &'static Exercise {
        let ex = self.plan().exercises;
        &ex[self.exercise.min(ex.len() - 1)]
    }

    pub fn sets_done(&self) -> u32 {
        self.log.len() as u32
    }

    pub fn volume(&self) -> f64 {
        self.log.iter().map(|s| f64::from(s.load) * f64::from(s.reps)).sum()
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
    pub career: Career,
    /// Today's session. `None` only on Summary, between sessions.
    pub session: Option<Session>,
    pub last_run: Option<Run>,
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
    pub fn new(career: Career, now: f64) -> Self {
        let session = Session::start(&career, career.next_day, now);
        let mut s = State {
            screen: Screen::Gym,
            now,
            career,
            session: Some(session),
            last_run: None,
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
        let body = if self.career.texts.is_empty() && self.career.runs.is_empty() {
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
        let since_run = self.career.last_run_at()?;
        let already = self.career.texts.last().is_some_and(|t| t.at > since_run + DAY);
        (days >= 2 && !already).then(|| crate::copy::COACH_ABSENT[(days.min(5) - 2) as usize].to_string())
    }

    /// A text arrives: it goes in the thread and pops a banner.
    pub fn receive(&mut self, from: &str, body: String) {
        self.notice = Some(Notice { from: from.into(), body: body.clone(), until: self.now + NOTICE_SECS });
        self.career.text(from, body, self.now);
    }

    /// Whole days since the last session (0 for a brand-new phone).
    pub fn days_off(&self) -> u64 {
        self.career.last_run_at().map_or(0, |t| ((self.now - t) / DAY).floor().max(0.0) as u64)
    }

    /// The phone's clock, like "TUE 18:00".
    pub fn clock(&self) -> String {
        let t = (self.now + self.utc_offset).max(0.0) as u64;
        let (days, secs) = (t / 86_400, t % 86_400);
        // 1 Jan 1970 was a Thursday.
        let day = ["THU", "FRI", "SAT", "SUN", "MON", "TUE", "WED"][(days % 7) as usize];
        format!("{day} {:02}:{:02}", secs / 3600, secs % 3600 / 60)
    }

    /// HUD stars: one per day off, capped at five.
    pub fn wanted(&self) -> u8 {
        self.days_off().min(5) as u8
    }
}

impl Default for State {
    fn default() -> Self {
        State::new(Career::default(), crate::scenes::T0)
    }
}
