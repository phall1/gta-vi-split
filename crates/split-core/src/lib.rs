//! GTA VI Split's core: pure state, intents and effects.
//!
//! ```text
//!   tap / host event ──► Intent ──► update(&mut State) ──► Vec<Effect> ──► adapter
//!                                        │                                  (Rune + Swift)
//!                                        ▼
//!                                   view(&State)
//! ```
//!
//! Nothing here touches a clock, a file, HealthKit or a GPU, so every screen
//! state is reachable in a unit test in microseconds.

pub mod brand;
pub mod copy;
pub mod program;
pub mod scenes;
pub mod state;
pub mod update;

pub use state::*;
pub use update::{Buzz, Effect, HostEvent, Intent, WorkoutExport, update};

#[cfg(test)]
mod tests;
