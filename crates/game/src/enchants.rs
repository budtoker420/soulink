//! Enchants on gear (spec 4.5): pure game logic.
//!
//! An attribute bonus moves a number. An enchant answers something that
//! happens in the fight: a blow landing, a kill, a parry, a dodge, standing
//! unnoticed. Each is a borrowed piece of a way to play, so a Barbarian with
//! Flurry and Plunder fights like a swashbuckler and a Ranger with Ambush
//! like a rogue.
//!
//! An item carries none, one, two or three by its rarity
//! ([`count`]). Each [`Enchantment`] is a kind and a power, in the kind's
//! own unit: percent for most, points for a few ([`Enchant::unit`]). The
//! same enchant on several worn pieces adds up, to a cap of its own
//! ([`Enchant::cap`]); [`worn`] gives the totals and [`Gear`] what the fight
//! makes of them.
//!
//! Where a kind may sit is fixed ([`Enchant::fits`]): weapons carry what a
//! blow does, armour what answers a blow, jewellery what the purse and the
//! flask gain. Which class it suits ([`Enchant::suits`]) only leans the
//! roll; anyone may wear anything.

use crate::{
    derived::Derived,
    items::{
        AttackKind, BackKind, Character, Class, Inventory, Item, ItemKind, OffHandKind, Rarity,
        Slot, WeaponKind,
    },
    modifiers,
};

/// Hits in a row that Flurry counts, at most.
pub const FLURRY_MAX: u8 = 5;
/// Seconds after a hit before Flurry's count lapses.
pub const FLURRY_WINDOW: f32 = 2.5;
/// Seconds after a parry in which Riposte's next blow must land.
pub const RIPOSTE_WINDOW: f32 = 2.0;
/// Seconds after a block that Resolve counted before it counts another.
pub const RESOLVE_EVERY: f32 = 1.0;
/// How far off the next to catch a Contagion may stand, in tiles (to its
/// edge).
pub const CONTAGION_RADIUS: f32 = 3.0;
/// Seconds of standing still before Steady is at its full share.
pub const STEADY_TIME: f32 = 1.5;
/// The share of health at which Berserk is at its full share; it rises
/// evenly from nothing at full health.
pub const BERSERK_FLOOR: f32 = 0.25;
/// Leeching gives back this share of its usual from an arrow, a bolt or a
/// blast: dealt from out of reach, they risk less than a blow does.
pub const LEECH_SHOT_SHARE: f32 = 0.5;
/// The share of a blocked blow that a bare-handed guard lets through with
/// Ironhand worn (0.6 without).
pub const IRONHAND_BLOCK: f32 = 0.3;
/// Powers given in points grow by this much per floor, as a weapon's damage
/// does with its depth.
const DEPTH_SCALING: f32 = 0.10;

/// What an enchant does. A save names one by its [`Enchant::key`], so the
/// order here is free to change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Enchant {
    // What a blow does: weapons.
    /// A share of the damage dealt comes back as health.
    Leeching,
    /// Magic damage added to each hit, scaled by Wisdom.
    Runed,
    /// More impact against an enemy's footing.
    Sundering,
    /// More damage to a staggered enemy.
    Cruel,
    /// Each hit in a row quickens the next, up to [`FLURRY_MAX`]; a miss
    /// clears them.
    Flurry,
    /// More damage to an enemy that has not noticed the player: the opening
    /// shot from beyond its sight.
    Ambush,
    /// More damage to elites, sub-bosses and bosses.
    GiantSlayer,
    /// Damage builds while the player stands still.
    Steady,
    /// Damage rises as health falls.
    Berserk,
    /// A kill by the chain's finisher or a heavy pays more coin.
    Plunder,
    /// A kill gives back mana.
    Siphoning,
    /// One that dies poisoned or under a Death Mark hands a share of it on
    /// to the nearest enemy.
    Contagion,
    // What answers a blow: armour.
    /// An attacker whose blow lands or is blocked takes a share of it.
    Thorns,
    /// After a parry, the next blow hits harder.
    Riposte,
    /// A blow dodged through gives back stamina.
    Slipstream,
    /// A blow dodged through costs whoever dealt it a share of the footing
    /// a parry would.
    Feint,
    /// A blow blocked shortens the waits of the skills.
    Resolve,
    /// A kill gives back stamina.
    Reaver,
    /// Bare hands hit harder and guard better.
    Ironhand,
    /// Enemies notice the player from nearer.
    Muffled,
    // What the purse and the flask gain: jewellery.
    /// Potions restore more.
    Mending,
    /// Health comes back faster while no enemy has noticed the player.
    Vigil,
    /// More coin found.
    Gilded,
    /// More experience earned.
    Scholar,
}

/// What a power counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Unit {
    /// Hundredths: a power of 25 is 25%.
    Percent,
    /// Whole points of damage, stamina or mana.
    Points,
}

/// Everything that is one enchant's own, in one place: what it is called,
/// what a save calls it, how it names an item, what its power counts, how
/// strong it rolls and how far it adds up, who it suits and how it reads.
/// [`Enchant::def`] gives each its row. What it does in the fight is not
/// here: [`Gear::of`] turns the worn totals into the numbers combat reads,
/// and where it may sit is [`Enchant::fits`]'s, by kind of item.
#[derive(Debug, Clone, Copy)]
pub struct EnchantDef {
    /// As the tooltip and the sheet name it.
    pub name: &'static str,
    /// What a save calls it: lower case ASCII, never changed once shipped.
    pub key: &'static str,
    /// The word it puts before an item's name: "Leeching Greataxe".
    pub prefix: &'static str,
    /// What it puts after an item's name: "Helm of Thorns".
    pub suffix: &'static str,
    /// What its power counts.
    pub unit: Unit,
    /// The least and the most power one piece can carry on the first floor.
    pub range: (u32, u32),
    /// The most power that counts, however many worn pieces carry it. The
    /// kinds that grow with depth sit on one slot only and have none
    /// (`u32::MAX`).
    pub cap: u32,
    /// Whether its power grows with the floor an item is made for. Points
    /// of damage must keep pace with what they are dealt to; a share keeps
    /// pace by itself, and stamina and mana do not grow with depth.
    pub grows_with_depth: bool,
    /// The classes that get nothing from it as they are played (see
    /// [`Enchant::suits`]).
    pub unsuited: &'static [Class],
    /// One line on what a power of it does, ASCII, for a tooltip or the
    /// sheet.
    pub describe: fn(u32) -> String,
}

impl Enchant {
    pub const ALL: [Enchant; 24] = [
        Enchant::Leeching,
        Enchant::Runed,
        Enchant::Sundering,
        Enchant::Cruel,
        Enchant::Flurry,
        Enchant::Ambush,
        Enchant::GiantSlayer,
        Enchant::Steady,
        Enchant::Berserk,
        Enchant::Plunder,
        Enchant::Siphoning,
        Enchant::Contagion,
        Enchant::Thorns,
        Enchant::Riposte,
        Enchant::Slipstream,
        Enchant::Feint,
        Enchant::Resolve,
        Enchant::Reaver,
        Enchant::Ironhand,
        Enchant::Muffled,
        Enchant::Mending,
        Enchant::Vigil,
        Enchant::Gilded,
        Enchant::Scholar,
    ];

    /// The colour of its light, as sRGB: what a thing that carries it
    /// shimmers with, and what it lets go when it does its work. Magic is
    /// one of the few things allowed a saturated colour (docs/ART.md 2.3),
    /// so each has one that says what it is about: blood for what feeds on
    /// a wound, Frost for mana and runes, old gold for coin, and so on.
    /// They are told apart by hue, and none is pure or near white.
    pub const fn light(self) -> u32 {
        match self {
            Self::Leeching => 0xb03024,
            Self::Runed => 0x6f9fd0,
            Self::Sundering => 0xc8a25a,
            Self::Cruel => 0xb03a6a,
            Self::Flurry => 0xa8c8b0,
            Self::Ambush => 0x6a5aa8,
            Self::GiantSlayer => 0xe8862a,
            Self::Steady => 0x8fb07a,
            Self::Berserk => 0xd8402a,
            Self::Plunder => 0xe0b040,
            Self::Siphoning => 0x58b8d8,
            Self::Contagion => 0x58a83c,
            Self::Thorns => 0x8aa838,
            Self::Riposte => 0xa8c0d8,
            Self::Slipstream => 0x90c8d8,
            Self::Feint => 0xc89ad8,
            Self::Resolve => 0x5a78c8,
            Self::Reaver => 0xd06030,
            Self::Ironhand => 0xb0a890,
            Self::Muffled => 0x8a84a8,
            Self::Mending => 0xd07070,
            Self::Vigil => 0x90c890,
            Self::Gilded => 0xe8c050,
            Self::Scholar => 0xb8c8e8,
        }
    }

    /// Its row: everything that is this enchant's own (see [`EnchantDef`]).
    pub const fn def(self) -> &'static EnchantDef {
        match self {
            Self::Leeching => &EnchantDef {
                name: "Leeching",
                key: "leeching",
                prefix: "Leeching",
                suffix: "of the Leech",
                unit: Unit::Percent,
                range: (3, 8),
                cap: 15,
                grows_with_depth: false,
                unsuited: &[],
                describe: |p| format!("Heals {p}% of damage, half that at range"),
            },
            Self::Runed => &EnchantDef {
                name: "Runed",
                key: "runed",
                prefix: "Runed",
                suffix: "of Runes",
                unit: Unit::Points,
                range: (1, 3),
                cap: u32::MAX,
                grows_with_depth: true,
                unsuited: &[Class::Mage, Class::Necromancer],
                describe: |p| format!("+{p} magic damage a hit, by Wisdom"),
            },
            Self::Sundering => &EnchantDef {
                name: "Sundering",
                key: "sundering",
                prefix: "Sundering",
                suffix: "of Sundering",
                unit: Unit::Percent,
                range: (20, 40),
                cap: 60,
                grows_with_depth: false,
                unsuited: &[],
                describe: |p| format!("Blows break footing {p}% harder"),
            },
            Self::Cruel => &EnchantDef {
                name: "Cruel",
                key: "cruel",
                prefix: "Cruel",
                suffix: "of Cruelty",
                unit: Unit::Percent,
                range: (15, 30),
                cap: 50,
                grows_with_depth: false,
                unsuited: &[],
                describe: |p| format!("{p}% more damage to the staggered"),
            },
            Self::Flurry => &EnchantDef {
                name: "Flurry",
                key: "flurry",
                prefix: "Flurrying",
                suffix: "of the Flurry",
                unit: Unit::Percent,
                range: (3, 5),
                cap: 6,
                grows_with_depth: false,
                unsuited: &[],
                describe: |p| format!("Each hit in a row: {p}% faster, to {FLURRY_MAX}"),
            },
            Self::Ambush => &EnchantDef {
                name: "Ambush",
                key: "ambush",
                prefix: "Lurking",
                suffix: "of Ambush",
                unit: Unit::Percent,
                range: (40, 70),
                cap: 100,
                grows_with_depth: false,
                unsuited: &[Class::Barbarian, Class::Monk, Class::Swashbuckler],
                describe: |p| format!("{p}% more damage to the unaware"),
            },
            Self::GiantSlayer => &EnchantDef {
                name: "Giant-slayer",
                key: "giantslayer",
                prefix: "Giant-slaying",
                suffix: "of Giant-slaying",
                unit: Unit::Percent,
                range: (8, 15),
                cap: 25,
                grows_with_depth: false,
                unsuited: &[],
                describe: |p| format!("{p}% more damage to elites and bosses"),
            },
            Self::Steady => &EnchantDef {
                name: "Steady",
                key: "steady",
                prefix: "Steady",
                suffix: "of the Steady",
                unit: Unit::Percent,
                range: (15, 25),
                cap: 35,
                grows_with_depth: false,
                unsuited: &[Class::Barbarian, Class::Monk],
                describe: |p| format!("Up to {p}% more damage standing still"),
            },
            Self::Berserk => &EnchantDef {
                name: "Berserk",
                key: "berserk",
                prefix: "Berserk",
                suffix: "of the Berserk",
                unit: Unit::Percent,
                range: (15, 30),
                cap: 40,
                grows_with_depth: false,
                unsuited: &[Class::Ranger, Class::Mage, Class::Necromancer],
                describe: |p| format!("Up to {p}% more damage as health falls"),
            },
            Self::Plunder => &EnchantDef {
                name: "Plunder",
                key: "plunder",
                prefix: "Plundering",
                suffix: "of Plunder",
                unit: Unit::Percent,
                range: (25, 50),
                cap: 75,
                grows_with_depth: false,
                unsuited: &[Class::Ranger, Class::Mage, Class::Necromancer],
                describe: |p| format!("Finisher and heavy kills pay {p}% more"),
            },
            Self::Siphoning => &EnchantDef {
                name: "Siphoning",
                key: "siphoning",
                prefix: "Siphoning",
                suffix: "of Siphoning",
                unit: Unit::Points,
                range: (2, 5),
                cap: 10,
                grows_with_depth: false,
                // Whoever spends no mana: see [`Enchant::suits`].
                unsuited: &[],
                describe: |p| format!("A kill gives back {p} mana"),
            },
            Self::Contagion => &EnchantDef {
                name: "Contagion",
                key: "contagion",
                prefix: "Contagious",
                suffix: "of Contagion",
                unit: Unit::Percent,
                range: (40, 70),
                // Never all of it, so that what is handed on dies away.
                cap: 80,
                grows_with_depth: false,
                // Whoever leaves neither: see [`Enchant::works_for`].
                unsuited: &[],
                describe: |p| format!("Kills spread {p}% of poison, blood, marks"),
            },
            Self::Thorns => &EnchantDef {
                name: "Thorns",
                key: "thorns",
                prefix: "Barbed",
                suffix: "of Thorns",
                unit: Unit::Percent,
                range: (40, 80),
                cap: 150,
                grows_with_depth: false,
                unsuited: &[],
                describe: |p| format!("Attackers take {p}% of their blow"),
            },
            Self::Riposte => &EnchantDef {
                name: "Riposte",
                key: "riposte",
                prefix: "Vengeful",
                suffix: "of Riposte",
                unit: Unit::Percent,
                range: (30, 60),
                cap: 100,
                grows_with_depth: false,
                unsuited: &[Class::Ranger, Class::Mage, Class::Necromancer],
                describe: |p| format!("After a parry, next blow {p}% harder"),
            },
            Self::Slipstream => &EnchantDef {
                name: "Slipstream",
                key: "slipstream",
                prefix: "Slipping",
                suffix: "of the Slip",
                unit: Unit::Points,
                range: (10, 20),
                // Never the whole of a dodge's cost back.
                cap: 20,
                grows_with_depth: false,
                unsuited: &[],
                describe: |p| format!("A blow dodged gives back {p} stamina"),
            },
            Self::Feint => &EnchantDef {
                name: "Feint",
                key: "feint",
                prefix: "Feinting",
                suffix: "of the Feint",
                unit: Unit::Percent,
                range: (30, 50),
                // Never as good as the parry it borrows from.
                cap: 75,
                grows_with_depth: false,
                unsuited: &[],
                describe: |p| format!("A dodge breaks footing: {p}% of a parry's"),
            },
            Self::Resolve => &EnchantDef {
                name: "Resolve",
                key: "resolve",
                prefix: "Resolute",
                suffix: "of Resolve",
                unit: Unit::Percent,
                range: (3, 6),
                cap: 10,
                grows_with_depth: false,
                unsuited: &[Class::Ranger, Class::Mage, Class::Necromancer],
                describe: |p| format!("A block takes {p}% off skill waits"),
            },
            Self::Reaver => &EnchantDef {
                name: "Reaver",
                key: "reaver",
                prefix: "Reaving",
                suffix: "of the Reaver",
                unit: Unit::Points,
                range: (8, 15),
                cap: 30,
                grows_with_depth: false,
                unsuited: &[],
                describe: |p| format!("A kill gives back {p} stamina"),
            },
            Self::Ironhand => &EnchantDef {
                name: "Ironhand",
                key: "ironhand",
                prefix: "Iron",
                suffix: "of the Iron Hand",
                unit: Unit::Points,
                range: (3, 6),
                cap: u32::MAX,
                grows_with_depth: true,
                unsuited: &[Class::Ranger, Class::Mage, Class::Necromancer],
                describe: |p| format!("Bare hands: +{p} damage, firmer guard"),
            },
            Self::Muffled => &EnchantDef {
                name: "Muffled",
                key: "muffled",
                prefix: "Muffled",
                suffix: "of Hush",
                unit: Unit::Percent,
                range: (15, 30),
                cap: 50,
                grows_with_depth: false,
                unsuited: &[],
                describe: |p| format!("Enemies notice you from {p}% nearer"),
            },
            Self::Mending => &EnchantDef {
                name: "Mending",
                key: "mending",
                prefix: "Mending",
                suffix: "of Mending",
                unit: Unit::Percent,
                range: (15, 30),
                cap: 50,
                grows_with_depth: false,
                unsuited: &[],
                describe: |p| format!("Potions restore {p}% more"),
            },
            Self::Vigil => &EnchantDef {
                name: "Vigil",
                key: "vigil",
                prefix: "Watchful",
                suffix: "of the Vigil",
                unit: Unit::Percent,
                range: (100, 300),
                cap: 400,
                grows_with_depth: false,
                unsuited: &[],
                describe: |p| format!("Health returns {p}% faster unnoticed"),
            },
            Self::Gilded => &EnchantDef {
                name: "Gilded",
                key: "gilded",
                prefix: "Gilded",
                suffix: "of Gilt",
                unit: Unit::Percent,
                range: (10, 25),
                cap: 50,
                grows_with_depth: false,
                unsuited: &[],
                describe: |p| format!("{p}% more coin found"),
            },
            Self::Scholar => &EnchantDef {
                name: "Scholar",
                key: "scholar",
                prefix: "Learned",
                suffix: "of the Scholar",
                unit: Unit::Percent,
                range: (5, 15),
                cap: 30,
                grows_with_depth: false,
                unsuited: &[],
                describe: |p| format!("{p}% more experience"),
            },
        }
    }

    pub fn index(self) -> usize {
        self as usize
    }

    /// As the tooltip and the sheet name it.
    pub fn name(self) -> &'static str {
        self.def().name
    }

    /// What a save calls it: lower case ASCII, never changed once shipped.
    pub fn key(self) -> &'static str {
        self.def().key
    }

    pub fn from_key(key: &str) -> Option<Enchant> {
        Self::ALL.into_iter().find(|e| e.key() == key)
    }

    /// The word it puts before an item's name: "Leeching Greataxe".
    pub fn prefix(self) -> &'static str {
        self.def().prefix
    }

    /// What it puts after an item's name: "Helm of Thorns".
    pub fn suffix(self) -> &'static str {
        self.def().suffix
    }

    pub fn unit(self) -> Unit {
        self.def().unit
    }

    /// The least and the most power one piece can carry on the first floor.
    pub fn range(self) -> (u32, u32) {
        self.def().range
    }

    /// Whether its power grows with the floor an item is made for (see
    /// [`EnchantDef::grows_with_depth`]).
    pub fn grows_with_depth(self) -> bool {
        self.def().grows_with_depth
    }

    /// The most power that counts, however many worn pieces carry it. The
    /// kinds that grow with depth sit on one slot only and have none.
    pub fn cap(self) -> u32 {
        self.def().cap
    }

    /// The power a piece of `rarity` made for `depth` carries, for a roll
    /// `t` from 0 to 1. A rare piece rolls in the lower part of the range, a
    /// legendary in the upper.
    pub fn power(self, rarity: Rarity, depth: u32, t: f32) -> u32 {
        let (lo, hi) = self.range();
        let band = rarity.def().enchant_band;
        let t = if t.is_finite() {
            t.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let at = band.0 + (band.1 - band.0) * t;
        let mut power = lo as f32 + (hi - lo) as f32 * at;
        if self.grows_with_depth() {
            power *= 1.0 + DEPTH_SCALING * depth.max(1).saturating_sub(1) as f32;
        }
        (power.round() as u32).max(1)
    }

    /// Whether an item of `kind` may carry it.
    pub fn fits(self, kind: &ItemKind) -> bool {
        use Enchant::*;
        let among = |set: &[Enchant]| set.contains(&self);
        match *kind {
            // An enemy sees all round it from further off than any swing
            // reaches, so of the melee weapons only the dagger has Ambush:
            // it is for whoever steps out of a shadow or out of smoke.
            ItemKind::Weapon {
                kind: WeaponKind::Dagger,
                ..
            } if self == Ambush => true,
            ItemKind::Weapon { kind, .. } => match kind.attack() {
                AttackKind::Melee => among(&[
                    Leeching,
                    Runed,
                    Sundering,
                    Cruel,
                    Flurry,
                    GiantSlayer,
                    Berserk,
                    Plunder,
                    Contagion,
                ]),
                AttackKind::Ranged => among(&[
                    Leeching,
                    Runed,
                    Sundering,
                    Cruel,
                    Flurry,
                    Ambush,
                    GiantSlayer,
                    Steady,
                ]),
                AttackKind::Magic => among(&[
                    Leeching,
                    Sundering,
                    Cruel,
                    Flurry,
                    Ambush,
                    GiantSlayer,
                    Steady,
                    Siphoning,
                    Contagion,
                ]),
            },
            ItemKind::OffHand { kind, .. } => match kind {
                OffHandKind::Shield => among(&[Thorns, Riposte, Resolve, Reaver]),
                OffHandKind::Focus => among(&[Siphoning, Contagion, Vigil, Mending, Scholar]),
                // A plain tool.
                OffHandKind::Torch => false,
            },
            ItemKind::Back { kind, .. } => match kind {
                BackKind::Cloak => among(&[Slipstream, Feint, Muffled, Vigil]),
                BackKind::Quiver => among(&[Steady, Ambush, GiantSlayer, Slipstream]),
            },
            ItemKind::Armour { slot, .. } => match slot {
                Slot::Head => among(&[Scholar, Vigil, Reaver]),
                Slot::Shoulders => among(&[Thorns, Riposte, Resolve, Reaver]),
                Slot::Chest => among(&[Thorns, Riposte, Resolve, Reaver, Vigil]),
                Slot::Hands => among(&[Ironhand, Riposte, Thorns, Reaver]),
                Slot::Waist => among(&[Mending, Reaver, Slipstream]),
                Slot::Legs => among(&[Slipstream, Feint, Muffled, Reaver]),
                Slot::Feet => among(&[Slipstream, Feint, Muffled, Reaver]),
                _ => false,
            },
            ItemKind::Amulet | ItemKind::Ring | ItemKind::Trinket => {
                among(&[Mending, Vigil, Gilded, Scholar, Reaver, Siphoning])
            }
            // A trophy's own enchant is for later; a lantern is a plain
            // tool; consumables carry none, and nor does a valuable, which
            // nobody wears.
            ItemKind::Trophy
            | ItemKind::Lantern
            | ItemKind::Consumable(_)
            | ItemKind::Valuable(_) => false,
        }
    }

    /// Whether anyone of `class` could ever use it. One nobody could is
    /// never rolled: a Rogue poisons, a Necromancer marks, and a Barbarian and
    /// a Swashbuckler learn to draw blood. What a pick alone would give a
    /// class is not counted.
    pub fn works_for(self, class: Class) -> bool {
        use Class::*;
        self != Self::Contagion || matches!(class, Rogue | Necromancer | Barbarian | Swashbuckler)
    }

    /// Whether `class` gets anything from it as the class is played: a bow
    /// cannot parry, and mana is no use to one who spends none. The loot
    /// roll leans on this; nothing forbids wearing the rest.
    pub fn suits(self, class: Class) -> bool {
        let of_use = self != Self::Siphoning || class.def().spends_mana;
        of_use && self.works_for(class) && !self.def().unsuited.contains(&class)
    }

    /// One line on what `power` of it does, ASCII, for a tooltip or the
    /// sheet.
    pub fn describe(self, power: u32) -> String {
        (self.def().describe)(power)
    }
}

/// One enchant on one item: what it is and how strong, in the kind's own
/// unit ([`Enchant::unit`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Enchantment {
    pub kind: Enchant,
    pub power: u32,
}

/// How many enchants a piece of `rarity` carries.
pub fn count(rarity: Rarity) -> usize {
    rarity.def().enchants
}

/// The kinds an item of `kind` may carry, in [`Enchant::ALL`]'s order.
pub fn pool(kind: &ItemKind) -> Vec<Enchant> {
    Enchant::ALL.into_iter().filter(|e| e.fits(kind)).collect()
}

/// The power of each enchant across everything worn, each held to its cap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Worn([u32; Enchant::ALL.len()]);

impl Worn {
    pub const NONE: Worn = Worn([0; Enchant::ALL.len()]);

    /// What `items` carry between them.
    pub fn of<'a>(items: impl IntoIterator<Item = &'a Item>) -> Worn {
        let mut worn = Worn::NONE;
        for e in items.into_iter().flat_map(|item| &item.enchants) {
            let total = &mut worn.0[e.kind.index()];
            *total = total.saturating_add(e.power).min(e.kind.cap());
        }
        worn
    }

    /// The total power of `enchant`, 0 when none is worn.
    pub fn power(&self, enchant: Enchant) -> u32 {
        self.0[enchant.index()]
    }

    /// [`Worn::power`] as a share: 25 is 0.25.
    pub fn share(&self, enchant: Enchant) -> f32 {
        self.power(enchant) as f32 / 100.0
    }

    /// Every enchant worn, with its total power, in [`Enchant::ALL`]'s
    /// order: what the character sheet lists.
    pub fn iter(&self) -> impl Iterator<Item = Enchantment> + '_ {
        Enchant::ALL
            .into_iter()
            .map(|kind| Enchantment {
                kind,
                power: self.power(kind),
            })
            .filter(|e| e.power > 0)
    }

    pub fn is_empty(&self) -> bool {
        self.0.iter().all(|&p| p == 0)
    }
}

/// What everything `inventory` has equipped carries. What sits in the pack
/// counts for nothing.
pub fn worn(inventory: &Inventory) -> Worn {
    Worn::of(inventory.worn())
}

/// What the worn enchants do in a fight, as the numbers combat works with
/// (see [`crate::combat::Fighter::gear`]). Shares are added to 1 where they
/// multiply; everything is nothing at [`Gear::NONE`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gear {
    /// Leeching: the share of damage dealt that comes back as health
    /// ([`LEECH_SHOT_SHARE`] of it from a shot).
    pub leech: f32,
    /// Runed, and the magic on hit of modifiers: damage added to each
    /// direct hit, Wisdom already counted.
    pub runed: f32,
    /// Sundering: the share of impact added.
    pub sunder: f32,
    /// Cruel: the share of damage added against a staggered enemy.
    pub cruel: f32,
    /// Flurry: the share of attack speed each hit in a row adds.
    pub flurry: f32,
    /// Ambush: the share of damage added against an unaware enemy.
    pub ambush: f32,
    /// Giant-slayer: the share of damage added against big game.
    pub giant: f32,
    /// Steady: the share of damage added after [`STEADY_TIME`] stood still.
    pub steady: f32,
    /// Berserk: the share of damage added at [`BERSERK_FLOOR`] of health.
    pub berserk: f32,
    /// Plunder: the share of coin a finisher's or a heavy's kill adds.
    /// Combat only marks the kill ([`crate::combat::Event::Proc`]); the
    /// purse pays.
    pub plunder: f32,
    /// Siphoning: mana a kill gives back.
    pub siphon: f32,
    /// Contagion: the share of its poison or its Death Mark that one who
    /// dies hands on.
    pub contagion: f32,
    /// Thorns: the share of its blow an attacker takes.
    pub thorns: f32,
    /// Riposte: the share of damage added to the blow after a parry.
    pub riposte: f32,
    /// Slipstream: stamina a blow dodged through gives back.
    pub slipstream: f32,
    /// Feint: the share of a parry's work on an enemy's footing that
    /// dodging through its blow does.
    pub feint: f32,
    /// Resolve: the share of each skill's whole wait that a block takes off
    /// what is left of it.
    pub resolve: f32,
    /// Reaver: stamina a kill gives back.
    pub reaver: f32,
    /// Muffled: the share taken off how far enemies notice the player from.
    pub muffle: f32,
    /// Vigil: the share added to health's return while unnoticed.
    pub vigil: f32,
}

impl Gear {
    pub const NONE: Gear = Gear {
        leech: 0.0,
        runed: 0.0,
        sunder: 0.0,
        cruel: 0.0,
        flurry: 0.0,
        ambush: 0.0,
        giant: 0.0,
        steady: 0.0,
        berserk: 0.0,
        plunder: 0.0,
        siphon: 0.0,
        contagion: 0.0,
        thorns: 0.0,
        riposte: 0.0,
        slipstream: 0.0,
        feint: 0.0,
        resolve: 0.0,
        reaver: 0.0,
        muffle: 0.0,
        vigil: 0.0,
    };

    /// What `character` wears, as the fight sees it. Runed's points are
    /// scaled by spell power, as a staff's damage is (Wisdom, then perks,
    /// the passive and the trait).
    pub fn of(character: &Character) -> Gear {
        let worn = worn(&character.inventory);
        let spell_power = Derived::of(&character.attributes()).spell_power
            * crate::traits::boons(character).spell_power;
        Gear {
            leech: worn.share(Enchant::Leeching),
            runed: (worn.power(Enchant::Runed) + modifiers::magic_on_hit(&character.inventory))
                as f32
                * spell_power,
            sunder: worn.share(Enchant::Sundering),
            cruel: worn.share(Enchant::Cruel),
            flurry: worn.share(Enchant::Flurry),
            ambush: worn.share(Enchant::Ambush),
            giant: worn.share(Enchant::GiantSlayer),
            steady: worn.share(Enchant::Steady),
            berserk: worn.share(Enchant::Berserk),
            plunder: worn.share(Enchant::Plunder),
            siphon: worn.power(Enchant::Siphoning) as f32,
            contagion: worn.share(Enchant::Contagion),
            thorns: worn.share(Enchant::Thorns),
            riposte: worn.share(Enchant::Riposte),
            slipstream: worn.power(Enchant::Slipstream) as f32,
            feint: worn.share(Enchant::Feint),
            resolve: worn.share(Enchant::Resolve),
            reaver: worn.power(Enchant::Reaver) as f32,
            muffle: worn.share(Enchant::Muffled),
            vigil: worn.share(Enchant::Vigil),
        }
    }
}

impl Default for Gear {
    fn default() -> Self {
        Gear::NONE
    }
}

/// Ironhand's points of damage for `character`'s bare hands: 0 with a
/// weapon in the main hand or without the enchant.
pub fn ironhand(character: &Character) -> u32 {
    if character.inventory.equipped(Slot::MainHand).is_some() {
        return 0;
    }
    worn(&character.inventory).power(Enchant::Ironhand)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::{Attributes, ItemId};

    #[test]
    fn every_enchant_has_a_light_of_its_own_that_is_a_colour() {
        let channels = |e: Enchant| {
            let c = e.light();
            [(c >> 16) & 0xff, (c >> 8) & 0xff, c & 0xff].map(|v| v as i32)
        };
        for (i, &a) in Enchant::ALL.iter().enumerate() {
            let [r, g, b] = channels(a);
            let (most, least) = (r.max(g).max(b), r.min(g).min(b));
            // Bright enough to show as light, and never white or grey.
            assert!((0xa0..=0xe8).contains(&most), "{a:?}");
            assert!(most - least >= 0x18, "{a:?} is grey");
            for &other in &Enchant::ALL[i + 1..] {
                let apart: i32 = channels(other)
                    .iter()
                    .zip([r, g, b])
                    .map(|(x, y)| (x - y).abs())
                    .sum();
                assert!(apart >= 0x20, "{a:?} and {other:?} are one colour");
            }
        }
    }

    fn item(id: u32, kind: ItemKind, enchants: &[(Enchant, u32)]) -> Item {
        Item {
            id: ItemId(id),
            name: "Test".to_string(),
            rarity: Rarity::Epic,
            kind,
            bonuses: Attributes::ZERO,
            item_level: 1,
            enchants: enchants
                .iter()
                .map(|&(kind, power)| Enchantment { kind, power })
                .collect(),
            modifiers: Vec::new(),
        }
    }

    fn every_kind() -> Vec<ItemKind> {
        let mut kinds = vec![ItemKind::Amulet, ItemKind::Ring, ItemKind::Trinket];
        for kind in WeaponKind::ALL {
            kinds.push(ItemKind::Weapon {
                kind,
                min_damage: 1,
                max_damage: 2,
            });
        }
        // But a torch, which is a plain tool and carries none.
        for kind in OffHandKind::ALL {
            if kind != OffHandKind::Torch {
                kinds.push(ItemKind::OffHand { kind, armour: 0 });
            }
        }
        for kind in BackKind::ALL {
            kinds.push(ItemKind::Back { kind, armour: 0 });
        }
        for slot in Slot::ARMOUR {
            kinds.push(ItemKind::Armour { slot, armour: 1 });
        }
        kinds
    }

    #[test]
    fn all_holds_every_enchant_once_in_declaration_order() {
        // Each enchant and the one declared after it. The match names every
        // one, so a new enchant does not build until it is placed here, and
        // then this walk finds it whether or not `ALL` was given it.
        fn after(e: Enchant) -> Option<Enchant> {
            use Enchant::*;
            match e {
                Leeching => Some(Runed),
                Runed => Some(Sundering),
                Sundering => Some(Cruel),
                Cruel => Some(Flurry),
                Flurry => Some(Ambush),
                Ambush => Some(GiantSlayer),
                GiantSlayer => Some(Steady),
                Steady => Some(Berserk),
                Berserk => Some(Plunder),
                Plunder => Some(Siphoning),
                Siphoning => Some(Contagion),
                Contagion => Some(Thorns),
                Thorns => Some(Riposte),
                Riposte => Some(Slipstream),
                Slipstream => Some(Feint),
                Feint => Some(Resolve),
                Resolve => Some(Reaver),
                Reaver => Some(Ironhand),
                Ironhand => Some(Muffled),
                Muffled => Some(Mending),
                Mending => Some(Vigil),
                Vigil => Some(Gilded),
                Gilded => Some(Scholar),
                Scholar => None,
            }
        }
        let walked: Vec<Enchant> =
            std::iter::successors(Some(Enchant::Leeching), |&e| after(e)).collect();
        assert_eq!(walked, Enchant::ALL.to_vec());
        for (i, e) in walked.into_iter().enumerate() {
            assert_eq!(e.index(), i, "{e:?} is not where it was declared");
        }
    }

    #[test]
    fn every_enchant_fits_some_item_and_suits_some_class() {
        for e in Enchant::ALL {
            assert!(every_kind().iter().any(|k| e.fits(k)), "{e:?} fits nothing");
            assert!(
                Class::ALL.into_iter().any(|c| e.suits(c)),
                "{e:?} suits no one"
            );
        }
        for c in Class::ALL {
            let mana = c.def().spends_mana;
            assert_eq!(Enchant::Siphoning.suits(c), mana, "{c:?}");
        }
    }

    #[test]
    fn of_the_melee_weapons_only_a_dagger_carries_ambush_and_for_who_can_set_it_up() {
        for kind in WeaponKind::ALL {
            let item = ItemKind::Weapon {
                kind,
                min_damage: 1,
                max_damage: 2,
            };
            let shoots = kind.attack() != AttackKind::Melee;
            let carries = shoots || kind == WeaponKind::Dagger;
            assert_eq!(Enchant::Ambush.fits(&item), carries, "{kind:?}");
        }
        // A Rogue has Shadowstep; those who shoot, or may, their distance.
        for class in Class::ALL {
            let sets_it_up = !matches!(class, Class::Barbarian | Class::Monk | Class::Swashbuckler);
            assert_eq!(Enchant::Ambush.suits(class), sets_it_up, "{class:?}");
        }
    }

    #[test]
    fn keys_and_names_are_distinct_and_keys_read_back() {
        for (i, a) in Enchant::ALL.into_iter().enumerate() {
            assert_eq!(a.index(), i, "{a:?} is out of place in ALL");
            assert_eq!(Enchant::from_key(a.key()), Some(a));
            assert!(a.key().bytes().all(|b| b.is_ascii_lowercase()), "{a:?}");
            for b in Enchant::ALL.into_iter().skip(i + 1) {
                assert_ne!(a.key(), b.key());
                assert_ne!(a.name(), b.name());
                assert_ne!(a.prefix(), b.prefix());
                assert_ne!(a.suffix(), b.suffix());
            }
        }
        assert_eq!(Enchant::from_key("no such thing"), None);
    }

    #[test]
    fn a_torch_and_a_lantern_carry_no_enchants() {
        let torch = ItemKind::OffHand {
            kind: OffHandKind::Torch,
            armour: 0,
        };
        assert!(pool(&torch).is_empty() && pool(&ItemKind::Lantern).is_empty());
    }

    #[test]
    fn every_piece_of_gear_has_enough_to_choose_from() {
        // A legendary carries three, all different.
        for kind in every_kind() {
            let pool = pool(&kind);
            assert!(pool.len() >= count(Rarity::Legendary), "{kind:?}: {pool:?}");
            // And each class finds something in it that suits.
            for class in Class::ALL {
                assert!(
                    pool.iter().any(|e| e.suits(class)),
                    "{kind:?} for {class:?}"
                );
            }
        }
        for kind in [
            ItemKind::Trophy,
            ItemKind::Consumable(crate::items::Consumable::SightElixir),
            ItemKind::Consumable(crate::items::Consumable::Waystone),
            ItemKind::Consumable(crate::items::Consumable::SmokeBomb),
            ItemKind::Consumable(crate::items::Consumable::VenomVial),
        ] {
            assert!(pool(&kind).is_empty());
        }
    }

    #[test]
    fn the_kinds_that_grow_with_depth_sit_on_one_slot() {
        // So they need no cap, which could not keep pace with depth.
        for e in Enchant::ALL.into_iter().filter(|e| e.grows_with_depth()) {
            assert_eq!(e.cap(), u32::MAX);
            let slots: std::collections::BTreeSet<Slot> = every_kind()
                .into_iter()
                .filter(|k| e.fits(k))
                .map(|kind| item(1, kind, &[]).slots()[0])
                .collect();
            assert_eq!(slots.len(), 1, "{e:?} sits on {slots:?}");
        }
    }

    #[test]
    fn rarer_pieces_roll_stronger_and_depth_grows_only_points_of_damage() {
        assert_eq!(
            Rarity::ALL.map(count),
            [0, 0, 1, 2, 3],
            "how many a rarity carries"
        );
        for e in Enchant::ALL {
            let (lo, hi) = e.range();
            assert!(0 < lo && lo < hi && hi <= e.cap(), "{e:?}");
            assert_eq!(e.power(Rarity::Rare, 1, 0.0), lo);
            assert_eq!(e.power(Rarity::Legendary, 1, 1.0), hi);
            for t in [0.0, 0.3, 1.0] {
                let rare = e.power(Rarity::Rare, 1, t);
                let epic = e.power(Rarity::Epic, 1, t);
                let legendary = e.power(Rarity::Legendary, 1, t);
                assert!(rare <= epic && epic <= legendary, "{e:?} at {t}");
                assert!((lo..=hi).contains(&rare) && (lo..=hi).contains(&legendary));
            }
            let deep = e.power(Rarity::Epic, 11, 0.5);
            let shallow = e.power(Rarity::Epic, 1, 0.5);
            if e.grows_with_depth() {
                // Twice as much eleven floors down, give or take the rounding.
                assert!(
                    deep.abs_diff(shallow * 2) <= 1,
                    "{e:?}: {shallow} to {deep}"
                );
            } else {
                assert_eq!(deep, shallow, "{e:?}");
            }
            assert_eq!(e.power(Rarity::Rare, 1, f32::NAN), lo);
            assert!(
                e.describe(lo).is_ascii() && e.describe(hi).len() <= 40,
                "{e:?}"
            );
        }
    }

    #[test]
    fn worn_enchants_add_up_to_their_cap_and_the_pack_counts_for_nothing() {
        let sword = |id, power| {
            item(
                id,
                ItemKind::Weapon {
                    kind: WeaponKind::Sword,
                    min_damage: 3,
                    max_damage: 5,
                },
                &[(Enchant::Leeching, power), (Enchant::Cruel, 20)],
            )
        };
        let ring = |id| item(id, ItemKind::Ring, &[(Enchant::Gilded, 20)]);

        let mut c = Character::new("Test", Class::Barbarian);
        assert_eq!(worn(&c.inventory), Worn::NONE);
        assert_eq!(Gear::of(&c), Gear::NONE);

        // In the pack: nothing.
        let at = c.inventory.add(sword(1, 8)).unwrap();
        assert!(worn(&c.inventory).is_empty());
        c.inventory.equip(at).unwrap();
        let w = worn(&c.inventory);
        assert_eq!(w.power(Enchant::Leeching), 8);
        assert_eq!(w.share(Enchant::Cruel), 0.2);
        assert_eq!(w.iter().count(), 2);

        // Three rings' worth of Gilded, two worn, is held to the cap.
        for id in 2..5 {
            let at = c.inventory.add(ring(id)).unwrap();
            if id < 4 {
                c.inventory.equip(at).unwrap();
            }
        }
        assert_eq!(worn(&c.inventory).power(Enchant::Gilded), 40);
        let many = [ring(5), ring(6), ring(7)];
        assert_eq!(
            Worn::of(&many).power(Enchant::Gilded),
            Enchant::Gilded.cap()
        );

        let gear = Gear::of(&c);
        assert_eq!((gear.leech, gear.cruel), (0.08, 0.2));
        assert_eq!(gear.runed, 0.0);
    }

    #[test]
    fn runed_counts_wisdom_and_ironhand_only_bare_hands() {
        let mut c = Character::new("Test", Class::Barbarian);
        let bow = item(
            1,
            ItemKind::Weapon {
                kind: WeaponKind::Bow,
                min_damage: 3,
                max_damage: 5,
            },
            &[(Enchant::Runed, 4)],
        );
        let gloves = item(
            2,
            ItemKind::Armour {
                slot: Slot::Hands,
                armour: 2,
            },
            &[(Enchant::Ironhand, 5)],
        );
        let at = c.inventory.add(gloves).unwrap();
        c.inventory.equip(at).unwrap();
        assert_eq!(ironhand(&c), 5);

        let at = c.inventory.add(bow).unwrap();
        c.inventory.equip(at).unwrap();
        assert_eq!(ironhand(&c), 0, "a hand that holds a weapon is not bare");

        c.base.set(crate::items::Attribute::Wisdom, 10);
        assert_eq!(Gear::of(&c).runed, 4.0);
        c.base.set(crate::items::Attribute::Wisdom, 20);
        assert!((Gear::of(&c).runed - 4.8).abs() < 1e-4);
    }
}
