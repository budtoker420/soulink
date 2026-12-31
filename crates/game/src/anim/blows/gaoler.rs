//! The gaoler's blows beside its plain one.

use super::*;

pub(super) fn blow(who: Figure, manner: Manner) -> Option<[Pose; 3]> {
    let ready = stand(who);
    Some(match manner {
        // The cleaver out wide on a straight arm and round level, as if to clear a
        // passage of whatever is in it.
        Manner::Sweep => [
            Pose {
                roll: 0.04,
                bow: 0.12,
                twist: -1.0,
                nod: 0.02,
                look: 0.8,
                arms: [limb(1.3, 0.55, 0.15), limb(1.0, -0.1, 0.9)],
                legs: [limb(-0.35, 0.18, 0.3), limb(0.45, 0.18, 0.45)],
                ..ready
            },
            Pose {
                advance: 0.1,
                bow: 0.26,
                twist: 0.5,
                look: -0.35,
                arms: [limb(1.45, 0.0, 0.1), limb(-0.2, 0.65, 0.6)],
                legs: [limb(-0.35, 0.18, 0.2), limb(0.5, 0.18, 0.55)],
                ..ready
            },
            Pose {
                advance: 0.1,
                bow: 0.24,
                twist: 1.0,
                look: -0.65,
                arms: [limb(1.35, -0.55, 0.35), limb(-0.35, 0.65, 0.6)],
                legs: [limb(-0.35, 0.18, 0.2), limb(0.5, 0.18, 0.55)],
                ..ready
            },
        ],
        // The cleaver up over his head with the other hand after it, and down as on
        // a block.
        Manner::Crush => [
            Pose {
                pitch: 0.06,
                bow: -0.24,
                nod: -0.05,
                arms: [limb(2.85, -0.1, 0.7), limb(2.85, -0.35, 0.7)],
                legs: [limb(0.05, 0.18, 0.1); 2],
                ..ready
            },
            Pose {
                advance: 0.2,
                bow: 0.9,
                nod: -0.55,
                arms: [limb(1.25, -0.12, -0.2), limb(1.25, -0.4, 0.0)],
                legs: [limb(1.0, 0.22, 1.12), limb(0.8, 0.22, 1.0)],
                ..ready
            },
            Pose {
                advance: 0.2,
                bow: 0.97,
                nod: -0.5,
                arms: [limb(1.26, -0.12, -0.17), limb(1.2, -0.4, 0.0)],
                legs: [limb(1.05, 0.22, 1.18), limb(0.85, 0.22, 1.06)],
                ..ready
            },
        ],
        Manner::Jab | Manner::Lunge | Manner::Double => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_blows_are_told_apart_and_land_ahead_of_it() {
        checks::well_struck(
            EnemyKind::Gaoler,
            &[
                (Manner::Sweep, part::forearm(part::RIGHT)),
                (Manner::Crush, part::forearm(part::RIGHT)),
            ],
        );
    }
}
