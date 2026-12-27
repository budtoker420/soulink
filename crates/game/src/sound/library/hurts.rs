//! Creatures crying out as they are hurt, and their feet on the floor.

use super::wood_knock;
use crate::sound::dsp::*;

/// A skeleton hurt by a blow that does not stagger it.
pub(super) fn hurt_skeleton(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// A ghoul hurt by a blow that does not stagger it.
pub(super) fn hurt_ghoul(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// A brute hurt by a blow that does not stagger it.
pub(super) fn hurt_brute(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// A lord hurt by a blow that does not stagger it.
pub(super) fn hurt_lord(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// A bloat hurt by a blow that does not stagger it.
pub(super) fn hurt_bloat(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// A rat hurt by a blow that does not stagger it.
pub(super) fn hurt_rat(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// A Tomb Guardian hurt by a blow that does not stagger it.
pub(super) fn hurt_guardian(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// A Bone Abbot hurt by a blow that does not stagger it.
pub(super) fn hurt_abbot(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// A Broodmother hurt by a blow that does not stagger it.
pub(super) fn hurt_broodmother(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// A Cave Troll hurt by a blow that does not stagger it.
pub(super) fn hurt_troll(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// A wight hurt by a blow that does not stagger it.
pub(super) fn hurt_wight(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// A spider hurt by a blow that does not stagger it.
pub(super) fn hurt_spider(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// An imp hurt by a blow that does not stagger it.
pub(super) fn hurt_imp(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// A gaoler hurt by a blow that does not stagger it.
pub(super) fn hurt_gaoler(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// A skeleton's foot: dry bone on stone.
pub(super) fn step_bone(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// A ghoul's or an imp's foot: a bare sole and claws.
pub(super) fn step_claw(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// An armoured foot: a boot, and iron shifting over it.
pub(super) fn step_boot(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// The foot of something huge: the floor feels it.
pub(super) fn step_giant(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}

/// A rat's or a spider's feet: a quick light patter.
pub(super) fn step_patter(d: &mut Dice) -> Vec<f32> {
    wood_knock(d)
}
