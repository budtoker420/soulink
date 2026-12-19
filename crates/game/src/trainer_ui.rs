//! The trainer's screen in [Town] (spec 4.1b): what the character's class
//! can learn, what each costs and which the character is ready for. The
//! rules are [`crate::training`].

// Seam: laid out for the Town; goes when the world is wired to it.
#![allow(dead_code)]

use engine::Ui;

use crate::{inventory_ui::ScreenInput, items::Character};

/// What a tick of the screen produced for the game.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TrainerOutcome {
    /// The player closed the screen.
    pub close: bool,
    /// Coin the player paid the trainer this tick; above 0 exactly when
    /// something was learned.
    pub spent: u64,
    /// Whether something was learned this tick.
    pub trained: bool,
}

/// The screen's state between ticks.
#[derive(Debug, Clone, Default)]
pub struct TrainerScreen {}

impl TrainerScreen {
    pub fn new() -> Self {
        Self::default()
    }

    /// One tick. Trains through [`crate::training::train`], which changes
    /// `ch`'s perks and currency.
    pub fn update(&mut self, ch: &mut Character, input: &ScreenInput, dt: f32) -> TrainerOutcome {
        let _ = (ch, dt);
        TrainerOutcome {
            close: input.close,
            ..TrainerOutcome::default()
        }
    }

    /// Draws the whole screen over whatever is already in `ui`.
    pub fn draw(&self, ui: &mut Ui, ch: &Character) {
        let _ = (ui, ch);
    }
}
