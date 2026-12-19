//! The characters screen: the saved characters, listed by class, to carry
//! one on, start a new one or delete one (spec 4.7). It is the first thing
//! the game shows when there is a character saved.
//!
//! The game hands it each tick ([`SavesScreen::update`]) with the saves in
//! listing order ([`crate::save::in_order`]) until it answers with a
//! [`SavesChoice`].

// Until the game's own side is wired to this.
#![allow(dead_code)]

use engine::{InputState, Ui};

use crate::save::{SaveId, Summary};

/// What the player decided on the characters screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SavesChoice {
    /// Carry on with this character.
    Continue(SaveId),
    /// Start a new character: on to the class screen.
    New,
    /// Delete this character for good. The player has already confirmed
    /// it. The screen stays up; the next tick's list is without it.
    Delete(SaveId),
    /// End the game.
    Quit,
}

/// The screen's state between ticks.
#[derive(Debug, Clone, Default)]
pub struct SavesScreen {}

impl SavesScreen {
    pub fn new() -> Self {
        Self::default()
    }

    /// One tick, with the saved characters in listing order. `Some` when
    /// the player has decided something.
    pub fn update(
        &mut self,
        _saves: &[Summary],
        _input: &InputState,
        _dt: f32,
    ) -> Option<SavesChoice> {
        None
    }

    /// Draws the whole screen over whatever is already in `ui`. `now` is
    /// the time in seconds since the Unix epoch, for saying how long ago
    /// each character was played.
    pub fn draw(&self, _ui: &mut Ui, _saves: &[Summary], _now: u64) {}
}
