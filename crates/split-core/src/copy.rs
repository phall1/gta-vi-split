//! Every line of copy in the app. Original, deadpan, short.

/// The coach's contact name in Texts.
pub const COACH: &str = "Coach";

/// The first text a new phone gets.
pub const COACH_HELLO: &str = "New number. It's Coach. Today's lift is open in Gym. Tap LOG SET when you finish a set. That's the whole app.";

/// After a finished session. `{sets}` and `{lb}` are filled in.
pub static COACH_DONE: [&str; 7] = [
    "Saw that. {sets} sets, {lb} lb. Eat something.",
    "{sets} sets. Logged. Same time tomorrow.",
    "{lb} lb moved. I'm not going to make a big deal of it.",
    "Good. {sets} sets. Go home.",
    "Logged. Don't post about it.",
    "{lb} lb. The bar didn't complain. Neither should you.",
    "That'll do. Sleep.",
];

/// When the phone wakes up after days off, by days (index 0 = 2 days).
pub static COACH_ABSENT: [&str; 4] = [
    "Two days. Bar's still there.",
    "Three days. I'm not mad. The bar is a little mad.",
    "Four days. Somebody asked about you. It was me.",
    "Five days. I've been told to stop texting. Lift something.",
];

/// Pre-written replies in the coach thread. Coach doesn't read them.
pub static REPLIES: [&str; 3] = ["OK.", "On my way.", "Not today."];

/// Under the rest timer.
pub static REST_LINES: [&str; 4] = ["Lay low.", "Drink water. Look casual.", "Stay off your phone. Except this.", "The helicopter has moved on."];

/// On the saved-session screen.
pub static DONE_LINES: [&str; 3] = ["Nobody saw anything.", "Bar's back where you found it.", "That's on the record now."];

pub fn pick<T: Copy>(items: &[T], seed: u64) -> T {
    items[(seed as usize) % items.len()]
}
