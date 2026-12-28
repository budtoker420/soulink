//! The leaderboard: past runs, best first (spec 4.7).

use engine::{InputState, Ui};

use crate::save::PastRun;

/// The least the screen is laid out at.
pub(crate) const LEAST: (u32, u32) = (800, 400);

/// What the player decided on the leaderboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunsChoice {
    /// Back to the characters screen.
    Back,
}

/// The screen's state between ticks.
#[derive(Debug, Clone, Default)]
pub struct RunsScreen {}

impl RunsScreen {
    pub fn new() -> Self {
        Self::default()
    }

    /// The screen is put up: the selection goes to the best run.
    pub fn opened(&mut self) {}

    /// The run selected, by its place in the list.
    pub fn selected(&self) -> usize {
        0
    }

    /// The run under the mouse, while the mouse is the latest thing used.
    pub fn hovered(&self) -> Option<usize> {
        None
    }

    /// One tick, with the past runs ranked ([`crate::save::ranked`]).
    pub fn update(
        &mut self,
        _runs: &[PastRun],
        _input: &InputState,
        _dt: f32,
    ) -> Option<RunsChoice> {
        None
    }

    /// Draws the whole screen over whatever is already in `ui`. `now` is
    /// the time in seconds since the Unix epoch.
    pub fn draw(&self, _ui: &mut Ui, _runs: &[PastRun], _now: u64) {}
}
