//! The spine: the training log, and the one API that reads and writes it.
//!
//! Everything worth keeping is in [`TrainingLog`]: the open session, finished
//! sessions with every set, Health sync state, and the phone's coach thread
//! and skin. It is one JSON document (`split.json`, schema in
//! `schema/split.schema.json`), and every reader and writer goes through the
//! methods below: the phone UI (`update.rs` calls them for every set), the
//! `split` CLI for agents on a Mac, and the iOS Shortcuts actions.
//!
//! Days are numbered from 1, as shown. A session's position in its day is
//! its set count: sets fill the day's lifts in order.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::program::{self, Day, Exercise};
use crate::state::{DAY, Skin, Text};

/// Bumped when the file's shape changes; [`TrainingLog::from_json`] migrates older files.
pub const SCHEMA_VERSION: u32 = 2;

/// The whole save file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct TrainingLog {
    /// Always [`SCHEMA_VERSION`] when written.
    pub version: u32,
    /// The day number (1-6) the split expects next.
    pub next_day: u8,
    /// The session in progress, if a set has been logged since the last finish.
    pub open: Option<Session>,
    /// Finished sessions, oldest first.
    pub sessions: Vec<Session>,
    /// The coach's text thread, oldest first.
    pub texts: Vec<Text>,
    /// Texts not yet read on the phone.
    pub unread: u32,
    pub skin: Skin,
}

/// One gym session: a day of the split and the sets logged in it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct Session {
    /// Day number (1-6).
    pub day: u8,
    /// Unix seconds.
    pub started_at: f64,
    /// Unix seconds; absent while the session is open.
    pub ended_at: Option<f64>,
    pub sets: Vec<SetEntry>,
    /// Estimated active energy, written to Apple Health.
    pub energy_kcal: f64,
    pub health: HealthSync,
}

/// One logged set.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct SetEntry {
    /// Unix seconds.
    pub at: f64,
    /// Lift id from the program: squat, bench, deadlift, pullup, swing, row.
    pub lift: String,
    /// Pounds; 0 means bodyweight.
    pub load: f32,
    pub reps: u8,
}

/// Where a finished session stands with Apple Health.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HealthSync {
    /// Not written: Health isn't connected, or the session was logged off the phone.
    #[default]
    Off,
    /// Handed to HealthKit, no answer yet.
    Pending,
    Saved,
    Failed,
}

/// Today's plan and where you are in it.
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
pub struct Today {
    pub day: u8,
    pub title: String,
    pub note: String,
    pub sets_done: u32,
    pub sets_total: u32,
    /// The set LOG SET will log, prefilled from last time.
    pub next: NextSet,
    /// When the rest after the last set ends (unix seconds), if a session is open.
    pub rest_until: Option<f64>,
    pub lifts: Vec<PlanLift>,
}

#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
pub struct NextSet {
    pub lift: String,
    pub name: String,
    pub equipment: String,
    /// 1-based set number within this lift.
    pub set: u8,
    pub of: u8,
    pub load: f32,
    pub reps: u8,
    pub rest_secs: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
pub struct PlanLift {
    pub lift: String,
    pub name: String,
    pub equipment: String,
    pub sets: u8,
    pub reps: u8,
    pub rest_secs: u32,
    pub done: u8,
}

/// What `log_set` did.
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
pub struct Logged {
    pub day: u8,
    pub set: SetEntry,
    /// 1-based set number within this lift, and the lift's set count.
    pub set_no: u8,
    pub of: u8,
    /// When the rest ends, unless that was the day's last set.
    pub rest_until: Option<f64>,
    /// The session, if that set completed the day (it is finished automatically).
    pub finished: Option<Session>,
}

/// Finished sessions plus personal records.
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
pub struct History {
    /// Newest first.
    pub sessions: Vec<Session>,
    pub open: Option<Session>,
    pub prs: Vec<Pr>,
    pub total_sets: u32,
    pub total_volume_lb: f64,
}

/// A lift's best set, by estimated one-rep max (most reps for bodyweight).
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
pub struct Pr {
    pub lift: String,
    pub load: f32,
    pub reps: u8,
    pub e1rm_lb: f64,
    pub at: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ApiError {
    /// A session on another day is open: finish or undo it first.
    DayLocked,
    NoSuchDay,
    NothingToUndo,
    NothingToFinish,
    /// The file is not a training log.
    Unreadable,
    /// Written by a newer version of the app.
    TooNew,
    /// A weight or rep count that isn't a finite number.
    BadNumber,
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            ApiError::DayLocked => "a session on another day is open; finish or undo it first",
            ApiError::NoSuchDay => "no such day",
            ApiError::NothingToUndo => "no set to undo in the open session",
            ApiError::NothingToFinish => "no open session with a set in it",
            ApiError::Unreadable => "not a training log",
            ApiError::TooNew => "written by a newer version; update first",
            ApiError::BadNumber => "weight and reps must be finite numbers",
        })
    }
}

impl Default for TrainingLog {
    fn default() -> Self {
        TrainingLog { version: SCHEMA_VERSION, next_day: 1, open: None, sessions: Vec::new(), texts: Vec::new(), unread: 0, skin: Skin::default() }
    }
}

/// Epley's estimate.
fn e1rm(load: f32, reps: u8) -> f64 {
    f64::from(load) * (1.0 + f64::from(reps) / 30.0)
}

/// A coarse, honest estimate for HealthKit: ~6 kcal/min of resistance
/// training plus a little for the work itself.
pub fn energy_kcal(minutes: f64, volume_lb: f64) -> f64 {
    (minutes * 6.0 + volume_lb * 0.002).round()
}

impl Session {
    pub fn plan(&self) -> &'static Day {
        program::by_number(self.day)
    }

    /// (exercise index, sets done of it); `None` once every set is logged.
    pub fn position(&self) -> Option<(usize, u8)> {
        let mut left = self.sets.len();
        for (i, e) in self.plan().exercises.iter().enumerate() {
            let n = usize::from(e.sets);
            if left < n {
                return Some((i, left as u8));
            }
            left -= n;
        }
        None
    }

    pub fn volume_lb(&self) -> f64 {
        self.sets.iter().map(|s| f64::from(s.load) * f64::from(s.reps)).sum()
    }

    pub fn reps(&self) -> u32 {
        self.sets.iter().map(|s| u32::from(s.reps)).sum()
    }

    pub fn minutes(&self) -> f64 {
        ((self.ended_at.unwrap_or(self.started_at) - self.started_at) / 60.0).max(0.0)
    }
}

impl TrainingLog {
    /// Parse a save file, migrating older versions. v1 (`career.json`) kept
    /// session totals but not individual sets, so its sessions come over with
    /// no sets.
    pub fn from_json(text: &str) -> Result<TrainingLog, ApiError> {
        let mut v: serde_json::Value = serde_json::from_str(text).map_err(|_| ApiError::Unreadable)?;
        let obj = v.as_object_mut().ok_or(ApiError::Unreadable)?;
        if obj.get("version").and_then(|n| n.as_u64()).unwrap_or(1) < 2 {
            let next = obj.get("next_day").or(obj.get("next_mission")).and_then(|n| n.as_u64()).unwrap_or(0);
            let sessions: Vec<Session> = obj.get("runs").and_then(|r| r.as_array()).into_iter().flatten().map(v1_session).collect();
            let mut log: TrainingLog = serde_json::from_value(serde_json::json!({
                "texts": obj.get("texts"), "unread": obj.get("unread"), "skin": obj.get("skin"),
            }))
            .unwrap_or_default();
            log.next_day = (next % program::DAYS.len() as u64) as u8 + 1;
            log.sessions = sessions;
            v1_carry_last(&mut log, obj.get("last"));
            return Ok(log);
        }
        if obj.get("version").and_then(|n| n.as_u64()).unwrap_or(0) > u64::from(SCHEMA_VERSION) {
            return Err(ApiError::TooNew);
        }
        let mut log: TrainingLog = serde_json::from_value(v).map_err(|_| ApiError::Unreadable)?;
        log.version = SCHEMA_VERSION;
        log.next_day = program::by_number(log.next_day).number;
        Ok(log)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    /// The day the next set belongs to: the open session's, else the next in the split.
    pub fn current_day(&self) -> u8 {
        self.open.as_ref().map_or(self.next_day, |o| o.day)
    }

    /// Weight and reps to prefill: last time on this day, else this lift's
    /// last load with today's prescribed reps, else the starting load.
    pub fn prefill(&self, day: u8, e: &Exercise) -> (f32, u8) {
        let all = self.sessions.iter().chain(self.open.as_ref());
        let mut same_lift = None;
        for s in all.rev() {
            for set in s.sets.iter().rev().filter(|set| set.lift == e.id) {
                if s.day == day {
                    return (set.load, set.reps);
                }
                same_lift.get_or_insert(set.load);
            }
        }
        (same_lift.unwrap_or(e.start_lb), e.reps)
    }

    /// Today's plan, where you are in it, and the next set prefilled.
    pub fn today(&self) -> Today {
        let day = self.current_day();
        let d = program::by_number(day);
        let done = self.open.as_ref().map_or(0, |o| o.sets.len());
        let (i, set) = self.open.as_ref().and_then(Session::position).unwrap_or((0, 0));
        let e = &d.exercises[i];
        let (load, reps) = self.prefill(day, e);
        let mut left = done;
        let lifts = d
            .exercises
            .iter()
            .map(|e| {
                let n = left.min(usize::from(e.sets));
                left -= n;
                PlanLift { lift: e.id.into(), name: e.lift.into(), equipment: e.equipment.name.into(), sets: e.sets, reps: e.reps, rest_secs: e.rest_secs, done: n as u8 }
            })
            .collect();
        Today {
            day,
            title: d.title(),
            note: d.note.into(),
            sets_done: done as u32,
            sets_total: d.total_sets(),
            next: NextSet { lift: e.id.into(), name: e.lift.into(), equipment: e.equipment.name.into(), set: set + 1, of: e.sets, load, reps, rest_secs: e.rest_secs },
            rest_until: self.rest_until(),
            lifts,
        }
    }

    /// When the rest after the open session's last set ends.
    pub fn rest_until(&self) -> Option<f64> {
        self.rest().map(|(_, end)| end)
    }

    /// The rest after the open session's last set: (started, ends), unix seconds.
    pub fn rest(&self) -> Option<(f64, f64)> {
        let o = self.open.as_ref()?;
        let last = o.sets.last()?;
        let mut done = o.clone();
        done.sets.pop();
        let (i, _) = done.position()?;
        Some((last.at, last.at + f64::from(o.plan().exercises[i].rest_secs)))
    }

    /// Log the next set of today's plan. `load` and `reps` default to the
    /// prefill. The set that completes the day finishes the session.
    pub fn log_set(&mut self, now: f64, load: Option<f32>, reps: Option<u8>) -> Logged {
        let next = self.today().next;
        let load = load.filter(|l| l.is_finite());
        let day = self.current_day();
        let open = self.open.get_or_insert_with(|| Session { day, started_at: now, ..Session::default() });
        let set = SetEntry { at: now, lift: next.lift, load: load.unwrap_or(next.load).clamp(0.0, 1500.0), reps: reps.unwrap_or(next.reps).clamp(1, 99) };
        open.sets.push(set.clone());
        let more = open.position().is_some();
        let finished = if more { None } else { self.finish(now).ok() };
        Logged { day, set, set_no: next.set, of: next.of, rest_until: more.then(|| now + f64::from(next.rest_secs)), finished }
    }

    /// Take back the open session's last set. An emptied session is closed.
    pub fn undo_set(&mut self) -> Result<SetEntry, ApiError> {
        let open = self.open.as_mut().ok_or(ApiError::NothingToUndo)?;
        let set = open.sets.pop().ok_or(ApiError::NothingToUndo)?;
        if open.sets.is_empty() {
            self.open = None;
        }
        Ok(set)
    }

    /// Finish the open session; the split moves to the next day.
    pub fn finish(&mut self, now: f64) -> Result<Session, ApiError> {
        let mut s = self.open.take().filter(|o| !o.sets.is_empty()).ok_or(ApiError::NothingToFinish)?;
        let ended = now.max(s.started_at);
        s.ended_at = Some(ended);
        s.energy_kcal = energy_kcal((ended - s.started_at) / 60.0, s.volume_lb());
        self.next_day = program::by_number(s.day + 1).number;
        self.sessions.push(s.clone());
        Ok(s)
    }

    /// Choose today's day. Locked while a session on another day is open.
    pub fn pick_day(&mut self, day: u8) -> Result<(), ApiError> {
        if day == 0 || usize::from(day) > program::DAYS.len() {
            return Err(ApiError::NoSuchDay);
        }
        if self.open.as_ref().is_some_and(|o| o.day != day) {
            return Err(ApiError::DayLocked);
        }
        self.next_day = day;
        Ok(())
    }

    /// Up to `limit` finished sessions (newest first), the open one, and PRs.
    pub fn history(&self, limit: usize) -> History {
        History {
            sessions: self.sessions.iter().rev().take(limit).cloned().collect(),
            open: self.open.clone(),
            prs: self.prs(),
            total_sets: self.sessions.iter().map(|s| s.sets.len() as u32).sum(),
            total_volume_lb: self.sessions.iter().fold(0.0, |a, s| a + s.volume_lb()),
        }
    }

    /// Each lift's best set, in catalog order.
    pub fn prs(&self) -> Vec<Pr> {
        let all = self.sessions.iter().chain(self.open.as_ref()).flat_map(|s| &s.sets);
        program::LIFTS
            .iter()
            .filter_map(|l| {
                let key = |s: &&SetEntry| (e1rm(s.load, s.reps), s.reps);
                let best = all.clone().filter(|s| s.lift == l.id).max_by(|a, b| key(a).partial_cmp(&key(b)).unwrap_or(std::cmp::Ordering::Equal))?;
                Some(Pr { lift: l.id.into(), load: best.load, reps: best.reps, e1rm_lb: e1rm(best.load, best.reps).round(), at: best.at })
            })
            .collect()
    }

    pub fn last_session_at(&self) -> Option<f64> {
        self.sessions.iter().filter_map(|s| s.ended_at).fold(None, |a, t| Some(a.map_or(t, |a: f64| a.max(t))))
    }

    /// Sessions finished in the seven days before `now`.
    pub fn sessions_this_week(&self, now: f64) -> usize {
        self.sessions.iter().filter(|s| s.ended_at.is_some_and(|t| now - t < 7.0 * DAY)).count()
    }

    /// Append an incoming text and count it unread.
    pub fn text(&mut self, from: &str, body: String, at: f64) {
        self.texts.push(Text { from: from.into(), body, at, mine: false });
        self.unread += 1;
        let extra = self.texts.len().saturating_sub(60);
        self.texts.drain(..extra);
    }

    /// The JSON Schema of the save file.
    pub fn schema() -> String {
        serde_json::to_string_pretty(&schemars::schema_for!(TrainingLog)).unwrap_or_default()
    }
}

/// One call into the log, as JSON: `{"cmd": "log_set", "load": 140}`. The
/// CLI and the iOS Shortcuts actions both send these to [`TrainingLog::handle`].
#[derive(Clone, Debug, PartialEq, Deserialize, JsonSchema)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum Request {
    Today,
    LogSet {
        #[serde(default)]
        load: Option<f32>,
        #[serde(default)]
        reps: Option<u8>,
    },
    Undo,
    Finish,
    PickDay { day: u8 },
    History {
        #[serde(default)]
        limit: Option<usize>,
    },
    /// The whole log.
    Export,
    /// Replace the log with `json` (a save file, any version).
    Import { json: String },
    Schema,
}

impl Request {
    /// Whether the log must be saved afterwards.
    pub fn writes(&self) -> bool {
        !matches!(self, Request::Today | Request::History { .. } | Request::Export | Request::Schema)
    }
}

impl TrainingLog {
    /// Run one request. The answer is JSON-ready; the caller saves the log if
    /// `req.writes()`.
    pub fn handle(&mut self, req: Request, now: f64) -> Result<serde_json::Value, ApiError> {
        Ok(match req {
            Request::Today => val(&self.today()),
            Request::LogSet { load: Some(l), .. } if !l.is_finite() => return Err(ApiError::BadNumber),
            Request::LogSet { load, reps } => val(&self.log_set(now, load, reps)),
            Request::Undo => val(&self.undo_set()?),
            Request::Finish => val(&self.finish(now)?),
            Request::PickDay { day } => {
                self.pick_day(day)?;
                val(&self.today())
            }
            Request::History { limit } => val(&self.history(limit.unwrap_or(20))),
            Request::Export => val(self),
            Request::Import { json } => {
                *self = TrainingLog::from_json(&json)?;
                val(&self.history(0))
            }
            Request::Schema => serde_json::from_str(&TrainingLog::schema()).unwrap_or_default(),
        })
    }
}

fn val<T: Serialize>(x: &T) -> serde_json::Value {
    serde_json::to_value(x).unwrap_or_default()
}

/// v1 kept the last weight and reps per `"<day>/<lift>"`. Carry each over as
/// a set on the newest migrated session of that day (else the newest
/// session; else a stub), so prefill picks up where the user left off.
fn v1_carry_last(log: &mut TrainingLog, last: Option<&serde_json::Value>) {
    let Some(last) = last.and_then(|l| l.as_object()) else { return };
    for (key, v) in last {
        let Some((day, lift)) = key.split_once('/') else { continue };
        let day: u8 = day.parse().unwrap_or(1);
        let set = SetEntry {
            at: 0.0,
            lift: lift.into(),
            load: v.get("load").and_then(|n| n.as_f64()).unwrap_or(0.0) as f32,
            reps: v.get("reps").and_then(|n| n.as_u64()).unwrap_or(1).clamp(1, 99) as u8,
        };
        let i = log.sessions.iter().rposition(|s| s.day == day).or(log.sessions.len().checked_sub(1));
        match i {
            Some(i) => log.sessions[i].sets.push(set),
            None => log.sessions.push(Session { day, ended_at: Some(0.0), sets: vec![set], ..Session::default() }),
        }
    }
}

/// A v1 `runs[]` entry: totals only.
fn v1_session(r: &serde_json::Value) -> Session {
    let f = |k: &str| r.get(k).and_then(|n| n.as_f64()).unwrap_or(0.0);
    let day = r.get("day").or(r.get("mission")).and_then(|n| n.as_u64()).unwrap_or(0);
    Session {
        day: (day % program::DAYS.len() as u64) as u8 + 1,
        started_at: f("started_at"),
        ended_at: Some(f("ended_at")),
        sets: Vec::new(),
        energy_kcal: f("energy_kcal"),
        health: HealthSync::Off,
    }
}
