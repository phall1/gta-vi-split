//! The bundled typefaces, all SIL Open Font License 1.1 (licences next to
//! the files in `crates/split-app/fonts/`):
//! Rubik for UI text, Barlow Condensed for labels and soft keys, Lilita One
//! for display. Registered with Rune once, before the first frame.

use std::sync::Once;

pub const UI: &str = "Rubik";
pub const LABEL: &str = "Barlow Condensed";
pub const DISPLAY: &str = "Lilita One";

static FACES: [&[u8]; 4] = [
    include_bytes!("../fonts/Rubik.ttf"),
    include_bytes!("../fonts/BarlowCondensed-SemiBold.ttf"),
    include_bytes!("../fonts/BarlowCondensed-Bold.ttf"),
    include_bytes!("../fonts/LilitaOne-Regular.ttf"),
];

pub fn register() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        for face in FACES {
            let families = rune::text::add_font(face);
            debug_assert!(!families.is_empty(), "a bundled font failed to load");
        }
    });
}
