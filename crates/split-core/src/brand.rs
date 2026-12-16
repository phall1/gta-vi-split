//! The one place the app's name and tagline live. Swap them here and every
//! screen, the iOS bundle display name (`scripts/brand-plist.sh` reads this
//! file) and the snapshot tests follow.
//!
//! This app is an unaffiliated parody. It uses no third-party game assets,
//! logos, fonts, screenshots or music: everything is original.

/// The app's name, on the phone and as the iOS display name.
pub const APP_NAME: &str = "GTA VI Split";

/// The pitch, in one line.
pub const TAGLINE: &str = "Six lifts. Six days. One phone.";

/// The fictional town the phone lives in.
pub const CITY: &str = "Vibe City";

/// The fictional carrier in the phone's status bar.
pub const CARRIER: &str = "VIBE CELL";

/// The fictional handset maker printed on the bezel.
pub const HANDSET: &str = "PALMO";

/// In-world app names on the phone. Original; the workout app is presented
/// as a third-party install on the character's phone.
pub const GYM_APP: &str = "Splitster";
pub const TEXTS_APP: &str = "Gainzline";
pub const RECORD_APP: &str = "Record";
pub const HEALTH_APP: &str = "Health";
pub const SKINS_APP: &str = "Skins";

/// Fine print every screen that needs it can show.
pub const DISCLAIMER: &str = "Unaffiliated parody. Not made, endorsed or noticed by any game studio.";
