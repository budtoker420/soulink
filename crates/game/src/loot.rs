//! What drops: the items an enemy leaves behind or a chest holds, and the
//! kit a character starts a run with. Pure logic, no graphics.
//!
//! Every roll takes its randomness from the [`Rng`] it is given and its ids
//! from the run's [`ItemIds`], so the same seed gives the same loot.

use crate::{
    combat::EnemyKind,
    items::{self, Attributes, Character, Class, Consumable, Item, ItemIds, ItemKind, Rarity},
    rng::Rng,
};

/// Where loot comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Source {
    /// A slain enemy.
    Enemy { kind: EnemyKind, elite: bool },
    /// A chest. `secret` chests stand in secret rooms and pay out best.
    Chest { secret: bool },
}

/// Rolls what `source` yields on a floor at `depth` (1 is the first floor),
/// for a character of `class`.
///
/// What callers may rely on:
/// - a chest, a sub-boss and a boss always yield at least one item;
/// - an ordinary enemy often yields nothing;
/// - never more than [`MAX_DROP`] items;
/// - every item has a fresh id from `ids` and `item_level == depth`.
pub fn roll(
    source: Source,
    depth: u32,
    class: Class,
    rng: &mut Rng,
    ids: &mut ItemIds,
) -> Vec<Item> {
    // A stand-in until the generator is written: a potion from whatever
    // always pays out, nothing from the rest.
    let _ = (class, rng);
    let pays = match source {
        Source::Chest { .. } => true,
        Source::Enemy { kind, .. } => kind.is_boss_tier(),
    };
    if !pays {
        return Vec::new();
    }
    vec![Item {
        id: ids.next(),
        name: "Health Potion".to_string(),
        rarity: Rarity::Common,
        kind: ItemKind::Consumable(Consumable::HealthPotion(40)),
        bonuses: Attributes::ZERO,
        item_level: depth.max(1),
    }]
}

/// The most items one [`roll`] gives.
pub const MAX_DROP: usize = 6;

/// A new level 1 character of `class` with the kit a run starts with.
/// Deterministic for a seed; its items take their ids from `ids`.
pub fn starting_character(class: Class, seed: u64, ids: &mut ItemIds) -> Character {
    // A stand-in until the generator is written: the old sample character,
    // with the run's ids moved past the ones it used.
    let character = items::sample_character(class, seed);
    let top = character
        .inventory
        .items()
        .map(|(_, item)| item.id.0)
        .max()
        .unwrap_or(0);
    while ids.next().0 < top {}
    character
}
