//! The score, conducted: which of its loops are heard, and how loud.

use engine::glam::Vec2;

use super::ambience::{self, BedOrder};
use crate::combat::Enemy;

/// The first of the bed slots the score has: a pair for each of its layers,
/// after the ambience's.
const FIRST_SLOT: usize = ambience::SLOTS;
/// The layers that may be heard at once, the Town's and the quiet dungeon's
/// taking turns in one.
const LAYERS: usize = 4;
const _: () = assert!(FIRST_SLOT + 2 * LAYERS <= engine::audio::BEDS);

/// Where the player is, as far as the score cares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// On the screens before a run.
    Title,
    Town,
    Dungeon,
}

/// What the score is told each tick.
#[derive(Debug, Clone, Copy)]
pub struct Scene<'a> {
    pub place: Place,
    pub depth: u32,
    /// Where the player stands.
    pub pos: Vec2,
    /// Every creature on the floor.
    pub enemies: &'a [Enemy],
    /// The player's health, 0..1.
    pub health: f32,
}

/// The state of the score from one tick to the next.
#[derive(Debug, Clone, Default)]
pub struct Score {}

impl Score {
    /// One tick of `dt` seconds: the beds to steer, at full music volume.
    pub fn tick(&mut self, _scene: &Scene, _dt: f32) -> Vec<BedOrder> {
        Vec::new()
    }
}
