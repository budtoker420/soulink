//! How each kind strikes beside its plain blow (see [`crate::combat::Strike`]):
//! for each of its ways, drawn back, landed and carried through. One file to
//! a kind, but for those whose every pose is in a file of its own already.

mod bloat;
mod bone_abbot;
mod broodmother;
mod brute;
mod cave_troll;
mod gaoler;
mod ghoul;
mod imp;
mod lord;
mod rat;
mod skeleton;
mod spider;
mod tomb_guardian;
mod wight;

use super::*;

/// What the poses of each way of striking are called by [`named`].
pub(super) const NAMES: [(Manner, [&str; 3]); 5] = [
    (Manner::Jab, ["jab-up", "jab", "jab-through"]),
    (Manner::Lunge, ["lunge-up", "lunge", "lunge-through"]),
    (Manner::Sweep, ["sweep-up", "sweep", "sweep-through"]),
    (Manner::Crush, ["crush-up", "crush", "crush-through"]),
    (Manner::Double, ["double-up", "double", "double-through"]),
];

/// `who`'s blow drawn back, landed and carried through, if it is not the
/// plain one.
pub(super) fn of(who: Figure) -> Option<[Pose; 3]> {
    let manner = who.manner?;
    match who.kind {
        EnemyKind::Skeleton => skeleton::blow(who, manner),
        EnemyKind::Rat => rat::blow(who, manner),
        EnemyKind::Ghoul => ghoul::blow(who, manner),
        EnemyKind::Bloat => bloat::blow(who, manner),
        EnemyKind::Wight => wight::blow(who, manner),
        EnemyKind::Spider => spider::blow(who, manner),
        EnemyKind::Imp => imp::blow(who, manner),
        EnemyKind::Gaoler => gaoler::blow(who, manner),
        EnemyKind::Brute => brute::blow(who, manner),
        EnemyKind::Lord => lord::blow(who, manner),
        EnemyKind::TombGuardian => tomb_guardian::blow(who, manner),
        EnemyKind::BoneAbbot => bone_abbot::blow(who, manner),
        EnemyKind::Broodmother => broodmother::blow(who, manner),
        EnemyKind::CaveTroll => cave_troll::blow(who, manner),
        EnemyKind::Mimic => mimic::blow(who, manner),
        EnemyKind::Mourner => mourner::blow(who, manner),
        EnemyKind::Grub => grub::blow(who, manner),
        EnemyKind::SlagGolem => slag_golem::blow(who, manner),
        EnemyKind::CinderDrake => cinder_drake::blow(who, manner),
    }
}
