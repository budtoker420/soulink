//! The skeleton's blows beside its plain one, with whatever it carries: the
//! body does the same for each, and the arms are fitted to the weapon.

use super::*;

pub(super) fn blow(who: Figure, manner: Manner) -> Option<[Pose; 3]> {
    let arms = arms(who.hold, manner)?;
    let mut poses = body(who.hold, manner);
    for (pose, arms) in poses.iter_mut().zip(arms) {
        pose.arms = arms;
    }
    Some(poses)
}

/// All of it but the arms.
fn body(hold: Hold, manner: Manner) -> [Pose; 3] {
    let base = stand(EnemyKind::Skeleton);
    // What is swung round level from the right already, as its plain blow,
    // is swept from the left and follows from the right.
    let from_left = matches!(hold, Hold::Greataxe | Hold::Quarterstaff);
    match manner {
        // Folded down on both legs, and thrown out as long as it is.
        Manner::Lunge => {
            let [mut up, mut hit, mut through] = [
                Pose {
                    advance: -0.12,
                    bow: 0.45,
                    twist: -0.75,
                    nod: -0.35,
                    look: 0.65,
                    legs: [limb(1.0, 0.18, 1.75), limb(1.4, 0.1, 1.35)],
                    ..base
                },
                Pose {
                    advance: 0.2,
                    bow: 0.6,
                    twist: 0.45,
                    nod: -0.5,
                    look: -0.35,
                    legs: [limb(-0.85, 0.05, 0.05), limb(1.05, 0.05, 1.1)],
                    ..base
                },
                Pose {
                    advance: 0.22,
                    bow: 0.72,
                    twist: 0.55,
                    nod: -0.55,
                    look: -0.4,
                    legs: [limb(-0.85, 0.05, 0.05), limb(1.15, 0.05, 1.2)],
                    ..base
                },
            ];
            match hold {
                // Turned further from the player, to hide what is coming.
                Hold::Axe | Hold::Mace | Hold::Greataxe | Hold::Warhammer => {
                    (up.twist, up.look) = (-0.95, 0.8);
                }
                // Square behind the haft, or the left hand is dragged off it.
                Hold::Spear | Hold::Quarterstaff => {
                    (hit.twist, hit.look) = (-0.1, 0.1);
                    (through.twist, through.look) = (0.0, 0.0);
                }
                _ => {}
            }
            [up, hit, through]
        }
        Manner::Sweep if from_left => [
            Pose {
                roll: -0.06,
                bow: 0.12,
                twist: 0.95,
                look: -0.8,
                legs: [limb(-0.05, 0.24, 0.35), limb(0.35, 0.22, 0.4)],
                ..base
            },
            Pose {
                advance: 0.1,
                bow: 0.22,
                twist: -0.2,
                nod: -0.1,
                look: 0.15,
                legs: [limb(-0.35, 0.12, 0.15), limb(0.5, 0.14, 0.6)],
                ..base
            },
            Pose {
                advance: 0.12,
                bow: 0.28,
                twist: -0.85,
                nod: -0.1,
                look: 0.65,
                legs: [limb(-0.35, 0.12, 0.15), limb(0.5, 0.14, 0.6)],
                ..base
            },
        ],
        Manner::Sweep => [
            Pose {
                roll: 0.06,
                bow: 0.12,
                twist: -0.75,
                look: 0.65,
                legs: [limb(-0.05, 0.24, 0.35), limb(0.35, 0.22, 0.4)],
                ..base
            },
            Pose {
                advance: 0.1,
                bow: 0.22,
                twist: 0.45,
                nod: -0.1,
                look: -0.3,
                legs: [limb(-0.35, 0.12, 0.15), limb(0.5, 0.14, 0.6)],
                ..base
            },
            Pose {
                advance: 0.12,
                bow: 0.28,
                twist: 1.0,
                nod: -0.1,
                look: -0.7,
                legs: [limb(-0.35, 0.12, 0.15), limb(0.5, 0.14, 0.6)],
                ..base
            },
        ],
        _ if from_left => [
            Pose {
                advance: 0.05,
                bow: 0.06,
                twist: -0.9,
                look: 0.75,
                legs: [limb(-0.35, 0.12, 0.15), limb(0.5, 0.14, 0.6)],
                ..base
            },
            Pose {
                advance: 0.16,
                bow: 0.32,
                twist: 0.3,
                nod: -0.15,
                look: -0.2,
                legs: [limb(-0.55, 0.08, 0.1), limb(0.65, 0.1, 0.7)],
                ..base
            },
            Pose {
                advance: 0.18,
                bow: 0.36,
                twist: 0.95,
                nod: -0.15,
                look: -0.6,
                legs: [limb(-0.55, 0.08, 0.1), limb(0.65, 0.1, 0.7)],
                ..base
            },
        ],
        _ => [
            Pose {
                advance: 0.05,
                bow: 0.12,
                twist: 0.95,
                look: -0.75,
                legs: [limb(-0.35, 0.12, 0.15), limb(0.5, 0.14, 0.6)],
                ..base
            },
            Pose {
                advance: 0.16,
                bow: 0.3,
                twist: -0.15,
                nod: -0.15,
                look: 0.1,
                legs: [limb(-0.55, 0.08, 0.1), limb(0.65, 0.1, 0.7)],
                ..base
            },
            Pose {
                advance: 0.18,
                bow: 0.34,
                twist: -0.75,
                nod: -0.15,
                look: 0.55,
                legs: [limb(-0.55, 0.08, 0.1), limb(0.65, 0.1, 0.7)],
                ..base
            },
        ],
    }
}

/// The arms, right and left, of each of the three poses. The other hand of
/// a weapon that takes two is on its haft in all of them.
fn arms(hold: Hold, manner: Manner) -> Option<[[Limb; 2]; 3]> {
    Some(match (hold, manner) {
        // Coiled: a blade, a point or a claw drawn back to the hip and
        // aimed, anything with a head to it trailed out low behind.
        (Hold::Sword, Manner::Lunge) => [
            [limb(-0.06, 0.85, 2.26).rolled(0.2), limb(1.35, 0.05, 0.35)],
            [limb(1.17, -0.74, 1.04).rolled(0.16), limb(-0.6, 0.35, 0.35)],
            [limb(1.36, -0.97, 0.91).rolled(0.37), limb(-0.7, 0.35, 0.35)],
        ],
        (Hold::Axe, Manner::Lunge) => [
            [limb(0.32, 0.75, 0.0).rolled(-1.49), limb(1.3, 0.0, 0.3)],
            [limb(0.64, 0.14, 1.63).rolled(-1.38), limb(-0.6, 0.35, 0.35)],
            [limb(0.25, 0.21, 1.73).rolled(-1.2), limb(-0.7, 0.35, 0.35)],
        ],
        (Hold::Mace, Manner::Lunge) => [
            [limb(-0.44, 0.26, 1.43).rolled(-1.5), limb(1.3, 0.0, 0.3)],
            [limb(0.27, 0.8, 1.82).rolled(-1.5), limb(-0.6, 0.35, 0.35)],
            [limb(0.16, 0.7, 1.78).rolled(-1.5), limb(-0.7, 0.35, 0.35)],
        ],
        (Hold::Greataxe, Manner::Lunge) => [
            [
                limb(-0.63, -1.15, 2.08).rolled(-0.72),
                limb(-0.57, -1.15, 2.01),
            ],
            [
                limb(-0.8, -0.6, 2.21).rolled(-0.48),
                limb(-0.57, -1.15, 1.86),
            ],
            [
                limb(-0.8, -0.55, 2.1).rolled(-0.58),
                limb(-0.57, -1.07, 1.84),
            ],
        ],
        (Hold::Warhammer, Manner::Lunge) => [
            [
                limb(-0.58, -1.06, 1.85).rolled(-0.51),
                limb(-0.57, -1.05, 2.0),
            ],
            [
                limb(-0.8, -0.38, 1.9).rolled(-0.34),
                limb(-0.57, -0.96, 1.64),
            ],
            [
                limb(-0.8, -0.39, 1.79).rolled(-0.37),
                limb(-0.57, -0.87, 1.61),
            ],
        ],
        (Hold::Quarterstaff, Manner::Lunge) => [
            [limb(-0.21, 0.99, 2.45).rolled(0.29), limb(1.72, 0.4, 0.41)],
            [limb(-0.39, 0.42, 2.45).rolled(0.43), limb(2.04, 1.2, 0.37)],
            [limb(-0.44, 0.21, 2.45).rolled(0.57), limb(2.09, 1.31, 0.36)],
        ],
        (Hold::Spear, Manner::Lunge) => [
            [
                limb(-0.12, 0.77, 2.45).rolled(-0.51),
                limb(1.75, 0.28, 0.25),
            ],
            [limb(-0.36, 0.19, 2.45).rolled(-0.69), limb(2.02, 1.1, 0.27)],
            [limb(-0.42, 0.03, 2.45).rolled(-0.72), limb(2.06, 1.2, 0.27)],
        ],
        (Hold::Dagger, Manner::Lunge) => [
            [limb(-0.59, 0.54, 1.91).rolled(0.77), limb(1.35, 0.05, 0.35)],
            [limb(0.66, 1.28, 2.05).rolled(0.31), limb(-0.6, 0.35, 0.35)],
            [limb(0.71, 1.24, 2.04).rolled(0.15), limb(-0.7, 0.35, 0.35)],
        ],
        (Hold::Empty, Manner::Lunge) => [
            [limb(-0.95, 0.35, 1.6), limb(1.35, 0.0, 0.3)],
            [limb(2.0, -0.15, 0.0), limb(-0.7, 0.35, 0.3)],
            [limb(1.45, -0.3, 0.1), limb(-0.8, 0.35, 0.3)],
        ],
        // Round level, from as far to one side as the arms go.
        (Hold::Sword, Manner::Sweep) => [
            [limb(0.55, 1.35, 0.0).rolled(-1.32), limb(0.5, 0.4, 0.9)],
            [limb(1.29, 0.74, 0.31).rolled(-0.61), limb(-0.3, 0.5, 0.6)],
            [limb(1.81, 1.35, 0.28).rolled(-0.44), limb(-0.4, 0.6, 0.5)],
        ],
        (Hold::Axe, Manner::Sweep) => [
            [limb(0.16, 1.35, 0.68).rolled(-1.5), limb(0.5, 0.4, 0.9)],
            [limb(1.33, 0.46, 0.0).rolled(0.23), limb(-0.3, 0.5, 0.6)],
            [limb(1.89, 1.35, 0.0).rolled(0.15), limb(-0.4, 0.6, 0.5)],
        ],
        (Hold::Mace, Manner::Sweep) => [
            [limb(-0.12, 0.83, 1.44).rolled(-1.5), limb(0.5, 0.4, 0.9)],
            [limb(0.82, -0.04, 0.0).rolled(0.26), limb(-0.3, 0.5, 0.6)],
            [limb(1.12, -0.32, 0.0).rolled(1.18), limb(-0.4, 0.6, 0.5)],
        ],
        (Hold::Greataxe, Manner::Sweep) => [
            [limb(-0.14, 0.45, 2.15).rolled(0.67), limb(0.57, -0.4, 1.47)],
            [
                limb(-0.57, -0.66, 1.7).rolled(-0.4),
                limb(0.57, -1.12, 0.82),
            ],
            [
                limb(-0.79, -0.89, 2.21).rolled(-0.68),
                limb(-0.57, -1.15, 1.89),
            ],
        ],
        (Hold::Warhammer, Manner::Sweep) => [
            [
                limb(-0.8, -0.8, 2.07).rolled(-0.45),
                limb(-0.57, -1.13, 1.8),
            ],
            [
                limb(-0.57, -0.21, 1.16).rolled(0.01),
                limb(0.57, -0.76, 0.49),
            ],
            [limb(0.16, 0.05, 0.95).rolled(0.66), limb(0.58, -0.66, 0.49)],
        ],
        (Hold::Quarterstaff, Manner::Sweep) => [
            [limb(0.16, 1.35, 2.31).rolled(0.31), limb(1.02, -0.6, 1.3)],
            [
                limb(-0.8, -1.07, 2.18).rolled(0.99),
                limb(0.66, -1.01, 1.09),
            ],
            [
                limb(-0.8, -0.68, 2.41).rolled(1.37),
                limb(0.57, -1.15, 0.88),
            ],
        ],
        (Hold::Spear, Manner::Sweep) => [
            [
                limb(-0.8, -0.96, 2.45).rolled(-0.78),
                limb(2.08, 1.35, 0.15),
            ],
            [
                limb(-0.8, -0.96, 2.29).rolled(-0.23),
                limb(1.82, 1.35, 0.02),
            ],
            [limb(-0.06, 0.8, 2.43).rolled(-0.18), limb(1.83, 0.51, 0.02)],
        ],
        (Hold::Dagger, Manner::Sweep) => [
            [limb(0.04, 1.35, 2.08).rolled(0.43), limb(0.5, 0.4, 0.9)],
            [limb(1.08, 1.35, 2.31).rolled(0.2), limb(-0.3, 0.5, 0.6)],
            [limb(0.59, -1.15, 1.86).rolled(-0.42), limb(-0.4, 0.6, 0.5)],
        ],
        (Hold::Empty, Manner::Sweep) => [
            [limb(0.75, 1.4, 0.2), limb(0.5, 0.4, 0.9)],
            [limb(1.45, 0.05, 0.1), limb(-0.3, 0.5, 0.6)],
            [limb(1.2, -0.5, 0.15), limb(-0.4, 0.6, 0.5)],
        ],
        // Back the way the sweep came, from over the other shoulder.
        (Hold::Sword, Manner::Double) => [
            [limb(1.21, 1.02, 1.44).rolled(-0.16), limb(-0.2, 0.6, 0.6)],
            [limb(0.97, -0.1, 0.66).rolled(-0.51), limb(0.5, 0.35, 1.0)],
            [limb(0.89, 1.15, 0.0).rolled(-1.05), limb(0.7, 0.35, 0.9)],
        ],
        (Hold::Axe, Manner::Double) => [
            [limb(1.32, 1.03, 1.08).rolled(0.36), limb(-0.2, 0.6, 0.6)],
            [limb(1.33, 0.01, 0.0).rolled(0.03), limb(0.5, 0.35, 1.0)],
            [limb(0.91, 0.9, 0.0).rolled(-0.79), limb(0.7, 0.35, 0.9)],
        ],
        (Hold::Mace, Manner::Double) => [
            [limb(1.8, 0.77, 0.0).rolled(0.45), limb(-0.2, 0.6, 0.6)],
            [limb(1.01, -0.34, 0.0).rolled(0.07), limb(0.5, 0.35, 1.0)],
            [limb(0.85, 0.41, 0.0).rolled(-0.8), limb(0.7, 0.35, 0.9)],
        ],
        (Hold::Greataxe, Manner::Double) => [
            [limb(-0.8, -1.15, 2.4).rolled(-0.41), limb(2.16, 1.35, 0.86)],
            [
                limb(-0.7, -0.42, 1.81).rolled(-0.41),
                limb(0.74, -1.15, 0.42),
            ],
            [limb(-0.57, -0.4, 1.7).rolled(0.54), limb(0.41, -0.04, 1.41)],
        ],
        (Hold::Warhammer, Manner::Double) => [
            [limb(0.57, -0.47, 1.85).rolled(1.5), limb(1.56, -0.23, 1.05)],
            [limb(0.57, -1.06, 0.0).rolled(0.26), limb(1.06, -0.04, 0.71)],
            [
                limb(-0.57, -0.62, 1.54).rolled(-0.47),
                limb(0.57, -1.14, 0.18),
            ],
        ],
        (Hold::Quarterstaff, Manner::Double) => [
            [limb(-0.8, -1.15, 2.45).rolled(0.72), limb(1.86, 1.35, 0.63)],
            [limb(-0.8, -1.07, 2.21).rolled(1.2), limb(1.72, 1.35, 0.16)],
            [limb(-0.79, -1.08, 1.92).rolled(1.5), limb(1.29, 0.74, 0.0)],
        ],
        (Hold::Spear, Manner::Double) => [
            [limb(0.62, 0.76, 2.19).rolled(-0.28), limb(1.32, 0.85, 1.66)],
            [limb(-0.8, -1.01, 2.26).rolled(-0.33), limb(1.5, 1.35, 0.61)],
            [
                limb(-0.8, -0.77, 2.44).rolled(-0.56),
                limb(1.87, 1.35, 0.38),
            ],
        ],
        (Hold::Dagger, Manner::Double) => [
            [limb(0.57, -1.15, 1.68).rolled(-0.89), limb(-0.2, 0.6, 0.6)],
            [limb(0.99, 1.35, 2.02).rolled(0.2), limb(0.5, 0.35, 1.0)],
            [limb(0.49, 1.35, 1.89).rolled(0.25), limb(0.7, 0.35, 0.9)],
        ],
        (Hold::Empty, Manner::Double) => [
            [limb(1.0, -0.3, 0.3), limb(1.3, 1.2, 0.7)],
            [limb(-0.2, 0.4, 0.6), limb(1.55, -0.1, 0.05)],
            [limb(-0.3, 0.4, 0.6), limb(0.9, -0.45, 0.15)],
        ],
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::{
        corners, highest, joints_in, mesh_of, moments, off_the_haft, point_of, weapon_in, wrist_of,
    };
    use super::*;

    const KIND: EnemyKind = EnemyKind::Skeleton;
    const MANNERS: [Manner; 3] = [Manner::Lunge, Manner::Sweep, Manner::Double];

    /// All it strikes with in a way of its own, and its bare claws.
    fn fought_with() -> impl Iterator<Item = Option<WeaponKind>> {
        let blades = WeaponKind::ALL
            .into_iter()
            .filter(|w| !w.def().hold.shoots());
        blades.map(Some).chain([None])
    }

    fn striking(weapon: Option<WeaponKind>, manner: Manner) -> Figure {
        Figure {
            manner: Some(manner),
            ..Figure::armed(KIND, weapon)
        }
    }

    fn posed(weapon: Option<WeaponKind>, manner: Manner) -> [Pose; 3] {
        let who = striking(weapon, manner);
        blow(who, manner).unwrap_or_else(|| panic!("{weapon:?} {manner:?}"))
    }

    /// The far end of its weapon, or its nearer hand.
    fn end(weapon: Option<WeaponKind>, pose: &Pose) -> Vec3 {
        weapon.map_or_else(
            || {
                let [right, left] = [0, 1].map(|side| wrist_of(KIND, pose, side));
                if right.z < left.z { right } else { left }
            },
            |w| point_of(w, pose),
        )
    }

    #[test]
    fn each_of_its_blows_is_told_from_the_others_as_it_is_drawn_back() {
        for weapon in fought_with() {
            let drawn = MANNERS.map(|m| posed(weapon, m)[0]);
            for (i, j) in [(0, 1), (0, 2), (1, 2)] {
                let [a, b] = [i, j].map(|n| {
                    let mut points = joints_in(KIND, &drawn[n]);
                    points.push(end(weapon, &drawn[n]));
                    points
                });
                let apart = a.into_iter().zip(b).map(|(a, b)| a.distance(b));
                let most = apart.fold(0.0, f32::max);
                assert!(most > 0.25, "{weapon:?} {i} {j}: {most}");
            }
            // Low for the lunge, whatever is in its hand.
            let neck = drawn.map(|p| joints_in(KIND, &p)[0].y);
            assert!(neck[0] < neck[1] - 0.12 && neck[0] < neck[2] - 0.12);
        }
        // One that shoots has only its shot.
        for weapon in [
            WeaponKind::Bow,
            WeaponKind::Crossbow,
            WeaponKind::Staff,
            WeaponKind::Wand,
        ] {
            assert!(blow(Figure::armed(KIND, Some(weapon)), Manner::Lunge).is_none());
        }
    }

    #[test]
    fn its_blows_land_ahead_of_it_and_a_sweep_goes_from_side_to_side() {
        for weapon in fought_with() {
            for manner in MANNERS {
                let hit = posed(weapon, manner)[1];
                let (at, neck) = (end(weapon, &hit), joints_in(KIND, &hit)[0]);
                assert!(at.z < neck.z - 0.2, "{weapon:?} {manner:?}: {at} {neck}");
                assert!((0.2..0.85).contains(&at.y), "{weapon:?} {manner:?}: {at}");
            }
            let Some(w) = weapon else { continue };
            for manner in [Manner::Sweep, Manner::Double] {
                let [back, _, through] = posed(weapon, manner).map(|p| point_of(w, &p).x);
                assert!(
                    back * through < 0.0,
                    "{w:?} {manner:?}: {back} to {through}"
                );
                assert!(
                    (back - through).abs() > 0.7,
                    "{w:?} {manner:?}: {back} to {through}"
                );
            }
            // The second is drawn back on the side the first went to, and
            // without going far.
            let (first, second) = (posed(weapon, Manner::Sweep), posed(weapon, Manner::Double));
            assert!(
                point_of(w, &first[2]).x * point_of(w, &second[0]).x > 0.0,
                "{w:?}"
            );
            let gone = weapon_in(w, &first[1])
                .0
                .distance(weapon_in(w, &second[0]).0);
            assert!(gone < 0.45, "{w:?}: {gone}");
        }
    }

    #[test]
    fn its_weapon_keeps_off_the_floor_and_both_hands_keep_to_a_long_haft() {
        for weapon in fought_with() {
            let mesh = weapon.map(mesh_of);
            let hold = Hold::of(weapon);
            for manner in MANNERS {
                let who = striking(weapon, manner);
                let from = match manner {
                    Manner::Double => posed(weapon, Manner::Sweep)[1],
                    _ => stand(who),
                };
                for pose in moments(who, from) {
                    let low = joints_in(KIND, &pose).into_iter().map(|p| p.y);
                    assert!(low.fold(f32::MAX, f32::min) > 0.02, "{weapon:?} {manner:?}");
                    let Some((mesh, w)) = mesh.as_ref().zip(weapon) else {
                        continue;
                    };
                    let points = corners(mesh, w, &pose);
                    let low = points.iter().map(|p| p.y).fold(f32::MAX, f32::min);
                    assert!(low > 0.0, "{w:?} {manner:?}: {low}");
                    let high = highest(&points) * ELITE_SCALE;
                    assert!(high < 1.5 + 0.03, "{w:?} {manner:?}: {high}");
                }
                if !hold.both_hands() {
                    continue;
                }
                for pose in posed(weapon, manner) {
                    let off = off_the_haft(weapon.unwrap(), &pose, 0.6);
                    assert!(off < 0.1, "{weapon:?} {manner:?}: {off}");
                }
            }
        }
    }
}
