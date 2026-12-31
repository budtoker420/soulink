//! The cinder drake.

use super::*;

// STAND-IN: the cinder drake's body, joints and gear are another's.
pub(super) fn cinder_drake(art: &mut Art) {
    cave_troll(art);
}

pub(super) const CINDER_DRAKE: Joints = CAVE_TROLL;

/// What glows in it by its own light (see [`Rig::glow_parts`]).
pub(super) fn cinder_drake_glow(_art: &mut Art) {}
