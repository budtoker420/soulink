//! The ghoul's blows beside its plain one.

use super::*;

pub(super) fn blow(who: Figure, manner: Manner) -> Option<[Pose; 3]> {
    let base = stand(who.kind);
    Some(match manner {
        // Down on its left hand, the right arm flung out behind it as long as
        // it is: the reach of it is the warning.
        Manner::Sweep => [
            Pose {
                roll: 0.08,
                bow: 0.3,
                twist: -0.75,
                nod: -0.5,
                look: 0.65,
                arms: [limb(0.75, 1.45, 0.2), limb(0.75, 0.1, 0.3)],
                legs: [limb(1.0, 0.3, 1.6), limb(0.8, 0.4, 1.2)],
                ..base
            },
            Pose {
                advance: 0.1,
                roll: -0.05,
                bow: 0.35,
                twist: 0.35,
                nod: -0.4,
                look: -0.2,
                arms: [limb(1.5, 0.2, 0.05), limb(-0.3, 0.7, 0.8)],
                legs: [limb(0.4, 0.3, 0.8), limb(1.05, 0.3, 1.5)],
                ..base
            },
            Pose {
                advance: 0.12,
                roll: -0.08,
                bow: 0.4,
                twist: 0.95,
                nod: -0.4,
                look: -0.7,
                arms: [limb(1.0, -0.45, 0.2), limb(-0.4, 0.8, 0.8)],
                legs: [limb(0.4, 0.3, 0.8), limb(1.05, 0.3, 1.5)],
                ..base
            },
        ],
        // Hunched up behind both claws, the left one cocked.
        Manner::Jab => [
            Pose {
                advance: -0.06,
                bow: 0.1,
                twist: 0.35,
                nod: -0.15,
                look: -0.3,
                arms: [limb(0.45, 0.3, 1.75), limb(-0.1, 0.4, 1.95)],
                legs: [limb(0.6, 0.2, 1.1), limb(1.0, 0.2, 1.4)],
                ..base
            },
            // Out straight from the shoulder, the right held back for what follows.
            Pose {
                advance: 0.12,
                bow: 0.25,
                twist: -0.5,
                nod: -0.2,
                look: 0.4,
                arms: [limb(0.3, 0.55, 1.75), limb(1.55, -0.1, 0.05)],
                legs: [limb(0.3, 0.15, 0.6), limb(1.0, 0.15, 1.3)],
                ..base
            },
            Pose {
                advance: 0.12,
                bow: 0.28,
                twist: -0.6,
                nod: -0.2,
                look: 0.45,
                arms: [limb(0.3, 0.6, 1.8), limb(1.2, -0.15, 0.3)],
                legs: [limb(0.3, 0.15, 0.6), limb(1.0, 0.15, 1.3)],
                ..base
            },
        ],
        // The right claw is up and back behind its ear while the left is still out.
        Manner::Double => [
            Pose {
                advance: 0.08,
                bow: 0.05,
                twist: -0.75,
                nod: -0.15,
                look: 0.6,
                arms: [limb(2.0, -0.3, 1.0), limb(1.1, 0.0, 0.4)],
                legs: [limb(0.4, 0.15, 0.8), limb(1.0, 0.15, 1.35)],
                ..base
            },
            Pose {
                advance: 0.22,
                bow: 0.4,
                twist: 0.5,
                nod: -0.3,
                look: -0.35,
                arms: [limb(1.5, -0.2, 0.05), limb(-0.2, 0.5, 0.7)],
                legs: [limb(0.1, 0.15, 0.35), limb(1.05, 0.15, 1.3)],
                ..base
            },
            Pose {
                advance: 0.24,
                bow: 0.55,
                twist: 0.7,
                nod: -0.35,
                look: -0.4,
                arms: [limb(0.8, -0.4, 0.2), limb(-0.35, 0.5, 0.7)],
                legs: [limb(0.1, 0.15, 0.35), limb(1.05, 0.15, 1.3)],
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

    const KIND: EnemyKind = EnemyKind::Ghoul;
    const MANNERS: [Manner; 3] = [Manner::Sweep, Manner::Jab, Manner::Double];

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
                assert!(most > 0.2, "{i}: {most}");
            }
        }
    }

    #[test]
    fn its_blows_keep_off_the_floor_from_beginning_to_end() {
        for manner in MANNERS {
            let from = if manner == Manner::Double {
                posed(Manner::Jab)[1]
            } else {
                stand(KIND)
            };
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
    fn it_sweeps_long_and_level_and_its_second_claw_follows_the_first() {
        let hand = |p: &Pose, side| wrist_of(KIND, p, side);
        let [back, hit, end] = posed(Manner::Sweep).map(|p| hand(&p, part::RIGHT));
        assert!(
            back.x > 0.5 && hit.z < -0.5 && end.x < -0.3,
            "{back} {hit} {end}"
        );
        let [up, jab, _] = posed(Manner::Jab);
        let (left, right) = (hand(&jab, part::LEFT), hand(&jab, part::RIGHT));
        assert!(left.z < hand(&up, part::LEFT).z - 0.4);
        assert!(left.z < right.z - 0.2, "{left} {right}");
        // The left stays out where it landed as the right goes up.
        let [up, second, _] = posed(Manner::Double);
        assert!(hand(&up, part::LEFT).distance(left) < 0.2);
        assert!(hand(&up, part::RIGHT).y > 0.8);
        assert!(hand(&second, part::RIGHT).z < -0.55);
    }
}
