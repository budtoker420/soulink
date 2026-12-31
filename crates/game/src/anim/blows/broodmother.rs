//! The broodmother's blows beside its plain one, for which she rears.

use super::*;

pub(super) fn blow(who: Figure, manner: Manner) -> Option<[Pose; 3]> {
    let base = stand(who);
    match manner {
        // A snap at the legs: drawn back low on all fours, her head tucked
        // in between her shoulders, and shot out along the floor, one
        // forefoot coming up already for the hook that follows it.
        Manner::Jab => {
            let hit = Pose {
                advance: 0.14,
                bow: 0.08,
                nod: -0.3,
                arms: [limb(0.7, 1.0, 0.8), limb(-0.35, 0.21, 0.42)],
                legs: [limb(0.35, 0.3, 1.05); 2],
                ..base
            };
            Some([
                Pose {
                    advance: -0.12,
                    bow: 0.06,
                    nod: 0.3,
                    look: 0.12,
                    arms: [limb(0.03, 0.3, 1.1); 2],
                    legs: [limb(1.0, 0.34, 1.85); 2],
                    ..base
                },
                hit,
                Pose {
                    advance: 0.12,
                    nod: -0.1,
                    look: -0.25,
                    arms: [limb(0.7, 1.0, 0.8), limb(-0.32, 0.21, 0.42)],
                    legs: [limb(0.4, 0.3, 1.1); 2],
                    ..hit
                },
            ])
        }
        // One forefoot hooked up off the floor over the snap, and brought
        // down across it.
        Manner::Double => {
            let hit = Pose {
                advance: 0.2,
                bow: 0.04,
                twist: 0.3,
                look: -0.2,
                nod: -0.1,
                arms: [limb(1.15, 0.05, 0.15), limb(-0.19, 0.08, 0.08)],
                legs: [limb(0.3, 0.3, 0.95); 2],
                ..base
            };
            Some([
                Pose {
                    advance: 0.1,
                    roll: -0.1,
                    bow: -0.14,
                    twist: -0.25,
                    look: 0.2,
                    nod: -0.05,
                    arms: [limb(0.3, 1.9, 0.7), limb(-0.4, 0.3, 0.1)],
                    legs: [limb(0.5, 0.32, 1.25); 2],
                    ..base
                },
                hit,
                Pose {
                    bow: 0.1,
                    twist: 0.5,
                    arms: [limb(0.55, -0.3, 0.2), limb(-0.15, 0.0, 0.32)],
                    ..hit
                },
            ])
        }
        // Half reared and wound right round over her haunches, a foreleg
        // stretched out level: everything before her is swept off its feet.
        Manner::Sweep => {
            let hit = Pose {
                advance: 0.12,
                bow: -0.1,
                twist: 0.4,
                look: -0.35,
                nod: 0.1,
                arms: [limb(1.3, 0.25, 0.05), limb(-0.1, 0.5, 0.4)],
                legs: [limb(0.5, 0.36, 1.2); 2],
                ..base
            };
            Some([
                Pose {
                    advance: -0.04,
                    roll: 0.08,
                    bow: -0.32,
                    twist: -0.85,
                    look: 0.75,
                    nod: 0.25,
                    arms: [limb(0.5, 1.35, 0.15), limb(0.5, 0.0, 1.0)],
                    legs: [limb(0.9, 0.38, 1.75); 2],
                    ..base
                },
                hit,
                Pose {
                    bow: 0.0,
                    twist: 0.95,
                    look: -0.6,
                    arms: [limb(1.1, -0.05, 0.1), limb(0.05, -0.2, 0.1)],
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
    fn a_broodmother_snaps_hooks_and_sweeps() {
        checks::well_struck(
            EnemyKind::Broodmother,
            &[
                (Manner::Jab, part::HEAD),
                (Manner::Double, part::forearm(part::RIGHT)),
                (Manner::Sweep, part::forearm(part::RIGHT)),
            ],
        );
    }
}
