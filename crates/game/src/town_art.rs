//! How [Town]'s own things are drawn: the townsfolk, the fixtures and the
//! portal. What and where they are is [`crate::town`].

// Seam: laid out for the Town; goes when the world is wired to it.
#![allow(dead_code)]

use engine::{Scene, glam::Vec2};

use crate::{
    actors::ModelSet,
    town::{Fixture, Npc, Portal},
};

/// Draws one of the townsfolk standing at their place. `player` is where
/// the player stands (they may turn their head, or shift, towards a player
/// who comes close) and `time` the world's clock, for an idle sway.
pub fn draw_npc(scene: &mut Scene, models: &ModelSet, npc: &Npc, player: Vec2, time: f32) {
    let _ = (scene, models, npc, player, time);
}

/// Draws a fixture, with its light if it gives one (a brazier's fire).
/// `brightness` (0 to 1) scales that light, for fades.
pub fn draw_fixture(
    scene: &mut Scene,
    models: &ModelSet,
    fixture: &Fixture,
    time: f32,
    brightness: f32,
) {
    let _ = (scene, models, fixture, time, brightness);
}

/// Draws a portal, as far open as [`Portal::open`] says, with the light it
/// throws. `brightness` (0 to 1) scales that light, for fades.
pub fn draw_portal(
    scene: &mut Scene,
    models: &ModelSet,
    portal: &Portal,
    time: f32,
    brightness: f32,
) {
    let _ = (scene, models, portal, time, brightness);
}
