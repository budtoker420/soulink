//! The doors that are shut and what opens them: a gate's iron-bound leaf,
//! the leaf of a door barred on one side, and a lever on its plate (see
//! [`crate::doors`], which hangs and swings them).

use super::fixtures::timber;
use super::*;

/// A leaf's size. It is narrower than its doorway by a little less than
/// the posts of the frame, which it shuts against, and higher than the
/// opening under the lintel.
pub const LEAF_WIDTH: f32 = 0.83;
pub(super) const LEAF_HEIGHT: f32 = 1.02;
const LEAF_THICK: f32 = 0.05;
/// How far a leaf's foot clears the floor.
const LEAF_CLEAR: f32 = 0.006;

/// Where a lever's arm turns, out from the middle of its plate's back.
pub const LEVER_PIVOT: Vec3 = Vec3::new(0.0, 0.0, -0.036);

const IRON: Mat = Mat::new(layer::IRON, 0.62, 0.58, 0.54);
/// Iron that hands have kept bright.
const WORN: Mat = Mat::new(layer::STEEL, 0.78, 0.72, 0.64);

/// A leaf's five upright boards, no two quite alike in width, face or
/// colour, `tint` over them all, kept `inset` in from its edges.
fn boards(art: &mut Art, inset: f32, tint: Vec3) {
    // Where each ends (as a share of the width), how far its faces are let
    // in, and how bright it is.
    const CUTS: [(f32, f32, f32); 5] = [
        (0.21, 0.002, 0.94),
        (0.39, 0.0, 1.06),
        (0.62, 0.003, 0.88),
        (0.79, 0.001, 1.0),
        (1.0, 0.0025, 0.92),
    ];
    const GAP: f32 = 0.0035;
    let wide = LEAF_WIDTH - 2.0 * inset;
    let mut from = 0.0;
    for (to, let_in, bright) in CUTS {
        let t = tint * bright;
        timber(
            art,
            Vec3::new(inset + wide * from + GAP, LEAF_CLEAR + inset, let_in),
            Vec3::new(
                inset + wide * to - GAP,
                LEAF_HEIGHT - inset,
                LEAF_THICK - let_in,
            ),
            Mat::new(layer::WOOD, t.x, t.y, t.z),
        );
        from = to;
    }
    // What shows between the boards: more of the same, in shadow.
    let dark = tint * 0.4;
    timber(
        art,
        Vec3::new(inset + 0.004, LEAF_CLEAR + inset + 0.004, 0.012),
        Vec3::new(
            LEAF_WIDTH - inset - 0.004,
            LEAF_HEIGHT - inset - 0.004,
            LEAF_THICK - 0.012,
        ),
        Mat::new(layer::WOOD, dark.x, dark.y, dark.z),
    );
}

/// The head of a nail or a stud `r` wide, standing `out` off the face at
/// `at` towards `way` along Z.
fn stud(art: &mut Art, at: Vec3, way: f32, r: f32, out: f32) {
    art.cone(at, at + Vec3::Z * way * out, r, 5, IRON);
}

/// A gate's leaf: dark boards shut in an edging of iron, crossed on both
/// faces by three iron bands and two uprights, studded where they meet.
/// There is nothing on it to take hold of.
pub(super) fn gate_leaf(art: &mut Art) {
    let (w, h) = (LEAF_WIDTH, LEAF_HEIGHT);
    // Iron goes right through the leaf and stands `proud` off both faces.
    let bind = |art: &mut Art, (x0, x1): (f32, f32), (y0, y1): (f32, f32), proud: f32| {
        art.block(
            Vec3::new(x0, y0, -proud),
            Vec3::new(x1, y1, LEAF_THICK + proud),
            IRON,
        );
    };
    boards(art, 0.01, Vec3::new(0.62, 0.54, 0.47));
    let edge = 0.036;
    bind(art, (0.0, edge), (LEAF_CLEAR, h), 0.009);
    bind(art, (w - edge, w), (LEAF_CLEAR, h), 0.009);
    bind(
        art,
        (edge, w - edge),
        (LEAF_CLEAR, LEAF_CLEAR + edge),
        0.007,
    );
    bind(art, (edge, w - edge), (h - edge, h), 0.007);
    let uprights = [0.36 * w, 0.68 * w];
    for x in uprights {
        bind(
            art,
            (x - 0.027, x + 0.027),
            (LEAF_CLEAR + edge, h - edge),
            0.006,
        );
    }
    for y in [0.17, 0.52, 0.87] {
        bind(art, (0.002, w - 0.002), (y - 0.036, y + 0.036), 0.012);
        for x in [edge * 0.5, uprights[0], uprights[1], w - edge * 0.5] {
            stud(art, Vec3::new(x, y, -0.011), -1.0, 0.017, 0.012);
            stud(art, Vec3::new(x, y, LEAF_THICK + 0.011), 1.0, 0.017, 0.012);
        }
    }
}

/// The leaf of a door barred on one side: old boards, plain on the far
/// face but for their nails, and on the near one (-Z) nailed to two
/// ledges, with a stout bar across between them in two iron brackets.
pub(super) fn barred_leaf(art: &mut Art) {
    let w = LEAF_WIDTH;
    boards(art, 0.0, Vec3::new(0.8, 0.7, 0.6));
    let ledge = Mat::new(layer::WOOD, 0.6, 0.52, 0.45);
    for y in [0.2, 0.85] {
        timber(
            art,
            Vec3::new(0.03, y - 0.045, -0.018),
            Vec3::new(w - 0.03, y + 0.045, 0.003),
            ledge,
        );
        for x in [0.1, 0.3, 0.5, 0.73] {
            stud(art, Vec3::new(x * w, y, -0.017), -1.0, 0.009, 0.006);
            stud(
                art,
                Vec3::new(x * w, y, LEAF_THICK - 0.003),
                1.0,
                0.009,
                0.008,
            );
        }
    }
    // The bar, end to end behind the posts of the frame.
    timber(
        art,
        Vec3::new(0.013, 0.475, -0.064),
        Vec3::new(w - 0.013, 0.588, -0.018),
        Mat::new(layer::WOOD, 1.08, 0.95, 0.78),
    );
    for x in [0.23 * w, 0.77 * w] {
        let mut iron = |lo: Vec3, hi: Vec3| art.block(lo, hi, IRON);
        let (x0, x1) = (x - 0.03, x + 0.03);
        // Its back on the boards, a shelf under the bar, a lip before it.
        iron(Vec3::new(x0, 0.41, -0.016), Vec3::new(x1, 0.655, 0.003));
        iron(Vec3::new(x0, 0.454, -0.078), Vec3::new(x1, 0.474, -0.015));
        iron(Vec3::new(x0, 0.474, -0.078), Vec3::new(x1, 0.61, -0.066));
    }
}

/// A lever's plate: dark iron, taller than wide, bolted to the wall at its
/// corners, with two cheeks standing out of its middle and a pin through
/// them that the arm turns on ([`LEVER_PIVOT`]).
pub(super) fn lever(art: &mut Art) {
    let dark = Mat::new(layer::IRON, 0.46, 0.43, 0.4);
    art.block(
        Vec3::new(-0.07, -0.135, -0.014),
        Vec3::new(0.07, 0.135, 0.0),
        dark,
    );
    for x in [-0.05, 0.05] {
        for y in [-0.112, 0.112] {
            stud(art, Vec3::new(x, y, -0.013), -1.0, 0.015, 0.012);
        }
    }
    art.mirrored(|a| {
        a.taper(
            Affine3A::from_translation(Vec3::new(0.028, 0.0, 0.0))
                * Affine3A::from_rotation_x(-PI / 2.0),
            0.013,
            Vec2::new(0.009, 0.065),
            0.062,
            Vec2::new(0.009, 0.026),
            IRON,
        );
    });
    let pin = Vec3::X * 0.043;
    art.limb(LEVER_PIVOT - pin, LEVER_PIVOT + pin, 0.01, 0.01, 6, WORN);
}

/// A lever's arm: a square bar of worn iron up from a hub on the pivot, a
/// grip of pale wood near its end and an iron knob on it, all a size too
/// stout, so that it is picked out across a room.
pub(super) fn lever_arm(art: &mut Art) {
    art.cuboid(Vec3::ZERO, Vec3::new(0.0175, 0.02, 0.02), IRON);
    art.beam(
        Vec3::Y * 0.012,
        Vec3::Y * 0.15,
        Vec2::splat(0.014),
        Vec2::splat(0.0115),
        WORN,
    );
    art.with_grain(Vec3::Y, |a| {
        a.limb(
            Vec3::Y * 0.135,
            Vec3::Y * 0.235,
            0.02,
            0.0225,
            7,
            Mat::new(layer::WOOD, 1.05, 0.9, 0.7),
        );
    });
    art.ball(Vec3::Y * 0.24, Vec3::splat(0.0245), 7, 4, WORN);
}
