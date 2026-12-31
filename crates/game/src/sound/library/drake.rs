//! What a cinder drake sounds like.

use super::*;

// STAND-IN: every one of the cinder drake's sounds is another's.
/// A cinder drake's roar.
pub(super) fn notice_drake(d: &mut Dice) -> Vec<f32> {
    notice_troll(d)
}

/// A cinder drake drawing its neck back to snap.
pub(super) fn tell_drake(d: &mut Dice) -> Vec<f32> {
    tell_heavy(d)
}

/// A cinder drake's fall.
pub(super) fn death_drake(d: &mut Dice) -> Vec<f32> {
    death_troll(d)
}

/// A cinder drake breathing where it lies.
pub(super) fn idle_drake(d: &mut Dice) -> Vec<f32> {
    idle_brute(d)
}

/// A cinder drake crying out at a blow.
pub(super) fn hurt_drake(d: &mut Dice) -> Vec<f32> {
    hurts::hurt_guardian(d)
}

/// A cinder drake's wings cracking open before it swoops.
pub(super) fn brace_drake(d: &mut Dice) -> Vec<f32> {
    brace_troll(d)
}

/// A cinder drake drawing breath, the fire climbing in its throat.
pub(super) fn inhale_drake(d: &mut Dice) -> Vec<f32> {
    heave_troll(d)
}

/// A cinder drake's fire, for as long as the breath lasts.
pub(super) fn breath_drake(d: &mut Dice) -> Vec<f32> {
    gob_lands(d)
}

/// A cinder drake calling imps up out of the fire.
pub(super) fn call_drake(d: &mut Dice) -> Vec<f32> {
    call_brood(d)
}
