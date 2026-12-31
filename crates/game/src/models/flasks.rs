//! What anyone may carry on the belt beside the potions: a tonic, a flask of
//! frost, a pot of oil, a black candle and a chart of the floor. They lie on
//! the floor as the potions do ([`super::loot`]), and each has an outline of
//! its own, for its picture on the belt is a small one.

use super::*;
use crate::textures::{
    gear::{FLASK, FLASK_LEVEL},
    props::PARCHMENT,
};

/// Glazed stoneware, the brown of strong ale.
const STONEWARE: Mat = Mat::new(layer::BONE, 0.52, 0.22, 0.045);
/// The cold in a frost flask: far paler than a mana potion.
const FROST: Mat = Mat::new(layer::GEAR, 0.6, 1.2, 1.65);
/// Rime grown on the glass.
const RIME: Mat = Mat::new(layer::PLAIN, 0.27, 0.35, 0.41);
/// Oil as dark as old rust.
const OIL: Mat = Mat::new(layer::PLAIN, 0.062, 0.013, 0.006);
const TIN: Mat = Mat::new(layer::STEEL, 0.3, 0.29, 0.28);
const RAG: Mat = Mat::new(layer::CLOTH, 0.62, 0.52, 0.4);
/// Black wax: dark, but not so dark that its shape is lost.
const BLACK_WAX: Mat = Mat::new(layer::PLAIN, 0.02, 0.016, 0.024);
const WICK: Mat = Mat::new(layer::CLOTH, 0.95, 0.85, 0.66);
const INK: Mat = Mat::new(layer::PLAIN, 0.045, 0.03, 0.02);
const RED_INK: Mat = Mat::new(layer::PLAIN, 0.3, 0.025, 0.015);
const TWINE: Mat = Mat::new(layer::LEATHER, 0.6, 0.24, 0.16);

/// A thread of something that has run down an upright side `r` out from the
/// middle, at `turn` round from the front, from the height `top` to `foot`,
/// ending in a drop.
fn run(art: &mut Art, turn: f32, r: f32, (top, foot): (f32, f32), thick: f32, m: Mat) {
    let out = Vec3::new(turn.sin(), 0.0, -turn.cos());
    let at = |out_by: f32, y: f32| out * (r + out_by) + Vec3::Y * y;
    art.sweep(
        &[
            (at(-0.006, top + 0.002), 0.6 * thick, 0.4 * thick),
            (at(0.0, top - 0.004), thick, 0.7 * thick),
            (at(0.001, foot + 0.012), 0.75 * thick, 0.6 * thick),
            (at(0.001, foot + 0.004), 1.2 * thick, 0.9 * thick),
            (at(0.0, foot - 0.003), 0.0, 0.0),
        ],
        5,
        0.0,
        out,
        false,
        m,
    );
}

/// A squat stoneware jug with a loop to hold it by, bound round the belly in
/// leather. About 0.15 tall.
pub(super) fn fighters_tonic(art: &mut Art) {
    let id = Affine3A::IDENTITY;
    let flat = PI / 12.0;
    art.smooth(50.0, |a| {
        a.lathe(
            id,
            &[
                (0.0, 0.046),
                (0.006, 0.054),
                (0.03, 0.058),
                (0.066, 0.058),
                (0.082, 0.051),
                (0.094, 0.035),
                (0.1, 0.021),
                (0.12, 0.019),
                (0.125, 0.025),
                (0.133, 0.024),
            ],
            12,
            flat,
            STONEWARE,
        );
        a.revolve(
            id,
            &[
                (0.012, 0.0575),
                (0.018, 0.0615),
                (0.05, 0.0625),
                (0.056, 0.0585),
            ],
            12,
            flat,
            false,
            DARK_LEATHER,
        );
        a.sweep(
            &[
                (Vec3::new(0.018, 0.114, 0.0), 0.006, 0.006),
                (Vec3::new(0.042, 0.123, 0.0), 0.006, 0.006),
                (Vec3::new(0.059, 0.112, 0.0), 0.006, 0.006),
                (Vec3::new(0.06, 0.093, 0.0), 0.006, 0.006),
                (Vec3::new(0.046, 0.079, 0.0), 0.006, 0.006),
            ],
            5,
            0.0,
            Vec3::Z,
            false,
            STONEWARE,
        );
    });
    art.hoop(Vec3::Y * 0.034, Vec2::splat(0.062), 0.0032, 12, 3, CORK);
    art.smooth(60.0, |a| {
        a.lathe(id, &[(0.131, 0.0155), (0.149, 0.0175)], 8, PI / 8.0, CORK);
    });
}

/// A globe of pale cold glass under a short neck and a round stopper, rime
/// grown thick over its shoulder and standing out in spikes. About 0.17 tall.
pub(super) fn frost_flask(art: &mut Art) {
    let id = Affine3A::IDENTITY;
    let flat = PI / 10.0;
    let (r, middle) = (0.057, 0.055);
    let level = 0.088;
    let round = |y: f32| (y, (r * r - (y - middle) * (y - middle)).sqrt());
    art.wrapped(
        layer::GEAR,
        FLASK,
        Vec3::ZERO,
        Vec3::Y * (level / (1.0 - FLASK_LEVEL)),
        Vec3::NEG_Z,
        TAU,
        |a| {
            a.smooth(60.0, |a| {
                let belly = [0.0, 0.007, 0.02, 0.038, 0.058, 0.074, level, 0.1, 0.107];
                a.revolve(id, &belly.map(round), 10, flat, false, FROST);
                a.lathe(
                    id,
                    &[
                        (0.105, 0.023),
                        (0.122, 0.019),
                        (0.127, 0.025),
                        (0.134, 0.024),
                    ],
                    10,
                    flat,
                    FROST,
                );
            });
        },
    );
    art.smooth(50.0, |a| {
        a.drape(
            Vec3::ZERO,
            (0.0, TAU),
            12,
            &[
                (0.068, 0.0575, 0.0575),
                (0.092, 0.047, 0.047),
                (0.11, 0.024, 0.024),
            ],
            &[0.0, 0.016, 0.006, 0.018],
            RIME,
            None,
        );
        a.ball(Vec3::Y * 0.146, Vec3::splat(0.0165), 8, 5, RIME);
    });
    for (turn, high, long) in [
        (1.35f32, 0.094, 0.038),
        (2.6, 0.096, 0.028),
        (-1.75, 0.093, 0.034),
        (-0.75, 0.098, 0.024),
    ] {
        let out = Vec3::new(turn.sin(), 0.0, -turn.cos());
        let from = out * 0.034 + Vec3::Y * high;
        let to = from + (out + Vec3::Y * 0.75).normalize() * long;
        art.cone(from, to, 0.0085, 4, RIME);
    }
}

/// An open tin of oil the colour of rust, run over its lip, with a rag hung
/// over the side and a brush left standing in it. About 0.15 tall.
pub(super) fn barbed_oil(art: &mut Art) {
    let r = 0.054;
    art.smooth(40.0, |a| {
        a.revolve(
            Affine3A::IDENTITY,
            &[
                (0.0, 0.0),
                (0.0, 0.05),
                (0.004, r),
                (0.046, r),
                (0.049, 0.058),
                (0.056, 0.058),
                (0.056, 0.05),
                (0.046, 0.05),
                (0.046, 0.0),
            ],
            12,
            PI / 12.0,
            false,
            TIN,
        );
    });
    let brim: Vec<(f32, f32)> = (0..12)
        .map(|i| (TAU * i as f32 / 12.0).sin_cos())
        .map(|(x, z)| (0.0495 * x, 0.0495 * z))
        .collect();
    art.prism(&brim, 0.047, 0.049, OIL, OIL);
    art.smooth(70.0, |a| {
        for (turn, foot, thick) in [
            (-0.1, 0.012, 0.0065),
            (0.32, 0.027, 0.005),
            (-0.7, 0.03, 0.006),
        ] {
            run(a, turn, 0.058, (0.056, foot), thick, OIL);
        }
        a.drape(
            Vec3::ZERO,
            (0.75, 2.1),
            5,
            &[
                (0.012, 0.064, 0.064),
                (0.04, 0.061, 0.061),
                (0.059, 0.06, 0.06),
                (0.059, 0.043, 0.043),
            ],
            &[0.0, 0.01, 0.002, 0.014, 0.004],
            RAG,
            Some(RAG),
        );
    });
    let (foot, end) = (
        Vec3::new(0.012, 0.046, 0.012),
        Vec3::new(-0.058, 0.142, 0.018),
    );
    let collar = foot.lerp(end, 0.34);
    art.smooth(60.0, |a| {
        a.limb(foot, collar, 0.0125, 0.0095, 6, OIL);
        a.limb(collar, foot.lerp(end, 0.48), 0.0105, 0.0095, 6, TIN);
        a.limb(foot.lerp(end, 0.48), end, 0.0065, 0.0085, 6, CORK);
    });
}

/// A stub of black wax burnt lopsided in a small iron dish, run down its
/// sides and pooled, its pale wick standing. About 0.12 tall.
pub(super) fn black_candle(art: &mut Art) {
    let id = Affine3A::IDENTITY;
    art.smooth(48.0, |a| {
        a.lathe(
            id,
            &[
                (0.0, 0.046),
                (0.004, 0.05),
                (0.013, 0.07),
                (0.02, 0.075),
                (0.023, 0.071),
                (0.013, 0.058),
                (0.012, 0.03),
            ],
            12,
            PI / 12.0,
            ARMOUR_STEEL,
        );
    });
    art.smooth(60.0, |a| {
        // Sheared, so that one side of it stands higher.
        let burnt =
            Affine3A::from_mat3(Mat3::from_cols(Vec3::new(1.0, 0.16, 0.0), Vec3::Y, Vec3::Z));
        a.lathe(
            burnt,
            &[
                (0.016, 0.052),
                (0.021, 0.044),
                (0.03, 0.036),
                (0.08, 0.034),
                (0.086, 0.03),
                (0.079, 0.014),
            ],
            11,
            0.0,
            BLACK_WAX,
        );
        for (turn, top, foot, thick) in [
            (0.25, 0.085, 0.03, 0.0095),
            (-0.6, 0.082, 0.05, 0.008),
            (1.3, 0.09, 0.04, 0.009),
            (-1.7, 0.079, 0.026, 0.01),
            (3.0, 0.084, 0.036, 0.009),
        ] {
            run(a, turn, 0.0345, (top, foot), thick, BLACK_WAX);
        }
        a.sweep(
            &[
                (Vec3::new(0.0, 0.076, 0.0), 0.0042, 0.0042),
                (Vec3::new(0.0, 0.1, 0.0), 0.0038, 0.0038),
                (Vec3::new(-0.007, 0.115, 0.0), 0.003, 0.003),
            ],
            5,
            0.0,
            Vec3::Z,
            true,
            WICK,
        );
    });
}

/// A roll of parchment tied with cord, one corner of the sheet come loose
/// and lying open, with the rooms inked on it and one place crossed in red.
/// About 0.2 long.
pub(super) fn floor_chart(art: &mut Art) {
    let (half, r) = (0.1, 0.023);
    let (a, b) = (Vec3::new(-half, r, 0.0), Vec3::new(half, r, 0.0));
    let parchment = Mat::new(layer::PROPS, 1.25, 1.2, 1.1);
    art.wrapped(layer::PROPS, PARCHMENT, a, b, Vec3::NEG_Z, TAU, |art| {
        art.smooth(60.0, |art| {
            art.lathe(
                along(a, b, 1.0, 1.0),
                &[(0.0, r), (1.0, r)],
                12,
                0.0,
                parchment,
            );
        });
    });
    // The dark up the middle of the roll.
    let past = Vec3::X * 0.0006;
    art.limb(a - past, b + past, 0.011, 0.011, 8, HOLLOW);
    // The loose corner, narrowing as it comes away and curling at the end:
    // how far out, how high, and where its slanting edge is.
    let rows = [
        (0.0f32, 0.0015f32, 0.085f32),
        (-0.06, 0.0015, 0.035),
        (-0.083, 0.007, 0.012),
        (-0.098, 0.018, -0.004),
    ];
    let page = crate::textures::Rect::new(95.0, 59.0, 127.0, 63.0);
    let (across, down) = (Vec3::NEG_X * 2.0 * half, Vec3::NEG_Z * 0.1);
    art.projected(layer::PROPS, page, Vec3::X * half, across, down, |art| {
        for w in rows.windows(2) {
            let [(z0, y0, x0), (z1, y1, x1)] = [w[0], w[1]];
            let corners = [
                Vec3::new(-half, y0, z0),
                Vec3::new(x0, y0, z0),
                Vec3::new(x1, y1, z1),
                Vec3::new(-half, y1, z1),
            ];
            art.sheet(&corners, parchment, parchment);
        }
    });
    let mut stroke = |(x0, z0): (f32, f32), (x1, z1): (f32, f32), m: Mat| {
        let (from, to) = (Vec3::new(x0, 0.0022, z0), Vec3::new(x1, 0.0022, z1));
        let side = (to - from).cross(Vec3::Y).normalize() * 0.0019;
        up_quad(art, [from - side, to - side, to + side, from + side], m);
    };
    for (x, z, w, d) in [(-0.086, -0.058, 0.034, 0.024), (-0.02, -0.052, 0.034, 0.02)] {
        let [a, b, c, e] = [(x, z), (x + w, z), (x + w, z + d), (x, z + d)];
        for (p, q) in [(a, b), (b, c), (c, e), (e, a)] {
            stroke(p, q, INK);
        }
    }
    stroke((-0.052, -0.044), (-0.02, -0.044), INK);
    stroke((-0.076, -0.052), (-0.062, -0.04), RED_INK);
    stroke((-0.076, -0.04), (-0.062, -0.052), RED_INK);
    // The cord, over the one painted on the roll, and its two ends.
    art.transformed(
        Affine3A::from_translation(Vec3::new(0.004, r, 0.0)) * Affine3A::from_rotation_z(PI / 2.0),
        |a| a.hoop(Vec3::ZERO, Vec2::splat(r + 0.001), 0.0045, 12, 4, TWINE),
    );
    art.smooth(70.0, |a| {
        a.ball(
            Vec3::new(0.004, 0.044, -0.012),
            Vec3::splat(0.0075),
            6,
            4,
            TWINE,
        );
        for x in [0.034, -0.02] {
            a.sweep(
                &[
                    (Vec3::new(0.004, 0.044, -0.012), 0.0035, 0.0035),
                    (Vec3::new(0.5 * x + 0.002, 0.04, -0.021), 0.0035, 0.0035),
                    (Vec3::new(x, 0.016, -0.03), 0.003, 0.003),
                ],
                4,
                0.0,
                Vec3::X,
                true,
                TWINE,
            );
        }
    });
    art.settle();
}
