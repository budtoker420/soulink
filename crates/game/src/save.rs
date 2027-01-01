//! Saved characters (spec 4.7): each run in progress is kept in a file of
//! its own, so several can wait alongside each other.
//!
//! Here is what the game's screens need to know of them: which there are
//! ([`Summary`]), and the order they are listed in ([`in_order`]). What a
//! save holds and how its file reads is in [`format`], where the files are
//! kept in [`store`], and how a running game is put into one and taken out
//! again in [`world`].

pub mod format;
pub mod past;
pub mod store;
pub mod world;

pub use past::{PastRun, daily_samples, past_samples, ranked};
pub use store::{Held, Lock, Store};

use crate::{items::Class, races::Race, run::FLOORS_PER_LAYER};

/// The time now, in seconds since the Unix epoch: when a save is written,
/// and what a list measures "how long ago" from. 0 if the clock is set
/// before then.
pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Names one saved character: its file's name, without the extension.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SaveId(pub String);

/// Where a saved character waits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Where {
    /// In [Town], its portal leading to the floor at depth `leads_to`.
    Town { leads_to: u32 },
    /// In [Town] on a visit by waystone, its portal leading back to the
    /// floor at `depth`, which they left part way through.
    Visit { depth: u32 },
    /// On the floor at `depth`, counted from the top and starting at 1.
    Floor { depth: u32 },
}

impl Where {
    /// As a list says it: "Town, before layer 2", "Town, away from layer 1
    /// floor 3" or "Layer 1  Floor 3/5".
    pub fn label(self) -> String {
        let layer = |depth: u32| (depth.max(1) - 1) / FLOORS_PER_LAYER + 1;
        match self {
            Where::Town { leads_to } => format!("Town, before layer {}", layer(leads_to)),
            Where::Visit { depth } => format!(
                "Town, away from layer {} floor {}",
                layer(depth),
                (depth.max(1) - 1) % FLOORS_PER_LAYER + 1
            ),
            Where::Floor { depth } => format!(
                "Layer {}  Floor {}/{}",
                layer(depth),
                (depth.max(1) - 1) % FLOORS_PER_LAYER + 1,
                FLOORS_PER_LAYER
            ),
        }
    }
}

/// What a list of saved characters says about one of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summary {
    pub id: SaveId,
    /// The character's name, e.g. "Brakka".
    pub name: String,
    pub race: Race,
    pub class: Class,
    pub level: u32,
    pub at: Where,
    /// Coin in the purse.
    pub currency: u64,
    /// Enemies slain this run.
    pub kills: u32,
    /// When it was last saved, in seconds since the Unix epoch.
    pub saved_at: u64,
    /// Whether death is the end of them
    /// ([`crate::items::Character::permadeath`]).
    pub permadeath: bool,
    /// The day whose daily dungeon they are in ([`crate::daily`]), if any.
    pub daily: Option<u32>,
    /// Why its file cannot be read, if it cannot. Only the id and the name
    /// then mean anything.
    pub unread: Option<String>,
}

impl Summary {
    /// What a list says of a file that cannot be read, and `why` it cannot.
    pub fn unread(id: SaveId, name: String, why: String) -> Summary {
        Summary {
            id,
            name,
            race: Race::Human,
            class: Class::ALL[0],
            level: 0,
            at: Where::Floor { depth: 0 },
            currency: 0,
            kills: 0,
            saved_at: 0,
            permadeath: true,
            daily: None,
            unread: Some(why),
        }
    }
}

/// `saves` in the order they are listed: by character, which is to say the
/// classes in their own order ([`Class::ALL`]) and within a class the one
/// played last first. Those that cannot be read come after them all.
pub fn in_order(mut saves: Vec<Summary>) -> Vec<Summary> {
    let class_rank = |c: Class| Class::ALL.iter().position(|&k| k == c).unwrap_or(0);
    saves.sort_by(|a, b| {
        (a.unread.is_some(), class_rank(a.class))
            .cmp(&(b.unread.is_some(), class_rank(b.class)))
            .then(b.saved_at.cmp(&a.saved_at))
            .then(a.id.cmp(&b.id))
    });
    saves
}

/// The moment [`samples`] were "saved" before.
pub const SAMPLE_NOW: u64 = 1_800_000_000;
/// The day it was ([`crate::daily`]).
const SAMPLE_DAY: u32 = (SAMPLE_NOW / (24 * 3600)) as u32;

/// A handful of made-up saved characters, in listing order, for picturing
/// the list and for tests. The headless modes show these and never read the
/// player's own.
pub fn samples() -> Vec<Summary> {
    let ago = |seconds: u64| SAMPLE_NOW - seconds;
    let save = |id: &str, name: &str, class, level, at, currency, kills, saved_at| Summary {
        id: SaveId(id.to_string()),
        name: name.to_string(),
        race: Race::Human,
        class,
        level,
        at,
        currency,
        kills,
        saved_at,
        permadeath: true,
        daily: None,
        unread: None,
    };
    // One whom death is not the end of.
    let undying = |s: Summary| Summary {
        permadeath: false,
        ..s
    };
    let of = |race: Race, s: Summary| Summary { race, ..s };
    // One in the daily dungeon of the day before.
    let daily = |s: Summary| Summary {
        daily: Some(SAMPLE_DAY - 1),
        ..s
    };
    in_order(vec![
        of(
            Race::Orc,
            save(
                "sample-1",
                "Brakka",
                Class::Barbarian,
                6,
                Where::Town { leads_to: 6 },
                1840,
                97,
                ago(40 * 60),
            ),
        ),
        undying(save(
            "sample-2",
            "Ulf",
            Class::Barbarian,
            2,
            Where::Floor { depth: 2 },
            61,
            14,
            ago(3 * 24 * 3600),
        )),
        of(
            Race::Goblin,
            daily(save(
                "sample-3",
                "Senna",
                Class::Ranger,
                4,
                Where::Floor { depth: 4 },
                512,
                48,
                ago(26 * 3600),
            )),
        ),
        of(
            Race::Elf,
            undying(save(
                "sample-4",
                "Ilvane",
                Class::Mage,
                9,
                Where::Floor { depth: 8 },
                12_650,
                203,
                ago(5 * 60),
            )),
        ),
        save(
            "sample-5",
            "Orrin",
            Class::Mage,
            1,
            Where::Town { leads_to: 1 },
            0,
            0,
            ago(40 * 24 * 3600),
        ),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn where_reads_as_the_hud_names_floors() {
        assert_eq!(Where::Floor { depth: 1 }.label(), "Layer 1  Floor 1/5");
        assert_eq!(Where::Floor { depth: 8 }.label(), "Layer 2  Floor 3/5");
        assert_eq!(Where::Floor { depth: 0 }.label(), "Layer 1  Floor 1/5");
        assert_eq!(Where::Town { leads_to: 1 }.label(), "Town, before layer 1");
        assert_eq!(Where::Town { leads_to: 6 }.label(), "Town, before layer 2");
        assert_eq!(
            Where::Visit { depth: 8 }.label(),
            "Town, away from layer 2 floor 3"
        );
    }

    #[test]
    fn saves_are_listed_by_class_and_then_the_last_played_first() {
        let listed = samples();
        let names: Vec<_> = listed.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["Brakka", "Ulf", "Senna", "Ilvane", "Orrin"]);
        // Whatever order they come in.
        let mut shuffled = listed.clone();
        shuffled.reverse();
        shuffled.swap(0, 2);
        assert_eq!(in_order(shuffled), listed);
    }
}
