//! The training program: six missions, one per day, a classic six-day split
//! (push / pull / legs / upper pump / posterior chain / core + conditioning)
//! dressed up as a crime spree. Real lifts, real rep ranges, fake crimes.

/// One lift inside a mission.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Exercise {
    pub id: &'static str,
    /// What a coach would call it.
    pub lift: &'static str,
    /// What the crew calls it.
    pub alias: &'static str,
    pub sets: u8,
    pub reps: u8,
    pub rest_secs: u32,
    /// Starting load in pounds; 0 means bodyweight.
    pub start_lb: f32,
}

/// One day of the split.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mission {
    pub code: &'static str,
    pub title: &'static str,
    pub muscles: &'static str,
    pub briefing: &'static str,
    pub exercises: &'static [Exercise],
}

impl Mission {
    pub fn total_sets(&self) -> u32 {
        self.exercises.iter().map(|e| u32::from(e.sets)).sum()
    }

    /// Rough minutes: 45 s of work per set plus the prescribed rest.
    pub fn eta_minutes(&self) -> u32 {
        let secs: u32 = self.exercises.iter().map(|e| u32::from(e.sets) * (45 + e.rest_secs)).sum();
        secs.div_ceil(60)
    }
}

const fn ex(id: &'static str, lift: &'static str, alias: &'static str, sets: u8, reps: u8, rest_secs: u32, start_lb: f32) -> Exercise {
    Exercise { id, lift, alias, sets, reps, rest_secs, start_lb }
}

pub static MISSIONS: [Mission; 6] = [
    Mission {
        code: "I",
        title: "The Bank Job",
        muscles: "Push · chest, shoulders, triceps",
        briefing: "The vault door weighs 900 lb. You bench 135. We have six weeks. Start pressing.",
        exercises: &[
            ex("bench", "Barbell Bench Press", "Pressing Charges", 4, 8, 120, 135.0),
            ex("ohp", "Overhead Press", "Hands Up (Voluntarily)", 3, 8, 90, 75.0),
            ex("incline", "Incline Dumbbell Press", "Uphill Getaway", 3, 10, 90, 45.0),
            ex("dips", "Dips", "Dipping From the Scene", 3, 12, 60, 0.0),
            ex("pushdown", "Cable Pushdown", "Pushing Your Luck", 3, 15, 45, 40.0),
        ],
    },
    Mission {
        code: "II",
        title: "Rooftop Getaway",
        muscles: "Pull · back, rear delts, biceps",
        briefing: "The chopper's late again. Climb. Row. Curl the briefcase. Look good doing it.",
        exercises: &[
            ex("deadlift", "Deadlift", "Lifting the Evidence", 3, 5, 150, 185.0),
            ex("pullup", "Pull-Up", "Scaling the Fence", 4, 8, 90, 0.0),
            ex("row", "Barbell Row", "Rowing to the Getaway Boat", 3, 10, 90, 95.0),
            ex("facepull", "Face Pull", "Checking the Mirrors", 3, 15, 45, 30.0),
            ex("curl", "Dumbbell Curl", "Curling the Briefcase", 3, 12, 45, 25.0),
        ],
    },
    Mission {
        code: "III",
        title: "Highway Pursuit",
        muscles: "Legs · quads, glutes, calves",
        briefing: "Six cruisers on your tail and the getaway car has no engine. Your legs are the engine.",
        exercises: &[
            ex("squat", "Back Squat", "Ducking the Chopper", 4, 6, 150, 155.0),
            ex("legpress", "Leg Press", "Flooring It", 3, 12, 90, 180.0),
            ex("lunge", "Walking Lunge", "Walking It Off", 3, 12, 60, 30.0),
            ex("legext", "Leg Extension", "Kicking the Door In", 3, 15, 45, 60.0),
            ex("calf", "Standing Calf Raise", "Tiptoeing Past the Guards", 4, 15, 45, 90.0),
        ],
    },
    Mission {
        code: "IV",
        title: "Yacht Party Pump",
        muscles: "Upper · shoulders, arms, chest",
        briefing: "The target is on a yacht. The dress code is sleeveless. You know what to do.",
        exercises: &[
            ex("dbpress", "Seated Dumbbell Press", "Raising the Anchor", 3, 10, 90, 40.0),
            ex("lateral", "Lateral Raise", "Spreading Your Wings (Illegally)", 4, 15, 45, 15.0),
            ex("flye", "Cable Flye", "Hugging the Getaway Driver", 3, 12, 60, 25.0),
            ex("hammer", "Hammer Curl", "Hammering Out the Deal", 3, 12, 45, 30.0),
            ex("skull", "Skull Crusher", "Interrogation Technique", 3, 12, 60, 50.0),
        ],
    },
    Mission {
        code: "V",
        title: "Swamp Run",
        muscles: "Posterior chain · hamstrings, glutes, back",
        briefing: "The loot is in the swamp. So is a gator named Kevin. Hinge fast, hinge often.",
        exercises: &[
            ex("rdl", "Romanian Deadlift", "Picking the Lock (Low)", 4, 8, 120, 135.0),
            ex("hipthrust", "Hip Thrust", "Hip-Checking the Bouncer", 3, 10, 90, 135.0),
            ex("legcurl", "Lying Leg Curl", "Kicking Off the Swamp Mud", 3, 12, 60, 50.0),
            ex("carry", "Farmer's Carry (40 m)", "Carrying the Loot", 3, 1, 90, 60.0),
            ex("backext", "Back Extension", "Looking Over Your Shoulder", 3, 15, 45, 0.0),
        ],
    },
    Mission {
        code: "VI",
        title: "Beach Patrol",
        muscles: "Core + conditioning · abs, lungs, ego",
        briefing: "Every lifeguard on the strip has a six-pack. Infiltrate. Blend in. Do not get winded.",
        exercises: &[
            ex("swing", "Kettlebell Swing", "Swinging the Bag", 4, 15, 60, 35.0),
            ex("legraise", "Hanging Leg Raise", "Hanging Off the Chopper", 3, 12, 60, 0.0),
            ex("burpee", "Burpee", "Diving for Cover", 3, 10, 60, 0.0),
            ex("plank", "Plank (45 s)", "Hiding Under the Pier", 3, 1, 45, 0.0),
            ex("woodchop", "Cable Woodchop", "Shaking the Tail", 3, 12, 45, 30.0),
        ],
    },
];

pub fn mission(index: usize) -> &'static Mission {
    &MISSIONS[index % MISSIONS.len()]
}
