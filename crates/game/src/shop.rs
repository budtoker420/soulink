//! Trading in [Town] (spec 4.1b, 4.5): what an item is worth, what the
//! merchant has for sale on a visit, and buying and selling. Pure game
//! logic; the screen is [`crate::shop_ui`].
//!
//! Loot drives everything (spec 2): the merchant is a stopgap and a place to
//! spend coin, not the best source of gear. Goods are plain (common and
//! uncommon, now and then rare, never better) and priced dear against what a
//! layer pays, so a cleared layer buys the training it allows, a few
//! potions and a piece or two of gear, not the stall.
//!
//! - **Worth.** [`value`]: a kind's worth on the first floor, times its
//!   rarity's, plus a little for every bonus point, all grown 20% for every
//!   floor of item level, as coin is. A boss's trophy (a Big Game Hunter's,
//!   spec 4.6) is worth five trinkets, so it sells for a windfall; the
//!   merchant never stocks one.
//! - **Buying** a consumable costs its worth, a piece of gear twice its
//!   worth. **Selling** anything pays an eighth of its worth, rounded down,
//!   so nothing can be bought and sold back for a profit.
//! - **Sold goods** join the merchant's and can be bought back, at the
//!   merchant's asking price like everything else.

use crate::{
    items::{
        Attribute, BackKind, Character, Class, Consumable, Item, ItemIds, ItemKind, Place, Rarity,
        Slot, WeaponKind,
    },
    loot::{Smith, class_off_hand},
    rng::Rng,
};

/// What a common piece of gear of each kind is worth on the first floor,
/// before its bonuses.
pub const WEAPON_WORTH: u64 = 80;
pub const OFF_HAND_WORTH: u64 = 60;
/// A cloak or a quiver.
pub const BACK_WORTH: u64 = 60;
pub const CHEST_WORTH: u64 = 70;
pub const LEGS_WORTH: u64 = 55;
pub const HEAD_WORTH: u64 = 50;
/// Shoulders, hands, waist and feet.
pub const SMALL_ARMOUR_WORTH: u64 = 40;
pub const AMULET_WORTH: u64 = 70;
/// A ring or a trinket.
pub const JEWEL_WORTH: u64 = 60;
/// A boss's trophy, to the collector the merchant knows: five trinkets'
/// worth. A trophy is always legendary, so with its bonuses a first
/// layer's sells for about 550 to 600 coin, about half what the layer pays
/// in coin found: a windfall once a layer, not a fortune.
pub const TROPHY_WORTH: u64 = 5 * JEWEL_WORTH;
/// Consumables on the first floor: potions are cheap, an elixir less so.
pub const HEALTH_POTION_WORTH: u64 = 15;
pub const MANA_POTION_WORTH: u64 = 12;
pub const SIGHT_ELIXIR_WORTH: u64 = 30;
/// What each rarity multiplies a piece's worth by, common first: a
/// legendary is worth eight commons.
pub const RARITY_WORTH: [u64; 5] = [1, 2, 3, 5, 8];
/// Coin each point of an item's bonuses adds to its worth on the first
/// floor. Only bonuses count, not maluses.
pub const BONUS_WORTH: u64 = 6;
/// How much more an item is worth for each floor of item level past the
/// first: the rate coin grows by ([`crate::purse::DEPTH_COIN`]).
pub const LEVEL_WORTH: f32 = crate::purse::DEPTH_COIN;
/// The merchant pays an eighth of an item's worth for it.
pub const SELL_DIVISOR: u64 = 8;
/// What the merchant asks for gear, as a multiple of its worth.
pub const GEAR_MARKUP: u64 = 2;

/// What `item` is worth on the first floor, before its item level.
fn base_worth(item: &Item) -> u64 {
    let kind = match item.kind {
        ItemKind::Weapon { .. } => WEAPON_WORTH,
        ItemKind::OffHand { .. } => OFF_HAND_WORTH,
        ItemKind::Back { .. } => BACK_WORTH,
        ItemKind::Armour { slot, .. } => match slot {
            Slot::Chest => CHEST_WORTH,
            Slot::Legs => LEGS_WORTH,
            Slot::Head => HEAD_WORTH,
            _ => SMALL_ARMOUR_WORTH,
        },
        ItemKind::Amulet => AMULET_WORTH,
        ItemKind::Ring | ItemKind::Trinket => JEWEL_WORTH,
        ItemKind::Trophy => TROPHY_WORTH,
        // A consumable is always common and has no bonuses.
        ItemKind::Consumable(Consumable::HealthPotion(_)) => return HEALTH_POTION_WORTH,
        ItemKind::Consumable(Consumable::ManaPotion(_)) => return MANA_POTION_WORTH,
        ItemKind::Consumable(Consumable::SightElixir) => return SIGHT_ELIXIR_WORTH,
    };
    let bonus: u64 = Attribute::ALL
        .iter()
        .map(|&a| u64::try_from(item.bonuses.get(a)).unwrap_or(0))
        .fold(0, u64::saturating_add);
    kind.saturating_mul(RARITY_WORTH[item.rarity as usize])
        .saturating_add(bonus.saturating_mul(BONUS_WORTH))
}

/// What `item` is worth, in coin: the figure both prices come from. Its
/// kind, rarity and bonuses (see the module's notes), grown by its item
/// level. Never less than 1.
pub fn value(item: &Item) -> u64 {
    let deeper = 1.0 + f64::from(LEVEL_WORTH) * f64::from(item.item_level.max(1) - 1);
    // A float-to-integer cast saturates, so no item level can overflow it.
    ((base_worth(item) as f64 * deeper).round() as u64).max(1)
}

/// What the merchant asks for `item`: its worth for a consumable, twice
/// that for gear.
pub fn buy_price(item: &Item) -> u64 {
    if item.is_consumable() {
        value(item)
    } else {
        value(item).saturating_mul(GEAR_MARKUP)
    }
}

/// What the merchant pays for `item`. Never more than [`buy_price`].
pub fn sell_price(item: &Item) -> u64 {
    value(item) / SELL_DIVISOR
}

/// What the merchant has for sale on one visit to [Town].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stock {
    pub items: Vec<Item>,
}

/// Salts the merchant's stream so it never lines up with a floor's.
const STOCK_SALT: u64 = 0x5709_C0DE;

/// The rarity weights of the merchant's gear: common, uncommon, rare. Never
/// better.
pub const STOCK_RARITY: [f32; 3] = [60.0, 32.0, 8.0];

/// The weapons the merchant keeps for `class`: the ones it fights with.
fn class_weapons(class: Class) -> &'static [WeaponKind] {
    match class {
        Class::Barbarian => &[
            WeaponKind::Sword,
            WeaponKind::Axe,
            WeaponKind::Mace,
            WeaponKind::Greataxe,
        ],
        Class::Ranger => &[WeaponKind::Bow],
        Class::Mage => &[WeaponKind::Staff, WeaponKind::Wand],
    }
}

impl Stock {
    /// The merchant's goods on the visit before `layer` (1 before the first
    /// descent of a run), for a character of `class`. The same seed, layer
    /// and class always give the same goods; each takes its id from `ids`.
    ///
    /// Consumables first: three to five health potions, two to four mana
    /// potions for a Mage (now and then one for anyone else), a sight elixir
    /// one visit in two. Then eight pieces of gear made for the first floor
    /// of `layer`, for the class: two of its weapons, its off-hand piece
    /// (for the Ranger, whose bow leaves no hand for one, a quiver), a
    /// cloak, three pieces of armour for different slots and a ring, an
    /// amulet or a trinket. Gear is common three times in five, uncommon about one in
    /// three and rare the rest: never better, so a piece carries one enchant
    /// at most.
    pub fn for_visit(seed: u64, layer: u32, class: Class, ids: &mut ItemIds) -> Stock {
        let depth = (layer.max(1) - 1)
            .saturating_mul(crate::run::FLOORS_PER_LAYER)
            .saturating_add(1);
        let mut rng = Rng::for_floor(seed, depth, STOCK_SALT ^ class as u64);
        let mut smith = Smith::new(&mut rng, ids, class, depth);
        let mut items = Vec::new();

        for _ in 0..smith.rng.int(3, 5) {
            items.push(smith.health_potion());
        }
        let mana = match class {
            Class::Mage => smith.rng.int(2, 4),
            _ => u32::from(smith.rng.chance(0.3)),
        };
        for _ in 0..mana {
            items.push(smith.mana_potion());
        }
        if smith.rng.chance(0.5) {
            items.push(smith.sight_elixir());
        }

        let rarity = |smith: &mut Smith<'_>| Rarity::ALL[smith.rng.weighted(&STOCK_RARITY)];
        for _ in 0..2 {
            let kind = *smith.rng.pick(class_weapons(class));
            let r = rarity(&mut smith);
            items.push(smith.weapon(kind, r));
        }
        let r = rarity(&mut smith);
        items.push(match class_off_hand(class) {
            Some(kind) => smith.off_hand(kind, r),
            None => smith.back(BackKind::Quiver, r),
        });
        let r = rarity(&mut smith);
        items.push(smith.back(BackKind::Cloak, r));
        let mut slots = Slot::ARMOUR;
        smith.rng.shuffle(&mut slots);
        for slot in slots.into_iter().take(3) {
            let r = rarity(&mut smith);
            items.push(smith.armour(slot, r));
        }
        let kind = *smith
            .rng
            .pick(&[ItemKind::Ring, ItemKind::Amulet, ItemKind::Trinket]);
        let r = rarity(&mut smith);
        items.push(smith.jewel(kind, r));
        Stock { items }
    }
}

/// Why a trade did not happen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TradeError {
    /// Not enough coin.
    CannotAfford,
    /// No room in the pack (or on the belt) for it.
    PackFull,
    /// Nothing there to buy or sell.
    Nothing,
}

impl TradeError {
    /// A line for the player.
    pub fn message(self) -> &'static str {
        match self {
            TradeError::CannotAfford => "Not enough coin",
            TradeError::PackFull => "No room to carry it",
            TradeError::Nothing => "Nothing there",
        }
    }
}

/// Buys the `index`th of the merchant's goods: takes its price from the
/// character's currency and puts it in their pack (a potion on the belt if
/// there is room). Says where it went. Nothing changes if it fails.
pub fn buy(ch: &mut Character, stock: &mut Stock, index: usize) -> Result<Place, TradeError> {
    let item = stock.items.get(index).ok_or(TradeError::Nothing)?;
    let price = buy_price(item);
    if ch.currency < price {
        return Err(TradeError::CannotAfford);
    }
    let item = stock.items.remove(index);
    match crate::ground::stow(&mut ch.inventory, item) {
        Ok(place) => {
            ch.currency = ch.currency.saturating_sub(price);
            Ok(place)
        }
        Err(item) => {
            stock.items.insert(index, item);
            Err(TradeError::PackFull)
        }
    }
}

/// Sells what is at `place` in the character's inventory: it joins the
/// merchant's goods and its price is added to the character's currency.
/// Returns the coin paid. Nothing changes if it fails.
///
/// Worn gear can be sold too; the world brings the fight in line after.
/// What is sold goes to the end of the merchant's goods and can be bought
/// back at the merchant's asking price ([`buy_price`]).
pub fn sell(ch: &mut Character, stock: &mut Stock, place: Place) -> Result<u64, TradeError> {
    let item = ch.inventory.take(place).map_err(|_| TradeError::Nothing)?;
    let paid = sell_price(&item);
    ch.currency = ch.currency.saturating_add(paid);
    stock.items.push(item);
    Ok(paid)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        items::{Attributes, BACKPACK_SIZE, BELT_SIZE, ItemId},
        loot::{self, Source},
    };
    use std::collections::HashSet;

    fn item(kind: ItemKind, rarity: Rarity, level: u32, strength: i32) -> Item {
        let mut bonuses = Attributes::ZERO;
        bonuses.set(Attribute::Strength, strength);
        Item {
            id: ItemId(1),
            name: "Test item".to_string(),
            rarity,
            kind,
            bonuses,
            item_level: level,
            enchants: Vec::new(),
        }
    }

    fn sword(rarity: Rarity, level: u32) -> Item {
        let kind = ItemKind::Weapon {
            kind: WeaponKind::Sword,
            min_damage: 5,
            max_damage: 9,
        };
        item(kind, rarity, level, 1)
    }

    fn consumable(what: Consumable, level: u32) -> Item {
        item(ItemKind::Consumable(what), Rarity::Common, level, 0)
    }

    /// A spread of what the loot generator really makes.
    fn real_items() -> Vec<Item> {
        let mut ids = ItemIds::new();
        let mut items = Vec::new();
        for class in Class::ALL {
            for depth in [1, 3, 6, 12, 30] {
                for seed in 0..15 {
                    for source in [
                        Source::Chest { secret: true },
                        Source::Enemy {
                            kind: crate::combat::EnemyKind::Lord,
                            elite: false,
                        },
                        Source::Breakable,
                    ] {
                        let mut rng = Rng::for_floor(seed, depth, 77);
                        items.extend(loot::roll(source, depth, class, &mut rng, &mut ids));
                    }
                }
            }
        }
        items
    }

    /// A character with `coin` to spend and nothing carried.
    fn shopper(coin: u64) -> Character {
        let mut ch = Character::new("Test", Class::Barbarian);
        ch.currency = coin;
        ch
    }

    /// Fills every free backpack cell (and, if `belt`, every belt cell) with
    /// junk.
    fn fill(ch: &mut Character, belt: bool) {
        while ch.inventory.free_backpack_cells() > 0 {
            ch.inventory.add(sword(Rarity::Common, 1)).unwrap();
        }
        if belt {
            for cell in 0..BELT_SIZE {
                if ch.inventory.get(Place::Belt(cell)).is_none() {
                    // Make way in the pack for the potion to pass through.
                    let _ = ch.inventory.take(Place::Backpack(0)).unwrap();
                    let potion = consumable(Consumable::HealthPotion(45), 1);
                    let at = ch.inventory.add(potion).unwrap();
                    ch.inventory.move_item(at, Place::Belt(cell)).unwrap();
                    ch.inventory.add(sword(Rarity::Common, 1)).unwrap();
                }
            }
        }
    }

    #[test]
    fn a_trophy_is_worth_far_more_than_a_trinket() {
        let trophy = |seed: u64, depth: u32| {
            loot::trophy(
                Class::Ranger,
                depth,
                &mut Rng::new(seed),
                &mut ItemIds::new(),
            )
        };
        for depth in [1, 5, 10, 20] {
            for seed in 0..30 {
                let t = trophy(seed, depth);
                // The same piece as a trinket, bonuses and all.
                let trinket = Item {
                    kind: ItemKind::Trinket,
                    ..t.clone()
                };
                assert!(value(&t) > 3 * value(&trinket), "{} at {depth}", t.name);
                // Bought back dear, as all gear is; never sold at a profit.
                assert_eq!(buy_price(&t), GEAR_MARKUP * value(&t));
                assert!(sell_price(&t) < buy_price(&t));
            }
        }
        // Its worth is what the spec's rule makes of a trophy's base.
        let t = trophy(4, 1);
        let points: u64 = t.bonuses.0.iter().map(|&v| v as u64).sum();
        assert_eq!(
            value(&t),
            TROPHY_WORTH * RARITY_WORTH[Rarity::Legendary as usize] + points * BONUS_WORTH
        );
        // The first layer's boss's sells for a windfall: well past the best
        // of anything else it drops, short of what a cleared layer pays in
        // coin alone (950 to 1,350).
        for seed in 0..50 {
            let paid = sell_price(&trophy(seed, crate::run::FLOORS_PER_LAYER));
            assert!((450..=750).contains(&paid), "{paid}");
        }
        let best_else = real_items()
            .iter()
            .filter(|i| i.item_level == 6)
            .map(sell_price)
            .max()
            .unwrap();
        assert!(sell_price(&trophy(0, 5)) > 2 * best_else, "{best_else}");
    }

    #[test]
    fn the_merchant_never_stocks_a_trophy() {
        let mut ids = ItemIds::new();
        for class in Class::ALL {
            for layer in 1..=8 {
                for seed in 0..40 {
                    let stock = Stock::for_visit(seed, layer, class, &mut ids);
                    assert!(
                        stock.items.iter().all(|i| i.kind != ItemKind::Trophy),
                        "{class:?} layer {layer} seed {seed}"
                    );
                }
            }
        }
        // One sold joins the stall like anything else, and comes back dear.
        let mut ch = shopper(0);
        let t = loot::trophy(Class::Ranger, 5, &mut Rng::new(2), &mut ItemIds::new());
        let at = ch.inventory.add(t.clone()).unwrap();
        let mut stock = Stock::default();
        assert_eq!(sell(&mut ch, &mut stock, at), Ok(sell_price(&t)));
        assert_eq!(stock.items, vec![t.clone()]);
        ch.currency = buy_price(&t) - 1;
        assert_eq!(buy(&mut ch, &mut stock, 0), Err(TradeError::CannotAfford));
    }

    #[test]
    fn worth_follows_kind_rarity_level_and_bonuses() {
        // A common sword with one bonus point on the first floor.
        assert_eq!(value(&sword(Rarity::Common, 1)), WEAPON_WORTH + BONUS_WORTH);
        // Each rarity is worth more than the one below, a legendary several
        // times a common.
        for level in [1, 4, 9, 40] {
            let worth: Vec<u64> = Rarity::ALL
                .iter()
                .map(|&r| value(&sword(r, level)))
                .collect();
            assert!(worth.windows(2).all(|w| w[0] < w[1]), "{worth:?}");
            assert!(worth[4] >= 7 * worth[0], "{worth:?}");
        }
        // Deeper items are worth more: 20% a floor, double by the sixth.
        for r in Rarity::ALL {
            let mut last = 0;
            for level in 1..60 {
                let now = value(&sword(r, level));
                assert!(now > last, "{r:?} at {level}");
                last = now;
            }
            assert_eq!(value(&sword(r, 0)), value(&sword(r, 1)));
            assert_eq!(value(&sword(r, 6)), 2 * value(&sword(r, 1)));
        }
        // Bonuses add to it; maluses take nothing away.
        let ring = |strength| item(ItemKind::Ring, Rarity::Rare, 3, strength);
        assert!(value(&ring(4)) > value(&ring(2)));
        assert!(value(&ring(2)) > value(&ring(0)));
        assert_eq!(value(&ring(-5)), value(&ring(0)));
        // Potions are cheap: less than any common gear of the same depth,
        // and an elixir dearer than either potion.
        for level in [1, 5, 20] {
            let health = value(&consumable(Consumable::HealthPotion(45), level));
            let mana = value(&consumable(Consumable::ManaPotion(35), level));
            let sight = value(&consumable(Consumable::SightElixir, level));
            assert!(mana < health && health < sight);
            for gear in real_items().iter().filter(|i| !i.is_consumable()) {
                let common = Item {
                    rarity: Rarity::Common,
                    bonuses: Attributes::ZERO,
                    item_level: level,
                    enchants: Vec::new(),
                    ..gear.clone()
                };
                assert!(value(&common) > sight, "{}", common.name);
            }
        }
        // Nothing is free, and no depth or bonus overflows it.
        assert!(real_items().iter().all(|i| value(i) >= 1));
        let mut wild = sword(Rarity::Legendary, u32::MAX);
        wild.bonuses = Attributes([i32::MAX; 6]);
        assert!(value(&wild) > value(&sword(Rarity::Legendary, 100)));
    }

    #[test]
    fn the_merchant_s_gear_carries_one_enchant_at_most_and_only_when_rare() {
        let mut ids = ItemIds::new();
        let mut enchanted = 0;
        for class in Class::ALL {
            for layer in 1..=6 {
                for seed in 0..40 {
                    for it in Stock::for_visit(seed, layer, class, &mut ids).items {
                        let want = usize::from(it.rarity == Rarity::Rare);
                        assert_eq!(it.enchants.len(), want, "{}", it.name);
                        enchanted += want;
                    }
                }
            }
        }
        // About one piece in twelve: something to look for on the stall.
        assert!(enchanted > 300, "{enchanted}");
    }

    #[test]
    fn selling_never_pays_what_buying_costs() {
        for it in real_items() {
            assert!(sell_price(&it) < buy_price(&it), "{}", it.name);
            assert_eq!(sell_price(&it), value(&it) / SELL_DIVISOR);
            let markup = if it.is_consumable() { 1 } else { GEAR_MARKUP };
            assert_eq!(buy_price(&it), value(&it) * markup);
        }
    }

    #[test]
    fn buying_and_selling_back_always_loses_coin() {
        for class in Class::ALL {
            for seed in 0..10 {
                let mut ids = ItemIds::new();
                let mut stock = Stock::for_visit(seed, 2, class, &mut ids);
                let mut ch = shopper(1_000_000);
                for _ in 0..stock.items.len() {
                    let before = ch.currency;
                    let place = buy(&mut ch, &mut stock, 0).unwrap();
                    let paid = sell(&mut ch, &mut stock, place).unwrap();
                    assert!(ch.currency < before, "{class:?} {seed}");
                    assert_eq!(
                        before - ch.currency,
                        buy_price(stock.items.last().unwrap()) - paid
                    );
                }
            }
        }
    }

    #[test]
    fn the_same_visit_has_the_same_goods() {
        let goods = |seed, layer, class| Stock::for_visit(seed, layer, class, &mut ItemIds::new());
        for class in Class::ALL {
            for layer in 1..=4 {
                assert_eq!(goods(9, layer, class), goods(9, layer, class));
                assert_ne!(goods(9, layer, class), goods(10, layer, class));
                assert_ne!(goods(9, layer, class), goods(9, layer + 1, class));
            }
        }
        assert_ne!(goods(9, 1, Class::Mage), goods(9, 1, Class::Ranger));
        assert_eq!(goods(9, 0, Class::Mage), goods(9, 1, Class::Mage));
        // Ids come from the run's counter, so none is shared.
        let mut ids = ItemIds::new();
        let a = Stock::for_visit(1, 1, Class::Mage, &mut ids);
        let b = Stock::for_visit(1, 2, Class::Mage, &mut ids);
        let seen: HashSet<ItemId> = a.items.iter().chain(&b.items).map(|i| i.id).collect();
        assert_eq!(seen.len(), a.items.len() + b.items.len());
    }

    #[test]
    fn the_stall_holds_consumables_and_a_modest_spread_of_gear() {
        let mut rarities = [0u32; 5];
        let mut elixirs = 0;
        for class in Class::ALL {
            for layer in 1..=4u32 {
                let depth = (layer - 1) * 5 + 1;
                for seed in 0..100 {
                    let stock = Stock::for_visit(seed, layer, class, &mut ItemIds::new());
                    let count =
                        |f: &dyn Fn(&Item) -> bool| stock.items.iter().filter(|i| f(i)).count();
                    let health = count(&|i| {
                        matches!(i.kind, ItemKind::Consumable(Consumable::HealthPotion(_)))
                    });
                    let mana = count(&|i| {
                        matches!(i.kind, ItemKind::Consumable(Consumable::ManaPotion(_)))
                    });
                    let sight = count(&|i| i.kind == ItemKind::Consumable(Consumable::SightElixir));
                    assert!((3..=5).contains(&health));
                    if class == Class::Mage {
                        assert!((2..=4).contains(&mana));
                    } else {
                        assert!(mana <= 1);
                    }
                    assert!(sight <= 1);
                    elixirs += sight;
                    // Consumables come first.
                    let first_gear = stock.items.iter().position(|i| !i.is_consumable()).unwrap();
                    assert_eq!(first_gear, health + mana + sight);

                    let gear: Vec<&Item> =
                        stock.items.iter().filter(|i| !i.is_consumable()).collect();
                    assert_eq!(gear.len(), 8);
                    let mut armour = HashSet::new();
                    let (mut weapons, mut off_hands, mut jewels) = (0, 0, 0);
                    let (mut cloaks, mut quivers) = (0, 0);
                    for it in &gear {
                        assert!(it.rarity <= Rarity::Rare, "{}", it.name);
                        rarities[it.rarity as usize] += 1;
                        match it.kind {
                            ItemKind::Weapon { kind, .. } => {
                                assert!(class_weapons(class).contains(&kind));
                                weapons += 1;
                            }
                            ItemKind::OffHand { kind, .. } => {
                                assert_eq!(Some(kind), class_off_hand(class));
                                off_hands += 1;
                            }
                            ItemKind::Back {
                                kind: BackKind::Cloak,
                                ..
                            } => cloaks += 1,
                            ItemKind::Back {
                                kind: BackKind::Quiver,
                                ..
                            } => quivers += 1,
                            ItemKind::Armour { slot, .. } => assert!(armour.insert(slot)),
                            _ => jewels += 1,
                        }
                    }
                    assert_eq!((weapons, armour.len(), jewels, cloaks), (2, 3, 1, 1));
                    // A quiver stands in for the off-hand piece a bow
                    // leaves no hand for.
                    let ranger = usize::from(class == Class::Ranger);
                    assert_eq!((off_hands, quivers), (1 - ranger, ranger));
                    assert!(stock.items.iter().all(|i| i.item_level == depth));
                }
            }
        }
        // Mostly common and uncommon, now and then rare, never better.
        let total: u32 = rarities.iter().sum();
        let share = |r: Rarity| rarities[r as usize] as f32 / total as f32;
        assert!(
            (0.55..0.65).contains(&share(Rarity::Common)),
            "{rarities:?}"
        );
        assert!(
            (0.27..0.37).contains(&share(Rarity::Uncommon)),
            "{rarities:?}"
        );
        assert!((0.05..0.11).contains(&share(Rarity::Rare)), "{rarities:?}");
        assert_eq!(rarities[3] + rarities[4], 0);
        assert!((500..700).contains(&elixirs), "{elixirs}");
    }

    #[test]
    fn buying_takes_the_price_and_puts_it_away() {
        let mut stock = Stock::for_visit(3, 1, Class::Barbarian, &mut ItemIds::new());
        let mut ch = shopper(10_000);
        // A potion goes on the belt.
        let potion = stock.items[0].clone();
        assert!(potion.is_consumable());
        let n = stock.items.len();
        assert_eq!(buy(&mut ch, &mut stock, 0), Ok(Place::Belt(0)));
        assert_eq!(ch.currency, 10_000 - buy_price(&potion));
        assert_eq!(ch.inventory.get(Place::Belt(0)), Some(&potion));
        assert_eq!(stock.items.len(), n - 1);
        // Gear goes in the pack.
        let last = stock.items.len() - 1;
        let gear = stock.items[last].clone();
        let coin = ch.currency;
        assert_eq!(buy(&mut ch, &mut stock, last), Ok(Place::Backpack(0)));
        assert_eq!(ch.currency, coin - buy_price(&gear));
        assert_eq!(ch.inventory.get(Place::Backpack(0)), Some(&gear));
        // Exactly the price is enough.
        let price = buy_price(&stock.items[0]);
        let mut exact = shopper(price);
        assert!(buy(&mut exact, &mut stock.clone(), 0).is_ok());
        assert_eq!(exact.currency, 0);
    }

    #[test]
    fn a_potion_goes_in_the_pack_when_the_belt_is_full() {
        let mut stock = Stock::for_visit(3, 1, Class::Barbarian, &mut ItemIds::new());
        let mut ch = shopper(10_000);
        fill(&mut ch, true);
        let _ = ch.inventory.take(Place::Backpack(7));
        assert_eq!(buy(&mut ch, &mut stock, 0), Ok(Place::Backpack(7)));
    }

    #[test]
    fn a_failed_trade_changes_nothing() {
        let stock = Stock::for_visit(4, 2, Class::Ranger, &mut ItemIds::new());
        let check = |ch: &Character, index: usize, want: TradeError| {
            let (mut c, mut s) = (ch.clone(), stock.clone());
            assert_eq!(buy(&mut c, &mut s, index), Err(want));
            assert_eq!((&c, &s), (ch, &stock));
        };
        // Nothing there.
        check(&shopper(10_000), stock.items.len(), TradeError::Nothing);
        check(&shopper(10_000), usize::MAX, TradeError::Nothing);
        // A coin short.
        for i in 0..stock.items.len() {
            check(
                &shopper(buy_price(&stock.items[i]) - 1),
                i,
                TradeError::CannotAfford,
            );
        }
        // No room: gear with the pack full, a potion with the belt full too.
        let mut full = shopper(100_000);
        fill(&mut full, false);
        let gear = stock.items.iter().position(|i| !i.is_consumable()).unwrap();
        check(&full, gear, TradeError::PackFull);
        let mut potion_room = full.clone();
        let mut s = stock.clone();
        assert_eq!(buy(&mut potion_room, &mut s, 0), Ok(Place::Belt(0)));
        fill(&mut full, true);
        check(&full, 0, TradeError::PackFull);
        // Selling nothing.
        let ch = shopper(5);
        for place in [
            Place::Backpack(0),
            Place::Belt(3),
            Place::Backpack(BACKPACK_SIZE),
        ] {
            let (mut c, mut s) = (ch.clone(), stock.clone());
            assert_eq!(sell(&mut c, &mut s, place), Err(TradeError::Nothing));
            assert_eq!((&c, &s), (&ch, &stock));
        }
        for message in [
            TradeError::CannotAfford,
            TradeError::PackFull,
            TradeError::Nothing,
        ] {
            assert!(!message.message().is_empty());
        }
    }

    #[test]
    fn selling_pays_and_the_merchant_offers_it_again() {
        let mut ids = ItemIds::new();
        let mut stock = Stock::for_visit(5, 1, Class::Mage, &mut ids);
        let mut ch = loot::starting_character(Class::Mage, 5, &mut ids);
        let wand = ch.inventory.equipped(Slot::MainHand).unwrap().clone();
        let n = stock.items.len();
        // Worn gear can be sold too.
        let paid = sell(&mut ch, &mut stock, Place::Equipped(Slot::MainHand)).unwrap();
        assert_eq!(paid, sell_price(&wand));
        assert_eq!(ch.currency, paid);
        assert!(ch.inventory.equipped(Slot::MainHand).is_none());
        assert_eq!(stock.items.len(), n + 1);
        assert_eq!(stock.items[n], wand);
        // It is bought back at the merchant's asking price.
        assert_eq!(buy(&mut ch, &mut stock, n), Err(TradeError::CannotAfford));
        ch.currency = buy_price(&wand);
        assert_eq!(buy(&mut ch, &mut stock, n), Ok(Place::Backpack(0)));
        assert_eq!(ch.currency, 0);
        // A full purse never overflows.
        ch.currency = u64::MAX;
        assert!(sell(&mut ch, &mut stock, Place::Backpack(0)).is_ok());
        assert_eq!(ch.currency, u64::MAX);
    }
}

/// What a layer pays and what [Town] costs, over real floors: the coin, the
/// loot to sell, the training and the merchant's gear against each other.
#[cfg(test)]
mod in_the_world {
    use super::*;
    use crate::{
        combat::Combat,
        growth::Deed,
        loot::{self, Source},
        purse,
        run::{FLOORS_PER_LAYER, Run},
        training,
    };

    /// What clearing floors brings: coin, gear and experience.
    #[derive(Debug, Default)]
    struct Haul {
        coins: u64,
        gear: Vec<Item>,
        xp: u64,
    }

    /// Everything on the floor at `depth` slain, opened, found and smashed,
    /// with the streams the world rolls it from.
    fn clear_floor(seed: u64, depth: u32, class: Class, haul: &mut Haul, ids: &mut ItemIds) {
        let floor = Run::at_depth(seed, depth).generate_floor();
        let mut combat = Combat::new();
        combat.populate(&floor, seed);
        let mut found = |deed: Deed, key: u64, source: Option<Source>, ids: &mut ItemIds| {
            haul.coins += purse::coins(deed, depth, &mut purse::rng_for(seed, depth, key));
            haul.xp += deed.xp(depth);
            if let Some(source) = source {
                let mut rng = Rng::for_floor(seed, depth, key);
                let items = loot::roll(source, depth, class, &mut rng, ids);
                haul.gear
                    .extend(items.into_iter().filter(|i| !i.is_consumable()));
            }
        };
        for e in &combat.enemies {
            let (kind, elite) = (e.kind, e.elite);
            let source = Source::Enemy { kind, elite };
            found(Deed::Slew { kind, elite }, e.loot_seed, Some(source), ids);
        }
        for c in &combat.chests {
            let secret = floor
                .room_at(c.tile.0 as u32, c.tile.1 as u32)
                .is_some_and(|r| r.secret);
            let source = Source::Chest { secret };
            found(Deed::OpenedChest, c.loot_seed, Some(source), ids);
        }
        for door in floor.secret_doors() {
            found(Deed::FoundSecretRoom, purse::door_key(door), None, ids);
        }
        // Smashed barrels, crates and urns hold no coin, but gear sometimes.
        let torches = crate::torches::place(&floor, seed);
        for prop in crate::decor::place(&floor, &torches, seed).props {
            if prop.kind.holds_loot() {
                let mut rng = Rng::for_floor(seed, depth, prop.loot_seed);
                let items = loot::roll(Source::Breakable, depth, class, &mut rng, ids);
                haul.gear
                    .extend(items.into_iter().filter(|i| !i.is_consumable()));
            }
        }
    }

    /// Every floor of `layer` cleared.
    fn clear_layer(seed: u64, layer: u32, class: Class, ids: &mut ItemIds) -> Haul {
        let mut haul = Haul::default();
        let first = (layer - 1) * FLOORS_PER_LAYER + 1;
        for depth in first..first + FLOORS_PER_LAYER {
            clear_floor(seed, depth, class, &mut haul, ids);
        }
        haul
    }

    /// What the player brings home to sell: they wear the best piece for
    /// each slot (two rings), and the pack holds the thirty worth most of
    /// the rest.
    fn brought_home(gear: &[Item]) -> Vec<&Item> {
        let mut sorted: Vec<&Item> = gear.iter().collect();
        sorted.sort_by_key(|i| std::cmp::Reverse(value(i)));
        let mut worn = [0usize; Slot::ALL.len()];
        sorted
            .into_iter()
            .filter(|item| {
                let slots = item.slots();
                let n = &mut worn[slots[0].index()];
                *n += 1;
                *n > slots.len()
            })
            .take(crate::items::BACKPACK_SIZE)
            .collect()
    }

    /// The price of what the trainer will teach `ch` that they have not
    /// learned, learning it all.
    fn train_everything(ch: &mut Character) -> u64 {
        training::refresh(ch);
        let mut spent = 0;
        for (i, def) in training::catalogue(ch.class).iter().enumerate() {
            if ch.perks[i].state == crate::items::PerkState::Trainable {
                ch.currency += def.price;
                training::train(ch, i).unwrap();
                spent += def.price;
            }
        }
        spent
    }

    /// One visit to [Town] after clearing `layer`, with `carried` coin
    /// left from the last: (what the layer paid in coin, what its loot
    /// sold for, what training cost, what three health potions cost, and
    /// the merchant's gear prices, cheapest first).
    struct Visit {
        coins: u64,
        sold: u64,
        sold_all: u64,
        training: u64,
        potions: u64,
        gear: Vec<u64>,
    }

    impl Visit {
        fn budget(&self, carried: u64) -> u64 {
            carried + self.coins + self.sold
        }

        /// How many pieces of the merchant's gear are left within reach
        /// after training and potions, cheapest first, and the coin left
        /// over; `None` if training and potions are out of reach.
        fn pieces(&self, carried: u64) -> Option<(usize, u64)> {
            let mut left = self
                .budget(carried)
                .checked_sub(self.training + self.potions)?;
            let mut n = 0;
            for &price in &self.gear {
                if price > left {
                    break;
                }
                left -= price;
                n += 1;
            }
            Some((n, left))
        }
    }

    fn visit(seed: u64, layer: u32, ch: &mut Character, ids: &mut ItemIds) -> Visit {
        let haul = clear_layer(seed, layer, ch.class, ids);
        ch.gain_xp(haul.xp);
        let home = brought_home(&haul.gear);
        let stock = Stock::for_visit(seed, layer + 1, ch.class, ids);
        let potion = stock
            .items
            .iter()
            .find(|i| matches!(i.kind, ItemKind::Consumable(Consumable::HealthPotion(_))))
            .map(buy_price)
            .unwrap();
        let mut gear: Vec<u64> = stock
            .items
            .iter()
            .filter(|i| !i.is_consumable())
            .map(buy_price)
            .collect();
        gear.sort_unstable();
        Visit {
            coins: haul.coins,
            sold: home.iter().map(|i| sell_price(i)).sum(),
            sold_all: haul.gear.iter().map(sell_price).sum(),
            training: train_everything(ch),
            potions: 3 * potion,
            gear,
        }
    }

    #[test]
    fn a_cleared_first_layer_buys_its_training_potions_and_a_piece_or_two() {
        let mut pieces = 0;
        let mut visits = 0;
        for class in Class::ALL {
            for seed in 1..=12 {
                let mut ids = ItemIds::new();
                let mut ch = Character::new("Test", class);
                let v = visit(seed, 1, &mut ch, &mut ids);
                let at = format!("{class:?} seed {seed}");
                // Coin is the larger part; selling what was brought home
                // adds about as much again.
                assert!((900..=1500).contains(&v.coins), "{at}: {}", v.coins);
                assert!(
                    v.sold * 2 > v.coins && v.sold < v.coins * 3 / 2,
                    "{at}: {}",
                    v.sold
                );
                // The level reached allows the first three perks, or two.
                assert!(
                    v.training >= training::PRICE_LEVEL_2 + training::PRICE_LEVEL_4,
                    "{at}"
                );
                // Training and a few potions are always within reach, and a
                // piece or two of the merchant's gear on top; never three of
                // the dearer half, nor four even cheapest first.
                let (n, _) = v.pieces(0).unwrap_or_else(|| panic!("{at}: cannot train"));
                assert!(n <= 3, "{at}: {n} pieces");
                let left = v.budget(0) - v.training - v.potions;
                let dear: u64 = v.gear[v.gear.len() - 4..v.gear.len() - 1].iter().sum();
                assert!(left < dear, "{at}");
                // Selling every last piece still buys nowhere near the stall.
                let everything = v.training + v.potions + v.gear.iter().sum::<u64>();
                assert!(v.coins + v.sold_all < everything, "{at}");
                pieces += n;
                visits += 1;
            }
        }
        let mean = pieces as f32 / visits as f32;
        assert!((1.0..=2.25).contains(&mean), "{mean} pieces a visit");
    }

    #[test]
    fn a_hunter_s_trophy_is_a_windfall_not_a_fortune() {
        for seed in 1..=12 {
            let mut ids = ItemIds::new();
            let mut ch = Character::new("Test", Class::Ranger);
            let v = visit(seed, 1, &mut ch, &mut ids);
            // The first layer's boss on its fifth floor, from its own stream.
            let mut rng = Rng::for_floor(seed, FLOORS_PER_LAYER, 1);
            let trophy = loot::trophy(Class::Ranger, FLOORS_PER_LAYER, &mut rng, &mut ids);
            let paid = sell_price(&trophy);
            let at = format!("seed {seed}: {paid} against {} coin", v.coins);
            // Plainly felt: more than a third of the coin the layer paid...
            assert!(3 * paid > v.coins, "{at}");
            // ...but less than the coin, and far less than the layer's whole
            // take.
            assert!(paid < v.coins && paid < (v.coins + v.sold) / 3, "{at}");
            // Sold with the rest, it buys a piece or two more of the
            // merchant's gear, never the stall.
            let (without, _) = v.pieces(0).unwrap();
            let (with, _) = v.pieces(paid).unwrap();
            assert!(with > without && with <= without + 2, "{at}");
            assert!(with < v.gear.len(), "{at}");
        }
    }

    #[test]
    fn a_cleared_second_layer_buys_more_but_never_the_whole_stall() {
        for class in Class::ALL {
            for seed in 1..=12 {
                let mut ids = ItemIds::new();
                let mut ch = Character::new("Test", class);
                let first = visit(seed, 1, &mut ch, &mut ids);
                let (_, carried) = first.pieces(0).unwrap();
                let second = visit(seed, 2, &mut ch, &mut ids);
                let at = format!("{class:?} seed {seed}");
                // Coin and sales both grow with the depth.
                assert!(second.coins > 3 * first.coins / 2, "{at}");
                assert!(second.sold > 3 * first.sold / 2, "{at}");
                // The last perk comes at about the second boss.
                if ch.level >= 9 {
                    assert!(second.training >= training::PRICE_LEVEL_9, "{at}");
                }
                let (n, _) = second.pieces(carried).unwrap_or_else(|| panic!("{at}"));
                assert!(n < second.gear.len(), "{at}: bought the stall");
            }
        }
    }
}
