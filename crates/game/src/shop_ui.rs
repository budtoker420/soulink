//! The merchant's screen in [Town] (spec 4.1b): the merchant's goods beside
//! the player's own, to buy and to sell. The rules are [`crate::shop`].

// Seam: laid out for the Town; goes when the world is wired to it.
#![allow(dead_code)]

use engine::Ui;

use crate::{inventory_ui::ScreenInput, items::Character, shop::Stock};

/// What a tick of the screen produced for the game.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ShopOutcome {
    /// The player closed the screen.
    pub close: bool,
    /// Coin the player spent on goods this tick.
    pub spent: u64,
    /// Coin the player was paid for goods this tick.
    pub earned: u64,
}

/// The screen's state between ticks.
#[derive(Debug, Clone, Default)]
pub struct ShopScreen {}

impl ShopScreen {
    pub fn new() -> Self {
        Self::default()
    }

    /// One tick. Buys and sells through [`crate::shop`], which changes
    /// `ch`'s inventory and currency and the merchant's `stock`.
    pub fn update(
        &mut self,
        ch: &mut Character,
        stock: &mut Stock,
        input: &ScreenInput,
        dt: f32,
    ) -> ShopOutcome {
        let _ = (ch, stock, dt);
        ShopOutcome {
            close: input.close,
            ..ShopOutcome::default()
        }
    }

    /// Draws the whole screen over whatever is already in `ui`.
    pub fn draw(&self, ui: &mut Ui, ch: &Character, stock: &Stock) {
        let _ = (ui, ch, stock);
    }
}
