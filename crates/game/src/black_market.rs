//! The black market (spec 4.6, the Rogue's Thief). The honest keepers of
//! [Town] will have nothing to do with a Thief; a trader at the dead end of
//! the south lane deals with nobody else. Everything a [`Keeper`] is, this
//! one is too: prices and what they buy are their row in
//! [`crate::shop`]'s table, and the screen is the same. What is their own
//! is here: what they lay out, and that not all of it is identified.
//!
//! **Unidentified goods.** Of the twelve to twenty pieces of gear laid out,
//! four come with no questions answered. Such a piece is shown as [`masked`] makes
//! it: the kind of thing it is and what it was made as (a dagger, a kris),
//! and nothing of its rarity, its numbers or its enchants. Its price is the
//! same for every piece of its base, two and a half times what a common
//! one with no bonus is worth, so the price gives nothing away either. What
//! turns up is worth about that on average (see
//! `an_unidentified_piece_is_worth_its_price_on_average`), where the
//! trader's other goods cost half as much again as they are worth: a
//! gamble, but never a worse deal than the known. Bought, it is known.

use crate::{
    classes::Wearer,
    forms::Form,
    gear::Base,
    item_facts,
    items::{Attributes, BackKind, Item, ItemIds, ItemKind, Rarity, Slot},
    loot::{Smith, class_off_hand},
    rng::Rng,
    shop::{GEAR_RARITY, Keeper, Stock, layer_row, value},
};

/// How many pieces of gear the trader lays out at the least, and how many of
/// them are unidentified.
pub const PIECES: usize = 10;
pub const UNKNOWN: usize = 4;
/// What an unidentified piece costs, against what a common one like it is
/// worth with no bonus: a numerator and a divisor.
pub const UNKNOWN_PRICE: (u64, u64) = (5, 2);
/// An unidentified piece's rarity weights, in [`Rarity::ALL`]'s order, the
/// same on every layer: far better odds than the merchant's stall gives
/// before the first, and a legendary once in a long while.
const UNKNOWN_RARITY: [f32; 5] = [40.0, 32.0, 20.0, 7.0, 1.0];

/// What the honest keepers say to a Thief, each their own.
pub const MERCHANT_REFUSES: &str = "\"Closed. For you, always. Do mind the step.\"";
pub const JEWELLER_REFUSES: &str = "\"I know those hands, dear. Off the glass.\"";

/// The trader's goods, rolled from `rng` and made for `depth`: potions, a
/// torch and a lantern (nobody else will sell a Thief one), smoke bombs and
/// venom vials, two or three of each; then [`PIECES`] pieces of gear for
/// the class, [`UNKNOWN`] of them unidentified: two weapons, an off-hand
/// piece, a cloak, three pieces of armour, a ring, an amulet and a trinket;
/// then two more pieces, all identified, and two more again for each layer
/// down to the fifth. The identified ones are as rare as the merchant's
/// ([`GEAR_RARITY`]).
pub fn laid_out(rng: &mut Rng, depth: u32, who: Wearer, ids: &mut ItemIds) -> Stock {
    let class = who.kin();
    let mut smith = Smith::new(rng, ids, who, depth);
    let mut items = Vec::new();
    for _ in 0..smith.rng.int(3, 5) {
        items.push(smith.health_potion());
    }
    if smith.rng.chance(0.3) {
        items.push(smith.mana_potion());
    }
    if smith.rng.chance(0.5) {
        items.push(smith.sight_elixir());
    }
    for _ in 0..smith.rng.int(2, 3) {
        items.push(smith.smoke_bomb());
    }
    for _ in 0..smith.rng.int(2, 3) {
        items.push(smith.venom_vial());
    }
    items.push(smith.torch());
    items.push(smith.lantern());

    let row = layer_row(depth);
    let mut dark = vec![false; PIECES];
    dark[..UNKNOWN].fill(true);
    smith.rng.shuffle(&mut dark);
    dark.resize(PIECES + 2 + 2 * row, false);
    let weapons = who.weapons();
    let mut slots = Slot::ARMOUR;
    smith.rng.shuffle(&mut slots);
    let mut unknown = Vec::new();
    for (i, dark) in dark.into_iter().enumerate() {
        let weights = if dark {
            UNKNOWN_RARITY
        } else {
            GEAR_RARITY[row]
        };
        let rarity = Rarity::ALL[smith.rng.weighted(&weights)];
        let item = match i {
            0 | 1 => {
                let kind = *smith.rng.pick(&weapons);
                smith.weapon(kind, rarity)
            }
            2 => match class_off_hand(class) {
                Some(kind) => smith.off_hand(kind, rarity),
                None => smith.back(BackKind::Cloak, rarity),
            },
            3 => smith.back(BackKind::Cloak, rarity),
            4..=6 => smith.armour(slots[i - 4], rarity),
            7 => smith.jewel(ItemKind::Ring, rarity),
            8 => smith.jewel(ItemKind::Amulet, rarity),
            9 => smith.jewel(ItemKind::Trinket, rarity),
            // The rest by turns: a weapon, armour for a slot not laid out
            // yet, and a jewel.
            _ => match (i - PIECES) % 3 {
                0 => {
                    let kind = *smith.rng.pick(&weapons);
                    smith.weapon(kind, rarity)
                }
                1 => smith.armour(slots[3 + (i - PIECES) / 3], rarity),
                _ => {
                    let kind =
                        *smith
                            .rng
                            .pick(&[ItemKind::Ring, ItemKind::Amulet, ItemKind::Trinket]);
                    smith.jewel(kind, rarity)
                }
            },
        };
        if dark {
            unknown.push(item.id);
        }
        items.push(item);
    }
    Stock {
        items,
        unknown,
        ..Stock::default()
    }
}

/// `item` as it is shown while nobody has said what it is: named only for
/// what it was made as, common to look at, with no number of its own on it
/// but the floor all the trader's goods were made for.
pub fn masked(item: &Item) -> Item {
    let kind = match item.kind {
        ItemKind::Weapon { kind, .. } => ItemKind::Weapon {
            kind,
            min_damage: 0,
            max_damage: 0,
        },
        ItemKind::OffHand { kind, .. } => ItemKind::OffHand { kind, armour: 0 },
        ItemKind::Back { kind, .. } => ItemKind::Back { kind, armour: 0 },
        ItemKind::Armour { slot, .. } => ItemKind::Armour { slot, armour: 0 },
        plain @ (ItemKind::Amulet
        | ItemKind::Ring
        | ItemKind::Trinket
        | ItemKind::Trophy
        | ItemKind::Lantern
        | ItemKind::Consumable(_)
        | ItemKind::Valuable(_)) => plain,
    };
    let made_as = Form::of_item(item)
        .map(Form::name)
        .or_else(|| Base::of_item(item).map(Base::name))
        .unwrap_or("Trinket");
    Item {
        id: item.id,
        name: format!("Unidentified {made_as}"),
        rarity: Rarity::Common,
        kind,
        bonuses: Attributes::ZERO,
        item_level: item.item_level,
        enchants: Vec::new(),
        modifiers: Vec::new(),
    }
}

/// What the trader asks for `item` unidentified: the same for all of its
/// kind.
pub fn unknown_price(item: &Item) -> u64 {
    let (times, over) = UNKNOWN_PRICE;
    value(&masked(item)).saturating_mul(times) / over
}

/// What an unidentified `item` is, without a word on how good: "Dagger,
/// one-handed".
pub fn sort_of(item: &Item) -> String {
    let line = item_facts::kind_line(&masked(item));
    let rarity = Rarity::Common.name();
    line.strip_prefix(rarity)
        .map_or(line.clone(), |rest| rest.trim_start().to_string())
}

/// What its card says of an unidentified piece, under what it is.
pub const UNKNOWN_NOTE: &str =
    "Unidentified. What it is worth, and what it does, shows once it is yours.";

/// Whether `keeper` will trade with a Thief (`thief`), or with anyone else.
pub fn trades_with(keeper: Keeper, thief: bool) -> bool {
    match keeper {
        Keeper::Merchant | Keeper::Jeweller => !thief,
        Keeper::Smuggler => thief,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        items::{Character, Class, Consumable},
        shop::TradeError,
        traits::Trait,
    };
    use std::collections::HashMap;

    fn goods(seed: u64, layer: u32) -> Stock {
        Keeper::Smuggler.for_visit(seed, layer, Class::Rogue, &mut ItemIds::new())
    }

    #[test]
    fn the_trader_lays_out_what_a_thief_needs_and_some_of_it_unidentified() {
        let mut rarities = [0u32; 5];
        for seed in 0..200 {
            for layer in 1..=5 {
                let stock = goods(seed, layer);
                assert_eq!(stock, goods(seed, layer), "the same visit, the same goods");
                assert_eq!(stock.unknown.len(), UNKNOWN);
                let count = |f: &dyn Fn(&Item) -> bool| stock.items.iter().filter(|i| f(i)).count();
                let of = |c: fn(Consumable) -> bool| {
                    count(&|i| matches!(i.kind, ItemKind::Consumable(what) if c(what)))
                };
                assert!((3..=5).contains(&of(|c| matches!(c, Consumable::HealthPotion(_)))));
                assert!((2..=3).contains(&of(|c| c == Consumable::SmokeBomb)));
                assert!((2..=3).contains(&of(|c| c == Consumable::VenomVial)));
                assert_eq!(count(&|i| i.light().is_some()), 2);
                let gear = stock
                    .items
                    .iter()
                    .filter(|i| !i.is_consumable() && i.light().is_none());
                let row = layer as usize - 1;
                assert_eq!(gear.clone().count(), [12, 14, 16, 18, 20][row]);
                // Unidentified ones are among the first ten only.
                assert!(!gear.clone().skip(PIECES).any(|i| stock.is_unknown(i)));
                // Two weapons, three pieces of armour and three jewels, and
                // then one of each by turns, no slot twice.
                let sorts = [
                    count(&|i| matches!(i.kind, ItemKind::Weapon { .. })),
                    count(&|i| matches!(i.kind, ItemKind::Armour { .. })),
                    count(&|i| {
                        matches!(
                            i.kind,
                            ItemKind::Ring | ItemKind::Amulet | ItemKind::Trinket
                        )
                    }),
                ];
                assert_eq!(
                    sorts,
                    [[3, 4, 3], [4, 4, 4], [4, 5, 5], [5, 6, 5], [6, 6, 6]][row]
                );
                for slot in Slot::ARMOUR {
                    let same =
                        |i: &Item| matches!(i.kind, ItemKind::Armour { slot: s, .. } if s == slot);
                    assert!(count(&same) <= 1);
                }
                for item in gear {
                    if stock.is_unknown(item) {
                        rarities[item.rarity as usize] += 1;
                    }
                    if let ItemKind::Weapon { kind, .. } = item.kind {
                        assert!(crate::poison::light(kind), "{}", item.name);
                    }
                }
                // Nothing but gear is unidentified.
                for id in &stock.unknown {
                    let item = stock.items.iter().find(|i| i.id == *id).unwrap();
                    assert!(!item.is_consumable() && item.light().is_none());
                }
            }
        }
        // The unknown may be anything.
        assert!(rarities.iter().all(|&n| n > 0), "{rarities:?}");
    }

    #[test]
    fn nothing_about_an_unidentified_piece_gives_it_away() {
        let mut prices: HashMap<(ItemKind, String, u32), u64> = HashMap::new();
        for seed in 0..150 {
            for layer in [1, 2, 4] {
                let stock = goods(seed, layer);
                for item in &stock.items {
                    let (shown, price) = (stock.shown(item), Keeper::Smuggler.asks(&stock, item));
                    if !stock.is_unknown(item) {
                        assert_eq!(*shown, *item);
                        assert_eq!(price, Keeper::Smuggler.buy_price(item));
                        continue;
                    }
                    // No rarity, no number, no enchant; the same picture as
                    // the piece itself.
                    assert_eq!(shown.rarity, Rarity::Common);
                    assert_eq!(shown.bonuses, Attributes::ZERO);
                    assert!(shown.enchants.is_empty());
                    assert_eq!(shown.armour(), 0);
                    assert_eq!(Form::of_item(&shown), Form::of_item(item));
                    assert_eq!(Base::of_item(&shown), Base::of_item(item));
                    assert!(shown.name.starts_with("Unidentified "));
                    let sort = sort_of(item);
                    assert!(!sort.is_empty());
                    for r in Rarity::ALL {
                        assert!(!sort.contains(r.name()), "{sort}");
                    }
                    assert!(!sort.contains(|c: char| c.is_ascii_digit()), "{sort}");
                    // Two pieces that look alike cost alike.
                    let looks = (shown.kind, shown.name.clone(), item.item_level);
                    assert_eq!(*prices.entry(looks).or_insert(price), price, "{sort}");
                }
            }
        }
        assert!(prices.len() > 40, "{}", prices.len());
    }

    #[test]
    fn an_unidentified_piece_is_worth_its_price_on_average() {
        // Over what the trader really lays out, and for each sort of piece
        // by itself.
        let mut sorts: HashMap<std::mem::Discriminant<ItemKind>, (u64, u64)> = HashMap::new();
        for seed in 0..1500 {
            for layer in [1, 3] {
                let stock = goods(seed, layer);
                for item in stock.items.iter().filter(|i| stock.is_unknown(i)) {
                    let sum = sorts.entry(std::mem::discriminant(&item.kind)).or_default();
                    sum.0 += unknown_price(item);
                    sum.1 += value(item);
                }
            }
        }
        assert_eq!(sorts.len(), 7);
        let share = |(price, worth): (u64, u64)| price as f32 / worth as f32;
        for &sum in sorts.values() {
            // The trader's known goods cost one and a half times their
            // worth; these are a better bargain for every sort, and not
            // given away.
            println!("asked {:.2} of the worth", share(sum));
            assert!((0.75..=1.2).contains(&share(sum)), "{}", share(sum));
        }
        let all = sorts.values().fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
        assert!((0.85..=1.1).contains(&share(all)), "{}", share(all));
    }

    #[test]
    fn what_is_bought_unidentified_is_known_once_it_is_the_player_s() {
        let mut stock = goods(4, 1);
        let mut ch = Character::new("Test", Class::Rogue);
        ch.run_trait = Some(Trait::Thief);
        let i = stock
            .items
            .iter()
            .position(|it| stock.is_unknown(it))
            .unwrap();
        let item = stock.items[i].clone();
        let price = unknown_price(&item);
        ch.currency = price - 1;
        let before = (ch.clone(), stock.clone());
        assert_eq!(
            Keeper::Smuggler.buy(&mut ch, &mut stock, i),
            Err(TradeError::CannotAfford)
        );
        assert_eq!((ch.clone(), stock.clone()), before);
        ch.currency = price;
        let place = Keeper::Smuggler.buy(&mut ch, &mut stock, i).unwrap();
        assert_eq!(ch.currency, 0);
        assert_eq!(ch.inventory.get(place), Some(&item), "all of it shows");
        assert_eq!(stock.unknown.len(), UNKNOWN - 1);
        // Sold back, it is no mystery any more, and has a known thing's
        // price.
        let paid = Keeper::Smuggler.sell(&mut ch, &mut stock, place).unwrap();
        assert!(!stock.is_unknown(&item));
        assert_eq!(
            Keeper::Smuggler.asks(&stock, &item),
            Keeper::Smuggler.buy_price(&item)
        );
        assert!(paid < price);
    }

    #[test]
    fn the_black_market_asks_less_than_the_honest_and_pays_less_than_the_jeweller() {
        let stock = goods(9, 2);
        for item in &stock.items {
            let (dark, fair) = (
                Keeper::Smuggler.buy_price(item),
                Keeper::Merchant.buy_price(item),
            );
            if item.is_consumable() {
                assert_eq!(dark, fair);
            } else {
                assert_eq!(dark, value(item) * 3 / 2, "{}", item.name);
                assert!(dark < fair);
            }
            // They buy anything at all.
            assert!(Keeper::Smuggler.sell_price(item).is_some());
        }
        for thief in [false, true] {
            let open: Vec<Keeper> = Keeper::ALL
                .into_iter()
                .filter(|&k| trades_with(k, thief))
                .collect();
            assert_eq!(open.contains(&Keeper::Smuggler), thief);
            assert_eq!(open.contains(&Keeper::Merchant), !thief);
        }
    }
}
