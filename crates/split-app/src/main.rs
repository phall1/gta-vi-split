//! Headless/desktop preview of GTA VI Split with a fake host and a frozen
//! clock. Rune's tooling flags do the rest:
//!
//! ```sh
//! cargo run -p split-app -- --list-scenes
//! cargo run -p split-app -- --scene passed --snap passed.png --scale 3
//! ```
#![forbid(unsafe_code)]

fn main() {
    split_app::preview_app().run();
}
