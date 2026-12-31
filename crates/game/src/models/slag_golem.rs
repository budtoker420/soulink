//! The slag golem.

use super::*;

// STAND-IN: the slag golem's body, joints and gear are another's.
pub(super) fn slag_golem(art: &mut Art) {
    cave_troll(art);
}

pub(super) const SLAG_GOLEM: Joints = CAVE_TROLL;

/// What glows in it by its own light (see [`Rig::glow_parts`]).
pub(super) fn slag_golem_glow(_art: &mut Art) {}
