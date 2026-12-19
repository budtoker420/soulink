//! The class screen: who to be, chosen at the start of a run (spec 4.6).
//!
//! The game puts it up over the town before a new character sets out, and
//! hands it each tick ([`ClassScreen::update`]) until it answers with a
//! [`ClassChoice`].

// Until the game's own side is wired to this.
#![allow(dead_code)]

use engine::{InputState, Ui};

use crate::items::Class;

/// What the player decided on the class screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClassChoice {
    /// Start a run as this class.
    Picked(Class),
    /// Go back to the list of saved characters.
    Back,
}

/// What the screen is told of the run about to start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ClassInfo {
    /// Coin the last character to die passed on, which the new one starts
    /// with. 0 if none.
    pub carried: u64,
    /// Whether there is anywhere to go back to. Without it the screen
    /// offers no way back and never answers [`ClassChoice::Back`].
    pub can_go_back: bool,
}

/// The screen's state between ticks.
#[derive(Debug, Clone)]
pub struct ClassScreen {
    selected: Class,
}

impl Default for ClassScreen {
    fn default() -> Self {
        Self::new()
    }
}

impl ClassScreen {
    /// The screen with the first class picked.
    pub fn new() -> Self {
        Self {
            selected: Class::ALL[0],
        }
    }

    /// The class picked: the one Enter would start as.
    pub fn selected(&self) -> Class {
        self.selected
    }

    /// Picks `class`, as when the screen comes up after a character of
    /// that class.
    pub fn select(&mut self, class: Class) {
        self.selected = class;
    }

    /// One tick. `Some` once the player has decided.
    pub fn update(
        &mut self,
        _input: &InputState,
        _info: &ClassInfo,
        _dt: f32,
    ) -> Option<ClassChoice> {
        None
    }

    /// Draws the whole screen over whatever is already in `ui`.
    pub fn draw(&self, _ui: &mut Ui, _info: &ClassInfo) {}
}
