//! The brute's blows beside its plain one.

use super::*;

pub(super) fn blow(who: Figure, manner: Manner) -> Option<[Pose; 3]> {
    let ready = stand(who);
    Some(match manner {
        // The flail out level behind its shoulder at the end of a long arm, its
        // whole trunk wound round after it, and let go right across the front.
        Manner::Sweep => [
            Pose {
                roll: 0.05,
                bow: 0.16,
                twist: -1.0,
                nod: -0.05,
                look: 0.75,
                arms: [limb(1.25, 0.6, 0.2), limb(1.0, -0.1, 0.9)],
                legs: [limb(-0.35, 0.2, 0.3), limb(0.4, 0.2, 0.45)],
                ..ready
            },
            Pose {
                advance: 0.1,
                bow: 0.34,
                twist: 0.5,
                nod: -0.1,
                look: -0.35,
                arms: [limb(1.35, 0.05, 0.1), limb(-0.2, 0.6, 0.7)],
                legs: [limb(-0.35, 0.2, 0.2), limb(0.5, 0.2, 0.55)],
                ..ready
            },
            Pose {
                advance: 0.1,
                bow: 0.3,
                twist: 0.95,
                nod: -0.1,
                look: -0.6,
                arms: [limb(1.35, -0.5, 0.35), limb(-0.35, 0.6, 0.7)],
                legs: [limb(-0.35, 0.2, 0.2), limb(0.5, 0.2, 0.55)],
                ..ready
            },
        ],
        // It lets the flail go on up round its left shoulder, steps through and
        // brings it back the way it came.
        Manner::Double => [
            Pose {
                advance: 0.05,
                roll: -0.05,
                bow: 0.2,
                twist: 1.15,
                nod: -0.05,
                look: -0.85,
                arms: [limb(1.6, -0.75, 1.0), limb(-0.4, 0.6, 0.7)],
                legs: [limb(0.3, 0.2, 0.4), limb(-0.3, 0.2, 0.3)],
                ..ready
            },
            Pose {
                advance: 0.14,
                bow: 0.34,
                twist: -0.35,
                nod: -0.1,
                look: 0.3,
                arms: [limb(1.35, 0.35, 0.05), limb(0.3, 0.7, 0.6)],
                legs: [limb(0.55, 0.2, 0.6), limb(-0.4, 0.2, 0.2)],
                ..ready
            },
            Pose {
                advance: 0.14,
                bow: 0.26,
                twist: -0.8,
                nod: -0.05,
                look: 0.6,
                arms: [limb(1.2, 1.0, 0.1), limb(0.5, 0.6, 0.6)],
                legs: [limb(0.55, 0.2, 0.6), limb(-0.4, 0.2, 0.2)],
                ..ready
            },
        ],
        // Both arms straight up and the flail hanging down its back; then all of it
        // down on the floor ahead, squatting over it.
        Manner::Crush => [
            Pose {
                pitch: 0.08,
                bow: -0.24,
                nod: -0.1,
                arms: [limb(2.85, -0.1, 0.75), limb(2.85, -0.3, 0.75)],
                legs: [limb(0.05, 0.2, 0.1); 2],
                ..ready
            },
            Pose {
                advance: 0.2,
                bow: 0.95,
                nod: -0.6,
                arms: [limb(1.38, -0.12, -0.15), limb(1.25, -0.35, 0.0)],
                legs: [limb(1.0, 0.26, 1.12), limb(0.8, 0.26, 1.0)],
                ..ready
            },
            Pose {
                advance: 0.2,
                bow: 1.02,
                nod: -0.55,
                arms: [limb(1.52, -0.12, -0.2), limb(1.2, -0.35, 0.0)],
                legs: [limb(1.05, 0.26, 1.18), limb(0.85, 0.26, 1.06)],
                ..ready
            },
        ],
        Manner::Jab | Manner::Lunge => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_blows_are_told_apart_and_land_ahead_of_it() {
        checks::well_struck(
            EnemyKind::Brute,
            &[
                (Manner::Sweep, part::forearm(part::RIGHT)),
                (Manner::Double, part::forearm(part::RIGHT)),
                (Manner::Crush, part::forearm(part::RIGHT)),
            ],
        );
    }
}
