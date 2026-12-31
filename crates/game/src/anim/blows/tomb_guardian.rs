//! The tomb guardian's blows beside its plain one: the maul swung round it
//! level, and a fist of stone to open the way for the maul.

use super::*;

pub(super) fn blow(who: Figure, manner: Manner) -> Option<[Pose; 3]> {
    let base = stand(who);
    Some(match manner {
        // Turned right away, the maul dragged out level behind its right
        // side; and round, the whole trunk after it, to as far on the left.
        Manner::Sweep => {
            let hit = Pose {
                advance: 0.08,
                bow: 0.28,
                twist: 0.45,
                nod: -0.1,
                look: -0.35,
                arms: [limb(0.1, 0.72, 1.25), limb(-0.5, 0.75, 0.6)],
                legs: [limb(-0.35, 0.26, 0.3), limb(0.45, 0.26, 0.55)],
                ..base
            };
            [
                Pose {
                    pitch: 0.05,
                    bow: 0.24,
                    twist: -1.05,
                    nod: 0.05,
                    look: 0.85,
                    arms: [limb(-0.2, 0.9, 1.55), limb(0.15, 0.2, 1.2)],
                    legs: [limb(0.1, 0.3, 0.6), limb(0.3, 0.3, 0.6)],
                    ..base
                },
                hit,
                Pose {
                    twist: 1.05,
                    look: -0.8,
                    arms: [limb(0.25, -0.6, 1.0).rolled(1.6), limb(-0.6, 0.8, 0.6)],
                    ..hit
                },
            ]
        }
        // The left fist, from the hip. The maul hangs in the other hand.
        Manner::Jab => {
            let hit = Pose {
                advance: 0.14,
                pitch: -0.06,
                bow: 0.2,
                twist: -0.62,
                nod: 0.05,
                look: 0.5,
                arms: [limb(0.05, 0.55, 0.35), limb(1.42, 0.02, 0.05)],
                legs: [limb(-0.3, 0.16, 0.15), limb(0.42, 0.16, 0.4)],
                ..base
            };
            [
                Pose {
                    pitch: 0.05,
                    bow: 0.12,
                    twist: 0.52,
                    nod: 0.1,
                    look: -0.42,
                    arms: [limb(0.55, 0.35, 0.35), limb(-0.95, 0.3, 2.05)],
                    legs: [limb(0.2, 0.16, 0.35), limb(-0.1, 0.16, 0.3)],
                    ..base
                },
                hit,
                Pose {
                    twist: -0.72,
                    bow: 0.24,
                    ..hit
                },
            ]
        }
        // The fist left out to measure by, and the maul stood on end beside
        // its helm in the other; then down into the floor. Its slam is
        // heaved up in both hands, off bent knees.
        Manner::Crush => {
            let hit = Pose {
                advance: 0.12,
                bow: 0.62,
                twist: 0.2,
                nod: -0.35,
                look: -0.1,
                arms: [limb(0.3, -0.15, 0.85).rolled(1.0), limb(-0.55, 0.6, 0.7)],
                legs: [limb(-0.55, 0.16, 0.35), limb(0.75, 0.16, 0.95)],
                ..base
            };
            [
                Pose {
                    advance: 0.08,
                    pitch: 0.04,
                    bow: -0.05,
                    twist: -0.55,
                    nod: 0.08,
                    look: 0.48,
                    arms: [limb(0.36, 0.35, 2.4), limb(1.3, 0.05, 0.1)],
                    legs: [limb(-0.25, 0.14, 0.12), limb(0.3, 0.14, 0.15)],
                    ..base
                },
                hit,
                Pose {
                    bow: 0.64,
                    twist: 0.28,
                    ..hit
                },
            ]
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const KIND: EnemyKind = EnemyKind::TombGuardian;

    fn wrists(name: &str) -> [Vec3; 2] {
        let joints = models::TOMB_GUARDIAN_RIG.joints;
        let parts = part_transforms(&joints, &named(KIND, name).unwrap());
        [0, 1].map(|s| parts[part::forearm(s)].transform_point3(joints.arms[s][2]))
    }

    #[test]
    fn its_sweep_goes_from_one_side_of_it_right_round_to_the_other() {
        let [from, at, to] = ["sweep-up", "sweep", "sweep-through"].map(|n| wrists(n)[0]);
        assert!(from.x > 0.35 && from.z > -0.1 && from.y < 1.0, "{from}");
        assert!(at.z < -0.4, "{at}");
        assert!(to.x < -0.1, "{to}");
    }

    #[test]
    fn its_fist_goes_out_straight_and_the_maul_comes_down_after() {
        let ([_, back], [_, out]) = (wrists("jab-up"), wrists("jab"));
        assert!(out.z < back.z - 0.45 && out.z < -0.45, "{back} {out}");
        let ([up, _], [down, _]) = (wrists("crush-up"), wrists("crush"));
        assert!(up.y > 0.9 && down.y < 0.5 && down.z < -0.3, "{up} {down}");
        // One hand, where the slam is in two.
        let [right, left] = wrists("crush-up");
        assert!(right.distance(left) > 0.5);
        // And the fist stays about where it struck.
        assert!(left.distance(out) < 0.3, "{left} {out}");
    }

    #[test]
    fn its_blows_are_told_apart_and_land_ahead_of_it() {
        checks::well_struck(
            KIND,
            &[
                (Manner::Sweep, part::forearm(part::RIGHT)),
                (Manner::Jab, part::forearm(part::LEFT)),
                (Manner::Crush, part::forearm(part::RIGHT)),
            ],
        );
    }
}
