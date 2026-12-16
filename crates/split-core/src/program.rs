//! The training program: a six-day split built from the six headline lifts
//! (squat, bench press, deadlift, pull-up, kettlebell swing, row) and three
//! pieces of equipment (barbell, kettlebell, pull-up bar).
//!
//! Everything here is data: [`EQUIPMENT`] lists the gear, [`LIFTS`] lists the
//! lifts (each tagged with its gear), and each [`Day`] prescribes sets,
//! reps and rest for lifts from that catalog. To add a lift or a piece of
//! equipment, add an entry to these lists; nothing else assumes six or three.

/// A piece of gear a lift needs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Equipment {
    pub id: &'static str,
    pub name: &'static str,
}

pub static BARBELL: Equipment = Equipment { id: "barbell", name: "Barbell" };
pub static KETTLEBELL: Equipment = Equipment { id: "kettlebell", name: "Kettlebell" };
pub static PULL_UP_BAR: Equipment = Equipment { id: "pull-up-bar", name: "Pull-up bar" };

/// All the gear the default split uses.
pub static EQUIPMENT: &[&Equipment] = &[&BARBELL, &KETTLEBELL, &PULL_UP_BAR];

/// A lift in the catalog.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lift {
    pub id: &'static str,
    pub name: &'static str,
    pub equipment: &'static Equipment,
    /// Starting load in pounds; 0 means bodyweight.
    pub start_lb: f32,
}

pub static SQUAT: Lift = Lift { id: "squat", name: "Back Squat", equipment: &BARBELL, start_lb: 155.0 };
pub static BENCH: Lift = Lift { id: "bench", name: "Bench Press", equipment: &BARBELL, start_lb: 135.0 };
pub static DEADLIFT: Lift = Lift { id: "deadlift", name: "Deadlift", equipment: &BARBELL, start_lb: 185.0 };
pub static PULL_UP: Lift = Lift { id: "pullup", name: "Pull-Up", equipment: &PULL_UP_BAR, start_lb: 0.0 };
pub static SWING: Lift = Lift { id: "swing", name: "Kettlebell Swing", equipment: &KETTLEBELL, start_lb: 35.0 };
pub static ROW: Lift = Lift { id: "row", name: "Barbell Row", equipment: &BARBELL, start_lb: 95.0 };

/// Every lift the default split uses.
pub static LIFTS: &[&Lift] = &[&SQUAT, &BENCH, &DEADLIFT, &PULL_UP, &SWING, &ROW];

/// One lift inside a day: a catalog lift plus that day's prescription.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Exercise {
    pub id: &'static str,
    pub lift: &'static str,
    pub equipment: &'static Equipment,
    pub sets: u8,
    pub reps: u8,
    pub rest_secs: u32,
    /// Starting load in pounds; 0 means bodyweight.
    pub start_lb: f32,
}

/// One day of the split.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Day {
    /// 1-based, as shown.
    pub number: u8,
    pub name: &'static str,
    /// What the coach says about it, once.
    pub note: &'static str,
    pub exercises: &'static [Exercise],
}

impl Day {
    /// "Day 3 · Squat"
    pub fn title(&self) -> String {
        format!("Day {} · {}", self.number, self.name)
    }

    pub fn total_sets(&self) -> u32 {
        self.exercises.iter().map(|e| u32::from(e.sets)).sum()
    }

    /// Rough minutes: 45 s of work per set plus the prescribed rest.
    pub fn eta_minutes(&self) -> u32 {
        let secs: u32 = self.exercises.iter().map(|e| u32::from(e.sets) * (45 + e.rest_secs)).sum();
        secs.div_ceil(60)
    }
}

/// Prescribe `sets` × `reps` of a catalog lift with `rest_secs` between sets.
pub const fn ex(lift: &'static Lift, sets: u8, reps: u8, rest_secs: u32) -> Exercise {
    Exercise { id: lift.id, lift: lift.name, equipment: lift.equipment, sets, reps, rest_secs, start_lb: lift.start_lb }
}

pub static DAYS: [Day; 6] = [
    Day { number: 1, name: "Bench", note: "Bench, rows, swings. Bar's where you left it.", exercises: &[ex(&BENCH, 5, 5, 150), ex(&ROW, 4, 8, 90), ex(&SWING, 3, 15, 60)] },
    Day { number: 2, name: "Pull", note: "Pull-ups first, while you still like them.", exercises: &[ex(&PULL_UP, 5, 6, 90), ex(&DEADLIFT, 3, 5, 150), ex(&ROW, 3, 10, 90)] },
    Day { number: 3, name: "Squat", note: "Squats. The car's in the shop anyway.", exercises: &[ex(&SQUAT, 5, 5, 150), ex(&PULL_UP, 3, 8, 90), ex(&SWING, 3, 15, 60)] },
    Day { number: 4, name: "Volume", note: "Lighter, more reps, shorter rests. Wear sleeves or don't.", exercises: &[ex(&BENCH, 4, 10, 120), ex(&PULL_UP, 4, 8, 75), ex(&ROW, 4, 12, 60)] },
    Day { number: 5, name: "Hinge", note: "Heavy deadlifts. Swings after. Nobody needs to know.", exercises: &[ex(&DEADLIFT, 5, 3, 180), ex(&SWING, 5, 15, 60), ex(&ROW, 3, 8, 90)] },
    Day { number: 6, name: "Conditioning", note: "A hundred swings. Then squats. Then sit down.", exercises: &[ex(&SWING, 10, 10, 45), ex(&SQUAT, 3, 10, 90), ex(&PULL_UP, 3, 8, 60)] },
];

pub fn day(index: usize) -> &'static Day {
    &DAYS[index % DAYS.len()]
}

/// A day by its 1-based number; out-of-range numbers wrap around the split.
pub fn by_number(n: u8) -> &'static Day {
    day(usize::from(n.max(1)) - 1)
}
