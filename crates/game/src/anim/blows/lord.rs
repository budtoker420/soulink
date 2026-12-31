//! The Lord's blows beside its plain one.

use super::*;

pub(super) fn blow(who: Figure, manner: Manner) -> Option<[Pose; 3]> {
    let ready = stand(who);
    Some(match manner {
        // The blade held out level to one side, the free hand across its chest, and
        // round with it at the height of the neck.
        Manner::Sweep => [
            Pose {
                pitch: 0.03,
                bow: 0.05,
                twist: -1.0,
                look: 0.8,
                arms: [limb(1.35, 0.5, 0.15), limb(1.1, -0.2, 0.8)],
                ..ready
            },
            Pose {
                advance: 0.12,
                pitch: -0.06,
                bow: 0.12,
                twist: 0.45,
                look: -0.3,
                arms: [limb(1.5, 0.0, 0.1), limb(-0.2, 0.6, 0.5)],
                ..ready
            },
            Pose {
                advance: 0.12,
                pitch: -0.05,
                bow: 0.14,
                twist: 0.95,
                look: -0.6,
                arms: [limb(1.4, -0.5, 0.3), limb(-0.35, 0.6, 0.5)],
                ..ready
            },
        ],
        // On up past its left shoulder and back across, backhanded.
        Manner::Double => [
            Pose {
                advance: 0.05,
                pitch: 0.02,
                bow: 0.05,
                twist: 1.15,
                look: -0.85,
                arms: [limb(1.75, -0.75, 0.9), limb(-0.35, 0.7, 0.5)],
                ..ready
            },
            Pose {
                advance: 0.15,
                pitch: -0.08,
                bow: 0.14,
                twist: -0.35,
                look: 0.25,
                arms: [limb(1.5, 0.35, 0.05), limb(0.2, 0.6, 0.6)],
                ..ready
            },
            Pose {
                advance: 0.15,
                pitch: -0.05,
                bow: 0.1,
                twist: -0.8,
                look: 0.55,
                arms: [limb(1.35, 1.0, 0.1), limb(0.4, 0.6, 0.6)],
                ..ready
            },
        ],
        // It rises off the floor, the blade hung down its back from both hands, and
        // comes down behind it.
        Manner::Crush => [
            Pose {
                lift: 0.2,
                pitch: 0.14,
                bow: -0.14,
                nod: 0.1,
                arms: [limb(2.75, -0.15, 1.0), limb(2.75, -0.45, 0.95)],
                ..ready
            },
            Pose {
                lift: 0.05,
                advance: 0.2,
                pitch: -0.1,
                bow: 0.75,
                nod: -0.45,
                arms: [limb(1.6, -0.1, -0.1), limb(1.5, -0.4, 0.1)],
                ..ready
            },
            Pose {
                lift: 0.05,
                advance: 0.2,
                pitch: -0.1,
                bow: 0.8,
                nod: -0.4,
                arms: [limb(1.62, -0.1, -0.1), limb(1.45, -0.4, 0.1)],
                ..ready
            },
        ],
        // The blade drawn back to the hip and levelled, the free hand laid along the
        // line of it; then all its length thrown out after the point.
        Manner::Lunge => [
            Pose {
                lift: 0.03,
                advance: -0.12,
                pitch: -0.05,
                bow: 0.3,
                twist: -0.6,
                nod: -0.2,
                look: 0.5,
                arms: [limb(-0.85, 0.2, 2.45), limb(1.6, -0.05, 0.1)],
                ..ready
            },
            Pose {
                lift: 0.02,
                advance: 0.24,
                pitch: -0.24,
                bow: 0.3,
                twist: 0.5,
                nod: -0.35,
                look: -0.35,
                arms: [limb(1.7, 0.0, 0.0), limb(-0.7, 0.5, 0.2)],
                ..ready
            },
            Pose {
                lift: 0.02,
                advance: 0.22,
                pitch: -0.2,
                bow: 0.34,
                twist: 0.55,
                nod: -0.3,
                look: -0.4,
                arms: [limb(1.45, -0.05, 0.1), limb(-0.6, 0.5, 0.3)],
                ..ready
            },
        ],
        Manner::Jab => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_blows_are_told_apart_and_land_ahead_of_it() {
        checks::well_struck(
            EnemyKind::Lord,
            &[
                (Manner::Sweep, part::forearm(part::RIGHT)),
                (Manner::Double, part::forearm(part::RIGHT)),
                (Manner::Crush, part::forearm(part::RIGHT)),
                (Manner::Lunge, part::forearm(part::RIGHT)),
            ],
        );
    }
}
