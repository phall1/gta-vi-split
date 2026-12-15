//! Every joke in the app. Original copy only.

pub static LOADING_TIPS: [&str; 16] = [
    "TIP: Rest between sets. Even getaway drivers take a breather at red lights. They don't stop at them, though.",
    "TIP: The gym police can smell a skipped leg day from three counties away.",
    "TIP: Protein is not a crime. Yet.",
    "TIP: If your wanted level hits five stars, the only escape is a squat rack.",
    "TIP: Locals call it 'the humidity'. Lifters call it 'a free pump'.",
    "TIP: Mirror selfies between sets increase Respect by 0. We checked.",
    "TIP: You can't outrun a bad diet. You can, however, outrun a mall cop. Train cardio.",
    "TIP: A heist crew is only as strong as its weakest hamstring.",
    "TIP: Chalk leaves fingerprints. Lift anyway.",
    "TIP: The flamingos at Vibe City Beach do single-leg balance work daily. Be the flamingo.",
    "TIP: Re-racking your weights is the only law in Vibe City everyone obeys.",
    "TIP: Spotters are like getaway drivers. Pick one who won't leave you pinned under the bar.",
    "TIP: Sleeveless season in Vibe City runs January 1 to December 31.",
    "TIP: Hydrate. The swamp is 90% water and somehow still thirstier than you.",
    "TIP: Every rep you do while waiting for the big release counts double. Spiritually.",
    "TIP: Nobody has ever been busted for doing an extra set.",
];

/// A fake radio station: name, frequency, tagline and a rotation of fake songs.
pub struct Station {
    pub name: &'static str,
    pub freq: &'static str,
    pub tagline: &'static str,
    pub songs: [&'static str; 3],
}

pub static STATIONS: [Station; 5] = [
    Station {
        name: "FLEX FM",
        freq: "98.6",
        tagline: "Synthwave for people who skip cardio",
        songs: ["Neon Deltoids — Midnight Pump", "The Spotters — Don't Let Me Drop", "Laser Quads — Sunset Max Out"],
    },
    Station {
        name: "REP CITY RADIO",
        freq: "101.1",
        tagline: "Nonstop DJ hollering ONE MORE",
        songs: ["DJ Plate Dad — One More (Extended Mix)", "Lil' Creatine — Loading Phase", "MC Barbell — Re-Rack Your Weights"],
    },
    Station {
        name: "TALK PROTEIN",
        freq: "1050 AM",
        tagline: "Callers argue about creatine for four hours",
        songs: ["Caller 7: 'Is rice a supplement?'", "Hour 3 of 'Bro, Do You Even Hydrate'", "Ad: Gator Jerky, now 40% less gator"],
    },
    Station {
        name: "GATOR BASS",
        freq: "104.5",
        tagline: "Swamp trap recorded on an airboat",
        songs: ["Kevin the Gator — Snap Back", "Mangrove Mafia — Low Tide Lows", "Airboat Andy — Propeller Wash"],
    },
    Station {
        name: "LO-FI LAY LOW",
        freq: "88.8",
        tagline: "beats to rest between sets to",
        songs: ["chill rest timer vibes (90 s mix)", "rain on a parked getaway car", "chalk dust & cassette hiss"],
    },
];

/// Rank titles by respect earned.
pub static RANKS: [(u32, &str); 7] = [
    (0, "Couch Suspect"),
    (20, "Corner Lifter"),
    (60, "Street Spotter"),
    (150, "Plate Runner"),
    (300, "Rep Boss"),
    (600, "Kingpin of Gains"),
    (1200, "Vibe City Legend"),
];

pub fn rank(respect: u32) -> &'static str {
    RANKS.iter().rev().find(|(min, _)| respect >= *min).map_or(RANKS[0].1, |(_, name)| name)
}

/// What the cops say on the home screen at each wanted level.
pub static WANTED_LINES: [&str; 6] = [
    "Clean record. The gym police know your name, and they respect it.",
    "One star. Someone saw you take the elevator.",
    "Two stars. Your foam roller filed a missing person report.",
    "Three stars. A personal trainer has your photo on a corkboard.",
    "Four stars. Roadblocks set up around every buffet in Vibe City.",
    "FIVE STARS. The fitness SWAT team is rappelling in. Start a mission NOW.",
];

pub static REST_LINES: [&str; 4] = [
    "Lay low. Cops are circling the block.",
    "Breathe. The helicopter can't see you under the bench.",
    "Hide in the alley. Sip water like a professional criminal.",
    "Act natural. Pretend to check your phone. You are checking your phone.",
];

pub static WASTED_LINES: [&str; 4] = [
    "You bailed on the mission. The barbell won.",
    "Hospital bill: your pride. The crew is disappointed but not surprised.",
    "Respawned outside the gym with a protein shake and regret.",
    "The getaway driver left without you. He also took your lifting belt.",
];

pub static PASSED_LINES: [&str; 4] = [
    "Clean getaway. Not a single rep left behind.",
    "The crew is impressed. The mirror is impressed. Kevin the gator is impressed.",
    "Cops lost your trail somewhere between set three and the water fountain.",
    "Smooth. Like a fresh coat of baby oil on a beach boardwalk.",
];

pub fn pick<T: Copy>(items: &[T], seed: u64) -> T {
    items[(seed as usize) % items.len()]
}
