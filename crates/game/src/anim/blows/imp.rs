//! The imp's blows beside its plain one: small, quick and dirty, and all of
//! them claws.

use super::*;

pub(super) fn blow(who: Figure, manner: Manner) -> Option<[Pose; 3]> {
    let base = stand(who);
    match manner {
        // A fist tucked in at its ribs behind the other hand, and punched
        // straight out from there.
        Manner::Jab => {
            let hit = Pose {
                advance: 0.1,
                bow: 0.3,
                twist: 0.35,
                look: -0.25,
                nod: -0.2,
                arms: [limb(1.5, -0.05, 0.1), limb(-0.2, 0.35, 1.3)],
                legs: [limb(0.45, 0.15, 1.05), limb(1.1, 0.15, 1.45)],
                ..base
            };
            Some([
                Pose {
                    advance: -0.03,
                    bow: 0.26,
                    twist: -0.35,
                    look: 0.3,
                    nod: -0.1,
                    arms: [limb(-0.55, 0.2, 2.2), limb(1.0, -0.05, 1.3)],
                    legs: [limb(0.75, 0.17, 1.5), limb(1.05, 0.17, 1.55)],
                    ..base
                },
                hit,
                Pose {
                    advance: 0.09,
                    twist: 0.25,
                    arms: [limb(1.35, -0.1, 0.45), limb(0.1, 0.35, 1.3)],
                    ..hit
                },
            ])
        }
        // The other claw flung up out of the first one's reach, and raked
        // down over it.
        Manner::Double => {
            let hit = Pose {
                advance: 0.17,
                bow: 0.42,
                twist: -0.45,
                look: 0.3,
                nod: -0.25,
                arms: [limb(-0.3, 0.5, 0.7), limb(1.5, -0.15, 0.1)],
                legs: [limb(1.15, 0.15, 1.4), limb(0.25, 0.15, 0.85)],
                ..base
            };
            Some([
                Pose {
                    advance: 0.09,
                    bow: 0.2,
                    twist: 0.5,
                    roll: -0.08,
                    look: -0.4,
                    nod: -0.05,
                    arms: [limb(1.1, -0.1, 0.7), limb(1.75, 0.8, 1.1)],
                    legs: [limb(0.5, 0.15, 1.1), limb(1.08, 0.15, 1.45)],
                    ..base
                },
                hit,
                Pose {
                    bow: 0.5,
                    twist: -0.7,
                    arms: [hit.arms[0], limb(0.8, -0.55, 0.3)],
                    ..hit
                },
            ])
        }
        // Squatted right down and wound round behind itself, one long arm
        // out level, to come round like a scythe at the shins.
        Manner::Sweep => {
            let hit = Pose {
                advance: 0.08,
                bow: 0.3,
                twist: 0.45,
                look: -0.35,
                nod: -0.2,
                arms: [limb(1.35, 0.1, 0.05), limb(-0.4, 0.8, 0.5)],
                legs: [limb(0.7, 0.25, 1.4), limb(1.15, 0.25, 1.6)],
                ..base
            };
            Some([
                Pose {
                    bow: 0.3,
                    twist: -1.05,
                    roll: 0.1,
                    look: 0.85,
                    nod: -0.1,
                    arms: [limb(0.15, 1.5, 0.2), limb(1.0, -0.6, 1.0)],
                    legs: [limb(1.25, 0.3, 2.0), limb(1.0, 0.3, 1.75)],
                    ..base
                },
                hit,
                Pose {
                    bow: 0.32,
                    twist: 1.15,
                    look: -0.7,
                    arms: [limb(1.3, -0.35, 0.2), limb(-0.5, 0.9, 0.4)],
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
    fn an_imp_punches_claws_and_scythes() {
        checks::well_struck(
            EnemyKind::Imp,
            &[
                (Manner::Jab, part::forearm(part::RIGHT)),
                (Manner::Double, part::forearm(part::LEFT)),
                (Manner::Sweep, part::forearm(part::RIGHT)),
            ],
        );
    }
}
