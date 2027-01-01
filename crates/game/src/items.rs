//! Items, equipment and the character sheet: pure game logic, no graphics.
//!
//! An [`Inventory`] holds three kinds of place ([`Place`]): the fifteen
//! equipment slots of the paper doll, the backpack and the belt. Every change
//! goes through `equip`, `unequip`, `move_item`, `add` or `take`, which keep
//! these rules:
//!
//! - an equipped item sits in one of its own [`Item::slots`];
//! - the belt holds consumables only;
//! - a two-handed weapon in MainHand leaves OffHand empty;
//! - a refused change leaves the inventory exactly as it was.
//!
//! [`Character`] wraps an inventory with the class, level and attributes the
//! character sheet shows. The items themselves, and the kit a character
//! starts with, are made in `loot`; tests get a fully kitted character from
//! `sample_character`, built on that same generator.

#![allow(dead_code)]

use crate::{
    enchants::Enchantment,
    modifiers::Modification,
    races::Race,
    relics::Relic,
    traits::{Trait, TraitState},
};

/// Every kind of valuable is in [`crate::valuables`].
pub use crate::valuables::Valuable;
/// Every kind of weapon and what sets each apart is in [`crate::weapons`].
pub use crate::weapons::WeaponKind;

/// The six attributes (spec 4.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Attribute {
    Strength,
    Vitality,
    Agility,
    Dexterity,
    Intelligence,
    Wisdom,
}

impl Attribute {
    pub const ALL: [Attribute; 6] = [
        Attribute::Strength,
        Attribute::Vitality,
        Attribute::Agility,
        Attribute::Dexterity,
        Attribute::Intelligence,
        Attribute::Wisdom,
    ];

    /// "Strength".
    pub fn name(self) -> &'static str {
        match self {
            Self::Strength => "Strength",
            Self::Vitality => "Vitality",
            Self::Agility => "Agility",
            Self::Dexterity => "Dexterity",
            Self::Intelligence => "Intelligence",
            Self::Wisdom => "Wisdom",
        }
    }

    /// Three letters: "STR".
    pub fn short(self) -> &'static str {
        match self {
            Self::Strength => "STR",
            Self::Vitality => "VIT",
            Self::Agility => "AGI",
            Self::Dexterity => "DEX",
            Self::Intelligence => "INT",
            Self::Wisdom => "WIS",
        }
    }

    pub fn index(self) -> usize {
        self as usize
    }

    /// What the attribute governs (spec 4.6), for the character sheet:
    /// "Damage".
    pub fn governs(self) -> &'static str {
        match self {
            Self::Strength => "Damage",
            Self::Vitality => "Health and regeneration",
            Self::Agility => "Pace and stamina",
            Self::Dexterity => "Attack speed and stealth",
            Self::Intelligence => "Mana and casting speed",
            Self::Wisdom => "Spell power, cooldowns",
        }
    }
}

/// A value for each attribute. Used for base stats, item bonuses, totals and
/// differences (so values may be negative).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Attributes(pub [i32; 6]);

impl Attributes {
    pub const ZERO: Self = Self([0; 6]);

    pub fn get(&self, a: Attribute) -> i32 {
        self.0[a.index()]
    }

    pub fn set(&mut self, a: Attribute, v: i32) {
        self.0[a.index()] = v;
    }

    /// Element-wise sum.
    pub fn plus(self, other: Self) -> Self {
        Self(std::array::from_fn(|i| {
            self.0[i].saturating_add(other.0[i])
        }))
    }

    /// Element-wise `self - other`.
    pub fn minus(self, other: Self) -> Self {
        Self(std::array::from_fn(|i| {
            self.0[i].saturating_sub(other.0[i])
        }))
    }

    pub fn is_zero(&self) -> bool {
        self.0.iter().all(|&v| v == 0)
    }
}

/// How rare an item is. Higher tiers roll more and bigger bonuses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
}

/// Everything that is one rarity's own, in one place: what a piece of it
/// is called and how it shows, how much more it hits, guards and is worth
/// than a common, what it rolls, and how often it is found.
/// [`Rarity::def`] gives each its row. The order of [`Rarity::ALL`] is the
/// order of the tiers: luck favours the later ones (see `loot`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RarityDef {
    pub name: &'static str,
    /// What a save writes for it: never changed once shipped.
    pub key: u32,
    /// Its colour, sRGB: the standard rarity colours, pulled a little
    /// towards the muted palette so they sit in the scene while staying
    /// easy to tell apart. A cell's border takes its item's.
    pub colour: [u8; 3],
    /// How a piece of it shows on the floor.
    pub shine: Shine,
    /// How much harder a weapon of it hits than a common.
    pub damage: f32,
    /// How much more armour a piece of it gives than a common.
    pub armour: f32,
    /// How many attributes a piece of it gives a bonus to, and the least
    /// and the most each is on the first floor.
    pub bonuses: usize,
    pub bonus_range: (u32, u32),
    /// How many modifiers a piece of it carries ([`crate::modifiers`]).
    pub modifiers: usize,
    /// How many enchants a piece of it carries.
    pub enchants: usize,
    /// The part of an enchant's or a modifier's range its power rolls in, 0 to 1 (see
    /// [`crate::enchants::Enchant::power`]).
    pub enchant_band: (f32, f32),
    /// Which words the smith names a piece of it with.
    pub name_words: NameWords,
    /// Its weight in a roll for a found piece, before luck.
    pub drop_weight: f32,
    /// What it multiplies a piece's worth by.
    pub worth: u64,
    /// What a valuable of it is made of or set with, said before its name
    /// ("Silver Brooch"): one is picked at random. No word serves two
    /// rarities, so the name alone says what a piece will fetch.
    pub valuable_words: &'static [&'static str],
    /// What it multiplies a valuable's worth by: steeper than gear's, since
    /// a valuable has nothing but what it is made of. A copper brooch is
    /// pennies and a king's circlet a windfall.
    pub valuable_worth: u64,
}

/// How an item of some rarity shows on the floor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shine {
    /// The glint's size, 1 being the glint's model as built.
    pub size: f32,
    /// The glint's brightness, times the rarity colour.
    pub brightness: f32,
    /// How far the glint's brightness swells and ebbs, as a fraction of it.
    pub pulse: f32,
    /// The brightness of a gem or glowing eyes on the item, times the
    /// rarity colour.
    pub accent: f32,
    /// The strength of the small light thrown on the floor round it, times
    /// the rarity colour; 0 for none.
    pub light: f32,
}

/// The words the smith names a piece with when no enchant names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameWords {
    /// A plain word before the base: "Rusted Axe".
    Plain,
    /// A dark word before the base: "Grim Axe".
    Dark,
    /// A dark word before it and an ending after: "Grim Axe of Ash".
    DarkWithEnding,
}

impl Rarity {
    pub const ALL: [Rarity; 5] = [
        Rarity::Common,
        Rarity::Uncommon,
        Rarity::Rare,
        Rarity::Epic,
        Rarity::Legendary,
    ];

    /// Its row: everything that is this rarity's own (see [`RarityDef`]).
    ///
    /// Every item has a glint, so even a common one can be found in the
    /// dark; a common one's is small, pale, faint and steady. Each tier up
    /// is bigger, brighter and pulses more, and only the top two throw a
    /// little light, to spare the scene's few lights for the torches. The
    /// darker rarity colours (blue, purple) are pushed harder, so each tier
    /// is brighter to the eye than the one below. A common or uncommon piece
    /// carries no enchant; a rare one rolls in the lower part of each
    /// enchant's range, a legendary in the upper. Luck multiplies tier `i`'s
    /// drop weight by `luck^i`, so legendaries, tiny at a luck of 1, gain on
    /// every other tier as luck grows. How often each is sold is the
    /// keepers' own ([`crate::shop`]). A legendary is worth eight commons.
    pub const fn def(self) -> &'static RarityDef {
        match self {
            Self::Common => &RarityDef {
                name: "Common",
                key: 0,
                colour: [186, 180, 162],
                shine: Shine {
                    size: 0.6,
                    brightness: 0.35,
                    pulse: 0.0,
                    accent: 0.45,
                    light: 0.0,
                },
                damage: 1.0,
                armour: 1.0,
                bonuses: 1,
                bonus_range: (1, 1),
                modifiers: 0,
                enchants: 0,
                enchant_band: (0.0, 0.6),
                name_words: NameWords::Plain,
                drop_weight: 100.0,
                worth: 1,
                valuable_worth: 1,
                valuable_words: &["Copper", "Pewter", "Brass", "Tin"],
            },
            Self::Uncommon => &RarityDef {
                name: "Uncommon",
                key: 1,
                colour: [106, 172, 82],
                shine: Shine {
                    size: 0.75,
                    brightness: 0.8,
                    pulse: 0.08,
                    accent: 0.8,
                    light: 0.0,
                },
                damage: 1.15,
                armour: 1.2,
                bonuses: 1,
                bonus_range: (1, 2),
                modifiers: 1,
                enchants: 0,
                enchant_band: (0.0, 0.6),
                name_words: NameWords::Dark,
                drop_weight: 35.0,
                worth: 2,
                valuable_worth: 2,
                valuable_words: &["Silver", "Bronze", "Jet"],
            },
            Self::Rare => &RarityDef {
                name: "Rare",
                key: 2,
                colour: [86, 134, 212],
                shine: Shine {
                    size: 0.9,
                    brightness: 1.3,
                    pulse: 0.12,
                    accent: 1.4,
                    light: 0.0,
                },
                damage: 1.3,
                armour: 1.4,
                bonuses: 2,
                bonus_range: (1, 3),
                modifiers: 1,
                enchants: 1,
                enchant_band: (0.0, 0.6),
                name_words: NameWords::Dark,
                drop_weight: 10.0,
                worth: 3,
                valuable_worth: 3,
                valuable_words: &["Gold", "Electrum", "Amber"],
            },
            Self::Epic => &RarityDef {
                name: "Epic",
                key: 3,
                colour: [156, 98, 202],
                shine: Shine {
                    size: 1.05,
                    brightness: 1.8,
                    pulse: 0.16,
                    accent: 2.0,
                    light: 0.22,
                },
                damage: 1.5,
                armour: 1.65,
                bonuses: 3,
                bonus_range: (2, 3),
                modifiers: 1,
                enchants: 2,
                enchant_band: (0.2, 0.8),
                name_words: NameWords::DarkWithEnding,
                drop_weight: 2.5,
                worth: 5,
                valuable_worth: 6,
                valuable_words: &["Sapphire", "Emerald", "Ruby", "Opal"],
            },
            Self::Legendary => &RarityDef {
                name: "Legendary",
                key: 4,
                colour: [224, 138, 50],
                shine: Shine {
                    size: 1.25,
                    brightness: 2.0,
                    pulse: 0.2,
                    accent: 1.6,
                    light: 0.4,
                },
                damage: 1.75,
                armour: 1.95,
                bonuses: 3,
                bonus_range: (2, 4),
                modifiers: 2,
                enchants: 3,
                enchant_band: (0.4, 1.0),
                name_words: NameWords::DarkWithEnding,
                drop_weight: 0.02,
                worth: 8,
                valuable_worth: 15,
                valuable_words: &["Royal", "Starfire", "Pale King's"],
            },
        }
    }

    pub fn name(self) -> &'static str {
        self.def().name
    }

    /// The rarity a save wrote as `key`, if there is one.
    pub fn from_key(key: u32) -> Option<Rarity> {
        Self::ALL.into_iter().find(|r| r.def().key == key)
    }
}

/// An equipment slot on the character (the paper doll). A save names a
/// slot by its place in this list, so a new one goes at the end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Slot {
    Head,
    Neck,
    Shoulders,
    Chest,
    Hands,
    Waist,
    Legs,
    Feet,
    MainHand,
    OffHand,
    RingLeft,
    RingRight,
    Trinket,
    /// Over the shoulders and down the back: a cloak or a quiver.
    Back,
    /// A hook at the belt for a lantern: it takes no hand and nothing
    /// else's place.
    Lantern,
}

impl Slot {
    pub const ALL: [Slot; 15] = [
        Slot::Head,
        Slot::Neck,
        Slot::Shoulders,
        Slot::Chest,
        Slot::Hands,
        Slot::Waist,
        Slot::Legs,
        Slot::Feet,
        Slot::MainHand,
        Slot::OffHand,
        Slot::RingLeft,
        Slot::RingRight,
        Slot::Trinket,
        Slot::Back,
        Slot::Lantern,
    ];

    /// The seven slots an `ItemKind::Armour` piece may name.
    pub const ARMOUR: [Slot; 7] = [
        Slot::Head,
        Slot::Shoulders,
        Slot::Chest,
        Slot::Hands,
        Slot::Waist,
        Slot::Legs,
        Slot::Feet,
    ];

    /// "Main hand", "Left ring" and so on: shown on an empty slot's tooltip.
    pub fn name(self) -> &'static str {
        match self {
            Self::Head => "Head",
            Self::Neck => "Neck",
            Self::Shoulders => "Shoulders",
            Self::Chest => "Chest",
            Self::Hands => "Hands",
            Self::Waist => "Waist",
            Self::Legs => "Legs",
            Self::Feet => "Feet",
            Self::MainHand => "Main hand",
            Self::OffHand => "Off hand",
            Self::RingLeft => "Left ring",
            Self::RingRight => "Right ring",
            Self::Trinket => "Trinket",
            Self::Back => "Back",
            Self::Lantern => "Lantern",
        }
    }

    pub fn index(self) -> usize {
        self as usize
    }

    /// True for the seven armour slots (see [`Slot::ARMOUR`]).
    pub fn is_armour(self) -> bool {
        Self::ARMOUR.contains(&self)
    }
}

/// Off-hand pieces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OffHandKind {
    Shield,
    /// Magic focus, e.g. a skull or tome.
    Focus,
    /// A burning brand: no armour and no bonus, but it lights the dark
    /// round whoever holds it (see [`LightSource`]).
    Torch,
}

impl OffHandKind {
    pub const ALL: [OffHandKind; 3] = [OffHandKind::Shield, OffHandKind::Focus, OffHandKind::Torch];

    pub fn name(self) -> &'static str {
        match self {
            Self::Shield => "Shield",
            Self::Focus => "Focus",
            Self::Torch => "Torch",
        }
    }
}

/// A light the character carries, weakest first, so the greater of two is
/// the brighter. What each one's light is like is the world's to say.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LightSource {
    /// Held in the off hand ([`OffHandKind::Torch`]).
    Torch,
    /// Hung at the belt ([`ItemKind::Lantern`]): a bit more light than a
    /// torch, and both hands left free.
    Lantern,
}

/// What is worn on the back. Neither takes a hand, so either goes with any
/// weapon: a bow's quiver hangs here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BackKind {
    /// Cloth over the shoulders: a little armour.
    Cloak,
    /// No armour; it carries one more bonus instead.
    Quiver,
}

impl BackKind {
    pub const ALL: [BackKind; 2] = [BackKind::Cloak, BackKind::Quiver];

    pub fn name(self) -> &'static str {
        match self {
            Self::Cloak => "Cloak",
            Self::Quiver => "Quiver",
        }
    }
}

/// Melee, ranged or magic (spec 4.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttackKind {
    Melee,
    Ranged,
    Magic,
}

/// What a consumable does when used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Consumable {
    /// Restores this much health.
    HealthPotion(u32),
    /// Restores this much spell memory / mana.
    ManaPotion(u32),
    /// Reveals secret doors near the player for a while.
    SightElixir,
    /// Opens a portal to [Town] where the player stands, and back again to
    /// the floor as it was left (spec 4.1c). Not drunk: set down.
    Waystone,
    /// Hides a Rogue from what is near for a few seconds (see
    /// [`crate::smoke`]). Not drunk: thrown.
    SmokeBomb,
    /// Makes a Rogue's poison stronger for a number of hits (see
    /// [`crate::poison`]). Not drunk: run along the blade.
    VenomVial,
    /// Refills stamina.
    FightersTonic,
    /// Chills every enemy where it bursts (see [`crate::frost`]). Not drunk:
    /// thrown.
    FrostFlask,
    /// Makes a number of hits with any weapon cause bleeding (see
    /// [`crate::poison`]). Not drunk: run along the weapon.
    BarbedOil,
    /// Puts a Death Mark on the enemy looked at. Not drunk: lit.
    BlackCandle,
    /// Maps what of the floor can be walked to. Not drunk: read.
    FloorChart,
}

/// Everything that is one kind of consumable's own, in one place: what it
/// is called, what a save calls it, what it is worth and how its line reads.
/// [`Consumable::def`] gives each its row; a potion's amount is on the
/// potion itself, not here. What it does when used is `potions`' (and a
/// waystone's the world's), how it looks the screens', and where it is
/// found and sold `loot`'s and the merchant's.
#[derive(Debug, Clone, Copy)]
pub struct ConsumableDef {
    /// Its name, after the size word a potion takes for its depth.
    pub name: &'static str,
    /// What a save calls it: lower case ASCII, never changed once shipped.
    /// A kind that holds an amount writes it after.
    pub key: &'static str,
    /// What it is worth on the first floor, in coin; a consumable is always
    /// common and has no bonuses, so this is all its worth.
    pub worth: u64,
    /// Its one-line summary, for a potion holding the amount given.
    pub summary: fn(u32) -> String,
    /// The only class that can use it, for what is no use to the rest.
    pub class: Option<Class>,
}

impl Consumable {
    /// Every kind, in declaration order, a potion holding nothing.
    pub const KINDS: [Consumable; 11] = [
        Consumable::HealthPotion(0),
        Consumable::ManaPotion(0),
        Consumable::SightElixir,
        Consumable::Waystone,
        Consumable::SmokeBomb,
        Consumable::VenomVial,
        Consumable::FightersTonic,
        Consumable::FrostFlask,
        Consumable::BarbedOil,
        Consumable::BlackCandle,
        Consumable::FloorChart,
    ];

    /// Its kind's row (see [`ConsumableDef`]).
    pub const fn def(self) -> &'static ConsumableDef {
        match self {
            Self::HealthPotion(_) => &ConsumableDef {
                name: "Health Potion",
                key: "health",
                // Potions are cheap.
                worth: 15,
                summary: |n| format!("Health potion  +{n} health"),
                class: None,
            },
            Self::ManaPotion(_) => &ConsumableDef {
                name: "Mana Potion",
                key: "mana",
                worth: 12,
                summary: |n| format!("Mana potion  +{n} mana"),
                class: None,
            },
            Self::SightElixir => &ConsumableDef {
                name: "Sight Elixir",
                key: "sight",
                // An elixir less so.
                worth: 30,
                summary: |_| "Sight elixir  reveals secret doors".to_string(),
                class: None,
            },
            // A save has read its key since waystones came in; files from
            // before hold none, so they read as they always did and the
            // version stands.
            Self::Waystone => &ConsumableDef {
                name: "Waystone",
                key: "waystone",
                // Worth two elixirs: a full rest and a trip to the merchant
                // in the middle of a layer. The merchant asks this for one
                // and pays an eighth (7 coin on the first floor).
                worth: 60,
                summary: |_| "Waystone  opens a portal to town and back".to_string(),
                class: None,
            },
            // Only the black market has these two (spec 4.6). Each is asked
            // a little over a potion: it wins a moment, not health.
            Self::SmokeBomb => &ConsumableDef {
                name: "Smoke Bomb",
                key: "smoke",
                worth: 24,
                summary: |_| "Smoke bomb  enemies near you lose you".to_string(),
                class: Some(Class::Rogue),
            },
            Self::VenomVial => &ConsumableDef {
                name: "Venom Vial",
                key: "venom",
                worth: 20,
                summary: |_| "Venom vial  your poison is twice as strong".to_string(),
                class: Some(Class::Rogue),
            },
            // Stamina comes back by itself in seconds, so a refill is worth
            // less than a potion.
            Self::FightersTonic => &ConsumableDef {
                name: "Fighter's Tonic",
                key: "tonic",
                worth: 10,
                summary: |_| "Fighter's tonic  refills your stamina".to_string(),
                class: None,
            },
            Self::FrostFlask => &ConsumableDef {
                name: "Frost Flask",
                key: "frost",
                worth: 22,
                summary: |_| "Frost flask  chills enemies where it bursts".to_string(),
                class: None,
            },
            Self::BarbedOil => &ConsumableDef {
                name: "Barbed Oil",
                key: "oil",
                worth: 20,
                summary: |_| "Barbed oil  your hits cause bleeding".to_string(),
                class: None,
            },
            Self::BlackCandle => &ConsumableDef {
                name: "Black Candle",
                key: "candle",
                worth: 35,
                summary: |_| "Black candle  puts a Death Mark on an enemy".to_string(),
                class: None,
            },
            Self::FloorChart => &ConsumableDef {
                name: "Floor Chart",
                key: "chart",
                worth: 35,
                summary: |_| "Floor chart  maps the floor around you".to_string(),
                class: None,
            },
        }
    }

    /// What it holds: a potion's amount, `None` for a kind that holds none.
    pub fn amount(self) -> Option<u32> {
        match self {
            Self::HealthPotion(n) | Self::ManaPotion(n) => Some(n),
            _ => None,
        }
    }

    /// The same kind holding `amount`; a kind that holds none is itself.
    pub fn with_amount(self, amount: u32) -> Consumable {
        match self {
            Self::HealthPotion(_) => Self::HealthPotion(amount),
            Self::ManaPotion(_) => Self::ManaPotion(amount),
            _ => self,
        }
    }

    /// The kind a save calls `key`, a potion holding nothing, if there is
    /// one.
    pub fn from_key(key: &str) -> Option<Consumable> {
        Self::KINDS.into_iter().find(|c| c.def().key == key)
    }

    /// Its one-line summary (see [`Item::summary`]).
    pub fn summary(self) -> String {
        (self.def().summary)(self.amount().unwrap_or(0))
    }
}

/// What an item is, beyond its name and bonuses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemKind {
    Weapon {
        kind: WeaponKind,
        min_damage: u32,
        max_damage: u32,
    },
    OffHand {
        kind: OffHandKind,
        armour: u32,
    },
    /// Worn in the Back slot: a cloak or a quiver.
    Back {
        kind: BackKind,
        armour: u32,
    },
    /// Worn in exactly one of the armour slots: Head, Shoulders, Chest,
    /// Hands, Waist, Legs or Feet.
    Armour {
        slot: Slot,
        armour: u32,
    },
    Amulet,
    Ring,
    Trinket,
    /// Taken from a layer's boss by a Big Game Hunter (spec 4.6): worn in
    /// the Trinket slot as a trinket is, and worth far more to the merchant.
    /// Only a boss leaves one; the merchant never stocks one.
    Trophy,
    /// Hung in the Lantern slot, where it shines (see [`LightSource`]).
    /// A plain tool: no armour, no bonuses, no enchants.
    Lantern,
    Consumable(Consumable),
    /// Jewellery found in the dungeon that is good only for selling (see
    /// [`crate::valuables`]): never worn, no bonuses, no enchants. The
    /// jeweller pays far more for one than the merchant does.
    Valuable(Valuable),
}

/// Unique within a run, so the screen can track an item as it moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ItemId(pub u32);

/// Hands out item ids for one run, so no two items in it share one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemIds {
    next: u32,
}

impl ItemIds {
    pub fn new() -> Self {
        Self { next: 1 }
    }

    /// Ids from `next` on: where a saved run left off. Never below 1.
    pub fn starting_at(next: u32) -> Self {
        Self { next: next.max(1) }
    }

    /// The id [`ItemIds::next`] would give, without taking it.
    pub fn peek(&self) -> u32 {
        self.next
    }

    /// The next unused id; past the last there is, they begin again.
    pub fn next(&mut self) -> ItemId {
        let id = ItemId(self.next);
        self.next = self.next.checked_add(1).unwrap_or(1);
        id
    }
}

impl Default for ItemIds {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub id: ItemId,
    /// e.g. "Grim Iron Helm".
    pub name: String,
    pub rarity: Rarity,
    pub kind: ItemKind,
    /// Attribute bonuses this item gives while equipped. Zero for consumables.
    pub bonuses: Attributes,
    /// The floor depth it was generated for.
    pub item_level: u32,
    /// What it is enchanted with (see [`crate::enchants`]): none on common
    /// and uncommon gear and on consumables, more the rarer it is.
    pub enchants: Vec<Enchantment>,
    /// The modifiers it carries (see [`crate::modifiers`]): none on common
    /// gear and on consumables.
    pub modifiers: Vec<Modification>,
}

/// The longest `Item::summary` aims for, in characters.
const SUMMARY_MAX: usize = 60;

impl Item {
    /// The slots this item may go in, in order of preference. Empty for
    /// consumables. A ring may go in either ring slot; a weapon (one- or
    /// two-handed) goes in MainHand only. An `Armour` piece naming a slot
    /// that is not an armour slot is a bug and fits nowhere.
    pub fn slots(&self) -> &'static [Slot] {
        match self.kind {
            ItemKind::Weapon { .. } => &[Slot::MainHand],
            ItemKind::OffHand { .. } => &[Slot::OffHand],
            ItemKind::Back { .. } => &[Slot::Back],
            ItemKind::Armour { slot, .. } => match slot {
                Slot::Head => &[Slot::Head],
                Slot::Shoulders => &[Slot::Shoulders],
                Slot::Chest => &[Slot::Chest],
                Slot::Hands => &[Slot::Hands],
                Slot::Waist => &[Slot::Waist],
                Slot::Legs => &[Slot::Legs],
                Slot::Feet => &[Slot::Feet],
                Slot::Neck
                | Slot::MainHand
                | Slot::OffHand
                | Slot::RingLeft
                | Slot::RingRight
                | Slot::Trinket
                | Slot::Back
                | Slot::Lantern => &[],
            },
            ItemKind::Amulet => &[Slot::Neck],
            ItemKind::Ring => &[Slot::RingLeft, Slot::RingRight],
            ItemKind::Trinket | ItemKind::Trophy => &[Slot::Trinket],
            ItemKind::Lantern => &[Slot::Lantern],
            ItemKind::Consumable(_) | ItemKind::Valuable(_) => &[],
        }
    }

    /// The light it gives while equipped, if it is one.
    pub fn light(&self) -> Option<LightSource> {
        match self.kind {
            ItemKind::OffHand {
                kind: OffHandKind::Torch,
                ..
            } => Some(LightSource::Torch),
            ItemKind::Lantern => Some(LightSource::Lantern),
            _ => None,
        }
    }

    pub fn is_consumable(&self) -> bool {
        matches!(self.kind, ItemKind::Consumable(_))
    }

    /// True for a valuable: jewellery that is only for selling.
    pub fn is_valuable(&self) -> bool {
        matches!(self.kind, ItemKind::Valuable(_))
    }

    /// True for two-handed weapons.
    pub fn two_handed(&self) -> bool {
        matches!(self.kind, ItemKind::Weapon { kind, .. } if kind.two_handed())
    }

    /// Armour value (armour pieces, off-hands and what is worn on the
    /// back), else 0.
    pub fn armour(&self) -> u32 {
        match self.kind {
            ItemKind::OffHand { armour, .. }
            | ItemKind::Back { armour, .. }
            | ItemKind::Armour { armour, .. } => armour,
            _ => 0,
        }
    }

    /// One short line for the screen's status bar, e.g. "Rare Bow  4-9 dmg"
    /// or "Uncommon Chest armour  12 armour" or "Health potion  +40 health".
    /// Jewellery, and off-hands and back pieces without armour, list their
    /// bonuses instead ("Rare Ring  +3 STR +2 DEX"), as many as fit. Always ASCII and at most
    /// 60 characters.
    pub fn summary(&self) -> String {
        let r = self.rarity.name();
        match self.kind {
            ItemKind::Weapon {
                kind,
                min_damage,
                max_damage,
            } => format!("{r} {}  {min_damage}-{max_damage} dmg", kind.name()),
            ItemKind::OffHand {
                kind: OffHandKind::Torch,
                ..
            } => "Torch  lights the way, held in the off hand".to_string(),
            ItemKind::Lantern => "Lantern  lights the way and leaves both hands free".to_string(),
            ItemKind::OffHand { kind, armour } if armour > 0 => {
                format!("{r} {}  {armour} armour", kind.name())
            }
            ItemKind::OffHand { kind, .. } => self.with_bonuses(format!("{r} {}", kind.name())),
            ItemKind::Back { kind, armour } if armour > 0 => {
                format!("{r} {}  {armour} armour", kind.name())
            }
            ItemKind::Back { kind, .. } => self.with_bonuses(format!("{r} {}", kind.name())),
            ItemKind::Armour { slot, armour } => {
                format!("{r} {} armour  {armour} armour", slot.name())
            }
            ItemKind::Amulet => self.with_bonuses(format!("{r} Amulet")),
            ItemKind::Ring => self.with_bonuses(format!("{r} Ring")),
            ItemKind::Trinket => self.with_bonuses(format!("{r} Trinket")),
            ItemKind::Trophy => self.with_bonuses(format!("{r} Trophy")),
            ItemKind::Consumable(what) => what.summary(),
            ItemKind::Valuable(what) => {
                format!("{r} {}  for selling: the jeweller pays most", what.name())
            }
        }
    }

    /// Whether this and `other` can share a cell: consumables of one kind,
    /// and potions only of one amount.
    pub fn stacks_with(&self, other: &Item) -> bool {
        self.is_consumable() && self.kind == other.kind
    }

    /// `head` followed by "  +3 STR -1 DEX ...", stopping before the line
    /// would pass `SUMMARY_MAX`.
    fn with_bonuses(&self, head: String) -> String {
        let mut out = head;
        let mut sep = "  ";
        for a in Attribute::ALL {
            let v = self.bonuses.get(a);
            if v == 0 {
                continue;
            }
            let part = format!("{sep}{v:+} {}", a.short());
            if out.len() + part.len() > SUMMARY_MAX {
                break;
            }
            out.push_str(&part);
            sep = " ";
        }
        out
    }
}

/// Number of backpack cells.
pub const BACKPACK_SIZE: usize = 30;
/// Number of belt cells, for consumables only.
pub const BELT_SIZE: usize = 6;
/// The most identical consumables one cell holds (see [`Item::stacks_with`]).
pub const STACK: usize = 3;

/// Why an inventory move was refused. The screen shows `message()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvError {
    /// Nothing at that place.
    Empty,
    /// The item cannot go in that slot or cell.
    WrongSlot,
    /// No free backpack cell for what would have to come off.
    BackpackFull,
    /// Only consumables go on the belt.
    NotConsumable,
    /// A relic is worn already ([`crate::relics`]).
    OneRelic,
}

impl InvError {
    pub fn message(self) -> &'static str {
        match self {
            Self::Empty => "Nothing there",
            Self::WrongSlot => "It doesn't go there",
            Self::BackpackFull => "Your pack is full",
            Self::NotConsumable => "Only potions and the like go on the belt",
            Self::OneRelic => "You can wear only one relic",
        }
    }
}

/// A place an item can be: an equipment slot, a backpack cell or a belt cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Place {
    Equipped(Slot),
    Backpack(usize),
    Belt(usize),
}

/// What one place holds: nothing, an item, or up to [`STACK`] that stack
/// ([`Item::stacks_with`]). The last is on top: the one seen, and the next
/// to be used.
type Cell = Vec<Item>;

/// What the character carries and wears.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Inventory {
    equipped: [Cell; Slot::ALL.len()],
    backpack: [Cell; BACKPACK_SIZE],
    belt: [Cell; BELT_SIZE],
}

impl Inventory {
    pub fn new() -> Self {
        Self::default()
    }

    /// The item at `place`, if any: the top one of a stack. Out-of-range
    /// cells are `None`.
    pub fn get(&self, place: Place) -> Option<&Item> {
        self.cell(place)?.last()
    }

    /// How many items are at `place`: more than one only in a stack.
    pub fn count(&self, place: Place) -> usize {
        self.cell(place).map_or(0, Vec::len)
    }

    /// The belt cell a consumable like `item` goes in: the first stack with
    /// room for it, else the first empty cell. None for anything else, and
    /// when there is no room.
    pub fn belt_cell_for(&self, item: &Item) -> Option<usize> {
        if !item.is_consumable() {
            return None;
        }
        Self::cell_for(&self.belt, item)
    }

    pub fn equipped(&self, slot: Slot) -> Option<&Item> {
        self.get(Place::Equipped(slot))
    }

    /// Puts `item` straight into `place`, as a saved inventory is laid out
    /// again: nothing is moved to make room and nothing else is taken off.
    /// Onto items it stacks with it is laid on top.
    /// False, and nothing changes, if there is no such cell, it is taken,
    /// or `item` is not a thing that goes there (see
    /// [`Inventory::check_fits`]) with what the other hand holds.
    pub fn restore(&mut self, place: Place, item: Item) -> bool {
        let hands_full = match place {
            Place::Equipped(Slot::MainHand) => {
                item.two_handed() && self.equipped(Slot::OffHand).is_some()
            }
            Place::Equipped(Slot::OffHand) => self.off_hand_blocked(),
            _ => false,
        };
        if hands_full || Self::check_fits(&item, place).is_err() {
            return false;
        }
        match self.cell_mut(place) {
            Some(cell) if cell.is_empty() || joins(cell, &item) => {
                cell.push(item);
                true
            }
            _ => false,
        }
    }

    /// The kind of weapon in MainHand; `None` for bare hands.
    pub fn held(&self) -> Option<WeaponKind> {
        match self.equipped(Slot::MainHand)?.kind {
            ItemKind::Weapon { kind, .. } => Some(kind),
            _ => None,
        }
    }

    /// True while a two-handed weapon is in MainHand: the screen draws
    /// OffHand as blocked. (OffHand itself is always empty then.)
    pub fn off_hand_blocked(&self) -> bool {
        self.equipped(Slot::MainHand).is_some_and(Item::two_handed)
    }

    /// The brightest light among what is equipped: a lantern over a torch.
    /// None when neither is; one in the pack lights nothing.
    pub fn light(&self) -> Option<LightSource> {
        self.equipped.iter().flatten().filter_map(Item::light).max()
    }

    /// Puts `item` in the backpack: on the first stack with room for it,
    /// else in the first free cell. Gives it back if there is neither.
    pub fn add(&mut self, item: Item) -> Result<Place, Item> {
        match Self::cell_for(&self.backpack, &item) {
            Some(i) => {
                self.backpack[i].push(item);
                Ok(Place::Backpack(i))
            }
            None => Err(item),
        }
    }

    /// Equips the item at `from` (a backpack or belt cell) into its best slot:
    /// the first empty one of `item.slots()`, else the first. Whatever was in
    /// that slot goes back into `from`'s cell. Equipping a two-handed weapon
    /// also takes off the off-hand piece, into a free backpack cell
    /// (BackpackFull if none, and then nothing changes). A second relic is
    /// refused (OneRelic), but not one that takes the first off. Equipping an
    /// off-hand piece while a two-handed weapon is held takes the weapon off
    /// the same way. Returns the slot used.
    ///
    /// `from`'s own cell counts as free once its item has left it, so
    /// equipping a two-hander into an empty MainHand always has room for the
    /// off-hand piece. If `from` is already an equipment slot the item is
    /// already worn: Ok with that slot, and nothing changes. Consumables give
    /// WrongSlot; an empty or out-of-range `from` gives Empty.
    pub fn equip(&mut self, from: Place) -> Result<Slot, InvError> {
        let item = self.get(from).ok_or(InvError::Empty)?;
        if let Place::Equipped(slot) = from {
            return Ok(slot);
        }
        let slot = self.best_slot(item).ok_or(InvError::WrongSlot)?;
        let to = Place::Equipped(slot);
        if let Some(old) = self.get(to) {
            Self::check_fits(old, from)?;
        }
        // Work on a copy so a refusal part-way leaves `self` untouched.
        let mut next = self.clone();
        next.swap_cells(from, to);
        next.settle_hands(slot == Slot::MainHand)?;
        self.check_relics(&next)?;
        *self = next;
        Ok(slot)
    }

    /// Takes off what is in `slot`, into the first free backpack cell.
    pub fn unequip(&mut self, slot: Slot) -> Result<Place, InvError> {
        if self.equipped(slot).is_none() {
            return Err(InvError::Empty);
        }
        let i = self.first_free_backpack().ok_or(InvError::BackpackFull)?;
        self.backpack[i] = std::mem::take(&mut self.equipped[slot.index()]);
        Ok(Place::Backpack(i))
    }

    /// Moves what is at `from` to `to`, a whole stack at once, swapping with
    /// whatever is at `to`. Onto a stack of the same with room, it fills that
    /// up instead, and what is left over stays at `from`.
    /// Both items must be allowed where they land (equipment slot rules, belt
    /// is consumables only, two-hand rules as for `equip`). Refused moves
    /// change nothing. Moving onto itself is Ok and does nothing. This is
    /// what drag and drop uses.
    ///
    /// Errors: Empty if `from` holds nothing (checked first, so an empty
    /// place moved onto itself is Empty too); WrongSlot if `to` is out of
    /// range or either item does not fit its new equipment slot;
    /// NotConsumable if a non-consumable would land on the belt; BackpackFull
    /// if the two-hand rule has to take something off and there is no room;
    /// OneRelic if a second relic would be worn.
    pub fn move_item(&mut self, from: Place, to: Place) -> Result<(), InvError> {
        let item = self.get(from).ok_or(InvError::Empty)?;
        if from == to {
            return Ok(());
        }
        let target = self.cell(to).ok_or(InvError::WrongSlot)?;
        Self::check_fits(item, to)?;
        if joins(target, item) {
            for _ in target.len()..STACK {
                let Ok(one) = self.take(from) else { break };
                if let Some(cell) = self.cell_mut(to) {
                    cell.push(one);
                }
            }
            return Ok(());
        }
        if let Some(other) = target.last() {
            Self::check_fits(other, from)?;
        }
        let mut next = self.clone();
        next.swap_cells(from, to);
        let main = Place::Equipped(Slot::MainHand);
        next.settle_hands(from == main || to == main)?;
        self.check_relics(&next)?;
        *self = next;
        Ok(())
    }

    /// Removes and returns the item at `place`, one off a stack (dropping it
    /// on the floor is the caller's job).
    pub fn take(&mut self, place: Place) -> Result<Item, InvError> {
        self.cell_mut(place)
            .and_then(Vec::pop)
            .ok_or(InvError::Empty)
    }

    /// Throws away everything at `place`, to make room in a copy that only
    /// answers a question.
    pub fn clear(&mut self, place: Place) {
        if let Some(cell) = self.cell_mut(place) {
            cell.clear();
        }
    }

    /// Everything equipped, in [`Slot::ALL`]'s order.
    pub fn worn(&self) -> impl Iterator<Item = &Item> {
        self.equipped.iter().flatten()
    }

    /// Sum of the bonuses of everything equipped.
    pub fn bonuses(&self) -> Attributes {
        self.equipped
            .iter()
            .flatten()
            .fold(Attributes::ZERO, |acc, it| acc.plus(it.bonuses))
    }

    /// Total armour of everything equipped.
    pub fn armour(&self) -> u32 {
        let worn = self.equipped.iter().flatten().map(Item::armour);
        worn.fold(0, u32::saturating_add)
    }

    /// The equipped weapon's damage range, or (1, 2) bare-handed.
    pub fn damage(&self) -> (u32, u32) {
        match self.equipped(Slot::MainHand).map(|it| it.kind) {
            Some(ItemKind::Weapon {
                min_damage,
                max_damage,
                ..
            }) => (min_damage, max_damage),
            _ => (1, 2),
        }
    }

    /// How total attributes would change if the item at `place` were equipped
    /// via `equip` (accounting for what it would replace, including a
    /// two-hander displacing the off hand). Zero for consumables or items
    /// already equipped.
    ///
    /// This is the change the item would make, so it ignores whether the
    /// backpack has room for what comes off (the screen shows the error if
    /// the player tries).
    pub fn compare(&self, place: Place) -> Attributes {
        let Some((item, off)) = self.swap_for(place) else {
            return Attributes::ZERO;
        };
        let lost = off
            .iter()
            .fold(Attributes::ZERO, |acc, it| acc.plus(it.bonuses));
        item.bonuses.minus(lost)
    }

    /// The total armour worn if the item at `place` were equipped via
    /// `equip`, counting what it would take off as [`Self::compare`] does
    /// (a two-hander takes the shield off with it). None for consumables
    /// and items already equipped.
    pub fn armour_if_equipped(&self, place: Place) -> Option<u32> {
        let (item, off) = self.swap_for(place)?;
        let lost = off.iter().map(|it| it.armour());
        let kept = lost.fold(self.armour(), u32::saturating_sub);
        Some(kept.saturating_add(item.armour()))
    }

    /// The item at `place` and what equipping it would take off: whatever is
    /// in the slot it goes to, the off hand under a two-hander, and a
    /// two-hander in the way of an off hand. None for consumables, for items
    /// already equipped and for an empty place.
    fn swap_for(&self, place: Place) -> Option<(&Item, Vec<&Item>)> {
        let item = self.get(place)?;
        if matches!(place, Place::Equipped(_)) {
            return None;
        }
        let slot = self.best_slot(item)?;
        let mut off: Vec<&Item> = self.equipped(slot).into_iter().collect();
        if item.two_handed()
            && let Some(hand) = self.equipped(Slot::OffHand)
        {
            off.push(hand);
        }
        if slot == Slot::OffHand
            && let Some(main) = self.equipped(Slot::MainHand)
            && main.two_handed()
        {
            off.push(main);
        }
        Some((item, off))
    }

    /// Number of free backpack cells.
    pub fn free_backpack_cells(&self) -> usize {
        self.backpack.iter().filter(|c| c.is_empty()).count()
    }

    /// Every item and where it is: equipment slots in `Slot::ALL` order,
    /// then the backpack, then the belt. Each of a stack comes by itself.
    pub fn items(&self) -> impl Iterator<Item = (Place, &Item)> {
        let eq = Slot::ALL
            .into_iter()
            .filter_map(|s| self.equipped(s).map(|it| (Place::Equipped(s), it)));
        let bp = (0..BACKPACK_SIZE).flat_map(|i| {
            self.backpack[i]
                .iter()
                .map(move |it| (Place::Backpack(i), it))
        });
        let belt =
            (0..BELT_SIZE).flat_map(|i| self.belt[i].iter().map(move |it| (Place::Belt(i), it)));
        eq.chain(bp).chain(belt)
    }

    /// The first of `cells` holding a stack with room for `item`, else the
    /// first empty one.
    fn cell_for(cells: &[Cell], item: &Item) -> Option<usize> {
        cells
            .iter()
            .position(|cell| joins(cell, item))
            .or_else(|| cells.iter().position(Vec::is_empty))
    }

    fn cell(&self, place: Place) -> Option<&Cell> {
        match place {
            Place::Equipped(s) => self.equipped.get(s.index()),
            Place::Backpack(i) => self.backpack.get(i),
            Place::Belt(i) => self.belt.get(i),
        }
    }

    fn cell_mut(&mut self, place: Place) -> Option<&mut Cell> {
        match place {
            Place::Equipped(s) => self.equipped.get_mut(s.index()),
            Place::Backpack(i) => self.backpack.get_mut(i),
            Place::Belt(i) => self.belt.get_mut(i),
        }
    }

    fn first_free_backpack(&self) -> Option<usize> {
        self.backpack.iter().position(Vec::is_empty)
    }

    /// The slot `equip` would use: the first empty one of the item's slots,
    /// else the first. None for consumables.
    fn best_slot(&self, item: &Item) -> Option<Slot> {
        let slots = item.slots();
        slots
            .iter()
            .copied()
            .find(|&s| self.equipped(s).is_none())
            .or(slots.first().copied())
    }

    /// Whether `item` may sit at `place` (slot and belt rules only; range is
    /// checked by the caller).
    fn check_fits(item: &Item, place: Place) -> Result<(), InvError> {
        match place {
            Place::Equipped(s) if item.slots().contains(&s) => Ok(()),
            Place::Equipped(_) => Err(InvError::WrongSlot),
            Place::Backpack(i) if i < BACKPACK_SIZE => Ok(()),
            Place::Belt(i) if i < BELT_SIZE && item.is_consumable() => Ok(()),
            Place::Belt(i) if i < BELT_SIZE => Err(InvError::NotConsumable),
            Place::Backpack(_) | Place::Belt(_) => Err(InvError::WrongSlot),
        }
    }

    /// Whether what is worn may become what `next` has on: one relic at a
    /// time. A save that has two on all the same may take either off.
    fn check_relics(&self, next: &Inventory) -> Result<(), InvError> {
        let relics = |inv: &Inventory| inv.worn().filter_map(Relic::of_item).count();
        if relics(next) > relics(self).max(1) {
            return Err(InvError::OneRelic);
        }
        Ok(())
    }

    /// Swaps the contents of two in-range places.
    fn swap_cells(&mut self, a: Place, b: Place) {
        if self.cell(a).is_none() || self.cell(b).is_none() {
            return;
        }
        let x = self.cell_mut(a).map(std::mem::take).unwrap_or_default();
        let y = self.cell_mut(b).map(std::mem::take).unwrap_or_default();
        if let Some(c) = self.cell_mut(a) {
            *c = y;
        }
        if let Some(c) = self.cell_mut(b) {
            *c = x;
        }
    }

    /// Restores the two-hand rule after one hand changed: if a two-hander
    /// and an off-hand piece are both equipped, the one that did not just
    /// arrive goes to the first free backpack cell. `main_changed` says
    /// whether MainHand was the slot that changed.
    fn settle_hands(&mut self, main_changed: bool) -> Result<(), InvError> {
        if !self.off_hand_blocked() || self.equipped(Slot::OffHand).is_none() {
            return Ok(());
        }
        let loser = if main_changed {
            Slot::OffHand
        } else {
            Slot::MainHand
        };
        let i = self.first_free_backpack().ok_or(InvError::BackpackFull)?;
        self.backpack[i] = std::mem::take(&mut self.equipped[loser.index()]);
        Ok(())
    }
}

/// Whether `item` can be laid on what is in `cell`: a stack of the same
/// with room for one more.
fn joins(cell: &Cell, item: &Item) -> bool {
    cell.len() < STACK && cell.last().is_some_and(|top| top.stacks_with(item))
}

/// Every class and what sets each apart is in [`crate::classes`].
pub use crate::classes::Class;

/// A perk or skill line shown on the sheet. M4 fills this in properly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Perk {
    pub name: String,
    /// "Trained", "Trainable", "Locked (level 6)" and so on.
    pub state: PerkState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PerkState {
    Trained,
    /// Level reached, not yet paid for in [Town].
    Trainable,
    /// Becomes trainable at this level.
    Locked(u32),
    /// The other of the pair was picked: never to be had this run.
    Closed,
}

/// Attribute points a character earns each time it goes up a level, to
/// spend on whichever attributes the player likes.
pub const POINTS_PER_LEVEL: u32 = 3;
/// The level past which experience no longer counts. Far beyond any run.
pub const MAX_LEVEL: u32 = 999;

/// The player character: what the inventory screen shows.
#[derive(Debug, Clone, PartialEq)]
pub struct Character {
    pub name: String,
    pub race: Race,
    pub class: Class,
    /// The run's trait, if one was picked (spec 4.6).
    pub run_trait: Option<Trait>,
    /// The one kind of weapon an Apprentice has made their own, one of
    /// [`crate::traits::specialties`]; `None` for every other class.
    pub specialty: Option<WeaponKind>,
    /// What that trait has counted up so far this run.
    pub trait_state: TraitState,
    pub level: u32,
    /// Experience gained towards the next level (not the lifetime total):
    /// the experience bar is `xp / xp_for_next_level()`.
    pub xp: u64,
    /// Attribute points earned by levelling and not yet spent
    /// ([`POINTS_PER_LEVEL`] a level, spent with [`Character::spend_point`]).
    pub points: u32,
    /// From the class and levels, before gear.
    pub base: Attributes,
    pub health: u32,
    pub mana: u32,
    pub perks: Vec<Perk>,
    pub currency: u64,
    pub inventory: Inventory,
    /// The rests taken in the dungeon and what is left of them (spec
    /// 4.2a): while one's buff lasts, every attribute is a share higher.
    pub rests: crate::rest::Rests,
    /// The bargains struck at altars that still last, in the order struck.
    pub bargains: Vec<crate::altars::Bargain>,
    /// Whether death is the end of them (spec 4.7), as was chosen when
    /// they were made: their save goes with them. One it is not the end of
    /// wakes in [Town] with their coin gone (see [`crate::revive`]).
    pub permadeath: bool,
}

impl Character {
    /// A fresh level 1 Human of `class` with an empty inventory, at full
    /// health and mana.
    pub fn new(name: &str, class: Class) -> Self {
        let mut c = Self {
            name: name.to_string(),
            race: Race::Human,
            class,
            run_trait: None,
            specialty: crate::traits::specialties(class, None).first().copied(),
            trait_state: TraitState::default(),
            level: 1,
            xp: 0,
            points: 0,
            base: class.base_attributes(),
            health: 0,
            mana: 0,
            perks: Vec::new(),
            currency: 0,
            inventory: Inventory::new(),
            rests: crate::rest::Rests::default(),
            bargains: Vec::new(),
            permadeath: true,
        };
        c.health = c.max_health();
        c.mana = c.max_mana();
        c
    }

    /// Base plus gear, plus what their race and the run's trait add
    /// ([`crate::traits::attributes`]), and all of that a share higher
    /// while the character is rested ([`crate::rest::Rests::boosted`]).
    pub fn attributes(&self) -> Attributes {
        self.rests.boosted(self.attributes_unrested())
    }

    /// [`Character::attributes`] as they are without a rest's buff: base
    /// plus gear, plus what their race and the run's trait add.
    pub fn attributes_unrested(&self) -> Attributes {
        self.base
            .plus(self.inventory.bonuses())
            .plus(self.race.def().attributes)
            .plus(crate::traits::attributes(self))
    }

    /// Experience needed to go from `level` to `level + 1`. Placeholder
    /// curve: `100 * level^1.5`, rounded (100, 283, 520, 800, ... 1852 at
    /// level 7).
    pub fn xp_for_next_level(&self) -> u64 {
        let level = f64::from(self.level.max(1));
        (100.0 * level.powf(1.5)).round() as u64
    }

    /// Adds `amount` experience, going up a level each time the bar fills
    /// (what is left over carries into the next) and earning
    /// [`POINTS_PER_LEVEL`] attribute points for each. Returns how many
    /// levels were gained. A new level also brings the perks list in line
    /// ([`crate::training::refresh`]): what it makes trainable shows there,
    /// to be paid for in [Town]. Levelling changes nothing else: the points
    /// do that, once spent.
    pub fn gain_xp(&mut self, amount: u64) -> u32 {
        self.xp = self.xp.saturating_add(amount);
        let mut gained = 0;
        while self.level < MAX_LEVEL && self.xp >= self.xp_for_next_level() {
            self.xp -= self.xp_for_next_level();
            self.level += 1;
            self.points = self.points.saturating_add(POINTS_PER_LEVEL);
            gained += 1;
        }
        if self.level >= MAX_LEVEL {
            // Nothing left to fill: the bar stays just short of full.
            self.xp = self.xp.min(self.xp_for_next_level().saturating_sub(1));
        }
        if gained > 0 {
            crate::training::refresh(self);
        }
        gained
    }

    /// Spends one unspent point on `a`, raising its base value by one. The
    /// player chooses freely: any attribute, any number of times. False,
    /// and nothing changes, if there is no point to spend.
    pub fn spend_point(&mut self, a: Attribute) -> bool {
        if self.points == 0 {
            return false;
        }
        self.points -= 1;
        self.base.set(a, self.base.get(a).saturating_add(1));
        true
    }

    /// Placeholder: 50 + 10 per Vitality (total, gear included, and
    /// whatever a trait counts as Vitality), then the share more or less
    /// that trained perks and the trait give ([`crate::traits::boons`]),
    /// then what a trait adds outright, rounded.
    pub fn max_health(&self) -> u32 {
        let vitality = self.attributes().get(Attribute::Vitality).max(0) as f32
            + crate::traits::vitality(self);
        let boons = crate::traits::boons(self);
        let base = 50.0 + 10.0 * vitality + boons.health;
        (base * boons.max_health + crate::traits::bonus_health(self)).round() as u32
    }

    /// Placeholder: 10 + 5 per Intelligence (total, gear included), then
    /// the share more that trained perks and the class's passive give,
    /// rounded.
    pub fn max_mana(&self) -> u32 {
        let intelligence = self.attributes().get(Attribute::Intelligence).max(0) as f32;
        let share = crate::traits::boons(self).max_mana;
        ((10.0 + 5.0 * intelligence) * share).round() as u32
    }
}

/// A test fixture: a character well into a run, with a believable spread of
/// gear from the real loot generator, for testing and looking at the
/// inventory screen. Roughly two thirds of the slots filled, a dozen
/// backpack items of mixed rarity and kind (including a two-hander and a
/// ring), three potions and a waystone on the belt, a few perks in each
/// state.
/// Deterministic for a seed.
///
/// What it always contains, for the screen's edge cases:
/// - equipped: MainHand, Head, Chest and Feet, plus four of the other nine
///   slots (OffHand too when the weapon is one-handed). A Ranger always holds
///   a Bow, so OffHand is blocked; a Barbarian holds a Greataxe or an Axe and
///   Shield; a Mage a Staff or a Wand and Focus. On the back, when it is one
///   of the four, a Ranger wears a quiver and the others a cloak.
/// - backpack, cells 0 to 11: two rings, a two-hander, a one-hander, an
///   off-hand piece (which displaces a held two-hander), an amulet, a
///   trinket, three armour pieces, a piece for the back (the Ranger's a
///   quiver, the others' a cloak) and a Sight Elixir; every rarity appears.
/// - belt, cells 0 to 3: two health potions, a mana potion and a
///   waystone.
#[cfg(test)]
pub fn sample_character(class: Class, seed: u64) -> Character {
    use crate::{loot::Smith, rng::Rng};

    const NAMES: [&str; 8] = [
        "Varric", "Morwen", "Edric", "Sable", "Corvin", "Ysolde", "Brand", "Hesk",
    ];
    // Salt by class so one seed gives each class its own character.
    let mut rng = Rng::for_floor(seed, 0, 0x5A3F_1E00 + class as u64);
    let mut ids = ItemIds::new();
    let back = match class {
        Class::Ranger => BackKind::Quiver,
        _ => BackKind::Cloak,
    };
    let mut c = Character::new(rng.pick(&NAMES), class);
    c.level = rng.int(6, 8);
    let depth = rng.int(4, 8);
    // Nothing heavier than leather for an Apprentice, whatever their trait.
    let who = crate::classes::Wearer {
        light: class == Class::Apprentice,
        ..class.into()
    };
    let mut f = Smith::new(&mut rng, &mut ids, who, depth);
    // Mostly common and uncommon, legendaries rare.
    let rarity = |f: &mut Smith<'_>| Rarity::ALL[f.rng.weighted(&[35.0, 30.0, 20.0, 10.0, 5.0])];

    let growth = (c.level as i32 - 1) / 2;
    for a in class.primary_attributes() {
        c.base.set(a, c.base.get(a) + growth);
    }
    let traits: [Trait; 2] = match class {
        Class::Barbarian => [Trait::Bloodinfused, Trait::Alexithymia],
        Class::Ranger => [Trait::BigGameHunter, Trait::BigGameHunter],
        Class::Mage => [Trait::Powersurge, Trait::Believer],
        Class::Monk => [Trait::Ironfist, Trait::MastersDisciple],
        Class::Apprentice => [Trait::WellDisciplined, Trait::SpellSpecialization],
        Class::Necromancer => [Trait::Gravelord, Trait::Gravelord],
        Class::Swashbuckler => [Trait::Captain, Trait::Parrrley],
        Class::Rogue => [Trait::Barter, Trait::Thief],
    };
    c.run_trait = f.rng.chance(2.0 / 3.0).then(|| *f.rng.pick(&traits));

    // Equipped gear.
    let inv = &mut c.inventory;
    let (main, off) = match class {
        Class::Barbarian if f.rng.chance(0.5) => (WeaponKind::Greataxe, None),
        Class::Barbarian => (WeaponKind::Axe, Some(OffHandKind::Shield)),
        Class::Ranger => (WeaponKind::Bow, None),
        Class::Mage if f.rng.chance(0.5) => (WeaponKind::Staff, None),
        Class::Mage => (WeaponKind::Wand, Some(OffHandKind::Focus)),
        Class::Monk => (WeaponKind::Quarterstaff, None),
        Class::Necromancer => (WeaponKind::Staff, None),
        // An Apprentice who has taken to magic holds a wand of their own.
        Class::Apprentice if c.run_trait == Some(Trait::SpellSpecialization) => {
            c.specialty = Some(WeaponKind::Wand);
            (WeaponKind::Wand, Some(OffHandKind::Focus))
        }
        Class::Apprentice | Class::Swashbuckler | Class::Rogue => {
            (class.def().weapon, Some(OffHandKind::Shield))
        }
    };
    let r = rarity(&mut f);
    inv.equipped[Slot::MainHand.index()] = vec![f.weapon(main, r)];
    if let Some(kind) = off {
        let r = rarity(&mut f);
        inv.equipped[Slot::OffHand.index()] = vec![f.off_hand(kind, r)];
    }
    let mut optional = [
        Slot::Shoulders,
        Slot::Hands,
        Slot::Waist,
        Slot::Legs,
        Slot::Neck,
        Slot::RingLeft,
        Slot::RingRight,
        Slot::Trinket,
        Slot::Back,
    ];
    f.rng.shuffle(&mut optional);
    for slot in [Slot::Head, Slot::Chest, Slot::Feet]
        .into_iter()
        .chain(optional.into_iter().take(4))
    {
        let r = rarity(&mut f);
        let item = match slot {
            Slot::Neck => f.jewel(ItemKind::Amulet, r),
            Slot::RingLeft | Slot::RingRight => f.jewel(ItemKind::Ring, r),
            Slot::Trinket => f.jewel(ItemKind::Trinket, r),
            Slot::Back => f.back(back, r),
            armour => f.armour(armour, r),
        };
        inv.equipped[slot.index()] = vec![item];
    }

    // Backpack: eleven pieces of gear with every rarity among them, and an
    // elixir.
    let mut rarities: Vec<Rarity> = Rarity::ALL.to_vec();
    while rarities.len() < 11 {
        rarities.push(rarity(&mut f));
    }
    f.rng.shuffle(&mut rarities);
    let (two, one, off_piece) = match class {
        Class::Barbarian => (
            WeaponKind::Greataxe,
            *f.rng
                .pick(&[WeaponKind::Sword, WeaponKind::Mace, WeaponKind::Axe]),
            OffHandKind::Shield,
        ),
        Class::Ranger => (WeaponKind::Bow, WeaponKind::Sword, OffHandKind::Shield),
        Class::Mage | Class::Necromancer => {
            (WeaponKind::Staff, WeaponKind::Wand, OffHandKind::Focus)
        }
        Class::Apprentice | Class::Swashbuckler | Class::Rogue => {
            (WeaponKind::Bow, WeaponKind::Sword, OffHandKind::Shield)
        }
        Class::Monk => (
            WeaponKind::Quarterstaff,
            WeaponKind::Mace,
            OffHandKind::Shield,
        ),
    };
    let mut armour_slots = Slot::ARMOUR;
    f.rng.shuffle(&mut armour_slots);
    let mut pack = vec![
        f.jewel(ItemKind::Ring, rarities[0]),
        f.weapon(two, rarities[1]),
        f.weapon(one, rarities[2]),
        f.off_hand(off_piece, rarities[3]),
        f.jewel(ItemKind::Amulet, rarities[4]),
        f.jewel(ItemKind::Trinket, rarities[5]),
        f.jewel(ItemKind::Ring, rarities[6]),
    ];
    for (i, slot) in armour_slots.into_iter().take(3).enumerate() {
        pack.push(f.armour(slot, rarities[7 + i]));
    }
    pack.push(f.back(back, rarities[10]));
    pack.push(f.sight_elixir());
    f.rng.shuffle(&mut pack);
    for (cell, item) in inv.backpack.iter_mut().zip(pack) {
        *cell = vec![item];
    }

    // Belt.
    let belt = [
        f.health_potion(),
        f.health_potion(),
        f.mana_potion(),
        f.waystone(),
    ];
    for (cell, item) in inv.belt.iter_mut().zip(belt) {
        *cell = vec![item];
    }

    // Perks and skills: the class's own, the first three trained (two perks
    // and the skill between them), then what this level has reached
    // trainable and the rest still locked.
    crate::training::refresh(&mut c);
    for perk in c.perks.iter_mut().take(3) {
        perk.state = PerkState::Trained;
    }

    let need = c.xp_for_next_level();
    c.xp = need * u64::from(f.rng.int(15, 85)) / 100;
    c.health = c.max_health() * f.rng.int(55, 100) / 100;
    c.mana = c.max_mana() * f.rng.int(40, 100) / 100;
    c.currency = u64::from(f.rng.int(150, 1500));
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    // ---- rarities -----------------------------------------------------------

    #[test]
    fn all_holds_every_rarity_once_in_declaration_order() {
        // Each rarity and the one above it. The match names every one, so a
        // new rarity does not build until it is placed here, and then this
        // walk finds it whether or not `ALL` was given it.
        fn above(r: Rarity) -> Option<Rarity> {
            match r {
                Rarity::Common => Some(Rarity::Uncommon),
                Rarity::Uncommon => Some(Rarity::Rare),
                Rarity::Rare => Some(Rarity::Epic),
                Rarity::Epic => Some(Rarity::Legendary),
                Rarity::Legendary => None,
            }
        }
        let walked: Vec<Rarity> =
            std::iter::successors(Some(Rarity::Common), |&r| above(r)).collect();
        assert_eq!(walked, Rarity::ALL.to_vec());
        for (i, r) in walked.into_iter().enumerate() {
            assert_eq!(r as usize, i, "{r:?} is not where it was declared");
        }
    }

    #[test]
    fn each_rarity_tier_is_better_than_the_one_below() {
        for (i, a) in Rarity::ALL.into_iter().enumerate() {
            let d = a.def();
            assert_eq!(Rarity::from_key(d.key), Some(a), "{a:?}");
            assert!(d.drop_weight > 0.0 && d.worth > 0, "{a:?}");
            let (lo, hi) = d.enchant_band;
            assert!(0.0 <= lo && lo < hi && hi <= 1.0, "{a:?}");
            assert!(d.bonus_range.0 >= 1 && d.bonus_range.0 <= d.bonus_range.1);
            for b in Rarity::ALL.into_iter().skip(i + 1) {
                let e = b.def();
                assert_ne!(d.key, e.key);
                assert_ne!(d.name, e.name);
                assert_ne!(d.colour, e.colour);
                assert!(d.damage < e.damage && d.armour < e.armour, "{a:?} {b:?}");
                assert!(
                    d.bonuses <= e.bonuses && d.modifiers <= e.modifiers,
                    "{a:?} {b:?}"
                );
                assert!(
                    d.bonuses + d.modifiers < e.bonuses + e.modifiers,
                    "{a:?} {b:?}"
                );
                assert!(d.worth < e.worth, "{a:?} {b:?}");
                assert!(d.enchants <= e.enchants && d.drop_weight > e.drop_weight);
                assert!(d.shine.size < e.shine.size, "{a:?} {b:?}");
            }
        }
        assert_eq!(Rarity::from_key(Rarity::ALL.len() as u32), None);
    }

    // ---- consumables --------------------------------------------------------

    #[test]
    fn kinds_holds_every_consumable_once_and_each_key_reads_back() {
        // Each kind and the one declared after it. The match names every
        // one, so a new kind does not build until it is placed here, and
        // then this walk finds it whether or not `KINDS` was given it.
        fn after(c: Consumable) -> Option<Consumable> {
            match c {
                Consumable::HealthPotion(_) => Some(Consumable::ManaPotion(0)),
                Consumable::ManaPotion(_) => Some(Consumable::SightElixir),
                Consumable::SightElixir => Some(Consumable::Waystone),
                Consumable::Waystone => Some(Consumable::SmokeBomb),
                Consumable::SmokeBomb => Some(Consumable::VenomVial),
                Consumable::VenomVial => Some(Consumable::FightersTonic),
                Consumable::FightersTonic => Some(Consumable::FrostFlask),
                Consumable::FrostFlask => Some(Consumable::BarbedOil),
                Consumable::BarbedOil => Some(Consumable::BlackCandle),
                Consumable::BlackCandle => Some(Consumable::FloorChart),
                Consumable::FloorChart => None,
            }
        }
        let walked: Vec<Consumable> =
            std::iter::successors(Some(Consumable::HealthPotion(0)), |&c| after(c)).collect();
        assert_eq!(walked, Consumable::KINDS.to_vec());
        for (i, a) in Consumable::KINDS.into_iter().enumerate() {
            let d = a.def();
            assert_eq!(Consumable::from_key(d.key), Some(a));
            assert!(d.key.bytes().all(|b| b.is_ascii_lowercase()), "{a:?}");
            assert!(d.worth > 0 && d.name.is_ascii(), "{a:?}");
            // The amount is the potion's, the row the kind's.
            assert_eq!(a.with_amount(7).def().key, d.key);
            assert_eq!(a.with_amount(7).amount(), a.amount().map(|_| 7));
            for b in Consumable::KINDS.into_iter().skip(i + 1) {
                assert_ne!(d.key, b.def().key);
                assert_ne!(d.name, b.def().name);
            }
        }
        assert_eq!(Consumable::from_key("no such thing"), None);
    }

    // ---- helpers ----------------------------------------------------------

    fn item(id: u32, kind: ItemKind) -> Item {
        Item {
            id: ItemId(id),
            name: format!("Test item {id}"),
            rarity: Rarity::Common,
            kind,
            bonuses: Attributes::ZERO,
            item_level: 1,
            enchants: Vec::new(),
            modifiers: Vec::new(),
        }
    }

    fn weapon(id: u32, kind: WeaponKind) -> Item {
        item(
            id,
            ItemKind::Weapon {
                kind,
                min_damage: 3,
                max_damage: 8,
            },
        )
    }

    fn sword(id: u32) -> Item {
        weapon(id, WeaponKind::Sword)
    }

    fn greataxe(id: u32) -> Item {
        weapon(id, WeaponKind::Greataxe)
    }

    fn shield(id: u32) -> Item {
        item(
            id,
            ItemKind::OffHand {
                kind: OffHandKind::Shield,
                armour: 6,
            },
        )
    }

    fn armour(id: u32, slot: Slot, value: u32) -> Item {
        item(
            id,
            ItemKind::Armour {
                slot,
                armour: value,
            },
        )
    }

    fn helm(id: u32) -> Item {
        armour(id, Slot::Head, 4)
    }

    fn back(id: u32, kind: BackKind, armour: u32) -> Item {
        item(id, ItemKind::Back { kind, armour })
    }

    fn cloak(id: u32) -> Item {
        back(id, BackKind::Cloak, 2)
    }

    fn quiver(id: u32) -> Item {
        back(id, BackKind::Quiver, 0)
    }

    fn ring(id: u32) -> Item {
        item(id, ItemKind::Ring)
    }

    /// A potion like no other: each holds an amount of its own, so no two
    /// stack.
    fn potion(id: u32) -> Item {
        item(id, ItemKind::Consumable(Consumable::HealthPotion(id)))
    }

    /// One of a kind that stacks.
    fn elixir(id: u32) -> Item {
        item(id, ItemKind::Consumable(Consumable::SightElixir))
    }

    /// The ids in the cell at `place`, the next to be used last.
    fn stack(inv: &Inventory, place: Place) -> Vec<u32> {
        inv.cell(place).unwrap().iter().map(|it| it.id.0).collect()
    }

    fn bonus(mut it: Item, a: Attribute, v: i32) -> Item {
        it.bonuses.set(a, v);
        it
    }

    fn attrs(v: [i32; 6]) -> Attributes {
        Attributes(v)
    }

    /// Puts `it` straight into `place`, bypassing the rules.
    fn put(inv: &mut Inventory, place: Place, it: Item) {
        *inv.cell_mut(place).unwrap() = vec![it];
    }

    /// Fills every free backpack cell with filler helms (ids from 1000).
    fn fill_backpack(inv: &mut Inventory) {
        let mut id = 1000;
        while inv.add(helm(id)).is_ok() {
            id += 1;
        }
    }

    fn id_at(inv: &Inventory, place: Place) -> Option<u32> {
        inv.get(place).map(|it| it.id.0)
    }

    fn assert_invariants(inv: &Inventory) {
        for s in Slot::ALL {
            if let Some(it) = inv.equipped(s) {
                assert!(it.slots().contains(&s), "{} in {s:?}", it.name);
            }
        }
        for i in 0..BELT_SIZE {
            if let Some(it) = inv.get(Place::Belt(i)) {
                assert!(it.is_consumable(), "{} on the belt", it.name);
            }
        }
        if inv.off_hand_blocked() {
            assert!(inv.equipped(Slot::OffHand).is_none());
        }
        let mut ids = HashSet::new();
        for (_, it) in inv.items() {
            assert!(ids.insert(it.id), "duplicate id {:?}", it.id);
        }
    }

    const MAIN: Place = Place::Equipped(Slot::MainHand);
    const OFF: Place = Place::Equipped(Slot::OffHand);

    // ---- attributes -------------------------------------------------------

    #[test]
    fn attribute_arithmetic() {
        let a = attrs([1, 2, 3, 4, 5, 6]);
        let b = attrs([6, -5, 4, 0, 2, 1]);
        assert_eq!(a.plus(b), attrs([7, -3, 7, 4, 7, 7]));
        assert_eq!(a.minus(b), attrs([-5, 7, -1, 4, 3, 5]));
        assert_eq!(a.plus(b).minus(b), a);
        assert!(Attributes::ZERO.is_zero());
        assert!(Attributes::default().is_zero());
        assert!(a.minus(a).is_zero());
        assert!(!attrs([0, 0, 0, 0, 0, -1]).is_zero());
        let mut c = Attributes::ZERO;
        c.set(Attribute::Wisdom, 9);
        assert_eq!(c.get(Attribute::Wisdom), 9);
        assert_eq!(c.0[5], 9);
    }

    #[test]
    fn attribute_indices_match_all() {
        for (i, a) in Attribute::ALL.iter().enumerate() {
            assert_eq!(a.index(), i);
            assert_eq!(a.short().len(), 3);
        }
        for (i, s) in Slot::ALL.iter().enumerate() {
            assert_eq!(s.index(), i);
        }
    }

    // ---- items ------------------------------------------------------------

    #[test]
    fn slots_per_kind() {
        assert_eq!(sword(1).slots(), &[Slot::MainHand]);
        assert_eq!(greataxe(1).slots(), &[Slot::MainHand]);
        assert_eq!(shield(1).slots(), &[Slot::OffHand]);
        assert_eq!(cloak(1).slots(), &[Slot::Back]);
        assert_eq!(quiver(1).slots(), &[Slot::Back]);
        assert_eq!(item(1, ItemKind::Amulet).slots(), &[Slot::Neck]);
        assert_eq!(ring(1).slots(), &[Slot::RingLeft, Slot::RingRight]);
        assert_eq!(item(1, ItemKind::Trinket).slots(), &[Slot::Trinket]);
        assert!(potion(1).slots().is_empty());
        for s in Slot::ARMOUR {
            assert_eq!(armour(1, s, 1).slots(), &[s]);
        }
        for s in Slot::ALL.into_iter().filter(|s| !s.is_armour()) {
            assert!(armour(1, s, 1).slots().is_empty(), "{s:?}");
        }
    }

    #[test]
    fn handedness_and_armour() {
        for (k, two) in [
            (WeaponKind::Sword, false),
            (WeaponKind::Axe, false),
            (WeaponKind::Mace, false),
            (WeaponKind::Wand, false),
            (WeaponKind::Greataxe, true),
            (WeaponKind::Bow, true),
            (WeaponKind::Staff, true),
        ] {
            assert_eq!(weapon(1, k).two_handed(), two, "{k:?}");
        }
        assert!(!shield(1).two_handed());
        assert!(!potion(1).two_handed());
        assert_eq!(shield(1).armour(), 6);
        assert_eq!(cloak(1).armour(), 2);
        assert_eq!(quiver(1).armour(), 0);
        assert!(!cloak(1).two_handed() && !quiver(1).two_handed());
        assert_eq!(armour(1, Slot::Chest, 12).armour(), 12);
        assert_eq!(sword(1).armour(), 0);
        assert_eq!(ring(1).armour(), 0);
        assert!(potion(1).is_consumable());
        assert!(!sword(1).is_consumable());
    }

    #[test]
    fn summaries() {
        let mut bow = weapon(1, WeaponKind::Bow);
        bow.rarity = Rarity::Rare;
        bow.kind = ItemKind::Weapon {
            kind: WeaponKind::Bow,
            min_damage: 4,
            max_damage: 9,
        };
        assert_eq!(bow.summary(), "Rare Bow  4-9 dmg");
        let mut chest = armour(2, Slot::Chest, 12);
        chest.rarity = Rarity::Uncommon;
        assert_eq!(chest.summary(), "Uncommon Chest armour  12 armour");
        assert_eq!(potion(40).summary(), "Health potion  +40 health");
        assert_eq!(
            item(4, ItemKind::Consumable(Consumable::ManaPotion(30))).summary(),
            "Mana potion  +30 mana"
        );
        assert_eq!(
            item(4, ItemKind::Consumable(Consumable::Waystone)).summary(),
            "Waystone  opens a portal to town and back"
        );
        assert_eq!(shield(5).summary(), "Common Shield  6 armour");
        let r = bonus(
            bonus(ring(6), Attribute::Strength, 3),
            Attribute::Dexterity,
            -2,
        );
        assert_eq!(r.summary(), "Common Ring  +3 STR -2 DEX");
        assert_eq!(item(7, ItemKind::Amulet).summary(), "Common Amulet");
        assert_eq!(cloak(8).summary(), "Common Cloak  2 armour");
        let q = bonus(quiver(9), Attribute::Dexterity, 2);
        assert_eq!(q.summary(), "Common Quiver  +2 DEX");
    }

    #[test]
    fn summaries_are_short_ascii() {
        let mut big = item(1, ItemKind::Trinket);
        big.rarity = Rarity::Legendary;
        big.bonuses = attrs([-100, 200, 300, 400, 500, 600]);
        let mut all = vec![big];
        for seed in 0..20 {
            for class in Class::ALL {
                let c = sample_character(class, seed);
                all.extend(c.inventory.items().map(|(_, it)| it.clone()));
            }
        }
        for it in &all {
            let s = it.summary();
            assert!(s.len() <= SUMMARY_MAX, "{s:?} too long");
            assert!(s.bytes().all(|b| (b' '..=b'~').contains(&b)), "{s:?}");
            assert!(it.name.bytes().all(|b| (b' '..=b'~').contains(&b)));
        }
    }

    // ---- add, take, get ---------------------------------------------------

    #[test]
    fn add_take_get() {
        let mut inv = Inventory::new();
        assert_eq!(inv.free_backpack_cells(), BACKPACK_SIZE);
        assert_eq!(inv.add(sword(1)), Ok(Place::Backpack(0)));
        assert_eq!(inv.add(helm(2)), Ok(Place::Backpack(1)));
        assert_eq!(inv.take(Place::Backpack(0)).unwrap().id, ItemId(1));
        // The hole is reused first.
        assert_eq!(inv.add(potion(3)), Ok(Place::Backpack(0)));
        assert_eq!(inv.free_backpack_cells(), BACKPACK_SIZE - 2);
        assert_eq!(inv.take(Place::Backpack(5)), Err(InvError::Empty));
        assert_eq!(inv.take(Place::Backpack(99)), Err(InvError::Empty));
        assert_eq!(inv.take(Place::Belt(99)), Err(InvError::Empty));
        assert!(inv.get(Place::Backpack(BACKPACK_SIZE)).is_none());
        assert!(inv.get(Place::Belt(BELT_SIZE)).is_none());
        assert_eq!(id_at(&inv, Place::Backpack(1)), Some(2));

        put(&mut inv, MAIN, sword(4));
        assert_eq!(inv.take(MAIN).unwrap().id, ItemId(4));
        assert!(inv.equipped(Slot::MainHand).is_none());
    }

    #[test]
    fn add_when_full_gives_item_back() {
        let mut inv = Inventory::new();
        fill_backpack(&mut inv);
        assert_eq!(inv.free_backpack_cells(), 0);
        let back = inv.add(sword(1)).unwrap_err();
        assert_eq!(back.id, ItemId(1));
    }

    // ---- equip / unequip --------------------------------------------------

    #[test]
    fn equip_into_empty_slot() {
        let mut inv = Inventory::new();
        inv.add(helm(1)).unwrap();
        assert_eq!(inv.equip(Place::Backpack(0)), Ok(Slot::Head));
        assert_eq!(id_at(&inv, Place::Equipped(Slot::Head)), Some(1));
        assert!(inv.get(Place::Backpack(0)).is_none());
    }

    #[test]
    fn equip_swaps_back_into_from_cell() {
        let mut inv = Inventory::new();
        put(&mut inv, Place::Equipped(Slot::Head), helm(1));
        put(&mut inv, Place::Backpack(7), helm(2));
        assert_eq!(inv.equip(Place::Backpack(7)), Ok(Slot::Head));
        assert_eq!(id_at(&inv, Place::Equipped(Slot::Head)), Some(2));
        assert_eq!(id_at(&inv, Place::Backpack(7)), Some(1));
    }

    #[test]
    fn equip_swap_works_with_full_backpack() {
        let mut inv = Inventory::new();
        put(&mut inv, MAIN, sword(1));
        put(&mut inv, Place::Backpack(0), sword(2));
        fill_backpack(&mut inv);
        assert_eq!(inv.equip(Place::Backpack(0)), Ok(Slot::MainHand));
        assert_eq!(id_at(&inv, MAIN), Some(2));
        assert_eq!(id_at(&inv, Place::Backpack(0)), Some(1));
    }

    #[test]
    fn equip_errors() {
        let mut inv = Inventory::new();
        assert_eq!(inv.equip(Place::Backpack(0)), Err(InvError::Empty));
        assert_eq!(inv.equip(Place::Backpack(999)), Err(InvError::Empty));
        put(&mut inv, Place::Belt(0), potion(1));
        put(&mut inv, Place::Backpack(0), potion(2));
        let before = inv.clone();
        assert_eq!(inv.equip(Place::Belt(0)), Err(InvError::WrongSlot));
        assert_eq!(inv.equip(Place::Backpack(0)), Err(InvError::WrongSlot));
        // A broken armour piece naming a non-armour slot fits nowhere.
        put(&mut inv, Place::Backpack(1), armour(3, Slot::Neck, 1));
        let before2 = inv.clone();
        assert_eq!(inv.equip(Place::Backpack(1)), Err(InvError::WrongSlot));
        assert_eq!(inv, before2);
        inv.take(Place::Backpack(1)).unwrap();
        assert_eq!(inv, before);
    }

    #[test]
    fn equip_already_equipped_is_a_no_op() {
        let mut inv = Inventory::new();
        put(&mut inv, Place::Equipped(Slot::RingRight), ring(1));
        let before = inv.clone();
        assert_eq!(
            inv.equip(Place::Equipped(Slot::RingRight)),
            Ok(Slot::RingRight)
        );
        assert_eq!(inv, before);
        assert_eq!(inv.equip(Place::Equipped(Slot::Head)), Err(InvError::Empty));
    }

    #[test]
    fn ring_goes_to_first_empty_ring_slot() {
        let left = Place::Equipped(Slot::RingLeft);
        let right = Place::Equipped(Slot::RingRight);

        // Both empty: left.
        let mut inv = Inventory::new();
        inv.add(ring(1)).unwrap();
        assert_eq!(inv.equip(Place::Backpack(0)), Ok(Slot::RingLeft));

        // Left full: right.
        inv.add(ring(2)).unwrap();
        assert_eq!(inv.equip(Place::Backpack(0)), Ok(Slot::RingRight));
        assert_eq!(id_at(&inv, left), Some(1));
        assert_eq!(id_at(&inv, right), Some(2));

        // Both full: left, swapping the old one back.
        inv.add(ring(3)).unwrap();
        assert_eq!(inv.equip(Place::Backpack(0)), Ok(Slot::RingLeft));
        assert_eq!(id_at(&inv, left), Some(3));
        assert_eq!(id_at(&inv, right), Some(2));
        assert_eq!(id_at(&inv, Place::Backpack(0)), Some(1));

        // Right full, left empty: left.
        let mut inv = Inventory::new();
        put(&mut inv, right, ring(1));
        inv.add(ring(2)).unwrap();
        assert_eq!(inv.equip(Place::Backpack(0)), Ok(Slot::RingLeft));
    }

    #[test]
    fn two_hander_takes_off_the_off_hand() {
        let mut inv = Inventory::new();
        put(&mut inv, MAIN, sword(1));
        put(&mut inv, OFF, shield(2));
        put(&mut inv, Place::Backpack(3), greataxe(3));
        assert!(!inv.off_hand_blocked());
        assert_eq!(inv.equip(Place::Backpack(3)), Ok(Slot::MainHand));
        assert_eq!(id_at(&inv, MAIN), Some(3));
        assert!(inv.equipped(Slot::OffHand).is_none());
        assert!(inv.off_hand_blocked());
        // Sword swapped into the from cell; shield into the first free cell.
        assert_eq!(id_at(&inv, Place::Backpack(3)), Some(1));
        assert_eq!(id_at(&inv, Place::Backpack(0)), Some(2));
        assert_invariants(&inv);
    }

    #[test]
    fn two_hander_with_full_backpack_is_refused_atomically() {
        let mut inv = Inventory::new();
        put(&mut inv, MAIN, sword(1));
        put(&mut inv, OFF, shield(2));
        put(&mut inv, Place::Backpack(0), greataxe(3));
        fill_backpack(&mut inv);
        let before = inv.clone();
        assert_eq!(inv.equip(Place::Backpack(0)), Err(InvError::BackpackFull));
        assert_eq!(inv, before);
    }

    #[test]
    fn two_hander_into_empty_main_hand_reuses_from_cell() {
        // Main hand empty: the from cell is freed, so the shield fits there
        // even with an otherwise full backpack.
        let mut inv = Inventory::new();
        put(&mut inv, OFF, shield(2));
        put(&mut inv, Place::Backpack(4), greataxe(3));
        fill_backpack(&mut inv);
        assert_eq!(inv.equip(Place::Backpack(4)), Ok(Slot::MainHand));
        assert_eq!(id_at(&inv, MAIN), Some(3));
        assert_eq!(id_at(&inv, Place::Backpack(4)), Some(2));
        assert!(inv.equipped(Slot::OffHand).is_none());
        assert_invariants(&inv);
    }

    #[test]
    fn two_hander_with_no_off_hand_needs_no_room() {
        let mut inv = Inventory::new();
        put(&mut inv, MAIN, sword(1));
        put(&mut inv, Place::Backpack(0), greataxe(3));
        fill_backpack(&mut inv);
        assert_eq!(inv.equip(Place::Backpack(0)), Ok(Slot::MainHand));
        assert_eq!(id_at(&inv, Place::Backpack(0)), Some(1));
    }

    #[test]
    fn off_hand_takes_off_a_two_hander() {
        let mut inv = Inventory::new();
        put(&mut inv, MAIN, greataxe(1));
        put(&mut inv, Place::Backpack(5), shield(2));
        fill_backpack(&mut inv); // the from cell frees up, so this still works
        assert!(inv.off_hand_blocked());
        assert_eq!(inv.equip(Place::Backpack(5)), Ok(Slot::OffHand));
        assert_eq!(id_at(&inv, OFF), Some(2));
        assert!(inv.equipped(Slot::MainHand).is_none());
        assert_eq!(id_at(&inv, Place::Backpack(5)), Some(1));
        assert!(!inv.off_hand_blocked());
        assert_invariants(&inv);
    }

    #[test]
    fn off_hand_blocked_only_by_two_handers() {
        let mut inv = Inventory::new();
        assert!(!inv.off_hand_blocked());
        put(&mut inv, MAIN, sword(1));
        assert!(!inv.off_hand_blocked());
        for k in [WeaponKind::Greataxe, WeaponKind::Bow, WeaponKind::Staff] {
            put(&mut inv, MAIN, weapon(2, k));
            assert!(inv.off_hand_blocked(), "{k:?}");
        }
    }

    #[test]
    fn the_back_takes_a_cloak_or_a_quiver_whatever_is_in_hand() {
        const BACK: Place = Place::Equipped(Slot::Back);
        // A bow takes both hands and the quiver still goes on.
        let mut inv = Inventory::new();
        put(&mut inv, MAIN, weapon(1, WeaponKind::Bow));
        put(&mut inv, Place::Backpack(0), quiver(2));
        put(&mut inv, Place::Backpack(1), cloak(3));
        assert!(inv.off_hand_blocked());
        assert_eq!(inv.equip(Place::Backpack(0)), Ok(Slot::Back));
        assert_eq!(id_at(&inv, MAIN), Some(1), "the bow stays in hand");
        assert_eq!(id_at(&inv, BACK), Some(2));
        // One or the other: the cloak takes the quiver's place.
        assert_eq!(inv.equip(Place::Backpack(1)), Ok(Slot::Back));
        assert_eq!(id_at(&inv, BACK), Some(3));
        assert_eq!(id_at(&inv, Place::Backpack(1)), Some(2));
        assert_eq!(id_at(&inv, MAIN), Some(1));
        assert_invariants(&inv);
        // Dragged, the same; and a shield in the other hand changes nothing.
        put(&mut inv, MAIN, sword(4));
        put(&mut inv, OFF, shield(5));
        inv.move_item(Place::Backpack(1), BACK).unwrap();
        assert_eq!(id_at(&inv, BACK), Some(2));
        assert_eq!(id_at(&inv, Place::Backpack(1)), Some(3));
        assert_eq!((id_at(&inv, MAIN), id_at(&inv, OFF)), (Some(4), Some(5)));
        // Neither goes in a hand, and nothing else goes on the back.
        let before = inv.clone();
        assert_eq!(inv.move_item(BACK, OFF), Err(InvError::WrongSlot));
        assert_eq!(
            inv.move_item(Place::Backpack(1), OFF),
            Err(InvError::WrongSlot)
        );
        assert_eq!(inv.move_item(OFF, BACK), Err(InvError::WrongSlot));
        assert_eq!(inv.move_item(MAIN, BACK), Err(InvError::WrongSlot));
        assert_eq!(inv, before);
        // What is worn there counts.
        put(&mut inv, BACK, bonus(cloak(6), Attribute::Agility, 3));
        assert_eq!(inv.armour(), 6 + 2);
        assert_eq!(inv.bonuses(), attrs([0, 0, 3, 0, 0, 0]));
        assert_eq!(inv.unequip(Slot::Back), Ok(Place::Backpack(0)));
        assert!(inv.equipped(Slot::Back).is_none());
    }

    #[test]
    fn unequip() {
        let mut inv = Inventory::new();
        assert_eq!(inv.unequip(Slot::Head), Err(InvError::Empty));
        put(&mut inv, Place::Backpack(0), sword(9));
        put(&mut inv, Place::Equipped(Slot::Head), helm(1));
        assert_eq!(inv.unequip(Slot::Head), Ok(Place::Backpack(1)));
        assert!(inv.equipped(Slot::Head).is_none());
        assert_eq!(id_at(&inv, Place::Backpack(1)), Some(1));

        put(&mut inv, Place::Equipped(Slot::Head), helm(2));
        fill_backpack(&mut inv);
        let before = inv.clone();
        assert_eq!(inv.unequip(Slot::Head), Err(InvError::BackpackFull));
        assert_eq!(inv, before);
    }

    // ---- stacks -----------------------------------------------------------

    #[test]
    fn three_of_a_kind_share_a_cell_and_the_fourth_starts_another() {
        let mut inv = Inventory::new();
        for id in 1..=4 {
            inv.add(elixir(id)).unwrap();
        }
        assert_eq!(stack(&inv, Place::Backpack(0)), [1, 2, 3]);
        assert_eq!(stack(&inv, Place::Backpack(1)), [4]);
        assert_eq!(inv.free_backpack_cells(), BACKPACK_SIZE - 2);
        assert_eq!(inv.items().count(), 4);
        // Potions of two sizes do not mix, nor does gear stack at all.
        inv.add(potion(40)).unwrap();
        inv.add(potion(55)).unwrap();
        inv.add(sword(6)).unwrap();
        inv.add(sword(7)).unwrap();
        assert_eq!(inv.free_backpack_cells(), BACKPACK_SIZE - 6);
        // One at a time comes off, and the last leaves the cell empty.
        for (left, id) in [(2, 3), (1, 2), (0, 1)] {
            assert_eq!(inv.take(Place::Backpack(0)).unwrap().id, ItemId(id));
            assert_eq!(inv.count(Place::Backpack(0)), left);
        }
        assert_eq!(inv.take(Place::Backpack(0)), Err(InvError::Empty));
    }

    #[test]
    fn a_full_pack_and_belt_still_take_what_joins_a_stack() {
        let mut inv = Inventory::new();
        inv.add(elixir(1)).unwrap();
        fill_backpack(&mut inv);
        assert_eq!(inv.add(elixir(2)), Ok(Place::Backpack(0)));
        assert_eq!(inv.add(elixir(3)), Ok(Place::Backpack(0)));
        assert_eq!(inv.add(elixir(4)), Err(elixir(4)));
        for cell in 0..BELT_SIZE {
            put(&mut inv, Place::Belt(cell), potion(cell as u32 + 1));
        }
        assert_eq!(inv.belt_cell_for(&elixir(5)), None);
        put(&mut inv, Place::Belt(4), elixir(5));
        assert_eq!(inv.belt_cell_for(&elixir(6)), Some(4));
        assert_eq!(inv.belt_cell_for(&sword(7)), None);
        // A place saved with more than a cell holds, or a mixture, is refused.
        assert!(inv.restore(Place::Belt(4), elixir(6)));
        assert!(!inv.restore(Place::Belt(4), potion(7)));
        assert!(inv.restore(Place::Belt(4), elixir(8)));
        assert!(!inv.restore(Place::Belt(4), elixir(9)));
    }

    #[test]
    fn a_stack_moves_whole_and_fills_up_another() {
        let mut inv = Inventory::new();
        for id in 1..=2 {
            assert!(inv.restore(Place::Belt(0), elixir(id)));
            assert!(inv.restore(Place::Backpack(3), elixir(id + 2)));
        }
        inv.move_item(Place::Belt(0), Place::Belt(5)).unwrap();
        assert_eq!(stack(&inv, Place::Belt(0)), [0; 0]);
        // Two onto two: three and one left behind.
        inv.move_item(Place::Belt(5), Place::Backpack(3)).unwrap();
        assert_eq!(stack(&inv, Place::Backpack(3)), [3, 4, 2]);
        assert_eq!(stack(&inv, Place::Belt(5)), [1]);
        // Onto a full one they change places, and nothing is lost.
        inv.move_item(Place::Belt(5), Place::Backpack(3)).unwrap();
        assert_eq!(stack(&inv, Place::Backpack(3)), [1]);
        assert_eq!(stack(&inv, Place::Belt(5)), [3, 4, 2]);
        // A stack swaps with something else, and gear still stays off the belt.
        put(&mut inv, Place::Belt(1), potion(9));
        inv.move_item(Place::Belt(5), Place::Belt(1)).unwrap();
        assert_eq!(stack(&inv, Place::Belt(1)), [3, 4, 2]);
        assert_eq!(stack(&inv, Place::Belt(5)), [9]);
        put(&mut inv, Place::Backpack(8), sword(10));
        let before = inv.clone();
        assert_eq!(
            inv.move_item(Place::Belt(1), Place::Backpack(8)),
            Err(InvError::NotConsumable)
        );
        assert_eq!(inv, before);
    }

    // ---- move_item --------------------------------------------------------

    #[test]
    fn move_onto_itself_and_from_empty() {
        let mut inv = Inventory::new();
        put(&mut inv, Place::Backpack(2), sword(1));
        put(&mut inv, MAIN, sword(2));
        let before = inv.clone();
        assert_eq!(
            inv.move_item(Place::Backpack(2), Place::Backpack(2)),
            Ok(())
        );
        assert_eq!(inv.move_item(MAIN, MAIN), Ok(()));
        assert_eq!(inv, before);
        assert_eq!(
            inv.move_item(Place::Backpack(3), Place::Backpack(4)),
            Err(InvError::Empty)
        );
        assert_eq!(
            inv.move_item(Place::Belt(99), Place::Backpack(4)),
            Err(InvError::Empty)
        );
        assert_eq!(
            inv.move_item(Place::Backpack(2), Place::Backpack(BACKPACK_SIZE)),
            Err(InvError::WrongSlot)
        );
        assert_eq!(
            inv.move_item(Place::Backpack(2), Place::Belt(BELT_SIZE)),
            Err(InvError::WrongSlot)
        );
        assert_eq!(inv, before);
    }

    #[test]
    fn move_backpack_to_backpack() {
        let mut inv = Inventory::new();
        put(&mut inv, Place::Backpack(0), sword(1));
        put(&mut inv, Place::Backpack(1), potion(2));
        // Into an empty cell.
        inv.move_item(Place::Backpack(0), Place::Backpack(10))
            .unwrap();
        assert!(inv.get(Place::Backpack(0)).is_none());
        assert_eq!(id_at(&inv, Place::Backpack(10)), Some(1));
        // Swap.
        inv.move_item(Place::Backpack(10), Place::Backpack(1))
            .unwrap();
        assert_eq!(id_at(&inv, Place::Backpack(1)), Some(1));
        assert_eq!(id_at(&inv, Place::Backpack(10)), Some(2));
    }

    #[test]
    fn move_backpack_and_belt() {
        let mut inv = Inventory::new();
        put(&mut inv, Place::Backpack(0), potion(1));
        put(&mut inv, Place::Backpack(1), sword(2));
        put(&mut inv, Place::Belt(0), potion(3));

        // Consumable onto an empty belt cell, and back.
        inv.move_item(Place::Backpack(0), Place::Belt(2)).unwrap();
        assert_eq!(id_at(&inv, Place::Belt(2)), Some(1));
        inv.move_item(Place::Belt(2), Place::Backpack(0)).unwrap();
        assert_eq!(id_at(&inv, Place::Backpack(0)), Some(1));

        // Consumable swap between backpack and belt.
        inv.move_item(Place::Backpack(0), Place::Belt(0)).unwrap();
        assert_eq!(id_at(&inv, Place::Belt(0)), Some(1));
        assert_eq!(id_at(&inv, Place::Backpack(0)), Some(3));

        let before = inv.clone();
        // Gear onto the belt: refused, empty or full cell.
        assert_eq!(
            inv.move_item(Place::Backpack(1), Place::Belt(3)),
            Err(InvError::NotConsumable)
        );
        assert_eq!(
            inv.move_item(Place::Backpack(1), Place::Belt(0)),
            Err(InvError::NotConsumable)
        );
        // Potion off the belt onto gear: the gear would land on the belt.
        assert_eq!(
            inv.move_item(Place::Belt(0), Place::Backpack(1)),
            Err(InvError::NotConsumable)
        );
        assert_eq!(inv, before);
    }

    #[test]
    fn move_belt_to_belt() {
        let mut inv = Inventory::new();
        put(&mut inv, Place::Belt(0), potion(1));
        put(&mut inv, Place::Belt(1), potion(2));
        inv.move_item(Place::Belt(0), Place::Belt(5)).unwrap();
        assert_eq!(id_at(&inv, Place::Belt(5)), Some(1));
        inv.move_item(Place::Belt(5), Place::Belt(1)).unwrap();
        assert_eq!(id_at(&inv, Place::Belt(1)), Some(1));
        assert_eq!(id_at(&inv, Place::Belt(5)), Some(2));
    }

    #[test]
    fn move_backpack_to_equipped() {
        let mut inv = Inventory::new();
        put(&mut inv, Place::Backpack(0), helm(1));
        put(&mut inv, Place::Backpack(1), helm(2));
        put(&mut inv, Place::Backpack(2), sword(3));
        // Into an empty slot.
        inv.move_item(Place::Backpack(0), Place::Equipped(Slot::Head))
            .unwrap();
        assert_eq!(id_at(&inv, Place::Equipped(Slot::Head)), Some(1));
        assert!(inv.get(Place::Backpack(0)).is_none());
        // Swap with what is worn.
        inv.move_item(Place::Backpack(1), Place::Equipped(Slot::Head))
            .unwrap();
        assert_eq!(id_at(&inv, Place::Equipped(Slot::Head)), Some(2));
        assert_eq!(id_at(&inv, Place::Backpack(1)), Some(1));
        // Wrong slot, empty or full.
        let before = inv.clone();
        assert_eq!(
            inv.move_item(Place::Backpack(2), Place::Equipped(Slot::Head)),
            Err(InvError::WrongSlot)
        );
        assert_eq!(
            inv.move_item(Place::Backpack(2), OFF),
            Err(InvError::WrongSlot)
        );
        assert_eq!(inv, before);
    }

    #[test]
    fn move_equipped_to_backpack() {
        let mut inv = Inventory::new();
        put(&mut inv, Place::Equipped(Slot::Head), helm(1));
        put(&mut inv, Place::Backpack(3), helm(2));
        put(&mut inv, Place::Backpack(4), sword(3));
        put(&mut inv, Place::Backpack(5), potion(4));
        // Swap with a backpack item that fits the slot.
        inv.move_item(Place::Equipped(Slot::Head), Place::Backpack(3))
            .unwrap();
        assert_eq!(id_at(&inv, Place::Equipped(Slot::Head)), Some(2));
        assert_eq!(id_at(&inv, Place::Backpack(3)), Some(1));
        // Swap with items that cannot go in the slot: refused.
        let before = inv.clone();
        assert_eq!(
            inv.move_item(Place::Equipped(Slot::Head), Place::Backpack(4)),
            Err(InvError::WrongSlot)
        );
        assert_eq!(
            inv.move_item(Place::Equipped(Slot::Head), Place::Backpack(5)),
            Err(InvError::WrongSlot)
        );
        assert_eq!(inv, before);
        // Into an empty cell.
        inv.move_item(Place::Equipped(Slot::Head), Place::Backpack(20))
            .unwrap();
        assert!(inv.equipped(Slot::Head).is_none());
        assert_eq!(id_at(&inv, Place::Backpack(20)), Some(2));
    }

    #[test]
    fn move_equipped_to_equipped() {
        let left = Place::Equipped(Slot::RingLeft);
        let right = Place::Equipped(Slot::RingRight);
        let mut inv = Inventory::new();
        put(&mut inv, left, ring(1));
        // Ring to the other ring slot, empty.
        inv.move_item(left, right).unwrap();
        assert!(inv.get(left).is_none());
        assert_eq!(id_at(&inv, right), Some(1));
        // Ring swap, both full.
        put(&mut inv, left, ring(2));
        inv.move_item(left, right).unwrap();
        assert_eq!(id_at(&inv, left), Some(1));
        assert_eq!(id_at(&inv, right), Some(2));
        // Across unrelated slots: refused.
        put(&mut inv, Place::Equipped(Slot::Head), helm(3));
        put(&mut inv, MAIN, sword(4));
        put(&mut inv, OFF, shield(5));
        let before = inv.clone();
        assert_eq!(
            inv.move_item(left, Place::Equipped(Slot::Head)),
            Err(InvError::WrongSlot)
        );
        assert_eq!(
            inv.move_item(left, Place::Equipped(Slot::Trinket)),
            Err(InvError::WrongSlot)
        );
        assert_eq!(inv.move_item(MAIN, OFF), Err(InvError::WrongSlot));
        assert_eq!(inv.move_item(OFF, MAIN), Err(InvError::WrongSlot));
        assert_eq!(inv, before);
    }

    #[test]
    fn move_equipped_and_belt() {
        let mut inv = Inventory::new();
        put(&mut inv, Place::Equipped(Slot::Head), helm(1));
        put(&mut inv, Place::Belt(0), potion(2));
        let before = inv.clone();
        // Gear onto the belt, empty or full.
        assert_eq!(
            inv.move_item(Place::Equipped(Slot::Head), Place::Belt(1)),
            Err(InvError::NotConsumable)
        );
        assert_eq!(
            inv.move_item(Place::Equipped(Slot::Head), Place::Belt(0)),
            Err(InvError::NotConsumable)
        );
        // Potion into a slot, empty or full.
        assert_eq!(
            inv.move_item(Place::Belt(0), Place::Equipped(Slot::Head)),
            Err(InvError::WrongSlot)
        );
        assert_eq!(
            inv.move_item(Place::Belt(0), Place::Equipped(Slot::Neck)),
            Err(InvError::WrongSlot)
        );
        assert_eq!(inv, before);
    }

    #[test]
    fn move_two_hander_into_main_hand_displaces_off_hand() {
        let mut inv = Inventory::new();
        put(&mut inv, MAIN, sword(1));
        put(&mut inv, OFF, shield(2));
        put(&mut inv, Place::Backpack(6), greataxe(3));
        inv.move_item(Place::Backpack(6), MAIN).unwrap();
        assert_eq!(id_at(&inv, MAIN), Some(3));
        assert_eq!(id_at(&inv, Place::Backpack(6)), Some(1));
        assert_eq!(id_at(&inv, Place::Backpack(0)), Some(2));
        assert!(inv.equipped(Slot::OffHand).is_none());
        assert_invariants(&inv);
    }

    #[test]
    fn move_two_hander_with_full_backpack_is_atomic() {
        let mut inv = Inventory::new();
        put(&mut inv, MAIN, sword(1));
        put(&mut inv, OFF, shield(2));
        put(&mut inv, Place::Backpack(6), greataxe(3));
        fill_backpack(&mut inv);
        let before = inv.clone();
        assert_eq!(
            inv.move_item(Place::Backpack(6), MAIN),
            Err(InvError::BackpackFull)
        );
        assert_eq!(inv, before);
    }

    #[test]
    fn move_two_hander_into_empty_main_hand_with_full_backpack() {
        let mut inv = Inventory::new();
        put(&mut inv, OFF, shield(2));
        put(&mut inv, Place::Backpack(6), greataxe(3));
        fill_backpack(&mut inv);
        inv.move_item(Place::Backpack(6), MAIN).unwrap();
        assert_eq!(id_at(&inv, MAIN), Some(3));
        assert_eq!(id_at(&inv, Place::Backpack(6)), Some(2));
        assert_invariants(&inv);
    }

    #[test]
    fn move_off_hand_in_displaces_two_hander() {
        let mut inv = Inventory::new();
        put(&mut inv, MAIN, greataxe(1));
        put(&mut inv, Place::Backpack(2), shield(2));
        inv.move_item(Place::Backpack(2), OFF).unwrap();
        assert_eq!(id_at(&inv, OFF), Some(2));
        assert!(inv.equipped(Slot::MainHand).is_none());
        assert_eq!(id_at(&inv, Place::Backpack(0)), Some(1));
        assert_invariants(&inv);
    }

    #[test]
    fn move_one_hander_out_onto_a_two_hander_displaces_off_hand() {
        // Dragging the worn sword onto a greataxe in the pack swaps them, so
        // the greataxe lands in MainHand and the shield must come off.
        let mut inv = Inventory::new();
        put(&mut inv, MAIN, sword(1));
        put(&mut inv, OFF, shield(2));
        put(&mut inv, Place::Backpack(4), greataxe(3));
        inv.move_item(MAIN, Place::Backpack(4)).unwrap();
        assert_eq!(id_at(&inv, MAIN), Some(3));
        assert_eq!(id_at(&inv, Place::Backpack(4)), Some(1));
        assert_eq!(id_at(&inv, Place::Backpack(0)), Some(2));
        assert_invariants(&inv);

        // Same with no room: refused, nothing changes.
        let mut inv = Inventory::new();
        put(&mut inv, MAIN, sword(1));
        put(&mut inv, OFF, shield(2));
        put(&mut inv, Place::Backpack(4), greataxe(3));
        fill_backpack(&mut inv);
        let before = inv.clone();
        assert_eq!(
            inv.move_item(MAIN, Place::Backpack(4)),
            Err(InvError::BackpackFull)
        );
        assert_eq!(inv, before);
    }

    #[test]
    fn move_two_hander_out_and_off_hand_rules() {
        let mut inv = Inventory::new();
        put(&mut inv, MAIN, greataxe(1));
        put(&mut inv, Place::Backpack(0), sword(2));
        put(&mut inv, Place::Backpack(1), shield(3));
        // Swapping the two-hander for a one-hander: fine.
        inv.move_item(MAIN, Place::Backpack(0)).unwrap();
        assert_eq!(id_at(&inv, MAIN), Some(2));
        assert_eq!(id_at(&inv, Place::Backpack(0)), Some(1));
        // Two-hander onto a shield cell: the shield can't go in MainHand.
        put(&mut inv, MAIN, greataxe(4));
        let before = inv.clone();
        assert_eq!(
            inv.move_item(MAIN, Place::Backpack(1)),
            Err(InvError::WrongSlot)
        );
        assert_eq!(inv, before);
        // Into an empty cell: unblocks the off hand.
        inv.move_item(MAIN, Place::Backpack(9)).unwrap();
        assert!(!inv.off_hand_blocked());
    }

    #[test]
    fn move_off_hand_onto_two_hander_in_pack_is_refused() {
        let mut inv = Inventory::new();
        put(&mut inv, OFF, shield(1));
        put(&mut inv, Place::Backpack(0), greataxe(2));
        let before = inv.clone();
        assert_eq!(
            inv.move_item(OFF, Place::Backpack(0)),
            Err(InvError::WrongSlot)
        );
        assert_eq!(inv, before);
    }

    // ---- totals and compare -----------------------------------------------

    #[test]
    fn item_ids_never_run_out() {
        let mut ids = ItemIds::starting_at(u32::MAX);
        assert_eq!(ids.next(), ItemId(u32::MAX));
        assert_eq!(ids.next(), ItemId(1));
    }

    #[test]
    fn a_pack_laid_out_again_keeps_the_two_hand_rule() {
        let mut inv = Inventory::new();
        assert!(inv.restore(MAIN, greataxe(1)));
        assert!(!inv.restore(OFF, shield(2)));
        let mut inv = Inventory::new();
        assert!(inv.restore(OFF, shield(2)));
        assert!(!inv.restore(MAIN, greataxe(1)));
        assert!(inv.restore(MAIN, sword(3)));
    }

    #[test]
    fn bonuses_armour_damage_totals() {
        let mut inv = Inventory::new();
        assert!(inv.bonuses().is_zero());
        assert_eq!(inv.armour(), 0);
        assert_eq!(inv.damage(), (1, 2));

        put(
            &mut inv,
            Place::Equipped(Slot::Head),
            bonus(helm(1), Attribute::Strength, 2),
        );
        put(&mut inv, OFF, bonus(shield(2), Attribute::Vitality, 3));
        put(
            &mut inv,
            Place::Equipped(Slot::RingLeft),
            bonus(ring(3), Attribute::Strength, -1),
        );
        put(&mut inv, MAIN, sword(4));
        // Backpack and belt never count.
        put(
            &mut inv,
            Place::Backpack(0),
            bonus(helm(5), Attribute::Wisdom, 50),
        );
        assert_eq!(inv.bonuses(), attrs([1, 3, 0, 0, 0, 0]));
        assert_eq!(inv.armour(), 4 + 6);
        assert_eq!(inv.damage(), (3, 8));
    }

    #[test]
    fn compare_cases() {
        let mut inv = Inventory::new();
        put(
            &mut inv,
            Place::Equipped(Slot::Head),
            bonus(helm(1), Attribute::Strength, 2),
        );
        put(
            &mut inv,
            Place::Backpack(0),
            bonus(
                bonus(helm(2), Attribute::Strength, 1),
                Attribute::Agility,
                4,
            ),
        );
        put(
            &mut inv,
            Place::Backpack(1),
            bonus(item(3, ItemKind::Amulet), Attribute::Wisdom, 5),
        );
        put(&mut inv, Place::Backpack(2), potion(4));
        put(&mut inv, Place::Belt(0), potion(5));

        // Replacement: +1 STR -> net -1 STR, +4 AGI.
        assert_eq!(inv.compare(Place::Backpack(0)), attrs([-1, 0, 4, 0, 0, 0]));
        // Empty slot: the item's own bonuses.
        assert_eq!(inv.compare(Place::Backpack(1)), attrs([0, 0, 0, 0, 0, 5]));
        // Consumables, worn items, empty places: zero.
        assert!(inv.compare(Place::Backpack(2)).is_zero());
        assert!(inv.compare(Place::Belt(0)).is_zero());
        assert!(inv.compare(Place::Equipped(Slot::Head)).is_zero());
        assert!(inv.compare(Place::Backpack(20)).is_zero());
        assert!(inv.compare(Place::Backpack(999)).is_zero());

        // compare agrees with what equip actually does.
        for i in 0..3 {
            let mut after = inv.clone();
            let want = inv.compare(Place::Backpack(i));
            if after.equip(Place::Backpack(i)).is_ok() {
                assert_eq!(after.bonuses().minus(inv.bonuses()), want);
            }
        }
    }

    #[test]
    fn compare_two_hander_displaces_off_hand() {
        let mut inv = Inventory::new();
        put(&mut inv, MAIN, bonus(sword(1), Attribute::Strength, 3));
        put(&mut inv, OFF, bonus(shield(2), Attribute::Vitality, 4));
        put(
            &mut inv,
            Place::Backpack(0),
            bonus(greataxe(3), Attribute::Strength, 8),
        );
        let want = attrs([5, -4, 0, 0, 0, 0]);
        assert_eq!(inv.compare(Place::Backpack(0)), want);
        // Same answer with a full backpack, even though equip would refuse.
        let mut full = inv.clone();
        fill_backpack(&mut full);
        assert_eq!(full.compare(Place::Backpack(0)), want);
        // And it matches equip.
        let mut after = inv.clone();
        after.equip(Place::Backpack(0)).unwrap();
        assert_eq!(after.bonuses().minus(inv.bonuses()), want);
    }

    #[test]
    fn compare_off_hand_displaces_two_hander() {
        let mut inv = Inventory::new();
        put(&mut inv, MAIN, bonus(greataxe(1), Attribute::Strength, 8));
        put(
            &mut inv,
            Place::Backpack(0),
            bonus(shield(2), Attribute::Vitality, 4),
        );
        assert_eq!(inv.compare(Place::Backpack(0)), attrs([-8, 4, 0, 0, 0, 0]));
    }

    #[test]
    fn armour_if_equipped_counts_what_comes_off() {
        let mut inv = Inventory::new();
        put(&mut inv, Place::Equipped(Slot::Head), helm(1));
        put(&mut inv, MAIN, sword(2));
        put(&mut inv, OFF, shield(3));
        put(&mut inv, Place::Backpack(0), armour(4, Slot::Head, 9));
        put(&mut inv, Place::Backpack(1), greataxe(5));
        put(&mut inv, Place::Backpack(2), cloak(6));
        put(&mut inv, Place::Backpack(3), quiver(7));
        put(&mut inv, Place::Backpack(4), potion(8));
        assert_eq!(inv.armour(), 4 + 6);

        // A better helm in place of the worn one.
        assert_eq!(inv.armour_if_equipped(Place::Backpack(0)), Some(9 + 6));
        // A two-hander takes the shield off with it.
        assert_eq!(inv.armour_if_equipped(Place::Backpack(1)), Some(4));
        // A cloak into an empty slot adds its own; a quiver adds nothing.
        assert_eq!(inv.armour_if_equipped(Place::Backpack(2)), Some(4 + 6 + 2));
        assert_eq!(inv.armour_if_equipped(Place::Backpack(3)), Some(4 + 6));
        // Consumables, worn items and empty places have nothing to say.
        assert_eq!(inv.armour_if_equipped(Place::Backpack(4)), None);
        assert_eq!(inv.armour_if_equipped(Place::Equipped(Slot::Head)), None);
        assert_eq!(inv.armour_if_equipped(Place::Backpack(20)), None);

        // It agrees with what equip actually does.
        for i in 0..4 {
            let mut after = inv.clone();
            let want = inv.armour_if_equipped(Place::Backpack(i));
            after.equip(Place::Backpack(i)).unwrap();
            assert_eq!(Some(after.armour()), want, "pack cell {i}");
        }

        // A shield in place of a two-hander takes the two-hander off.
        let mut inv = Inventory::new();
        put(&mut inv, MAIN, greataxe(1));
        put(&mut inv, Place::Backpack(0), shield(2));
        assert_eq!(inv.armour_if_equipped(Place::Backpack(0)), Some(6));
    }

    #[test]
    fn compare_ring_uses_equip_slot_choice() {
        let mut inv = Inventory::new();
        put(
            &mut inv,
            Place::Equipped(Slot::RingLeft),
            bonus(ring(1), Attribute::Dexterity, 3),
        );
        put(
            &mut inv,
            Place::Backpack(0),
            bonus(ring(2), Attribute::Dexterity, 2),
        );
        // Right ring is empty, so nothing is replaced.
        assert_eq!(inv.compare(Place::Backpack(0)), attrs([0, 0, 0, 2, 0, 0]));
        put(
            &mut inv,
            Place::Equipped(Slot::RingRight),
            bonus(ring(3), Attribute::Dexterity, 1),
        );
        // Both full: replaces the left one.
        assert_eq!(inv.compare(Place::Backpack(0)), attrs([0, 0, 0, -1, 0, 0]));
    }

    // ---- character --------------------------------------------------------

    #[test]
    fn class_base_attributes_have_the_right_shape() {
        for class in Class::ALL {
            let a = class.base_attributes();
            for v in a.0 {
                assert!((5..=15).contains(&v), "{class:?} {v}");
            }
            let [p, q] = class.primary_attributes();
            for other in Attribute::ALL {
                if other != p && other != q {
                    assert!(a.get(p) > a.get(other));
                    assert!(a.get(q) > a.get(other));
                }
            }
        }
        let mage = Class::Mage.base_attributes();
        let lowest = *mage.0.iter().min().unwrap();
        assert_eq!(mage.get(Attribute::Vitality), lowest);
    }

    #[test]
    fn new_character() {
        let c = Character::new("Varric", Class::Barbarian);
        assert_eq!(c.name, "Varric");
        assert_eq!(c.level, 1);
        assert_eq!(c.xp, 0);
        assert_eq!(c.points, 0);
        assert_eq!(c.base, Class::Barbarian.base_attributes());
        assert_eq!(c.attributes(), c.base);
        assert_eq!(c.health, c.max_health());
        assert_eq!(c.mana, c.max_mana());
        assert_eq!(c.inventory, Inventory::new());
        assert!(c.perks.is_empty());
        assert_eq!(c.run_trait, None);
    }

    #[test]
    fn max_health_and_mana_use_total_attributes() {
        // A Ranger: no passive or trait on top of the attributes.
        let mut c = Character::new("Test", Class::Ranger);
        let vit = c.base.get(Attribute::Vitality);
        let int = c.base.get(Attribute::Intelligence);
        assert_eq!(c.max_health(), (50 + 10 * vit) as u32);
        assert_eq!(c.max_mana(), (10 + 5 * int) as u32);

        put(
            &mut c.inventory,
            Place::Equipped(Slot::Chest),
            bonus(
                bonus(armour(1, Slot::Chest, 5), Attribute::Vitality, 3),
                Attribute::Intelligence,
                2,
            ),
        );
        assert_eq!(c.attributes().get(Attribute::Vitality), vit + 3);
        assert_eq!(c.max_health(), (50 + 10 * (vit + 3)) as u32);
        assert_eq!(c.max_mana(), (10 + 5 * (int + 2)) as u32);

        // Gear in the backpack does not count.
        put(
            &mut c.inventory,
            Place::Backpack(0),
            bonus(helm(2), Attribute::Vitality, 40),
        );
        assert_eq!(c.max_health(), (50 + 10 * (vit + 3)) as u32);

        // A negative total never underflows.
        put(
            &mut c.inventory,
            Place::Equipped(Slot::Head),
            bonus(helm(3), Attribute::Vitality, -100),
        );
        assert_eq!(c.max_health(), 50);
    }

    #[test]
    fn xp_curve() {
        let mut c = Character::new("Test", Class::Ranger);
        let mut last = 0;
        for (level, want) in [(1, 100), (2, 283), (4, 800), (7, 1852)] {
            c.level = level;
            assert_eq!(c.xp_for_next_level(), want, "level {level}");
        }
        for level in 1..50 {
            c.level = level;
            let need = c.xp_for_next_level();
            assert!(need > last);
            last = need;
        }
    }

    #[test]
    fn experience_fills_the_bar_and_levels_up() {
        let mut c = Character::new("Test", Class::Ranger);
        let base = c.base;
        // Short of the first level: nothing but the bar moves.
        assert_eq!(c.gain_xp(99), 0);
        assert_eq!((c.level, c.xp, c.points), (1, 99, 0));
        // The last point of it: level 2, three points, an empty bar.
        assert_eq!(c.gain_xp(1), 1);
        assert_eq!((c.level, c.xp, c.points), (2, 0, POINTS_PER_LEVEL));
        // What is left over carries into the next level.
        assert_eq!(c.gain_xp(283 + 40), 1);
        assert_eq!((c.level, c.xp, c.points), (3, 40, 2 * POINTS_PER_LEVEL));
        // Levelling alone changes no attribute.
        assert_eq!(c.base, base);
        assert_eq!(c.gain_xp(0), 0);
    }

    #[test]
    fn one_gain_can_cross_several_levels() {
        let mut c = Character::new("Test", Class::Mage);
        // 100 + 283 + 520 = 903 reaches level 4.
        assert_eq!(c.gain_xp(903 + 7), 3);
        assert_eq!((c.level, c.xp), (4, 7));
        assert_eq!(c.points, 3 * POINTS_PER_LEVEL);
        assert!(c.xp < c.xp_for_next_level());
    }

    #[test]
    fn experience_never_overflows_or_passes_the_last_level() {
        let mut c = Character::new("Test", Class::Barbarian);
        c.gain_xp(u64::MAX);
        c.gain_xp(u64::MAX);
        assert_eq!(c.level, MAX_LEVEL);
        assert_eq!(c.points, (MAX_LEVEL - 1) * POINTS_PER_LEVEL);
        assert!(c.xp < c.xp_for_next_level());
        assert_eq!(c.gain_xp(u64::MAX), 0);
    }

    #[test]
    fn points_go_wherever_the_player_likes() {
        let mut c = Character::new("Test", Class::Ranger);
        let base = c.base;
        // None to spend yet.
        assert!(!c.spend_point(Attribute::Strength));
        assert_eq!(c.base, base);

        c.gain_xp(100);
        assert_eq!(c.points, 3);
        // All three into one attribute, and not the class's own.
        for _ in 0..3 {
            assert!(c.spend_point(Attribute::Strength));
        }
        assert_eq!(c.points, 0);
        assert_eq!(
            c.base.get(Attribute::Strength),
            base.get(Attribute::Strength) + 3
        );
        assert!(!c.spend_point(Attribute::Strength));

        // Or spread about; the pools follow the attributes.
        c.gain_xp(283);
        let (health, mana) = (c.max_health(), c.max_mana());
        assert!(c.spend_point(Attribute::Vitality));
        assert!(c.spend_point(Attribute::Intelligence));
        assert!(c.spend_point(Attribute::Wisdom));
        assert_eq!(c.points, 0);
        assert_eq!(c.max_health(), health + 10);
        assert_eq!(c.max_mana(), mana + 5);
        for a in Attribute::ALL {
            assert!(!a.governs().is_empty());
        }
    }

    // ---- sample character -------------------------------------------------

    #[test]
    fn sample_is_deterministic() {
        for class in Class::ALL {
            for seed in [0, 1, 42, u64::MAX] {
                assert_eq!(sample_character(class, seed), sample_character(class, seed));
            }
            assert_ne!(sample_character(class, 1), sample_character(class, 2));
        }
    }

    #[test]
    fn sample_invariants() {
        for class in Class::ALL {
            for seed in 0..200 {
                let c = sample_character(class, seed);
                let inv = &c.inventory;
                assert_eq!(c.class, class);
                assert_invariants(inv);
                assert!(!c.name.is_empty() && c.name.is_ascii());

                // About two thirds of the slots.
                let worn = Slot::ALL
                    .iter()
                    .filter(|&&s| inv.equipped(s).is_some())
                    .count();
                assert!((8..=9).contains(&worn), "{worn} worn");
                assert!(inv.equipped(Slot::MainHand).is_some());

                // Class weapons.
                let main = match inv.equipped(Slot::MainHand).unwrap().kind {
                    ItemKind::Weapon { kind, .. } => kind,
                    other => panic!("main hand holds {other:?}"),
                };
                match class {
                    Class::Barbarian => {
                        assert!(matches!(main, WeaponKind::Greataxe | WeaponKind::Axe))
                    }
                    Class::Ranger => {
                        assert_eq!(main, WeaponKind::Bow);
                        assert!(inv.off_hand_blocked());
                    }
                    Class::Mage => {
                        assert!(matches!(main, WeaponKind::Staff | WeaponKind::Wand))
                    }
                    Class::Monk => assert_eq!(main, WeaponKind::Quarterstaff),
                    Class::Apprentice => assert_eq!(Some(main), c.specialty),
                    _ => assert_eq!(main, class.def().weapon),
                }
                assert_eq!(inv.equipped(Slot::OffHand).is_some(), !main.two_handed());

                // Backpack: about twelve, with a ring, a two-hander and
                // every rarity.
                let pack: Vec<&Item> = (0..BACKPACK_SIZE)
                    .filter_map(|i| inv.get(Place::Backpack(i)))
                    .collect();
                assert_eq!(pack.len(), 12);
                assert!(pack.iter().any(|it| it.kind == ItemKind::Ring));
                assert!(pack.iter().any(|it| it.two_handed()));
                assert!(pack.iter().any(|it| it.is_consumable()));
                for r in Rarity::ALL {
                    assert!(pack.iter().any(|it| it.rarity == r), "no {r:?}");
                }

                // Belt: three potions and a waystone.
                let belt: Vec<&Item> = (0..BELT_SIZE)
                    .filter_map(|i| inv.get(Place::Belt(i)))
                    .collect();
                assert_eq!(belt.len(), 4);
                assert_eq!(belt[3].kind, ItemKind::Consumable(Consumable::Waystone));

                // Every item is sane.
                for (_, it) in inv.items() {
                    if it.is_consumable() {
                        assert!(it.bonuses.is_zero());
                    } else {
                        assert!(!it.bonuses.is_zero(), "{}", it.name);
                        assert!(!it.slots().is_empty());
                    }
                    if let ItemKind::Weapon {
                        min_damage,
                        max_damage,
                        ..
                    } = it.kind
                    {
                        assert!(0 < min_damage && min_damage <= max_damage);
                    }
                }

                // Perks and skills: the class's own, 3 trained (one of them
                // a skill, for a class with skills), what the level has
                // reached past those trainable, the rest locked above the
                // current level, rising.
                let names: Vec<&str> = crate::training::catalogue(class)
                    .iter()
                    .map(|def| def.name)
                    .collect();
                assert_eq!(
                    c.perks.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(),
                    names
                );
                let count = |want: fn(&PerkState) -> bool| {
                    c.perks.iter().filter(|p| want(&p.state)).count()
                };
                assert_eq!(count(|s| *s == PerkState::Trained), 3);
                let reached = crate::training::catalogue(class)
                    .iter()
                    .filter(|def| def.level <= c.level)
                    .count();
                assert!(reached >= 3, "{class:?} at level {}", c.level);
                assert_eq!(count(|s| *s == PerkState::Trainable), reached - 3);
                let skilled = crate::training::catalogue(class)[..3]
                    .iter()
                    .filter(|def| def.skill.is_some())
                    .count();
                assert_eq!(skilled, 1, "{class:?}");
                assert_eq!(
                    crate::training::skills(&c).iter().flatten().count(),
                    skilled,
                    "{class:?}"
                );
                let locked: Vec<u32> = c
                    .perks
                    .iter()
                    .filter_map(|p| match p.state {
                        PerkState::Locked(l) => Some(l),
                        _ => None,
                    })
                    .collect();
                assert!(!locked.is_empty());
                // Two at one level are a pick.
                assert!(locked.windows(2).all(|w| w[0] <= w[1]));
                assert!(locked.iter().all(|&l| l > c.level));

                // Level, experience and pools.
                assert!((6..=8).contains(&c.level));
                assert!(c.xp > 0 && c.xp < c.xp_for_next_level());
                assert!(c.health > 0 && c.health <= c.max_health());
                assert!(c.mana <= c.max_mana());
                assert!(c.currency > 0);
            }
        }
    }

    #[test]
    fn sample_gear_moves_cleanly() {
        // Equip every backpack item of a sample in turn: the rules hold
        // throughout and no item is lost or duplicated.
        for class in Class::ALL {
            for seed in 0..20 {
                let mut c = sample_character(class, seed);
                let total = c.inventory.items().count();
                for i in 0..BACKPACK_SIZE {
                    let _ = c.inventory.equip(Place::Backpack(i));
                    assert_invariants(&c.inventory);
                    assert_eq!(c.inventory.items().count(), total);
                }
            }
        }
    }
}
