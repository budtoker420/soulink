//! Every class, and everything that differs from one class to the next, in
//! one table: [`Class::def`] gives each class one [`ClassDef`] row, and the
//! rest of the game reads its facts from there (spec 4.6).
//!
//! To add a class: add its variant to [`Class`] and to [`Class::ALL`], write
//! its row in [`Class::def`], and draw its emblem (a list of [`Stroke`]s).
//! What other tables already keep by class stays there: its weapons
//! ([`crate::weapons::WeaponDef::classes`]), its traits
//! ([`crate::traits::TraitDef::class`]), the enchants that do not suit it
//! ([`crate::enchants`]) and what the trainer teaches it
//! ([`crate::training::catalogue`]). The compiler points at each match that
//! has to learn of it.

use crate::{
    gear::Base,
    inventory_icons::{Ink, Stroke},
    items::{AttackKind, Attribute, Attributes, BackKind, Character, OffHandKind, WeaponKind},
    mastery,
    traits::{self, Passive, Trait},
};

/// The classes (spec 4.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Class {
    Barbarian,
    Ranger,
    Mage,
    Monk,
    Apprentice,
    Necromancer,
    Swashbuckler,
    Rogue,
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
    /// The attribute its damage comes from: Strength for steel, the bow and
    /// the fists, Wisdom for magic.
    pub damage: Attribute,
    /// The weapon it sets out with, one of its own.
    pub weapon: WeaponKind,
    /// The off-hand piece that goes with its weapons, if a hand is left
    /// for one: its loot leans to it and the merchant keeps one for it.
    pub off_hand: Option<OffHandKind>,
    /// What it wears on its back, most likely first: its loot leans to
    /// these, and the merchant keeps the first in place of an off-hand
    /// piece for a class with none.
    pub backs: &'static [BackKind],
    /// Points of damage its bare hands deal on top of anyone's (before
    /// Strength), as Ironhand's are added: a class that fights with its
    /// fists has fists worth fighting with.
    pub bare_hands: u32,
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
    pub const ALL: [Class; 8] = [
        Class::Barbarian,
        Class::Ranger,
        Class::Mage,
        Class::Monk,
        Class::Apprentice,
        Class::Necromancer,
        Class::Swashbuckler,
        Class::Rogue,
    ];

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
                damage: Attribute::Strength,
                weapon: WeaponKind::Axe,
                off_hand: Some(OffHandKind::Shield),
                backs: &[BackKind::Cloak],
                bare_hands: 0,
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
                damage: Attribute::Strength,
                weapon: WeaponKind::Bow,
                // A bow takes both hands.
                off_hand: None,
                backs: &[BackKind::Quiver, BackKind::Cloak],
                bare_hands: 0,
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
                damage: Attribute::Wisdom,
                weapon: WeaponKind::Wand,
                off_hand: Some(OffHandKind::Focus),
                backs: &[BackKind::Cloak],
                bare_hands: 0,
                chest: Base::Robe,
                potions: (2, 1),
                spends_mana: true,
                passive: Some(&traits::CRACKED_THE_BOOKS),
                emblem: MAGE_EMBLEM,
                old_perks: &["deep-well", "quick-tongue", "wellspring", "arcane-mastery"],
            },
            // The class ideas document's: tanky, with limited weaponry. It
            // fights with a quarterstaff or with its fists, and has no
            // passive.
            Self::Monk => &ClassDef {
                name: "Monk",
                key: "monk",
                identity: "Tanky, with limited weaponry.",
                base: Attributes([12, 15, 11, 10, 5, 7]),
                primary: [Attribute::Vitality, Attribute::Strength],
                damage: Attribute::Strength,
                weapon: WeaponKind::Quarterstaff,
                // A quarterstaff takes both hands.
                off_hand: None,
                backs: &[BackKind::Cloak],
                // Fists about as quick as a sword and as hard, a second.
                bare_hands: 5,
                chest: Base::Vestment,
                potions: (2, 0),
                spends_mana: false,
                passive: None,
                emblem: MONK_EMBLEM,
                old_perks: &[],
            },
            // The class ideas document's: a master of one. Good at nothing
            // in particular until it picks the one weapon it will know.
            Self::Apprentice => &ClassDef {
                name: "Apprentice",
                key: "apprentice",
                identity: "A master of one.",
                base: Attributes([11, 10, 10, 11, 10, 10]),
                primary: [Attribute::Strength, Attribute::Dexterity],
                damage: Attribute::Strength,
                weapon: WeaponKind::Sword,
                off_hand: Some(OffHandKind::Shield),
                backs: &[BackKind::Cloak],
                bare_hands: 0,
                chest: Base::Jerkin,
                potions: (2, 0),
                spends_mana: false,
                passive: Some(&traits::WEAPON_SPECIALIZATION),
                emblem: APPRENTICE_EMBLEM,
                old_perks: &[],
            },
            Self::Necromancer => &ClassDef {
                name: "Necromancer",
                key: "necromancer",
                identity: "Reanimates the dead.",
                base: Attributes([5, 8, 8, 7, 15, 14]),
                primary: [Attribute::Intelligence, Attribute::Wisdom],
                damage: Attribute::Wisdom,
                weapon: WeaponKind::Staff,
                // A staff takes both hands, but its wands leave one.
                off_hand: Some(OffHandKind::Focus),
                backs: &[BackKind::Cloak],
                bare_hands: 0,
                chest: Base::Robe,
                potions: (2, 1),
                spends_mana: true,
                passive: Some(&traits::PUTRID_MAGIC),
                emblem: NECROMANCER_EMBLEM,
                old_perks: &[],
            },
            Self::Swashbuckler => &ClassDef {
                name: "Swashbuckler",
                key: "swashbuckler",
                identity: "Excels with blades.",
                base: Attributes([13, 10, 11, 14, 6, 6]),
                primary: [Attribute::Dexterity, Attribute::Strength],
                damage: Attribute::Strength,
                weapon: WeaponKind::Sword,
                off_hand: Some(OffHandKind::Shield),
                backs: &[BackKind::Cloak],
                bare_hands: 0,
                chest: Base::Jerkin,
                potions: (2, 0),
                spends_mana: false,
                passive: Some(&traits::SEADOG),
                emblem: SWASHBUCKLER_EMBLEM,
                old_perks: &[],
            },
            Self::Rogue => &ClassDef {
                name: "Rogue",
                key: "rogue",
                identity: "Conniving and tricky.",
                base: Attributes([10, 9, 13, 14, 6, 9]),
                primary: [Attribute::Dexterity, Attribute::Agility],
                damage: Attribute::Strength,
                weapon: WeaponKind::Dagger,
                off_hand: Some(OffHandKind::Shield),
                backs: &[BackKind::Cloak],
                bare_hands: 0,
                chest: Base::Jerkin,
                potions: (2, 0),
                spends_mana: false,
                passive: Some(&traits::POISONED_WEAPON),
                emblem: ROGUE_EMBLEM,
                old_perks: &[],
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

/// Who goods are made for: the loot found and the merchant's stall lean to
/// what the class fights with and wears, and leave weapons alone for one
/// who may not take one up (spec 4.6, Ironfist).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wearer {
    pub class: Class,
    /// Whether they may take up a weapon.
    pub armed: bool,
    /// The one kind of weapon they fight with, for a class that makes one
    /// its own (the Apprentice): the only kind their goods lean to.
    pub specialty: Option<WeaponKind>,
    /// Whether they wear nothing heavier than leather (Well Disciplined):
    /// no plate and no mail is made for them.
    pub light: bool,
    /// How many times as lucky as anyone else they are with what they find
    /// in the dungeon (spec 4.6, Barter). The keepers' goods take no notice
    /// of it.
    pub luck: f32,
    /// Whether anyone fights beside them: the raised, or a Captain's
    /// deckhand.
    pub companions: bool,
}

impl Wearer {
    /// What `ch`'s class, their run's trait and their own kind of weapon
    /// make of them.
    pub fn of(ch: &Character) -> Wearer {
        Self::picked(ch.class, ch.run_trait, ch.specialty)
    }

    /// Someone of `class` with `run_trait` picked and, for a class that
    /// makes one its own, the kind of weapon `asked` for
    /// ([`mastery::settle`]).
    pub fn picked(class: Class, run_trait: Option<Trait>, asked: Option<WeaponKind>) -> Wearer {
        let own = run_trait.filter(|t| t.class() == class);
        Wearer {
            class,
            armed: !own.is_some_and(|t| t.def().weaponless),
            specialty: mastery::settle(class, own, asked),
            light: own.is_some_and(Trait::wears_light),
            luck: traits::loot_luck(own),
            companions: own == Some(Trait::Captain) || class == Class::Necromancer,
        }
    }

    /// The class whose goods serve them best: their own, but the Mage's for
    /// one who has made a staff or a wand their own (a robe, a focus, mana
    /// potions, Intelligence and Wisdom) and the Ranger's for one who has
    /// made a bow (leather, a quiver, Dexterity and Agility).
    pub fn kin(&self) -> Class {
        match self.specialty.map(|kind| kind.def().attack) {
            Some(AttackKind::Magic) => Class::Mage,
            Some(AttackKind::Ranged) => Class::Ranger,
            Some(AttackKind::Melee) | None => self.class,
        }
    }

    /// The kinds of weapon made for them: the one they have made their own,
    /// or else every kind their class fights with.
    pub fn weapons(&self) -> Vec<WeaponKind> {
        match self.specialty {
            Some(kind) => vec![kind],
            None => WeaponKind::of_class(self.class),
        }
    }

    /// The kind of weapon they set out with.
    pub fn starting(&self) -> WeaponKind {
        self.specialty
            .unwrap_or_else(|| WeaponKind::starting(self.class))
    }
}

impl From<Class> for Wearer {
    /// Anyone of `class`, as the class comes.
    fn from(class: Class) -> Wearer {
        Self::picked(class, None, None)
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

/// A raised fist, its wrist bound.
const MONK_EMBLEM: &[Stroke] = &[
    Stroke(4.0, 1.5, 8.0, 3.0, Ink::Ink),
    Stroke(3.0, 3.5, 10.0, 6.5, Ink::Ink),
    // Between the fingers, and the thumb across them.
    Stroke(5.75, 1.5, 0.5, 2.5, Ink::Hole),
    Stroke(7.75, 1.5, 0.5, 2.5, Ink::Hole),
    Stroke(9.75, 1.5, 0.5, 2.5, Ink::Hole),
    Stroke(3.0, 5.5, 6.0, 0.75, Ink::Hole),
    Stroke(4.5, 2.0, 0.75, 0.75, Ink::Bone),
    Stroke(6.5, 2.0, 0.75, 0.75, Ink::Bone),
    Stroke(8.5, 2.0, 0.75, 0.75, Ink::Bone),
    Stroke(10.5, 2.0, 0.75, 0.75, Ink::Bone),
    // The wrist, and the wraps round it.
    Stroke(4.5, 10.0, 7.0, 5.5, Ink::Ink),
    Stroke(4.0, 10.0, 8.0, 1.25, Ink::Accent),
    Stroke(4.25, 12.25, 7.5, 1.0, Ink::Accent),
    Stroke(4.0, 14.25, 8.0, 1.25, Ink::Accent),
];

/// A sword stood point up over an open book.
const APPRENTICE_EMBLEM: &[Stroke] = &[
    // The blade, with a line down the middle, and its hilt.
    Stroke(7.5, 0.0, 1.0, 1.0, Ink::Ink),
    Stroke(7.0, 1.0, 2.0, 6.0, Ink::Ink),
    Stroke(7.75, 1.5, 0.5, 5.5, Ink::Hole),
    Stroke(4.5, 7.0, 7.0, 1.0, Ink::Accent),
    Stroke(4.0, 6.5, 1.0, 1.0, Ink::Accent),
    Stroke(11.0, 6.5, 1.0, 1.0, Ink::Accent),
    Stroke(7.25, 8.0, 1.5, 2.0, Ink::Ink),
    // The pages, lifting towards the outside, and the boards under them.
    Stroke(1.0, 9.5, 4.5, 4.0, Ink::Ink),
    Stroke(5.5, 10.0, 2.0, 4.0, Ink::Ink),
    Stroke(10.5, 9.5, 4.5, 4.0, Ink::Ink),
    Stroke(8.5, 10.0, 2.0, 4.0, Ink::Ink),
    Stroke(2.0, 10.5, 3.5, 0.5, Ink::Hole),
    Stroke(2.0, 12.0, 3.5, 0.5, Ink::Hole),
    Stroke(10.5, 10.5, 3.5, 0.5, Ink::Hole),
    Stroke(10.5, 12.0, 3.5, 0.5, Ink::Hole),
    Stroke(0.5, 13.5, 6.5, 1.0, Ink::Accent),
    Stroke(9.0, 13.5, 6.5, 1.0, Ink::Accent),
    Stroke(6.0, 14.5, 4.0, 1.0, Ink::Accent),
];

/// A skull in a deep hood.
const NECROMANCER_EMBLEM: &[Stroke] = &[
    // The hood, and its fall to the shoulders.
    Stroke(6.5, 0.0, 3.0, 1.0, Ink::Accent),
    Stroke(4.5, 1.0, 7.0, 1.5, Ink::Accent),
    Stroke(3.0, 2.5, 10.0, 2.0, Ink::Accent),
    Stroke(2.0, 4.5, 12.0, 7.0, Ink::Accent),
    Stroke(1.0, 11.5, 14.0, 2.0, Ink::Accent),
    Stroke(0.5, 13.5, 15.0, 2.0, Ink::Accent),
    Stroke(5.5, 2.5, 5.0, 1.0, Ink::Hole),
    Stroke(4.5, 3.5, 7.0, 10.0, Ink::Hole),
    Stroke(5.5, 13.5, 5.0, 1.0, Ink::Hole),
    // The face in it.
    Stroke(6.0, 4.0, 4.0, 1.0, Ink::Ink),
    Stroke(5.5, 5.0, 5.0, 4.5, Ink::Ink),
    Stroke(6.0, 9.5, 4.0, 2.5, Ink::Ink),
    Stroke(6.0, 6.5, 1.5, 1.5, Ink::Hole),
    Stroke(8.5, 6.5, 1.5, 1.5, Ink::Hole),
    Stroke(7.5, 8.5, 1.0, 1.0, Ink::Hole),
    Stroke(6.5, 10.5, 0.5, 1.5, Ink::Hole),
    Stroke(7.75, 10.5, 0.5, 1.5, Ink::Hole),
    Stroke(9.0, 10.5, 0.5, 1.5, Ink::Hole),
];

/// A captain's hat, its brim turned up and braided.
const SWASHBUCKLER_EMBLEM: &[Stroke] = &[
    // The crown.
    Stroke(6.0, 1.0, 4.0, 1.0, Ink::Ink),
    Stroke(4.5, 2.0, 7.0, 2.0, Ink::Ink),
    Stroke(4.0, 4.0, 8.0, 3.0, Ink::Ink),
    // The brim, its corners turned up either side.
    Stroke(0.0, 2.5, 1.0, 3.0, Ink::Accent),
    Stroke(1.0, 4.0, 1.0, 2.5, Ink::Accent),
    Stroke(2.0, 5.5, 1.5, 2.0, Ink::Accent),
    Stroke(3.5, 6.5, 1.5, 1.5, Ink::Accent),
    Stroke(15.0, 2.5, 1.0, 3.0, Ink::Accent),
    Stroke(14.0, 4.0, 1.0, 2.5, Ink::Accent),
    Stroke(12.5, 5.5, 1.5, 2.0, Ink::Accent),
    Stroke(11.0, 6.5, 1.5, 1.5, Ink::Accent),
    Stroke(0.5, 5.5, 0.5, 5.0, Ink::Ink),
    Stroke(1.0, 6.5, 1.0, 5.5, Ink::Ink),
    Stroke(2.0, 7.5, 1.5, 5.0, Ink::Ink),
    Stroke(3.5, 8.0, 9.0, 5.0, Ink::Ink),
    Stroke(12.5, 7.5, 1.5, 5.0, Ink::Ink),
    Stroke(14.0, 6.5, 1.0, 5.5, Ink::Ink),
    Stroke(15.0, 5.5, 0.5, 5.0, Ink::Ink),
    Stroke(2.0, 12.5, 12.0, 0.75, Ink::Accent),
    Stroke(3.5, 13.0, 9.0, 1.0, Ink::Accent),
    // His colours on the front.
    Stroke(6.0, 4.5, 4.0, 3.0, Ink::Hole),
    Stroke(6.5, 7.5, 3.0, 1.0, Ink::Hole),
    Stroke(6.75, 5.5, 1.0, 1.0, Ink::Ink),
    Stroke(8.25, 5.5, 1.0, 1.0, Ink::Ink),
    Stroke(4.5, 8.5, 1.5, 1.0, Ink::Hole),
    Stroke(10.0, 8.5, 1.5, 1.0, Ink::Hole),
    Stroke(6.0, 9.0, 1.5, 1.0, Ink::Hole),
    Stroke(8.5, 9.0, 1.5, 1.0, Ink::Hole),
    Stroke(7.0, 9.5, 2.0, 1.0, Ink::Hole),
    Stroke(6.0, 10.0, 1.5, 1.0, Ink::Hole),
    Stroke(8.5, 10.0, 1.5, 1.0, Ink::Hole),
    Stroke(4.5, 10.5, 1.5, 1.0, Ink::Hole),
    Stroke(10.0, 10.5, 1.5, 1.0, Ink::Hole),
];

/// A dagger point down, and what drips from it.
const ROGUE_EMBLEM: &[Stroke] = &[
    Stroke(6.5, 0.0, 3.0, 1.5, Ink::Accent),
    Stroke(7.0, 1.5, 2.0, 2.5, Ink::Ink),
    Stroke(7.0, 2.0, 2.0, 0.5, Ink::Hole),
    Stroke(7.0, 3.0, 2.0, 0.5, Ink::Hole),
    Stroke(3.5, 4.0, 9.0, 1.25, Ink::Accent),
    Stroke(3.0, 4.5, 1.0, 1.5, Ink::Accent),
    Stroke(12.0, 4.5, 1.0, 1.5, Ink::Accent),
    Stroke(6.0, 5.25, 4.0, 4.75, Ink::Ink),
    Stroke(7.75, 5.25, 0.5, 5.25, Ink::Hole),
    Stroke(6.5, 10.0, 3.0, 1.0, Ink::Ink),
    Stroke(7.0, 11.0, 2.0, 1.0, Ink::Ink),
    Stroke(7.5, 12.0, 1.0, 1.0, Ink::Ink),
    Stroke(7.5, 14.0, 1.0, 1.75, Ink::Accent),
    Stroke(4.0, 9.0, 1.0, 1.5, Ink::Accent),
    Stroke(11.0, 11.0, 1.0, 1.5, Ink::Accent),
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
            Class::Mage => Some(Class::Monk),
            Class::Monk => Some(Class::Apprentice),
            Class::Apprentice => Some(Class::Necromancer),
            Class::Necromancer => Some(Class::Swashbuckler),
            Class::Swashbuckler => Some(Class::Rogue),
            Class::Rogue => None,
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
            assert!(d.weapon.def().classes.contains(&c), "{c:?}");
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
    fn a_class_s_damage_comes_from_what_its_weapon_wants() {
        use crate::items::AttackKind;
        for c in Class::ALL {
            let d = c.def();
            let want = match d.weapon.attack() {
                AttackKind::Magic => Attribute::Wisdom,
                AttackKind::Melee | AttackKind::Ranged => Attribute::Strength,
            };
            assert_eq!(d.damage, want, "{c:?}");
        }
    }

    #[test]
    fn only_the_monk_has_fists_worth_fighting_with() {
        use crate::{combat::FISTS, derived, items::Character};
        for c in Class::ALL {
            let bare = derived::base_weapon(&Character::new("Test", c));
            let per_second = bare.damage / (bare.windup + bare.recover);
            if c == Class::Monk {
                // About what a common sword deals on the first floor.
                let sword = WeaponKind::Sword.def().damage_per_second;
                assert!((per_second - sword).abs() < 2.0, "{per_second}");
                assert_eq!((bare.reach, bare.windup), (FISTS.reach, FISTS.windup));
            } else {
                assert_eq!(c.def().bare_hands, 0, "{c:?}");
                assert_eq!(bare.damage, FISTS.damage, "{c:?}");
            }
        }
        // A weapon in hand takes nothing from them.
        let mut ids = crate::items::ItemIds::new();
        let monk = crate::loot::starting_character(Class::Monk, 1, &mut ids);
        let staff = derived::base_weapon(&monk);
        assert_eq!(staff.reach, WeaponKind::Quarterstaff.def().handling.reach);
        let (low, high) = monk.inventory.damage();
        assert_eq!(staff.damage, (low + high) as f32 / 2.0);
    }

    #[test]
    fn save_keys_stay_as_saves_have_them() {
        // Saves already carry these words: a class keeps its key for good.
        for (c, key) in [
            (Class::Barbarian, "barbarian"),
            (Class::Ranger, "ranger"),
            (Class::Mage, "mage"),
            (Class::Monk, "monk"),
            (Class::Apprentice, "apprentice"),
            (Class::Necromancer, "necromancer"),
            (Class::Swashbuckler, "swashbuckler"),
            (Class::Rogue, "rogue"),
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
        // A class that came after perk keys has no old numbers to read.
        for c in &Class::ALL[3..] {
            assert!(c.def().old_perks.is_empty(), "{c:?}");
        }
        // Each is a perk the class can still learn.
        for c in Class::ALL {
            for key in c.def().old_perks {
                assert!(crate::training::by_key(c, key).is_some(), "{c:?} {key}");
            }
        }
    }
}
