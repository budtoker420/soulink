//! Modifiers on gear (spec 4.5, docs/DESIGN.md): pure game logic.
//!
//! An attribute bonus says who a character is, an enchant what they do. A
//! modifier says what they are good at: one narrow number that always
//! counts, such as a share more ranged damage. A piece carries as many as its
//! rarity gives ([`crate::items::RarityDef::modifiers`]), each in place of
//! an attribute bonus it would have rolled.
//!
//! The same modifier on several worn pieces adds up, to a cap of its own
//! ([`Modifier::cap`]), and the total then counts as one [`Effect`] among
//! the [`crate::training::Boons`] ([`crate::traits::boons`]), as a perk's
//! does. So what already reads a boon reads a modifier. Magic on hit is the
//! one that adds to an enchant's number instead ([`magic_on_hit`]).

use crate::{
    enchants::Unit,
    items::{AttackKind, BackKind, Class, Inventory, ItemKind, OffHandKind, Rarity, Slot},
    poison,
    training::Effect,
};

/// Powers that grow with depth grow by this much per floor, as a weapon's
/// damage does.
const DEPTH_SCALING: f32 = 0.10;

/// What a modifier makes better. A save names one by its
/// [`ModifierDef::key`], so the order here is free to change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Modifier {
    MeleeDamage,
    RangedDamage,
    SpellPower,
    /// Melee weapons, bare hands and bows.
    AttackSpeed,
    CastSpeed,
    /// Runed's points, from another source.
    MagicOnHit,
    /// Written into the item's own bonuses as it is made, so an item never
    /// lists it ([`crate::items::Item::bonuses`]).
    AllAttributes,
    MaxHealth,
    MaxMana,
    StaminaRegen,
    Movement,
    Cooldown,
    /// The blows of the raised and of a deckhand.
    Companions,
    Poison,
}

/// Everything that is one modifier's own but where it sits
/// ([`Modifier::fits`]) and whose it is ([`Modifier::suits`]).
#[derive(Debug, Clone, Copy)]
pub struct ModifierDef {
    /// As the sheet names it.
    pub name: &'static str,
    /// What a save calls it: lower case ASCII, no enchant's key, never
    /// changed once shipped.
    pub key: &'static str,
    /// What its power counts.
    pub unit: Unit,
    /// The least and the most power one piece can carry on the first floor.
    pub range: (u32, u32),
    /// The most power that counts, however many worn pieces carry it.
    pub cap: u32,
    /// Whether its power grows with the floor an item is made for: points
    /// must, a share keeps pace by itself, and all attributes, being six
    /// bonuses at once, would run away with it.
    pub grows_with_depth: bool,
    /// One line on what a power of it does, ASCII.
    pub describe: fn(u32) -> String,
}

impl Modifier {
    pub const ALL: [Modifier; 14] = [
        Modifier::MeleeDamage,
        Modifier::RangedDamage,
        Modifier::SpellPower,
        Modifier::AttackSpeed,
        Modifier::CastSpeed,
        Modifier::MagicOnHit,
        Modifier::AllAttributes,
        Modifier::MaxHealth,
        Modifier::MaxMana,
        Modifier::StaminaRegen,
        Modifier::Movement,
        Modifier::Cooldown,
        Modifier::Companions,
        Modifier::Poison,
    ];

    pub const fn def(self) -> &'static ModifierDef {
        match self {
            Self::MeleeDamage => &ModifierDef {
                name: "Melee damage",
                key: "melee-damage",
                unit: Unit::Percent,
                range: (3, 6),
                cap: 35,
                grows_with_depth: false,
                describe: |p| format!("+{p}% melee damage"),
            },
            Self::RangedDamage => &ModifierDef {
                name: "Ranged damage",
                key: "ranged-damage",
                unit: Unit::Percent,
                range: (3, 6),
                cap: 35,
                grows_with_depth: false,
                describe: |p| format!("+{p}% ranged damage"),
            },
            Self::SpellPower => &ModifierDef {
                name: "Spell power",
                key: "spell-power",
                unit: Unit::Percent,
                range: (3, 6),
                cap: 35,
                grows_with_depth: false,
                describe: |p| format!("+{p}% spell power"),
            },
            Self::AttackSpeed => &ModifierDef {
                name: "Attack speed",
                key: "attack-speed",
                unit: Unit::Percent,
                range: (2, 4),
                cap: 10,
                grows_with_depth: false,
                describe: |p| format!("+{p}% attack speed"),
            },
            Self::CastSpeed => &ModifierDef {
                name: "Casting speed",
                key: "cast-speed",
                unit: Unit::Percent,
                range: (2, 4),
                cap: 10,
                grows_with_depth: false,
                describe: |p| format!("+{p}% casting speed"),
            },
            Self::MagicOnHit => &ModifierDef {
                name: "Magic on hit",
                key: "magic-on-hit",
                unit: Unit::Points,
                range: (1, 2),
                cap: u32::MAX,
                grows_with_depth: true,
                describe: |p| format!("+{p} magic damage a hit, by Wisdom"),
            },
            Self::AllAttributes => &ModifierDef {
                name: "All attributes",
                key: "all-attributes",
                unit: Unit::Points,
                range: (1, 3),
                cap: u32::MAX,
                grows_with_depth: false,
                describe: |p| format!("+{p} to all attributes"),
            },
            Self::MaxHealth => &ModifierDef {
                name: "Maximum health",
                key: "max-health",
                unit: Unit::Points,
                range: (10, 25),
                cap: u32::MAX,
                grows_with_depth: true,
                describe: |p| format!("+{p} maximum health"),
            },
            Self::MaxMana => &ModifierDef {
                name: "Maximum mana",
                key: "max-mana",
                unit: Unit::Percent,
                range: (4, 8),
                cap: 30,
                grows_with_depth: false,
                describe: |p| format!("+{p}% maximum mana"),
            },
            Self::StaminaRegen => &ModifierDef {
                name: "Stamina recovery",
                key: "stamina-regen",
                unit: Unit::Percent,
                range: (4, 8),
                cap: 30,
                grows_with_depth: false,
                describe: |p| format!("+{p}% stamina recovery"),
            },
            Self::Movement => &ModifierDef {
                name: "Movement speed",
                key: "movement",
                unit: Unit::Percent,
                range: (1, 3),
                cap: 8,
                grows_with_depth: false,
                describe: |p| format!("+{p}% movement speed"),
            },
            Self::Cooldown => &ModifierDef {
                name: "Skill cooldown",
                key: "cooldown",
                unit: Unit::Percent,
                range: (2, 4),
                cap: 15,
                grows_with_depth: false,
                describe: |p| format!("Skills ready {p}% sooner"),
            },
            Self::Companions => &ModifierDef {
                name: "Companion damage",
                key: "companions",
                unit: Unit::Percent,
                range: (5, 10),
                cap: 30,
                grows_with_depth: false,
                describe: |p| format!("Companions deal {p}% more damage"),
            },
            Self::Poison => &ModifierDef {
                name: "Poison damage",
                key: "poison",
                unit: Unit::Percent,
                range: (5, 10),
                cap: 30,
                grows_with_depth: false,
                describe: |p| format!("+{p}% poison damage"),
            },
        }
    }

    /// The modifier a save writes as `key`: none for the one an item never
    /// lists.
    pub fn from_key(key: &str) -> Option<Modifier> {
        Self::ALL
            .into_iter()
            .find(|m| m.def().key == key && *m != Self::AllAttributes)
    }

    /// The power a piece of `rarity` made for `depth` carries, for a roll
    /// `t` from 0 to 1: in the part of the range an enchant's rolls in.
    pub fn power(self, rarity: Rarity, depth: u32, t: f32) -> u32 {
        let def = self.def();
        let (lo, hi) = (def.range.0 as f32, def.range.1 as f32);
        let band = rarity.def().enchant_band;
        let mut power = lo + (hi - lo) * (band.0 + (band.1 - band.0) * t.clamp(0.0, 1.0));
        if def.grows_with_depth {
            power *= 1.0 + DEPTH_SCALING * depth.saturating_sub(1) as f32;
        }
        (power.round() as u32).max(1)
    }

    /// Whether an item of `kind` may carry it.
    pub fn fits(self, kind: &ItemKind) -> bool {
        use Modifier::*;
        let among = |set: &[Modifier]| set.contains(&self);
        match *kind {
            ItemKind::Weapon { kind, .. } => match kind.attack() {
                AttackKind::Melee => {
                    among(&[MeleeDamage, AttackSpeed, MagicOnHit, StaminaRegen, Cooldown])
                        || self == Poison && poison::light(kind)
                }
                // No magic on hit: a Volley would land it three times.
                AttackKind::Ranged => among(&[RangedDamage, AttackSpeed, StaminaRegen, Cooldown]),
                AttackKind::Magic => among(&[SpellPower, CastSpeed, MaxMana, Cooldown]),
            },
            ItemKind::OffHand { kind, .. } => match kind {
                OffHandKind::Shield => among(&[MaxHealth, StaminaRegen]),
                OffHandKind::Focus => among(&[SpellPower, CastSpeed, MaxMana, Companions]),
                OffHandKind::Torch => false,
            },
            ItemKind::Back { kind, .. } => match kind {
                BackKind::Cloak => among(&[MaxMana, Movement]),
                BackKind::Quiver => among(&[RangedDamage, StaminaRegen]),
            },
            ItemKind::Armour { slot, .. } => match slot {
                Slot::Head => among(&[SpellPower, MaxMana, Cooldown]),
                Slot::Shoulders => among(&[MeleeDamage, MaxHealth, Cooldown, Companions]),
                Slot::Chest | Slot::Waist | Slot::Legs => among(&[MaxHealth, StaminaRegen]),
                Slot::Hands => among(&[AttackSpeed, CastSpeed, Poison]),
                Slot::Feet => among(&[StaminaRegen, Movement]),
                _ => false,
            },
            ItemKind::Amulet | ItemKind::Ring | ItemKind::Trinket => {
                among(&[
                    MeleeDamage,
                    RangedDamage,
                    SpellPower,
                    AllAttributes,
                    MaxHealth,
                    MaxMana,
                    StaminaRegen,
                    Movement,
                    Companions,
                    Poison,
                ]) || self == Cooldown && *kind != ItemKind::Ring
            }
            ItemKind::Trophy
            | ItemKind::Lantern
            | ItemKind::Consumable(_)
            | ItemKind::Valuable(_) => false,
        }
    }

    /// Whether anyone of `class`, with or without `companions` to fight
    /// beside them, could ever use it. One nobody could is never rolled.
    pub fn works_for(self, class: Class, companions: bool) -> bool {
        match self {
            Self::Companions => companions,
            Self::Poison => class == Class::Rogue,
            _ => true,
        }
    }

    /// Whether `class` gets anything from it as the class is played, which
    /// the loot roll leans to.
    pub fn suits(self, class: Class) -> bool {
        let fights_by = |attack| class.def().weapon.attack() == attack;
        match self {
            Self::MeleeDamage | Self::MagicOnHit => fights_by(AttackKind::Melee),
            Self::RangedDamage => fights_by(AttackKind::Ranged),
            Self::AttackSpeed => !fights_by(AttackKind::Magic),
            Self::CastSpeed => fights_by(AttackKind::Magic),
            // A Rogue's poison is as strong as their magic is.
            Self::SpellPower => fights_by(AttackKind::Magic) || class == Class::Rogue,
            Self::MaxMana => class.def().spends_mana,
            Self::AllAttributes
            | Self::MaxHealth
            | Self::StaminaRegen
            | Self::Movement
            | Self::Cooldown
            | Self::Companions
            | Self::Poison => true,
        }
    }

    /// What `power` of it does among the boons. None for the two that work
    /// elsewhere: magic on hit ([`magic_on_hit`]) and all attributes.
    pub fn effect(self, power: u32) -> Option<Effect> {
        let share = power as f32 / 100.0;
        Some(match self {
            Self::MeleeDamage => Effect::MeleeDamage(share),
            Self::RangedDamage => Effect::RangedDamage(share),
            Self::SpellPower => Effect::SpellPower(share),
            Self::AttackSpeed => Effect::AttackSpeed(share),
            Self::CastSpeed => Effect::CastSpeed(share),
            Self::MaxHealth => Effect::Health(power as f32),
            Self::MaxMana => Effect::MaxMana(share),
            Self::StaminaRegen => Effect::StaminaRegen(share),
            Self::Movement => Effect::Movement(share),
            Self::Cooldown => Effect::Cooldown(share),
            Self::Companions => Effect::Companions(share),
            Self::Poison => Effect::Poison(share),
            Self::MagicOnHit | Self::AllAttributes => return None,
        })
    }

    /// One line on what `power` of it does.
    pub fn describe(self, power: u32) -> String {
        (self.def().describe)(power)
    }
}

/// One modifier on one item, or its total over everything worn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Modification {
    pub kind: Modifier,
    pub power: u32,
}

/// Each modifier `inventory` has equipped, once, with its total power held
/// to its cap, in [`Modifier::ALL`]'s order.
pub fn worn(inventory: &Inventory) -> Vec<Modification> {
    let mut totals = [0u32; Modifier::ALL.len()];
    for m in inventory.worn().flat_map(|item| &item.modifiers) {
        let total = &mut totals[m.kind as usize];
        *total = total.saturating_add(m.power).min(m.kind.def().cap);
    }
    Modifier::ALL
        .into_iter()
        .zip(totals)
        .filter(|&(_, power)| power > 0)
        .map(|(kind, power)| Modification { kind, power })
        .collect()
}

/// The points of magic damage worn modifiers add to each hit, before spell
/// power: counted with Runed's ([`crate::enchants::Gear::runed`]).
pub fn magic_on_hit(inventory: &Inventory) -> u32 {
    worn(inventory)
        .into_iter()
        .find(|m| m.kind == Modifier::MagicOnHit)
        .map_or(0, |m| m.power)
}

/// For the tests of whatever reads a modifier.
#[cfg(test)]
pub(crate) mod test_support {
    use super::*;
    use crate::items::{Attributes, Character, Item, ItemId, Place};

    /// Puts a ring on `ch` that carries `modifiers`, each with its power,
    /// and nothing else.
    pub fn wear(ch: &mut Character, modifiers: &[(Modifier, u32)]) {
        let ring = Item {
            id: ItemId(9900),
            name: "Test ring".to_string(),
            rarity: Rarity::Uncommon,
            kind: ItemKind::Ring,
            bonuses: Attributes::ZERO,
            item_level: 1,
            enchants: Vec::new(),
            modifiers: modifiers
                .iter()
                .map(|&(kind, power)| Modification { kind, power })
                .collect(),
        };
        let place = Place::Equipped(Slot::RingLeft);
        assert!(ch.inventory.restore(place, ring), "a ring is on already");
    }

    /// The most `kind` can count for, as a share.
    pub fn most(kind: Modifier) -> f32 {
        kind.def().cap as f32 / 100.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{enchants::Enchant, items::Character, weapons::WeaponKind};

    /// One item kind for everywhere a modifier may sit.
    fn places() -> Vec<ItemKind> {
        let weapons = WeaponKind::ALL.into_iter().map(|kind| ItemKind::Weapon {
            kind,
            min_damage: 1,
            max_damage: 2,
        });
        let armour = Slot::ARMOUR
            .into_iter()
            .map(|slot| ItemKind::Armour { slot, armour: 1 });
        let off = [OffHandKind::Shield, OffHandKind::Focus]
            .map(|kind| ItemKind::OffHand { kind, armour: 0 });
        let back = BackKind::ALL.map(|kind| ItemKind::Back { kind, armour: 0 });
        weapons
            .chain(armour)
            .chain(off)
            .chain(back)
            .chain([ItemKind::Amulet, ItemKind::Ring, ItemKind::Trinket])
            .collect()
    }

    #[test]
    fn the_table_is_whole() {
        let mut keys = std::collections::HashSet::new();
        for (i, m) in Modifier::ALL.into_iter().enumerate() {
            let def = m.def();
            assert_eq!(m as usize, i, "{m:?} is out of order");
            assert!(keys.insert(def.key) && Enchant::from_key(def.key).is_none());
            assert!(def.key.bytes().all(|b| b.is_ascii_lowercase() || b == b'-'));
            assert!(0 < def.range.0 && def.range.0 <= def.range.1 && def.range.1 <= def.cap);
            assert!(m.describe(7).contains('7') && m.describe(7).is_ascii());
            assert!(places().iter().any(|k| m.fits(k)), "{m:?} fits nowhere");
            assert!(
                Class::ALL
                    .into_iter()
                    .any(|c| m.suits(c) && m.works_for(c, true))
            );
        }
    }

    #[test]
    fn every_piece_has_two_that_work_for_anyone() {
        for kind in places() {
            for class in Class::ALL {
                let n = Modifier::ALL
                    .into_iter()
                    .filter(|m| m.fits(&kind) && m.works_for(class, false))
                    .count();
                assert!(n >= 2, "{kind:?} for {class:?}: {n}");
            }
        }
    }

    #[test]
    fn worn_modifiers_add_up_to_their_cap_and_reach_the_boons() {
        let mut ch = Character::new("Test", Class::Ranger);
        let before = crate::traits::boons(&ch);
        for (i, power) in [6, 6, 6, 99].into_iter().enumerate() {
            let slot = [Slot::Neck, Slot::RingLeft, Slot::RingRight, Slot::Trinket][i];
            let kind = [
                ItemKind::Amulet,
                ItemKind::Ring,
                ItemKind::Ring,
                ItemKind::Trinket,
            ][i];
            let item = crate::items::Item {
                id: crate::items::ItemId(900 + i as u32),
                name: "Thing".to_string(),
                rarity: Rarity::Uncommon,
                kind,
                bonuses: crate::items::Attributes::ZERO,
                item_level: 1,
                enchants: Vec::new(),
                modifiers: vec![Modification {
                    kind: Modifier::RangedDamage,
                    power,
                }],
            };
            assert!(
                ch.inventory
                    .restore(crate::items::Place::Equipped(slot), item)
            );
            let cap = Modifier::RangedDamage.def().cap;
            let share = [6, 12, 18, 117][i].min(cap) as f32 / 100.0;
            let now = crate::traits::boons(&ch);
            assert!((now.ranged_damage / before.ranged_damage - 1.0 - share).abs() < 1e-4);
        }
    }
}

#[cfg(test)]
mod balance {
    use super::*;
    use crate::{
        derived,
        enchants::Gear,
        items::{Character, ItemIds, Place},
        loot::{Smith, class_backs, class_off_hand},
        rng::Rng,
        weapons::WeaponKind,
    };

    /// `class` in a full random kit of `rarity` made for `depth`.
    pub(super) fn kitted(class: Class, rarity: Rarity, depth: u32, seed: u64) -> Character {
        let mut rng = Rng::new(seed);
        let mut ids = ItemIds::new();
        let mut smith = Smith::new(&mut rng, &mut ids, class, depth);
        let weapon = WeaponKind::starting(class);
        let mut kit = vec![smith.weapon(weapon, rarity)];
        if let Some(kind) = class_off_hand(class).filter(|_| !weapon.two_handed()) {
            kit.push(smith.off_hand(kind, rarity));
        }
        kit.push(smith.back(class_backs(class)[0], rarity));
        for slot in Slot::ARMOUR {
            kit.push(smith.armour(slot, rarity));
        }
        for kind in [
            ItemKind::Amulet,
            ItemKind::Ring,
            ItemKind::Ring,
            ItemKind::Trinket,
        ] {
            kit.push(smith.jewel(kind, rarity));
        }
        let mut ch = Character::new("Test", class);
        for slot in Slot::ALL {
            let _ = ch.inventory.take(Place::Equipped(slot));
        }
        for item in kit {
            let place = ch.inventory.add(item).expect("room");
            ch.inventory.equip(place).expect("worn");
        }
        ch
    }

    /// Damage a second with light blows, magic on hit included, and health.
    pub(super) fn power(ch: &Character) -> (f32, f32) {
        let w = derived::weapon(ch);
        let each = w.damage + Gear::of(ch).runed;
        (each / (w.windup + w.recover), ch.max_health() as f32)
    }

    /// `ch` with the same gear, every modifier on it traded for one that
    /// helps their own attack where the piece can carry one: a kit hunted
    /// for, against the kit that came.
    fn focused(mut ch: Character) -> Character {
        let attack = ch.class.def().weapon.attack();
        let wanted: &[Modifier] = match attack {
            AttackKind::Melee => &[Modifier::MeleeDamage, Modifier::AttackSpeed],
            AttackKind::Ranged => &[Modifier::RangedDamage, Modifier::AttackSpeed],
            AttackKind::Magic => &[Modifier::SpellPower, Modifier::CastSpeed],
        };
        for slot in Slot::ALL {
            let at = Place::Equipped(slot);
            let Ok(mut item) = ch.inventory.take(at) else {
                continue;
            };
            let fits: Vec<Modification> = wanted
                .iter()
                .filter(|m| m.fits(&item.kind))
                .take(item.rarity.def().modifiers)
                .map(|&kind| Modification {
                    kind,
                    power: kind.power(item.rarity, item.item_level, 0.5),
                })
                .collect();
            if !fits.is_empty() {
                item.modifiers = fits;
            }
            assert!(ch.inventory.restore(at, item));
        }
        ch
    }

    #[test]
    fn a_kit_hunted_for_deals_well_more_than_one_that_came() {
        for class in Class::ALL {
            for rarity in [
                Rarity::Uncommon,
                Rarity::Rare,
                Rarity::Epic,
                Rarity::Legendary,
            ] {
                for depth in [1, 10] {
                    let (mut came, mut hunted) = (0.0, 0.0);
                    for seed in 0..60 {
                        let ch = kitted(class, rarity, depth, seed);
                        came += power(&ch).0;
                        hunted += power(&focused(ch)).0;
                    }
                    // Measured: 1.15 to 1.25 times as much, and 1.10 to 1.20
                    // for a legendary kit, where the caps are met.
                    let more = hunted / came;
                    assert!(
                        (1.08..=1.3).contains(&more),
                        "{class:?} {rarity:?} on floor {depth}: {more}"
                    );
                }
            }
        }
    }
}
