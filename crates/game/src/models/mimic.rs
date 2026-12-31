//! The mimic.

use super::*;

// STAND-IN: the mimic's body, joints and gear are another's.
pub(super) fn mimic(art: &mut Art) {
    rat(art);
}

pub(super) const MIMIC: Joints = RAT;

pub(super) fn mimic_elite_gear(art: &mut Art) {
    rat_elite_gear(art);
}
