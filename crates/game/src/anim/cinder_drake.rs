//! How a cinder drake stands and moves. Each function answers for it where
//! [`super`] asks every kind in turn; see the one of the same name there for
//! what is asked.

use super::*;

// STAND-IN: every pose of the cinder drake's is another's.
const LIKE: EnemyKind = EnemyKind::CaveTroll;

pub(super) fn stand() -> Pose {
    super::stand(LIKE)
}

/// Its blows beside its plain one, each drawn back, landed and carried
/// through. STAND-IN: every one of them is its plain blow yet.
pub(super) fn blow(_who: Figure, _manner: Manner) -> Option<[Pose; 3]> {
    None
}

pub(super) fn drawn_back() -> Pose {
    super::drawn_back(LIKE)
}

pub(super) fn landed() -> Pose {
    super::landed(LIKE)
}

pub(super) fn carried_through() -> Pose {
    super::carried_through(LIKE)
}

pub(super) fn reeling() -> Pose {
    super::reeling(LIKE)
}

pub(super) fn gait() -> Gait {
    super::gait(LIKE)
}

pub(super) fn run_gait() -> Gait {
    super::run_gait(LIKE)
}

/// Walking, given what the walk every kind shares makes of it.
pub(super) fn walking(_pose: Pose, _gait: &Gait, phase: f32) -> Pose {
    super::walk(LIKE, phase)
}

/// Running a player down, given what the run every kind shares makes of it.
pub(super) fn running(_pose: Pose, _gait: &Gait, phase: f32) -> Pose {
    super::run(LIKE, phase)
}

pub(super) fn gathered() -> Pose {
    super::gathered(LIKE)
}

pub(super) fn braced() -> Pose {
    super::braced(LIKE)
}

/// Rushing, `gone` tiles of the way; `phase` is where its stride then is.
pub(super) fn charging(gone: f32, _phase: f32) -> Pose {
    super::charging(LIKE, gone)
}

pub(super) fn worked_up(feat: Feat) -> Pose {
    super::worked_up(LIKE, feat)
}

pub(super) fn let_go(feat: Feat) -> Pose {
    super::let_go(LIKE, feat)
}

/// Standing about, given its stand with a breath in it.
pub(super) fn idle(_pose: Pose, clock: f32) -> Pose {
    super::idle(LIKE, clock)
}

pub(super) fn dying(from: Pose, p: f32) -> Pose {
    super::dying(LIKE, from, p)
}

/// Breathing fire, `p` of the way (0 to 1) through the breath, its head
/// going a little from side to side with it.
pub(super) fn breathing(_p: f32, _clock: f32) -> Pose {
    let_go(Feat::Breath)
}
