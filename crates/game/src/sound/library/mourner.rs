//! What a mourner sounds like.

use super::*;

// STAND-IN: every one of the mourner's sounds is another's.
/// A mourner's sobbing caught short as she looks up.
pub(super) fn notice_mourner(d: &mut Dice) -> Vec<f32> {
    notice_wight(d)
}

/// A mourner drawing her arm back.
pub(super) fn tell_mourner(d: &mut Dice) -> Vec<f32> {
    tell_wight(d)
}

/// A mourner's last breath let go.
pub(super) fn death_mourner(d: &mut Dice) -> Vec<f32> {
    death_wight(d)
}

/// A mourner weeping to herself.
pub(super) fn idle_mourner(d: &mut Dice) -> Vec<f32> {
    idle_wight(d)
}

/// A mourner crying out at a blow.
pub(super) fn hurt_mourner(d: &mut Dice) -> Vec<f32> {
    hurts::hurt_wight(d)
}

/// A mourner's keening, climbing for as long as it takes her.
pub(super) fn keen_mourner(d: &mut Dice) -> Vec<f32> {
    toll_abbot(d)
}

/// The keening let go, over all who hear it.
pub(super) fn keen_loosed(d: &mut Dice) -> Vec<f32> {
    blink(d)
}
