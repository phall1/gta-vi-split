//! GTA VI Split's core. The spine is [`log`]: the training log (one
//! versioned JSON document) and the API every client uses on it: the phone
//! UI, the `split` CLI, and the iOS Shortcuts actions. The phone UI is a
//! state -> intent -> effect loop on top:
//!
//! ```text
//!   tap / host event ──► Intent ──► update(&mut State) ──► Vec<Effect> ──► adapter
//!                                        │                                  (Rune + Swift)
//!                                        ▼
//!                                   view(&State)
//! ```
//!
//! Nothing here touches a clock, HealthKit or a GPU, so every screen state is
//! reachable in a unit test in microseconds. The one exception is [`store`],
//! the 40-line file adapter the app and the CLI share.

pub mod brand;
pub mod copy;
pub mod log;
pub mod program;
pub mod scenes;
pub mod state;
pub mod store;
pub mod update;

pub use log::*;
pub use state::*;
pub use update::{Buzz, Effect, HostEvent, Intent, WorkoutExport, update};

#[cfg(test)]
mod tests;
