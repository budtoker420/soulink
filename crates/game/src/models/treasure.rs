//! Treasure and the people who deal in it: the coffer somebody hid and the
//! reliquary of a saint, which stand in the dungeon to be smashed open for
//! what is in them, the altar that has something to offer and will not be
//! smashed, and the Town's jeweller and the counter he sells from.
//!
//! The coffer and the reliquary stand on y = 0 about the origin, as the
//! dungeon's furniture does, and each is told apart from the crate and the
//! chest at a glance: the coffer small, squat, dark and more iron than wood;
//! the reliquary a little gilt house on a stone plinth, the brightest metal
//! below ground and still tarnished. The jeweller is built as the other
//! townsfolk are (see [`super::townsfolk`]), with a head that turns on his
//! neck; the town sheet has no room left, so he wears a face that is
//! already on it and is dressed in the shared finishes, tinted. The
//! showcase stands in the Town as the stall does, its front to -Z.

use super::brute::{hull, lid};
use super::townsfolk::{SKIN, hand, head};
use super::*;
use crate::textures::town as sheet;

/// Where faces meet at less than this, cloth and skin are rounded off.
const ROUND: f32 = 70.0;
/// All the way round, from the back to the back.
const ROUND_ARC: (f32, f32) = (-PI, PI);

/// Gilding and brass, tarnished: on the steel finish, warm, the brightest
/// metal there is and still dull.
const GILT: Mat = Mat::new(layer::STEEL, 0.94, 0.64, 0.25);
/// Gilding gone brown in the mouldings, where hands and rags never reach.
const TARNISH: Mat = Mat::new(layer::STEEL, 0.48, 0.32, 0.13);
/// The dark of a recess in gilt work.
const RECESS: Mat = Mat::new(layer::STEEL, 0.2, 0.14, 0.08);

/// A cut stone of `colour`, its girdle `r` across, standing `h` tall on
/// `at`: a pointed foot under a flat table, as stones are set or laid out.
fn cut_stone(art: &mut Art, at: Vec3, r: f32, h: f32, sides: usize, m: Mat) {
    art.lathe(
        Affine3A::from_translation(at),
        &[(0.0, 0.0), (0.45 * h, r), (h, 0.62 * r)],
        sides,
        0.0,
        m,
    );
}

/// A strap of iron laid over a box along the profile `(y, z)` of its
/// surface at `x`, `half` its width either side and standing `out` proud:
/// one solid per stretch, each mitred to the next.
fn strap(art: &mut Art, x: f32, half: f32, profile: &[(f32, f32)], out: f32, m: Mat) {
    let last = profile.len() - 1;
    let normal = |i: usize| {
        let d = (Vec2::from(profile[i + 1]) - Vec2::from(profile[i])).normalize();
        Vec2::new(d.y, -d.x)
    };
    let offset = |i: usize| {
        if i == 0 {
            normal(0)
        } else if i == last {
            normal(last - 1)
        } else {
            let (a, b) = (normal(i - 1), normal(i));
            (a + b) / (1.0 + a.dot(b))
        }
    };
    for i in 0..last {
        let corners = std::array::from_fn(|k| {
            let node = i + (k >> 1 & 1);
            let lift = if k & 4 != 0 { 0.0 } else { out };
            let p = Vec2::from(profile[node]) + offset(node) * lift;
            let side = if k & 1 != 0 { half } else { -half };
            Vec3::new(x + side, p.x, p.y)
        });
        art.hexa(corners, m);
    }
}

// ---------------------------------------------------------------------------
// The coffer.

/// Half the coffer's width and depth.
const COFFER_HALF: Vec2 = Vec2::new(0.135, 0.095);
/// Where its lid meets its body; the foot of its hipped top; its top.
const COFFER_SEAM: f32 = 0.16;
const COFFER_EAVE: f32 = 0.205;
const COFFER_TOP: f32 = 0.243;
/// Half the depth of its flat top.
const COFFER_CROWN: f32 = 0.06;

/// An iron-bound strongbox somebody hid: a squat box of near-black oak
/// with a hipped lid, shut, bound in heavy iron (a band round its foot and
/// its seam, angle irons up its corners, two broad straps over the lid
/// and down front and back, riveted), a drop handle at each end and a big
/// padlock hung on its hasp. About 0.28 by 0.2 and 0.25 tall.
pub(super) fn coffer(art: &mut Art) {
    let wood = Mat::new(layer::WOOD, 0.42, 0.34, 0.29);
    let iron = Mat::new(layer::IRON, 0.62, 0.58, 0.55);
    let worn = Mat::new(layer::IRON, 0.9, 0.84, 0.76);
    let (hx, hz) = (COFFER_HALF.x, COFFER_HALF.y);
    timber(
        art,
        Vec3::new(-hx, 0.0, -hz),
        Vec3::new(hx, COFFER_EAVE, hz),
        wood,
    );
    art.with_grain(Vec3::X, |a| {
        a.taper(
            Affine3A::IDENTITY,
            COFFER_EAVE,
            Vec2::new(hx, hz),
            COFFER_TOP,
            Vec2::new(hx - 0.022, COFFER_CROWN),
            wood,
        );
    });
    // Bands round the foot and the seam, and angle irons up the corners.
    for (y0, y1, out) in [
        (0.0, 0.026, 0.005),
        (COFFER_SEAM - 0.01, COFFER_SEAM + 0.012, 0.004),
    ] {
        art.block(
            Vec3::new(-hx - out, y0, -hz - out),
            Vec3::new(hx + out, y1, hz + out),
            iron,
        );
    }
    for (sx, sz) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0f32)] {
        let span = |s: f32, h: f32| {
            let (a, b) = (h - 0.024, h + 0.0055);
            if s > 0.0 { (a, b) } else { (-b, -a) }
        };
        let ((x0, x1), (z0, z1)) = (span(sx, hx), span(sz, hz));
        art.block(
            Vec3::new(x0, 0.0, z0),
            Vec3::new(x1, COFFER_EAVE + 0.004, z1),
            iron,
        );
    }
    // Two broad straps up the front, over the lid and down the back.
    let profile = [
        (0.0, -hz),
        (COFFER_EAVE, -hz),
        (COFFER_TOP, -COFFER_CROWN),
        (COFFER_TOP, COFFER_CROWN),
        (COFFER_EAVE, hz),
        (0.0, hz),
    ];
    for x in [-0.07, 0.07] {
        strap(art, x, 0.018, &profile, 0.0075, iron);
        for y in [0.06, 0.125] {
            art.cuboid(
                Vec3::new(x, y, -hz - 0.0085),
                Vec3::new(0.0045, 0.0045, 0.0015),
                worn,
            );
        }
    }
    // A drop handle at either end.
    for s in [1.0f32, -1.0] {
        art.transformed(
            Affine3A::from_translation(Vec3::new(s * (hx + 0.006), 0.112, 0.0))
                * Affine3A::from_rotation_z(PI / 2.0),
            |a| a.hoop(Vec3::ZERO, Vec2::splat(0.024), 0.0045, 8, 3, iron),
        );
    }
    // The hasp down from the lid over its staple, and a big padlock hung
    // on it, its keyhole to the front.
    art.block(
        Vec3::new(-0.034, 0.088, -hz - 0.006),
        Vec3::new(0.034, COFFER_SEAM - 0.01, -hz),
        iron,
    );
    art.block(
        Vec3::new(-0.013, 0.118, -hz - 0.011),
        Vec3::new(0.013, COFFER_EAVE - 0.004, -hz - 0.004),
        iron,
    );
    let lock = Vec3::new(0.0, 0.085, -hz - 0.022);
    art.transformed(
        Affine3A::from_translation(lock + Vec3::Y * 0.03) * Affine3A::from_rotation_x(PI / 2.0),
        |a| a.hoop(Vec3::ZERO, Vec2::splat(0.017), 0.0045, 8, 3, worn),
    );
    art.block(
        lock - Vec3::new(0.03, 0.028, 0.01),
        lock + Vec3::new(0.03, 0.028, 0.01),
        iron,
    );
    art.block(
        lock + Vec3::new(-0.004, -0.016, -0.0105),
        lock + Vec3::new(0.004, 0.004, -0.0095),
        SOCKET,
    );
}

// ---------------------------------------------------------------------------
// The reliquary.

/// Where the reliquary's stone plinth ends and its casket begins.
const PLINTH_TOP: f32 = 0.155;
/// Half the width and depth of the casket's walls.
const CASKET_HALF: Vec2 = Vec2::new(0.078, 0.048);
/// The top of its walls and cornice, and its roof's ridge.
const CASKET_WALLS: f32 = 0.31;
const CASKET_EAVES: f32 = 0.322;
const CASKET_RIDGE: f32 = 0.41;
/// The roof's half width and depth at the eaves.
const CASKET_ROOF: Vec2 = Vec2::new(0.092, 0.064);

/// A gilt casket for a saint's bones, a little house of tarnished brass on
/// a short stone plinth: walls arcaded in front and behind, an arch in
/// each gable, a pitched roof ribbed down its slopes and crested along the
/// ridge, a cross standing on the ridge, and a cut stone set in each slope
/// and in the cornice in front. About 0.21 by 0.16 and 0.5 tall.
pub(super) fn reliquary(art: &mut Art) {
    let stone =
        |k: usize, shade: f32| Mat::new(layer::WALLS[k % 3], shade, shade * 0.97, shade * 0.92);
    // The plinth: a foot, a shaft and a moulded cap.
    for (y0, h0, y1, h1, m) in [
        (0.0, (0.105, 0.082), 0.03, (0.1, 0.077), stone(1, 0.62)),
        (0.03, (0.084, 0.062), 0.128, (0.08, 0.058), stone(0, 0.78)),
        (
            0.128,
            (0.092, 0.068),
            PLINTH_TOP,
            (0.1, 0.076),
            stone(2, 0.72),
        ),
    ] {
        art.taper(
            Affine3A::IDENTITY,
            y0,
            Vec2::new(h0.0, h0.1),
            y1,
            Vec2::new(h1.0, h1.1),
            m,
        );
    }
    // The casket: a moulded foot, the walls and a cornice under the roof.
    let (hx, hz) = (CASKET_HALF.x, CASKET_HALF.y);
    art.block(
        Vec3::new(-hx - 0.007, PLINTH_TOP, -hz - 0.007),
        Vec3::new(hx + 0.007, PLINTH_TOP + 0.018, hz + 0.007),
        TARNISH,
    );
    art.block(
        Vec3::new(-hx, PLINTH_TOP + 0.018, -hz),
        Vec3::new(hx, CASKET_WALLS, hz),
        GILT,
    );
    art.block(
        Vec3::new(-hx - 0.006, CASKET_WALLS, -hz - 0.006),
        Vec3::new(hx + 0.006, CASKET_EAVES, hz + 0.006),
        TARNISH,
    );
    // Three arches in front and behind, one in each gable end.
    for turn in [0.0, PI] {
        art.transformed(Affine3A::from_rotation_y(turn), |a| {
            arcade(a, hz, &[-0.051, 0.0, 0.051], true);
        });
    }
    for turn in [-PI / 2.0, PI / 2.0] {
        art.transformed(Affine3A::from_rotation_y(turn), |a| {
            arcade(a, hx, &[0.0], false);
        });
    }
    // The roof, its ridge along X, and two ribs down each slope.
    art.taper(
        Affine3A::IDENTITY,
        CASKET_EAVES,
        CASKET_ROOF,
        CASKET_RIDGE,
        Vec2::new(CASKET_ROOF.x, 0.0),
        GILT,
    );
    let rise = CASKET_RIDGE - CASKET_EAVES;
    for s in [1.0f32, -1.0] {
        let out = Vec3::new(0.0, CASKET_ROOF.y, -s * rise).normalize() * 0.0035;
        for x in [-0.046f32, 0.046] {
            art.beam(
                Vec3::new(x, CASKET_EAVES, -s * CASKET_ROOF.y) + out,
                Vec3::new(x, CASKET_RIDGE, 0.0) + out,
                Vec2::new(0.005, 0.003),
                Vec2::new(0.005, 0.003),
                TARNISH,
            );
        }
        // A cut stone set in the middle of the slope, red in front and
        // blue behind.
        let colour = if s > 0.0 {
            Mat::new(layer::PLAIN, 0.42, 0.05, 0.05)
        } else {
            Mat::new(layer::PLAIN, 0.07, 0.1, 0.32)
        };
        let mid = Vec3::new(0.0, CASKET_EAVES + 0.45 * rise, -s * 0.55 * CASKET_ROOF.y);
        art.ball(mid + out, Vec3::new(0.014, 0.012, 0.012), 6, 3, colour);
    }
    // Cresting along the ridge, knobbed at each end, and the cross.
    art.beam(
        Vec3::new(-CASKET_ROOF.x, CASKET_RIDGE, 0.0),
        Vec3::new(CASKET_ROOF.x, CASKET_RIDGE, 0.0),
        Vec2::splat(0.006),
        Vec2::splat(0.006),
        TARNISH,
    );
    for s in [1.0f32, -1.0] {
        art.cone(
            Vec3::new(s * CASKET_ROOF.x, CASKET_RIDGE - 0.004, 0.0),
            Vec3::new(s * CASKET_ROOF.x, CASKET_RIDGE + 0.03, 0.0),
            0.009,
            4,
            GILT,
        );
    }
    art.beam(
        Vec3::new(0.0, CASKET_RIDGE - 0.004, 0.0),
        Vec3::new(0.0, 0.5, 0.0),
        Vec2::splat(0.0055),
        Vec2::splat(0.0055),
        GILT,
    );
    art.beam(
        Vec3::new(-0.026, 0.468, 0.0),
        Vec3::new(0.026, 0.468, 0.0),
        Vec2::splat(0.0055),
        Vec2::splat(0.0055),
        GILT,
    );
    // A green stone in the cornice, over the middle arch.
    cut_stone(
        art,
        Vec3::new(0.0, (CASKET_WALLS + CASKET_EAVES) / 2.0, -hz - 0.006),
        0.008,
        0.008,
        5,
        Mat::new(layer::PLAIN, 0.07, 0.26, 0.1),
    );
}

/// The arches across a wall of the casket facing -Z at depth `depth`:
/// each a dark round-headed recess centred on one of `centres`, and, with
/// `columns`, little gilt columns between and either side of them.
fn arcade(art: &mut Art, depth: f32, centres: &[f32], columns: bool) {
    let (foot, spring, r) = (PLINTH_TOP + 0.035, 0.27, 0.017);
    for &x in centres {
        let mut outline = vec![(x - r, foot), (x + r, foot)];
        outline.extend((0..=4).map(|k| {
            let a = PI * k as f32 / 4.0;
            (x + r * a.cos(), spring + r * a.sin())
        }));
        outline.dedup();
        front_poly(art, -depth - 0.0006, &outline, RECESS);
    }
    if columns {
        let step = centres[1] - centres[0];
        let first = centres[0] - step / 2.0;
        for k in 0..=centres.len() {
            let x = first + step * k as f32;
            art.block(
                Vec3::new(x - 0.004, foot - 0.008, -depth - 0.005),
                Vec3::new(x + 0.004, spring + r + 0.006, -depth),
                TARNISH,
            );
        }
    }
}

// ---------------------------------------------------------------------------
// The altar.

/// Where the altar's fire burns: on the coals in its bowl.
pub const ALTAR_FIRE: Vec3 = Vec3::new(0.0, 0.535, 0.0);
/// The underside and the top of its slab, and half its width and depth.
const SLAB_FOOT: f32 = 0.4;
const SLAB_TOP: f32 = 0.475;
const SLAB_HALF: Vec2 = Vec2::new(0.3, 0.17);
/// Half the width and depth of the block it lies on.
const ALTAR_HALF: Vec2 = Vec2::new(0.225, 0.115);

/// An altar nobody has tended in an age: a step, a block of worn courses
/// between squat corner posts with a skull walled into a niche in its front,
/// and a heavy slab with one corner broken off. A shallow bowl stands in the
/// middle of the slab, blackened inside, and what was poured out in it has
/// run over the slab's edge and down the front. About 0.6 by 0.35 and 0.56
/// tall.
pub(super) fn altar(art: &mut Art) {
    let stone = |shade: f32| Mat::new(layer::CRYPT_WALL, shade, shade * 0.93, shade * 0.82);
    let blood = |shade: f32| Mat::new(layer::CRYPT_WALL, shade, shade * 0.22, shade * 0.16);
    let (hx, hz) = (ALTAR_HALF.x, ALTAR_HALF.y);
    // The step, and three stones each laid a little out of true.
    hewn(art, 0.03, |a| {
        a.taper(
            Affine3A::IDENTITY,
            0.0,
            Vec2::new(0.295, 0.17),
            0.055,
            Vec2::new(0.282, 0.158),
            stone(0.46),
        );
    });
    for (y0, y1, aside, turn, shade) in [
        (0.055, 0.165, 0.006, 0.012, 0.52),
        (0.165, 0.29, -0.005, -0.015, 0.62),
        (0.29, 0.37, 0.004, 0.01, 0.55),
    ] {
        hewn(art, (y0 + y1) / 2.0, |a| {
            a.taper(
                Affine3A::from_translation(Vec3::X * aside) * Affine3A::from_rotation_y(turn),
                y0,
                Vec2::new(hx, hz),
                y1 - 0.004,
                Vec2::new(hx - 0.004, hz - 0.003),
                stone(shade),
            );
        });
    }
    hewn(art, 0.38, |a| {
        a.taper(
            Affine3A::IDENTITY,
            0.366,
            Vec2::new(hx - 0.01, hz - 0.01),
            SLAB_FOOT,
            Vec2::new(0.275, 0.152),
            stone(0.42),
        );
    });
    // The posts at its front corners.
    for s in [1.0f32, -1.0] {
        hewn(art, 0.2, |a| {
            a.smooth(50.0, |a| {
                a.revolve(
                    Affine3A::from_translation(Vec3::new(s * (hx - 0.004), 0.0, -hz + 0.004)),
                    &[
                        (0.05, 0.043),
                        (0.085, 0.04),
                        (0.1, 0.028),
                        (0.33, 0.026),
                        (0.35, 0.04),
                        (0.385, 0.044),
                    ],
                    6,
                    0.0,
                    false,
                    stone(0.66),
                );
            });
        });
    }
    // The slab, its near right corner broken away.
    let (sx, sz) = (SLAB_HALF.x, SLAB_HALF.y);
    let (cut, chip) = (0.075, 0.05);
    let outline = [
        (sx, sz),
        (sx, -sz + chip),
        (sx - cut, -sz),
        (-sx, -sz),
        (-sx, sz),
    ];
    hewn(art, SLAB_TOP, |a| {
        a.prism(&outline, SLAB_FOOT, SLAB_TOP, stone(0.7), stone(0.7));
    });
    // The bowl.
    let rim = 0.553;
    hewn(art, rim, |a| {
        a.smooth(60.0, |a| {
            a.revolve(
                Affine3A::IDENTITY,
                &[
                    (SLAB_TOP - 0.004, 0.085),
                    (0.5, 0.108),
                    (0.535, 0.137),
                    (rim, 0.139),
                    (rim + 0.004, 0.128),
                ],
                10,
                PI / 10.0,
                false,
                stone(0.6),
            );
            a.revolve(
                Affine3A::IDENTITY,
                &[(rim + 0.004, 0.128), (0.535, 0.112), (0.515, 0.0)],
                10,
                PI / 10.0,
                false,
                stone(0.16),
            );
        });
    });
    // What ran out of it: over the slab, down its edge and down the block.
    let wet = SLAB_TOP + 0.0012;
    let lip = -sz - 0.0012;
    hewn(art, SLAB_TOP, |a| {
        a.quad(
            [
                Vec3::new(-0.06, wet, -0.07),
                Vec3::new(0.05, wet, -0.07),
                Vec3::new(0.062, wet, -sz),
                Vec3::new(-0.088, wet, -sz),
            ],
            blood(0.3),
        );
        for (x, half, foot) in [
            (-0.066, 0.023, 0.43),
            (-0.013, 0.031, 0.401),
            (0.039, 0.022, 0.449),
        ] {
            run(a, lip, x, half, (wet, foot), blood(0.26));
        }
    });
    hewn(art, 0.2, |a| {
        for (x, half, foot, shade) in [
            (-0.012, 0.034, 0.075, 0.24),
            (0.092, 0.012, 0.262, 0.21),
            (-0.106, 0.016, 0.135, 0.23),
        ] {
            run(a, -hz - 0.0045, x, half, (0.37, foot), blood(shade));
        }
    });
    // The niche and its skull.
    let (sill, spring, r) = (0.13, 0.235, 0.068);
    let mut arch = vec![(-r, sill), (r, sill)];
    arch.extend((0..=5).map(|k| {
        let a = PI * k as f32 / 5.0;
        (r * a.cos(), spring + r * a.sin())
    }));
    front_poly(
        art,
        -hz - 0.0055,
        &arch,
        Mat::new(layer::PLAIN, 0.022, 0.018, 0.016),
    );
    let bone = Mat::new(layer::BONE, 0.62, 0.54, 0.4);
    art.smooth(70.0, |a| {
        a.ball(
            Vec3::new(0.0, 0.215, -hz + 0.002),
            Vec3::new(0.041, 0.044, 0.04),
            8,
            5,
            bone,
        );
    });
    art.taper(
        Affine3A::from_translation(Vec3::new(0.0, 0.0, -hz - 0.012)),
        0.148,
        Vec2::new(0.02, 0.016),
        0.195,
        Vec2::new(0.028, 0.02),
        bone,
    );
    for x in [-0.0165f32, 0.0165] {
        art.ball(
            Vec3::new(x, 0.208, -hz - 0.0315),
            Vec3::new(0.0115, 0.0125, 0.008),
            5,
            3,
            SOCKET,
        );
    }
}

/// Builds `f` and cuts all of it from the middle of one of the Crypt's big
/// dressed blocks, about the height `mid`, so that no joint of the masonry
/// runs across a stone.
fn hewn(art: &mut Art, mid: f32, f: impl FnOnce(&mut Art)) {
    /// The middle of that block in the wall's picture, and how much of the
    /// picture goes by in a tile.
    const BLOCK: Vec2 = Vec2::new(0.63, 0.857);
    const ACROSS: f32 = 0.7;
    const DOWN: f32 = 0.45;
    let first = art.mesh.vertices.len();
    f(art);
    for v in &mut art.mesh.vertices[first..] {
        let [x, y, z] = v.position;
        v.uv = [
            BLOCK.x - (x + 0.4 * z) * ACROSS,
            BLOCK.y - (y - mid - z) * DOWN,
        ];
    }
}

/// A run of something dried on a face at depth `z`, `half` its width either
/// side of `x`, from the first of `(top, foot)` down to the other: it thins
/// as it goes and ends in a drop.
fn run(art: &mut Art, z: f32, x: f32, half: f32, (top, foot): (f32, f32), m: Mat) {
    const RUN: [(f32, f32); 6] = [
        (0.0, 1.0),
        (0.14, 0.62),
        (0.5, 0.36),
        (0.86, 0.4),
        (0.95, 0.32),
        (1.0, 0.1),
    ];
    let at = |(down, wide): (f32, f32), side: f32| {
        // Never quite straight down.
        let x = x + 0.15 * half * (7.0 * down).sin() + side * wide * half;
        (x, top + (foot - top) * down)
    };
    for w in RUN.windows(2) {
        let corners = [at(w[1], -1.0), at(w[1], 1.0), at(w[0], 1.0), at(w[0], -1.0)];
        front_poly(art, z, &corners, m);
    }
}

// ---------------------------------------------------------------------------
// The jeweller.

/// The top of the jeweller's neck, where his head turns.
pub(super) const JEWELLER_NECK: Vec3 = Vec3::new(0.0, 0.83, 0.006);
/// The middle of his head from the top of his neck.
pub(super) const JEWELLER_HEAD: Vec3 = Vec3::new(0.0, 0.066, -0.012);
/// His head, a little smaller than the merchant's: a slight man.
const JEWELLER_HEAD_SCALE: f32 = 0.96;

/// His long robe, deep plum wool.
const ROBE: Mat = Mat::new(layer::CLOTH, 0.3, 0.12, 0.2);
/// The fur at his collar, cuffs and cap.
const FUR: Mat = Mat::new(layer::CLOTH, 0.27, 0.2, 0.14);
/// The brocade down the front of his robe, dull gold thread.
const BROCADE: Mat = Mat::new(layer::CLOTH, 0.48, 0.36, 0.15);

/// A slight, upright old jeweller in a long robe of deep plum to the
/// ground, a broad fur collar over his shoulders and brocade down his
/// front, a tall soft cap rolled in fur, a heavy gold chain sagging over
/// his chest with a medallion on it and a loupe hung on a cord beside it,
/// a purse at his belt; his left hand at his waist, his right raised
/// holding a red stone up to the light.
pub(super) fn jeweller(art: &mut Art) {
    let shoe = Mat::new(layer::LEATHER, 0.36, 0.28, 0.24);
    let belt = Mat::new(layer::LEATHER, 0.42, 0.33, 0.27);
    // The toes of his shoes, out from under the hem.
    art.mirrored(|a| {
        a.smooth(60.0, |a| {
            a.beam(
                Vec3::new(0.046, 0.017, -0.06),
                Vec3::new(0.049, 0.013, -0.132),
                Vec2::new(0.024, 0.016),
                Vec2::new(0.018, 0.01),
                shoe,
            );
        });
    });
    // The robe, from the hem to the neck, narrow in the waist.
    let robe = [
        (Vec3::new(0.0, 0.012, 0.0), 0.125, 0.112),
        (Vec3::new(0.0, 0.16, 0.0), 0.115, 0.1),
        (Vec3::new(0.0, 0.32, 0.0), 0.104, 0.088),
        (Vec3::new(0.0, 0.46, 0.0), 0.097, 0.08),
        (Vec3::new(0.0, 0.56, 0.0), 0.103, 0.082),
        (Vec3::new(0.0, 0.66, 0.0), 0.118, 0.086),
        (Vec3::new(0.0, 0.74, 0.004), 0.13, 0.088),
        (Vec3::new(0.0, 0.79, 0.006), 0.105, 0.075),
        (Vec3::new(0.0, 0.825, 0.006), 0.05, 0.046),
    ];
    art.smooth(ROUND, |a| {
        hull(a, &robe, ROUND_ARC, 12, 1.0, &[], ROBE);
        lid(
            a,
            robe[8],
            ROUND_ARC,
            12,
            1.0,
            Vec3::new(0.0, 0.835, 0.006),
            true,
            ROBE,
        );
    });
    // Brocade down the front, from the collar to the hem.
    let path: Vec<(Vec3, f32, f32)> = robe[..7]
        .iter()
        .map(|&(c, _, rz)| (Vec3::new(0.0, c.y, c.z - rz - 0.003), 0.0055, 0.028))
        .collect();
    art.sweep(&path, 4, PI / 4.0, Vec3::X, true, BROCADE);
    // His belt with a gilt buckle, and a purse at his left hip.
    let band = [
        (Vec3::new(0.0, 0.468, 0.0), 0.1, 0.084),
        (Vec3::new(0.0, 0.5, 0.0), 0.1, 0.084),
    ];
    art.smooth(ROUND, |a| hull(a, &band, ROUND_ARC, 12, 1.0, &[], belt));
    art.block(
        Vec3::new(-0.016, 0.47, -0.092),
        Vec3::new(0.016, 0.498, -0.083),
        GILT,
    );
    art.smooth(ROUND, |a| {
        a.ball(
            Vec3::new(-0.088, 0.43, -0.05),
            Vec3::new(0.026, 0.036, 0.02),
            6,
            4,
            belt,
        );
    });
    // The fur collar, thick over his shoulders.
    let collar = [
        (Vec3::new(0.0, 0.7, 0.004), 0.128, 0.094),
        (Vec3::new(0.0, 0.735, 0.004), 0.148, 0.106),
        (Vec3::new(0.0, 0.775, 0.006), 0.14, 0.1),
        (Vec3::new(0.0, 0.8, 0.006), 0.11, 0.084),
        (Vec3::new(0.0, 0.817, 0.006), 0.074, 0.064),
    ];
    art.smooth(ROUND, |a| hull(a, &collar, ROUND_ARC, 12, 1.0, &[], FUR));
    chain(art);
    jeweller_arms(art);
    art.part(part::HEAD, |a| {
        let centre = JEWELLER_NECK + JEWELLER_HEAD;
        a.smooth(ROUND, |a| {
            a.limb(
                JEWELLER_NECK - Vec3::new(0.0, 0.04, 0.0),
                centre + Vec3::new(0.0, -0.05, 0.014),
                0.034,
                0.031,
                7,
                SKIN,
            );
        });
        a.scaled(centre, JEWELLER_HEAD_SCALE, |a| {
            a.transformed(Affine3A::from_translation(centre), |a| {
                head(a, sheet::MERCHANT_HEAD, true, false);
                cap(a);
            });
        });
    });
}

/// The heavy gold chain over his shoulders, sagging to a medallion on his
/// chest, and the loupe on its cord beside it.
fn chain(art: &mut Art) {
    art.transformed(
        Affine3A::from_translation(Vec3::new(0.0, 0.74, -0.016)) * Affine3A::from_rotation_x(-0.75),
        |a| a.hoop(Vec3::ZERO, Vec2::new(0.12, 0.118), 0.0075, 14, 4, GILT),
    );
    let medal = Vec3::new(0.0, 0.634, -0.1);
    art.limb(
        medal,
        medal + Vec3::new(0.0, 0.0, -0.01),
        0.021,
        0.019,
        8,
        GILT,
    );
    art.ball(
        medal + Vec3::new(0.0, 0.0, -0.011),
        Vec3::new(0.008, 0.008, 0.004),
        6,
        3,
        Mat::new(layer::PLAIN, 0.07, 0.26, 0.1),
    );
    let loupe = Vec3::new(-0.05, 0.6, -0.098);
    art.beam(
        Vec3::new(-0.034, 0.79, -0.05),
        loupe + Vec3::Y * 0.014,
        Vec2::splat(0.0018),
        Vec2::splat(0.0018),
        Mat::new(layer::LEATHER, 0.3, 0.24, 0.2),
    );
    art.transformed(
        Affine3A::from_translation(loupe) * Affine3A::from_rotation_x(PI / 2.0),
        |a| a.hoop(Vec3::ZERO, Vec2::splat(0.013), 0.0032, 8, 3, GILT),
    );
    art.limb(
        loupe + Vec3::new(0.0, 0.0, 0.002),
        loupe + Vec3::new(0.0, 0.0, -0.002),
        0.012,
        0.012,
        8,
        Mat::new(layer::PLAIN, 0.3, 0.32, 0.28),
    );
}

/// His arms in their bell sleeves trimmed with fur: the left brought in to
/// his waist, the right raised holding a stone up to the light.
fn jeweller_arms(art: &mut Art) {
    let right = [
        Vec3::new(0.116, 0.735, 0.012),
        Vec3::new(0.138, 0.565, 0.004),
        Vec3::new(0.1, 0.69, -0.13),
    ];
    let left = [
        Vec3::new(-0.116, 0.735, 0.012),
        Vec3::new(-0.134, 0.56, -0.012),
        Vec3::new(-0.035, 0.5, -0.115),
    ];
    for [shoulder, elbow, wrist] in [right, left] {
        art.smooth(ROUND, |a| {
            a.limb(elbow, shoulder, 0.034, 0.039, 7, ROBE);
            a.limb(elbow, elbow.lerp(wrist, 0.84), 0.037, 0.05, 7, ROBE);
            a.tube(
                elbow.lerp(wrist, 0.76),
                elbow.lerp(wrist, 0.86),
                0.054,
                0.055,
                7,
                FUR,
            );
        });
        let dir = (wrist - elbow).normalize();
        hand(art, wrist + dir * 0.018, 0.95);
    }
    // The stone, pinched up in his right hand.
    let dir = (right[2] - right[1]).normalize();
    let at = right[2] + dir * 0.018 + Vec3::new(-0.002, 0.024, -0.012);
    cut_stone(
        art,
        at,
        0.011,
        0.02,
        6,
        Mat::new(layer::PLAIN, 0.5, 0.07, 0.06),
    );
}

/// His tall soft cap about the middle of his head, rolled in fur at the
/// brow and leaning back a little.
fn cap(art: &mut Art) {
    let felt = Mat::new(layer::CLOTH, 0.13, 0.09, 0.08);
    let rings = [
        (Vec3::new(0.0, 0.026, 0.008), 0.053, 0.064),
        (Vec3::new(0.0, 0.06, 0.012), 0.055, 0.065),
        (Vec3::new(0.0, 0.1, 0.02), 0.052, 0.06),
        (Vec3::new(0.0, 0.128, 0.032), 0.04, 0.046),
    ];
    art.smooth(ROUND, |a| {
        hull(a, &rings, ROUND_ARC, 10, 1.0, &[], felt);
        lid(
            a,
            rings[3],
            ROUND_ARC,
            10,
            1.0,
            Vec3::new(0.0, 0.138, 0.036),
            true,
            felt,
        );
    });
    let roll = [
        (Vec3::new(0.0, 0.02, 0.008), 0.056, 0.067),
        (Vec3::new(0.0, 0.034, 0.008), 0.06, 0.071),
        (Vec3::new(0.0, 0.046, 0.009), 0.057, 0.068),
    ];
    art.smooth(ROUND, |a| hull(a, &roll, ROUND_ARC, 10, 1.0, &[], FUR));
}

// ---------------------------------------------------------------------------
// The showcase.

/// The top of the showcase's cloth, where its wares lie.
const SHOWCASE_TOP: f32 = 0.428;

/// The jeweller's counter: a table under a cloth of dark bottle green that
/// falls in folds to a gold fringe in front and at the sides; on it two
/// shallow trays lined with red, rings and cut stones laid out in them, a
/// little brass-bound casket and a balance. About 0.62 by 0.35, waist
/// high.
pub(super) fn showcase(art: &mut Art) {
    let wood = Mat::new(layer::WOOD, 0.5, 0.42, 0.36);
    let cloth = Mat::new(layer::CLOTH, 0.1, 0.17, 0.11);
    let under = Mat::new(layer::CLOTH, 0.05, 0.08, 0.05);
    let fringe = Mat::new(layer::CLOTH, 0.5, 0.38, 0.15);
    let top = SHOWCASE_TOP;
    // The table: its top and four legs, the back two seen under the cloth.
    timber(
        art,
        Vec3::new(-0.29, 0.395, -0.15),
        Vec3::new(0.29, 0.42, 0.15),
        wood,
    );
    for (x, z) in [
        (0.26f32, 0.12f32),
        (-0.26, 0.12),
        (0.26, -0.12),
        (-0.26, -0.12),
    ] {
        timber(
            art,
            Vec3::new(x - 0.02, 0.0, z - 0.02),
            Vec3::new(x + 0.02, 0.395, z + 0.02),
            wood,
        );
    }
    // The cloth over its top, falling in folds in front and at the sides.
    let (hx, front, back) = (0.305, -0.168, 0.158);
    art.block(Vec3::new(-hx, 0.42, front), Vec3::new(hx, top, back), cloth);
    let folds: Vec<Vec3> = (0..=8)
        .map(|k| {
            let x = -hx + 2.0 * hx * k as f32 / 8.0;
            let z = if k % 2 == 1 { front - 0.011 } else { front };
            Vec3::new(x, 0.0, z)
        })
        .collect();
    // Each side walked front to back on the right and back to front on the
    // left, so its outside faces out.
    let side = |s: f32| -> Vec<Vec3> {
        let mut points: Vec<Vec3> = (0..=2)
            .map(|k| {
                let z = front + (back - front) * k as f32 / 2.0;
                let x = if k == 1 { hx + 0.008 } else { hx };
                Vec3::new(s * x, 0.0, z)
            })
            .collect();
        if s < 0.0 {
            points.reverse();
        }
        points
    };
    for (points, out) in [
        (folds, Vec3::NEG_Z),
        (side(1.0), Vec3::X),
        (side(-1.0), Vec3::NEG_X),
    ] {
        let at = |y: f32, push: f32| -> Vec<Vec3> {
            points
                .iter()
                .map(|&p| p + Vec3::Y * y + out * push)
                .collect()
        };
        art.smooth(60.0, |a| a.band(&at(0.075, 0.0), top - 0.075, cloth, under));
        art.band(&at(0.05, 0.002), 0.027, fringe, fringe);
    }
    // Two shallow trays lined with red, a few rings and stones in each.
    let velvet = Mat::new(layer::CLOTH, 0.26, 0.07, 0.08);
    tray(
        art,
        Vec3::new(-0.23, top, -0.125),
        Vec3::new(-0.04, top, 0.0),
        wood,
        velvet,
    );
    tray(
        art,
        Vec3::new(0.0, top, -0.14),
        Vec3::new(0.18, top, -0.03),
        wood,
        velvet,
    );
    let floor = top + 0.006;
    for (x, z) in [(-0.19f32, -0.09f32), (-0.15, -0.035), (-0.08, -0.085)] {
        art.hoop(
            Vec3::new(x, floor + 0.0028, z),
            Vec2::splat(0.011),
            0.0028,
            6,
            3,
            GILT,
        );
    }
    let stones = [
        (-0.11, -0.035, Mat::new(layer::PLAIN, 0.5, 0.07, 0.06)),
        (-0.06, -0.035, Mat::new(layer::PLAIN, 0.07, 0.11, 0.42)),
        (0.035, -0.105, Mat::new(layer::PLAIN, 0.5, 0.07, 0.06)),
        (0.075, -0.06, Mat::new(layer::PLAIN, 0.07, 0.3, 0.12)),
        (0.115, -0.105, Mat::new(layer::PLAIN, 0.3, 0.1, 0.36)),
        (0.15, -0.06, Mat::new(layer::PLAIN, 0.55, 0.32, 0.06)),
    ];
    for (x, z, m) in stones {
        cut_stone(art, Vec3::new(x, floor, z), 0.009, 0.012, 5, m);
    }
    // A little brass-bound casket at the back.
    let (lo, hi) = (
        Vec3::new(-0.24, top, 0.04),
        Vec3::new(-0.12, top + 0.055, 0.12),
    );
    timber(art, lo, hi, wood);
    art.with_grain(Vec3::X, |a| {
        a.taper(
            Affine3A::from_translation(Vec3::new((lo.x + hi.x) / 2.0, 0.0, (lo.z + hi.z) / 2.0)),
            hi.y,
            Vec2::new(0.06, 0.04),
            hi.y + 0.02,
            Vec2::new(0.052, 0.024),
            wood,
        );
    });
    for x in [-0.21, -0.15] {
        art.block(
            Vec3::new(x - 0.006, top, lo.z - 0.003),
            Vec3::new(x + 0.006, hi.y + 0.003, hi.z + 0.003),
            GILT,
        );
    }
    balance(art, Vec3::new(0.19, top, 0.08));
}

/// A shallow tray from `lo` to `hi` (corners on its floor): a wooden rim
/// round a lining of `lining`.
fn tray(art: &mut Art, lo: Vec3, hi: Vec3, wood: Mat, lining: Mat) {
    let (rim, h, t) = (0.008, 0.016, 0.006);
    art.block(lo, Vec3::new(hi.x, lo.y + t, hi.z), lining);
    for (a, b) in [
        (lo, Vec3::new(hi.x, lo.y + h, lo.z + rim)),
        (
            Vec3::new(lo.x, lo.y, hi.z - rim),
            Vec3::new(hi.x, lo.y + h, hi.z),
        ),
        (
            Vec3::new(lo.x, lo.y, lo.z + rim),
            Vec3::new(lo.x + rim, lo.y + h, hi.z - rim),
        ),
        (
            Vec3::new(hi.x - rim, lo.y, lo.z + rim),
            Vec3::new(hi.x, lo.y + h, hi.z - rim),
        ),
    ] {
        art.block(a, b, wood);
    }
}

/// A brass balance standing on `foot`: a turned base, a post, a beam
/// across and a pan hung from each end.
fn balance(art: &mut Art, foot: Vec3) {
    let at = |p: Vec3| Affine3A::from_translation(foot + p);
    art.lathe(
        at(Vec3::ZERO),
        &[(0.0, 0.03), (0.01, 0.026), (0.016, 0.01)],
        6,
        0.0,
        GILT,
    );
    art.limb(
        foot + Vec3::Y * 0.014,
        foot + Vec3::Y * 0.165,
        0.0055,
        0.0045,
        4,
        GILT,
    );
    let beam = foot + Vec3::Y * 0.158;
    art.beam(
        beam - Vec3::X * 0.06,
        beam + Vec3::X * 0.06,
        Vec2::splat(0.004),
        Vec2::splat(0.004),
        GILT,
    );
    for s in [-1.0f32, 1.0] {
        let end = beam + Vec3::X * (s * 0.055);
        art.beam(
            end,
            end - Vec3::Y * 0.1,
            Vec2::splat(0.0012),
            Vec2::splat(0.0012),
            Mat::new(layer::PLAIN, 0.3, 0.26, 0.2),
        );
        art.lathe(
            at(Vec3::new(s * 0.055, 0.05, 0.0)),
            &[(0.0, 0.008), (0.01, 0.026)],
            6,
            0.0,
            GILT,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds(m: Model) -> (Vec3, Vec3) {
        super::super::bounds(m)
    }

    /// How far from the upright axis any vertex at or below `below` reaches.
    fn reach(m: Model, below: f32) -> f32 {
        build(m)
            .vertices
            .iter()
            .filter(|v| v.position[1] <= below)
            .map(|v| v.position[0].hypot(v.position[2]))
            .fold(0.0, f32::max)
    }

    #[test]
    fn the_coffer_and_the_reliquary_stand_in_their_circles() {
        for (m, r, low, high) in [
            (Model::Coffer, 0.19, 0.24, 0.28),
            (Model::Reliquary, 0.16, 0.45, 0.55),
        ] {
            let (lo, hi) = bounds(m);
            assert!(lo.y.abs() < 1e-4, "{} stands at {}", m.name(), lo.y);
            assert!(hi.y > low && hi.y < high, "{} is {} tall", m.name(), hi.y);
            assert!(reach(m, 2.0) <= r, "{} reaches {}", m.name(), reach(m, 2.0));
            let centre = (lo + hi) / 2.0;
            assert!(
                Vec2::new(centre.x, centre.z).length() < 0.02,
                "{}",
                m.name()
            );
        }
    }

    #[test]
    fn the_altar_stands_by_its_wall_with_a_bowl_for_the_coals_in_its_top() {
        let (lo, hi) = bounds(Model::Altar);
        assert!(lo.y.abs() < 1e-4, "it stands at {}", lo.y);
        // Waist high, as long as it is solid, and out of the wall behind it.
        assert!(hi.y > 0.5 && hi.y < 0.62, "{} tall", hi.y);
        let radius = crate::combat::ALTAR_RADIUS;
        assert!((hi.x - radius).abs() < 0.01 && (lo.x + radius).abs() < 0.01);
        assert!(hi.z < 0.2 && lo.z > -radius, "{lo} {hi}");
        // The fire is in the bowl and not under its floor or over its rim.
        assert!(ALTAR_FIRE.y < hi.y && ALTAR_FIRE.y > SLAB_TOP);
        // Stained, for all its stone is cut from one pale picture.
        let mesh = build(Model::Altar);
        let bloody =
            |v: &&engine::Vertex| v.tint[0] > 3.0 * v.tint[1] && v.layer == layer::CRYPT_WALL;
        assert!(mesh.vertices.iter().filter(bloody).count() > 20);
    }

    #[test]
    fn the_coffer_is_smaller_darker_and_more_iron_than_the_chest_and_crate() {
        let (clo, chi) = bounds(Model::Coffer);
        for other in [Model::Chest, Model::Crate] {
            let (lo, hi) = bounds(other);
            assert!(chi.x - clo.x < hi.x - lo.x, "{}", other.name());
            assert!((chi.x - clo.x) * (chi.z - clo.z) < 0.7 * (hi.x - lo.x) * (hi.z - lo.z));
        }
        // Iron makes up a good part of what is seen of it.
        let mesh = build(Model::Coffer);
        let on = |l: u32| mesh.vertices.iter().filter(|v| v.layer == l).count();
        assert!(on(layer::IRON) > 2 * on(layer::WOOD));
        // Its wood is darker than the chest's.
        let wood = mesh
            .vertices
            .iter()
            .filter(|v| v.layer == layer::WOOD)
            .map(|v| Vec3::from(v.tint).length())
            .fold(0.0, f32::max);
        assert!(wood > 0.0 && wood < 0.6 * CHEST_WOOD.tint.length());
    }

    #[test]
    fn the_reliquary_is_gilt_on_a_stone_plinth() {
        let mesh = build(Model::Reliquary);
        // Stone below, gilt above, a cross on top.
        for v in &mesh.vertices {
            if v.position[1] < PLINTH_TOP - 1e-4 {
                assert!(layer::WALLS.contains(&v.layer), "{:?}", v.position);
            }
        }
        let gilt = mesh
            .vertices
            .iter()
            .filter(|v| v.layer == layer::STEEL && v.position[1] > PLINTH_TOP)
            .count();
        assert!(gilt > mesh.vertices.len() / 2);
        let (_, hi) = bounds(Model::Reliquary);
        let top: Vec<Vec3> = mesh
            .vertices
            .iter()
            .map(|v| Vec3::from(v.position))
            .filter(|p| p.y > hi.y - 0.04)
            .collect();
        assert!(top.iter().all(|p| p.x.abs() < 0.03 && p.z.abs() < 0.01));
        // Warm and brighter than any other metal: its tint runs red over
        // blue, and higher than the coffer's iron.
        assert!(GILT.tint.x > GILT.tint.z * 2.0);
    }

    #[test]
    fn the_jeweller_is_slight_upright_and_unlike_the_others() {
        let m = Model::Jeweller;
        let (lo, hi) = bounds(m);
        assert!(lo.y.abs() < 0.002, "stands at {}", lo.y);
        assert!(hi.y > 0.85 && hi.y < 1.05, "{} tall", hi.y);
        assert!(reach(m, 2.0) <= crate::town::NPC_RADIUS);
        let j = townsfolk(m).unwrap();
        assert!(j.eyes.y > 0.75 && j.eyes.y < 0.95 && j.neck.y < j.eyes.y);
        // Slighter than either of the others across the shoulders, and
        // upright: his eyes over his feet, nothing humped behind him.
        for other in [Model::Merchant, Model::Trainer] {
            let (olo, ohi) = bounds(other);
            assert!(hi.x - lo.x < ohi.x - olo.x, "{}", other.name());
        }
        let (_, mhi) = bounds(Model::Merchant);
        assert!(hi.z < mhi.z - 0.05);
        assert!(j.eyes.z > townsfolk(Model::Merchant).unwrap().eyes.z + 0.04);
        // Cut in two, his head turning on his neck, as the others are.
        let [body, head] = build_townsfolk(m).unwrap();
        let whole = build(m);
        assert_eq!(body.indices.len() + head.indices.len(), whole.indices.len());
        assert!(!head.indices.is_empty() && !body.indices.is_empty());
        let (hlo, hhi) = head.vertices.iter().fold(
            (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
            |(lo, hi), v| (lo.min(v.position.into()), hi.max(v.position.into())),
        );
        assert!(hlo.y > j.neck.y - 0.07 && hhi.y > j.eyes.y + 0.05);
        assert!(hlo.z < j.neck.z - 0.07);
        assert!(j.eyes.cmpge(hlo).all() && j.eyes.cmple(hhi).all());
        let body_top = body
            .vertices
            .iter()
            .map(|v| v.position[1])
            .fold(f32::MIN, f32::max);
        assert!(body_top < hhi.y);
    }

    #[test]
    fn the_showcase_is_a_small_counter_facing_minus_z() {
        let (lo, hi) = bounds(Model::Showcase);
        assert!(lo.y.abs() < 0.002);
        assert!(reach(Model::Showcase, 2.0) <= 0.4);
        // Waist high, with its wares standing a little above it.
        assert!(hi.y > SHOWCASE_TOP + 0.1 && hi.y < 0.75, "{}", hi.y);
        // Its cloth hangs down its front, not its back.
        let mesh = build(Model::Showcase);
        let low_cloth = |front: bool| {
            mesh.vertices
                .iter()
                .filter(|v| v.layer == layer::CLOTH && v.position[1] < 0.2)
                .filter(|v| (v.position[2] < 0.0) == front && v.position[0].abs() < 0.2)
                .count()
        };
        assert!(low_cloth(true) > 0 && low_cloth(false) == 0);
    }
}
