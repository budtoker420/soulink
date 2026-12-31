//! Altars and the bargains struck at them (spec 4.1f): a gift at a price,
//! both told before anything is accepted. Each bargain is one row
//! ([`Bargain::def`]).
//!
//! One that lasts is kept on the character ([`Character::bargains`]) and does
//! what its [`Effect`]s say, gift and price alike, for as long as it does.
//! One struck at once is over as it is struck, and leaves nothing here.

use crate::{items::Character, training::Effect};
use engine::glam::Vec2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Bargain {
    Flesh,
    Breath,
    Relic,
    Mark,
    Lure,
    Exchange,
    Purse,
    Bell,
}

/// How long what was struck lasts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lasts {
    /// To the end of the run.
    Run,
    /// Until the floor is done with: down its stairs or through its boss's
    /// portal. A visit to [Town] does not end it.
    Floor,
    /// It is over as it is struck.
    Once,
}

/// Everything that is one bargain's own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BargainDef {
    pub name: &'static str,
    /// The word a save knows it by. Never changed once a save may carry it.
    pub key: &'static str,
    /// What is given and what is asked for it, each in a line.
    pub gift: &'static str,
    pub price: &'static str,
    pub lasts: Lasts,
    /// What it does to the numbers for as long as it lasts.
    pub effects: &'static [Effect],
}

impl Bargain {
    pub const ALL: [Bargain; 8] = [
        Bargain::Flesh,
        Bargain::Breath,
        Bargain::Relic,
        Bargain::Mark,
        Bargain::Lure,
        Bargain::Exchange,
        Bargain::Purse,
        Bargain::Bell,
    ];

    /// Its row in the table.
    pub const fn def(self) -> &'static BargainDef {
        match self {
            Self::Flesh => &BargainDef {
                name: "Flesh",
                key: "flesh",
                gift: "10% more damage",
                price: "15% of your maximum health",
                lasts: Lasts::Run,
                effects: &[
                    Effect::MaxHealth(-0.15),
                    Effect::MeleeDamage(0.1),
                    Effect::RangedDamage(0.1),
                    Effect::SpellPower(0.1),
                ],
            },
            Self::Breath => &BargainDef {
                name: "Breath",
                key: "breath",
                gift: "Skills are ready 10% sooner",
                price: "20 of your maximum stamina",
                lasts: Lasts::Run,
                effects: &[Effect::MaxStamina(-20.0), Effect::Cooldown(0.1)],
            },
            Self::Relic => &BargainDef {
                name: "Relic",
                key: "relic",
                gift: "A relic",
                price: "20% of your maximum health",
                lasts: Lasts::Run,
                effects: &[Effect::MaxHealth(-0.2)],
            },
            Self::Mark => &BargainDef {
                name: "Mark",
                key: "mark",
                gift: "Twice the coin",
                price: "You take 20% more damage",
                lasts: Lasts::Floor,
                effects: &[Effect::Coin(1.0), Effect::Harm(0.2)],
            },
            Self::Lure => &BargainDef {
                name: "Lure",
                key: "lure",
                gift: "Twice the luck with what you find",
                price: "Enemies notice you from 50% further",
                lasts: Lasts::Floor,
                effects: &[Effect::Luck(1.0), Effect::Quiet(-0.5)],
            },
            Self::Exchange => &BargainDef {
                name: "Exchange",
                key: "exchange",
                gift: "The same kind of weapon, one rarity better",
                price: "The weapon in your hand",
                lasts: Lasts::Once,
                effects: &[],
            },
            Self::Purse => &BargainDef {
                name: "Purse",
                key: "purse",
                gift: "An epic piece",
                price: "All of your coin",
                lasts: Lasts::Once,
                effects: &[],
            },
            Self::Bell => &BargainDef {
                name: "Bell",
                key: "bell",
                gift: "The whole floor on your map, its secrets too",
                price: "Everything on it comes for you",
                lasts: Lasts::Once,
                effects: &[],
            },
        }
    }

    pub fn from_key(key: &str) -> Option<Bargain> {
        Self::ALL.into_iter().find(|b| b.def().key == key)
    }
}

/// An altar on a floor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Altar {
    pub pos: Vec2,
    /// The way its front faces.
    pub yaw: f32,
    /// What it offers, and what comes of that, is drawn from this.
    pub seed: u64,
    /// Whether its bargain has been struck.
    pub spent: bool,
}

/// The floor is done with, and what was struck until then with it. Whether
/// there was any.
pub fn on_floor(ch: &mut Character) -> bool {
    let had = ch.bargains.len();
    ch.bargains.retain(|b| b.def().lasts == Lasts::Run);
    ch.bargains.len() != had
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{items::Class, traits};

    #[test]
    fn every_bargain_says_what_it_gives_and_what_it_asks() {
        for bargain in Bargain::ALL {
            let def = bargain.def();
            for line in [def.name, def.key, def.gift, def.price] {
                assert!(!line.is_empty() && line.is_ascii(), "{bargain:?}");
            }
            assert_eq!(Bargain::from_key(def.key), Some(bargain));
            // Only what lasts has anything to go on doing.
            assert_eq!(def.lasts == Lasts::Once, def.effects.is_empty());
        }
    }

    #[test]
    fn what_was_struck_until_the_stairs_ends_there() {
        let mut ch = Character::new("Ash", Class::Barbarian);
        let plain = traits::boons(&ch);
        ch.bargains = vec![Bargain::Flesh, Bargain::Mark];
        let struck = traits::boons(&ch);
        assert_eq!((struck.coin, struck.harm), (2.0 * plain.coin, 1.2));
        assert!(on_floor(&mut ch));
        assert_eq!(ch.bargains, [Bargain::Flesh]);
        let left = traits::boons(&ch);
        assert_eq!((left.coin, left.harm), (plain.coin, 1.0));
        assert_eq!(left.max_health, plain.max_health * 0.85);
        assert!(!on_floor(&mut ch));
    }
}
