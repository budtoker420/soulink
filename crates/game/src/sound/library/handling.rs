//! Handling what is carried, the screens, and what a rare find sounds like.

use super::wood_knock;
use crate::sound::dsp::*;

/// Plate armour picked up, put on or put by.
pub(super) fn handle_plate(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// Mail picked up, put on or put by.
pub(super) fn handle_mail(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// Leather picked up, put on or put by.
pub(super) fn handle_leather(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// Cloth picked up, put on or put by.
pub(super) fn handle_cloth(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// An edged or iron weapon taken in hand or put by.
pub(super) fn handle_blade(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// A bow, a staff or a wooden shield taken in hand or put by.
pub(super) fn handle_wood(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// A ring, an amulet or a trinket picked up, put on or put by.
pub(super) fn handle_jewel(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// A potion's bottle picked up or put on the belt.
pub(super) fn handle_glass(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// The pack opened: a buckle and leather.
pub(super) fn pack_open(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// The pack shut again.
pub(super) fn pack_close(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// The choice moving on a screen: hardly a tick.
pub(super) fn ui_move(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// Something chosen on a screen: a small solid knock.
pub(super) fn ui_press(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// Something rare falling to the floor.
pub(super) fn drop_rare(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// Something epic falling to the floor.
pub(super) fn drop_epic(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// Something legendary falling to the floor: the best sound there is.
pub(super) fn drop_legendary(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}
