//! The Effect UI adapter: a thin layer between the pure core (`split-core`)
//! and the world.
//!
//! - **Rune** draws `view(&State)` and turns taps into `Intent`s.
//! - **`AppState::send`** runs `split_core::update` and interprets the returned
//!   `Effect`s: haptics go to Rune (`Tx::haptic`, which UIKit performs), the
//!   training log goes to a JSON file, and HealthKit work goes to the native host
//!   through [`host`]'s queues.
//! - In tests and headless renders the host is a **fake** that records
//!   effects, and the clock is frozen, so a scene renders the same pixels on
//!   every run.

pub mod agent;
pub mod fonts;
pub mod host;
pub mod storage;
pub mod view;

use rune::{App, AppSpec, Haptic, HapticOutcome, ImpactStrength, Tx};
use split_core::{Buzz, Effect, Intent, State, scenes};

/// Where effects go.
#[derive(Debug, Default)]
pub enum Host {
    /// The iOS app: HealthKit via Swift, the training log on disk, a real clock.
    Native,
    /// Tests and `--scene` renders: effects are recorded, nothing leaves the process.
    #[default]
    Fake,
}

#[derive(Debug, Default)]
pub struct AppState {
    pub core: State,
    pub host: Host,
    /// Effects the fake host received, in order.
    pub recorded: Vec<Effect>,
    last_tick: f64,
}

impl AppState {
    /// A named scene from `split_core::scenes` with a fake host.
    pub fn scene(name: &str) -> Self {
        fonts::register();
        let core = scenes::scene(name).unwrap_or_else(|| panic!("no scene named {name}"));
        AppState { core, ..Default::default() }
    }

    /// The real app: load the training log, start the clock, ask the host what HealthKit says.
    pub fn native() -> Self {
        fonts::register();
        let core = State::new(storage::load().unwrap_or_default(), now_unix());
        // Launch can deliver a coach text; keep it so it isn't sent twice.
        storage::save(&core.log);
        AppState { core, host: Host::Native, recorded: Vec::new(), last_tick: 0.0 }
    }

    /// Run one intent through the core and interpret its effects.
    pub fn send(&mut self, tx: &mut Tx, intent: Intent) {
        // A Shortcuts action may have just written the log; take its copy
        // first so this tap lands on top of it instead of overwriting it.
        if matches!(self.host, Host::Native) && !matches!(intent, Intent::Host(_) | Intent::Tick(_)) {
            for event in host::drain() {
                self.apply(tx, Intent::Host(event));
            }
        }
        self.apply(tx, intent);
    }

    fn apply(&mut self, tx: &mut Tx, intent: Intent) {
        for effect in split_core::update(&mut self.core, intent) {
            self.perform(tx, effect);
        }
    }

    fn perform(&mut self, tx: &mut Tx, effect: Effect) {
        if let Effect::Haptic { buzz } = effect {
            tx.haptic(haptic(buzz));
        }
        match (&self.host, effect) {
            (Host::Fake, e) => self.recorded.push(e),
            (Host::Native, Effect::Haptic { .. }) => {}
            (Host::Native, Effect::Persist { log }) => storage::save(&log),
            (Host::Native, e) => host::emit(e),
        }
    }

    /// Per frame: drain host answers and keep `now` on the wall clock.
    ///
    /// The core always sees wall-clock time (Rune's frame clock pauses while
    /// the phone sleeps), and it sees it before any tap in the frame, so rest
    /// timers and workout times are exact. The view only re-renders for the
    /// clock every 30 s, or continuously while a rest is counting down.
    fn poll(&mut self, t: f64, tx: &mut Tx) -> bool {
        let mut changed = false;
        for event in host::drain() {
            self.send(tx, Intent::Host(event));
            changed = true;
        }
        if !matches!(self.host, Host::Native) {
            return changed;
        }
        // Redraw every frame while a rest counts down or a banner is up.
        let counting = self.core.gym.as_ref().is_some_and(|w| w.rest.is_some()) || self.core.notice.is_some();
        self.send(tx, Intent::Tick(now_unix()));
        if counting || t - self.last_tick >= 30.0 {
            self.last_tick = t;
            changed = true;
        }
        if counting {
            tx.wake_after(std::time::Duration::from_millis(250));
        }
        changed
    }
}

pub fn haptic(buzz: Buzz) -> Haptic {
    match buzz {
        // The phone's grammar: a light tick when selection moves, a medium
        // tap on open, a double pulse when a text lands.
        Buzz::Tap => Haptic::Impact(ImpactStrength::Medium),
        Buzz::Step => Haptic::Selection,
        Buzz::Set => Haptic::Impact(ImpactStrength::Heavy),
        Buzz::Success => Haptic::Notify(HapticOutcome::Success),
        Buzz::Warning => Haptic::Notify(HapticOutcome::Warning),
        Buzz::Failure => Haptic::Notify(HapticOutcome::Error),
        Buzz::Notify => Haptic::Notify(HapticOutcome::Success),
    }
}

fn now_unix() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64())
}

/// One entry per `split_core::scenes::SCENES` name, so `--scene NAME` and
/// `--list-scenes` work on the headless binary. A test keeps the lists equal.
macro_rules! scene_table {
    ($($name:literal),* $(,)?) => {
        &[$(($name, |s: &mut AppState| *s = AppState::scene($name))),*]
    };
}

pub static SCENE_TABLE: &[(&str, fn(&mut AppState))] = scene_table![
    "gym-first-launch", "gym", "gym-rest", "gym-mid", "gym-five-stars", "home", "home-unread",
    "texts", "summary", "summary-saving", "summary-offline", "summary-save-failed",
    "record-empty", "record", "health-connect", "health-requesting", "health-denied",
    "health-unavailable", "health-empty", "health", "home-candy-shell", "home-tile", "skins",
];

/// The iPhone 17 Pro in points.
pub const PHONE: (f32, f32) = (402.0, 874.0);

fn spec(init: fn() -> AppState) -> AppSpec<AppState> {
    AppSpec {
        scenes: SCENE_TABLE,
        poll: Some(|s, t, tx| s.poll(t, tx)),
        ..AppSpec::new(split_core::brand::APP_NAME, PHONE, init, view::view)
    }
}

/// The headless/desktop app (fake host, frozen clock) used for `--snap` and `--scene`.
pub fn preview_app() -> App<AppState> {
    App::new(spec(|| AppState::scene("gym-first-launch")))
}

/// The real app, as the iOS host embeds it.
pub fn native_app() -> App<AppState> {
    App::new(spec(AppState::native))
}

/// C entry for the Swift host: an owned (+1) `RuneView *` (`UIView *`).
#[cfg(target_os = "ios")]
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn gvs_create_view() -> *mut std::ffi::c_void {
    rune::ios::view_app(native_app())
}

#[cfg(test)]
mod tests;
