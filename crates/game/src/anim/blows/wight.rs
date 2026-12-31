//! The wight's blows beside its plain one. Its shield is half of what it
//! fights with: it leads with the face of it, and the sword comes over after.

use super::*;

pub(super) fn blow(who: Figure, manner: Manner) -> Option<[Pose; 3]> {
    let base = stand(who);
    Some(match manner {
        // The shield's whole face driven out from the shoulder. Drawn in
        // tight against its chest first, all of it turned behind it.
        Manner::Jab => {
            let hit = Pose {
                advance: 0.16,
                pitch: -0.08,
                bow: 0.16,
                twist: -0.62,
                nod: 0.04,
                look: 0.55,
                arms: [
                    limb(0.4, 0.35, 2.45),
                    limb(1.25, -0.2, 2.0).rolled(FRAC_PI_2 - 0.62),
                ],
                legs: [limb(-0.5, 0.05, 0.12), limb(0.55, 0.05, 0.5)],
                ..base
            };
            [
                Pose {
                    pitch: 0.1,
                    bow: 0.16,
                    twist: 0.42,
                    nod: 0.12,
                    look: -0.35,
                    arms: [
                        limb(-0.15, 0.35, 0.5),
                        limb(0.0, 0.3, 3.0).rolled(FRAC_PI_2 + 0.42),
                    ],
                    legs: [limb(0.2, 0.05, 0.45), limb(-0.12, 0.05, 0.5)],
                    ..base
                },
                hit,
                Pose {
                    twist: -0.72,
                    bow: 0.22,
                    ..hit
                },
            ]
        }
        // Over the top of the shield while that is still out before it: the
        // sword straight up behind its right shoulder, then chopped down.
        Manner::Double => {
            let hit = Pose {
                advance: 0.2,
                bow: 0.52,
                twist: 0.3,
                nod: -0.3,
                look: -0.2,
                arms: [limb(1.4, -0.1, 0.1), limb(-0.3, 0.5, 1.2).rolled(-0.5)],
                legs: [limb(-0.6, 0.05, 0.2), limb(0.7, 0.05, 0.75)],
                ..base
            };
            [
                Pose {
                    advance: 0.17,
                    pitch: 0.04,
                    bow: -0.02,
                    twist: -0.72,
                    nod: 0.08,
                    look: 0.6,
                    arms: [
                        limb(2.9, 0.0, 0.3),
                        limb(1.25, -0.2, 1.95).rolled(FRAC_PI_2 - 0.72),
                    ],
                    legs: [limb(-0.4, 0.05, 0.15), limb(0.5, 0.05, 0.45)],
                    ..base
                },
                hit,
                Pose {
                    bow: 0.64,
                    twist: 0.48,
                    arms: [limb(0.85, -0.3, 0.2), hit.arms[1]],
                    ..hit
                },
            ]
        }
        // Right down behind the shield on a bent back leg, the sword drawn
        // back level at its hip with the point on its man; and then all of it
        // run out along the blade.
        Manner::Lunge => {
            let hit = Pose {
                advance: 0.2,
                pitch: -0.12,
                bow: 0.62,
                twist: 0.72,
                nod: -0.5,
                look: -0.5,
                arms: [limb(2.15, -0.55, 0.02), limb(-0.75, 0.45, 0.6).rolled(-0.3)],
                legs: [limb(-0.85, 0.04, 0.05), limb(0.95, 0.04, 1.05)],
                ..base
            };
            [
                Pose {
                    advance: -0.1,
                    pitch: 0.1,
                    bow: 0.42,
                    twist: -0.85,
                    nod: -0.2,
                    look: 0.72,
                    arms: [
                        limb(-1.1, 0.15, 1.75),
                        limb(0.7, -0.05, 2.75).rolled(FRAC_PI_2 - 0.85),
                    ],
                    legs: [limb(0.6, 0.1, 1.75), limb(1.2, 0.1, 1.3)],
                    ..base
                },
                hit,
                Pose {
                    bow: 0.72,
                    twist: 0.8,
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

    const KIND: EnemyKind = EnemyKind::Wight;

    fn parts(pose: &Pose) -> [Mat4; part::COUNT] {
        part_transforms(&models::WIGHT_RIG.joints, pose)
    }

    /// Where the end of the forearm on `side` that it strikes with is.
    fn hand(name: &str, side: usize) -> Vec3 {
        let wrist = models::WIGHT_RIG.joints.arms[side][2];
        parts(&named(KIND, name).unwrap())[part::forearm(side)].transform_point3(wrist)
    }

    /// The middle of the shield, and the way its face looks.
    fn shield(name: &str) -> (Vec3, Vec3) {
        let at = parts(&named(KIND, name).unwrap())[part::forearm(part::LEFT)];
        (
            at.transform_point3(models::SHIELD_AT),
            at.transform_vector3(Vec3::NEG_X),
        )
    }

    #[test]
    fn it_leads_with_the_face_of_its_shield() {
        let (back, _) = shield("jab-up");
        let (out, faces) = shield("jab");
        assert!(out.z < back.z - 0.3 && out.z < -0.3, "{back} {out}");
        assert!(faces.z < -0.85, "{faces}");
    }

    #[test]
    fn its_sword_comes_over_the_shield_straight_after() {
        // Begun with the shield where the shove left it.
        let ((from, _), (still, _)) = (shield("jab"), shield("double-up"));
        assert!(from.distance(still) < 0.14, "{from} {still}");
        let (up, down) = (hand("double-up", 0), hand("double", 0));
        assert!(
            up.y > 1.0 && down.y < up.y - 0.4 && down.z < -0.35,
            "{up} {down}"
        );
    }

    #[test]
    fn its_shield_goes_on_from_where_the_shove_left_it() {
        let mut e = Enemy::new(KIND, false, 1, engine::glam::Vec2::ZERO);
        e.strikes = KIND.def().strikes;
        e.manner = Some(Manner::Double);
        e.mind = Mind::WindingUp { t: 0.0 };
        let from = pose_of(&e, 0.0, 0).arms[part::LEFT];
        assert_eq!(from, named(KIND, "jab").unwrap().arms[part::LEFT]);
    }

    #[test]
    fn its_lunge_is_coiled_low_with_the_point_behind_it_and_run_right_out() {
        let head = |name: &str| {
            parts(&named(KIND, name).unwrap())[part::HEAD]
                .transform_point3(models::WIGHT_RIG.joints.neck)
        };
        assert!(head("lunge-up").y < head("windup").y - 0.12);
        let (back, out) = (hand("lunge-up", 0), hand("lunge", 0));
        assert!(back.z > 0.1 && out.z < -0.5, "{back} {out}");
        assert!((0.35..0.75).contains(&out.y), "{out}");
        assert!(hand("windup", 0).distance(back) > 0.3);
    }

    #[test]
    fn its_blows_are_told_apart_and_land_ahead_of_it() {
        checks::well_struck(
            KIND,
            &[
                (Manner::Jab, part::forearm(part::LEFT)),
                (Manner::Double, part::forearm(part::RIGHT)),
                (Manner::Lunge, part::forearm(part::RIGHT)),
            ],
        );
    }
}
