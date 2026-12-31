//! The spider's blows beside its plain one, for which it rears: said, as
//! the rest of its poses are, by where its feet are.

use super::*;

/// `feet` with the front one on `side` moved so far out, up and ahead.
fn pawing(mut feet: Feet, side: usize, [out, up, ahead]: [f32; 3]) -> Feet {
    let sign = if side == part::RIGHT { 1.0 } else { -1.0 };
    feet[0][side] += Vec3::new(sign * out, up, -ahead);
    feet
}

pub(super) fn blow(_who: Figure, manner: Manner) -> Option<[Pose; 3]> {
    let trunk = Pose::UPRIGHT;
    let (right, left) = (part::RIGHT, part::LEFT);
    let planted = || stood([[0.0; 3], [0.0, 0.0, 0.04], [0.0; 3], [0.0; 3]]);
    match manner {
        // Flattened to the floor and drawn back over its hind legs, the
        // front pair folded up beside its fangs; then all of it stretched
        // out along the ground.
        Manner::Lunge => Some([
            footed(
                Pose {
                    advance: -0.1,
                    bow: 0.1,
                    nod: -0.25,
                    ..trunk
                },
                -0.045,
                stood([
                    [0.02, 0.15, -0.12],
                    [0.05, 0.0, -0.02],
                    [0.05, 0.0, 0.0],
                    [0.03, 0.0, 0.02],
                ]),
            ),
            footed(
                Pose {
                    advance: 0.2,
                    bow: -0.06,
                    nod: -0.3,
                    ..trunk
                },
                -0.03,
                stood([
                    [-0.08, 0.08, 0.26],
                    [-0.05, 0.03, 0.22],
                    [0.0, 0.0, -0.03],
                    [-0.02, 0.0, -0.1],
                ]),
            ),
            footed(
                Pose {
                    advance: 0.19,
                    bow: 0.02,
                    nod: 0.1,
                    look: 0.15,
                    ..trunk
                },
                -0.035,
                stood([
                    [-0.09, 0.01, 0.2],
                    [-0.04, 0.0, 0.17],
                    [0.0, 0.0, -0.02],
                    [0.0, 0.0, -0.06],
                ]),
            ),
        ]),
        // One front leg cocked high and stabbed down.
        Manner::Jab => Some([
            footed(
                Pose {
                    advance: -0.02,
                    roll: -0.06,
                    bow: -0.14,
                    twist: -0.2,
                    look: 0.15,
                    ..trunk
                },
                0.015,
                pawing(planted(), right, [0.03, 0.41, 0.0]),
            ),
            footed(
                Pose {
                    advance: 0.07,
                    bow: -0.02,
                    twist: 0.15,
                    ..trunk
                },
                0.0,
                pawing(planted(), right, [-0.12, 0.12, 0.22]),
            ),
            footed(
                Pose {
                    advance: 0.07,
                    bow: 0.02,
                    twist: 0.18,
                    nod: 0.1,
                    ..trunk
                },
                -0.005,
                pawing(planted(), right, [-0.12, 0.01, 0.18]),
            ),
        ]),
        // And then the other, over the top of it.
        Manner::Double => {
            let stuck = || pawing(planted(), right, [-0.1, 0.02, 0.14]);
            Some([
                footed(
                    Pose {
                        advance: 0.05,
                        roll: 0.06,
                        bow: -0.14,
                        twist: 0.22,
                        look: -0.15,
                        ..trunk
                    },
                    0.015,
                    pawing(stuck(), left, [0.03, 0.41, 0.02]),
                ),
                footed(
                    Pose {
                        advance: 0.12,
                        bow: 0.0,
                        twist: -0.18,
                        nod: -0.15,
                        ..trunk
                    },
                    0.0,
                    pawing(stuck(), left, [-0.13, 0.12, 0.27]),
                ),
                footed(
                    Pose {
                        advance: 0.12,
                        bow: 0.04,
                        twist: -0.2,
                        nod: 0.1,
                        ..trunk
                    },
                    -0.005,
                    pawing(stuck(), left, [-0.13, 0.01, 0.22]),
                ),
            ])
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spider_springs_and_stabs_with_either_foot() {
        checks::well_struck(
            EnemyKind::Spider,
            &[
                (Manner::Lunge, part::forearm(part::RIGHT)),
                (Manner::Jab, part::forearm(part::RIGHT)),
                (Manner::Double, part::forearm(part::LEFT)),
            ],
        );
    }
}
