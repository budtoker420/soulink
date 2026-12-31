//! The cave troll's blows beside its plain one.

use super::*;

pub(super) fn blow(who: Figure, manner: Manner) -> Option<[Pose; 3]> {
    let base = stand(who);
    match manner {
        // Turned half away, one arm trailed out behind him level with his
        // shoulder, and swung round flat like a felled tree.
        Manner::Sweep => {
            let hit = Pose {
                advance: 0.08,
                bow: 0.3,
                twist: 0.5,
                look: -0.45,
                nod: -0.15,
                arms: [limb(1.2, 0.2, 0.05), limb(-0.1, 0.95, 0.25)],
                legs: [limb(0.25, 0.18, 0.8), limb(0.85, 0.18, 1.15)],
                ..base
            };
            Some([
                Pose {
                    bow: 0.2,
                    twist: -0.95,
                    look: 0.75,
                    nod: 0.0,
                    arms: [limb(0.2, 1.3, 0.1), limb(0.9, -0.45, 0.7)],
                    legs: [limb(0.75, 0.2, 1.25), limb(0.55, 0.2, 1.05)],
                    ..base
                },
                hit,
                Pose {
                    twist: 1.0,
                    look: -0.7,
                    arms: [limb(1.1, -0.1, 0.1), hit.arms[1]],
                    ..hit
                },
            ])
        }
        // The other arm, out where the first one's swing has wound him to,
        // brought back the way that came.
        Manner::Double => {
            let hit = Pose {
                advance: 0.12,
                bow: 0.34,
                twist: -0.4,
                look: 0.35,
                nod: -0.15,
                arms: [limb(-0.3, 0.5, 0.4), limb(1.2, 0.25, 0.05)],
                legs: [limb(0.85, 0.18, 1.15), limb(0.25, 0.18, 0.8)],
                ..base
            };
            Some([
                Pose {
                    advance: 0.06,
                    bow: 0.24,
                    twist: 0.85,
                    look: -0.75,
                    nod: 0.0,
                    arms: [limb(1.05, -0.1, 0.4), limb(0.1, 1.25, 0.15)],
                    legs: [limb(0.3, 0.2, 0.85), limb(0.85, 0.2, 1.2)],
                    ..base
                },
                hit,
                Pose {
                    twist: -1.0,
                    look: 0.7,
                    arms: [hit.arms[0], limb(1.1, -0.1, 0.1)],
                    ..hit
                },
            ])
        }
        // Up on straight legs, both fists together over one shoulder like a
        // man splitting logs, and down into the floor with all of him bent
        // double over them. For his slam he squats, and is square to it.
        Manner::Crush => {
            let down = |yaw: f32, swing: f32, bend: f32| Limb {
                turn: -yaw,
                ..limb(swing, 0.0, bend)
            };
            let hit = Pose {
                advance: 0.14,
                bow: 0.84,
                twist: -0.1,
                nod: -0.45,
                arms: [down(0.3, 1.69, 0.05), down(0.26, 1.67, 0.05)],
                legs: [limb(1.0, 0.24, 1.5), limb(0.7, 0.2, 1.35)],
                ..base
            };
            Some([
                Pose {
                    pitch: 0.05,
                    roll: -0.1,
                    bow: -0.16,
                    twist: 0.35,
                    look: -0.3,
                    nod: 0.2,
                    arms: [limb(2.0, 1.05, 2.0), limb(1.75, 0.35, 2.4)],
                    legs: [limb(0.2, 0.16, 0.45), limb(0.4, 0.16, 0.75)],
                    ..base
                },
                hit,
                Pose {
                    bow: 0.9,
                    nod: -0.3,
                    arms: [down(0.3, 1.7, 0.2), down(0.26, 1.68, 0.2)],
                    legs: [limb(1.1, 0.24, 1.65), limb(0.8, 0.2, 1.5)],
                    ..hit
                },
            ])
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_troll_fells_one_way_and_the_other_and_splits() {
        checks::well_struck(
            EnemyKind::CaveTroll,
            &[
                (Manner::Sweep, part::forearm(part::RIGHT)),
                (Manner::Double, part::forearm(part::LEFT)),
                (Manner::Crush, part::forearm(part::RIGHT)),
            ],
        );
    }
}
