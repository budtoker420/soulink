//! Valuables: jewellery found in the dungeon that is good for nothing but
//! selling (spec 4.5). A valuable is not worn, carries no bonus and no
//! enchant, and takes a cell of the pack until it is sold: for a little to
//! the merchant, for far more to the jeweller ([`crate::shop::Keeper`]).
//!
//! Every kind, and everything that differs from one kind to the next, is in
//! one table: [`Valuable::def`] gives each kind one [`ValuableDef`] row.
//!
//! To add a kind of valuable: add its variant to [`Valuable`] and to
//! [`Valuable::ALL`], write its row in [`Valuable::def`], and give it a
//! picture (in [`crate::inventory_icons`]). It lies on the floor as one of
//! the jewels already modelled, so it needs no model of its own. The
//! compiler points at each match that has to learn of it.
//!
//! What a piece is made of is its rarity's to say, in the rarity's own row
//! ([`words`]): a common one is copper or pewter, a rare one gold, a
//! legendary one a king's.

use crate::{
    inventory_icons::{Art, art},
    items::Rarity,
    models::Model,
};

/// A kind of valuable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Valuable {
    Brooch,
    Bangle,
    Necklace,
    Figurine,
    Goblet,
    Circlet,
}

/// Everything about one kind of valuable that is not the piece's own roll.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ValuableDef {
    /// What it is called on the screens, after what it is made of:
    /// "Brooch".
    pub name: &'static str,
    /// The word a save writes for it. It never changes once saves carry
    /// it, whatever becomes of the name.
    pub key: &'static str,
    /// What a common one is worth on the first floor, in coin.
    pub worth: u64,
    /// How often it turns up among valuables, against the others.
    pub weight: f32,
    /// Its picture on the screens.
    pub icon: &'static Art,
    /// The model it lies on the floor as.
    pub model: Model,
}

impl Valuable {
    /// Every kind, in declaration order: the order loot rolls them in.
    pub const ALL: [Valuable; 6] = [
        Valuable::Brooch,
        Valuable::Bangle,
        Valuable::Necklace,
        Valuable::Figurine,
        Valuable::Goblet,
        Valuable::Circlet,
    ];

    /// Its row in the table. The small things are the common finds and the
    /// least worth; a circlet is the prize.
    pub const fn def(self) -> &'static ValuableDef {
        match self {
            Self::Brooch => &ValuableDef {
                name: "Brooch",
                key: "brooch",
                worth: 10,
                weight: 24.0,
                icon: &art::BROOCH,
                model: Model::Trinket,
            },
            Self::Bangle => &ValuableDef {
                name: "Bangle",
                key: "bangle",
                worth: 12,
                weight: 22.0,
                icon: &art::BANGLE,
                model: Model::Ring,
            },
            Self::Necklace => &ValuableDef {
                name: "Necklace",
                key: "necklace",
                worth: 15,
                weight: 18.0,
                icon: &art::NECKLACE,
                model: Model::Amulet,
            },
            Self::Figurine => &ValuableDef {
                name: "Figurine",
                key: "figurine",
                worth: 17,
                weight: 14.0,
                icon: &art::FIGURINE,
                model: Model::Trinket,
            },
            Self::Goblet => &ValuableDef {
                name: "Goblet",
                key: "goblet",
                worth: 20,
                weight: 14.0,
                icon: &art::GOBLET,
                model: Model::Trinket,
            },
            Self::Circlet => &ValuableDef {
                name: "Circlet",
                key: "circlet",
                worth: 28,
                weight: 8.0,
                icon: &art::CIRCLET,
                model: Model::Ring,
            },
        }
    }

    pub fn name(self) -> &'static str {
        self.def().name
    }

    /// The kind a save calls `key`, if there is one.
    pub fn from_key(key: &str) -> Option<Valuable> {
        Self::ALL.into_iter().find(|v| v.def().key == key)
    }

    /// Each kind's weight, in [`Valuable::ALL`]'s order.
    pub fn weights() -> [f32; Self::ALL.len()] {
        Self::ALL.map(|v| v.def().weight)
    }
}

/// What a valuable of `rarity` is made of or set with, said before its
/// name: its rarity's own words ([`crate::items::RarityDef::valuable_words`]).
pub fn words(rarity: Rarity) -> &'static [&'static str] {
    rarity.def().valuable_words
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_holds_every_kind_once_in_declaration_order() {
        // Each kind and the one declared after it. Exhaustive, so a new
        // kind breaks this until it is linked in where it was declared.
        let next = |v: Valuable| match v {
            Valuable::Brooch => Some(Valuable::Bangle),
            Valuable::Bangle => Some(Valuable::Necklace),
            Valuable::Necklace => Some(Valuable::Figurine),
            Valuable::Figurine => Some(Valuable::Goblet),
            Valuable::Goblet => Some(Valuable::Circlet),
            Valuable::Circlet => None,
        };
        let mut declared = vec![Valuable::Brooch];
        while let Some(v) = declared.last().copied().and_then(next) {
            assert!(!declared.contains(&v), "{v:?} twice");
            declared.push(v);
        }
        assert_eq!(declared, Valuable::ALL);
    }

    #[test]
    fn rows_are_whole_and_apart() {
        for (i, v) in Valuable::ALL.into_iter().enumerate() {
            let d = v.def();
            assert!(!d.name.is_empty(), "{v:?}");
            assert!(d.worth > 0 && d.weight > 0.0, "{v:?}");
            // A save key is one lower-case word, and no two share one.
            assert!(
                !d.key.is_empty() && d.key.chars().all(|c| c.is_ascii_lowercase()),
                "{v:?}"
            );
            for other in &Valuable::ALL[i + 1..] {
                assert_ne!(d.key, other.def().key, "{v:?} {other:?}");
                assert_ne!(d.name, other.def().name, "{v:?} {other:?}");
                assert!(
                    !std::ptr::eq(d.icon, other.def().icon),
                    "{v:?} and {other:?} share a picture"
                );
            }
            assert_eq!(Valuable::from_key(d.key), Some(v));
            // No consumable is saved by the same word: a save tells the
            // two apart by it.
            assert!(crate::items::Consumable::from_key(d.key).is_none(), "{v:?}");
        }
    }

    #[test]
    fn save_keys_stay_as_saves_have_them() {
        // Saves carry these words: a kind keeps its key for good.
        for (v, key) in [
            (Valuable::Brooch, "brooch"),
            (Valuable::Bangle, "bangle"),
            (Valuable::Necklace, "necklace"),
            (Valuable::Figurine, "figurine"),
            (Valuable::Goblet, "goblet"),
            (Valuable::Circlet, "circlet"),
        ] {
            assert_eq!(v.def().key, key);
        }
    }

    #[test]
    fn the_rarer_the_piece_the_dearer_what_it_is_made_of() {
        // Every rarity has its own words, and no word serves two.
        for (i, r) in Rarity::ALL.into_iter().enumerate() {
            assert!(!words(r).is_empty(), "{r:?}");
            for other in &Rarity::ALL[i + 1..] {
                for w in words(r) {
                    assert!(!words(*other).contains(w), "{w} is {r:?}'s and {other:?}'s");
                }
            }
        }
        // The longest name there can be fits where names go.
        for r in Rarity::ALL {
            for w in words(r) {
                for v in Valuable::ALL {
                    let name = format!("{w} {}", v.name());
                    assert!(name.len() <= crate::loot::NAME_MAX, "{name}");
                }
            }
        }
    }

    #[test]
    fn the_prize_is_the_seldom_one() {
        // Worth rises as the weight falls: what is worth most turns up
        // least.
        for pair in Valuable::ALL.windows(2) {
            let (a, b) = (pair[0].def(), pair[1].def());
            assert!(a.worth < b.worth, "{} then {}", a.name, b.name);
            assert!(a.weight >= b.weight, "{} then {}", a.name, b.name);
        }
    }
}
