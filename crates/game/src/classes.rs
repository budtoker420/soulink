//! Every class, and everything that differs from one class to the next, in
//! one table: [`Class::def`] gives each class one [`ClassDef`] row, and the
//! rest of the game reads its facts from there (spec 4.6).
//!
//! To add a class: add its variant to [`Class`] and to [`Class::ALL`], write
//! its row in [`Class::def`], and draw its emblem (a list of [`Stroke`]s).
//! What other tables already keep by class stays there: its weapons
//! ([`crate::weapons::WeaponDef::class`]), its traits
//! ([`crate::traits::TraitDef::class`]), the enchants that do not suit it
//! ([`crate::enchants`]) and what the trainer teaches it
//! ([`crate::training::catalogue`]). The compiler points at each match that
//! has to learn of it.

use crate::{
    gear::Base,
    inventory_icons::{Ink, Stroke},
    items::{Attribute, Attributes, BackKind, OffHandKind, WeaponKind},
    traits::{self, Passive},
};

/// The classes (spec 4.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Class {
    Barbarian,
    Ranger,
    Mage,
}

/// Everything about one class that is not the character's own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClassDef {
    /// What it is called on the screens: "Barbarian".
    pub name: &'static str,
    /// The word a save writes for it. It never changes once saves carry
    /// it, whatever becomes of the name.
    pub key: &'static str,
    /// What it is known for, in a line: the class screen's.
    pub identity: &'static str,
    /// Its starting attributes, before anything is spent or worn.
    pub base: Attributes,
    /// The two attributes it leans on, strongest first: picked out on the
    /// class screen, and what its loot's bonuses lean to.
    pub primary: [Attribute; 2],
    /// The weapon it sets out with, one of its own.
    pub weapon: WeaponKind,
    /// The off-hand piece that goes with its weapons, if a hand is left
    /// for one: its loot leans to it and the merchant keeps one for it.
    pub off_hand: Option<OffHandKind>,
    /// What it wears on its back, most likely first: its loot leans to
    /// these, and the merchant keeps the first in place of an off-hand
    /// piece for a class with none.
    pub backs: &'static [BackKind],
    /// The base its plain starting chest piece is made as (see
    /// [`crate::gear`]): it carries what that base does.
    pub chest: Base,
    /// Health and mana potions on its belt at the start.
    pub potions: (usize, usize),
    /// Whether it spends mana as it fights: mana potions are found mostly
    /// by, and stocked mostly for, a class that does.
    pub spends_mana: bool,
    /// What it has from the start whatever else is picked, if anything.
    pub passive: Option<&'static Passive>,
    /// Its emblem, in strokes on a 16 x 16 grid.
    pub emblem: &'static [Stroke],
    /// What a save from before perk keys meant by each number in its
    /// `trained` line: the keys of its perks as its list stood then.
    /// Pinned, so a list that grows or is put in another order still reads
    /// those files as they were written. Empty for a class that came later.
    pub old_perks: &'static [&'static str],
}

impl Class {
    /// Every class, in the order the class screen shows them.
    pub const ALL: [Class; 3] = [Class::Barbarian, Class::Ranger, Class::Mage];

    /// Its row in the table.
    pub const fn def(self) -> &'static ClassDef {
        match self {
            Self::Barbarian => &ClassDef {
                name: "Barbarian",
                key: "barbarian",
                identity: "Heavy hitter but slow.",
                // STR, VIT, AGI, DEX, INT, WIS
                base: Attributes([15, 14, 8, 9, 5, 6]),
                primary: [Attribute::Strength, Attribute::Vitality],
                weapon: WeaponKind::Axe,
                off_hand: Some(OffHandKind::Shield),
                backs: &[BackKind::Cloak],
                chest: Base::Hauberk,
                potions: (2, 0),
                spends_mana: false,
                passive: None,
                emblem: BARBARIAN_EMBLEM,
                old_perks: &["thick-hide", "heavy-hands", "second-wind", "bulwark"],
            },
            Self::Ranger => &ClassDef {
                name: "Ranger",
                key: "ranger",
                identity: "Excels with bows.",
                base: Attributes([9, 10, 14, 15, 7, 8]),
                primary: [Attribute::Dexterity, Attribute::Agility],
                weapon: WeaponKind::Bow,
                // A bow takes both hands.
                off_hand: None,
                backs: &[BackKind::Quiver, BackKind::Cloak],
                chest: Base::Jerkin,
                potions: (2, 0),
                spends_mana: false,
                passive: None,
                emblem: RANGER_EMBLEM,
                old_perks: &["steady-aim", "fleet-foot", "quick-draw", "long-wind"],
            },
            Self::Mage => &ClassDef {
                name: "Mage",
                key: "mage",
                identity: "A master of magic but physically incapable.",
                // The Vitality of 5 is the 12 of someone who trained, less
                // Cracked the Books' 7.
                base: Attributes([5, 5, 8, 9, 15, 14]),
                primary: [Attribute::Intelligence, Attribute::Wisdom],
                weapon: WeaponKind::Wand,
                off_hand: Some(OffHandKind::Focus),
                backs: &[BackKind::Cloak],
                chest: Base::Robe,
                potions: (2, 1),
                spends_mana: true,
                passive: Some(&traits::CRACKED_THE_BOOKS),
                emblem: MAGE_EMBLEM,
                old_perks: &["deep-well", "quick-tongue", "wellspring", "arcane-mastery"],
            },
        }
    }

    pub fn name(self) -> &'static str {
        self.def().name
    }

    /// Its starting attributes.
    pub fn base_attributes(self) -> Attributes {
        self.def().base
    }

    /// The two attributes the class leans on, strongest first.
    pub fn primary_attributes(self) -> [Attribute; 2] {
        self.def().primary
    }

    /// The class a save writes as `key`.
    pub fn from_key(key: &str) -> Option<Class> {
        Self::ALL.into_iter().find(|c| c.def().key == key)
    }
}

/// A horned skull.
const BARBARIAN_EMBLEM: &[Stroke] = &[
    Stroke(1.0, 1.0, 2.0, 4.0, Ink::Ink),
    Stroke(2.0, 5.0, 3.0, 2.0, Ink::Ink),
    Stroke(13.0, 1.0, 2.0, 4.0, Ink::Ink),
    Stroke(11.0, 5.0, 3.0, 2.0, Ink::Ink),
    Stroke(0.5, 0.0, 1.0, 1.0, Ink::Ink),
    Stroke(14.5, 0.0, 1.0, 1.0, Ink::Ink),
    Stroke(5.0, 3.0, 6.0, 1.0, Ink::Ink),
    Stroke(4.0, 4.0, 8.0, 7.0, Ink::Ink),
    Stroke(5.0, 11.0, 6.0, 3.0, Ink::Ink),
    Stroke(5.0, 6.0, 2.0, 2.0, Ink::Hole),
    Stroke(9.0, 6.0, 2.0, 2.0, Ink::Hole),
    Stroke(5.5, 6.5, 1.0, 1.0, Ink::Accent),
    Stroke(9.5, 6.5, 1.0, 1.0, Ink::Accent),
    Stroke(7.5, 9.0, 1.0, 1.5, Ink::Hole),
    // The teeth.
    Stroke(6.0, 12.0, 0.5, 2.0, Ink::Hole),
    Stroke(7.5, 12.0, 0.5, 2.0, Ink::Hole),
    Stroke(9.0, 12.0, 0.5, 2.0, Ink::Hole),
];

/// A drawn bow with an arrow on the string.
const RANGER_EMBLEM: &[Stroke] = &[
    Stroke(6.0, 0.5, 2.0, 1.0, Ink::Ink),
    Stroke(4.5, 1.5, 1.5, 2.0, Ink::Ink),
    Stroke(3.5, 3.5, 1.5, 3.0, Ink::Ink),
    Stroke(3.0, 6.5, 1.5, 3.0, Ink::Ink),
    Stroke(3.5, 9.5, 1.5, 3.0, Ink::Ink),
    Stroke(4.5, 12.5, 1.5, 2.0, Ink::Ink),
    Stroke(6.0, 14.5, 2.0, 1.0, Ink::Ink),
    Stroke(2.5, 7.0, 2.5, 2.0, Ink::Accent),
    Stroke(7.5, 1.0, 0.5, 6.0, Ink::Accent),
    Stroke(7.5, 9.0, 0.5, 6.0, Ink::Accent),
    Stroke(8.0, 6.5, 1.0, 3.0, Ink::Accent),
    Stroke(6.0, 7.5, 8.0, 1.0, Ink::Ink),
    Stroke(13.0, 6.5, 1.0, 3.0, Ink::Ink),
    Stroke(14.0, 7.0, 1.0, 2.0, Ink::Ink),
    Stroke(15.0, 7.5, 0.75, 1.0, Ink::Ink),
    Stroke(5.0, 6.0, 2.0, 1.5, Ink::Accent),
    Stroke(5.0, 8.5, 2.0, 1.5, Ink::Accent),
];

/// An open eye under a crown of rays.
const MAGE_EMBLEM: &[Stroke] = &[
    Stroke(7.5, 0.5, 1.0, 3.0, Ink::Ink),
    Stroke(3.0, 2.0, 1.0, 2.0, Ink::Ink),
    Stroke(12.0, 2.0, 1.0, 2.0, Ink::Ink),
    Stroke(0.5, 5.0, 2.0, 1.0, Ink::Ink),
    Stroke(13.5, 5.0, 2.0, 1.0, Ink::Ink),
    Stroke(2.0, 8.0, 12.0, 2.0, Ink::Ink),
    Stroke(3.0, 7.0, 10.0, 4.0, Ink::Ink),
    Stroke(5.0, 6.0, 6.0, 6.0, Ink::Ink),
    Stroke(6.0, 7.0, 4.0, 4.0, Ink::Accent),
    Stroke(7.0, 8.0, 2.0, 2.0, Ink::Hole),
    Stroke(6.5, 7.5, 0.75, 0.75, Ink::Bone),
    Stroke(6.0, 13.0, 4.0, 1.0, Ink::Ink),
    Stroke(7.0, 14.0, 2.0, 1.5, Ink::Ink),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_holds_every_class_once_in_declaration_order() {
        // Each class and the one declared after it. Exhaustive, so a new
        // class breaks this until it is linked in where it was declared.
        let next = |c: Class| match c {
            Class::Barbarian => Some(Class::Ranger),
            Class::Ranger => Some(Class::Mage),
            Class::Mage => None,
        };
        let mut declared = vec![Class::Barbarian];
        while let Some(c) = declared.last().copied().and_then(next) {
            assert!(!declared.contains(&c), "{c:?} twice");
            declared.push(c);
        }
        assert_eq!(declared, Class::ALL);
    }

    #[test]
    fn rows_are_whole_and_apart() {
        for (i, c) in Class::ALL.into_iter().enumerate() {
            let d = c.def();
            assert!(!d.name.is_empty() && d.name.is_ascii(), "{c:?}");
            assert!(!d.identity.is_empty() && d.identity.is_ascii(), "{c:?}");
            // A save key is one lower-case word, and no two share one.
            assert!(
                !d.key.is_empty() && d.key.chars().all(|c| c.is_ascii_lowercase() || c == '-'),
                "{c:?}"
            );
            assert_eq!(Class::from_key(d.key), Some(c));
            // It leans on two different attributes.
            assert_ne!(d.primary[0], d.primary[1], "{c:?}");
            // It sets out with a weapon of its own, and an off-hand piece
            // only where the weapon leaves a hand free for one.
            assert_eq!(d.weapon.def().class, c, "{c:?}");
            assert!(!d.backs.is_empty(), "{c:?}");
            // It sets out in a chest piece, and one made for it.
            assert_eq!(
                d.chest.def().piece,
                crate::gear::Piece::Armour(crate::items::Slot::Chest),
                "{c:?}"
            );
            assert!(d.chest.suits(c), "{c:?}");
            for (n, back) in d.backs.iter().enumerate() {
                assert!(!d.backs[n + 1..].contains(back), "{c:?} {back:?} twice");
            }
            assert!(d.potions.0 >= 1, "{c:?} sets out with no health potion");
            assert!(!d.emblem.is_empty(), "{c:?}");
            for s in d.emblem {
                // Inside the emblem's grid.
                assert!(s.0 >= 0.0 && s.1 >= 0.0 && s.2 > 0.0 && s.3 > 0.0, "{c:?}");
                assert!(s.0 + s.2 <= 16.0 && s.1 + s.3 <= 16.0, "{c:?} {s:?}");
            }
            for other in &Class::ALL[i + 1..] {
                let o = other.def();
                assert_ne!(d.name, o.name, "{c:?} {other:?}");
                assert_ne!(d.key, o.key, "{c:?} {other:?}");
                assert_ne!(d.emblem, o.emblem, "{c:?} {other:?}");
            }
        }
        assert_eq!(Class::from_key("Barbarian"), None);
    }

    #[test]
    fn save_keys_stay_as_saves_have_them() {
        // Saves already carry these words: a class keeps its key for good.
        for (c, key) in [
            (Class::Barbarian, "barbarian"),
            (Class::Ranger, "ranger"),
            (Class::Mage, "mage"),
        ] {
            assert_eq!(c.def().key, key);
        }
    }

    #[test]
    fn old_perk_numbers_stay_as_saves_have_them() {
        // Files from before perk keys name these perks by number.
        for (c, old) in [
            (
                Class::Barbarian,
                ["thick-hide", "heavy-hands", "second-wind", "bulwark"],
            ),
            (
                Class::Ranger,
                ["steady-aim", "fleet-foot", "quick-draw", "long-wind"],
            ),
            (
                Class::Mage,
                ["deep-well", "quick-tongue", "wellspring", "arcane-mastery"],
            ),
        ] {
            assert_eq!(c.def().old_perks, old);
        }
        // Each is a perk the class can still learn.
        for c in Class::ALL {
            for key in c.def().old_perks {
                assert!(crate::training::by_key(c, key).is_some(), "{c:?} {key}");
            }
        }
    }
}
