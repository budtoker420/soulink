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
        Slot,
    },
};

/// Hits in a row that Flurry counts, at most.
pub const FLURRY_MAX: u8 = 5;
/// Seconds after a hit before Flurry's count lapses.
pub const FLURRY_WINDOW: f32 = 2.5;
/// Seconds after a parry in which Riposte's next blow must land.
pub const RIPOSTE_WINDOW: f32 = 2.0;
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
    // What answers a blow: armour.
    /// An attacker whose blow lands or is blocked takes a share of it.
    Thorns,
    /// After a parry, the next blow hits harder.
    Riposte,
    /// A blow dodged through gives back stamina.
    Slipstream,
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

impl Enchant {
    pub const ALL: [Enchant; 21] = [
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
        Enchant::Thorns,
        Enchant::Riposte,
        Enchant::Slipstream,
        Enchant::Reaver,
        Enchant::Ironhand,
        Enchant::Muffled,
        Enchant::Mending,
        Enchant::Vigil,
        Enchant::Gilded,
        Enchant::Scholar,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    /// As the tooltip and the sheet name it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Leeching => "Leeching",
            Self::Runed => "Runed",
            Self::Sundering => "Sundering",
            Self::Cruel => "Cruel",
            Self::Flurry => "Flurry",
            Self::Ambush => "Ambush",
            Self::GiantSlayer => "Giant-slayer",
            Self::Steady => "Steady",
            Self::Berserk => "Berserk",
            Self::Plunder => "Plunder",
            Self::Siphoning => "Siphoning",
            Self::Thorns => "Thorns",
            Self::Riposte => "Riposte",
            Self::Slipstream => "Slipstream",
            Self::Reaver => "Reaver",
            Self::Ironhand => "Ironhand",
            Self::Muffled => "Muffled",
            Self::Mending => "Mending",
            Self::Vigil => "Vigil",
            Self::Gilded => "Gilded",
            Self::Scholar => "Scholar",
        }
    }

    /// What a save calls it: lower case ASCII, never changed once shipped.
    pub fn key(self) -> &'static str {
        match self {
            Self::Leeching => "leeching",
            Self::Runed => "runed",
            Self::Sundering => "sundering",
            Self::Cruel => "cruel",
            Self::Flurry => "flurry",
            Self::Ambush => "ambush",
            Self::GiantSlayer => "giantslayer",
            Self::Steady => "steady",
            Self::Berserk => "berserk",
            Self::Plunder => "plunder",
            Self::Siphoning => "siphoning",
            Self::Thorns => "thorns",
            Self::Riposte => "riposte",
            Self::Slipstream => "slipstream",
            Self::Reaver => "reaver",
            Self::Ironhand => "ironhand",
            Self::Muffled => "muffled",
            Self::Mending => "mending",
            Self::Vigil => "vigil",
            Self::Gilded => "gilded",
            Self::Scholar => "scholar",
        }
    }

    pub fn from_key(key: &str) -> Option<Enchant> {
        Self::ALL.into_iter().find(|e| e.key() == key)
    }

    /// The word it puts before an item's name: "Leeching Greataxe".
    pub fn prefix(self) -> &'static str {
        match self {
            Self::Leeching => "Leeching",
            Self::Runed => "Runed",
            Self::Sundering => "Sundering",
            Self::Cruel => "Cruel",
            Self::Flurry => "Flurrying",
            Self::Ambush => "Lurking",
            Self::GiantSlayer => "Giant-slaying",
            Self::Steady => "Steady",
            Self::Berserk => "Berserk",
            Self::Plunder => "Plundering",
            Self::Siphoning => "Siphoning",
            Self::Thorns => "Barbed",
            Self::Riposte => "Vengeful",
            Self::Slipstream => "Slipping",
            Self::Reaver => "Reaving",
            Self::Ironhand => "Iron",
            Self::Muffled => "Muffled",
            Self::Mending => "Mending",
            Self::Vigil => "Watchful",
            Self::Gilded => "Gilded",
            Self::Scholar => "Learned",
        }
    }

    /// What it puts after an item's name: "Helm of Thorns".
    pub fn suffix(self) -> &'static str {
        match self {
            Self::Leeching => "of the Leech",
            Self::Runed => "of Runes",
            Self::Sundering => "of Sundering",
            Self::Cruel => "of Cruelty",
            Self::Flurry => "of the Flurry",
            Self::Ambush => "of Ambush",
            Self::GiantSlayer => "of Giant-slaying",
            Self::Steady => "of the Steady",
            Self::Berserk => "of the Berserk",
            Self::Plunder => "of Plunder",
            Self::Siphoning => "of Siphoning",
            Self::Thorns => "of Thorns",
            Self::Riposte => "of Riposte",
            Self::Slipstream => "of the Slip",
            Self::Reaver => "of the Reaver",
            Self::Ironhand => "of the Iron Hand",
            Self::Muffled => "of Hush",
            Self::Mending => "of Mending",
            Self::Vigil => "of the Vigil",
            Self::Gilded => "of Gilt",
            Self::Scholar => "of the Scholar",
        }
    }

    pub fn unit(self) -> Unit {
        match self {
            Self::Runed | Self::Siphoning | Self::Slipstream | Self::Reaver | Self::Ironhand => {
                Unit::Points
            }
            _ => Unit::Percent,
        }
    }

    /// The least and the most power one piece can carry on the first floor.
    pub fn range(self) -> (u32, u32) {
        match self {
            Self::Leeching => (3, 8),
            Self::Runed => (1, 3),
            Self::Sundering => (20, 40),
            Self::Cruel => (15, 30),
            Self::Flurry => (3, 5),
            Self::Ambush => (40, 70),
            Self::GiantSlayer => (8, 15),
            Self::Steady => (15, 25),
            Self::Berserk => (15, 30),
            Self::Plunder => (25, 50),
            Self::Siphoning => (2, 5),
            Self::Thorns => (40, 80),
            Self::Riposte => (30, 60),
            Self::Slipstream => (10, 20),
            Self::Reaver => (8, 15),
            Self::Ironhand => (3, 6),
            Self::Muffled => (15, 30),
            Self::Mending => (15, 30),
            Self::Vigil => (100, 300),
            Self::Gilded => (10, 25),
            Self::Scholar => (5, 15),
        }
    }

    /// Whether its power grows with the floor an item is made for. Points
    /// of damage must keep pace with what they are dealt to; a share keeps
    /// pace by itself, and stamina and mana do not grow with depth.
    pub fn grows_with_depth(self) -> bool {
        matches!(self, Self::Runed | Self::Ironhand)
    }

    /// The most power that counts, however many worn pieces carry it. The
    /// kinds that grow with depth sit on one slot only and have none.
    pub fn cap(self) -> u32 {
        match self {
            Self::Leeching => 15,
            Self::Runed | Self::Ironhand => u32::MAX,
            Self::Sundering => 60,
            Self::Cruel => 50,
            Self::Flurry => 6,
            Self::Ambush => 100,
            Self::GiantSlayer => 25,
            Self::Steady => 35,
            Self::Berserk => 40,
            Self::Plunder => 75,
            Self::Siphoning => 10,
            Self::Thorns => 150,
            Self::Riposte => 100,
            // Never the whole of a dodge's cost back.
            Self::Slipstream => 20,
            Self::Reaver => 30,
            Self::Muffled => 50,
            Self::Mending => 50,
            Self::Vigil => 400,
            Self::Gilded => 50,
            Self::Scholar => 30,
        }
    }

    /// The power a piece of `rarity` made for `depth` carries, for a roll
    /// `t` from 0 to 1. A rare piece rolls in the lower part of the range, a
    /// legendary in the upper.
    pub fn power(self, rarity: Rarity, depth: u32, t: f32) -> u32 {
        let (lo, hi) = self.range();
        let band = match rarity {
            Rarity::Common | Rarity::Uncommon | Rarity::Rare => (0.0, 0.6),
            Rarity::Epic => (0.2, 0.8),
            Rarity::Legendary => (0.4, 1.0),
        };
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
            ItemKind::Weapon { kind, .. } => match kind.attack() {
                // No Ambush: an enemy sees all round it from further off
                // than any swing reaches, so only a shot finds one unaware.
                AttackKind::Melee => among(&[
                    Leeching,
                    Runed,
                    Sundering,
                    Cruel,
                    Flurry,
                    GiantSlayer,
                    Berserk,
                    Plunder,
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
                ]),
            },
            ItemKind::OffHand { kind, .. } => match kind {
                OffHandKind::Shield => among(&[Thorns, Riposte, Reaver]),
                OffHandKind::Focus => among(&[Siphoning, Vigil, Mending, Scholar]),
                // A plain tool.
                OffHandKind::Torch => false,
            },
            ItemKind::Back { kind, .. } => match kind {
                BackKind::Cloak => among(&[Slipstream, Muffled, Vigil]),
                BackKind::Quiver => among(&[Steady, Ambush, GiantSlayer, Slipstream]),
            },
            ItemKind::Armour { slot, .. } => match slot {
                Slot::Head => among(&[Scholar, Vigil, Reaver]),
                Slot::Shoulders => among(&[Thorns, Riposte, Reaver]),
                Slot::Chest => among(&[Thorns, Riposte, Reaver, Vigil]),
                Slot::Hands => among(&[Ironhand, Riposte, Thorns, Reaver]),
                Slot::Waist => among(&[Mending, Reaver, Slipstream]),
                Slot::Legs => among(&[Slipstream, Muffled, Reaver]),
                Slot::Feet => among(&[Slipstream, Muffled, Reaver]),
                _ => false,
            },
            ItemKind::Amulet | ItemKind::Ring | ItemKind::Trinket => {
                among(&[Mending, Vigil, Gilded, Scholar, Reaver, Siphoning])
            }
            // A trophy's own enchant is for later; a lantern is a plain
            // tool; consumables carry none.
            ItemKind::Trophy | ItemKind::Lantern | ItemKind::Consumable(_) => false,
        }
    }

    /// Whether `class` gets anything from it as the class is played: a bow
    /// cannot parry, and only a Mage spends mana. The loot roll leans on
    /// this; nothing forbids wearing the rest.
    pub fn suits(self, class: Class) -> bool {
        use Enchant::*;
        match class {
            Class::Barbarian => !matches!(self, Siphoning | Steady | Ambush),
            Class::Ranger => !matches!(self, Riposte | Plunder | Berserk | Ironhand | Siphoning),
            Class::Mage => !matches!(self, Riposte | Plunder | Berserk | Ironhand | Runed),
        }
    }

    /// One line on what `power` of it does, ASCII, for a tooltip or the
    /// sheet.
    pub fn describe(self, power: u32) -> String {
        let p = power;
        match self {
            Self::Leeching => format!("Heals for {p}% of damage dealt"),
            Self::Runed => format!("+{p} magic damage a hit, by Wisdom"),
            Self::Sundering => format!("Blows break footing {p}% harder"),
            Self::Cruel => format!("{p}% more damage to the staggered"),
            Self::Flurry => format!("Each hit in a row: {p}% faster, to {FLURRY_MAX}"),
            Self::Ambush => format!("{p}% more damage to the unaware"),
            Self::GiantSlayer => format!("{p}% more damage to elites and bosses"),
            Self::Steady => format!("Up to {p}% more damage standing still"),
            Self::Berserk => format!("Up to {p}% more damage as health falls"),
            Self::Plunder => format!("Finisher and heavy kills pay {p}% more"),
            Self::Siphoning => format!("A kill gives back {p} mana"),
            Self::Thorns => format!("Attackers take {p}% of their blow"),
            Self::Riposte => format!("After a parry, next blow {p}% harder"),
            Self::Slipstream => format!("A blow dodged gives back {p} stamina"),
            Self::Reaver => format!("A kill gives back {p} stamina"),
            Self::Ironhand => format!("Bare hands: +{p} damage, firmer guard"),
            Self::Muffled => format!("Enemies notice you from {p}% nearer"),
            Self::Mending => format!("Potions restore {p}% more"),
            Self::Vigil => format!("Health returns {p}% faster unnoticed"),
            Self::Gilded => format!("{p}% more coin found"),
            Self::Scholar => format!("{p}% more experience"),
        }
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
    match rarity {
        Rarity::Common | Rarity::Uncommon => 0,
        Rarity::Rare => 1,
        Rarity::Epic => 2,
        Rarity::Legendary => 3,
    }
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
    /// Runed: damage added to each direct hit, Wisdom already counted.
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
    /// Thorns: the share of its blow an attacker takes.
    pub thorns: f32,
    /// Riposte: the share of damage added to the blow after a parry.
    pub riposte: f32,
    /// Slipstream: stamina a blow dodged through gives back.
    pub slipstream: f32,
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
        thorns: 0.0,
        riposte: 0.0,
        slipstream: 0.0,
        reaver: 0.0,
        muffle: 0.0,
        vigil: 0.0,
    };

    /// What `character` wears, as the fight sees it. Runed's points are
    /// scaled by spell power, as a staff's damage is (Wisdom, then perks,
    /// the passive and the trait).
    pub fn of(character: &Character) -> Gear {
        let worn = worn(&character.inventory);
        if worn.is_empty() {
            return Gear::NONE;
        }
        let spell_power = Derived::of(&character.attributes()).spell_power
            * crate::traits::boons(character).spell_power;
        Gear {
            leech: worn.share(Enchant::Leeching),
            runed: worn.power(Enchant::Runed) as f32 * spell_power,
            sunder: worn.share(Enchant::Sundering),
            cruel: worn.share(Enchant::Cruel),
            flurry: worn.share(Enchant::Flurry),
            ambush: worn.share(Enchant::Ambush),
            giant: worn.share(Enchant::GiantSlayer),
            steady: worn.share(Enchant::Steady),
            berserk: worn.share(Enchant::Berserk),
            plunder: worn.share(Enchant::Plunder),
            siphon: worn.power(Enchant::Siphoning) as f32,
            thorns: worn.share(Enchant::Thorns),
            riposte: worn.share(Enchant::Riposte),
            slipstream: worn.power(Enchant::Slipstream) as f32,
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
    use crate::items::{Attributes, ItemId, WeaponKind};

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
        }
    }

    fn every_kind() -> Vec<ItemKind> {
        let mut kinds = vec![ItemKind::Amulet, ItemKind::Ring, ItemKind::Trinket];
        for kind in crate::loot::WEAPONS {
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
        // Every enchant has somewhere to sit and someone it suits.
        for e in Enchant::ALL {
            assert!(every_kind().iter().any(|k| e.fits(k)), "{e:?} fits nothing");
            assert!(Class::ALL.into_iter().any(|c| e.suits(c)), "{e:?}");
        }
        for kind in [
            ItemKind::Trophy,
            ItemKind::Consumable(crate::items::Consumable::SightElixir),
            ItemKind::Consumable(crate::items::Consumable::Waystone),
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
