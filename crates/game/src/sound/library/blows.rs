//! Weapons biting, the killing blow, and a heavy come to its full charge.

use super::wood_knock;
use crate::sound::dsp::*;

/// A sword's edge going in, over the sound of what it struck.
pub(super) fn bite_blade(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// An axe's head chopping home, over the sound of what it struck.
pub(super) fn bite_axe(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// A mace, a hammer or a staff crushing, over the sound of what it struck.
pub(super) fn bite_blunt(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// A dagger's point going in, over the sound of what it struck.
pub(super) fn bite_knife(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// A bare fist landing, over the sound of what it struck.
pub(super) fn bite_fist(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// The blow that kills: a crack and a drop under it, the player's reward.
pub(super) fn kill_blow(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// A heavy swing held to its full charge: a small tight glint of steel.
pub(super) fn heavy_ready(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}
