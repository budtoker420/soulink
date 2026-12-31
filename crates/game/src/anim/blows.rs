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

#[cfg(test)]
pub(super) mod checks {
    use super::*;

    /// What has to be so of every blow of a `kind`'s but its plain one, given
    /// the part that does the striking in each.
    pub fn well_struck(kind: EnemyKind, with: &[(Manner, usize)]) {
        let def = kind.def();
        let joints = def.rig.joints;
        let parts = def.rig.parts(false);
        let who = |manner| Figure {
            manner,
            ..kind.into()
        };
        // Every corner of a part of it in a pose.
        let corners = |pose: &Pose, part: usize| -> Vec<Vec3> {
            let at = part_transforms(&joints, pose)[part];
            let corner = |v: &engine::Vertex| at.transform_point3(v.position.into());
            parts[part].vertices.iter().map(corner).collect()
        };
        // How far apart two poses put whichever of its head, hands and tongue
        // they part the furthest.
        let apart = |a: &Pose, b: &Pose| {
            let tells = [
                part::HEAD,
                part::forearm(part::RIGHT),
                part::forearm(part::LEFT),
                part::middle(0, part::RIGHT) + 1,
            ];
            let middle = |c: Vec<Vec3>| c.iter().sum::<Vec3>() / c.len().max(1) as f32;
            tells
                .map(|part| middle(corners(a, part)).distance(middle(corners(b, part))))
                .into_iter()
                .fold(0.0, f32::max)
        };

        // Every way of striking it has is posed, and no other.
        for (manner, _) in NAMES {
            let has = def.strikes.iter().any(|s| s.manner == manner);
            assert_eq!(of(who(Some(manner))).is_some(), has, "{manner:?}");
            assert_eq!(with.iter().any(|w| w.0 == manner), has, "{manner:?}");
        }

        for (n, &(manner, part)) in with.iter().enumerate() {
            let poses = of(who(Some(manner))).unwrap();
            // Drawn back it is like no other blow of its kind's.
            for other in std::iter::once(None).chain(with[..n].iter().map(|w| Some(w.0))) {
                let gap = apart(&poses[0], &drawn_back(who(other)));
                assert!(gap > 0.2, "{manner:?} is like {other:?}: {gap}");
            }
            // It lands clear in front of the body, about as far as it reaches.
            let front = |pose: &Pose| corners(pose, part).iter().fold(0f32, |f, p| f.max(-p.z));
            let (radius, reach) = (def.stats.radius, def.stats.reach);
            let to = front(&poses[1]);
            assert!(
                (radius + 0.5 * reach..radius + reach + 0.5).contains(&to),
                "{manner:?} lands {to} ahead"
            );
            // And none of it is through the floor, but for the edge of a foot.
            for pose in &poses {
                for part in 0..part::COUNT {
                    let low = corners(pose, part).iter().fold(1f32, |low, p| low.min(p.y));
                    assert!(low > -0.06, "{manner:?}: part {part} at {low}");
                }
            }
        }

        // One hard on the heels of another begins about where that landed.
        for strike in def.strikes {
            if strike.then == Some(Manner::Double) {
                let from = landed(who(Some(strike.manner)));
                let gap = apart(&from, &drawn_back(who(Some(Manner::Double))));
                assert!(gap < 0.5, "{:?}: {gap}", strike.manner);
            }
        }
    }
}
