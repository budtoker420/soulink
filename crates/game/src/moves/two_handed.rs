//! The moves of the weapons swung in both hands: greataxe, warhammer,
//! quarterstaff and spear.
//!
//! Each kind has a [`Moveset`] of its own. How the numbers read is
//! [`Grip`]'s to say, and how a move is played [`super::melee`]'s. Two
//! things help in reading them. Pitched a quarter turn forward (-1.57) a
//! weapon points straight ahead, and `yaw` then swings it across the view:
//! less than nothing to the right, more to the left. Pointed so, its edge is
//! down, and `roll` turns it: -1.57 to lead a sweep to the left, 1.57 one to
//! the right, and half a turn to cut upwards.

use super::{
    Grip,
    melee::{Ease::*, Move, Moveset, key},
};

// ----- the greataxe: wide sweeps, the whole body behind them ---------------

/// Reaped level across the whole view, right to left, and dragged home low.
const REAP: Move = Move {
    windup: &[
        key(
            0.62,
            Smooth,
            Grip::new(0.36, -0.1, -0.42, -1.3, -1.35, -1.15),
        ),
        key(1.0, In, Grip::new(0.08, -0.17, -0.5, -1.5, -1.5, 0.05)),
    ],
    recover: &[
        key(0.24, Out, Grip::new(-0.24, -0.23, -0.44, -1.45, -1.5, 1.35)),
        key(0.55, Smooth, Grip::new(-0.02, -0.5, -0.46, -1.2, -0.6, 0.6)),
    ],
};
/// Felled like a tree: from over the right shoulder, slanting down to the
/// left.
const FELL: Move = Move {
    windup: &[
        key(0.62, Smooth, Grip::new(0.34, 0.02, -0.5, 0.4, -0.85, 0.1)),
        key(1.0, In, Grip::new(0.1, -0.18, -0.55, -0.75, 0.3, 0.2)),
    ],
    recover: &[
        key(0.2, Out, Grip::new(-0.18, -0.38, -0.58, -1.65, 1.15, 0.5)),
        key(0.38, Smooth, Grip::new(-0.2, -0.42, -0.56, -1.7, 1.2, 0.55)),
    ],
};
/// The reaping turned about: level from left to right.
const REAP_BACK: Move = Move {
    windup: &[
        key(
            0.62,
            Smooth,
            Grip::new(-0.22, -0.12, -0.42, -1.3, 1.35, 1.15),
        ),
        key(1.0, In, Grip::new(0.08, -0.17, -0.5, -1.5, 1.5, 0.0)),
    ],
    recover: &[key(
        0.24,
        Out,
        Grip::new(0.38, -0.24, -0.44, -1.45, 1.5, -1.25),
    )],
};
/// Hooked up out of the low left, edge first, to the high right.
const HOOK: Move = Move {
    windup: &[
        key(
            0.62,
            Smooth,
            Grip::new(-0.08, -0.34, -0.46, -0.95, 2.2, 0.35),
        ),
        key(1.0, In, Grip::new(0.08, -0.2, -0.54, -1.57, 2.3, 0.05)),
    ],
    recover: &[key(
        0.24,
        Out,
        Grip::new(0.26, 0.02, -0.52, -2.35, 2.35, -0.25),
    )],
};
/// Raised high and split straight down, and left standing in what it hit
/// before it is worked loose.
const SPLIT: Move = Move {
    windup: &[
        key(0.65, Smooth, Grip::new(0.1, 0.08, -0.52, 0.5, 0.05, 0.0)),
        key(1.0, In, Grip::new(0.06, -0.2, -0.56, -0.8, 0.05, 0.0)),
    ],
    recover: &[
        key(0.14, Out, Grip::new(0.03, -0.42, -0.62, -1.85, 0.05, 0.0)),
        key(
            0.38,
            Smooth,
            Grip::new(0.03, -0.43, -0.62, -1.88, 0.05, 0.0),
        ),
        key(0.5, Smooth, Grip::new(0.08, -0.37, -0.54, -1.55, -0.2, 0.0)),
    ],
};
/// From over the left shoulder, slanting down to the right and out.
const CLEAVE: Move = Move {
    windup: &[
        key(
            0.65,
            Smooth,
            Grip::new(-0.16, 0.04, -0.5, 0.45, 0.95, -0.15),
        ),
        key(1.0, In, Grip::new(0.08, -0.18, -0.55, -0.75, -0.2, -0.25)),
    ],
    recover: &[
        key(0.2, Out, Grip::new(0.4, -0.4, -0.58, -1.65, -1.25, -0.6)),
        key(
            0.36,
            Smooth,
            Grip::new(0.42, -0.43, -0.56, -1.7, -1.3, -0.62),
        ),
    ],
};
/// Loosed from behind the shoulder: a sweep slanting down through the
/// whole view, that carries far round.
const HEWN: Move = Move {
    windup: &[key(1.0, In, Grip::new(0.06, -0.18, -0.52, -1.0, -0.5, 0.2))],
    recover: &[
        key(0.24, Out, Grip::new(-0.2, -0.3, -0.52, -1.45, 0.3, 1.0)),
        key(0.42, Smooth, Grip::new(-0.2, -0.34, -0.5, -1.5, 0.35, 1.05)),
    ],
};

/// The greataxe's.
pub const GREATAXE: Moveset = Moveset {
    rest: Grip::new(0.25, -0.33, -0.52, -0.5, 0.3, 0.0),
    steps: [&[REAP, FELL], &[REAP_BACK, HOOK], &[SPLIT, CLEAVE]],
    charged: Grip::new(0.38, 0.0, -0.5, 0.35, -1.15, 0.0),
    heavy: &[HEWN],
    guard: Grip::new(0.2, -0.17, -0.5, -0.1, 1.3, 0.1),
};

// ----- the warhammer: lifted with care, let fall --------------------------

/// Heaved up over the shoulder and dropped, bouncing once off what it hits.
const POUND: Move = Move {
    windup: &[
        key(0.68, Smooth, Grip::new(0.2, 0.05, -0.52, 0.45, -0.3, 0.0)),
        key(1.0, In, Grip::new(0.09, -0.22, -0.56, -0.9, 0.05, 0.05)),
    ],
    recover: &[
        key(0.08, Out, Grip::new(0.06, -0.36, -0.6, -1.6, 0.1, 0.05)),
        key(0.17, Out, Grip::new(0.07, -0.31, -0.58, -1.32, 0.1, 0.05)),
        key(0.28, In, Grip::new(0.06, -0.4, -0.6, -1.7, 0.1, 0.05)),
    ],
};
/// Swung heavily in from the right, head level, stopping dead on the blow
/// and sagging.
const BATTER: Move = Move {
    windup: &[
        key(
            0.68,
            Smooth,
            Grip::new(0.36, -0.16, -0.44, -1.2, -1.3, -0.95),
        ),
        key(1.0, In, Grip::new(0.12, -0.2, -0.52, -1.42, -1.5, 0.05)),
    ],
    recover: &[
        key(0.1, Out, Grip::new(-0.02, -0.22, -0.52, -1.45, -1.5, 0.5)),
        key(
            0.36,
            Smooth,
            Grip::new(-0.02, -0.42, -0.5, -1.75, -1.0, 0.45),
        ),
    ],
};
/// Brought back the other way, from the left hip to the right.
const BATTER_BACK: Move = Move {
    windup: &[
        key(
            0.68,
            Smooth,
            Grip::new(-0.18, -0.18, -0.44, -1.2, 1.3, 0.95),
        ),
        key(1.0, In, Grip::new(0.06, -0.2, -0.52, -1.42, 1.5, 0.0)),
    ],
    recover: &[
        key(0.1, Out, Grip::new(0.22, -0.23, -0.52, -1.45, 1.5, -0.45)),
        key(0.36, Smooth, Grip::new(0.26, -0.42, -0.5, -1.75, 1.0, -0.4)),
    ],
};
/// Swung up from beside the right foot, under the chin, and over.
const HOIST: Move = Move {
    windup: &[
        key(0.68, Smooth, Grip::new(0.3, -0.38, -0.46, -1.0, -2.3, -0.3)),
        key(1.0, In, Grip::new(0.12, -0.2, -0.54, -1.57, -2.6, 0.0)),
    ],
    recover: &[
        key(0.2, Out, Grip::new(0.02, 0.0, -0.54, -2.35, -2.75, 0.1)),
        key(0.55, Smooth, Grip::new(0.22, -0.2, -0.5, -0.6, -0.9, 0.0)),
    ],
};
/// Raised as high as it goes and brought down with everything, and left
/// where it lies a while.
const CRUSH: Move = Move {
    windup: &[
        key(0.72, Smooth, Grip::new(0.06, 0.12, -0.54, 0.5, 0.0, 0.0)),
        key(1.0, In, Grip::new(0.05, -0.22, -0.58, -1.0, 0.0, 0.0)),
    ],
    recover: &[
        key(0.09, Out, Grip::new(0.03, -0.44, -0.62, -1.85, 0.0, 0.0)),
        key(0.16, Out, Grip::new(0.03, -0.41, -0.62, -1.72, 0.0, 0.0)),
        key(0.22, In, Grip::new(0.03, -0.45, -0.62, -1.87, 0.0, 0.0)),
        key(0.46, Smooth, Grip::new(0.03, -0.45, -0.62, -1.87, 0.0, 0.0)),
    ],
};
/// Over the left shoulder and down across to the right, the weight of it
/// dragging the arms after.
const TOPPLE: Move = Move {
    windup: &[
        key(
            0.72,
            Smooth,
            Grip::new(-0.14, 0.08, -0.52, 0.45, 0.75, -0.1),
        ),
        key(1.0, In, Grip::new(0.06, -0.2, -0.56, -0.9, -0.1, -0.15)),
    ],
    recover: &[
        key(0.14, Out, Grip::new(0.3, -0.42, -0.58, -1.7, -0.9, -0.45)),
        key(
            0.42,
            Smooth,
            Grip::new(0.34, -0.48, -0.56, -1.8, -1.0, -0.5),
        ),
    ],
};
/// The heavy: from right behind the head, driven down into the floor.
const DRIVE: Move = Move {
    windup: &[key(1.0, In, Grip::new(0.06, -0.24, -0.6, -1.05, 0.0, 0.0))],
    recover: &[
        key(0.08, Out, Grip::new(0.03, -0.5, -0.64, -1.95, 0.0, 0.0)),
        key(0.16, Out, Grip::new(0.03, -0.44, -0.62, -1.7, 0.0, 0.0)),
        key(0.24, In, Grip::new(0.03, -0.51, -0.64, -1.97, 0.0, 0.0)),
        key(0.48, Smooth, Grip::new(0.03, -0.51, -0.64, -1.97, 0.0, 0.0)),
    ],
};

/// The warhammer's.
pub const WARHAMMER: Moveset = Moveset {
    rest: Grip::new(0.25, -0.37, -0.52, -0.4, 0.3, 0.0),
    steps: [&[POUND, BATTER], &[BATTER_BACK, HOIST], &[CRUSH, TOPPLE]],
    charged: Grip::new(0.14, 0.1, -0.56, 0.45, -0.1, 0.0),
    heavy: &[DRIVE],
    guard: Grip::new(0.2, -0.2, -0.5, -0.05, 1.15, 0.05),
};

// ----- the quarterstaff: both ends of it, and always turning ---------------

/// Struck level, right to left, with the long end.
const LASH: Move = Move {
    windup: &[
        key(
            0.55,
            Smooth,
            Grip::new(0.34, -0.14, -0.46, -1.25, 0.0, -1.05),
        ),
        key(1.0, In, Grip::new(0.1, -0.18, -0.52, -1.4, 0.0, 0.05)),
    ],
    recover: &[key(
        0.24,
        Out,
        Grip::new(-0.18, -0.24, -0.48, -1.35, 0.0, 1.05),
    )],
};
/// Snapped down over the right shoulder onto the crown.
const RAP: Move = Move {
    windup: &[
        key(0.55, Smooth, Grip::new(0.24, -0.02, -0.52, 0.3, -0.35, 0.0)),
        key(1.0, In, Grip::new(0.12, -0.2, -0.58, -1.05, 0.05, 0.1)),
    ],
    recover: &[
        key(0.12, Out, Grip::new(0.1, -0.26, -0.6, -1.4, 0.1, 0.1)),
        key(0.3, Smooth, Grip::new(0.14, -0.24, -0.56, -0.9, 0.1, 0.05)),
    ],
};
/// Turned end about, the iron foot of it driven in low.
const BUTT: Move = Move {
    windup: &[
        key(0.5, Smooth, Grip::new(0.3, -0.06, -0.62, 0.7, 0.1, 0.1)),
        key(1.0, In, Grip::new(0.2, -0.12, -0.78, 1.15, 0.1, 0.3)),
    ],
    recover: &[
        key(0.12, Out, Grip::new(0.17, -0.12, -0.84, 1.2, 0.1, 0.35)),
        key(0.4, Smooth, Grip::new(0.28, -0.12, -0.62, 0.5, 0.1, 0.1)),
    ],
};
/// Whipped back level, left to right.
const LASH_BACK: Move = Move {
    windup: &[
        key(
            0.55,
            Smooth,
            Grip::new(-0.16, -0.16, -0.46, -1.25, 0.0, 1.05),
        ),
        key(1.0, In, Grip::new(0.08, -0.18, -0.52, -1.4, 0.0, 0.0)),
    ],
    recover: &[key(
        0.24,
        Out,
        Grip::new(0.36, -0.24, -0.48, -1.35, 0.0, -1.05),
    )],
};
/// Smashed straight down, then spun a whole turn in the hands on its way
/// home.
const SMASH_AND_SPIN: Move = Move {
    windup: &[
        key(0.6, Smooth, Grip::new(0.08, 0.04, -0.54, 0.4, 0.0, 0.0)),
        key(1.0, In, Grip::new(0.06, -0.18, -0.6, -1.0, 0.0, 0.0)),
    ],
    recover: &[
        key(0.14, Out, Grip::new(0.05, -0.32, -0.64, -1.6, 0.1, 0.0)),
        key(0.34, Smooth, Grip::new(0.1, -0.22, -0.72, -0.35, 0.9, 0.0)),
        key(0.7, Even, Grip::new(0.18, -0.24, -0.7, -0.3, 5.2, 0.0)),
    ],
};
/// Wheeled right round in front, the long end coming over the top and down
/// through the middle.
const WINDMILL: Move = Move {
    windup: &[
        key(0.4, Smooth, Grip::new(0.24, -0.16, -0.6, -0.4, -1.5, 0.0)),
        key(1.0, In, Grip::new(0.08, -0.2, -0.62, -0.85, 0.35, 0.0)),
    ],
    recover: &[
        key(0.3, Even, Grip::new(0.0, -0.22, -0.66, -0.55, 3.4, 0.0)),
        key(0.55, Out, Grip::new(0.14, -0.24, -0.64, -0.45, 5.8, 0.0)),
    ],
};
/// The heavy: swept round level from far behind the right shoulder, and
/// wheeled once overhead by its own speed.
const GREAT_WHEEL: Move = Move {
    windup: &[key(1.0, In, Grip::new(0.06, -0.16, -0.56, -1.35, 0.0, 0.1))],
    recover: &[
        key(0.18, Out, Grip::new(-0.26, -0.2, -0.5, -1.3, 0.0, 1.2)),
        key(0.36, Smooth, Grip::new(-0.08, -0.1, -0.68, -0.4, 1.3, 0.3)),
        key(0.7, Even, Grip::new(0.16, -0.2, -0.68, -0.35, 5.4, 0.0)),
    ],
};

/// The quarterstaff's.
pub const QUARTERSTAFF: Moveset = Moveset {
    rest: Grip::new(0.24, -0.34, -0.54, -0.55, 0.5, 0.0),
    steps: [
        &[LASH, RAP],
        &[BUTT, LASH_BACK],
        &[SMASH_AND_SPIN, WINDMILL],
    ],
    charged: Grip::new(0.4, -0.08, -0.46, -1.0, -0.4, -1.1),
    heavy: &[GREAT_WHEEL],
    guard: Grip::new(0.26, -0.13, -0.52, -0.05, 1.5, 0.0),
};

// ----- the spear: the point, always the point ------------------------------

// Aimed up a little from below (or down from above), so that the butt of it
// stays out of the picture however far it is run in: with that showing, it
// looks thrown and not held. A thrust straight away from the eye hardly shows,
// so the point is cocked up and close first, and is seen to go out from there
// to the middle of the view.

/// Thrust straight in at the chest and pulled straight back.
const THRUST: Move = Move {
    windup: &[
        key(
            0.55,
            Smooth,
            Grip::new(0.32, -0.34, -0.22, -1.0, 0.0, -0.05),
        ),
        key(1.0, In, Grip::new(0.15, -0.3, -0.62, -1.3, 0.1, 0.12)),
    ],
    recover: &[
        key(0.12, Out, Grip::new(0.13, -0.3, -0.73, -1.3, 0.1, 0.1)),
        key(0.5, Smooth, Grip::new(0.26, -0.3, -0.34, -1.25, 0.1, 0.14)),
    ],
};
/// Driven up from the hip, under the ribs.
const LOW_THRUST: Move = Move {
    windup: &[
        key(0.55, Smooth, Grip::new(0.27, -0.5, -0.19, -1.36, -0.6, 0.0)),
        key(1.0, In, Grip::new(0.2, -0.42, -0.64, -1.16, -0.4, 0.1)),
    ],
    recover: &[
        key(0.14, Out, Grip::new(0.18, -0.36, -0.72, -1.0, -0.3, 0.1)),
        key(0.5, Smooth, Grip::new(0.26, -0.4, -0.4, -1.1, -0.1, 0.12)),
    ],
};
/// Carried across to the left and thrust in from there.
const CROSS_THRUST: Move = Move {
    windup: &[
        key(0.55, Smooth, Grip::new(-0.3, -0.34, -0.22, -1.0, 0.0, 0.05)),
        key(1.0, In, Grip::new(-0.15, -0.3, -0.62, -1.3, 0.0, -0.12)),
    ],
    recover: &[
        key(0.12, Out, Grip::new(-0.13, -0.3, -0.73, -1.3, 0.0, -0.1)),
        key(0.45, Smooth, Grip::new(0.0, -0.36, -0.42, -1.25, 0.0, 0.0)),
    ],
};
/// Lifted over the shoulder and stabbed down past a guard.
const HIGH_THRUST: Move = Move {
    windup: &[
        key(0.55, Smooth, Grip::new(0.28, 0.24, -0.24, -1.84, 0.1, 0.16)),
        key(1.0, In, Grip::new(0.17, 0.23, -0.64, -1.86, 0.1, 0.12)),
    ],
    recover: &[
        key(0.14, Out, Grip::new(0.15, 0.22, -0.72, -1.92, 0.1, 0.1)),
        key(0.45, Smooth, Grip::new(0.3, 0.12, -0.34, -1.7, 0.1, 0.16)),
    ],
};
/// A long lunge, thrown in with the whole body and left there a moment.
const LUNGE: Move = Move {
    windup: &[
        key(
            0.55,
            Smooth,
            Grip::new(0.36, -0.3, -0.2, -0.8, -0.15, -0.05),
        ),
        key(1.0, In, Grip::new(0.12, -0.32, -0.68, -1.3, 0.1, 0.09)),
    ],
    recover: &[
        key(0.16, Out, Grip::new(0.09, -0.33, -0.82, -1.3, 0.1, 0.07)),
        key(0.3, Smooth, Grip::new(0.09, -0.33, -0.81, -1.3, 0.1, 0.07)),
        key(0.6, Smooth, Grip::new(0.25, -0.3, -0.36, -1.28, 0.1, 0.13)),
    ],
};
/// Driven in low and heaved up, as if to lift what is on the end of it.
const HEAVE: Move = Move {
    windup: &[
        key(0.55, Smooth, Grip::new(0.2, -0.46, -0.24, -1.42, 0.0, 0.1)),
        key(1.0, In, Grip::new(0.1, -0.4, -0.66, -1.26, 0.0, 0.07)),
    ],
    recover: &[
        key(0.12, Out, Grip::new(0.07, -0.38, -0.74, -1.24, 0.0, 0.05)),
        key(0.36, Smooth, Grip::new(0.07, -0.24, -0.66, -0.7, 0.0, 0.05)),
        key(0.6, Smooth, Grip::new(0.2, -0.28, -0.5, -0.9, 0.1, 0.1)),
    ],
};
/// The heavy: the whole length of it run in at arm's reach, held there, and
/// dragged free.
const IMPALE: Move = Move {
    windup: &[key(1.0, In, Grip::new(0.1, -0.33, -0.72, -1.3, 0.1, 0.08))],
    recover: &[
        key(0.1, Out, Grip::new(0.07, -0.36, -0.88, -1.29, 0.1, 0.06)),
        key(
            0.36,
            Smooth,
            Grip::new(0.07, -0.36, -0.87, -1.29, 0.1, 0.06),
        ),
        key(0.62, Smooth, Grip::new(0.28, -0.3, -0.3, -1.3, 0.1, 0.14)),
    ],
};

/// The spear's.
pub const SPEAR: Moveset = Moveset {
    rest: Grip::new(0.25, -0.28, -0.48, -1.1, 0.12, 0.12),
    steps: [
        &[THRUST, LOW_THRUST],
        &[CROSS_THRUST, HIGH_THRUST],
        &[LUNGE, HEAVE],
    ],
    charged: Grip::new(0.36, -0.3, -0.24, -1.05, -0.1, -0.05),
    heavy: &[IMPALE],
    guard: Grip::new(0.24, -0.2, -0.52, -0.1, 1.2, 0.1),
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

    const LIGHTS: [Stroke; 3] = [
        Stroke::Light { step: 1 },
        Stroke::Light { step: 2 },
        Stroke::Finisher,
    ];

    /// Where the point `y` up `kind` is, `windup` of the way to the blow.
    fn winding(kind: WeaponKind, stroke: Stroke, way: usize, windup: f32, y: f32) -> Vec3 {
        let f = mid_stroke(kind, stroke, way, 0.0);
        let t = windup * f.swing_times().0;
        let f = Fighter {
            swing: Swing::WindingUp { t },
            ..f
        };
        at(held_pose(kind, &f, 0.0), Vec3::Y * y)
    }

    #[test]
    fn a_spear_is_only_ever_thrust() {
        for stroke in LIGHTS {
            for way in 0..SPEAR.ways(stroke).len() {
                let point = |w| winding(WeaponKind::Spear, stroke, way, w, 0.85);
                let by = point(1.0) - point(0.55);
                // Ahead, more than up, down or across.
                assert!(-by.z > 0.35, "{stroke:?} {way} goes {by}");
                assert!(
                    -by.z > 1.1 * by.truncate().length(),
                    "{stroke:?} {way} {by}"
                );
                let lands = on_screen(point(1.0), 16.0 / 9.0);
                assert!(lands.length() < 0.35, "{stroke:?} {way} at {lands}");
            }
        }
    }

    #[test]
    fn a_greataxe_goes_wider_than_a_warhammer_and_a_warhammer_rebounds() {
        let across = |kind| {
            let head = |w| winding(kind, Stroke::Light { step: 1 }, 0, w, 0.5);
            (head(1.0).x - head(0.62).x).abs()
        };
        assert!(across(WeaponKind::Greataxe) > 2.0 * across(WeaponKind::Warhammer));
        // The hammer's head falls, comes back up a little, and falls again.
        let head = |r: f32| {
            let f = mid_stroke(WeaponKind::Warhammer, Stroke::Finisher, 0, 0.0);
            let t = r * f.swing_times().1;
            let f = Fighter {
                swing: Swing::Recovering { t },
                ..f
            };
            at(held_pose(WeaponKind::Warhammer, &f, 0.0), Vec3::Y * 0.5).y
        };
        assert!(head(0.09) < head(0.0) - 0.1);
        assert!(head(0.16) > head(0.09) + 0.03);
        assert!(head(0.22) < head(0.16) - 0.03);
    }

    #[test]
    fn a_quarterstaff_strikes_with_its_foot_too() {
        let butt = Stroke::Light { step: 2 };
        let foot = winding(WeaponKind::Quarterstaff, butt, 0, 1.0, -0.25);
        let head = winding(WeaponKind::Quarterstaff, butt, 0, 1.0, 0.9);
        assert!(foot.z < head.z - 0.5, "{foot} {head}");
    }
}
