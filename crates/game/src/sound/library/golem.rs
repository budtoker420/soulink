//! What a slag golem sounds like.

use super::*;

// STAND-IN: every one of the slag golem's sounds is another's.
/// A slag golem's grate swinging open on its fire.
pub(super) fn notice_golem(d: &mut Dice) -> Vec<f32> {
    notice_guardian(d)
}

/// A slag golem hauling an arm back.
pub(super) fn tell_golem(d: &mut Dice) -> Vec<f32> {
    tell_guardian(d)
}

/// A slag golem's fire going out and its iron coming down.
pub(super) fn death_golem(d: &mut Dice) -> Vec<f32> {
    death_guardian(d)
}

/// A slag golem's bellows.
pub(super) fn idle_golem(d: &mut Dice) -> Vec<f32> {
    idle_brute(d)
}

/// A slag golem ringing at a blow.
pub(super) fn hurt_golem(d: &mut Dice) -> Vec<f32> {
    hurts::hurt_guardian(d)
}

/// A slag golem heaving both arms up to bring them down.
pub(super) fn heave_golem(d: &mut Dice) -> Vec<f32> {
    heave_guardian(d)
}

/// A slag golem raking slag out of its own belly.
pub(super) fn stoke_golem(d: &mut Dice) -> Vec<f32> {
    gather_imp(d)
}
