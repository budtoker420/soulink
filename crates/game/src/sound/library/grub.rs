//! What a grub sounds like.

use super::*;

// STAND-IN: every one of the grub's sounds is another's.
/// A grub's head coming up.
pub(super) fn notice_grub(d: &mut Dice) -> Vec<f32> {
    notice_bloat(d)
}

/// A grub rearing to bite.
pub(super) fn tell_grub(d: &mut Dice) -> Vec<f32> {
    tell_bloat(d)
}

/// A grub's length going slack.
pub(super) fn death_grub(d: &mut Dice) -> Vec<f32> {
    death_rat(d)
}

/// A grub working its jaws.
pub(super) fn idle_grub(d: &mut Dice) -> Vec<f32> {
    idle_bloat(d)
}

/// A grub crying out at a blow.
pub(super) fn hurt_grub(d: &mut Dice) -> Vec<f32> {
    hurts::hurt_bloat(d)
}

/// A grub going down through the floor.
pub(super) fn dive_grub(d: &mut Dice) -> Vec<f32> {
    secret_door(d)
}

/// The floor working where a grub is about to come up.
pub(super) fn rumble_grub(d: &mut Dice) -> Vec<f32> {
    heave_guardian(d)
}

/// A grub breaking up out of the floor.
pub(super) fn erupt_grub(d: &mut Dice) -> Vec<f32> {
    slam(d)
}
