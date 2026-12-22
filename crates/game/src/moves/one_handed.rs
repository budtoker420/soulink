//! The moves of the weapons swung in one hand: sword, axe, mace and dagger.
//!
//! Each kind has a [`Moveset`] of its own. How the numbers read is
//! [`Grip`]'s to say, and how a move is played [`super::melee`]'s.
//!
//! A cut keeps one roll, which sets the slant it is made along, and falls in
//! pitch all the way to the blow: that way the edge goes first. With no roll
//! it falls straight down; rolled to the right (less than 0) it comes from
//! the right, to the left from the left, a quarter turn either way is level,
//! and more than that rises. Carrying through, it turns away in yaw as well:
//! pitch alone would point it straight away from the eye, where a long blade
//! looks like none.

use super::{
    Grip,
    melee::{Ease::*, Move, Moveset, key},
};

// ---------------------------------------------------------------------------
// The sword: quick and exact. It is drawn back no further than it needs, and
// carries clean through what it cuts.

/// From over the right shoulder, slanting down to the left.
const SWORD_SLANT: Move = Move {
    windup: &[
        key(0.52, Smooth, Grip::new(0.3, -0.08, -0.48, 0.35, -0.65, 0.0)),
        key(1.0, In, Grip::new(0.06, -0.23, -0.45, -0.95, -0.75, 0.0)),
    ],
    recover: &[key(
        0.24,
        Out,
        Grip::new(-0.11, -0.26, -0.44, -1.75, -0.8, 0.85),
    )],
};
/// Level across, from the right.
const SWORD_LEVEL: Move = Move {
    windup: &[
        key(0.5, Smooth, Grip::new(0.27, -0.18, -0.46, 0.0, -1.05, 0.0)),
        key(1.0, In, Grip::new(0.05, -0.2, -0.46, -1.15, -1.35, 0.0)),
    ],
    recover: &[key(
        0.26,
        Out,
        Grip::new(-0.17, -0.19, -0.43, -1.75, -1.5, 1.0),
    )],
};
/// Turned over low on the left, and drawn up to the right with the edge
/// uppermost.
const SWORD_RISING: Move = Move {
    windup: &[
        key(0.55, Smooth, Grip::new(-0.08, -0.24, -0.48, -0.6, 2.2, 0.0)),
        key(1.0, In, Grip::new(0.03, -0.23, -0.46, -1.65, 2.3, 0.0)),
    ],
    recover: &[key(
        0.26,
        Out,
        Grip::new(0.2, -0.08, -0.48, -2.2, 2.3, -0.6),
    )],
};
/// Pulled back to the hip with the point on the mark, and run straight out
/// at it, the blade flat to slip between ribs.
const SWORD_THRUST: Move = Move {
    windup: &[
        key(0.5, Smooth, Grip::new(0.25, -0.31, -0.21, -1.2, -0.8, 0.2)),
        key(1.0, In, Grip::new(0.14, -0.27, -0.45, -1.2, -1.1, 0.12)),
    ],
    recover: &[
        key(0.16, Out, Grip::new(0.11, -0.26, -0.55, -1.2, -1.2, 0.09)),
        key(0.5, Smooth, Grip::new(0.23, -0.24, -0.44, -1.0, -0.4, 0.1)),
    ],
};
/// Lifted right overhead and brought straight down the middle.
const SWORD_OVERHEAD: Move = Move {
    windup: &[
        key(0.58, Smooth, Grip::new(0.12, 0.03, -0.52, 0.6, -0.06, 0.0)),
        key(1.0, In, Grip::new(0.09, -0.22, -0.46, -0.85, -0.04, 0.12)),
    ],
    recover: &[
        key(0.24, Out, Grip::new(0.1, -0.28, -0.43, -1.6, 0.0, 0.25)),
        key(
            0.36,
            Smooth,
            Grip::new(0.11, -0.29, -0.43, -1.63, 0.0, 0.25),
        ),
    ],
};
/// Backhand from high on the left down to the right, and let run on: past
/// the right side, round behind and up over the shoulder, a whole turn.
const SWORD_WHEEL: Move = Move {
    windup: &[
        key(0.56, Smooth, Grip::new(-0.12, -0.04, -0.5, 0.35, 0.7, 0.0)),
        key(1.0, In, Grip::new(0.03, -0.22, -0.47, -0.95, 0.75, 0.0)),
    ],
    recover: &[
        key(0.24, Out, Grip::new(0.2, -0.25, -0.48, -1.75, 0.8, -0.95)),
        key(0.56, Even, Grip::new(0.4, -0.36, -0.68, -5.1, 0.1, 0.0)),
    ],
};
/// The slanting cut with the whole body behind it, down to the knees.
const SWORD_HEAVY: Move = Move {
    windup: &[key(1.0, In, Grip::new(0.03, -0.22, -0.46, -1.0, -0.9, 0.0))],
    recover: &[
        key(0.22, Out, Grip::new(-0.2, -0.28, -0.46, -1.82, -0.9, 1.05)),
        key(
            0.38,
            Smooth,
            Grip::new(-0.21, -0.29, -0.46, -1.84, -0.9, 1.07),
        ),
    ],
};

/// The sword's.
pub const SWORD: Moveset = Moveset {
    // Low on the right, the point forward and a little inward.
    rest: Grip::new(0.26, -0.27, -0.52, -0.55, 0.22, 0.0),
    steps: [
        &[SWORD_SLANT, SWORD_LEVEL],
        &[SWORD_RISING, SWORD_THRUST],
        &[SWORD_OVERHEAD, SWORD_WHEEL],
    ],
    // Back over the right shoulder.
    charged: Grip::new(0.36, 0.0, -0.48, 0.55, -0.95, 0.0),
    heavy: &[SWORD_HEAVY],
    // Level across the body.
    guard: Grip::new(0.2, -0.11, -0.5, -0.12, 1.45, 0.1),
};

// ---------------------------------------------------------------------------
// The axe: hacked from the shoulder. It stops where it bites, sticks there
// for a beat, and has to be worked free.

/// Hewn down from the right shoulder; levered out by the haft.
const AXE_HACK: Move = Move {
    windup: &[
        key(0.6, Smooth, Grip::new(0.27, -0.09, -0.52, 0.3, -0.4, 0.0)),
        key(1.0, In, Grip::new(0.13, -0.18, -0.49, -0.72, -0.5, 0.1)),
    ],
    recover: &[
        key(0.06, Out, Grip::new(0.12, -0.24, -0.5, -1.0, -0.5, 0.1)),
        key(0.32, Even, Grip::new(0.12, -0.245, -0.5, -1.02, -0.5, 0.1)),
        key(0.5, Out, Grip::new(0.22, -0.2, -0.4, -0.35, -0.25, 0.0)),
    ],
};
/// Swung in from the right, nearly level, as at a trunk; dragged back out
/// the way it came.
const AXE_SIDE: Move = Move {
    windup: &[
        key(0.6, Smooth, Grip::new(0.29, -0.14, -0.5, 0.1, -0.95, 0.0)),
        key(1.0, In, Grip::new(0.12, -0.19, -0.48, -0.95, -1.15, 0.1)),
    ],
    recover: &[
        key(0.06, Out, Grip::new(0.08, -0.2, -0.48, -1.2, -1.15, 0.1)),
        key(
            0.32,
            Even,
            Grip::new(0.08, -0.205, -0.48, -1.22, -1.15, 0.1),
        ),
        key(0.52, Out, Grip::new(0.3, -0.22, -0.4, -0.75, -0.8, 0.0)),
    ],
};
/// Reached out backhand from the left to hook the beard behind something,
/// and hauled in to the right hip.
const AXE_HOOK: Move = Move {
    windup: &[
        key(0.55, Smooth, Grip::new(-0.1, -0.14, -0.5, -0.1, 1.05, 0.0)),
        key(1.0, In, Grip::new(0.02, -0.2, -0.54, -1.0, 1.15, 0.0)),
    ],
    recover: &[
        key(0.06, Out, Grip::new(0.05, -0.21, -0.56, -1.15, 1.15, 0.0)),
        key(0.26, Even, Grip::new(0.05, -0.21, -0.56, -1.17, 1.15, 0.0)),
        key(0.5, In, Grip::new(0.3, -0.26, -0.34, -1.1, 0.8, 0.0)),
    ],
};
/// Chopped down backhand from over the left shoulder; rocked from side to
/// side to loosen it.
const AXE_BACKHAND: Move = Move {
    windup: &[
        key(0.6, Smooth, Grip::new(-0.02, -0.08, -0.52, 0.3, 0.5, 0.1)),
        key(1.0, In, Grip::new(0.16, -0.18, -0.49, -0.72, 0.5, 0.25)),
    ],
    recover: &[
        key(0.06, Out, Grip::new(0.18, -0.25, -0.5, -1.0, 0.5, 0.28)),
        key(0.3, Even, Grip::new(0.18, -0.255, -0.5, -1.02, 0.5, 0.28)),
        key(0.4, Smooth, Grip::new(0.11, -0.24, -0.49, -0.97, 0.85, 0.2)),
        key(0.54, Out, Grip::new(0.23, -0.2, -0.42, -0.65, 0.1, 0.0)),
    ],
};
/// Raised overhead and split straight down, as at a log; heaved up out of
/// it.
const AXE_SPLIT: Move = Move {
    windup: &[
        key(0.62, Smooth, Grip::new(0.13, 0.0, -0.54, 0.5, -0.05, 0.1)),
        key(1.0, In, Grip::new(0.15, -0.18, -0.48, -0.7, 0.0, 0.25)),
    ],
    recover: &[
        key(0.07, Out, Grip::new(0.15, -0.29, -0.5, -1.1, 0.0, 0.28)),
        key(0.4, Even, Grip::new(0.15, -0.295, -0.5, -1.12, 0.0, 0.28)),
        key(0.56, Out, Grip::new(0.16, -0.16, -0.42, -0.2, 0.0, 0.0)),
    ],
};
/// Slung in from the far right, caught for a beat, then torn on through and
/// out to the left.
const AXE_TEAR: Move = Move {
    windup: &[
        key(0.62, Smooth, Grip::new(0.32, -0.07, -0.5, 0.35, -0.8, 0.0)),
        key(1.0, In, Grip::new(0.14, -0.19, -0.48, -0.9, -0.95, 0.0)),
    ],
    recover: &[
        key(0.06, Out, Grip::new(0.09, -0.22, -0.48, -1.15, -0.95, 0.0)),
        key(
            0.28,
            Even,
            Grip::new(0.09, -0.225, -0.48, -1.17, -0.95, 0.0),
        ),
        key(
            0.52,
            Smooth,
            Grip::new(-0.2, -0.28, -0.42, -1.65, -1.05, 0.85),
        ),
    ],
};
/// Felled in from behind the shoulder, sunk deep, worked up and down and
/// wrenched out.
const AXE_HEAVY: Move = Move {
    windup: &[key(
        1.0,
        In,
        Grip::new(0.11, -0.18, -0.49, -0.85, -0.75, 0.1),
    )],
    recover: &[
        key(0.06, Out, Grip::new(0.05, -0.28, -0.51, -1.15, -0.75, 0.1)),
        key(
            0.36,
            Even,
            Grip::new(0.05, -0.285, -0.51, -1.17, -0.75, 0.1),
        ),
        key(
            0.44,
            Smooth,
            Grip::new(0.07, -0.34, -0.48, -0.9, -0.75, 0.1),
        ),
        key(
            0.52,
            Smooth,
            Grip::new(0.06, -0.25, -0.49, -1.25, -0.75, 0.1),
        ),
        key(0.66, Out, Grip::new(0.25, -0.17, -0.38, -0.3, -0.45, 0.0)),
    ],
};

/// The axe's.
pub const AXE: Moveset = Moveset {
    // Upright on the right, the head up where it can be seen.
    rest: Grip::new(0.3, -0.31, -0.54, -0.3, 0.02, 0.0),
    steps: [
        &[AXE_HACK, AXE_SIDE],
        &[AXE_HOOK, AXE_BACKHAND],
        &[AXE_SPLIT, AXE_TEAR],
    ],
    // Cocked behind the right shoulder.
    charged: Grip::new(0.26, -0.15, -0.54, 0.2, -0.38, 0.0),
    heavy: &[AXE_HEAVY],
    // The haft aslant before the chest, the head high on the left.
    guard: Grip::new(0.2, -0.24, -0.5, -0.1, 0.8, 0.1),
};

// ---------------------------------------------------------------------------
// The mace: a weight on a stick. It is slow to get up and drops all at once,
// and springs back off whatever it strikes. It has no edge to lead with, so
// it may as well swing up as down.

/// Heaved up at the right and hammered down.
const MACE_HAMMER: Move = Move {
    windup: &[
        key(0.72, Smooth, Grip::new(0.23, -0.09, -0.53, 0.3, -0.2, 0.0)),
        key(1.0, In, Grip::new(0.14, -0.19, -0.5, -0.8, -0.2, 0.0)),
    ],
    recover: &[
        key(0.05, Out, Grip::new(0.13, -0.25, -0.51, -1.1, -0.2, 0.0)),
        key(0.22, Out, Grip::new(0.18, -0.17, -0.48, -0.2, -0.2, 0.0)),
    ],
};
/// Clubbed in from the right side.
const MACE_CLUB: Move = Move {
    windup: &[
        key(0.7, Smooth, Grip::new(0.29, -0.17, -0.51, 0.05, -0.9, 0.0)),
        key(1.0, In, Grip::new(0.13, -0.2, -0.49, -1.05, -1.15, 0.0)),
    ],
    recover: &[
        key(0.05, Out, Grip::new(0.09, -0.21, -0.49, -1.3, -1.15, 0.0)),
        key(0.24, Out, Grip::new(0.25, -0.2, -0.46, -0.5, -1.05, 0.0)),
    ],
};
/// Clubbed backhand from the left side.
const MACE_BACKHAND: Move = Move {
    windup: &[
        key(0.7, Smooth, Grip::new(-0.1, -0.18, -0.51, 0.05, 0.9, 0.0)),
        key(1.0, In, Grip::new(0.04, -0.2, -0.49, -1.05, 1.1, 0.0)),
    ],
    recover: &[
        key(0.05, Out, Grip::new(0.08, -0.21, -0.49, -1.3, 1.1, 0.0)),
        key(0.24, Out, Grip::new(-0.05, -0.19, -0.47, -0.5, 0.95, 0.0)),
    ],
};
/// Let drop beside the leg and swung up underarm, to be knocked back down.
const MACE_UNDERARM: Move = Move {
    windup: &[
        key(
            0.68,
            Smooth,
            Grip::new(0.25, -0.36, -0.46, -2.2, -0.15, 0.0),
        ),
        key(1.0, In, Grip::new(0.12, -0.25, -0.5, -1.1, -0.05, 0.0)),
    ],
    recover: &[
        key(0.06, Out, Grip::new(0.11, -0.18, -0.5, -0.65, -0.05, 0.0)),
        key(0.26, Out, Grip::new(0.17, -0.29, -0.46, -1.45, -0.05, 0.0)),
    ],
};
/// Hoisted overhead and dropped straight down, to bounce twice.
const MACE_SMASH: Move = Move {
    windup: &[
        key(0.74, Smooth, Grip::new(0.12, 0.01, -0.56, 0.55, -0.1, 0.0)),
        key(1.0, In, Grip::new(0.09, -0.19, -0.5, -0.8, 0.0, 0.0)),
    ],
    recover: &[
        key(0.05, Out, Grip::new(0.08, -0.32, -0.5, -1.25, 0.0, 0.0)),
        key(0.22, Out, Grip::new(0.11, -0.17, -0.48, -0.25, 0.0, 0.0)),
        key(0.36, In, Grip::new(0.1, -0.29, -0.5, -1.05, 0.0, 0.0)),
        key(0.48, Out, Grip::new(0.14, -0.25, -0.5, -0.65, 0.0, 0.0)),
    ],
};
/// Let fall and swung right round, past the leg, behind and over the
/// shoulder, to come down with all of that in it.
const MACE_WHEEL: Move = Move {
    windup: &[
        key(0.36, In, Grip::new(0.34, -0.38, -0.64, -2.6, -0.1, 0.0)),
        key(0.72, Out, Grip::new(0.28, -0.04, -0.66, -5.6, -0.45, 0.0)),
        key(1.0, In, Grip::new(0.12, -0.19, -0.5, -7.1, -0.6, 0.0)),
    ],
    recover: &[
        key(0.05, Out, Grip::new(0.07, -0.28, -0.5, -7.5, -0.6, 0.0)),
        key(0.24, Out, Grip::new(0.2, -0.15, -0.48, -6.55, -0.5, 0.0)),
    ],
};
/// Brought down from as high as it goes, a little aslant, hard enough to
/// be thrown back up by it.
const MACE_HEAVY: Move = Move {
    windup: &[key(
        1.0,
        In,
        Grip::new(0.09, -0.19, -0.5, -0.85, -0.35, 0.0),
    )],
    recover: &[
        key(0.05, Out, Grip::new(0.03, -0.36, -0.5, -1.4, -0.35, 0.0)),
        key(0.24, Out, Grip::new(0.17, -0.09, -0.48, 0.05, -0.3, 0.0)),
        key(0.4, In, Grip::new(0.13, -0.3, -0.49, -1.0, -0.2, 0.0)),
        key(0.52, Out, Grip::new(0.17, -0.26, -0.5, -0.6, -0.2, 0.0)),
    ],
};

/// The mace's.
pub const MACE: Moveset = Moveset {
    // Leaned back towards the right shoulder, to take the weight off.
    rest: Grip::new(0.29, -0.3, -0.53, 0.1, -0.22, 0.0),
    steps: [
        &[MACE_HAMMER, MACE_CLUB],
        &[MACE_BACKHAND, MACE_UNDERARM],
        &[MACE_SMASH, MACE_WHEEL],
    ],
    // Up over the head.
    charged: Grip::new(0.12, -0.09, -0.56, 0.25, -0.08, 0.0),
    heavy: &[MACE_HEAVY],
    // The hand drawn in to the middle, the head up on the right.
    guard: Grip::new(-0.04, -0.27, -0.5, -0.1, -0.7, 0.0),
};

// ---------------------------------------------------------------------------
// The dagger: a point on the end of a fist. It is hardly drawn back at all,
// goes in and out along its own length, and is already home when a sword
// would still be going round.

/// Punched straight out from the shoulder, and back.
const DAGGER_JAB: Move = Move {
    windup: &[
        key(0.45, Smooth, Grip::new(0.25, -0.25, -0.3, -1.12, 0.5, 0.15)),
        key(1.0, In, Grip::new(0.11, -0.2, -0.5, -1.35, 0.35, 0.1)),
    ],
    recover: &[
        key(0.24, Out, Grip::new(0.08, -0.19, -0.6, -1.4, 0.3, 0.08)),
        key(0.55, Smooth, Grip::new(0.2, -0.23, -0.4, -0.95, 0.35, 0.05)),
    ],
};
/// A flick of the wrist across the face, from the right.
const DAGGER_NICK: Move = Move {
    windup: &[
        key(0.5, Smooth, Grip::new(0.25, -0.15, -0.42, -0.35, -1.0, 0.0)),
        key(1.0, In, Grip::new(0.09, -0.18, -0.48, -1.25, -1.3, 0.0)),
    ],
    recover: &[key(
        0.3,
        Out,
        Grip::new(-0.09, -0.2, -0.46, -1.7, -1.4, 0.9),
    )],
};
/// The fist turned over and driven in from the left.
const DAGGER_CROSS: Move = Move {
    windup: &[
        key(
            0.5,
            Smooth,
            Grip::new(-0.09, -0.2, -0.32, -1.15, 1.6, -0.45),
        ),
        key(1.0, In, Grip::new(0.02, -0.19, -0.5, -1.4, 1.6, -0.2)),
    ],
    recover: &[
        key(0.24, Out, Grip::new(0.07, -0.185, -0.6, -1.45, 1.6, -0.08)),
        key(0.55, Smooth, Grip::new(0.19, -0.23, -0.42, -1.0, 0.9, 0.0)),
    ],
};
/// Dropped beside the hip and brought up under the ribs.
const DAGGER_GUT: Move = Move {
    windup: &[
        key(0.5, Smooth, Grip::new(0.2, -0.4, -0.36, -1.35, -0.1, 0.1)),
        key(1.0, In, Grip::new(0.1, -0.27, -0.5, -1.05, -0.1, 0.08)),
    ],
    recover: &[
        key(0.24, Out, Grip::new(0.08, -0.15, -0.54, -0.8, -0.1, 0.06)),
        key(0.55, Smooth, Grip::new(0.18, -0.24, -0.42, -0.9, 0.2, 0.0)),
    ],
};
/// Spun over in the fist and stabbed down from above, point first.
const DAGGER_PLUNGE: Move = Move {
    windup: &[
        key(0.58, Smooth, Grip::new(0.17, 0.05, -0.46, -2.1, 0.0, 0.1)),
        key(1.0, In, Grip::new(0.1, -0.12, -0.5, -2.5, 0.0, 0.08)),
    ],
    recover: &[
        key(0.24, Out, Grip::new(0.08, -0.29, -0.52, -2.8, 0.0, 0.06)),
        key(0.5, Smooth, Grip::new(0.15, -0.2, -0.42, -1.9, 0.2, 0.05)),
    ],
};
/// Run in to the hilt, and turned there on the way out.
const DAGGER_TWIST: Move = Move {
    windup: &[
        key(0.5, Smooth, Grip::new(0.23, -0.28, -0.26, -1.2, -0.9, 0.2)),
        key(1.0, In, Grip::new(0.1, -0.21, -0.5, -1.38, -0.9, 0.1)),
    ],
    recover: &[
        key(0.24, Out, Grip::new(0.06, -0.195, -0.63, -1.42, -0.8, 0.07)),
        key(0.55, Smooth, Grip::new(0.11, -0.22, -0.46, -1.3, 1.2, 0.1)),
    ],
};
/// All the body's weight behind the point, and out again with a wrench.
const DAGGER_HEAVY: Move = Move {
    windup: &[key(1.0, In, Grip::new(0.09, -0.2, -0.52, -1.4, 0.5, 0.08))],
    recover: &[
        key(0.24, Out, Grip::new(0.04, -0.2, -0.7, -1.45, 0.4, 0.05)),
        key(0.56, Smooth, Grip::new(0.1, -0.25, -0.46, -1.2, 1.7, 0.1)),
    ],
};

/// The dagger's.
pub const DAGGER: Moveset = Moveset {
    // Close in, the point at the height of a throat.
    rest: Grip::new(0.22, -0.25, -0.43, -0.72, 0.4, 0.0),
    steps: [
        &[DAGGER_JAB, DAGGER_NICK],
        &[DAGGER_CROSS, DAGGER_GUT],
        &[DAGGER_PLUNGE, DAGGER_TWIST],
    ],
    // Back beside the ear, still pointed at the mark.
    charged: Grip::new(0.29, -0.1, -0.3, -1.25, 0.6, 0.15),
    heavy: &[DAGGER_HEAVY],
    // Across before the face, short as it is.
    guard: Grip::new(0.12, -0.15, -0.42, -0.2, 1.0, 0.1),
};

#[cfg(test)]
mod tests {
    use engine::glam::Vec3;

    use super::*;
    use crate::{
        combat::{Fighter, Stroke, Swing},
        items::WeaponKind,
        moves::testing::*,
    };

    const SETS: [(WeaponKind, &Moveset); 4] = [
        (WeaponKind::Sword, &SWORD),
        (WeaponKind::Axe, &AXE),
        (WeaponKind::Mace, &MACE),
        (WeaponKind::Dagger, &DAGGER),
    ];

    const STROKES: [Stroke; 4] = [
        Stroke::Light { step: 1 },
        Stroke::Light { step: 2 },
        Stroke::Finisher,
        Stroke::Heavy { charge: 1.0 },
    ];

    /// How far up each of the three what it strikes with is.
    const HEAD: Vec3 = Vec3::new(0.0, 0.38, 0.0);

    /// Every way `kind` makes every stroke.
    fn ways(kind: WeaponKind) -> Vec<(Stroke, usize, Move)> {
        let set = SETS.iter().find(|(k, _)| *k == kind).unwrap().1;
        let each = |s: Stroke| {
            let ways = set.ways(s).iter().enumerate();
            ways.map(move |(i, m)| (s, i, *m)).collect::<Vec<_>>()
        };
        STROKES.into_iter().flat_map(each).collect()
    }

    /// `kind` in the `way`th way of `stroke`, `windup` (0 to 1) of the way
    /// to the blow, or, at 1, `recover` of the way from it.
    fn part_way(
        kind: WeaponKind,
        stroke: Stroke,
        way: usize,
        windup: f32,
        recover: f32,
    ) -> Fighter {
        let f = mid_stroke(kind, stroke, way, 0.0);
        let (w, r) = f.swing_times();
        Fighter {
            swing: if windup < 1.0 {
                Swing::WindingUp { t: windup * w }
            } else {
                Swing::Recovering { t: recover * r }
            },
            ..f
        }
    }

    /// Where the head is at that moment.
    fn head(kind: WeaponKind, stroke: Stroke, way: usize, windup: f32, recover: f32) -> Vec3 {
        let f = part_way(kind, stroke, way, windup, recover);
        at(held_pose(kind, &f, 0.0), HEAD)
    }

    #[test]
    fn sword_and_axe_strike_with_the_edge_first() {
        for kind in [WeaponKind::Sword, WeaponKind::Axe] {
            for (stroke, way, m) in ways(kind) {
                if m == SWORD_THRUST {
                    continue;
                }
                let lands = held_pose(kind, &part_way(kind, stroke, way, 1.0, 0.0), 0.0);
                let going = at(lands, HEAD) - head(kind, stroke, way, 0.95, 0.0);
                let leads = lands.transform_vector3(Vec3::NEG_Z).dot(going.normalize());
                assert!(leads > 0.7, "{kind:?} {stroke:?} {way}: {leads}");
            }
        }
    }

    #[test]
    fn the_swords_thrust_goes_forward_and_its_cuts_go_across() {
        for (stroke, way, m) in ways(WeaponKind::Sword) {
            let go = head(WeaponKind::Sword, stroke, way, 1.0, 0.1)
                - head(WeaponKind::Sword, stroke, way, 0.8, 0.0);
            let across = go.truncate().length();
            if m == SWORD_THRUST {
                assert!(-go.z > 2.0 * across, "{go}");
            } else {
                assert!(across > go.z.abs(), "{stroke:?} {way}: {go}");
            }
        }
    }

    #[test]
    fn a_dagger_stabs_where_a_sword_cuts() {
        // Its point goes out along its own length in all but the flick, and
        // the hand is well on its way home by the time a sword's comes back.
        for (stroke, way, m) in ways(WeaponKind::Dagger) {
            let kind = WeaponKind::Dagger;
            let grip = |w, r| held_pose(kind, &part_way(kind, stroke, way, w, r), 0.0);
            let go = at(grip(1.0, 0.1), Vec3::ZERO) - at(grip(0.6, 0.0), Vec3::ZERO);
            let lands = grip(1.0, 0.0).transform_vector3(Vec3::Y).normalize();
            let along = go.normalize().dot(lands);
            if m == DAGGER_NICK {
                assert!(along < 0.6, "{along}");
            } else {
                assert!(along > 0.75, "{stroke:?} {way}: {along}");
            }
        }
        let (dagger, sword) = (WeaponKind::Dagger.def(), WeaponKind::Sword.def());
        let time = |d: &crate::weapons::WeaponDef| d.handling.windup + d.handling.recover;
        assert!(time(dagger) < 0.75 * time(sword));
    }

    #[test]
    fn an_axe_sticks_where_it_bites_and_the_others_do_not() {
        // The least way the head goes in any fifth or so of the recovery
        // that comes before the way home.
        let stillest = |kind, stroke, way| {
            let go = |r: f32| {
                head(kind, stroke, way, 1.0, r).distance(head(kind, stroke, way, 1.0, r + 0.03))
            };
            (0..=10)
                .map(|i| {
                    (0..6)
                        .map(|j| go(0.01 * i as f32 + 0.03 * j as f32))
                        .sum::<f32>()
                })
                .fold(f32::MAX, f32::min)
        };
        for (kind, _) in SETS {
            for (stroke, way, _) in ways(kind) {
                let moved = stillest(kind, stroke, way);
                assert_eq!(
                    moved < 0.03,
                    kind == WeaponKind::Axe,
                    "{kind:?} {stroke:?} {way} moves {moved}"
                );
            }
        }
    }

    #[test]
    fn a_mace_springs_back_off_its_blow() {
        for (kind, _) in SETS {
            for (stroke, way, _) in ways(kind) {
                let lands = head(kind, stroke, way, 1.0, 0.0);
                let going = (lands - head(kind, stroke, way, 0.95, 0.0)).normalize();
                // How far along the way it was going it is, soon after.
                let on = (head(kind, stroke, way, 1.0, 0.22) - lands).dot(going);
                if kind == WeaponKind::Mace {
                    assert!(on < -0.08, "{stroke:?} {way}: {on}");
                } else {
                    assert!(on > 0.0, "{kind:?} {stroke:?} {way}: {on}");
                }
            }
        }
    }

    #[test]
    fn a_mace_is_slowest_to_lift_and_quickest_to_fall() {
        // The share of the windup left for the blow itself.
        let falls = |kind| {
            ways(kind)
                .into_iter()
                .filter(|(_, _, m)| m.windup.len() > 1)
                .map(|(_, _, m)| 1.0 - m.windup[m.windup.len() - 2].at)
                .collect::<Vec<_>>()
        };
        let longest = falls(WeaponKind::Mace).into_iter().fold(0.0, f32::max);
        for kind in [WeaponKind::Sword, WeaponKind::Axe] {
            assert!(falls(kind).into_iter().all(|f| f > longest), "{kind:?}");
        }
    }

    #[test]
    fn no_two_of_them_are_held_or_swung_alike() {
        for (i, (a, sa)) in SETS.iter().enumerate() {
            for (b, sb) in &SETS[i + 1..] {
                for (ga, gb) in [
                    (sa.rest, sb.rest),
                    (sa.charged, sb.charged),
                    (sa.guard, sb.guard),
                ] {
                    assert!(!ga.matrix().abs_diff_eq(gb.matrix(), 0.1), "{a:?} {b:?}");
                }
                for (stroke, way, _) in ways(*a) {
                    for (_, other, _) in ways(*b).into_iter().filter(|w| w.0 == stroke) {
                        let same = [(0.6, 0.0), (0.9, 0.0), (1.0, 0.1), (1.0, 0.25)]
                            .iter()
                            .all(|&(w, r)| {
                                let pose =
                                    |k, way| held_pose(k, &part_way(k, stroke, way, w, r), 0.0);
                                pose(*a, way).abs_diff_eq(pose(*b, other), 0.1)
                            });
                        assert!(!same, "{a:?} {way} and {b:?} {other}: {stroke:?}");
                    }
                }
            }
        }
    }
}
