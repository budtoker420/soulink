//! The moves of the weapons swung in both hands: greataxe, warhammer,
//! quarterstaff and spear.
//!
//! Each kind has a [`Moveset`] of its own. How the numbers read is
//! [`Grip`]'s to say, and how a move is played [`super::melee`]'s.

use super::{
    Grip,
    melee::{Ease::*, Move, Moveset, key},
};

/// At rest: low on the right, tip tilted forward and a little inward.
const REST: Grip = Grip::new(0.26, -0.27, -0.52, -0.55, 0.22, 0.0);

/// Drawn back up and to the right, down and across to the left.
const CUT: Move = Move {
    windup: &[
        key(0.61, Smooth, Grip::new(0.34, -0.08, -0.5, 0.25, -0.75, 0.0)),
        key(1.0, In, Grip::new(0.09, -0.21, -0.55, -0.55, 0.2, 0.25)),
    ],
    recover: &[key(
        0.22,
        Out,
        Grip::new(-0.16, -0.34, -0.6, -1.35, 1.15, 0.5),
    )],
};
/// A backhand, drawn back across to the left and returned out to the right.
const BACKHAND: Move = Move {
    windup: &[
        key(
            0.61,
            Smooth,
            Grip::new(-0.14, -0.1, -0.48, 0.2, 0.95, -0.25),
        ),
        key(1.0, In, Grip::new(0.15, -0.2, -0.54, -0.55, -0.15, -0.375)),
    ],
    recover: &[key(
        0.22,
        Out,
        Grip::new(0.44, -0.3, -0.6, -1.3, -1.25, -0.5),
    )],
};
/// Raised high overhead and chopped straight down.
const CHOP: Move = Move {
    windup: &[
        key(0.61, Smooth, Grip::new(0.1, 0.04, -0.5, 0.55, 0.08, 0.0)),
        key(1.0, In, Grip::new(0.07, -0.19, -0.56, -0.625, 0.09, 0.0)),
    ],
    recover: &[key(
        0.22,
        Out,
        Grip::new(0.04, -0.42, -0.62, -1.8, 0.1, 0.0),
    )],
};
/// Hauled back over the right shoulder, brought through big, right down and
/// across to the left.
const HEAVY: Move = Move {
    windup: &[key(
        1.0,
        In,
        Grip::new(0.06, -0.2, -0.54, -0.5, 0.175, 0.375),
    )],
    recover: &[key(
        0.22,
        Out,
        Grip::new(-0.26, -0.42, -0.62, -1.6, 1.35, 0.65),
    )],
};

/// The greataxe's.
pub const GREATAXE: Moveset = Moveset {
    rest: REST,
    steps: [&[CUT], &[BACKHAND], &[CHOP]],
    charged: Grip::new(0.38, 0.02, -0.46, 0.6, -1.0, 0.1),
    heavy: &[HEAVY],
    guard: Grip::new(0.04, -0.12, -0.48, -0.15, 1.4, 0.1),
};

/// The warhammer's.
pub const WARHAMMER: Moveset = Moveset {
    rest: REST,
    steps: [&[CUT], &[BACKHAND], &[CHOP]],
    charged: Grip::new(0.38, 0.02, -0.46, 0.6, -1.0, 0.1),
    heavy: &[HEAVY],
    guard: Grip::new(0.04, -0.12, -0.48, -0.15, 1.4, 0.1),
};

/// The quarterstaff's.
pub const QUARTERSTAFF: Moveset = Moveset {
    rest: REST,
    steps: [&[CUT], &[BACKHAND], &[CHOP]],
    charged: Grip::new(0.38, 0.02, -0.46, 0.6, -1.0, 0.1),
    heavy: &[HEAVY],
    guard: Grip::new(0.04, -0.12, -0.48, -0.15, 1.4, 0.1),
};

/// The spear's.
pub const SPEAR: Moveset = Moveset {
    rest: REST,
    steps: [&[CUT], &[BACKHAND], &[CHOP]],
    charged: Grip::new(0.38, 0.02, -0.46, 0.6, -1.0, 0.1),
    heavy: &[HEAVY],
    guard: Grip::new(0.04, -0.12, -0.48, -0.15, 1.4, 0.1),
};
