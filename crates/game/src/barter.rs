//! Paying in treasure (spec 4.6, the Rogue's Barter): what a purchase from
//! one of the townsfolk who trade is paid with. A Rogue with Barter finds no
//! coin at all; the valuables they carry ([`crate::valuables`]) are taken in
//! its place, at the whole of their worth. That is twice what the jeweller
//! gives in coin for them, which is what they are for: treasure buys goods,
//! and is sold only for the coin the trainer asks.
//!
//! What is handed over is chosen for the player, and shown before they buy:
//!
//! - If some of the treasure, with coin to make up the rest, meets the price
//!   exactly, it is the most treasure that does: coin is the dearer to come
//!   by.
//! - If not, no change is given, so it is the pieces that come to the least
//!   over the price. Never a gold circlet where a brooch and a comb would do.
//!
//! For everyone else the price is coin, as ever ([`Payment::of`]).

use crate::{
    items::{Character, Place},
    shop::value,
    traits,
};

/// What one purchase is paid with.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Payment {
    /// Where the treasure handed over lies, in the pack's order.
    pub pieces: Vec<Place>,
    /// What it is worth in all.
    pub treasure: u64,
    /// The coin on top of it.
    pub coin: u64,
    /// How much more than the price it comes to: no change is given.
    pub over: u64,
}

/// What a keeper says when treasure and coin together fall short.
pub const SHORT: &str = "Not enough treasure or coin";

impl Payment {
    /// How `ch` would meet `price`, or `None` if they cannot.
    pub fn of(ch: &Character, price: u64) -> Option<Payment> {
        let mut carried = treasure(ch);
        let all: u64 = sum(carried.iter().map(|&(_, worth)| worth));
        if all.saturating_add(ch.currency) < price {
            return None;
        }
        // The dearest first, so of two ways to the same sum the one with
        // the fewer pieces tends to be found.
        carried.sort_by_key(|&(_, worth)| std::cmp::Reverse(worth));
        let worths: Vec<u64> = carried.iter().map(|&(_, worth)| worth).collect();
        let mut handed = fullest(&worths, price);
        let paid = |handed: &[bool]| {
            sum(worths
                .iter()
                .zip(handed)
                .filter(|&(_, &h)| h)
                .map(|(&w, _)| w))
        };
        if price - paid(&handed) > ch.currency {
            // Nothing meets it exactly. What comes to the least over the
            // price leaves the most behind.
            let kept = fullest(&worths, all.saturating_sub(price));
            handed = kept.into_iter().map(|k| !k).collect();
        }
        let treasure = paid(&handed);
        let mut pieces: Vec<Place> = carried
            .iter()
            .zip(&handed)
            .filter(|&(_, &h)| h)
            .map(|(&(place, _), _)| place)
            .collect();
        pieces.sort_by_key(|place| match place {
            Place::Backpack(i) | Place::Belt(i) => *i,
            Place::Equipped(slot) => slot.index(),
        });
        Some(Payment {
            pieces,
            treasure,
            coin: price.saturating_sub(treasure),
            over: treasure.saturating_sub(price),
        })
    }

    /// What it is, in the words of the shop's status bar, for one who pays
    /// in treasure: "Gold Brooch and 14 coin", "3 treasures worth 118, 6
    /// over". Nothing where it is coin alone.
    pub fn words(&self, ch: &Character) -> Option<String> {
        let first = ch.inventory.get(*self.pieces.first()?)?;
        let mut text = match self.pieces.len() {
            1 => format!("{} worth {}", first.name, self.treasure),
            n => format!("{n} treasures worth {}", self.treasure),
        };
        if self.coin > 0 {
            text += &format!(" and {} coin", self.coin);
        }
        if self.over > 0 {
            text += &format!(", {} over", self.over);
        }
        Some(text)
    }
}

/// All `ch` can pay with: their coin, and for one who barters the worth of
/// the treasure they carry.
pub fn means(ch: &Character) -> u64 {
    sum(treasure(ch).into_iter().map(|(_, worth)| worth)).saturating_add(ch.currency)
}

/// The treasure `ch` carries that a keeper would take as payment, and what
/// each piece counts for: nothing unless they barter.
fn treasure(ch: &Character) -> Vec<(Place, u64)> {
    if !traits::barters(ch) {
        return Vec::new();
    }
    (0..crate::items::BACKPACK_SIZE)
        .map(Place::Backpack)
        .filter_map(|place| {
            let item = ch.inventory.get(place)?;
            item.is_valuable().then(|| (place, value(item)))
        })
        .collect()
}

fn sum(worths: impl Iterator<Item = u64>) -> u64 {
    worths.fold(0, u64::saturating_add)
}

/// The most a sum may come to and still be weighed up coin by coin. Dearer
/// than anything on a stall for a hundred floors down; beyond it
/// [`fullest`] settles for close.
const EXACT: u64 = 1 << 18;

/// Which of `worths` together come nearest to `cap` without passing it.
fn fullest(worths: &[u64], cap: u64) -> Vec<bool> {
    let cap = cap.min(sum(worths.iter().copied()));
    let mut taken = vec![false; worths.len()];
    if cap > EXACT {
        // The dearest that still fits, over and over.
        let mut left = cap;
        for (taken, &worth) in taken.iter_mut().zip(worths) {
            if worth <= left {
                left -= worth;
                *taken = true;
            }
        }
        return taken;
    }
    // For every sum up to the cap, the last piece that first reached it.
    let cap = cap as usize;
    let mut last: Vec<Option<usize>> = vec![None; cap + 1];
    let reached = |last: &[Option<usize>], at: usize| at == 0 || last[at].is_some();
    for (i, &worth) in worths.iter().enumerate() {
        let worth = usize::try_from(worth).unwrap_or(usize::MAX).max(1);
        // Downwards, so no piece is counted twice.
        for at in (worth..=cap).rev() {
            if last[at].is_none() && reached(&last, at - worth) {
                last[at] = Some(i);
            }
        }
    }
    let mut at = (0..=cap)
        .rev()
        .find(|&at| reached(&last, at))
        .unwrap_or_default();
    while let Some(i) = last[at] {
        taken[i] = true;
        at -= usize::try_from(worths[i]).unwrap_or(usize::MAX).max(1);
    }
    taken
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        items::{Class, Item, ItemIds, Rarity, Valuable},
        loot::Smith,
        rng::Rng,
        shop::{Keeper, TradeError},
        traits::Trait,
    };

    /// A Rogue who barters, with `coin` and a common valuable of each of
    /// `kinds` from the first floor.
    fn rogue(coin: u64, kinds: &[Valuable]) -> Character {
        let mut ch = Character::new("Test", Class::Rogue);
        ch.run_trait = Some(Trait::Barter);
        ch.currency = coin;
        let (mut rng, mut ids) = (Rng::new(5), ItemIds::new());
        let mut smith = Smith::new(&mut rng, &mut ids, Class::Rogue, 1);
        for &kind in kinds {
            let item = smith.valuable_of(kind, Rarity::Common);
            ch.inventory.add(item).unwrap();
        }
        ch
    }

    fn worth(kind: Valuable) -> u64 {
        kind.def().worth
    }

    #[test]
    fn a_price_is_met_with_treasure_first_and_coin_for_the_rest() {
        let (brooch, comb) = (Valuable::Brooch, Valuable::Comb);
        let ch = rogue(50, &[brooch, comb, Valuable::Circlet]);
        let price = worth(brooch) + worth(comb) + 2;
        assert!(worth(Valuable::Circlet) > price);
        let payment = Payment::of(&ch, price).unwrap();
        assert_eq!(payment.pieces, [Place::Backpack(0), Place::Backpack(1)]);
        assert_eq!(
            (payment.treasure, payment.coin, payment.over),
            (price - 2, 2, 0)
        );
        assert_eq!(
            payment.words(&ch).unwrap(),
            format!("2 treasures worth {} and 2 coin", price - 2)
        );
    }

    #[test]
    fn nothing_dear_is_handed_over_where_something_cheaper_would_do() {
        // No coin to make up a price, so something is lost: as little as
        // can be, and never the circlet.
        let kinds = [
            Valuable::Circlet,
            Valuable::Brooch,
            Valuable::Goblet,
            Valuable::Comb,
        ];
        let ch = rogue(0, &kinds);
        let price = worth(Valuable::Brooch) - 1;
        let payment = Payment::of(&ch, price).unwrap();
        assert_eq!(payment.pieces, [Place::Backpack(1)]);
        assert_eq!((payment.coin, payment.over), (0, 1));
        assert!(payment.words(&ch).unwrap().ends_with(", 1 over"));
        // Against every way there is to pay, over every price: nothing
        // wastes less, and nothing exact is missed.
        let worths = kinds.map(worth);
        let ways: Vec<u64> = (0u32..1 << worths.len())
            .map(|way| {
                (0..worths.len())
                    .filter(|i| way & (1 << i) != 0)
                    .map(|i| worths[i])
                    .sum()
            })
            .collect();
        let all: u64 = worths.iter().sum();
        for coin in [0, 3, 12] {
            let ch = rogue(coin, &kinds);
            assert_eq!(means(&ch), all + coin);
            for price in 1..=all + coin {
                let payment = Payment::of(&ch, price).unwrap();
                let at = format!("{price} with {coin} coin: {payment:?}");
                let exact = ways
                    .iter()
                    .filter(|&&w| w <= price && price - w <= coin)
                    .max();
                match exact {
                    Some(&most) => assert_eq!((payment.treasure, payment.over), (most, 0), "{at}"),
                    None => {
                        let least = ways.iter().filter(|&&w| w >= price).min().unwrap();
                        assert_eq!((payment.treasure, payment.coin), (*least, 0), "{at}");
                    }
                }
                assert_eq!(payment.treasure + payment.coin, price + payment.over);
                assert!(payment.coin <= coin, "{at}");
            }
            assert_eq!(Payment::of(&ch, all + coin + 1), None);
        }
    }

    #[test]
    fn only_a_rogue_who_barters_pays_in_treasure() {
        let mut ch = rogue(30, &[Valuable::Circlet]);
        ch.run_trait = Some(Trait::Thief);
        assert_eq!(means(&ch), 30);
        assert_eq!(Payment::of(&ch, 31), None);
        let payment = Payment::of(&ch, 30).unwrap();
        assert_eq!((payment.coin, payment.pieces.len()), (30, 0));
        assert_eq!(payment.words(&ch), None);
    }

    #[test]
    fn treasure_buys_from_the_keepers_and_is_theirs_after() {
        for keeper in [Keeper::Merchant, Keeper::Jeweller] {
            let mut ids = ItemIds::new();
            let mut stock = keeper.for_visit(3, 1, Class::Rogue, &mut ids);
            let goods: Item = stock.items[0].clone();
            let price = keeper.buy_price(&goods);
            let mut ch = rogue(0, &[Valuable::Brooch]);
            // A thing it cannot pay for changes nothing.
            let before = (ch.clone(), stock.clone());
            assert_eq!(
                keeper.buy(&mut ch, &mut stock, 0),
                Err(TradeError::CannotAfford)
            );
            assert_eq!((ch.clone(), stock.clone()), before);
            // A pack full of treasure still has room for what it buys.
            let mut rng = Rng::new(8);
            let mut smith = Smith::new(&mut rng, &mut ids, Class::Rogue, 9);
            while ch.inventory.free_backpack_cells() > 0 {
                let piece = smith.valuable_of(Valuable::Goblet, Rarity::Rare);
                ch.inventory.add(piece).unwrap();
            }
            let payment = Payment::of(&ch, price).unwrap();
            let handed: Vec<Item> = payment
                .pieces
                .iter()
                .map(|&p| ch.inventory.get(p).unwrap().clone())
                .collect();
            let had = stock.items.len();
            let place = keeper.buy(&mut ch, &mut stock, 0).unwrap();
            assert_eq!(ch.inventory.get(place), Some(&goods));
            assert_eq!(stock.items.len(), had - 1 + handed.len());
            assert!(stock.items.ends_with(&handed));
            assert_eq!(ch.currency, 0);
        }
    }

    #[test]
    fn a_hoard_past_counting_is_still_paid_from() {
        let worths = vec![u64::from(u32::MAX); 30];
        let taken = fullest(&worths, u64::from(u32::MAX) * 7 + 5);
        assert_eq!(taken.iter().filter(|&&t| t).count(), 7);
        assert_eq!(fullest(&[], 40), Vec::<bool>::new());
        assert_eq!(fullest(&[9], 0), [false]);
    }
}
