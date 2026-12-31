//! The mourner.

use super::*;

// STAND-IN: the mourner's body, joints and gear are another's.
pub(super) fn mourner(art: &mut Art) {
    skeleton(art);
}

pub(super) const MOURNER: Joints = SKELETON;

pub(super) fn mourner_elite_gear(art: &mut Art) {
    skeleton_elite_gear(art);
}
