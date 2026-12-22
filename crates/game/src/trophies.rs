//! The parts a boss can lose to a hunter, as things to look at.
//!
//! A trophy ([`crate::items::ItemKind::Trophy`]) is one word for what was
//! taken and then whose it was: "Severed Claw of the ..." (the words are the
//! boss's own, [`crate::bestiary::EnemyDef::trophies`]). The word is all
//! that says which part it is, so the part is read back from the name, as a
//! piece of gear's base is ([`crate::gear::Base::of_item`]), and a save has
//! nothing more to write.
//!
//! To add one: the word in the boss's row, its variant here, in
//! [`Trophy::ALL`] and in [`Trophy::name`], and its model in
//! `models/regalia/trophies.rs`.

use crate::{gear::named, items::Item};

/// A part taken from a boss.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Trophy {
    Horn,
    Crown,
    BurningEye,
    SeveredClaw,
    BrokenCrown,
    GildedHorn,
    Skull,
    Jaw,
    Finger,
    Rosary,
    Mitre,
    Crozier,
    Tusk,
    Tooth,
    Knuckle,
    Hide,
    Ear,
    Heart,
}

impl Trophy {
    /// Every part, boss by boss.
    pub const ALL: [Trophy; 18] = [
        Trophy::Horn,
        Trophy::Crown,
        Trophy::BurningEye,
        Trophy::SeveredClaw,
        Trophy::BrokenCrown,
        Trophy::GildedHorn,
        Trophy::Skull,
        Trophy::Jaw,
        Trophy::Finger,
        Trophy::Rosary,
        Trophy::Mitre,
        Trophy::Crozier,
        Trophy::Tusk,
        Trophy::Tooth,
        Trophy::Knuckle,
        Trophy::Hide,
        Trophy::Ear,
        Trophy::Heart,
    ];

    /// What it is called, before whose it was.
    pub fn name(self) -> &'static str {
        match self {
            Trophy::Horn => "Horn",
            Trophy::Crown => "Crown",
            Trophy::BurningEye => "Burning Eye",
            Trophy::SeveredClaw => "Severed Claw",
            Trophy::BrokenCrown => "Broken Crown",
            Trophy::GildedHorn => "Gilded Horn",
            Trophy::Skull => "Skull",
            Trophy::Jaw => "Jaw",
            Trophy::Finger => "Finger",
            Trophy::Rosary => "Rosary",
            Trophy::Mitre => "Mitre",
            Trophy::Crozier => "Crozier",
            Trophy::Tusk => "Tusk",
            Trophy::Tooth => "Tooth",
            Trophy::Knuckle => "Knuckle",
            Trophy::Hide => "Hide",
            Trophy::Ear => "Ear",
            Trophy::Heart => "Heart",
        }
    }

    /// The part `item` is. Only what stands before the "of" is read, so
    /// that a boss's own name is never taken for a piece of him; one with a
    /// name none of these know is a horn, as every trophy once was.
    pub fn of_item(item: &Item) -> Trophy {
        let part = item.name.split(" of ").next().unwrap_or_default();
        named(part, Self::ALL.into_iter(), Self::name).unwrap_or(Trophy::Horn)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{bestiary::EnemyKind, items::Class, loot, rng::Rng};

    #[test]
    fn every_word_a_boss_may_be_cut_up_by_is_a_part_and_no_other() {
        let words: Vec<&str> = EnemyKind::ALL
            .iter()
            .flat_map(|k| k.def().trophies.iter().copied())
            .collect();
        for word in &words {
            let part = named(word, Trophy::ALL.into_iter(), Trophy::name);
            assert_eq!(part.map(Trophy::name), Some(*word));
        }
        for part in Trophy::ALL {
            assert!(words.contains(&part.name()), "{part:?} is nobody's");
        }
    }

    #[test]
    fn a_trophy_is_known_by_its_name_whoever_it_was_taken_from() {
        let mut rng = Rng::new(9);
        let mut ids = crate::items::ItemIds::default();
        for depth in 1..60 {
            let item = loot::trophy(Class::Ranger, depth, &mut rng, &mut ids);
            let part = Trophy::of_item(&item);
            assert!(item.name.starts_with(part.name()), "{}", item.name);
            let old = Item {
                name: "Something Else".to_string(),
                ..item
            };
            assert_eq!(Trophy::of_item(&old), Trophy::Horn);
        }
    }
}
