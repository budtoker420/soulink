//! Past runs (spec 4.7): what is remembered of a character once death has
//! ended them, for the leaderboard ([`crate::runs_ui`]).

use std::cmp::Reverse;

use super::SAMPLE_NOW;
use crate::{items::Class, races::Race, traits::Trait};

/// A run that death ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PastRun {
    /// When it ended, in seconds since the Unix epoch.
    pub ended_at: u64,
    pub name: String,
    pub race: Race,
    pub class: Class,
    pub run_trait: Option<Trait>,
    pub level: u32,
    /// The floor it got to, counted from the top and starting at 1.
    pub depth: u32,
    /// Enemies slain.
    pub kills: u32,
    /// Coin in the purse and what everything worn and carried was worth.
    pub worth: u64,
    /// Seconds played.
    pub played: u64,
    /// What dealt the last blow, as a list says it: "Elite Ghoul". Empty if
    /// nobody knows.
    pub slain_by: String,
}

/// `runs` best first: the deepest, and of those as deep the highest level,
/// then the greatest worth, then the latest.
pub fn ranked(mut runs: Vec<PastRun>) -> Vec<PastRun> {
    runs.sort_by_key(|r| Reverse((r.depth, r.level, r.worth, r.ended_at)));
    runs
}

/// A handful of made-up past runs, ranked, for picturing the leaderboard
/// and for tests, as [`super::samples`] are for the characters.
pub fn past_samples() -> Vec<PastRun> {
    const DAY: u64 = 24 * 3600;
    let run =
        |name: &str, race, class, level, depth, kills, worth, played, by: &str, ago| PastRun {
            ended_at: SAMPLE_NOW - ago,
            name: name.to_string(),
            race,
            class,
            run_trait: Trait::ALL.into_iter().find(|t| t.def().class == class),
            level,
            depth,
            kills,
            worth,
            played,
            slain_by: by.to_string(),
        };
    use {Class::*, Race::*};
    ranked(vec![
        run(
            "Ilvane",
            Elf,
            Mage,
            14,
            13,
            412,
            48_210,
            4 * 3600 + 720,
            "Bone Abbot",
            5 * 60,
        ),
        run(
            "Brakka",
            Orc,
            Barbarian,
            9,
            8,
            230,
            9_875,
            2 * 3600 + 60,
            "Elite Ghoul",
            DAY,
        ),
        run(
            "Senna",
            Goblin,
            Ranger,
            9,
            8,
            188,
            14_020,
            6_300,
            "Dart trap",
            3 * DAY,
        ),
        run(
            "Ulf",
            Human,
            Barbarian,
            5,
            5,
            96,
            2_340,
            3_100,
            "Lord of the Layer",
            9 * DAY,
        ),
        run("Orrin", Human, Mage, 1, 1, 3, 112, 95, "Rat", 40 * DAY),
        run("Pip", Gnome, Ranger, 2, 1, 9, 240, 410, "", 70 * DAY),
    ])
}
