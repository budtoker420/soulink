//! What a mimic sounds like.

use super::*;

// STAND-IN: every one of the mimic's sounds is another's.
/// A mimic's lid flung open on whoever came too near.
pub(super) fn notice_mimic(d: &mut Dice) -> Vec<f32> {
    notice_ghoul(d)
}

/// A mimic drawing its lid back to bite.
pub(super) fn tell_mimic(d: &mut Dice) -> Vec<f32> {
    tell_ghoul(d)
}

/// A mimic coming apart, wood and all.
pub(super) fn death_mimic(d: &mut Dice) -> Vec<f32> {
    death_ghoul(d)
}

/// A shut chest that breathes, hardly to be heard.
pub(super) fn idle_mimic(d: &mut Dice) -> Vec<f32> {
    idle_ghoul(d)
}

/// A mimic crying out at a blow.
pub(super) fn hurt_mimic(d: &mut Dice) -> Vec<f32> {
    hurts::hurt_ghoul(d)
}
