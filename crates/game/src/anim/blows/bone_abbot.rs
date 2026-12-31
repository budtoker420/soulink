//! The bone abbot's blows beside its plain one: the back of the crozier,
//! and the dead left hand laid on somebody to hold them for it.

use super::*;

pub(super) fn blow(who: Figure, manner: Manner) -> Option<[Pose; 3]> {
    let base = stand(who);
    Some(match manner {
        // Backhanded: the crozier wound right round over its left shoulder,
        // its own arm across its face, and unwound the whole way out to the
        // right. Its plain blow is drawn back the other way.
        Manner::Sweep => {
            let hit = Pose {
                advance: 0.1,
                bow: 0.14,
                twist: -0.15,
                look: 0.1,
                nod: -0.08,
                arms: [limb(1.35, 0.45, 0.05), limb(-0.45, 0.6, 0.5)],
                ..base
            };
            [
                Pose {
                    lift: 0.03,
                    pitch: 0.06,
                    bow: 0.02,
                    twist: 0.95,
                    look: -0.72,
                    nod: 0.08,
                    arms: [limb(1.7, -0.75, 1.2), limb(-0.3, 0.7, 0.4)],
                    ..base
                },
                hit,
                Pose {
                    twist: -0.85,
                    look: 0.6,
                    arms: [limb(1.05, 0.85, 0.1), limb(-0.2, 0.6, 0.6)],
                    ..hit
                },
            ]
        }
        // The open left hand, from beside its ear, straight at the breast.
        Manner::Jab => {
            let hit = Pose {
                lift: 0.02,
                advance: 0.16,
                pitch: -0.1,
                bow: 0.16,
                twist: -0.6,
                look: 0.5,
                arms: [limb(1.2, 0.2, 1.1), limb(1.55, -0.02, 0.02)],
                ..base
            };
            [
                Pose {
                    lift: 0.05,
                    pitch: 0.08,
                    twist: 0.5,
                    look: -0.42,
                    nod: 0.05,
                    arms: [limb(0.35, 0.1, 1.45), limb(0.55, 0.75, 2.35)],
                    ..base
                },
                hit,
                Pose {
                    twist: -0.7,
                    bow: 0.2,
                    ..hit
                },
            ]
        }
        // The hand still out, and the crozier swung up over it on end and
        // brought down on whoever it has hold of.
        Manner::Double => {
            let hit = Pose {
                lift: 0.03,
                advance: 0.16,
                pitch: -0.12,
                bow: 0.34,
                twist: 0.25,
                nod: -0.2,
                look: -0.15,
                arms: [limb(1.12, -0.05, 0.05), limb(0.1, 0.5, 0.6)],
                ..base
            };
            [
                Pose {
                    lift: 0.05,
                    advance: 0.14,
                    pitch: -0.04,
                    bow: 0.06,
                    twist: -0.6,
                    look: 0.5,
                    nod: 0.1,
                    arms: [limb(1.63, -0.34, 1.32), limb(1.42, 0.0, 0.05)],
                    ..base
                },
                hit,
                Pose {
                    bow: 0.42,
                    twist: 0.42,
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

    const KIND: EnemyKind = EnemyKind::BoneAbbot;

    fn wrists(name: &str) -> [Vec3; 2] {
        let joints = models::BONE_ABBOT_RIG.joints;
        let parts = part_transforms(&joints, &named(KIND, name).unwrap());
        [0, 1].map(|s| parts[part::forearm(s)].transform_point3(joints.arms[s][2]))
    }

    #[test]
    fn its_sweep_comes_from_the_other_side_to_its_plain_blow() {
        let [from, at, to] = ["sweep-up", "sweep", "sweep-through"].map(|n| wrists(n)[0]);
        let plain = wrists("windup")[0];
        assert!(from.x < -0.02 && plain.x > from.x + 0.2, "{from} {plain}");
        assert!(at.z < -0.45, "{at}");
        assert!(to.x > 0.4, "{to}");
    }

    #[test]
    fn it_lays_a_hand_on_them_and_strikes_over_it() {
        let ([_, back], [_, out]) = (wrists("jab-up"), wrists("jab"));
        assert!(out.z < back.z - 0.35 && out.z < -0.55, "{back} {out}");
        let ([up, held], [down, _]) = (wrists("double-up"), wrists("double"));
        assert!(held.distance(out) < 0.2, "{held} {out}");
        assert!(
            up.y > 1.15 && down.y < up.y - 0.35 && down.z < -0.4,
            "{up} {down}"
        );
    }

    #[test]
    fn its_blows_are_told_apart_and_land_ahead_of_it() {
        checks::well_struck(
            KIND,
            &[
                (Manner::Sweep, part::forearm(part::RIGHT)),
                (Manner::Jab, part::forearm(part::LEFT)),
                (Manner::Double, part::forearm(part::RIGHT)),
            ],
        );
    }
}
