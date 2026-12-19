//! Currency (spec 4.5): what the player's deeds pay in coin, and what of a
//! dead character's purse passes to the next run. Pure game logic.
//!
//! The coin itself is [`crate::items::Character::currency`]. It is earned
//! in the dungeon and by selling ([`crate::shop`]), and spent in [Town] on
//! goods and on training ([`crate::training`]).

// Seam: laid out for the Town; goes when the world is wired to it.
#![allow(dead_code)]

use crate::{growth::Deed, rng::Rng};

/// The share of the currency held at death that passes to the next run.
pub const CARRY_OVER: f32 = 0.05;

/// What `deed` pays in coin on a floor at `depth` (1 is the first floor).
/// Often nothing. `rng` is the deed's own stream, so the same seed pays the
/// same.
pub fn coins(deed: Deed, depth: u32, rng: &mut Rng) -> u64 {
    let _ = (deed, depth, rng);
    0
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
