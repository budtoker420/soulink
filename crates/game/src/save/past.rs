//! Past runs (spec 4.7): what is remembered of a character once death has
//! ended them, for the leaderboard ([`crate::runs_ui`]).
//!
//! Each run is a small file of its own beside the saves, with lines like a
//! save's ([`super::format`]). None is ever written over, so two copies of
//! the game need not wait for each other.

use std::cmp::Reverse;

use super::{
    SAMPLE_DAY, SAMPLE_NOW,
    format::{Lines, one_line},
};
use crate::{
    items::{Class, MAX_LEVEL},
    races::Race,
    traits::Trait,
};

/// The most characters of a name, or of what dealt the last blow, that are
/// read: more than the game writes of either.
const LONGEST: usize = 40;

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
    /// The day whose daily dungeon it was ([`crate::daily`]), if any.
    pub daily: Option<u32>,
    /// What dealt the last blow, as a list says it: "Elite Ghoul". Empty if
    /// nobody knows.
    pub slain_by: String,
}

impl PastRun {
    /// The run as the text of its file.
    pub(super) fn to_text(&self) -> String {
        let run_trait = self
            .run_trait
            .map_or_else(String::new, |t| format!("trait = {}\n", t.def().key));
        let daily = self
            .daily
            .map_or_else(String::new, |day| format!("daily = {day}\n"));
        format!(
            "ended_at = {}\nname = {}\nrace = {}\nclass = {}\n{run_trait}level = {}\n\
             depth = {}\nkills = {}\nworth = {}\nplayed = {}\n{daily}slain_by = {}\n",
            self.ended_at,
            one_line(&self.name),
            self.race.def().key,
            self.class.def().key,
            self.level,
            self.depth,
            self.kills,
            self.worth,
            self.played,
            one_line(&self.slain_by),
        )
    }

    /// Reads a run from the text of its file. Anything missing or wrong is
    /// an error saying what, as with a save; what is out of all bounds is
    /// brought within them.
    pub(super) fn parse(text: &str) -> Result<PastRun, String> {
        let lines = Lines::of(text);
        let shown = |text: &str| one_line(text).chars().take(LONGEST).collect();
        let class = lines.class()?;
        Ok(PastRun {
            ended_at: lines.num("ended_at")?,
            name: shown(lines.one("name")?),
            race: lines.race()?,
            class,
            run_trait: lines.run_trait(class)?,
            level: lines.num::<u32>("level")?.clamp(1, MAX_LEVEL),
            depth: lines.num::<u32>("depth")?.max(1),
            kills: lines.num("kills")?,
            worth: lines.num("worth")?,
            played: lines.num("played")?,
            daily: lines.daily()?,
            slain_by: shown(lines.one("slain_by")?),
        })
    }
}

/// `runs` best first: the deepest, and of those as deep the highest level,
/// then the greatest worth, then the latest. Before them all come the runs of
/// daily dungeons, the latest day first, and the best first within a day.
pub fn ranked(mut runs: Vec<PastRun>) -> Vec<PastRun> {
    runs.sort_by_key(|r| Reverse((r.daily, r.depth, r.level, r.worth, r.ended_at)));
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
            daily: None,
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

/// The same for runs of daily dungeons: three of the latest day, and one each
/// of two before.
pub fn daily_samples() -> Vec<PastRun> {
    let days = [0, 0, 0, 1, 3];
    let of = |(run, ago): (PastRun, u32)| PastRun {
        daily: Some(SAMPLE_DAY - ago),
        ended_at: SAMPLE_NOW - u64::from(ago) * 24 * 3600,
        ..run
    };
    ranked(past_samples().into_iter().zip(days).map(of).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_past_run_comes_back_from_its_text_exactly() {
        for mut run in past_samples() {
            assert_eq!(PastRun::parse(&run.to_text()), Ok(run.clone()));
            run.run_trait = None;
            let old = run.to_text();
            assert!(!old.contains("daily"), "{old}");
            assert_eq!(PastRun::parse(&old), Ok(run.clone()));
            run.daily = Some(20_819);
            let text = run.to_text();
            assert_eq!(text.replace("\ndaily = 20819\n", "\n"), old);
            assert_eq!(PastRun::parse(&text), Ok(run));
        }
    }

    #[test]
    fn a_broken_past_run_is_refused_and_a_wild_one_held_to_what_can_be() {
        let mut run = past_samples()[0].clone();
        run.name = "Senna\ndepth = 99".to_string();
        let good = run.to_text();
        assert_eq!(PastRun::parse(&good).unwrap().name, "Senna depth = 99");
        for key in ["ended_at", "class", "level", "depth", "worth", "slain_by"] {
            let bad = good.replace(&format!("{key} = "), "nothing = ");
            assert!(PastRun::parse(&bad).unwrap_err().contains(key), "{bad}");
        }
        for (line, bad) in [
            ("race = elf", "race = dwarf"),
            ("class = mage", "class = bard"),
            ("trait = ", "trait = no-"),
            ("kills = 412", "kills = -1"),
            ("worth = 48210", "worth = much"),
        ] {
            assert!(good.contains(line), "{line}: {good}");
            assert!(PastRun::parse(&good.replace(line, bad)).is_err(), "{bad}");
        }
        let wild = good
            .replace("\ndepth = 13", "\ndepth = 0")
            .replace("level = 14", "level = 4000000000")
            .replace("Bone Abbot", &"long ".repeat(1000));
        let wild = PastRun::parse(&wild).unwrap();
        assert_eq!((wild.depth, wild.level), (1, MAX_LEVEL));
        assert_eq!(wild.slain_by.chars().count(), LONGEST);
    }

    #[test]
    fn runs_are_ranked_by_depth_then_level_then_worth_then_the_latest() {
        let run = |depth, level, worth, ended_at| PastRun {
            depth,
            level,
            worth,
            ended_at,
            ..past_samples()[0].clone()
        };
        let best_first = vec![
            run(3, 1, 0, 1),
            run(2, 9, 0, 1),
            run(2, 8, 50, 1),
            run(2, 8, 40, 7),
            run(2, 8, 40, 6),
        ];
        let mut shuffled = best_first.clone();
        shuffled.reverse();
        shuffled.swap(0, 2);
        assert_eq!(ranked(shuffled), best_first);
    }

    #[test]
    fn daily_runs_come_first_by_day_and_within_one_as_any_are_ranked() {
        let run = |daily, depth| PastRun {
            daily,
            depth,
            ..past_samples()[0].clone()
        };
        let best_first = [
            run(Some(8), 2),
            run(Some(8), 1),
            run(Some(7), 9),
            run(None, 30),
            run(None, 4),
        ];
        let mut shuffled = best_first.to_vec();
        shuffled.reverse();
        shuffled.swap(0, 2);
        assert_eq!(ranked(shuffled), best_first);
    }
}
