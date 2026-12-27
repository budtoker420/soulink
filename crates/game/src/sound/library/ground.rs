//! The ground underfoot, what the player wears as they walk, and their heart.

use super::wood_knock;
use crate::sound::dsp::*;

/// The player's foot on the caves' wet grit and rock.
pub(super) fn step_grit(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// The player's foot on the burning deep's cinders.
pub(super) fn step_cinder(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// The player's foot on [Town]'s cobbles, in the open air.
pub(super) fn step_cobble(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// Plate shifting on the player as they walk.
pub(super) fn worn_plate(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// Mail shifting on the player as they walk.
pub(super) fn worn_mail(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// Leather creaking on the player as they walk.
pub(super) fn worn_leather(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// The player's own heart, when there is little life left.
pub(super) fn heartbeat(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}
