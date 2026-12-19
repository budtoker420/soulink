//! Trading in [Town] (spec 4.1b): what an item is worth, what the merchant
//! has for sale on a visit, and buying and selling. Pure game logic; the
//! screen is [`crate::shop_ui`].

// Seam: laid out for the Town; goes when the world is wired to it.
#![allow(dead_code)]

use crate::{
    items::{Character, Class, Item, ItemIds, Place},
    loot::Smith,
    rng::Rng,
};

/// What `item` is worth, in coin: the figure both prices come from.
pub fn value(item: &Item) -> u64 {
    10 * u64::from(item.item_level.max(1)) * (item.rarity as u64 + 1)
}

/// What the merchant asks for `item`.
pub fn buy_price(item: &Item) -> u64 {
    value(item)
}

/// What the merchant pays for `item`. Never more than [`buy_price`].
pub fn sell_price(item: &Item) -> u64 {
    value(item) / 4
}

/// What the merchant has for sale on one visit to [Town].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stock {
    pub items: Vec<Item>,
}

impl Stock {
    /// The merchant's goods on the visit before `layer` (1 before the first
    /// descent of a run), for a character of `class`. The same seed, layer
    /// and class always give the same goods; each takes its id from `ids`.
    pub fn for_visit(seed: u64, layer: u32, class: Class, ids: &mut ItemIds) -> Stock {
        let depth = (layer.max(1) - 1) * crate::run::FLOORS_PER_LAYER + 1;
        let mut rng = Rng::for_floor(seed, depth, 0x5709);
        let mut smith = Smith::new(&mut rng, ids, class, depth);
        Stock {
            items: vec![smith.health_potion(), smith.mana_potion()],
        }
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
    match ch.inventory.add(item) {
        Ok(place) => {
            ch.currency -= price;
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
pub fn sell(ch: &mut Character, stock: &mut Stock, place: Place) -> Result<u64, TradeError> {
    let item = ch.inventory.take(place).map_err(|_| TradeError::Nothing)?;
    let paid = sell_price(&item);
    ch.currency = ch.currency.saturating_add(paid);
    stock.items.push(item);
    Ok(paid)
}
