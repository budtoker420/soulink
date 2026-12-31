//! The rat's blows beside its plain one: all teeth.

use super::*;

pub(super) fn blow(who: Figure, manner: Manner) -> Option<[Pose; 3]> {
    let base = stand(who.kind);
    Some(match manner {
        // Haunches up and nose to the floor, pointed at the player's ankles.
        Manner::Lunge => [
            Pose {
                advance: -0.07,
                pitch: -0.06,
                bow: 0.05,
                nod: -0.3,
                arms: [limb(0.95, 0.35, 0.6); 2],
                legs: [limb(0.55, 0.4, 1.25); 2],
                ..base
            },
            // Off its feet, stretched out from claws to toes.
            Pose {
                lift: 0.07,
                advance: 0.12,
                bow: -0.1,
                nod: -0.1,
                arms: [limb(1.55, 0.12, 0.0); 2],
                legs: [limb(-1.15, 0.25, 0.05); 2],
                ..base
            },
            // Down on what it has caught.
            Pose {
                advance: 0.16,
                bow: 0.05,
                nod: 0.35,
                arms: [limb(0.6, 0.35, 0.2); 2],
                legs: [limb(0.1, 0.35, 1.1); 2],
                ..base
            },
        ],
        // Its head drawn round to one side, a paw off the floor.
        Manner::Jab => [
            Pose {
                advance: -0.04,
                bow: -0.16,
                twist: -0.35,
                nod: 0.2,
                look: -0.35,
                arms: [limb(0.9, 0.2, 1.3), limb(-0.3, 0.2, 1.3)],
                legs: [limb(0.9, 0.3, 1.9); 2],
                ..base
            },
            // Snapped round to the other.
            Pose {
                advance: 0.09,
                bow: -0.02,
                twist: 0.3,
                nod: -0.15,
                look: 0.35,
                arms: [limb(1.35, -0.1, 0.15), limb(-0.2, 0.25, 0.7)],
                legs: [limb(0.6, 0.3, 1.5); 2],
                ..base
            },
            Pose {
                advance: 0.09,
                bow: 0.03,
                twist: 0.45,
                nod: 0.1,
                look: 0.3,
                arms: [limb(0.7, -0.2, 0.3), limb(-0.3, 0.25, 0.8)],
                legs: [limb(0.6, 0.3, 1.5); 2],
                ..base
            },
        ],
        // Half up from where that left it, the other paw raised.
        Manner::Double => [
            Pose {
                advance: 0.05,
                bow: -0.35,
                twist: 0.45,
                nod: 0.3,
                look: 0.2,
                arms: [limb(0.9, 0.1, 0.5), limb(1.5, 0.45, 0.9)],
                legs: [limb(0.8, 0.35, 1.75); 2],
                ..base
            },
            // And snapped back.
            Pose {
                advance: 0.15,
                twist: -0.35,
                nod: -0.1,
                look: -0.3,
                arms: [limb(0.1, 0.3, 0.4), limb(1.4, -0.1, 0.05)],
                legs: [limb(0.35, 0.28, 1.15); 2],
                ..base
            },
            Pose {
                advance: 0.16,
                bow: 0.06,
                twist: -0.5,
                nod: 0.25,
                look: -0.3,
                arms: [limb(-0.1, 0.3, 0.5), limb(0.6, -0.2, 0.3)],
                legs: [limb(0.35, 0.28, 1.15); 2],
                ..base
            },
        ],
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::{joints_in, moments};
    use super::*;

    const KIND: EnemyKind = EnemyKind::Rat;
    const MANNERS: [Manner; 3] = [Manner::Lunge, Manner::Jab, Manner::Double];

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
                assert!(most > 0.09, "{i}: {most}");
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

    /// Its nose, near enough.
    fn nose(pose: &Pose) -> Vec3 {
        let j = models::joints(model_of(KIND)).unwrap();
        part_transforms(&j, pose)[part::HEAD]
            .transform_point3(j.neck + Vec3::new(0.0, -0.02, -0.16))
    }

    #[test]
    fn it_springs_from_low_down_and_snaps_one_way_and_then_the_other() {
        let [low, sprung, _] = posed(Manner::Lunge).map(|p| nose(&p));
        assert!(low.y < nose(&drawn_back(KIND)).y - 0.12, "{low}");
        assert!(sprung.z < low.z - 0.15, "{low} {sprung}");
        let [back, bite, _] = posed(Manner::Jab).map(|p| nose(&p));
        assert!(back.x > 0.05 && bite.x < -0.05, "{back} {bite}");
        // From where the first bite ended, and back across.
        let [up, second, _] = posed(Manner::Double).map(|p| nose(&p));
        assert!(up.distance(bite) < 0.15, "{bite} {up}");
        assert!(second.x > 0.05 && second.z < -0.35, "{second}");
    }
}
