//! Currency (spec 4.5): what the player's deeds pay in coin, and what of a
//! dead character's purse passes to the next run. Pure game logic.
//!
//! The coin itself is [`crate::items::Character::currency`]. It is earned
//! in the dungeon and by selling ([`crate::shop`]), and spent in [Town] on
//! goods and on training ([`crate::training`]).
//!
//! Coin is found, not paid out like wages: an ordinary enemy carries a few
//! coins now and then, an elite always a purse, a sub-boss and a boss a
//! hoard, a chest mostly a handful, a secret room sometimes a little more.
//! Everything is worth more further down, as experience is. Smashed barrels,
//! crates and urns hold no coin. See [`pay`] for the table.

// Seam: laid out for the Town; goes when the world is wired to it.
#![allow(dead_code)]

use crate::{combat::EnemyKind, growth::Deed, rng::Rng};

/// The share of the currency held at death that passes to the next run.
pub const CARRY_OVER: f32 = 0.05;

/// What a deed pays on the first floor: with what chance it pays anything,
/// and if it does, an even roll between the two amounts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pay {
    pub chance: f32,
    pub low: u64,
    pub high: u64,
}

impl Pay {
    const fn new(chance: f32, low: u64, high: u64) -> Self {
        Self { chance, low, high }
    }

    /// What it pays on average on the first floor.
    pub fn mean(self) -> f32 {
        self.chance * (self.low + self.high) as f32 / 2.0
    }
}

/// An ordinary skeleton: two times in five, a few coins.
pub const SKELETON_PAY: Pay = Pay::new(0.4, 1, 5);
/// A ghoul carries a little less, as it is worth a little less experience.
pub const GHOUL_PAY: Pay = Pay::new(0.35, 1, 4);
/// An elite of either kind: always a purse.
pub const ELITE_PAY: Pay = Pay::new(1.0, 6, 15);
/// A sub-boss: a hoard.
pub const SUB_BOSS_PAY: Pay = Pay::new(1.0, 45, 65);
/// A layer's boss: the biggest hoard on its layer.
pub const BOSS_PAY: Pay = Pay::new(1.0, 150, 200);
/// A chest: mostly a handful beside the item it holds.
pub const CHEST_PAY: Pay = Pay::new(0.7, 4, 10);
/// A secret room's hidden door, found: sometimes a little, left by
/// whoever hid the room. Its two chests pay as any chest does.
pub const SECRET_ROOM_PAY: Pay = Pay::new(0.6, 3, 8);
/// How much more every deed pays for each floor further down, as a share of
/// its first-floor pay: the same rate as experience, so double by the sixth.
pub const DEPTH_COIN: f32 = crate::growth::DEPTH_XP;

/// What `deed` pays on the first floor.
pub fn pay(deed: Deed) -> Pay {
    match deed {
        Deed::Slew { elite: true, kind } if !kind.is_boss_tier() => ELITE_PAY,
        Deed::Slew { kind, .. } => match kind {
            EnemyKind::Skeleton => SKELETON_PAY,
            EnemyKind::Ghoul => GHOUL_PAY,
            EnemyKind::Brute => SUB_BOSS_PAY,
            EnemyKind::Lord => BOSS_PAY,
        },
        Deed::OpenedChest => CHEST_PAY,
        Deed::FoundSecretRoom => SECRET_ROOM_PAY,
    }
}

/// What `deed` pays in coin on a floor at `depth` (1 is the first floor).
/// Often nothing. `rng` is the deed's own stream, so the same seed pays the
/// same.
pub fn coins(deed: Deed, depth: u32, rng: &mut Rng) -> u64 {
    let pay = pay(deed);
    if !rng.chance(pay.chance) {
        return 0;
    }
    let base = pay.low + rng.below((pay.high - pay.low) as usize + 1) as u64;
    let deeper = 1.0 + f64::from(DEPTH_COIN) * f64::from(depth.max(1) - 1);
    // A float-to-integer cast saturates, so no depth can overflow it.
    ((base as f64 * deeper).round() as u64).max(1)
}

/// Salts a deed's coin stream so it never lines up with its loot's.
const COIN_SALT: u64 = 0xC014_5EED;

/// The stream a deed's coin is rolled from, on the floor at `depth` of the
/// run with `seed`. `key` names the deed: the loot seed of the enemy slain
/// or the chest opened, or [`door_key`] of a secret room's door. The same
/// deed always pays the same, and its coin roll takes nothing from its loot.
pub fn rng_for(seed: u64, depth: u32, key: u64) -> Rng {
    Rng::for_floor(seed, depth, key ^ COIN_SALT)
}

/// The `key` for [`rng_for`] of the secret door at `tile`.
pub fn door_key(tile: (u32, u32)) -> u64 {
    (u64::from(tile.0) << 32) | u64::from(tile.1)
}

/// What of `held` coin passes to the next run when its owner dies.
pub fn carry_over(held: u64) -> u64 {
    (held as f64 * f64::from(CARRY_OVER)).floor() as u64
}

/// Seconds the HUD keeps showing coin just gained or spent.
pub const GAIN_TIME: f32 = 2.5;

/// Coin gained or spent in the last few moments, for the HUD: a running
/// total that stays up while more keeps coming.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CoinFeed {
    /// Coin gained (or, negative, spent) since the total last went off the
    /// HUD.
    pub change: i64,
    /// Seconds the total has left on show; 0 when there is none to show.
    pub left: f32,
}

impl CoinFeed {
    /// Notes `amount` coin gained, or spent if negative.
    pub fn note(&mut self, amount: i64) {
        if amount != 0 {
            self.change = self.change.saturating_add(amount);
            self.left = GAIN_TIME;
        }
    }

    /// Runs the timer down by `dt` seconds.
    pub fn tick(&mut self, dt: f32) {
        self.left = (self.left - dt).max(0.0);
        if self.left <= 0.0 {
            self.change = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ORDINARY: [Deed; 2] = [
        Deed::Slew {
            kind: EnemyKind::Skeleton,
            elite: false,
        },
        Deed::Slew {
            kind: EnemyKind::Ghoul,
            elite: false,
        },
    ];

    fn every_deed() -> Vec<Deed> {
        let mut deeds = ORDINARY.to_vec();
        deeds.extend([
            Deed::Slew {
                kind: EnemyKind::Skeleton,
                elite: true,
            },
            Deed::Slew {
                kind: EnemyKind::Ghoul,
                elite: true,
            },
            Deed::Slew {
                kind: EnemyKind::Brute,
                elite: false,
            },
            Deed::Slew {
                kind: EnemyKind::Lord,
                elite: false,
            },
            Deed::OpenedChest,
            Deed::FoundSecretRoom,
        ]);
        deeds
    }

    /// What `deed` pays at `depth` over `n` streams, one each, and how many
    /// of them paid nothing.
    fn sample(deed: Deed, depth: u32, n: u64) -> (u64, u64) {
        let mut total = 0;
        let mut none = 0;
        for key in 0..n {
            let paid = coins(deed, depth, &mut rng_for(7, depth, key));
            total += paid;
            none += u64::from(paid == 0);
        }
        (total, none)
    }

    #[test]
    fn the_same_stream_pays_the_same() {
        for deed in every_deed() {
            for key in 0..50 {
                let a = coins(deed, 3, &mut rng_for(11, 3, key));
                let b = coins(deed, 3, &mut rng_for(11, 3, key));
                assert_eq!(a, b, "{deed:?}");
            }
            // And different streams do not all pay alike.
            let paid: std::collections::HashSet<u64> = (0..50)
                .map(|key| coins(deed, 3, &mut rng_for(11, 3, key)))
                .collect();
            assert!(paid.len() > 1, "{deed:?}");
        }
    }

    #[test]
    fn coin_is_found_not_dripped() {
        // Ordinary enemies mostly pay nothing, and only a little when they
        // do.
        for deed in ORDINARY {
            let (total, none) = sample(deed, 1, 4000);
            assert!(
                (2200..3000).contains(&none),
                "{deed:?} paid nothing {none} times"
            );
            let paid = total as f32 / (4000 - none) as f32;
            assert!(paid < 4.0, "{deed:?} paid {paid} when it paid");
            let mean = total as f32 / 4000.0;
            assert!((mean - pay(deed).mean()).abs() < 0.15, "{deed:?}: {mean}");
        }
        // The rest always pay something, but a chest and a secret room not
        // always.
        for deed in every_deed().into_iter().skip(2) {
            let (_, none) = sample(deed, 1, 500);
            match deed {
                Deed::OpenedChest | Deed::FoundSecretRoom => assert!(none > 0 && none < 250),
                _ => assert_eq!(none, 0, "{deed:?}"),
            }
        }
    }

    #[test]
    fn bigger_deeds_pay_more() {
        let mean = |deed| sample(deed, 1, 2000).0 as f32 / 2000.0;
        let skeleton = mean(ORDINARY[0]);
        let ghoul = mean(ORDINARY[1]);
        let elite = mean(Deed::Slew {
            kind: EnemyKind::Ghoul,
            elite: true,
        });
        let sub_boss = mean(Deed::Slew {
            kind: EnemyKind::Brute,
            elite: false,
        });
        let boss = mean(Deed::Slew {
            kind: EnemyKind::Lord,
            elite: false,
        });
        let chest = mean(Deed::OpenedChest);
        let secret = mean(Deed::FoundSecretRoom);
        assert!(ghoul < skeleton, "{ghoul} {skeleton}");
        assert!(elite > 4.0 * skeleton, "{elite} {skeleton}");
        assert!(sub_boss > 4.0 * elite, "{sub_boss} {elite}");
        assert!(boss > 3.0 * sub_boss, "{boss} {sub_boss}");
        assert!(chest > skeleton && chest < elite, "{chest}");
        // A secret room's find is a little on top of its two chests.
        assert!(secret > skeleton && secret < chest, "{secret}");
    }

    #[test]
    fn deeper_pays_more() {
        for deed in every_deed() {
            for key in 0..40 {
                let at = |depth| coins(deed, depth, &mut rng_for(3, 1, key));
                // The same roll, grown: never less further down, double by
                // the sixth floor, and depth 0 counts as the first.
                assert_eq!(at(0), at(1));
                assert_eq!(at(6), 2 * at(1), "{deed:?}");
                let mut last = 0;
                for depth in 1..60 {
                    let now = at(depth);
                    assert!(now >= last, "{deed:?} at {depth}");
                    last = now;
                }
                // No depth is too deep to count.
                assert!(at(u32::MAX) >= at(1));
            }
        }
    }

    #[test]
    fn a_deeds_coin_takes_nothing_from_its_loot() {
        let loot = Rng::for_floor(5, 2, 1234).next_u64();
        assert_ne!(rng_for(5, 2, 1234).next_u64(), loot);
        assert_eq!(rng_for(5, 2, 1234), rng_for(5, 2, 1234));
        assert_ne!(rng_for(5, 2, 1234), rng_for(5, 3, 1234));
        assert_ne!(rng_for(5, 2, 1234), rng_for(6, 2, 1234));
        // Every door has its own key.
        let keys: std::collections::HashSet<u64> = (0..40)
            .flat_map(|x| (0..40).map(move |y| door_key((x, y))))
            .collect();
        assert_eq!(keys.len(), 1600);
    }

    #[test]
    fn a_twentieth_passes_on() {
        assert_eq!(carry_over(0), 0);
        assert_eq!(carry_over(19), 0);
        assert_eq!(carry_over(20), 1);
        assert_eq!(carry_over(1000), 50);
        assert_eq!(carry_over(1999), 99);
        assert!(carry_over(u64::MAX) < u64::MAX / 10);
    }

    #[test]
    fn the_feed_sums_coin_and_lets_it_go() {
        let mut feed = CoinFeed::default();
        feed.note(0);
        assert_eq!(feed, CoinFeed::default());
        feed.note(12);
        feed.tick(1.0);
        feed.note(-30);
        assert_eq!((feed.change, feed.left), (-18, GAIN_TIME));
        feed.tick(GAIN_TIME);
        assert_eq!(feed, CoinFeed::default());
        feed.note(i64::MAX);
        feed.note(i64::MAX);
        assert_eq!(feed.change, i64::MAX);
    }
}
