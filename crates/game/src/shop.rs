//! Trading in [Town] (spec 4.1b, 4.5): what an item is worth, what the
//! merchant has for sale on a visit, and buying and selling. Pure game
//! logic; the screen is [`crate::shop_ui`].
//!
//! Loot drives everything (spec 2): the merchant is a stopgap and a place to
//! spend coin, not the best source of gear. Goods are priced dear against
//! what a layer pays, so a cleared layer buys the training it allows, a few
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
//! - **Sold goods** are kept apart from the keeper's own ([`Stock::sold`])
//!   and can be bought back for what was paid for them until the visit is
//!   over ([`Keeper::buy_back`]).
//! - **Lights.** A torch and a lantern are on the stall every visit, plain
//!   tools at a fixed worth that does not grow with depth: a torch for 20
//!   coin, a lantern for 150, a little less than the cheapest piece of gear
//!   on the stall after the first layer.
//! - **Deeper is finer.** Every keeper lays out more gear, and rarer, the
//!   deeper the layer ahead, down to the fifth: the merchant from twelve
//!   pieces, common and uncommon and now and then rare, to twenty, mostly
//!   rare and epic with a legendary now and then ([`GEAR_RARITY`],
//!   [`JEWELLER_RARITY`]).
//! - **Waystones.** One to three are on the stall every visit, at their
//!   worth.
//! - **For anyone.** One to three Fighter's Tonics are on the stall every
//!   visit, and one or two each of three of the other four consumables
//!   anyone can use ([`FOR_ANYONE`]); which three is rolled for each.
//! - **Who is across the counter.** [`Keeper`] is a table with a row for
//!   each of the townsfolk who trade: what they will buy and for what share
//!   of its worth, what they ask, and what they lay out. The merchant buys
//!   anything for an eighth. The jeweller buys only jewellery, and pays for
//!   it as nobody else does: half its worth for a valuable (a brooch, a
//!   goblet: [`crate::valuables`]), four times the merchant's price, and a
//!   quarter for a ring, an amulet or a trinket. The jeweller sells worn
//!   jewellery, finer for the layer than the merchant's. Neither will
//!   trade with a Thief, who has the black market's trader instead
//!   ([`crate::black_market`]).

use std::borrow::Cow;

use crate::{
    barter::Payment,
    black_market,
    classes::Wearer,
    items::{
        Attribute, BackKind, Character, Class, Item, ItemId, ItemIds, ItemKind, Place, Rarity, Slot,
    },
    loot::{FOR_ANYONE, Smith, class_off_hand},
    rng::Rng,
};

/// One of the townsfolk who trade: who is across the counter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Keeper {
    /// Buys anything and sells consumables, weapons and armour.
    Merchant,
    /// Buys and sells jewellery only, and pays far more for it.
    Jeweller,
    /// The black market's trader: buys anything and sells cheap, to a Thief
    /// and nobody else.
    Smuggler,
}

/// Everything that is one keeper's own, in one place. [`Keeper::def`] gives
/// each their row; the trade screen reads its words from it.
#[derive(Debug, Clone, Copy)]
pub struct KeeperDef {
    /// What they are called: the heading of their screen.
    pub name: &'static str,
    /// A few words under it on what they do.
    pub trade: &'static str,
    /// What they pay for `item`, as a share of its worth (a numerator and a
    /// divisor), or `None` for what they will not take.
    pub pays: fn(&Item) -> Option<(u64, u64)>,
    /// What they say to what they will not take.
    pub refusal: &'static str,
    /// What they ask for gear, as a multiple of its worth (a numerator and
    /// a divisor). A consumable is asked its worth by anyone.
    pub markup: (u64, u64),
    /// Salts their goods' stream, so no two keepers' goods line up.
    pub salt: u64,
    /// Lays out their goods for a class at a depth.
    pub lays_out: fn(&mut Rng, u32, Wearer, &mut ItemIds) -> Stock,
}

impl Keeper {
    /// Every keeper, in declaration order.
    pub const ALL: [Keeper; 3] = [Keeper::Merchant, Keeper::Jeweller, Keeper::Smuggler];

    /// Their row (see [`KeeperDef`]).
    pub const fn def(self) -> &'static KeeperDef {
        match self {
            Self::Merchant => &KeeperDef {
                name: "Merchant",
                trade: "Buys and sells",
                pays: |_| Some((1, SELL_DIVISOR)),
                refusal: "The merchant has no use for that",
                markup: (GEAR_MARKUP, 1),
                salt: 0,
                lays_out: Stock::laid_out,
            },
            Self::Jeweller => &KeeperDef {
                name: "Jeweller",
                trade: "Buys jewellery dear",
                pays: |item| match item.kind {
                    ItemKind::Valuable(_) => Some(JEWELLER_VALUABLE),
                    ItemKind::Amulet | ItemKind::Ring | ItemKind::Trinket => Some(JEWELLER_WORN),
                    _ => None,
                },
                refusal: "The jeweller deals only in jewellery",
                markup: (GEAR_MARKUP, 1),
                salt: 0x004A_4557_454C_0000,
                lays_out: Stock::jewels,
            },
            Self::Smuggler => &KeeperDef {
                name: "Black Market",
                trade: "No names, no questions",
                pays: |item| {
                    Some(match item.kind {
                        ItemKind::Valuable(_) => SMUGGLER_VALUABLE,
                        ItemKind::Amulet | ItemKind::Ring | ItemKind::Trinket => SMUGGLER_WORN,
                        _ => (1, SELL_DIVISOR),
                    })
                },
                refusal: "Not even the black market wants that",
                markup: SMUGGLER_MARKUP,
                salt: 0x424C_4143_4B00_0000,
                lays_out: black_market::laid_out,
            },
        }
    }

    /// What this keeper asks for `item`: its worth for a consumable, their
    /// markup times that for anything else.
    pub fn buy_price(self, item: &Item) -> u64 {
        if item.is_consumable() {
            value(item)
        } else {
            let (times, over) = self.def().markup;
            value(item).saturating_mul(times) / over.max(1)
        }
    }

    /// What this keeper asks for `item`, one of the goods in `stock`: what
    /// [`Keeper::buy_price`] says, or for a piece that is unidentified there
    /// a price that tells nothing of it; and that as they ask it of the
    /// race of `ch`.
    pub fn asks(self, ch: &Character, stock: &Stock, item: &Item) -> u64 {
        let price = if stock.is_unknown(item) {
            black_market::unknown_price(item)
        } else {
            self.buy_price(item)
        };
        price.saturating_mul(ch.race.def().shop_price) / 100
    }

    /// What this keeper pays for `item`, rounded down; `None` for what they
    /// will not take. Never more than anyone asks for it.
    pub fn sell_price(self, item: &Item) -> Option<u64> {
        let (share, of) = (self.def().pays)(item)?;
        Some(value(item).saturating_mul(share) / of.max(1))
    }

    /// [`Keeper::best_for_whom`] for anyone but a Thief.
    #[cfg(test)]
    pub fn best_for(item: &Item) -> (Keeper, u64) {
        Self::best_for_whom(item, false)
    }

    /// The keeper who pays most for `item`, and what they pay: where a
    /// thing is best sold by a Thief (`thief`), or by anyone else. Only
    /// those who would trade with them count.
    pub fn best_for_whom(item: &Item, thief: bool) -> (Keeper, u64) {
        let open = || {
            Self::ALL
                .into_iter()
                .filter(|&keeper| black_market::trades_with(keeper, thief))
        };
        let mut best = (open().next().unwrap_or(Keeper::Merchant), 0);
        for keeper in open() {
            if let Some(paid) = keeper.sell_price(item)
                && paid > best.1
            {
                best = (keeper, paid);
            }
        }
        best
    }

    /// This keeper's goods on the visit before `layer` (see
    /// [`Stock::for_visit`]).
    pub fn for_visit(
        self,
        seed: u64,
        layer: u32,
        who: impl Into<Wearer>,
        ids: &mut ItemIds,
    ) -> Stock {
        let (depth, who) = (first_floor(layer), who.into());
        let salt = STOCK_SALT ^ self.def().salt ^ who.class as u64;
        let mut rng = Rng::for_floor(seed, depth, salt);
        (self.def().lays_out)(&mut rng, depth, who, ids)
    }

    /// This keeper's goods on a visit by waystone from the floor at `from`
    /// (see [`Stock::for_call`]).
    pub fn for_call(
        self,
        seed: u64,
        from: u32,
        who: impl Into<Wearer>,
        ids: &mut ItemIds,
    ) -> Stock {
        let (from, who) = (from.max(1), who.into());
        let layer = (from - 1) / crate::run::FLOORS_PER_LAYER + 1;
        let salt = STOCK_SALT ^ CALL_SALT ^ self.def().salt ^ who.class as u64;
        let mut rng = Rng::for_floor(seed, from, salt);
        (self.def().lays_out)(&mut rng, first_floor(layer), who, ids)
    }

    /// Buys the `index`th of this keeper's goods (see [`buy`]), for coin or
    /// for one who barters with treasure too ([`Payment`]). Treasure handed
    /// over joins the keeper's goods, and the room it leaves in the pack is
    /// there for what was bought.
    pub fn buy(
        self,
        ch: &mut Character,
        stock: &mut Stock,
        index: usize,
    ) -> Result<Place, TradeError> {
        let item = stock.items.get(index).ok_or(TradeError::Nothing)?;
        let price = self.asks(ch, stock, item);
        let payment = Payment::of(ch, price).ok_or(TradeError::CannotAfford)?;
        // Tried on a copy, so nothing changes hands if there is no room.
        let mut inventory = ch.inventory.clone();
        let handed: Vec<Item> = payment
            .pieces
            .iter()
            .filter_map(|&place| inventory.take(place).ok())
            .collect();
        let place =
            crate::ground::stow(&mut inventory, item.clone()).map_err(|_| TradeError::PackFull)?;
        let bought = stock.items.remove(index);
        stock.unknown.retain(|&id| id != bought.id);
        stock.items.extend(handed);
        ch.inventory = inventory;
        ch.currency = ch.currency.saturating_sub(payment.coin);
        Ok(place)
    }

    /// Buys back the `index`th of what this keeper was sold, for what they
    /// paid. Coin only: treasure counts for more across the counter than it
    /// sells for, so one who barters could otherwise sell a piece and have
    /// it back for one worth half as much. Nothing changes if it fails.
    pub fn buy_back(
        self,
        ch: &mut Character,
        stock: &mut Stock,
        index: usize,
    ) -> Result<Place, TradeError> {
        let item = stock.sold.get(index).ok_or(TradeError::Nothing)?;
        let price = self.sell_price(item).ok_or(TradeError::Nothing)?;
        let left = ch
            .currency
            .checked_sub(price)
            .ok_or(TradeError::CannotAfford)?;
        let place = crate::ground::stow(&mut ch.inventory, item.clone())
            .map_err(|_| TradeError::PackFull)?;
        stock.sold.remove(index);
        ch.currency = left;
        Ok(place)
    }

    /// Sells what is at `place` to this keeper (see [`sell`]). What they
    /// will not take stays where it was.
    pub fn sell(
        self,
        ch: &mut Character,
        stock: &mut Stock,
        place: Place,
    ) -> Result<u64, TradeError> {
        let item = ch.inventory.get(place).ok_or(TradeError::Nothing)?;
        let paid = self.sell_price(item).ok_or(TradeError::NotWanted(self))?;
        let item = ch.inventory.take(place).map_err(|_| TradeError::Nothing)?;
        ch.currency = ch.currency.saturating_add(paid);
        stock.sold.insert(0, item);
        Ok(paid)
    }
}

/// The share of a valuable's worth the jeweller pays: half, four times
/// what the merchant gives.
pub const JEWELLER_VALUABLE: (u64, u64) = (1, 2);
/// The share of a ring's, an amulet's or a trinket's worth the jeweller
/// pays: a quarter, twice what the merchant gives. A boss's trophy is not
/// the jeweller's trade: the merchant knows its collector.
pub const JEWELLER_WORN: (u64, u64) = (1, 4);
/// What the black market pays for a valuable and for worn jewellery: a
/// little less than the jeweller, who will not deal with a Thief. For
/// anything else, what the merchant would.
pub const SMUGGLER_VALUABLE: (u64, u64) = (2, 5);
pub const SMUGGLER_WORN: (u64, u64) = (1, 5);
/// What the black market asks for gear: one and a half times its worth,
/// three quarters of what the honest ask.
pub const SMUGGLER_MARKUP: (u64, u64) = (3, 2);
/// How many pieces of worn jewellery the jeweller lays out before each
/// layer ([`layer_row`]).
const JEWELLER_PIECES: [usize; 5] = [9, 9, 12, 12, 15];
/// The rarity weights of the merchant's gear, and of what the black market
/// has identified: a row for each layer ahead ([`layer_row`]), each in
/// [`Rarity::ALL`]'s order.
pub const GEAR_RARITY: [[f32; 5]; 5] = [
    [60.0, 32.0, 8.0, 0.0, 0.0],
    [45.0, 35.0, 17.0, 3.0, 0.0],
    [28.0, 36.0, 27.0, 8.0, 1.0],
    [14.0, 32.0, 36.0, 15.0, 3.0],
    [5.0, 25.0, 40.0, 23.0, 7.0],
];
/// The jeweller's rarity weights, laid out as [`GEAR_RARITY`]: nothing
/// common, and a legendary from the second layer on.
const JEWELLER_RARITY: [[f32; 5]; 5] = [
    [0.0, 45.0, 40.0, 15.0, 0.0],
    [0.0, 32.0, 44.0, 22.0, 2.0],
    [0.0, 20.0, 44.0, 31.0, 5.0],
    [0.0, 10.0, 40.0, 40.0, 10.0],
    [0.0, 0.0, 35.0, 47.0, 18.0],
];

/// The row of the tables above for goods made for `depth`: one for each
/// layer, the fifth's for every layer below it too.
pub fn layer_row(depth: u32) -> usize {
    crate::rest::layer_of(depth).min(5) as usize - 1
}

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
/// The plain tools that light the dark, the same on every floor: a torch is
/// had for about a potion and a half (twice its worth, as gear is), a
/// lantern for a quarter of what a first layer leaves to spend once its
/// training and potions are bought (see
/// `a_lantern_is_in_reach_after_the_first_layer_but_not_for_nothing`).
pub const TORCH_WORTH: u64 = 10;
pub const LANTERN_WORTH: u64 = 75;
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
        // A tool has no rarity or bonuses to count.
        ItemKind::OffHand {
            kind: crate::items::OffHandKind::Torch,
            ..
        } => return TORCH_WORTH,
        ItemKind::Lantern => return LANTERN_WORTH,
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
        // Its kind's worth times its rarity's own for valuables, and
        // nothing else: it carries no bonus.
        ItemKind::Valuable(what) => {
            return what
                .def()
                .worth
                .saturating_mul(item.rarity.def().valuable_worth);
        }
        // A consumable is always common and has no bonuses (see
        // [`crate::items::ConsumableDef::worth`]).
        ItemKind::Consumable(what) => return what.def().worth,
    };
    let bonus: u64 = Attribute::ALL
        .iter()
        .map(|&a| u64::try_from(item.bonuses.get(a)).unwrap_or(0))
        .fold(0, u64::saturating_add);
    // A modifier is worth the bonus it took the place of.
    let modifiers = crate::loot::mean_bonus(item.rarity, item.item_level)
        * item.modifiers.len() as f32
        * BONUS_WORTH as f32;
    kind.saturating_mul(item.rarity.def().worth)
        .saturating_add(bonus.saturating_mul(BONUS_WORTH))
        .saturating_add(modifiers.round() as u64)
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
#[cfg(test)]
pub fn buy_price(item: &Item) -> u64 {
    Keeper::Merchant.buy_price(item)
}

/// What the merchant pays for `item`. Never more than [`buy_price`].
#[cfg(test)]
pub fn sell_price(item: &Item) -> u64 {
    Keeper::Merchant.sell_price(item).unwrap_or(0)
}

/// The most waystones the merchant lays out for a visit. There is always at
/// least one.
pub const WAYSTONES: usize = 3;

#[cfg(test)]
fn is_waystone(item: &Item) -> bool {
    item.kind == ItemKind::Consumable(crate::items::Consumable::Waystone)
}

/// What the merchant has for sale on one visit to [Town].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stock {
    pub items: Vec<Item>,
    /// Which of them are unidentified: shown by kind and make only until
    /// they are bought ([`crate::black_market`]). None but at the black
    /// market.
    pub unknown: Vec<ItemId>,
    /// What the player has sold here this visit, the latest first, to be
    /// bought back ([`Keeper::buy_back`]). Never among `items`.
    pub sold: Vec<Item>,
}

/// Salts the merchant's stream so it never lines up with a floor's.
const STOCK_SALT: u64 = 0x5709_C0DE;
/// Tells the goods of a visit by waystone from the ones laid out before
/// the layer.
const CALL_SALT: u64 = 0xCA11_ED00_0000;
/// Tells the roll for how many waystones from the rest of the goods'.
const WAYSTONE_SALT: u64 = 0x5703_4E00_0000;
/// Tells the roll for the consumables anyone can use ([`FOR_ANYONE`]) from
/// the rest of the goods', here and at the black market.
pub(crate) const ANYONE_SALT: u64 = 0xF0_4A11_0000;

impl Stock {
    /// `items`, every one of them known for what it is.
    pub fn of(items: Vec<Item>) -> Stock {
        Stock {
            items,
            ..Stock::default()
        }
    }

    /// Whether `item`, one of the goods, is unidentified.
    pub fn is_unknown(&self, item: &Item) -> bool {
        self.unknown.contains(&item.id)
    }

    /// How many waystones are among the goods.
    #[cfg(test)]
    fn waystones(&self) -> usize {
        self.items.iter().filter(|i| is_waystone(i)).count()
    }

    /// `item`, one of the goods, as the buyer sees it.
    pub fn shown<'a>(&self, item: &'a Item) -> Cow<'a, Item> {
        if self.is_unknown(item) {
            Cow::Owned(black_market::masked(item))
        } else {
            Cow::Borrowed(item)
        }
    }

    /// The merchant's goods on the visit before `layer` (1 before the first
    /// descent of a run), for a character of `class`. The same seed, layer
    /// and class always give the same goods; each takes its id from `ids`.
    ///
    /// Consumables first: three to five health potions, two to four mana
    /// potions for a Mage (now and then one for anyone else), a sight elixir
    /// one visit in two, one to three waystones, one to three Fighter's
    /// Tonics, and one or two each of three of the frost flask, the barbed
    /// oil, the black candle and the floor chart. Then a torch and a
    /// lantern, on every visit for every class and at the same price
    /// however deep (20 and 150 coin).
    /// Then twelve to twenty pieces of gear made for the first floor
    /// of `layer`, for the class, more the deeper: three to five of its
    /// weapons, its off-hand piece (for the Ranger, whose bow leaves no hand
    /// for one, a quiver), a cloak, five to nine pieces of armour, one for
    /// every slot before a second for any, and two to four rings, amulets
    /// and trinkets. How rare they are goes by the layer too
    /// ([`GEAR_RARITY`]).
    #[cfg(test)]
    pub fn for_visit(seed: u64, layer: u32, who: impl Into<Wearer>, ids: &mut ItemIds) -> Stock {
        Keeper::Merchant.for_visit(seed, layer, who, ids)
    }

    /// What the merchant has on a visit by waystone from the floor at
    /// `from` (spec 4.1c): goods of the same sorts and the same make as
    /// [`Stock::for_visit`] lays out before that floor's layer, but that
    /// visit's own, so what was bought before the layer is not there to
    /// buy again. The same seed, floor and class always give the same.
    #[cfg(test)]
    pub fn for_call(seed: u64, from: u32, who: impl Into<Wearer>, ids: &mut ItemIds) -> Stock {
        Keeper::Merchant.for_call(seed, from, who, ids)
    }

    /// The jeweller's goods, rolled from `rng` and made for `depth`:
    /// [`JEWELLER_PIECES`] rings, amulets and trinkets, as many of each
    /// sort, never common ([`JEWELLER_RARITY`]). The jeweller is where coin
    /// from a good haul of valuables goes.
    fn jewels(rng: &mut Rng, depth: u32, who: Wearer, ids: &mut ItemIds) -> Stock {
        let mut smith = Smith::new(rng, ids, who, depth);
        let kinds = [ItemKind::Ring, ItemKind::Amulet, ItemKind::Trinket];
        let row = layer_row(depth);
        let items = (0..JEWELLER_PIECES[row])
            .map(|i| {
                let rarity = Rarity::ALL[smith.rng.weighted(&JEWELLER_RARITY[row])];
                smith.jewel(kinds[i % kinds.len()], rarity)
            })
            .collect();
        Stock::of(items)
    }

    /// The goods themselves, rolled from `rng` and made for `depth`.
    fn laid_out(rng: &mut Rng, depth: u32, who: Wearer, ids: &mut ItemIds) -> Stock {
        let class: Class = who.kin();
        // How many waystones is a roll apart, so the rest of the goods come
        // out as they did before they were sold, and what gear there is has
        // no say in it.
        let stones =
            Rng::for_floor(rng.clone().next_u64(), depth, WAYSTONE_SALT).int(1, WAYSTONES as u32);
        // And so are the consumables for anyone.
        let mut apart = Rng::for_floor(rng.clone().next_u64(), depth, ANYONE_SALT);
        let mut smith = Smith::new(rng, ids, who, depth);
        let mut items = Vec::new();

        for _ in 0..smith.rng.int(3, 5) {
            items.push(smith.health_potion());
        }
        let mana = if class.def().spends_mana {
            smith.rng.int(2, 4)
        } else {
            u32::from(smith.rng.chance(0.3))
        };
        for _ in 0..mana {
            items.push(smith.mana_potion());
        }
        if smith.rng.chance(0.5) {
            items.push(smith.sight_elixir());
        }
        for _ in 0..stones {
            items.push(smith.waystone());
        }
        let [tonic, mut others @ ..] = FOR_ANYONE;
        for _ in 0..apart.int(1, 3) {
            items.push(tonic(&mut smith));
        }
        apart.shuffle(&mut others);
        for make in &others[..3] {
            for _ in 0..apart.int(1, 2) {
                items.push(make(&mut smith));
            }
        }
        // The lights, on every visit: nothing is rolled for them, so the
        // rest of the goods come out as they did before they were sold.
        items.push(smith.torch());
        items.push(smith.lantern());

        // More of the gear, and rarer, the deeper the layer.
        let row = layer_row(depth);
        let rarity = |smith: &mut Smith<'_>| Rarity::ALL[smith.rng.weighted(&GEAR_RARITY[row])];
        // The weapons it keeps for the class are the ones it fights with,
        // and none for one who may take up none.
        let weapons = who.weapons();
        for _ in 0..if who.armed { 3 + row / 2 } else { 0 } {
            let kind = *smith.rng.pick(&weapons);
            let r = rarity(&mut smith);
            items.push(smith.weapon(kind, r));
        }
        // The off-hand piece; for a class with no hand free for one, what
        // else it wears on its back (the Ranger's quiver), or with nothing
        // else, one more ring, amulet or trinket.
        let spare = class.def().backs.iter().find(|&&b| b != BackKind::Cloak);
        let mut jewels = 2 + row / 2;
        match (class_off_hand(class), spare) {
            (Some(kind), _) => {
                let r = rarity(&mut smith);
                items.push(smith.off_hand(kind, r));
            }
            (None, Some(&back)) => {
                let r = rarity(&mut smith);
                items.push(smith.back(back, r));
            }
            (None, None) => jewels += 1,
        }
        let r = rarity(&mut smith);
        items.push(smith.back(BackKind::Cloak, r));
        let mut slots = Slot::ARMOUR;
        smith.rng.shuffle(&mut slots);
        // Every slot once before any comes round again.
        for slot in slots.into_iter().cycle().take(5 + row) {
            let r = rarity(&mut smith);
            items.push(smith.armour(slot, r));
        }
        for _ in 0..jewels {
            let kind = *smith
                .rng
                .pick(&[ItemKind::Ring, ItemKind::Amulet, ItemKind::Trinket]);
            let r = rarity(&mut smith);
            items.push(smith.jewel(kind, r));
        }
        Stock::of(items)
    }
}

/// The depth of the first floor of `layer` (1 is the first layer).
fn first_floor(layer: u32) -> u32 {
    (layer.max(1) - 1)
        .saturating_mul(crate::run::FLOORS_PER_LAYER)
        .saturating_add(1)
}

/// Why a trade did not happen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TradeError {
    /// Not enough coin, or treasure for one who pays in it.
    CannotAfford,
    /// No room in the pack (or on the belt) for it.
    PackFull,
    /// Nothing there to buy or sell.
    Nothing,
    /// This keeper does not buy such a thing.
    NotWanted(Keeper),
}

impl TradeError {
    /// A line for the player.
    pub fn message(self) -> &'static str {
        match self {
            TradeError::CannotAfford => "Not enough coin",
            TradeError::PackFull => "No room to carry it",
            TradeError::Nothing => "Nothing there",
            TradeError::NotWanted(keeper) => keeper.def().refusal,
        }
    }
}

/// Buys the `index`th of the merchant's goods: takes its price from the
/// character's currency and puts it in their pack (a potion on the belt if
/// there is room). Says where it went. Nothing changes if it fails.
#[cfg(test)]
pub fn buy(ch: &mut Character, stock: &mut Stock, index: usize) -> Result<Place, TradeError> {
    Keeper::Merchant.buy(ch, stock, index)
}

/// Sells what is at `place` in the character's inventory: it goes to
/// [`Stock::sold`] and its price is added to the character's currency.
/// Returns the coin paid. Nothing changes if it fails.
///
/// Worn gear can be sold too; the world brings the fight in line after.
#[cfg(test)]
pub fn sell(ch: &mut Character, stock: &mut Stock, place: Place) -> Result<u64, TradeError> {
    Keeper::Merchant.sell(ch, stock, place)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        items::{Attributes, BACKPACK_SIZE, BELT_SIZE, Consumable, WeaponKind},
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
            modifiers: Vec::new(),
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
            for place in (0..BELT_SIZE).map(Place::Belt) {
                let there = ch.inventory.get(place).cloned();
                let more = there.unwrap_or(consumable(Consumable::HealthPotion(45), 1));
                while ch.inventory.restore(place, more.clone()) {}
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
            TROPHY_WORTH * Rarity::Legendary.def().worth + points * BONUS_WORTH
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
        // One sold can be had back like anything else, for what it fetched.
        let mut ch = shopper(0);
        let t = loot::trophy(Class::Ranger, 5, &mut Rng::new(2), &mut ItemIds::new());
        let at = ch.inventory.add(t.clone()).unwrap();
        let mut stock = Stock::default();
        assert_eq!(sell(&mut ch, &mut stock, at), Ok(sell_price(&t)));
        assert_eq!(stock.sold, vec![t.clone()]);
        ch.currency = sell_price(&t) - 1;
        assert_eq!(
            Keeper::Merchant.buy_back(&mut ch, &mut stock, 0),
            Err(TradeError::CannotAfford)
        );
    }

    #[test]
    fn the_merchant_lays_out_one_to_three_waystones_on_every_visit() {
        let mut ids = ItemIds::new();
        let mut seen = [0; WAYSTONES + 1];
        for class in Class::ALL {
            for layer in 1..=8 {
                for seed in 0..40 {
                    let first = first_floor(layer);
                    for stock in [
                        Stock::for_visit(seed, layer, class, &mut ids),
                        Stock::for_call(seed, first + 2, class, &mut ids),
                    ] {
                        let n = stock.waystones();
                        assert!(
                            (1..=WAYSTONES).contains(&n),
                            "{class:?} layer {layer} seed {seed}: {n}"
                        );
                        seen[n] += 1;
                        // Made for the layer like the rest, at their worth.
                        for stone in stock.items.iter().filter(|i| is_waystone(i)) {
                            assert_eq!(stone.item_level, first);
                            assert_eq!(buy_price(stone), value(stone));
                        }
                    }
                }
            }
        }
        // Each number about as often as the others.
        let visits: usize = seen.iter().sum();
        assert!(seen[1..].iter().all(|n| n * 4 > visits), "{seen:?}");
        // Nobody else in town sells them.
        for keeper in [Keeper::Jeweller, Keeper::Smuggler] {
            for seed in 0..40 {
                let stock = keeper.for_visit(seed, 1, Class::Rogue, &mut ids);
                assert_eq!(stock.waystones(), 0, "{keeper:?}");
            }
        }
    }

    #[test]
    fn what_is_sold_comes_back_for_what_it_fetched_at_every_keeper() {
        for keeper in Keeper::ALL {
            let mut ids = ItemIds::new();
            let mut rng = Rng::new(6);
            let mut smith = Smith::new(&mut rng, &mut ids, Class::Rogue, 7);
            let wares = [
                smith.jewel(ItemKind::Ring, Rarity::Epic),
                smith.valuable_of(crate::items::Valuable::Goblet, Rarity::Rare),
                smith.weapon(WeaponKind::Dagger, Rarity::Legendary),
                smith.waystone(),
            ];
            let mut stock = keeper.for_visit(4, 2, Class::Rogue, &mut ids);
            let goods = stock.items.clone();
            let mut ch = shopper(50);
            let mut paid = Vec::new();
            for it in wares {
                if keeper.sell_price(&it).is_some() {
                    let at = ch.inventory.add(it.clone()).unwrap();
                    let coin = keeper.sell(&mut ch, &mut stock, at).unwrap();
                    // The latest first, and never among the keeper's own.
                    assert_eq!(stock.sold[0], it);
                    assert_eq!(stock.items, goods);
                    paid.push(coin);
                }
            }
            assert!(paid.len() >= 2, "{keeper:?}");
            assert_eq!(ch.currency, 50 + paid.iter().sum::<u64>());
            while let Some(coin) = paid.pop() {
                let (had, it) = (ch.currency, stock.sold[0].clone());
                let at = keeper.buy_back(&mut ch, &mut stock, 0).unwrap();
                assert_eq!(ch.inventory.get(at), Some(&it));
                assert_eq!(ch.currency, had - coin);
            }
            assert_eq!(ch.currency, 50, "{keeper:?}: nothing made or lost");
            assert!(stock.sold.is_empty());
            assert_eq!(stock.items, goods);
        }
    }

    #[test]
    fn a_failed_buying_back_changes_nothing() {
        use crate::items::Valuable;
        let mut ids = ItemIds::new();
        let mut rng = Rng::new(6);
        let mut smith = Smith::new(&mut rng, &mut ids, Class::Rogue, 7);
        let blade = smith.weapon(WeaponKind::Dagger, Rarity::Epic);
        let circlet = smith.valuable_of(Valuable::Circlet, Rarity::Legendary);
        let keeper = Keeper::Merchant;
        let price = sell_price(&blade);
        let mut stock = Stock {
            sold: vec![blade],
            ..Stock::default()
        };
        let mut refused = |ch: &mut Character, index: usize, why: TradeError| {
            let before = (ch.clone(), stock.clone());
            assert_eq!(keeper.buy_back(ch, &mut stock, index), Err(why));
            assert_eq!((ch.clone(), stock.clone()), before);
        };
        // A coin short; and treasure is no help, even to one who barters.
        let mut ch = Character::new("Test", Class::Rogue);
        ch.run_trait = Some(crate::traits::Trait::Barter);
        ch.currency = price - 1;
        ch.inventory.add(circlet).unwrap();
        refused(&mut ch, 0, TradeError::CannotAfford);
        // Nothing there.
        ch.currency = price;
        refused(&mut ch, 1, TradeError::Nothing);
        // No room.
        fill(&mut ch, true);
        refused(&mut ch, 0, TradeError::PackFull);
    }

    #[test]
    fn a_waystone_sells_for_an_eighth_and_can_be_bought_back() {
        // One found on the first floor sells for an eighth of its worth.
        let stone = consumable(Consumable::Waystone, 1);
        assert_eq!(value(&stone), Consumable::Waystone.def().worth);
        assert_eq!(sell_price(&stone), 7);
        assert_eq!(buy_price(&stone), Consumable::Waystone.def().worth);
        let mut ch = shopper(0);
        let at = ch.inventory.add(stone.clone()).unwrap();
        let mut stock = Stock::default();
        assert_eq!(sell(&mut ch, &mut stock, at), Ok(7));
        assert_eq!(ch.currency, 7);
        assert_eq!(stock.sold, vec![stone]);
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
            // A waystone is worth two elixirs.
            let waystone = value(&consumable(Consumable::Waystone, level));
            assert_eq!(waystone, 2 * sight, "level {level}");
            // (A torch is a plain tool, and cheap.)
            // (And a valuable is not gear: a pewter brooch is worth what
            // it is worth.)
            for gear in real_items()
                .iter()
                .filter(|i| !i.is_consumable() && i.light().is_none() && !i.is_valuable())
            {
                let common = Item {
                    rarity: Rarity::Common,
                    bonuses: Attributes::ZERO,
                    item_level: level,
                    enchants: Vec::new(),
                    modifiers: Vec::new(),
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
    fn a_consumable_for_anyone_costs_its_worth_and_sells_for_an_eighth() {
        for (what, worth) in [
            (Consumable::FightersTonic, 10),
            (Consumable::FrostFlask, 22),
            (Consumable::BarbedOil, 20),
            (Consumable::BlackCandle, 35),
            (Consumable::FloorChart, 35),
        ] {
            for keeper in [Keeper::Merchant, Keeper::Smuggler] {
                // Twice as much on the sixth floor.
                for (level, asked) in [(1, worth), (6, 2 * worth)] {
                    let it = consumable(what, level);
                    assert_eq!(keeper.buy_price(&it), asked, "{what:?}");
                    assert_eq!(keeper.sell_price(&it), Some(asked / 8), "{what:?}");
                }
            }
        }
    }

    #[test]
    fn what_the_keepers_sell_carries_the_enchants_its_rarity_gives() {
        let mut ids = ItemIds::new();
        for keeper in Keeper::ALL {
            for class in Class::ALL {
                for layer in 1..=6 {
                    for seed in 0..20 {
                        for it in keeper.for_visit(seed, layer, class, &mut ids).items {
                            let want = it.rarity.def().enchants;
                            assert_eq!(it.enchants.len(), want, "{}", it.name);
                        }
                    }
                }
            }
        }
    }

    /// The pieces of gear in `stock`, but for what is unidentified: that has
    /// odds of its own.
    fn known_gear(stock: &Stock) -> impl Iterator<Item = &Item> {
        stock
            .items
            .iter()
            .filter(|i| !i.is_consumable() && i.light().is_none() && !stock.is_unknown(i))
    }

    #[test]
    fn the_deeper_the_layer_the_more_and_the_rarer_the_goods() {
        let mut ids = ItemIds::new();
        for (keeper, table, pieces) in [
            (Keeper::Merchant, GEAR_RARITY, [12, 13, 16, 17, 20]),
            (Keeper::Jeweller, JEWELLER_RARITY, [9, 9, 12, 12, 15]),
            // Less the four unidentified.
            (Keeper::Smuggler, GEAR_RARITY, [8, 10, 12, 14, 16]),
        ] {
            // The ninth layer's goods are as the fifth's.
            for (layer, row) in [(1, 0), (2, 1), (3, 2), (4, 3), (5, 4), (9, 4)] {
                let mut counts = [0u32; 5];
                for class in Class::ALL {
                    for seed in 0..100 {
                        // On a visit by waystone from the layer's last floor
                        // as on the one before it.
                        for stock in [
                            keeper.for_visit(seed, layer, class, &mut ids),
                            keeper.for_call(seed, layer * 5, class, &mut ids),
                        ] {
                            let at = format!("{keeper:?} {class:?} layer {layer} seed {seed}");
                            assert_eq!(known_gear(&stock).count(), pieces[row], "{at}");
                            for it in known_gear(&stock) {
                                counts[it.rarity as usize] += 1;
                            }
                        }
                    }
                }
                let total = counts.iter().sum::<u32>() as f32;
                for (n, weight) in counts.into_iter().zip(table[row]) {
                    let share = 100.0 * n as f32 / total;
                    assert_eq!(n == 0, weight == 0.0, "{keeper:?} layer {layer}");
                    assert!(
                        (share - weight).abs() < 2.0,
                        "{keeper:?} layer {layer}: {share} in 100 for {weight}"
                    );
                }
            }
        }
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
                    assert_eq!(before - ch.currency, buy_price(&stock.sold[0]) - paid);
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
    fn a_visit_by_waystone_has_goods_of_its_own_made_for_the_layer() {
        let called = |seed, from, class| Stock::for_call(seed, from, class, &mut ItemIds::new());
        let before = |seed, layer, class| Stock::for_visit(seed, layer, class, &mut ItemIds::new());
        for class in Class::ALL {
            for from in 1..=12u32 {
                let layer = (from - 1) / crate::run::FLOORS_PER_LAYER + 1;
                let goods = called(9, from, class);
                assert_eq!(goods, called(9, from, class), "the same each time");
                assert_ne!(goods, called(10, from, class));
                assert_ne!(goods, called(9, from + 1, class));
                // Not what was laid out before the layer, on its first
                // floor or any other.
                assert_ne!(goods, before(9, layer, class), "{class:?} from {from}");
                // But no better made: for the layer's first floor (the
                // lights are the same anywhere).
                let first = (layer - 1) * crate::run::FLOORS_PER_LAYER + 1;
                assert!(
                    goods
                        .items
                        .iter()
                        .all(|it| it.item_level == first || it.light().is_some())
                );
                assert_eq!(
                    goods.items.iter().filter(|it| it.light().is_some()).count(),
                    2
                );
                assert!(goods.items.iter().any(|it| it.is_consumable()));
                assert!(goods.items.iter().any(|it| !it.is_consumable()));
            }
        }
        assert_eq!(called(9, 0, Class::Mage), called(9, 1, Class::Mage));
    }

    #[test]
    fn the_stall_holds_consumables_and_a_spread_of_gear() {
        const OTHERS: [Consumable; 4] = [
            Consumable::FrostFlask,
            Consumable::BarbedOil,
            Consumable::BlackCandle,
            Consumable::FloorChart,
        ];
        let (mut tonics_seen, mut others_seen) = ([0; 3], [[0; 3]; 4]);
        let mut elixirs = 0;
        for class in Class::ALL {
            for layer in 1..=5u32 {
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
                    if class.def().spends_mana {
                        assert!((2..=4).contains(&mana));
                    } else {
                        assert!(mana <= 1);
                    }
                    assert!(sight <= 1);
                    elixirs += sight;
                    let stones = stock.waystones();
                    // Tonics always, and one or two of all the others for
                    // anyone but one.
                    let of = |what| count(&|i| i.kind == ItemKind::Consumable(what));
                    let tonics = of(Consumable::FightersTonic);
                    assert!((1..=3).contains(&tonics));
                    tonics_seen[tonics - 1] += 1;
                    let others = OTHERS.map(of);
                    assert!(others.iter().all(|&n| n <= 2), "{others:?}");
                    assert_eq!(others.iter().filter(|&&n| n == 0).count(), 1);
                    for (seen, n) in others_seen.iter_mut().zip(others) {
                        seen[n] += 1;
                    }
                    let anyone = tonics + others.iter().sum::<usize>();
                    // Consumables come first, then a torch and a lantern,
                    // plain and at their fixed prices whatever the layer.
                    let consumables = health + mana + sight + stones + anyone;
                    let first_gear = stock.items.iter().position(|i| !i.is_consumable()).unwrap();
                    assert_eq!(first_gear, consumables);
                    let [torch, lantern] =
                        [&stock.items[consumables], &stock.items[consumables + 1]];
                    assert_eq!(torch.light(), Some(crate::items::LightSource::Torch));
                    assert_eq!(lantern.light(), Some(crate::items::LightSource::Lantern));
                    for (it, price) in [(torch, 2 * TORCH_WORTH), (lantern, 2 * LANTERN_WORTH)] {
                        assert_eq!(buy_price(it), price, "{}", it.name);
                        assert_eq!((it.rarity, it.item_level), (Rarity::Common, 1));
                        assert!(it.bonuses.is_zero() && it.enchants.is_empty());
                    }

                    let mut armour = [0; Slot::ALL.len()];
                    let (mut weapons, mut off_hands, mut jewels) = (0, 0, 0);
                    let (mut cloaks, mut quivers) = (0, 0);
                    for it in known_gear(&stock) {
                        match it.kind {
                            ItemKind::Weapon { kind, .. } => {
                                assert!(WeaponKind::of_class(class).contains(&kind));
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
                            ItemKind::Armour { slot, .. } => armour[slot.index()] += 1,
                            _ => jewels += 1,
                        }
                    }
                    // A quiver stands in for the off-hand piece a bow
                    // leaves no hand for, and for the Monk, whose staff
                    // leaves none either and who wears nothing on the back
                    // but a cloak, a second ring, amulet or trinket.
                    let ranger = usize::from(class == Class::Ranger);
                    let monk = usize::from(class == Class::Monk);
                    let (w, a, j) =
                        [(3, 5, 2), (3, 6, 2), (4, 7, 3), (4, 8, 3), (5, 9, 4)][layer as usize - 1];
                    assert_eq!((weapons, jewels, cloaks), (w, j + monk, 1));
                    assert_eq!((off_hands, quivers), (1 - ranger - monk, ranger));
                    // Every slot once before any twice.
                    assert_eq!(armour.iter().sum::<usize>(), a);
                    let worn = Slot::ARMOUR.map(|s| armour[s.index()]);
                    assert!(worn.iter().all(|&n| n == a / 7 || n == a.div_ceil(7)));
                    assert!(
                        stock
                            .items
                            .iter()
                            .filter(|i| i.light().is_none())
                            .all(|i| i.item_level == depth)
                    );
                    assert_eq!(stock.items.len(), consumables + 2 + w + 1 + 1 + a + j);
                }
            }
        }
        let visits = 5 * 100 * Class::ALL.len();
        // Each number of tonics as often as the others, and each of the
        // rest away one visit in four, and one or two of it evenly.
        let near = |n: usize, share: f32| (n as f32 / visits as f32 - share).abs() < 0.04;
        assert!(
            tonics_seen.iter().all(|&n| near(n, 1.0 / 3.0)),
            "{tonics_seen:?}"
        );
        for [none, one, two] in others_seen {
            assert!(near(none, 0.25) && near(one, 0.375) && near(two, 0.375));
        }
        // An elixir one visit in two, give or take a twelfth of the visits.
        assert!(
            (visits * 5 / 12..visits * 7 / 12).contains(&elixirs),
            "{elixirs}"
        );
    }

    #[test]
    fn the_merchant_keeps_no_weapon_for_one_who_takes_up_none() {
        let bare = Wearer {
            armed: false,
            ..Class::Monk.into()
        };
        for seed in 0..40 {
            for layer in 1..=3 {
                let armed = Stock::for_visit(seed, layer, Class::Monk, &mut ItemIds::new());
                let stock = Stock::for_visit(seed, layer, bare, &mut ItemIds::new());
                let weapons = |s: &Stock| {
                    s.items
                        .iter()
                        .filter(|i| matches!(i.kind, ItemKind::Weapon { .. }))
                        .count()
                };
                let kept = [3, 3, 4][layer as usize - 1];
                assert_eq!((weapons(&armed), weapons(&stock)), (kept, 0));
                // The rest of the stall as it was, and nothing in their place.
                assert_eq!(stock.items.len() + kept, armed.items.len());
            }
        }
        // As a character with Ironfist is.
        let mut ch = Character::new("Test", Class::Monk);
        ch.race = crate::races::Race::Elf;
        ch.run_trait = Some(crate::traits::Trait::Ironfist);
        assert_eq!(Wearer::of(&ch), bare);
        ch.run_trait = None;
        assert_eq!(Wearer::of(&ch), Class::Monk.into());
    }

    #[test]
    fn the_merchant_keeps_an_apprentice_s_own_weapon_and_only_what_they_may_wear() {
        use crate::{gear::Base, items::AttackKind, traits::Trait};
        let class = Class::Apprentice;
        for t in [None, Some(Trait::WellDisciplined)] {
            for &own in crate::traits::specialties(class, t) {
                let who = Wearer::picked(class, t, Some(own));
                let mut ch = Character::new("Test", class);
                (ch.run_trait, ch.specialty) = (t, Some(own));
                ch.race = crate::races::Race::Elf;
                assert_eq!(Wearer::of(&ch), who);
                let mut mana = 0;
                for seed in 0..40 {
                    for item in Stock::for_visit(seed, 2, who, &mut ItemIds::new()).items {
                        match item.kind {
                            ItemKind::Weapon { kind, .. } => assert_eq!(kind, own),
                            ItemKind::Consumable(Consumable::ManaPotion(_)) => mana += 1,
                            ItemKind::Armour { .. } if who.light => {
                                let make = Base::of_item(&item).unwrap().def().make.unwrap();
                                assert!(!make.is_heavy(), "{}", item.name);
                            }
                            _ => {}
                        }
                        assert_eq!(crate::traits::refuses(&ch, &item), None);
                    }
                }
                // Two to four a visit for one who casts, else one in three.
                assert_eq!(mana >= 80, own.attack() == AttackKind::Magic, "{own:?}");
            }
        }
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
    fn selling_pays_and_it_can_be_bought_back() {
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
        assert_eq!((stock.items.len(), &stock.sold), (n, &vec![wand]));
        // Into the pack, beside the torch the kit starts with.
        let back = Keeper::Merchant.buy_back(&mut ch, &mut stock, 0);
        assert_eq!(back, Ok(Place::Backpack(1)));
        assert_eq!(ch.currency, 0);
        // A full purse never overflows.
        ch.currency = u64::MAX;
        assert!(sell(&mut ch, &mut stock, Place::Backpack(1)).is_ok());
        assert_eq!(ch.currency, u64::MAX);
    }

    #[test]
    fn a_torch_and_a_lantern_sell_and_come_back_at_their_fixed_prices() {
        let mut ids = ItemIds::new();
        for depth in [1, 6, 40] {
            let mut stock = Stock::for_call(2, depth, Class::Ranger, &mut ids);
            let mut ch = shopper(0);
            for (which, worth) in [
                (crate::items::LightSource::Torch, TORCH_WORTH),
                (crate::items::LightSource::Lantern, LANTERN_WORTH),
            ] {
                let i = stock
                    .items
                    .iter()
                    .position(|it| it.light() == Some(which))
                    .unwrap_or_else(|| panic!("no {which:?} on the stall"));
                let it = stock.items[i].clone();
                // Worth the same on every floor: a plain tool, no richer for
                // the depth.
                assert_eq!(value(&it), worth, "{which:?} at {depth}");
                assert_eq!(buy_price(&it), GEAR_MARKUP * worth);
                ch.currency = buy_price(&it);
                let at = buy(&mut ch, &mut stock, i).unwrap();
                assert_eq!(ch.currency, 0);
                // It goes in the pack, not on the belt.
                assert!(matches!(at, Place::Backpack(_)), "{at:?}");
                let paid = sell(&mut ch, &mut stock, at).unwrap();
                assert_eq!(paid, worth / SELL_DIVISOR);
                assert_eq!(stock.sold.first(), Some(&it));
            }
        }
        // The merchant pays a coin for a torch, nine for a lantern.
        assert_eq!(
            (TORCH_WORTH / SELL_DIVISOR, LANTERN_WORTH / SELL_DIVISOR),
            (1, 9)
        );
    }
}

/// What a layer pays and what [Town] costs, over real floors: the coin, the
/// loot to sell, the training and the merchant's gear against each other.
#[cfg(test)]
pub(crate) mod in_the_world {
    use super::*;
    use crate::{
        combat::Combat,
        growth::Deed,
        items::{Consumable, WeaponKind},
        loot::{self, Source},
        purse,
        run::{FLOORS_PER_LAYER, Run},
        training,
    };

    /// What clearing floors brings: coin, gear, valuables and experience.
    #[derive(Debug, Default)]
    struct Haul {
        coins: u64,
        gear: Vec<Item>,
        /// Jewellery that is only for selling: the jeweller's.
        valuables: Vec<Item>,
        xp: u64,
    }

    impl Haul {
        /// Puts away what a source gave: gear and valuables apart, and
        /// consumables used as they come.
        fn take(&mut self, items: Vec<Item>) {
            for item in items {
                if item.is_valuable() {
                    self.valuables.push(item);
                } else if !item.is_consumable() {
                    self.gear.push(item);
                }
            }
        }
    }

    /// Everything on the floor at `depth` slain, opened, found and smashed,
    /// with the streams the world rolls it from.
    fn clear_floor(
        seed: u64,
        depth: u32,
        who: impl Into<Wearer>,
        haul: &mut Haul,
        ids: &mut ItemIds,
    ) {
        let who: Wearer = who.into();
        let floor = Run::at_depth(seed, depth).generate_floor();
        let mut combat = Combat::new();
        combat.populate(&floor, seed);
        let mut found = |deed: Deed, key: u64, source: Option<Source>, ids: &mut ItemIds| {
            haul.coins += purse::coins(deed, depth, &mut purse::rng_for(seed, depth, key));
            haul.xp += deed.xp(depth);
            if let Some(source) = source {
                let mut rng = Rng::for_floor(seed, depth, key);
                let items = loot::roll(source, depth, who, &mut rng, ids);
                haul.take(items);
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
        // Smashed barrels, crates and urns hold no coin, but gear sometimes;
        // a coffer or a reliquary holds no coin either, but valuables.
        let torches = crate::torches::place(&floor, seed);
        for prop in crate::decor::place(&floor, &torches, seed).props {
            if let Some(source) = prop.kind.holds() {
                let mut rng = Rng::for_floor(seed, depth, prop.loot_seed);
                let items = loot::roll(source, depth, who, &mut rng, ids);
                haul.take(items);
            }
        }
    }

    /// Every floor of `layer` cleared.
    fn clear_layer(seed: u64, layer: u32, who: impl Into<Wearer>, ids: &mut ItemIds) -> Haul {
        let who: Wearer = who.into();
        let mut haul = Haul::default();
        let first = (layer - 1) * FLOORS_PER_LAYER + 1;
        for depth in first..first + FLOORS_PER_LAYER {
            clear_floor(seed, depth, who, &mut haul, ids);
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

    /// The price of the perks the trainer will teach `ch` that they have
    /// not learned, learning them all. The skills are weighed apart: they
    /// are a choice against the stall, not part of what a layer must pay, and
    /// so are the picks that come after the last of the perks.
    fn train_everything(ch: &mut Character) -> u64 {
        training::refresh(ch);
        let mut spent = 0;
        for (i, def) in training::catalogue(ch.class).iter().enumerate() {
            let all_learn = def.skill.is_none() && training::rival(ch.class, i).is_none();
            if all_learn && ch.perks[i].state == crate::items::PerkState::Trainable {
                ch.currency += def.price;
                training::train(ch, i).unwrap();
                spent += def.price;
            }
        }
        spent
    }

    /// One visit to [Town] after clearing `layer`, with `carried` coin
    /// left from the last: (what the layer paid in coin, what its loot
    /// sold for, what training cost, what three health potions cost, the
    /// merchant's gear prices, cheapest first, and what the lantern costs).
    struct Visit {
        coins: u64,
        /// What the layer's valuables fetch at the jeweller's and would at
        /// the merchant's, and how many there were. Coin on top of the
        /// rest: [`Visit::budget`] leaves it out.
        jewels: u64,
        jewels_at_merchant: u64,
        valuables: usize,
        /// The jeweller's prices, cheapest first.
        finery: Vec<u64>,
        sold: u64,
        sold_all: u64,
        training: u64,
        potions: u64,
        gear: Vec<u64>,
        lantern: u64,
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
        let mut haul = clear_layer(seed, layer, Wearer::of(ch), ids);
        haul.coins = (haul.coins as f64 * crate::traits::finds_coin(ch)) as u64;
        ch.gain_xp(haul.xp);
        let home = brought_home(&haul.gear);
        let stock = Stock::for_visit(seed, layer + 1, ch.class, ids);
        let potion = stock
            .items
            .iter()
            .find(|i| matches!(i.kind, ItemKind::Consumable(Consumable::HealthPotion(_))))
            .map(buy_price)
            .unwrap();
        // The torch and the lantern are not gear to weigh up, and are
        // priced apart.
        let mut gear: Vec<u64> = stock
            .items
            .iter()
            .filter(|i| !i.is_consumable() && i.light().is_none())
            .map(buy_price)
            .collect();
        gear.sort_unstable();
        let lantern = stock
            .items
            .iter()
            .find(|i| i.kind == ItemKind::Lantern)
            .map(buy_price)
            .unwrap();
        let jeweller = |i: &Item| Keeper::Jeweller.sell_price(i).unwrap_or(0);
        let mut finery: Vec<u64> = Keeper::Jeweller
            .for_visit(seed, layer + 1, ch.class, ids)
            .items
            .iter()
            .map(|i| Keeper::Jeweller.buy_price(i))
            .collect();
        finery.sort_unstable();
        Visit {
            coins: haul.coins,
            jewels: haul.valuables.iter().map(jeweller).sum(),
            jewels_at_merchant: haul.valuables.iter().map(sell_price).sum(),
            valuables: haul.valuables.len(),
            finery,
            sold: home.iter().map(|i| sell_price(i)).sum(),
            sold_all: haul.gear.iter().map(sell_price).sum(),
            training: train_everything(ch),
            potions: 3 * potion,
            gear,
            lantern,
        }
    }

    #[test]
    fn a_layer_s_valuables_are_a_good_find_at_the_jeweller_s_and_little_at_the_merchant_s() {
        // Coin on top of what the other tests here weigh (a visit's budget
        // leaves it out): a first layer's ten to twenty-five valuables
        // fetch about a third of the coin found again at the jeweller's,
        // and a quarter of that at the merchant's.
        let (mut jewels, mut coins, mut visits) = (0u64, 0u64, 0u32);
        let (mut more, mut fine) = (0usize, 0u32);
        for class in Class::ALL {
            for seed in 1..=12 {
                let mut ids = ItemIds::new();
                let mut ch = Character::new("Test", class);
                let v = visit(seed, 1, &mut ch, &mut ids);
                let at = format!("{class:?} seed {seed}");
                assert!((6..=30).contains(&v.valuables), "{at}: {}", v.valuables);
                assert!((150..=900).contains(&v.jewels), "{at}: {}", v.jewels);
                assert!(v.jewels < v.coins, "{at}: more than the coin found");
                // The merchant pays a quarter of what the jeweller does,
                // give or take the coins lost to rounding each down.
                let poor = v.jewels_at_merchant;
                assert!(poor * 4 <= v.jewels && poor * 6 > v.jewels, "{at}: {poor}");
                // Spent at the stall, it is a piece or two more of the
                // merchant's gear, three at the very most.
                let (without, _) = v.pieces(0).unwrap();
                let (with, _) = v.pieces(v.jewels).unwrap();
                assert!(with >= without && with <= without + 3, "{at}");
                // At the jeweller's, whose pieces are finer and dearer, it
                // never buys two, and by itself seldom one.
                assert_eq!(v.finery.len(), JEWELLER_PIECES[1]);
                assert!(v.jewels < v.finery[0] + v.finery[1], "{at}");
                fine += u32::from(v.jewels >= v.finery[0]);
                println!(
                    "{at}: {} valuables fetch {} ({poor} at the merchant's) against {} coin; \
                     pieces {without} to {with}; the jeweller asks {:?}",
                    v.valuables, v.jewels, v.coins, v.finery
                );
                jewels += v.jewels;
                coins += v.coins;
                more += with - without;
                visits += 1;
            }
        }
        let share = jewels as f32 / coins as f32;
        assert!((0.25..=0.45).contains(&share), "{share} of the coin found");
        let more = more as f32 / visits as f32;
        assert!((0.8..=2.0).contains(&more), "{more} more pieces a visit");
        assert!(
            fine * 4 <= visits,
            "{fine} of {visits} buy a piece of the jeweller's"
        );
    }

    #[test]
    fn the_jeweller_pays_for_jewellery_and_takes_nothing_else() {
        let mut ids = ItemIds::new();
        let mut rng = Rng::new(9);
        let mut smith = Smith::new(&mut rng, &mut ids, Class::Barbarian, 3);
        let brooch = smith.valuable_of(crate::items::Valuable::Brooch, Rarity::Rare);
        let ring = smith.jewel(ItemKind::Ring, Rarity::Rare);
        let sword = smith.weapon(WeaponKind::Sword, Rarity::Rare);
        let potion = smith.health_potion();
        let (jeweller, merchant) = (Keeper::Jeweller, Keeper::Merchant);
        // Half its worth for a valuable and a quarter for worn jewellery,
        // against the merchant's eighth for anything.
        assert_eq!(jeweller.sell_price(&brooch), Some(value(&brooch) / 2));
        assert_eq!(jeweller.sell_price(&ring), Some(value(&ring) / 4));
        assert_eq!(merchant.sell_price(&brooch), Some(value(&brooch) / 8));
        assert_eq!(jeweller.sell_price(&sword), None);
        assert_eq!(jeweller.sell_price(&potion), None);
        assert_eq!(Keeper::best_for(&brooch).0, jeweller);
        assert_eq!(Keeper::best_for(&ring).0, jeweller);
        assert_eq!(Keeper::best_for(&sword).0, merchant);
        // A trophy is not the jeweller's trade.
        let trophy = loot::trophy(Class::Ranger, 5, &mut Rng::new(1), &mut ItemIds::new());
        assert_eq!(jeweller.sell_price(&trophy), None);
        assert_eq!(Keeper::best_for(&trophy).0, merchant);
        // What is refused stays in the pack, and nothing is paid.
        let mut ch = Character::new("Test", Class::Barbarian);
        ch.currency = 10;
        let at = ch.inventory.add(sword.clone()).unwrap();
        let mut stock = Stock::default();
        assert_eq!(
            jeweller.sell(&mut ch, &mut stock, at),
            Err(TradeError::NotWanted(jeweller))
        );
        assert_eq!((ch.currency, stock.sold.len()), (10, 0));
        assert_eq!(ch.inventory.get(at), Some(&sword));
        // A valuable sells, and nothing is made by buying a thing from one
        // keeper to sell to another.
        let at = ch.inventory.add(brooch.clone()).unwrap();
        let paid = jeweller.sell(&mut ch, &mut stock, at).unwrap();
        assert_eq!(paid, value(&brooch) / 2);
        assert_eq!(stock.sold, [brooch.clone()]);
        for item in [&brooch, &ring, &sword, &potion, &trophy] {
            for seller in Keeper::ALL {
                for buyer in Keeper::ALL {
                    if let Some(paid) = buyer.sell_price(item) {
                        assert!(paid < seller.buy_price(item), "{}", item.name);
                    }
                }
            }
        }
    }

    #[test]
    fn the_jeweller_lays_out_finer_jewellery_than_the_merchant_has() {
        for class in Class::ALL {
            for layer in 1..=5 {
                let mut ids = ItemIds::new();
                let goods = Keeper::Jeweller.for_visit(7, layer, class, &mut ids);
                let again = Keeper::Jeweller.for_visit(7, layer, class, &mut ItemIds::new());
                assert_eq!(goods, again, "the same visit has the same goods");
                // Worn jewellery only, as many of each sort.
                for kind in [ItemKind::Ring, ItemKind::Amulet, ItemKind::Trinket] {
                    let n = goods.items.iter().filter(|i| i.kind == kind).count();
                    assert_eq!(n, JEWELLER_PIECES[layer as usize - 1] / 3);
                }
                for item in &goods.items {
                    // Never common, and made for the layer ahead.
                    assert!(item.rarity >= Rarity::Uncommon, "{}", item.name);
                    assert_eq!(item.item_level, first_floor(layer));
                    // And the jeweller would buy it back, for less.
                    let back = Keeper::Jeweller.sell_price(item).unwrap();
                    assert!(back < Keeper::Jeweller.buy_price(item));
                }
                // Not the merchant's goods over again: goods of its own.
                let merchant = Keeper::Merchant.for_visit(7, layer, class, &mut ItemIds::new());
                let same = |a: &Item, b: &Item| a.name == b.name && a.bonuses == b.bonuses;
                assert!(
                    !goods
                        .items
                        .iter()
                        .all(|j| merchant.items.iter().any(|m| same(j, m)))
                );
            }
        }
        // Finer than the merchant's on every layer: worth more on average.
        for (gear, jewels) in GEAR_RARITY.iter().zip(JEWELLER_RARITY) {
            let mean = |weights: &[f32; 5]| {
                let worth = Rarity::ALL.map(|r| r.def().worth as f32);
                weights.iter().zip(worth).map(|(w, x)| w * x).sum::<f32>()
            };
            assert!(mean(&jewels) > mean(gear), "{jewels:?}");
        }
    }

    #[test]
    fn a_cleared_first_layer_buys_its_training_potions_and_a_piece_or_two() {
        let mut pieces = 0;
        let mut visits = 0;
        // Visits that could take three of the dearer half: a stall that
        // came out cheap, once in a long while.
        let mut bargains = Vec::new();
        // Dungeons rich enough for four, cheapest first. Counted by seed:
        // every class walks the same twelve, so one rich one shows up often.
        let mut fours = std::collections::BTreeSet::new();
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
                // piece or two of the merchant's gear on top; hardly ever three
                // of the dearer half, nor four even cheapest first (measured
                // over 300 seeds a class: 3 runs in 100).
                let (n, _) = v.pieces(0).unwrap_or_else(|| panic!("{at}: cannot train"));
                assert!(n <= 4, "{at}: {n} pieces");
                if n == 4 {
                    fours.insert(seed);
                }
                let left = v.budget(0) - v.training - v.potions;
                let dear: u64 = v.gear[v.gear.len() - 4..v.gear.len() - 1].iter().sum();
                if left >= dear {
                    bargains.push(at.clone());
                }
                // Selling every last piece still buys nowhere near the stall.
                let everything = v.training + v.potions + v.gear.iter().sum::<u64>();
                assert!(v.coins + v.sold_all < everything, "{at}");
                pieces += n;
                visits += 1;
            }
        }
        assert!(bargains.len() * 30 <= visits, "{bargains:?}");
        assert!(fours.len() <= 1, "seeds {fours:?}");
        let mean = pieces as f32 / visits as f32;
        assert!((1.0..=2.25).contains(&mean), "{mean} pieces a visit");
    }

    #[test]
    fn a_rogue_who_barters_lives_as_well_on_treasure_as_others_do_on_coin() {
        let (mut theirs, mut others) = (0usize, 0usize);
        let (mut sold, mut training) = (0u64, 0u64);
        for seed in 1..=12 {
            let mut ids = ItemIds::new();
            let mut ch = Character::new("Test", Class::Rogue);
            let plain = visit(seed, 1, &mut ch, &mut ids);
            let mut ch = Character::new("Test", Class::Rogue);
            ch.run_trait = Some(crate::traits::Trait::Barter);
            let v = visit(seed, 1, &mut ch, &mut ids);
            // No coin found, so the trainer, who takes nothing else, is paid
            // out of what the gear brought home sells for: all of it on most
            // runs (measured: from 0.95 of it to 1.27, 1.10 on average),
            // and never short by more than a tenth, which the treasure
            // makes up below.
            assert_eq!(v.coins, 0, "seed {seed}");
            assert_eq!(v.training, plain.training, "seed {seed}");
            assert!(
                v.sold * 10 >= v.training * 9,
                "seed {seed}: {} against {}",
                v.sold,
                v.training
            );
            sold += v.sold;
            training += v.training;
            // The treasure, at the whole of its worth where the jeweller
            // gives half, pays for the rest.
            let treasure = 2 * v.jewels;
            let (n, _) = v
                .pieces(treasure)
                .unwrap_or_else(|| panic!("seed {seed}: cannot train"));
            let (m, _) = plain.pieces(plain.jewels).unwrap();
            println!(
                "seed {seed}: sold {} (else {}), {} valuables worth {treasure} (else {} fetch {}), \
                 {} coin else; {n} pieces, else {m}",
                v.sold, plain.sold, v.valuables, plain.valuables, plain.jewels, plain.coins
            );
            theirs += n;
            others += m;
        }
        assert!(sold * 100 >= training * 105, "{sold} against {training}");
        let (theirs, others) = (theirs as f32 / 12.0, others as f32 / 12.0);
        assert!(
            (0.75..=1.5).contains(&(theirs / others)),
            "{theirs} pieces a visit against {others}"
        );
    }

    #[test]
    fn a_thief_trains_and_buys_out_of_the_black_market_alone() {
        let smuggler = Keeper::Smuggler;
        let (mut theirs, mut others) = (0usize, 0usize);
        for seed in 1..=12 {
            let mut ids = ItemIds::new();
            let mut ch = Character::new("Test", Class::Rogue);
            let plain = visit(seed, 1, &mut ch, &mut ids);
            let mut ch = Character::new("Test", Class::Rogue);
            ch.run_trait = Some(crate::traits::Trait::Thief);
            let v = visit(seed, 1, &mut ch, &mut ids);
            assert_eq!((v.coins, v.training), (plain.coins, plain.training));
            // All they brought home, valuables and all, goes to one trader:
            // for gear what the merchant gives, for the rest a little less
            // than the jeweller.
            let haul = clear_layer(seed, 1, Wearer::of(&ch), &mut ids);
            let sold: u64 = brought_home(&haul.gear)
                .into_iter()
                .chain(&haul.valuables)
                .filter_map(|i| smuggler.sell_price(i))
                .sum();
            assert!(sold >= plain.sold, "seed {seed}");
            assert!(sold < plain.sold * 5 / 4 + plain.jewels, "seed {seed}");
            let stock = smuggler.for_visit(seed, 2, Class::Rogue, &mut ids);
            let mut prices: Vec<u64> = stock
                .items
                .iter()
                .filter(|i| !i.is_consumable() && i.light().is_none())
                .map(|i| smuggler.asks(&ch, &stock, i))
                .collect();
            prices.sort_unstable();
            let budget = v.coins + sold;
            // The training and the potions, two smoke bombs and two vials,
            // with something over for gear.
            let tools: u64 = [Consumable::SmokeBomb, Consumable::VenomVial]
                .map(|what| 2 * what.def().worth)
                .iter()
                .sum();
            let mut left = budget
                .checked_sub(v.training + v.potions + tools)
                .unwrap_or_else(|| panic!("seed {seed}: cannot train"));
            let mut n = 0;
            for price in &prices {
                if *price > left {
                    break;
                }
                left -= price;
                n += 1;
            }
            let (m, _) = plain.pieces(plain.jewels).unwrap();
            println!(
                "seed {seed}: {budget} to spend, {n} pieces of {}, else {m}; asked {prices:?}",
                prices.len()
            );
            assert!(n >= 1 && n < prices.len(), "seed {seed}: {n}");
            theirs += n;
            others += m;
        }
        // Cheaper than the honest, so a piece or so more; never the stall.
        let more = (theirs as f32 - others as f32) / 12.0;
        assert!((0.0..=2.0).contains(&more), "{more} more pieces a visit");
    }

    #[test]
    fn a_lantern_is_in_reach_after_the_first_layer_but_not_for_nothing() {
        let price = LANTERN_WORTH * GEAR_MARKUP;
        let (mut shares, mut first_floors, mut short) = (Vec::new(), Vec::new(), 0);
        for class in Class::ALL {
            for seed in 1..=12 {
                let mut ids = ItemIds::new();
                // A new character has no coin: the torch in their kit is
                // their light until they earn one.
                let start = loot::starting_character(class, seed, &mut ids);
                assert!(start.currency < price);
                let mut floor = Haul::default();
                clear_floor(seed, 1, class, &mut floor, &mut ids);
                first_floors.push(floor.coins as f32);
                let mut ch = Character::new("Test", class);
                let v = visit(seed, 1, &mut ch, &mut ids);
                let at = format!("{class:?} seed {seed}");
                assert_eq!(v.lantern, price);
                // After the layer and its potions it is always in reach, and
                // nearly always with all the training bought as well...
                assert!(v.lantern + v.potions <= v.budget(0), "{at}");
                let left = v.budget(0).saturating_sub(v.training + v.potions);
                short += usize::from(left < v.lantern);
                // ...for a little less than the cheapest piece of gear on
                // the stall: a choice made against the rest of it.
                let cheapest = v.gear[0];
                assert!(
                    cheapest / 3 < v.lantern && v.lantern <= cheapest,
                    "{at}: the cheapest piece is {cheapest}"
                );
                println!(
                    "{at}: first floor {} coin, {left} left after the layer, cheapest piece {cheapest}",
                    floor.coins
                );
                if left >= v.lantern {
                    shares.push(v.lantern as f32 / left as f32);
                }
            }
        }
        assert!(short <= 2, "{short} short of a lantern after training");
        // The first floor's coin alone seldom buys one...
        let first = first_floors.iter().sum::<f32>() / first_floors.len() as f32;
        assert!(first < price as f32, "{first} coin from the first floor");
        // ...and it takes a real share of what the layer leaves to spend
        // once the training and potions are bought, not small change.
        let mean = shares.iter().sum::<f32>() / shares.len() as f32;
        println!("a lantern is {mean:.2} of what is left to spend after the first layer");
        assert!((0.15..=0.4).contains(&mean), "{mean}");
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
            // merchant's gear, never the stall. Measured over 100 seeds:
            // one more 27 times, two 71 and three twice.
            let (without, _) = v.pieces(0).unwrap();
            let (with, _) = v.pieces(paid).unwrap();
            assert!(with > without && with <= without + 3, "{at}");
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

    #[test]
    fn the_skills_are_in_reach_as_they_come_and_a_choice_against_the_stall() {
        let [first_price, second_price] = training::SKILL_PRICES;
        let (mut firsts, mut seconds, mut visits) = (0, 0, 0);
        for class in Class::ALL {
            for seed in 1..=12 {
                let mut ids = ItemIds::new();
                let mut ch = Character::new("Test", class);
                let at = format!("{class:?} seed {seed}");
                // The first layer brings the level for the first skill.
                let v = visit(seed, 1, &mut ch, &mut ids);
                assert!(ch.level >= training::SKILL_LEVELS[0], "{at}");
                // (What the layer's valuables fetch at the jeweller's is
                // coin in the purse like any other.)
                let left = (v.budget(0) + v.jewels).saturating_sub(v.training + v.potions);
                let first = left >= first_price;
                // It is never small change: dearer than the lantern, and it
                // costs a piece of gear whenever one was in reach.
                assert!(first_price > v.lantern, "{at}");
                let after = left.saturating_sub(if first { first_price } else { 0 });
                if first && left >= v.gear[0] {
                    assert!(after < left && first_price * 3 > v.gear[0], "{at}");
                }
                // The second layer brings the level for the second, at
                // about the time it brings the last perk.
                let v2 = visit(seed, 2, &mut ch, &mut ids);
                assert!(ch.level >= training::SKILL_LEVELS[1], "{at}");
                let left2 = (v2.budget(after) + v2.jewels).saturating_sub(v2.training + v2.potions);
                let second = left2 >= second_price;
                println!(
                    "{at}: {left} left after the first layer, {left2} after the second \
                     (level {}, training {})",
                    ch.level, v2.training
                );
                firsts += usize::from(first);
                seconds += usize::from(second);
                visits += 1;
            }
        }
        println!("{firsts} and {seconds} of {visits}");
        // The first skill is nearly always there to be had with the perks
        // and the potions, and the second in most runs, with the last perk.
        assert!(firsts * 10 >= visits * 9, "{firsts} of {visits}");
        assert!(seconds * 4 >= visits * 3, "{seconds} of {visits}");
    }

    /// What armour is worth through a run (spec 4.3), over the same real
    /// floors: a character who keeps up puts on, after each floor, the most
    /// armour found so far for each place it is worn, and meets the next
    /// floor's blows in it.
    mod armour_kept_up {
        use super::*;
        use crate::{
            bestiary::{Rank, reigning},
            combat::{ARMOUR_CAP, Arms, EnemyKind, enemy_stats, turned},
            items::OffHandKind,
        };
        use std::sync::OnceLock;

        /// The floors measured: the first two layers.
        const FLOORS: u32 = 2 * FLOORS_PER_LAYER;
        /// The seeds measured, as the economy's tests above use.
        const SEEDS: u64 = 12;

        /// The blows measured, each named for the enemy that deals it.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        enum Foe {
            Ghoul,
            Skeleton,
            SwordSkeleton,
            EliteSwordSkeleton,
            SubBoss,
            Boss,
        }

        impl Foe {
            const ALL: [Foe; 6] = [
                Foe::Ghoul,
                Foe::Skeleton,
                Foe::SwordSkeleton,
                Foe::EliteSwordSkeleton,
                Foe::SubBoss,
                Foe::Boss,
            ];

            fn label(self) -> &'static str {
                match self {
                    Foe::Ghoul => "ghoul",
                    Foe::Skeleton => "skeleton",
                    Foe::SwordSkeleton => "sword",
                    Foe::EliteSwordSkeleton => "elite sword",
                    Foe::SubBoss => "sub-boss",
                    Foe::Boss => "boss",
                }
            }

            /// Its blow on a floor at `depth`. The sub-boss and the boss
            /// are measured on every floor, as the heaviest blows of that
            /// depth, though they stand only on some (spec 4.1a).
            fn blow(self, depth: u32) -> f32 {
                let sword = |elite| {
                    let bare = enemy_stats(EnemyKind::Skeleton, elite, depth);
                    Arms::of(WeaponKind::Sword).apply(bare).damage
                };
                match self {
                    Foe::Ghoul => enemy_stats(EnemyKind::Ghoul, false, depth).damage,
                    Foe::Skeleton => enemy_stats(EnemyKind::Skeleton, false, depth).damage,
                    Foe::SwordSkeleton => sword(false),
                    Foe::EliteSwordSkeleton => sword(true),
                    Foe::SubBoss => {
                        enemy_stats(reigning(Rank::SubBoss, depth), false, depth).damage
                    }
                    Foe::Boss => enemy_stats(reigning(Rank::Boss, depth), false, depth).damage,
                }
            }
        }

        /// The most armour found so far for each place a character of
        /// `class` wears it: the seven armour slots, a cloak on the back for
        /// anyone, and a shield for the class whose off-hand piece it is
        /// (the Barbarian; the Mage's focus and the Ranger's bow carry
        /// none).
        struct Kit {
            class: Class,
            best: [u32; Slot::ALL.len()],
        }

        impl Kit {
            fn new(class: Class) -> Self {
                Self {
                    class,
                    best: [0; Slot::ALL.len()],
                }
            }

            fn take(&mut self, item: &Item) {
                let shield = class_off_hand(self.class) == Some(OffHandKind::Shield);
                let slot = match item.kind {
                    ItemKind::Armour { slot, .. } => slot,
                    ItemKind::OffHand {
                        kind: OffHandKind::Shield,
                        ..
                    } if shield => Slot::OffHand,
                    ItemKind::Back {
                        kind: BackKind::Cloak,
                        ..
                    } => Slot::Back,
                    _ => return,
                };
                let best = &mut self.best[slot.index()];
                *best = (*best).max(item.armour());
            }

            fn armour(&self) -> u32 {
                self.best.iter().sum()
            }
        }

        /// The armour a character of `class` on `seed` wears on each floor
        /// of the first two layers, first floor first: the starting kit on
        /// the first, then what it put on after each floor before.
        fn worn_through(class: Class, seed: u64) -> Vec<u32> {
            let mut ids = ItemIds::new();
            let start = loot::starting_character(class, seed, &mut ids);
            let mut kit = Kit::new(class);
            for item in start.inventory.worn() {
                kit.take(item);
            }
            let mut worn = Vec::new();
            for depth in 1..=FLOORS {
                worn.push(kit.armour());
                let mut haul = Haul::default();
                clear_floor(seed, depth, class, &mut haul, &mut ids);
                for item in &haul.gear {
                    kit.take(item);
                }
            }
            worn
        }

        /// For each class, each seed's [`worn_through`]. Clearing a hundred
        /// and twenty floors a class is slow, so it is done once for all the
        /// tests below.
        fn measured() -> &'static [(Class, Vec<Vec<u32>>)] {
            static MEASURED: OnceLock<Vec<(Class, Vec<Vec<u32>>)>> = OnceLock::new();
            MEASURED.get_or_init(|| {
                Class::ALL
                    .iter()
                    .map(|&class| {
                        let runs = (1..=SEEDS).map(|s| worn_through(class, s)).collect();
                        (class, runs)
                    })
                    .collect()
            })
        }

        /// The armour every run wears on the floor at `depth`, all classes.
        fn worn_at(depth: u32) -> impl Iterator<Item = (Class, u32)> {
            measured().iter().flat_map(move |(class, runs)| {
                runs.iter().map(move |r| (*class, r[depth as usize - 1]))
            })
        }

        /// Mean, least and most.
        fn spread(xs: impl IntoIterator<Item = f32>) -> (f32, f32, f32) {
            let xs: Vec<f32> = xs.into_iter().collect();
            let mean = xs.iter().sum::<f32>() / xs.len() as f32;
            let least = xs.iter().copied().fold(f32::INFINITY, f32::min);
            let most = xs.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            (mean, least, most)
        }

        /// The mean share turned of `foe`'s blow on the floor at `depth`,
        /// over every class and seed.
        fn mean_turned(foe: Foe, depth: u32) -> f32 {
            let blow = foe.blow(depth);
            spread(worn_at(depth).map(|(_, a)| turned(a as f32, blow))).0
        }

        #[test]
        #[ignore = "prints the table of armour worn and turned; run it by name with --ignored --nocapture"]
        fn armour_through_two_layers_table() {
            let percent = |(mean, least, most): (f32, f32, f32)| {
                format!(
                    "{:>3.0} {:>3.0}-{:<3.0}",
                    mean * 100.0,
                    least * 100.0,
                    most * 100.0
                )
            };
            for (class, runs) in measured() {
                println!();
                println!(
                    "{class:?}: armour worn on each floor and the share of each blow it turns, \
                     in percent (mean, least-most over {SEEDS} seeds)"
                );
                let mut head = format!("{:>5} {:>15}", "floor", "armour");
                for foe in Foe::ALL {
                    head += &format!(" {:>11}", foe.label());
                }
                println!("{head}");
                for depth in 1..=FLOORS {
                    let worn: Vec<f32> =
                        runs.iter().map(|r| r[depth as usize - 1] as f32).collect();
                    let (mean, least, most) = spread(worn.iter().copied());
                    let mut line = format!("{depth:>5} {mean:>5.1} {least:>4.0}-{most:<4.0}");
                    for foe in Foe::ALL {
                        let blow = foe.blow(depth);
                        line += &format!(
                            " {:>11}",
                            percent(spread(worn.iter().map(|&a| turned(a, blow))))
                        );
                    }
                    println!("{line}");
                }
            }
        }

        // The bands below hold the shape of what the table above shows, wide
        // enough for a small change to the loot and tight enough to catch
        // armour going dead or going wild. Each states the figure measured
        // when it was set.

        #[test]
        fn a_new_character_s_kit_turns_a_little_of_an_ordinary_blow() {
            // A plain chest piece and, half the time, one small piece more:
            // 8 to 12 points.
            for (class, worn) in worn_at(1) {
                let at = format!("{class:?} in {worn} armour");
                // Measured: 8% to 17% of a bare-handed skeleton's blow, a
                // Mage in a robe the least and a Barbarian in mail the
                // most, but for an Apprentice, who sets out with a buckler
                // as well: 21%...
                let share = turned(worn as f32, Foe::Skeleton.blow(1));
                assert!((0.07..=0.22).contains(&share), "{at}: {share}");
                // ...and 16% to 22% of a ghoul's claw (the Apprentice 26%).
                let share = turned(worn as f32, Foe::Ghoul.blow(1));
                assert!((0.1..=0.27).contains(&share), "{at}: {share}");
            }
        }

        #[test]
        fn a_kit_kept_up_through_the_first_layer_turns_a_good_share_but_far_from_all() {
            let start = mean_turned(Foe::Skeleton, 1);
            // What meets the layer's boss on its fifth floor, against a
            // bare-handed skeleton of that floor. Measured: 24% to 41% over
            // every class and seed, a Mage in cloth the least (29% on
            // average) and a Barbarian in plate the most (38%), 33% on
            // average, against the starting kit's 13%.
            let blow = Foe::Skeleton.blow(FLOORS_PER_LAYER);
            for (class, worn) in worn_at(FLOORS_PER_LAYER) {
                let share = turned(worn as f32, blow);
                let at = format!("{class:?} in {worn} armour: {share}");
                assert!((0.2..=0.5).contains(&share), "{at}");
                assert!(share < ARMOUR_CAP - 0.2, "{at}");
            }
            let kept = mean_turned(Foe::Skeleton, FLOORS_PER_LAYER);
            assert!((0.3..=0.45).contains(&kept), "{kept}");
            assert!(kept > 2.2 * start, "{kept} against {start} at the start");
        }

        #[test]
        fn a_boss_s_blow_always_gets_mostly_through() {
            for depth in 1..=FLOORS {
                for (class, worn) in worn_at(depth) {
                    let at = format!("{class:?} on floor {depth} in {worn} armour");
                    // Measured: never more than 24% of the boss's blow...
                    let share = turned(worn as f32, Foe::Boss.blow(depth));
                    assert!(share < 0.3, "{at}: {share}");
                    // ...nor more than 29% of the sub-boss's.
                    let share = turned(worn as f32, Foe::SubBoss.blow(depth));
                    assert!(share < 0.35, "{at}: {share}");
                }
            }
        }

        #[test]
        fn a_kit_that_keeps_pace_turns_about_the_same_share_on_every_floor() {
            // Once the first floors have filled the slots, the third to the
            // fifth floor of each layer side by side, against a bare-handed
            // skeleton of each floor. Measured: 32% on the first layer's,
            // 41% on the second's, as better finds keep coming.
            let layer = |first: u32| {
                let floors = first..first + 3;
                floors
                    .clone()
                    .map(|d| mean_turned(Foe::Skeleton, d))
                    .sum::<f32>()
                    / 3.0
            };
            let (first, second) = (layer(3), layer(FLOORS_PER_LAYER + 3));
            assert!((second - first).abs() < 0.09, "{first} then {second}");
            // No floor past the second strays far either. Measured: 31% to
            // 41% on average, by floor.
            for depth in 3..=FLOORS {
                let share = mean_turned(Foe::Skeleton, depth);
                assert!((0.28..=0.47).contains(&share), "floor {depth}: {share}");
            }
        }

        #[test]
        fn the_spec_s_worked_figures_hold() {
            // Spec 4.3's table, on the first floor: a starting chest piece,
            // a full common kit, and a full rare kit with a shield and a
            // cloak ((27 + 6 + 2) x 1.4), each against a ghoul, a
            // bare-handed skeleton, the sub-boss and the boss.
            let blows = [Foe::Ghoul, Foe::Skeleton, Foe::SubBoss, Foe::Boss].map(|foe| foe.blow(1));
            assert_eq!(blows, [16.0, 21.0, 44.0, 56.0]);
            for (armour, percent) in [
                (8.0, [16, 12, 6, 5]),
                (27.0, [38, 32, 19, 15]),
                (49.0, [53, 46, 29, 24]),
            ] {
                let shares = blows.map(|blow| (turned(armour, blow) * 100.0).round() as u32);
                assert_eq!(shares, percent, "{armour} armour");
            }
        }
    }

    /// Whether the enemies are a match for the player (spec 4.3, 4.4), over
    /// the same real floors: a character who keeps up wears, after each
    /// floor, the best found so far for each place (the most armour, the
    /// best weapon of their class's kinds, the jewels that add most to
    /// their damage and health), spends two of every three points a level
    /// brings on the attribute their damage comes from and the third on
    /// Vitality, and learns each perk as soon as the level allows. They meet
    /// the next floor's enemies so.
    ///
    /// The weapon is measured as the kinds the class fights with: the best
    /// found, as a share above a common first-floor one of its kind (its
    /// depth, rarity and roll together), made into each kind.
    pub(crate) mod matched {
        use super::*;
        use crate::{
            bestiary::{Rank, reigning},
            combat::{Arms, EnemyKind, MANA_REGEN, Stroke, Weapon, enemy_stats, turned},
            derived,
            items::{AttackKind, Attribute, Inventory, OffHandKind, PerkState},
            loot::weapon_mid,
            races::Race,
        };
        use std::sync::OnceLock;

        /// The floors measured: the first two layers.
        const FLOORS: u32 = 2 * FLOORS_PER_LAYER;
        /// The seeds measured, as the economy's tests above use.
        const SEEDS: u64 = 12;

        /// The kinds of weapon measured for `class`: for the Barbarian a
        /// one-handed sword and a greataxe, the quickest and the slowest of
        /// the old kinds, and the spear and the warhammer; for the Ranger
        /// both bows.
        fn kinds(class: Class) -> &'static [WeaponKind] {
            match class {
                Class::Barbarian => &[
                    WeaponKind::Sword,
                    WeaponKind::Greataxe,
                    WeaponKind::Spear,
                    WeaponKind::Warhammer,
                ],
                Class::Ranger => &[WeaponKind::Bow, WeaponKind::Crossbow],
                Class::Mage => &[WeaponKind::Staff, WeaponKind::Wand],
                Class::Monk => &[WeaponKind::Quarterstaff],
                // Whichever they have made their own: see [`goers`].
                Class::Apprentice => &[],
                Class::Necromancer => &[WeaponKind::Staff, WeaponKind::Wand],
                Class::Swashbuckler => &[WeaponKind::Sword],
                Class::Rogue => &[WeaponKind::Dagger, WeaponKind::Sword],
            }
        }

        /// The kinds of weapon measured for `who`: their own, or their
        /// class's [`kinds`].
        pub(crate) fn wields(who: Wearer) -> Vec<WeaponKind> {
            match who.specialty {
                Some(kind) => vec![kind],
                None => kinds(who.class).to_vec(),
            }
        }

        /// Everyone measured: each class as it comes, and the Apprentice
        /// once more for a bow and for each weapon of magic made their own.
        fn goers() -> Vec<Wearer> {
            let own = [WeaponKind::Bow, WeaponKind::Staff, WeaponKind::Wand];
            Class::ALL
                .into_iter()
                .map(Wearer::from)
                .chain(own.map(|k| Wearer::picked(Class::Apprentice, None, Some(k))))
                .collect()
        }

        /// The attribute `who`'s damage comes from: Strength for steel
        /// and the bow, Wisdom for magic (spec 4.6).
        fn damage_attribute(who: Wearer) -> Attribute {
            who.kin().def().damage
        }

        /// How a weapon's damage stands against a plain common first-floor
        /// one of its kind.
        fn power(item: &Item) -> f32 {
            match item.kind {
                ItemKind::Weapon {
                    kind,
                    min_damage,
                    max_damage,
                } => {
                    let mid = (min_damage + max_damage) as f32 / 2.0;
                    mid / weapon_mid(kind, Rarity::Common, 1)
                }
                _ => 0.0,
            }
        }

        /// What the fight sees of a character on a floor.
        #[derive(Debug, Clone)]
        struct Standing {
            level: u32,
            health: f32,
            armour: f32,
            mana: f32,
            /// Mana regained a second.
            mana_regen: f32,
            /// One for each of [`wields`], as the character wields it.
            weapons: Vec<(WeaponKind, Weapon)>,
            /// What one dose of poison off the first of them takes a second.
            venom: f32,
        }

        /// A character who keeps up, and the best found for each place.
        struct Keeper {
            ch: Character,
            who: Wearer,
            /// By slot; both ring slots hold the best two rings.
            best: [Option<Item>; Slot::ALL.len()],
            /// Attribute points spent so far.
            spent: u32,
        }

        impl Keeper {
            fn new(who: Wearer, race: Race, seed: u64, ids: &mut ItemIds) -> Self {
                let start = loot::starting_character(who, seed, ids);
                let mut ch = Character::new("Test", who.class);
                ch.specialty = who.specialty;
                ch.race = race;
                let mut keeper = Self {
                    ch,
                    who,
                    best: Default::default(),
                    spent: 0,
                };
                for item in start.inventory.worn() {
                    keeper.take(item);
                }
                keeper
            }

            /// What a jewel, a focus or a quiver adds to damage and health.
            fn bonus_worth(&self, item: &Item) -> i32 {
                let b = item.bonuses;
                2 * b.get(damage_attribute(self.who)) + b.get(Attribute::Vitality)
            }

            /// Wears `item` if it is better than what is worn in its place.
            fn take(&mut self, item: &Item) {
                let class = self.who.kin();
                let by_armour = |slot: Slot| (slot, item.armour() as i32);
                let (slot, worth) = match item.kind {
                    ItemKind::Weapon { kind, .. } if self.who.weapons().contains(&kind) => {
                        (Slot::MainHand, (power(item) * 1000.0) as i32)
                    }
                    ItemKind::Armour { slot, .. } => by_armour(slot),
                    ItemKind::OffHand { kind, .. } if class_off_hand(class) == Some(kind) => {
                        match kind {
                            OffHandKind::Shield => by_armour(Slot::OffHand),
                            OffHandKind::Focus => (Slot::OffHand, self.bonus_worth(item)),
                            // No class's own piece, so never reached.
                            OffHandKind::Torch => return,
                        }
                    }
                    ItemKind::Back {
                        kind: BackKind::Cloak,
                        ..
                    } => by_armour(Slot::Back),
                    ItemKind::Amulet => (Slot::Neck, self.bonus_worth(item)),
                    ItemKind::Trinket => (Slot::Trinket, self.bonus_worth(item)),
                    ItemKind::Ring => {
                        // The weaker of the two worn gives way.
                        let worth = self.bonus_worth(item);
                        let score = |slot: Slot| {
                            self.best[slot.index()]
                                .as_ref()
                                .map_or(i32::MIN, |r| self.bonus_worth(r))
                        };
                        let slot = if score(Slot::RingLeft) <= score(Slot::RingRight) {
                            Slot::RingLeft
                        } else {
                            Slot::RingRight
                        };
                        (slot, worth)
                    }
                    _ => return,
                };
                let worn = self.best[slot.index()].as_ref().map(|w| match slot {
                    Slot::MainHand => (power(w) * 1000.0) as i32,
                    Slot::Neck | Slot::Trinket | Slot::RingLeft | Slot::RingRight => {
                        self.bonus_worth(w)
                    }
                    Slot::OffHand if class_off_hand(class) == Some(OffHandKind::Focus) => {
                        self.bonus_worth(w)
                    }
                    _ => w.armour() as i32,
                });
                if worn.is_none_or(|w| worth > w) {
                    self.best[slot.index()] = Some(item.clone());
                }
            }

            /// Levels from `xp`, the points they bring spent, and every perk
            /// the level allows learned.
            fn grow(&mut self, xp: u64) {
                let learning = f64::from(self.ch.race.def().learning);
                self.ch.gain_xp((xp as f64 * learning) as u64);
                let damage = damage_attribute(self.who);
                while self.ch.points > 0 {
                    let a = if self.spent % 3 == 2 {
                        Attribute::Vitality
                    } else {
                        damage
                    };
                    self.ch.spend_point(a);
                    self.spent += 1;
                }
                training::refresh(&mut self.ch);
                // But for the picks: what each of those is worth is told
                // where they are.
                let class = self.ch.class;
                for (i, perk) in self.ch.perks.iter_mut().enumerate() {
                    if perk.state == PerkState::Trainable && training::rival(class, i).is_none() {
                        perk.state = PerkState::Trained;
                    }
                }
            }

            /// The character wearing what is best, with `weapon` in hand
            /// (and nothing in the off hand if it takes both).
            fn dressed(&self, weapon: Option<Item>) -> Character {
                let mut ch = self.ch.clone();
                ch.inventory = Inventory::new();
                let two_handed = weapon.as_ref().is_some_and(Item::two_handed);
                for (slot, item) in Slot::ALL.iter().zip(&self.best) {
                    let skip = *slot == Slot::MainHand || (two_handed && *slot == Slot::OffHand);
                    if let (false, Some(item)) = (skip, item) {
                        assert!(ch.inventory.restore(Place::Equipped(*slot), item.clone()));
                    }
                }
                if let Some(w) = weapon {
                    assert!(ch.inventory.restore(Place::Equipped(Slot::MainHand), w));
                }
                ch
            }

            /// The best weapon worn, made into a `kind` as good against a
            /// common first-floor one of its own.
            fn weapon_as(&self, kind: WeaponKind) -> Item {
                let best = self.best[Slot::MainHand.index()].clone().unwrap();
                let mid = power(&best) * weapon_mid(kind, Rarity::Common, 1);
                let sum = (mid * 2.0).round().max(2.0) as u32;
                Item {
                    kind: ItemKind::Weapon {
                        kind,
                        min_damage: sum / 2,
                        max_damage: sum - sum / 2,
                    },
                    ..best
                }
            }

            fn standing(&self) -> Standing {
                let worn = self.dressed(self.best[Slot::MainHand.index()].clone());
                let armour: u32 = self.best.iter().flatten().map(Item::armour).sum();
                let weapons = wields(self.who)
                    .into_iter()
                    .map(|kind| {
                        let ch = self.dressed(Some(self.weapon_as(kind)));
                        (kind, derived::weapon(&ch))
                    })
                    .collect();
                let venom =
                    crate::poison::venom(&self.dressed(Some(self.weapon_as(wields(self.who)[0]))));
                Standing {
                    level: worn.level,
                    health: worn.max_health() as f32,
                    armour: armour as f32,
                    mana: worn.max_mana() as f32,
                    mana_regen: MANA_REGEN * crate::traits::boons(&worn).mana_regen,
                    weapons,
                    venom,
                }
            }
        }

        /// How `who` of `race` on `seed` stands on each floor of the first two
        /// layers, first floor first.
        fn kept_up(who: Wearer, race: Race, seed: u64) -> Vec<Standing> {
            let mut ids = ItemIds::new();
            let mut keeper = Keeper::new(who, race, seed, &mut ids);
            let mut stood = Vec::new();
            for depth in 1..=FLOORS {
                stood.push(keeper.standing());
                let mut haul = Haul::default();
                clear_floor(seed, depth, who, &mut haul, &mut ids);
                for item in &haul.gear {
                    keeper.take(item);
                }
                keeper.grow(haul.xp);
            }
            stood
        }

        /// The character of `who`'s class on `seed` who has kept up through every
        /// floor above `depth`, dressed in the best they found, as they set
        /// foot on it: for tests elsewhere that want such a character in
        /// play.
        pub(crate) fn kept_up_character(
            who: impl Into<Wearer>,
            seed: u64,
            depth: u32,
        ) -> Character {
            let keeper = keeper_at(who.into(), seed, depth);
            keeper.dressed(keeper.best[Slot::MainHand.index()].clone())
        }

        /// As [`kept_up_character`], with their weapon made into a `kind`
        /// as good ([`Keeper::weapon_as`]).
        pub(crate) fn kept_up_with(
            who: Wearer,
            kind: WeaponKind,
            seed: u64,
            depth: u32,
        ) -> Character {
            let keeper = keeper_at(who, seed, depth);
            keeper.dressed(Some(keeper.weapon_as(kind)))
        }

        /// `who` on `seed` having kept up through every floor above `depth`.
        fn keeper_at(who: Wearer, seed: u64, depth: u32) -> Keeper {
            let mut ids = ItemIds::new();
            let mut keeper = Keeper::new(who, Race::Human, seed, &mut ids);
            for above in 1..depth {
                let mut haul = Haul::default();
                clear_floor(seed, above, who, &mut haul, &mut ids);
                for item in &haul.gear {
                    keeper.take(item);
                }
                keeper.grow(haul.xp);
            }
            keeper
        }

        /// For each of [`goers`], each seed's [`kept_up`], measured once for
        /// all the tests below.
        fn measured() -> &'static [(Wearer, Vec<Vec<Standing>>)] {
            static MEASURED: OnceLock<Vec<(Wearer, Vec<Vec<Standing>>)>> = OnceLock::new();
            MEASURED.get_or_init(|| {
                goers()
                    .into_iter()
                    .map(|who| {
                        (
                            who,
                            (1..=SEEDS).map(|s| kept_up(who, Race::Human, s)).collect(),
                        )
                    })
                    .collect()
            })
        }

        /// How every run of `who` stands on the floor at `depth`.
        fn standing_at(
            who: impl Into<Wearer>,
            depth: u32,
        ) -> impl Iterator<Item = &'static Standing> {
            let who = who.into();
            let runs = &measured().iter().find(|(w, _)| *w == who).unwrap().1;
            runs.iter().map(move |r| &r[depth as usize - 1])
        }

        /// The ordinary enemies and the bosses whose health is measured.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        enum Foe {
            Skeleton,
            Ghoul,
            EliteSkeleton,
            SubBoss,
            Boss,
        }

        impl Foe {
            fn health(self, depth: u32) -> f32 {
                let (kind, elite) = match self {
                    Foe::Skeleton => (EnemyKind::Skeleton, false),
                    Foe::Ghoul => (EnemyKind::Ghoul, false),
                    Foe::EliteSkeleton => (EnemyKind::Skeleton, true),
                    Foe::SubBoss => (reigning(Rank::SubBoss, depth), false),
                    Foe::Boss => (reigning(Rank::Boss, depth), false),
                };
                enemy_stats(kind, elite, depth).max_health
            }
        }

        /// The blows measured, each named for the enemy that deals it.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        enum Blow {
            Ghoul,
            Skeleton,
            SwordSkeleton,
            SubBoss,
            Boss,
        }

        impl Blow {
            const ALL: [Blow; 5] = [
                Blow::Ghoul,
                Blow::Skeleton,
                Blow::SwordSkeleton,
                Blow::SubBoss,
                Blow::Boss,
            ];

            fn label(self) -> &'static str {
                match self {
                    Blow::Ghoul => "ghoul",
                    Blow::Skeleton => "skeleton",
                    Blow::SwordSkeleton => "sword",
                    Blow::SubBoss => "sub-boss",
                    Blow::Boss => "boss",
                }
            }

            fn damage(self, depth: u32) -> f32 {
                let stats = |kind| enemy_stats(kind, false, depth);
                match self {
                    Blow::Ghoul => stats(EnemyKind::Ghoul).damage,
                    Blow::Skeleton => stats(EnemyKind::Skeleton).damage,
                    Blow::SwordSkeleton => {
                        Arms::of(WeaponKind::Sword)
                            .apply(stats(EnemyKind::Skeleton))
                            .damage
                    }
                    Blow::SubBoss => stats(reigning(Rank::SubBoss, depth)).damage,
                    Blow::Boss => stats(reigning(Rank::Boss, depth)).damage,
                }
            }

            /// The share of `s`'s maximum health this blow takes on the
            /// floor at `depth`, after their armour.
            fn share(self, s: &Standing, depth: u32) -> f32 {
                let blow = self.damage(depth);
                blow * (1.0 - turned(s.armour, blow)) / s.health
            }
        }

        impl Standing {
            fn weapon(&self, kind: WeaponKind) -> Weapon {
                self.weapons.iter().find(|(k, _)| *k == kind).unwrap().1
            }
        }

        /// Light blows (shots, casts) of `kind` it takes `s` to fell `foe`
        /// on the floor at `depth`.
        fn blows(s: &Standing, kind: WeaponKind, foe: Foe, depth: u32) -> f32 {
            foe.health(depth) / s.weapon(kind).damage
        }

        /// The share of a full-health ordinary skeleton's health a fully
        /// charged heavy of `kind` leaves it; at most 0 if it kills.
        fn heavy_leaves(s: &Standing, kind: WeaponKind, depth: u32) -> f32 {
            let heavy = s.weapon(kind).damage * Stroke::Heavy { charge: 1.0 }.damage();
            1.0 - heavy / Foe::Skeleton.health(depth)
        }

        /// Seconds of light blows, shots or casts landed back to back it
        /// takes `s` to fell `foe`.
        fn seconds(s: &Standing, kind: WeaponKind, foe: Foe, depth: u32) -> f32 {
            let w = s.weapon(kind);
            blows(s, kind, foe, depth) * (w.windup + w.recover)
        }

        /// Ordinary skeletons a full pool of mana fells with `kind`, by
        /// direct hits alone.
        fn skeletons_a_pool(s: &Standing, kind: WeaponKind, depth: u32) -> f32 {
            let w = s.weapon(kind);
            s.mana / w.mana_cost * w.damage / Foe::Skeleton.health(depth)
        }

        /// As [`seconds`], for a weapon that casts from a full pool of
        /// mana: casting back to back while the pool lasts, then as fast
        /// as mana comes back.
        fn seconds_on_mana(s: &Standing, kind: WeaponKind, foe: Foe, depth: u32) -> f32 {
            let w = s.weapon(kind);
            let (health, time) = (foe.health(depth), w.windup + w.recover);
            let (dps, spend) = (w.damage / time, w.mana_cost / time);
            if spend <= s.mana_regen {
                return health / dps;
            }
            let lasts = s.mana / (spend - s.mana_regen);
            if dps * lasts >= health {
                return health / dps;
            }
            let after = s.mana_regen / w.mana_cost * w.damage;
            lasts + (health - dps * lasts) / after
        }

        /// Mean, least and most.
        fn spread(xs: impl IntoIterator<Item = f32>) -> (f32, f32, f32) {
            let xs: Vec<f32> = xs.into_iter().collect();
            let mean = xs.iter().sum::<f32>() / xs.len() as f32;
            let least = xs.iter().copied().fold(f32::INFINITY, f32::min);
            let most = xs.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            (mean, least, most)
        }

        #[test]
        #[ignore = "prints the table of what the player deals and takes; run it by name with --ignored --nocapture"]
        fn the_match_through_two_layers_table() {
            let ranged = |(mean, least, most): (f32, f32, f32), digits: usize| {
                format!("{mean:.digits$} {least:.digits$}-{most:.digits$}")
            };
            for (who, _) in measured() {
                let (class, who) = (who.class, *who);
                println!();
                println!(
                    "{class:?}: what a character who keeps up deals, on each floor \
                     (mean, least-most over {SEEDS} seeds)"
                );
                for kind in wields(who) {
                    let melee = kind.attack() == AttackKind::Melee;
                    let magic = kind.attack() == AttackKind::Magic;
                    let mut head = format!(
                        "  {:<8} {:>5} {:>5} {:>14} {:>14} {:>6}",
                        format!("{kind:?}"),
                        "lvl",
                        "light",
                        "skeleton",
                        "ghoul",
                        "elite"
                    );
                    if melee {
                        head += &format!(" {:>16}", "heavy leaves %");
                    }
                    head += &format!(" {:>9} {:>9}", "sub-boss s", "boss s");
                    if magic {
                        head += &format!(" {:>14} {:>12}", "skel/pool", "on mana s");
                    }
                    println!("{head}");
                    for depth in 1..=FLOORS {
                        let at = || standing_at(who, depth);
                        let level = spread(at().map(|s| s.level as f32)).0;
                        let light = spread(at().map(|s| s.weapon(kind).damage)).0;
                        let hits = |foe| spread(at().map(|s| blows(s, kind, foe, depth)));
                        let mut line = format!(
                            "  {depth:>8} {level:>5.1} {light:>5.1} {:>14} {:>14} {:>6.2}",
                            ranged(hits(Foe::Skeleton), 2),
                            ranged(hits(Foe::Ghoul), 2),
                            hits(Foe::EliteSkeleton).0,
                        );
                        if melee {
                            let left = spread(at().map(|s| heavy_leaves(s, kind, depth) * 100.0));
                            line += &format!(" {:>16}", ranged(left, 0));
                        }
                        let secs = |foe| spread(at().map(|s| seconds(s, kind, foe, depth))).0;
                        line += &format!(" {:>9.1} {:>9.1}", secs(Foe::SubBoss), secs(Foe::Boss));
                        if magic {
                            let pool = spread(at().map(|s| skeletons_a_pool(s, kind, depth)));
                            let on_mana =
                                |foe| spread(at().map(|s| seconds_on_mana(s, kind, foe, depth))).0;
                            line += &format!(
                                " {:>14} {:>5.0} {:>6.0}",
                                ranged(pool, 1),
                                on_mana(Foe::SubBoss),
                                on_mana(Foe::Boss)
                            );
                        }
                        println!("{line}");
                    }
                }
                println!(
                    "{class:?}: the share of maximum health each blow takes, after armour, \
                     in percent (mean, least-most)"
                );
                let mut head = format!("  {:>5} {:>6} {:>6}", "floor", "health", "armour");
                for blow in Blow::ALL {
                    head += &format!(" {:>11}", blow.label());
                }
                println!("{head}");
                for depth in 1..=FLOORS {
                    let at = || standing_at(who, depth);
                    let mut line = format!(
                        "  {depth:>5} {:>6.0} {:>6.1}",
                        spread(at().map(|s| s.health)).0,
                        spread(at().map(|s| s.armour)).0
                    );
                    for blow in Blow::ALL {
                        let (m, l, h) = spread(at().map(|s| blow.share(s, depth) * 100.0));
                        line += &format!(" {:>11}", format!("{m:.1} {l:.0}-{h:.0}"));
                    }
                    println!("{line}");
                }
            }
        }

        /// What `s` deals a second with light blows, shots or casts of
        /// `kind`, landed back to back.
        fn a_second(s: &Standing, kind: WeaponKind) -> f32 {
            let w = s.weapon(kind);
            w.damage / (w.windup + w.recover)
        }

        #[test]
        #[ignore = "prints what each class deals a second, side by side; run it by name with --ignored --nocapture"]
        fn damage_a_second_side_by_side_table() {
            print!("{:<26}", "damage a second, by floor");
            (1..=FLOORS).for_each(|depth| print!(" {depth:>6}"));
            println!();
            for (who, kind) in every_kind() {
                print!("{:<26}", format!("{:?}, {kind:?}", who.class));
                for depth in 1..=FLOORS {
                    print!(" {:>6.1}", mean(who, depth, |s| a_second(s, kind)));
                }
                println!();
            }
        }

        /// The seeds [`fought`] is averaged over.
        const BOUTS: u64 = 6;

        /// What a character of `who`'s class who has kept up to `depth`,
        /// with the best weapon they have found made into a `kind`, deals a
        /// second over `seconds` of clicking attack at something that
        /// stands there and takes it, from rest: the chain, its finishers
        /// and the stamina they cost, in the fight itself, but none of the
        /// enchants a run happens to turn up.
        fn fought(who: Wearer, kind: WeaponKind, depth: u32, seconds: f32) -> f32 {
            use crate::{
                combat::{Controls, Enemy, Mind, Swing},
                grid::AsciiGrid,
                world::World,
            };
            use engine::glam::Vec2;
            const DT: f32 = 1.0 / 60.0;
            let grid = AsciiGrid::new(&["#######", "#.....#", "#.....#", "#.....#", "#######"]);
            let bout = |seed| {
                let mut world = World::with_class(Run::new(seed), who.class);
                world.character = kept_up_with(who, kind, seed, depth);
                world.apply_gear();
                let mut combat = Combat::new();
                combat.fighter = world.combat.fighter.clone();
                let fighter = &mut combat.fighter;
                fighter.gear = crate::enchants::Gear::NONE;
                (fighter.stamina, fighter.mana) = (fighter.max_stamina, fighter.max_mana);
                let (foe, stand) = (Vec2::new(3.5, 1.6), Vec2::new(3.5, 2.6));
                let full = 1.0e6;
                combat
                    .enemies
                    .push(Enemy::new(EnemyKind::Skeleton, false, 1, foe));
                let (mut dealt, mut events) = (0.0, Vec::new());
                for _ in 0..(seconds / DT) as u32 {
                    // Set up again every tick, wherever the last blow threw it.
                    let e = &mut combat.enemies[0];
                    (e.pos, e.health, e.mind) = (foe, full, Mind::Recovering { t: -1000.0 });
                    let mut pos = stand;
                    let click = Controls::tap(combat.fighter.swing == Swing::Ready);
                    combat.tick(&grid, &mut pos, Vec2::NEG_Y, click, DT, &mut events);
                    dealt += full - combat.enemies[0].health;
                }
                dealt / seconds
            };
            spread((1..=BOUTS).map(bout)).0
        }

        #[test]
        #[ignore = "prints what a flurry earns in the fight itself; run it by name with --ignored --nocapture"]
        fn damage_a_second_in_the_fight_table() {
            for seconds in [4.0, 10.0, 30.0] {
                println!("\ndamage a second over {seconds} seconds, on floors 1, 3, 5, 8, 10");
                for (who, kind) in every_kind().filter(|(_, k)| k.attack() == AttackKind::Melee) {
                    print!("{:<26}", format!("{:?}, {kind:?}", who.class));
                    for depth in [1, 3, 5, 8, 10] {
                        print!(" {:>6.1}", fought(who, kind, depth, seconds));
                    }
                    println!();
                }
            }
        }

        #[test]
        fn a_swashbuckler_s_flurry_is_a_burst_and_not_free_damage() {
            let sword = |class: Class, depth, seconds| {
                fought(class.into(), WeaponKind::Sword, depth, seconds)
            };
            for depth in [1, 5, 10] {
                let over = |seconds| {
                    sword(Class::Swashbuckler, depth, seconds)
                        / sword(Class::Barbarian, depth, seconds)
                };
                // Measured, against a Barbarian's sword: 1.23 to 1.52 times
                // as much over the four seconds of a flurry from rest...
                let burst = over(4.0);
                assert!((1.15..=1.55).contains(&burst), "floor {depth}: {burst}");
                // ...and 1.03 to 1.2 over half a minute, the arm long spent.
                let long = over(30.0);
                assert!((0.95..=1.25).contains(&long), "floor {depth}: {long}");
            }
        }

        /// What a minute of fighting comes to against four at a time on the
        /// floor at `depth`, by someone who swings when they can, dodges
        /// half the blows they see coming, blocks a fifth, parries a tenth, and
        /// uses both skills whenever there is a use for them: the damage
        /// dealt a second, the maximum healths lost a minute, and how often
        /// the passive with `sigil` was told of in that time. `ch` has
        /// nothing worn that answers, and with `rules` false no rules either.
        fn waged(
            ch: &Character,
            rules: bool,
            sigil: Option<crate::sigils::Sigil>,
            seed: u64,
            depth: u32,
        ) -> [f32; 3] {
            use crate::{
                combat::{Attack, Combat, Controls, DEATH_TIME, Enemy, Event, Mind, Swing},
                grid::AsciiGrid,
                skills::SLOTS,
                world::World,
            };
            use engine::glam::Vec2;
            const DT: f32 = 1.0 / 60.0;
            const SECONDS: f32 = 60.0;
            let mut told = 0;
            let wall = "#################";
            let mut rows = vec![wall];
            rows.extend(["#...............#"; 15]);
            rows.push(wall);
            let grid = AsciiGrid::new(&rows);
            let middle = Vec2::splat(8.5);
            let mut world = World::with_class(Run::new(seed), ch.class);
            world.character = ch.clone();
            world.apply_gear();
            let mut c = Combat::new();
            c.fighter = world.combat.fighter.clone();
            c.fighter.gear = crate::enchants::Gear::NONE;
            if !rules {
                c.fighter.take_rules(std::iter::empty());
            }
            c.fighter.rise();
            let mut rng = Rng::new(seed ^ 0x5eed);
            let (mut pos, mut dealt, mut lost, mut events) = (middle, 0.0, 0.0, Vec::new());
            // What is done about the blow each enemy has begun.
            let (mut swings, mut held, mut answer) = (0u32, 0.0, 0.0);
            for tick in 0..(SECONDS / DT) as u32 {
                c.enemies
                    .retain(|e| !matches!(e.mind, Mind::Dying { t } if t > DEATH_TIME));
                while c.enemies.iter().filter(|e| e.is_alive()).count() < 4 {
                    let kind = *rng.pick(&[
                        EnemyKind::Skeleton,
                        EnemyKind::Ghoul,
                        EnemyKind::Skeleton,
                        EnemyKind::Wight,
                    ]);
                    let way = Vec2::from_angle(rng.range(0.0, std::f32::consts::TAU));
                    let at = (pos + way * 5.0).clamp(Vec2::splat(1.6), Vec2::splat(15.4));
                    let mut e = Enemy::new(kind, rng.chance(0.1), depth, at);
                    e.loot_seed = rng.next_u64();
                    e.mind = Mind::Chasing;
                    c.enemies.push(e);
                }
                let living = c.enemies.iter().filter(|e| e.is_alive());
                let near = living
                    .min_by(|a, b| {
                        a.pos
                            .distance_squared(pos)
                            .total_cmp(&b.pos.distance_squared(pos))
                    })
                    .unwrap();
                let (toward, far) = (
                    (near.pos - pos).normalize_or(Vec2::NEG_Y),
                    near.pos.distance(pos) - near.stats.radius,
                );
                let within = |seconds: f32| {
                    c.enemies.iter().any(|e| {
                        matches!(e.mind, Mind::WindingUp { t } if e.stats.windup - t < seconds)
                            && e.pos.distance(pos) < 2.5
                    })
                };
                // A guard up early blocks, and one up late parries.
                let (coming, seen) = (within(0.12), within(0.4));
                if !seen {
                    answer = rng.unit();
                }
                let melee = c.fighter.weapon.attack == Attack::Melee;
                let ready = c.fighter.swing == Swing::Ready;
                let mut controls = Controls::tap(ready && (!melee || far < c.fighter.weapon.reach));
                // Every fourth swing is a heavy, held a third of a second.
                if melee && (held > 0.0 || controls.attack_pressed && swings % 4 == 3) {
                    held += DT;
                    controls.attack_held = held < 0.35;
                    if !controls.attack_held {
                        held = 0.0;
                    }
                }
                swings += u32::from(controls.attack_pressed);
                if coming && answer < 0.5 {
                    controls.dodge = true;
                    controls.move_dir = toward.perp();
                } else if coming && answer < 0.6 || seen && (0.6..0.8).contains(&answer) {
                    controls.guard = true;
                } else if tick % 7 == 0 {
                    let slot = (tick as usize / 7) % SLOTS;
                    let usable = c.fighter.skills[slot].is_some_and(|skill| {
                        c.fighter.cooldowns[slot] <= 0.0
                            && far < 3.0
                            && !c.lacking(&grid, skill, pos, toward)
                    });
                    controls.skill = usable.then_some(slot);
                }
                // Steel closes in, and everyone else stands their ground.
                if melee && far > 0.7 && controls.move_dir == Vec2::ZERO {
                    controls.move_dir = toward;
                    pos += toward * 3.0 * DT;
                }
                let before: Vec<f32> = c.enemies.iter().map(|e| e.health.max(0.0)).collect();
                let health = c.fighter.health;
                c.tick(&grid, &mut pos, toward, controls, DT, &mut events);
                told += events
                    .drain(..)
                    .filter(|e| matches!(e, Event::Perk { sigil: s, .. } if Some(*s) == sigil))
                    .count();
                pos = pos.clamp(Vec2::splat(1.4), Vec2::splat(15.6));
                for (e, was) in c.enemies.iter().zip(before) {
                    dealt += (was - e.health.max(0.0)).max(0.0);
                }
                // Healing counts for as much as not being hurt.
                lost += (health - c.fighter.health.max(0.0)) / c.fighter.max_health;
                if c.fighter.is_dead() {
                    c.fighter.rise();
                }
            }
            [dealt / SECONDS, lost, told as f32]
        }

        #[test]
        #[ignore = "prints what the passives' rules are worth in a fight; run it by name with --ignored --nocapture"]
        fn what_the_rules_are_worth_table() {
            const DEPTH: u32 = 12;
            const FIGHTS: u64 = 48;
            // `who` at level 20 with the first passives, and `pick` if any.
            let learned = |who: Wearer, seed, pick: Option<&str>| {
                let mut ch = kept_up_with(who, wields(who)[0], seed, 10);
                ch.level = 20;
                training::refresh(&mut ch);
                for i in 0..ch.perks.len() {
                    let def = training::def_of(&ch, i).unwrap();
                    let known = def.level < training::PICK_LEVELS[0] || Some(def.key) == pick;
                    ch.perks[i].state = if known {
                        PerkState::Trained
                    } else {
                        PerkState::Trainable
                    };
                }
                ch
            };
            let worth = |who, pick: Option<&training::PerkDef>, rules| {
                let mut sum = [0.0; 3];
                for seed in 1..=FIGHTS {
                    let ch = learned(who, seed, pick.map(|def| def.key));
                    let sigil = pick.map(|def| def.sigil);
                    for (sum, x) in sum.iter_mut().zip(waged(&ch, rules, sigil, seed, DEPTH)) {
                        *sum += x / FIGHTS as f32;
                    }
                }
                sum
            };
            let tables = std::thread::scope(|s| {
                let of = |who: Wearer| {
                    let plain = worth(who, None, false);
                    let first = worth(who, None, true);
                    let line = |name: &str, x: [f32; 3], y: [f32; 3]| {
                        let share = |a: f32, b: f32| (a / b - 1.0) * 100.0;
                        format!(
                            "  {name:<20} deals {:>6.1} ({:>+4.0}%)  loses {:>5.2} ({:>+4.0}%)  told {:>5.1}\n",
                            x[0],
                            share(x[0], y[0]),
                            x[1],
                            share(x[1], y[1]),
                            x[2]
                        )
                    };
                    let mut out = format!("{:?}, {:?}\n", who.class, wields(who)[0]);
                    out += &line("no rules", plain, plain);
                    out += &line("those at 2 to 9", first, plain);
                    for def in training::catalogue(who.class) {
                        if def.level >= training::PICK_LEVELS[0] {
                            out += &line(def.key, worth(who, Some(def), true), first);
                        }
                    }
                    out
                };
                let all: Vec<_> = goers()
                    .into_iter()
                    .map(|who| s.spawn(move || of(who)))
                    .collect();
                all.into_iter()
                    .map(|t| t.join().unwrap())
                    .collect::<String>()
            });
            println!("\n{tables}");
        }

        #[test]
        fn a_flintlock_s_shot_is_worth_a_few_blows_and_fells_nothing_whole() {
            use crate::flintlock;
            const SEEDS: u64 = 12;
            for depth in 1..=FLOORS {
                let mut sum = [0.0; 4];
                for seed in 0..SEEDS {
                    let ch = kept_up_character(Class::Swashbuckler, seed, depth);
                    let w = crate::derived::weapon(&ch);
                    let shot = flintlock::damage(&ch, depth);
                    let blade = w.damage / (w.windup + w.recover);
                    let found = [
                        shot / w.damage,
                        shot / flintlock::RELOAD / blade,
                        shot / Foe::Skeleton.health(depth),
                        shot / Foe::Ghoul.health(depth),
                    ];
                    // However good the blade, what is whole still stands.
                    assert!(found[2] < 1.0 && found[3] < 1.0, "{depth}: {found:?}");
                    for (s, f) in sum.iter_mut().zip(found) {
                        *s += f / SEEDS as f32;
                    }
                }
                let [blows, more, skeleton, ghoul] = sum;
                // Measured: 2.3 blows on the first floor to 3.4 on the tenth, as
                // the blade quickens; 18% of what the blade deals; 0.37 to 0.53
                // of a skeleton, and 0.53 to 0.76 of a ghoul.
                assert!((2.1..=3.7).contains(&blows), "floor {depth}: {blows}");
                // Fired whenever it is loaded, against the blade by itself.
                assert!((0.15..=0.22).contains(&more), "floor {depth}: {more}");
                assert!((0.3..0.65).contains(&skeleton), "floor {depth}: {skeleton}");
                assert!((0.45..0.85).contains(&ghoul), "floor {depth}: {ghoul}");
            }
        }

        #[test]
        fn no_race_strays_far_from_a_human_of_its_class() {
            // On the same floors with the same finds. Measured over twelve
            // seeds: a race deals from 8.4% less a second (a Gnome Ranger on
            // the fifth floor) to 4.1% more (an Orc Ranger on the first), and
            // stands from 10% fewer of a skeleton's blows (a Skeleton or a
            // Gnome who is a Mage, on the first) to 10% more (an Orc Mage).
            // What the gifts do in the fight itself is not counted.
            const RUNS: usize = 4;
            let check = |race: Race| {
                for (who, men) in measured() {
                    let runs: Vec<_> = (1..=RUNS as u64).map(|s| kept_up(*who, race, s)).collect();
                    for depth in 1..=FLOORS {
                        let against = |what: &str, f: &dyn Fn(&Standing) -> f32| {
                            let of = |runs: &[Vec<Standing>]| {
                                spread(runs.iter().map(|r| f(&r[depth as usize - 1]))).0
                            };
                            let ratio = of(&runs) / of(&men[..RUNS]);
                            assert!(
                                (0.89..=1.11).contains(&ratio),
                                "{race:?} {:?} on floor {depth}, {what}: {ratio}",
                                who.class
                            );
                        };
                        for kind in wields(*who) {
                            against(kind.def().name, &|s| a_second(s, kind));
                        }
                        against("blows stood", &|s| 1.0 / Blow::Skeleton.share(s, depth));
                    }
                }
            };
            std::thread::scope(|s| {
                for race in Race::ALL {
                    s.spawn(move || check(race));
                }
            });
        }

        // The bands below hold what the table above shows against the
        // design (spec 4.4), wide enough for a small change to the loot and
        // tight enough to catch the enemies falling behind again or running
        // away. Each states the figure measured when it was set.

        /// The mean of `f` over every run of `who` on the floor at
        /// `depth`.
        fn mean(who: impl Into<Wearer>, depth: u32, f: impl Fn(&Standing) -> f32) -> f32 {
            spread(standing_at(who, depth).map(f)).0
        }

        /// Every kind of weapon measured, with whose it is.
        fn every_kind() -> impl Iterator<Item = (Wearer, WeaponKind)> {
            goers()
                .into_iter()
                .flat_map(|who| wields(who).into_iter().map(move |k| (who, k)))
        }

        #[test]
        fn an_ordinary_skeleton_takes_five_or_six_sword_blows_and_three_of_a_greataxe() {
            for depth in 1..=FLOORS {
                let at = |kind, foe| mean(Class::Barbarian, depth, |s| blows(s, kind, foe, depth));
                // Measured: 5.7 to 6.5 blows of a sword, by floor...
                let sword = at(WeaponKind::Sword, Foe::Skeleton);
                assert!((5.0..=7.0).contains(&sword), "floor {depth}: {sword}");
                // ...and 2.7 to 3.2 of a greataxe.
                let greataxe = at(WeaponKind::Greataxe, Foe::Skeleton);
                assert!((2.5..=3.5).contains(&greataxe), "floor {depth}: {greataxe}");
                // A ghoul takes about two thirds as many: 4.0 to 4.6.
                let ghoul = at(WeaponKind::Sword, Foe::Ghoul) / sword;
                assert!((0.6..=0.75).contains(&ghoul), "floor {depth}: {ghoul}");
            }
        }

        #[test]
        fn a_full_heavy_of_a_greataxe_leaves_a_whole_skeleton_a_sliver() {
            for depth in 1..=FLOORS {
                let left = |s: &Standing| heavy_leaves(s, WeaponKind::Greataxe, depth);
                // Measured over 60 seeds: a run in fifty finds enough, early,
                // for its heavy to be the whole of a skeleton, and never by
                // more than 15%. Here, no more than one run on a floor...
                let whole = standing_at(Class::Barbarian, depth).filter(|s| left(s) <= 0.0);
                assert!(whole.count() <= 1, "floor {depth}");
                for s in standing_at(Class::Barbarian, depth) {
                    assert!(left(s) > -0.2, "floor {depth}: {}", left(s));
                }
                // ...and 14% to 25% on average, by floor.
                let mean = mean(Class::Barbarian, depth, left);
                assert!((0.1..=0.35).contains(&mean), "floor {depth}: {mean}");
            }
        }

        #[test]
        fn no_light_blow_finisher_or_shot_fells_an_ordinary_enemy_at_once() {
            for depth in 1..=FLOORS {
                let least = Foe::Ghoul.health(depth).min(Foe::Skeleton.health(depth));
                for (who, kind) in every_kind() {
                    let mut lucky = 0;
                    for s in standing_at(who, depth) {
                        let light = s.weapon(kind).damage;
                        let at = format!("{kind:?} on floor {depth}");
                        assert!(light < least, "{at}: {light}");
                        // Nor a finisher, but for the one lucky run in fifty
                        // whose heaviest weapon does by a hair (1.16 times
                        // at the most, over 60 seeds).
                        if kind.attack() == AttackKind::Melee {
                            let finisher = light * Stroke::Finisher.damage();
                            assert!(finisher < 1.2 * least, "{at}: {finisher}");
                            lucky += usize::from(finisher >= least);
                        }
                    }
                    assert!(lucky <= 1, "{kind:?} on floor {depth}: {lucky} runs");
                }
            }
        }

        #[test]
        fn what_it_takes_to_kill_holds_level_with_depth() {
            // Measured: 0.94 to 1.28 times as many blows as on the first
            // floor, for every kind, floor by floor. The staff is the one
            // that strays, by the same floors for the Mage (1.23) and the
            // Necromancer (1.28): on the eighth, before the last perk.
            for (who, kind) in every_kind() {
                let on = |depth| mean(who, depth, |s| blows(s, kind, Foe::Skeleton, depth));
                let first = on(1);
                for depth in 2..=FLOORS {
                    let ratio = on(depth) / first;
                    assert!(
                        (0.75..=1.3).contains(&ratio),
                        "{kind:?} on floor {depth}: {ratio}"
                    );
                }
            }
        }

        #[test]
        fn a_sub_boss_takes_half_a_minute_and_a_boss_a_minute() {
            // Each on the floors it stands on (spec 4.1a), felled by a
            // Barbarian's sword. Measured: 26 to 32 seconds for the
            // sub-boss, 52 and 61 for the boss.
            for depth in 1..=FLOORS {
                let (foe, band) = match dungeon::floor_kind(depth) {
                    dungeon::FloorKind::SubBoss => (Foe::SubBoss, 24.0..=36.0),
                    dungeon::FloorKind::Boss => (Foe::Boss, 48.0..=72.0),
                    _ => continue,
                };
                let secs = mean(Class::Barbarian, depth, |s| {
                    seconds(s, WeaponKind::Sword, foe, depth)
                });
                assert!(band.contains(&secs), "{foe:?} on floor {depth}: {secs}");
            }
        }

        #[test]
        fn a_rogue_s_poison_makes_up_for_a_dagger_s_light_blows() {
            // A boss's length of a fight, all five doses on it all the way.
            // Measured: a Rogue's dagger and its poison together take 0.84 to
            // 0.93 times as long as a Barbarian's sword, blow on blow, from
            // a step nearer and with a good deal less health behind them.
            for depth in 1..=FLOORS {
                let sword = mean(Class::Barbarian, depth, |s| {
                    seconds(s, WeaponKind::Sword, Foe::Boss, depth)
                });
                let dagger = mean(Class::Rogue, depth, |s| {
                    let bare = seconds(s, WeaponKind::Dagger, Foe::Boss, depth);
                    let health = Foe::Boss.health(depth);
                    let poison = crate::poison::Lasting::Poison.def().doses * s.venom;
                    let share = poison / (health / bare);
                    // It is a help, and not the fight.
                    assert!((0.08..=0.25).contains(&share), "floor {depth}: {share}");
                    health / (health / bare + poison)
                });
                let ratio = dagger / sword;
                assert!((0.75..=1.1).contains(&ratio), "floor {depth}: {ratio}");
            }
        }

        #[test]
        fn an_ordinary_blow_costs_each_class_its_share_of_health() {
            // A bare-handed skeleton's blow on the first floor, after the
            // starting kit's armour. Measured: 9.6% of a Barbarian's
            // health, 12% of a Ranger's and 18% of a Mage's.
            let bands = [
                (Class::Barbarian, 0.07..=0.1),
                (Class::Ranger, 0.1..=0.13),
                (Class::Mage, 0.15..=0.2),
            ];
            for (class, band) in bands {
                let share = |depth| mean(class, depth, |s| Blow::Skeleton.share(s, depth));
                let first = share(1);
                assert!(band.contains(&first), "{class:?}: {first}");
                // Deeper down it stays about level for one who keeps up, as
                // their health and armour grow with the blows. Measured:
                // 0.71 to 1.18 times the first floor's.
                for depth in 2..=FLOORS {
                    let ratio = share(depth) / first;
                    assert!(
                        (0.65..=1.3).contains(&ratio),
                        "{class:?} on floor {depth}: {ratio}"
                    );
                }
            }
        }

        #[test]
        fn a_boss_fells_in_three_or_four_clean_hits_and_a_mage_in_two_or_three() {
            let share = |class, blow: Blow, depth| mean(class, depth, |s| blow.share(s, depth));
            let hits = |class| (1.0 / share(class, Blow::Boss, 1)).ceil() as u32;
            // On the first floor. Measured: the sub-boss's blow takes 27% of
            // a Ranger's health and the boss's 35%...
            let sub_boss = share(Class::Ranger, Blow::SubBoss, 1);
            assert!((0.25..=0.34).contains(&sub_boss), "{sub_boss}");
            let boss = share(Class::Ranger, Blow::Boss, 1);
            assert!((0.33..=0.4).contains(&boss), "{boss}");
            // ...so the boss fells a Barbarian or a Ranger in three or four
            // clean hits, and a Mage in two or three.
            for class in [Class::Barbarian, Class::Ranger] {
                assert!((3..=4).contains(&hits(class)), "{class:?}");
            }
            assert!((2..=3).contains(&hits(Class::Mage)));
            // Deeper down the boss's blow never takes much more than half of
            // a Barbarian's or a Ranger's health, on average. Measured: at
            // most 50%, the Ranger's on the tenth floor.
            for class in [Class::Barbarian, Class::Ranger] {
                for depth in 1..=FLOORS {
                    let boss = share(class, Blow::Boss, depth);
                    assert!(boss < 0.55, "{class:?} on floor {depth}: {boss}");
                }
            }
        }

        #[test]
        fn a_bloat_s_burst_hurts_but_never_fells_anyone_whole() {
            // At its very worst, taken against its body, unguarded and
            // undodged, after armour, by a character who keeps up. Measured:
            // 13% (a Barbarian) to 34% (a Mage) of their health on average
            // and 50% at most; an elite's 74% at most.
            let worst = |class, depth, elite| {
                let burst = EnemyKind::Bloat.burst().unwrap();
                let blow = enemy_stats(EnemyKind::Bloat, elite, depth).damage * burst.damage;
                spread(
                    standing_at(class, depth)
                        .map(move |s| blow * (1.0 - turned(s.armour, blow)) / s.health),
                )
            };
            for class in Class::ALL {
                for depth in 1..=FLOORS {
                    let at = format!("{class:?} on floor {depth}");
                    let (mean, _, most) = worst(class, depth, false);
                    assert!(mean > 0.1 && most < 0.6, "{at}: {mean} {most}");
                    let (_, _, most) = worst(class, depth, true);
                    assert!(most < 0.9, "{at}: an elite's {most}");
                }
            }
        }

        #[test]
        fn a_mage_s_pool_still_fells_a_roomful() {
            // On the first floor, by direct hits alone. Measured: 5.0
            // skeletons a pool with a staff and 6.7 with a wand, about four
            // fifths of the 6.1 and 8.3 of weaker enemies and dearer casts.
            let pool = |kind| mean(Class::Mage, 1, |s| skeletons_a_pool(s, kind, 1));
            let (staff, wand) = (pool(WeaponKind::Staff), pool(WeaponKind::Wand));
            assert!((4.8..=6.5).contains(&staff), "{staff}");
            assert!((6.5..=8.5).contains(&wand), "{wand}");
        }
    }
}
