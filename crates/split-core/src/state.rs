//! Everything the UI draws. Plain data: no clocks, no I/O, no platform types.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::program::{self, Exercise, Mission};

pub const DAY: f64 = 86_400.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    /// Loading screen with a tip.
    Boot,
    /// The in-game phone: the hub.
    Phone,
    /// The mission list.
    Missions,
    /// One mission's briefing before you start.
    Briefing,
    /// Mid-mission: sets, reps, weight, the rest timer and the bail dialog.
    Workout,
    /// MISSION PASSED.
    Passed,
    /// WASTED.
    Wasted,
    /// Your rap sheet: career stats and run history.
    RapSheet,
    /// HealthKit: connect, denied, unavailable, or your numbers.
    Health,
}

/// The career that survives restarts; the only thing persisted.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Career {
    pub cash: u64,
    pub respect: u32,
    pub passed: u32,
    pub wasted: u32,
    /// Index of the mission the crew expects next.
    pub next_mission: usize,
    /// Last load used per exercise id, so the next session starts where you left off.
    pub loads: BTreeMap<String, f32>,
    /// Newest last.
    pub runs: Vec<Run>,
}

impl Career {
    pub fn last_run_at(&self) -> Option<f64> {
        self.runs.iter().filter(|r| r.passed).map(|r| r.ended_at).fold(None, |a, t| Some(a.map_or(t, |a: f64| a.max(t))))
    }

    pub fn load_for(&self, exercise: &Exercise) -> f32 {
        self.loads.get(exercise.id).copied().unwrap_or(exercise.start_lb)
    }

    pub fn total_volume(&self) -> f64 {
        self.runs.iter().map(|r| r.volume_lb).sum()
    }
}

/// One finished (or abandoned) mission.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Run {
    pub mission: usize,
    pub started_at: f64,
    pub ended_at: f64,
    pub sets: u32,
    pub reps: u32,
    pub volume_lb: f64,
    pub energy_kcal: f64,
    pub cash: u64,
    pub passed: bool,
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

/// The mission in progress.
#[derive(Clone, Debug, PartialEq)]
pub struct Session {
    pub mission: usize,
    pub started_at: f64,
    /// Index into the mission's exercises.
    pub exercise: usize,
    /// Sets already done of the current exercise.
    pub set: u8,
    pub load: f32,
    pub reps: u8,
    pub log: Vec<SetLog>,
    pub rest: Option<Rest>,
    pub confirm_bail: bool,
}

impl Session {
    pub fn mission(&self) -> &'static Mission {
        program::mission(self.mission)
    }

    pub fn current(&self) -> &'static Exercise {
        &self.mission().exercises[self.exercise.min(self.mission().exercises.len() - 1)]
    }

    pub fn sets_done(&self) -> u32 {
        self.log.len() as u32
    }

    pub fn volume(&self) -> f64 {
        self.log.iter().map(|s| f64::from(s.load) * f64::from(s.reps)).sum()
    }

    /// Mission heat: stars climb as the heist progresses.
    pub fn heat(&self) -> u8 {
        let total = self.mission().total_sets().max(1);
        ((self.sets_done() * 5).div_ceil(total)).min(5) as u8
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

/// The whole app.
#[derive(Clone, Debug, PartialEq)]
pub struct State {
    pub screen: Screen,
    /// Unix seconds, supplied by `Intent::Tick`. The core never reads a clock.
    pub now: f64,
    pub tip: usize,
    pub station: usize,
    pub song: usize,
    pub career: Career,
    /// Which mission the list/briefing is looking at.
    pub selected: usize,
    pub session: Option<Session>,
    pub last_run: Option<Run>,
    pub health: HealthAccess,
    pub health_data: Option<HealthData>,
    pub save: SaveStatus,
}

impl State {
    pub fn new(career: Career, now: f64) -> Self {
        let selected = career.next_mission % program::MISSIONS.len();
        State {
            screen: Screen::Boot,
            now,
            tip: (now as usize / 7) % crate::copy::LOADING_TIPS.len(),
            station: 0,
            song: 0,
            career,
            selected,
            session: None,
            last_run: None,
            health: HealthAccess::Unknown,
            health_data: None,
            save: SaveStatus::Idle,
        }
    }

    /// Stars on the home screen: one per day since your last mission, capped
    /// at five. A brand-new recruit starts at two, because we've heard things.
    pub fn wanted(&self) -> u8 {
        match self.career.last_run_at() {
            None => 2,
            Some(t) => (((self.now - t) / DAY).floor().max(0.0) as u64).min(5) as u8,
        }
    }

    pub fn rank(&self) -> &'static str {
        crate::copy::rank(self.career.respect)
    }
}

impl Default for State {
    fn default() -> Self {
        State::new(Career::default(), crate::scenes::T0)
    }
}
