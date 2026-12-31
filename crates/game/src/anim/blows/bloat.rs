//! The bloat's blows beside its plain one: its own weight, and that arm.

use super::*;

pub(super) fn blow(who: Figure, manner: Manner) -> Option<[Pose; 3]> {
    let base = stand(who.kind);
    Some(match manner {
        // Both arms thrown up and apart and the gut thrust out at the player,
        // seam and all, before the whole of it is dropped on them.
        Manner::Crush => [
            Pose {
                advance: -0.04,
                pitch: 0.12,
                roll: 0.0,
                bow: -0.42,
                nod: -0.45,
                arms: [limb(2.6, -0.42, 0.2), limb(2.5, -0.6, 0.35)],
                legs: [limb(-0.12, 0.32, 0.05), limb(-0.05, 0.34, 0.05)],
                ..base
            },
            // Down on its fists over its own belly.
            Pose {
                lift: 0.02,
                advance: 0.2,
                roll: 0.0,
                bow: 0.85,
                nod: -0.6,
                arms: [limb(1.3, 0.1, 0.05), limb(1.35, 0.05, 0.15)],
                legs: [limb(0.95, 0.35, 1.35), limb(1.05, 0.35, 1.45)],
                ..base
            },
            // Until the belly is on the floor too.
            Pose {
                lift: 0.03,
                advance: 0.22,
                roll: 0.0,
                bow: 1.0,
                nod: -0.65,
                arms: [limb(1.5, 0.35, 0.1), limb(1.5, 0.45, 0.2)],
                legs: [limb(1.15, 0.4, 1.65), limb(1.2, 0.4, 1.7)],
                ..base
            },
        ],
        // Turned right away with the arm hung out level behind it, as far from
        // the gut as it goes: it is let go like a flail.
        Manner::Sweep => [
            Pose {
                roll: 0.16,
                bow: 0.05,
                twist: -0.6,
                nod: 0.0,
                look: 0.5,
                arms: [limb(0.45, 1.5, 0.15), limb(0.3, 0.5, 0.9)],
                legs: [limb(0.05, 0.3, 0.35), limb(0.3, 0.3, 0.3)],
                ..base
            },
            Pose {
                advance: 0.08,
                roll: -0.05,
                bow: 0.25,
                twist: 0.35,
                look: -0.2,
                arms: [limb(1.35, 0.1, 0.1), limb(-0.5, 0.9, 0.4)],
                legs: [limb(-0.2, 0.2, 0.25), limb(0.45, 0.25, 0.6)],
                ..base
            },
            // Dragged on round after it.
            Pose {
                advance: 0.09,
                roll: -0.14,
                bow: 0.3,
                twist: 1.0,
                look: -0.6,
                arms: [limb(1.15, -0.35, 0.1), limb(-0.6, 1.0, 0.3)],
                legs: [limb(-0.2, 0.2, 0.25), limb(0.45, 0.25, 0.6)],
                ..base
            },
        ],
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::{joints_in, moments, wrist_of};
    use super::*;

    const KIND: EnemyKind = EnemyKind::Bloat;
    const MANNERS: [Manner; 2] = [Manner::Crush, Manner::Sweep];

    fn posed(manner: Manner) -> [Pose; 3] {
        blow(KIND.into(), manner).unwrap()
    }

    #[test]
    fn each_of_its_blows_is_told_from_the_others_as_it_is_drawn_back() {
        let plain = drawn_back(KIND);
        let drawn: Vec<Pose> = MANNERS
            .map(|m| posed(m)[0])
            .into_iter()
            .chain([plain])
            .collect();
        for (i, a) in drawn.iter().enumerate() {
            for b in &drawn[..i] {
                let apart = joints_in(KIND, a).into_iter().zip(joints_in(KIND, b));
                let most = apart.map(|(a, b)| a.distance(b)).fold(0.0, f32::max);
                assert!(most > 0.3, "{i}: {most}");
            }
        }
    }

    #[test]
    fn its_blows_keep_off_the_floor_from_beginning_to_end() {
        for manner in MANNERS {
            let from = stand(KIND);
            let who = Figure {
                manner: Some(manner),
                ..KIND.into()
            };
            for pose in moments(who, from) {
                for p in joints_in(KIND, &pose) {
                    assert!(p.y > 0.02, "{manner:?}: {p}");
                }
            }
        }
    }

    #[test]
    fn it_falls_on_the_player_with_both_fists_or_flails_right_across() {
        let hands = |p: &Pose| [0, 1].map(|side| wrist_of(KIND, p, side));
        let [up, down, _] = posed(Manner::Crush).map(|p| hands(&p));
        for side in [0, 1] {
            // Over its head, and then on the floor at the player's feet.
            assert!(up[side].y > 0.95 && down[side].y < 0.25, "{side}");
            assert!(down[side].z < -0.5, "{side}: {}", down[side]);
        }
        let [back, hit, end] = posed(Manner::Sweep).map(|p| hands(&p)[part::RIGHT]);
        assert!(
            back.x > 0.6 && hit.z < -0.5 && end.x < -0.3,
            "{back} {hit} {end}"
        );
        assert!((back.y - hit.y).abs() < 0.15, "{back} to {hit}");
    }
}
