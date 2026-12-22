//! The townsfolk: the merchant and the trainer, the first living people in
//! the game.
//!
//! Each is a rigid body with a separate head that turns on the neck (see
//! [`build_townsfolk`]). They are built of the same kit as the creatures,
//! rounded off, and dressed from the town sheet ([`crate::textures::town`]),
//! which paints their faces and clothes; boots, belts, straps and gear
//! wear the shared finishes. Warm skin and warm cloth, so that by a
//! brazier's light across a yard they read as people and not as the dead;
//! and two silhouettes nobody could mix up: a stooped pedlar under a hood
//! and a great pack, and a broad old soldier standing square with his arms
//! folded.

use super::brute::{hull, lid};
use super::smuggler::{SMUGGLER_HEAD, SMUGGLER_NECK, smuggler};
use super::*;
use crate::textures::town as sheet;

/// The town sheet, untinted: its patches carry their own colour.
const PAINTED: Mat = Mat::new(layer::TOWN, 1.0, 1.0, 1.0);
const L: u32 = layer::TOWN;
/// Weathered skin on hands and necks, warm.
pub(super) const SKIN: Mat = Mat::new(layer::FLESH, 0.72, 0.42, 0.27);
const BOOT: Mat = Mat::new(layer::LEATHER, 0.72, 0.64, 0.56);
const BELT: Mat = Mat::new(layer::LEATHER, 0.62, 0.52, 0.42);
/// The dark inside of a hood or a mantle.
const LINING: Mat = Mat::new(layer::CLOTH, 0.14, 0.1, 0.07);
/// Where faces meet at less than this, cloth and skin are rounded off.
const ROUND: f32 = 70.0;
/// All the way round, from the back to the back.
const ROUND_ARC: (f32, f32) = (-PI, PI);

/// Where one of the townsfolk's head turns, and where they look from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Townsfolk {
    /// The point the head turns about, at the top of the neck.
    pub neck: Vec3,
    /// Between the eyes.
    pub eyes: Vec3,
}

/// The townsfolk models, in the order [`crate::town::Role::ALL`] lists the
/// roles.
pub const TOWNSFOLK: [Model; 4] = [
    Model::Merchant,
    Model::Trainer,
    Model::Jeweller,
    Model::Smuggler,
];

/// Where `model`'s head turns and its eyes are, if it is one of the
/// townsfolk.
pub fn townsfolk(model: Model) -> Option<Townsfolk> {
    match model {
        Model::Merchant => {
            let neck = merchant_neck();
            Some(Townsfolk {
                neck,
                eyes: neck + MERCHANT_HEAD + Vec3::new(0.0, 0.0, -0.06),
            })
        }
        Model::Trainer => Some(Townsfolk {
            neck: TRAINER_NECK,
            eyes: TRAINER_NECK + TRAINER_HEAD + Vec3::new(0.0, 0.0, -0.06),
        }),
        Model::Jeweller => Some(Townsfolk {
            neck: JEWELLER_NECK,
            eyes: JEWELLER_NECK + JEWELLER_HEAD + Vec3::new(0.0, 0.0, -0.06),
        }),
        Model::Smuggler => Some(Townsfolk {
            neck: SMUGGLER_NECK,
            eyes: SMUGGLER_NECK + SMUGGLER_HEAD + Vec3::new(0.0, 0.0, -0.06),
        }),
        _ => None,
    }
}

/// One of the townsfolk cut in two, body then head, each still where
/// [`build`] puts it; the head turns about [`Townsfolk::neck`]. `None` for
/// anything else.
pub fn build_townsfolk(model: Model) -> Option<[MeshData; 2]> {
    townsfolk(model)?;
    let mut art = Art::new(DENSITY);
    match model {
        Model::Merchant => merchant(&mut art),
        Model::Jeweller => jeweller(&mut art),
        Model::Smuggler => smuggler(&mut art),
        _ => trainer(&mut art),
    }
    let [body, head, ..] = art.split();
    Some([body, head])
}

// ---------------------------------------------------------------------------
// Shared pieces.

/// A body of cloth or leather all the way round through `rings` (bottom
/// to top), wearing `rect` of the town sheet wrapped once round, its
/// middle in front. `hem` lifts the bottom ring point by point.
fn dressed(art: &mut Art, rect: Rect, rings: &[(Vec3, f32, f32)], segments: usize, hem: &[f32]) {
    let (lo, hi) = (rings[0].0, rings[rings.len() - 1].0);
    let z = (lo.z + hi.z) / 2.0;
    art.smooth(ROUND, |a| {
        a.wrapped(
            L,
            rect,
            Vec3::new(0.0, lo.y, z),
            Vec3::new(0.0, hi.y, z),
            Vec3::NEG_Z,
            TAU,
            |a| hull(a, rings, ROUND_ARC, segments, 1.0, hem, PAINTED),
        );
    });
}

/// A round limb from `a` to `b` wearing `rect` of the town sheet wrapped
/// round it, its top at `b`.
fn sleeve(art: &mut Art, rect: Rect, a: Vec3, b: Vec3, ra: f32, rb: f32, sides: usize) {
    art.smooth(ROUND, |art| {
        art.wrapped(L, rect, a, b, Vec3::NEG_Z, TAU, |art| {
            art.limb(a, b, ra, rb, sides, PAINTED);
        });
    });
}

/// A boot on the foot under `x`, its shaft up to `top`, its toe forward.
fn boot(art: &mut Art, x: f32, top: f32, wide: f32) {
    art.smooth(60.0, |a| {
        a.limb(
            Vec3::new(x, 0.03, 0.012),
            Vec3::new(x, top, 0.0),
            0.036 * wide,
            0.039 * wide,
            7,
            BOOT,
        );
        a.beam(
            Vec3::new(x, 0.026, 0.04),
            Vec3::new(x * 1.06, 0.022, -0.1),
            Vec2::new(0.034 * wide, 0.026),
            Vec2::new(0.029 * wide, 0.019),
            BOOT,
        );
    });
    // A heavier sole, square at the toe.
    art.block(
        Vec3::new(x - 0.035 * wide, 0.0, -0.105),
        Vec3::new(x + 0.035 * wide, 0.012, 0.05),
        Mat::new(layer::LEATHER, 0.4, 0.34, 0.3),
    );
}

/// A hand at `at`, its palm towards `dir`'s side, a little loose.
pub(super) fn hand(art: &mut Art, at: Vec3, size: f32) {
    art.smooth(ROUND, |a| {
        a.ball(at, Vec3::new(0.02, 0.022, 0.026) * size, 7, 4, SKIN);
    });
}

/// A head about its own middle, the eyes at y = 0, facing -Z: an egg
/// flattened a little in front, with a nose, wearing `face` of the town
/// sheet wrapped round it; `ears` and `beard` if they show.
pub(super) fn head(art: &mut Art, face: Rect, ears: bool, beard: bool) {
    let rings: [(Vec3, f32, f32); 9] = [
        (Vec3::new(0.0, -0.07, -0.014), 0.013, 0.012),
        (Vec3::new(0.0, -0.062, -0.004), 0.031, 0.04),
        (Vec3::new(0.0, -0.045, 0.002), 0.042, 0.054),
        (Vec3::new(0.0, -0.02, 0.005), 0.047, 0.059),
        (Vec3::new(0.0, 0.005, 0.006), 0.049, 0.061),
        (Vec3::new(0.0, 0.03, 0.007), 0.048, 0.06),
        (Vec3::new(0.0, 0.052, 0.008), 0.042, 0.054),
        (Vec3::new(0.0, 0.066, 0.009), 0.029, 0.039),
        (Vec3::new(0.0, 0.0735, 0.01), 0.011, 0.014),
    ];
    let wrap = |art: &mut Art, f: &dyn Fn(&mut Art)| {
        art.wrapped(
            L,
            face,
            Vec3::new(0.0, sheet::HEAD_CHIN, sheet::HEAD_AXIS_Z),
            Vec3::new(0.0, sheet::HEAD_CROWN, sheet::HEAD_AXIS_Z),
            Vec3::NEG_Z,
            sheet::HEAD_SPREAD,
            f,
        );
    };
    art.smooth(ROUND, |a| {
        wrap(a, &|a| {
            hull(a, &rings, ROUND_ARC, 12, 0.9, &[], PAINTED);
            lid(
                a,
                rings[0],
                ROUND_ARC,
                12,
                0.9,
                Vec3::new(0.0, -0.0705, -0.01),
                false,
                PAINTED,
            );
            lid(
                a,
                rings[8],
                ROUND_ARC,
                12,
                0.9,
                Vec3::new(0.0, 0.0745, 0.01),
                true,
                PAINTED,
            );
        });
    });
    // The nose: a blunt wedge out of the face, its bridge from the brow,
    // rounded off so the light rolls over it.
    art.smooth(100.0, |a| {
        wrap(a, &|a| {
            a.taper(
                along(
                    Vec3::new(0.0, -0.004, -0.048),
                    Vec3::new(0.0, -0.023, -0.066),
                    1.0,
                    1.0,
                ),
                0.0,
                Vec2::new(0.0065, 0.008),
                1.0,
                Vec2::new(0.0055, 0.0035),
                PAINTED,
            );
        });
    });
    if ears {
        art.mirrored(|a| {
            a.smooth(ROUND, |a| {
                wrap(a, &|a| {
                    a.ball(
                        Vec3::new(0.047, -0.004, 0.012),
                        Vec3::new(0.008, 0.016, 0.011),
                        6,
                        3,
                        PAINTED,
                    );
                });
            });
        });
    }
    if beard {
        // A full beard standing off the jaw and down past the chin, open
        // behind where it meets the face.
        let rings = [
            (Vec3::new(0.0, -0.092, -0.038), 0.014, 0.012),
            (Vec3::new(0.0, -0.077, -0.006), 0.036, 0.05),
            (Vec3::new(0.0, -0.056, 0.002), 0.051, 0.061),
            (Vec3::new(0.0, -0.032, 0.005), 0.052, 0.064),
        ];
        let arc = (-1.75, 1.75);
        art.smooth(ROUND, |a| {
            wrap(a, &|a| {
                hull(a, &rings, arc, 8, 0.95, &[], PAINTED);
                lid(
                    a,
                    rings[0],
                    arc,
                    8,
                    0.95,
                    Vec3::new(0.0, -0.095, -0.03),
                    false,
                    PAINTED,
                );
            });
        });
    }
}

// ---------------------------------------------------------------------------
// The merchant.

/// Where the merchant's body bends over, and how far: a pedlar stooped
/// under his pack.
const MERCHANT_WAIST: Vec3 = Vec3::new(0.0, 0.46, 0.0);
const STOOP: f32 = 0.32;
/// The middle of his head from the top of his neck: raised and thrust
/// forward to look up out of his stoop.
const MERCHANT_HEAD: Vec3 = Vec3::new(0.0, 0.07, -0.022);

/// Turns what the merchant's upper body is built as (upright) to how he
/// stands, bent forward over his waist.
fn stoop() -> Affine3A {
    Affine3A::from_translation(MERCHANT_WAIST)
        * Affine3A::from_rotation_x(-STOOP)
        * Affine3A::from_translation(-MERCHANT_WAIST)
}

/// The top of the merchant's neck, as he stands.
fn merchant_neck() -> Vec3 {
    stoop().transform_point3(Vec3::new(0.0, 0.735, 0.02))
}

/// A stooped old pedlar: a mustard hood and mantle over a russet coat to
/// the shins, a great pack on his back with a bedroll and a pot hung off
/// it, pouches and a lantern at his belt, his hands clasped in front of
/// him.
pub(super) fn merchant(art: &mut Art) {
    // Legs and boots, under the coat's skirts.
    let trousers = Mat::new(layer::CLOTH, 0.2, 0.16, 0.11);
    art.mirrored(|a| {
        a.smooth(ROUND, |a| {
            a.limb(
                Vec3::new(0.055, 0.44, 0.0),
                Vec3::new(0.064, 0.1, 0.005),
                0.04,
                0.031,
                6,
                trousers,
            );
        });
        boot(a, 0.064, 0.14, 1.0);
    });
    // The coat's skirts, split up the front, ragged at the hem.
    let skirts = [
        (Vec3::new(0.0, 0.17, 0.008), 0.152, 0.136),
        (Vec3::new(0.0, 0.3, 0.004), 0.138, 0.12),
        (Vec3::new(0.0, 0.42, 0.0), 0.124, 0.104),
        (Vec3::new(0.0, 0.48, 0.0), 0.12, 0.1),
    ];
    let hem = [0.0, 0.012, 0.004, 0.018, 0.0, 0.01, 0.016, 0.003];
    dressed(art, sheet::COAT_LOWER, &skirts, 12, &hem);
    lantern(art, Vec3::new(0.158, 0.43, -0.025));
    art.transformed(stoop(), merchant_upper);
    art.part(part::HEAD, |a| {
        let neck = merchant_neck();
        let centre = neck + MERCHANT_HEAD;
        a.smooth(ROUND, |a| {
            a.limb(
                neck - Vec3::new(0.0, 0.04, -0.01),
                centre + Vec3::new(0.0, -0.045, 0.012),
                0.032,
                0.03,
                6,
                SKIN,
            );
        });
        a.transformed(Affine3A::from_translation(centre), |a| {
            head(a, sheet::MERCHANT_HEAD, false, false);
            hood(a);
        });
    });
}

/// The merchant's body above the waist, built upright: coat, belt,
/// mantle, pack and arms.
fn merchant_upper(art: &mut Art) {
    let coat = [
        (Vec3::new(0.0, 0.44, 0.005), 0.122, 0.1),
        (Vec3::new(0.0, 0.54, 0.008), 0.128, 0.098),
        (Vec3::new(0.0, 0.62, 0.012), 0.138, 0.1),
        (Vec3::new(0.0, 0.68, 0.016), 0.135, 0.096),
        (Vec3::new(0.0, 0.72, 0.02), 0.09, 0.07),
        (Vec3::new(0.0, 0.745, 0.02), 0.045, 0.045),
    ];
    dressed(art, sheet::COAT_UPPER, &coat, 12, &[]);
    // A broad belt, its pouches before him.
    let belt = [
        (Vec3::new(0.0, 0.435, 0.004), 0.129, 0.107),
        (Vec3::new(0.0, 0.475, 0.004), 0.127, 0.105),
    ];
    art.smooth(ROUND, |a| hull(a, &belt, ROUND_ARC, 12, 1.0, &[], BELT));
    art.mirrored(|a| {
        let at = Vec3::new(0.08, 0.425, -0.102);
        a.smooth(45.0, |a| {
            a.beam(
                at + Vec3::new(0.0, -0.035, 0.0),
                at + Vec3::new(0.0, 0.03, 0.004),
                Vec2::new(0.028, 0.016),
                Vec2::new(0.024, 0.012),
                BELT,
            );
        });
    });
    // The mantle over his shoulders, its edge ragged and its inside dark.
    let mantle = [
        (Vec3::new(0.0, 0.58, 0.014), 0.166, 0.126),
        (Vec3::new(0.0, 0.65, 0.016), 0.16, 0.12),
        (Vec3::new(0.0, 0.71, 0.02), 0.132, 0.106),
        (Vec3::new(0.0, 0.748, 0.02), 0.07, 0.064),
    ];
    // Open down the front, so the coat shows between its edges.
    let hem = [0.0, 0.015, 0.006, 0.02, 0.004, 0.012];
    let open = 0.62;
    art.smooth(ROUND, |a| {
        a.wrapped(
            L,
            sheet::HOOD,
            Vec3::new(0.0, 0.57, 0.016),
            Vec3::new(0.0, 0.748, 0.016),
            Vec3::NEG_Z,
            TAU,
            |a| hull(a, &mantle, (open, TAU - open), 10, 1.0, &hem, PAINTED),
        );
    });
    let inside: Vec<(Vec3, f32, f32)> = mantle
        .iter()
        .map(|&(c, rx, rz)| (c, rx - 0.005, rz - 0.005))
        .collect();
    let hem_back: Vec<f32> = hem.iter().rev().copied().collect();
    art.smooth(ROUND, |a| {
        hull(a, &inside, (TAU - open, open), 10, 1.0, &hem_back, LINING)
    });
    pack(art);
    for side in [1.0f32, -1.0] {
        merchant_arm(art, side);
    }
}

/// The pack on his back: a leather bag over a frame, its flap buckled
/// down, a bedroll strapped on top, a pot hung off its side, and the
/// straps over his shoulders.
fn pack(art: &mut Art) {
    let bag = Mat::new(layer::LEATHER, 0.82, 0.7, 0.56);
    let flap = Mat::new(layer::LEATHER, 0.6, 0.5, 0.4);
    let frame = Mat::new(layer::WOOD, 0.8, 0.74, 0.66);
    art.smooth(40.0, |a| {
        a.taper(
            Affine3A::from_translation(Vec3::new(0.0, 0.0, 0.165)),
            0.47,
            Vec2::new(0.112, 0.052),
            0.7,
            Vec2::new(0.118, 0.058),
            bag,
        );
    });
    art.block(
        Vec3::new(-0.122, 0.66, 0.104),
        Vec3::new(0.122, 0.715, 0.226),
        flap,
    );
    // The frame's two poles up its back, standing above it.
    art.mirrored(|a| {
        a.with_grain(Vec3::Y, |a| {
            a.beam(
                Vec3::new(0.1, 0.42, 0.228),
                Vec3::new(0.1, 0.76, 0.228),
                Vec2::splat(0.012),
                Vec2::splat(0.011),
                frame,
            );
        });
    });
    // The bedroll across the top, with two straps round it.
    let blanket = Mat::new(layer::CLOTH, 0.24, 0.23, 0.16);
    art.smooth(ROUND, |a| {
        a.limb(
            Vec3::new(-0.135, 0.745, 0.19),
            Vec3::new(0.135, 0.745, 0.19),
            0.046,
            0.046,
            8,
            blanket,
        );
    });
    art.mirrored(|a| {
        a.tube(
            Vec3::new(0.065, 0.745, 0.19),
            Vec3::new(0.08, 0.745, 0.19),
            0.05,
            0.05,
            8,
            flap,
        );
    });
    // A blackened pot hung off the side.
    let iron = Mat::new(layer::IRON, 0.75, 0.7, 0.66);
    art.smooth(55.0, |a| {
        a.lathe(
            Affine3A::from_translation(Vec3::new(0.15, 0.0, 0.19)),
            &[
                (0.5, 0.0),
                (0.505, 0.026),
                (0.53, 0.036),
                (0.565, 0.034),
                (0.575, 0.03),
            ],
            8,
            PI / 8.0,
            iron,
        );
    });
    // Straps from the pack over the shoulders and down the chest.
    art.mirrored(|a| {
        let path = [
            Vec3::new(0.075, 0.69, 0.11),
            Vec3::new(0.088, 0.758, 0.03),
            Vec3::new(0.097, 0.72, -0.09),
            Vec3::new(0.1, 0.58, -0.138),
        ];
        for w in path.windows(2) {
            a.beam(
                w[0],
                w[1],
                Vec2::new(0.013, 0.005),
                Vec2::new(0.013, 0.005),
                flap,
            );
        }
    });
}

/// One of the merchant's arms on `side` (+1 his right): hanging from the
/// shoulder, the forearm brought in so the hands clasp before his belly.
fn merchant_arm(art: &mut Art, side: f32) {
    let s = Vec3::new(side, 1.0, 1.0);
    let shoulder = Vec3::new(0.138, 0.68, 0.015) * s;
    let elbow = Vec3::new(0.152, 0.535, -0.02) * s;
    let wrist = Vec3::new(0.05, 0.49, -0.142) * s;
    sleeve(art, sheet::SLEEVE, elbow, shoulder, 0.035, 0.04, 7);
    sleeve(art, sheet::SLEEVE, wrist, elbow, 0.041, 0.034, 7);
    let dir = (wrist - elbow).normalize();
    hand(art, wrist + dir * 0.022 + Vec3::new(0.0, -0.004, 0.0), 1.0);
}

/// The merchant's hood about the middle of his head: up over the crown,
/// open round the face, falling to his shoulders; a little peak behind;
/// dark inside.
fn hood(art: &mut Art) {
    let rings = [
        (Vec3::new(0.0, -0.105, 0.03), 0.092, 0.088),
        (Vec3::new(0.0, -0.06, 0.016), 0.069, 0.075),
        (Vec3::new(0.0, -0.02, 0.01), 0.063, 0.073),
        (Vec3::new(0.0, 0.02, 0.01), 0.063, 0.073),
        (Vec3::new(0.0, 0.056, 0.014), 0.057, 0.069),
        (Vec3::new(0.0, 0.082, 0.02), 0.042, 0.058),
        (Vec3::new(0.0, 0.096, 0.03), 0.02, 0.035),
    ];
    let apex = Vec3::new(0.0, 0.107, 0.046);
    let open = 0.85;
    let arc = (open, TAU - open);
    art.smooth(ROUND, |a| {
        a.wrapped(
            L,
            sheet::HOOD,
            Vec3::new(0.0, -0.105, 0.02),
            Vec3::new(0.0, 0.1, 0.02),
            Vec3::NEG_Z,
            TAU,
            |a| {
                hull(a, &rings, arc, 9, 1.0, &[], PAINTED);
                lid(a, rings[6], arc, 9, 1.0, apex, true, PAINTED);
            },
        );
    });
    let inside: Vec<(Vec3, f32, f32)> = rings
        .iter()
        .map(|&(c, rx, rz)| (c, rx - 0.005, rz - 0.005))
        .collect();
    art.smooth(ROUND, |a| {
        hull(a, &inside, (arc.1, arc.0), 9, 1.0, &[], LINING);
        lid(
            a,
            inside[6],
            (arc.1, arc.0),
            9,
            1.0,
            apex - Vec3::new(0.0, 0.006, 0.0),
            false,
            LINING,
        );
    });
    // The hood's front edge: a strip of the hood joining outside to
    // inside, so it has a thickness round the face.
    let point =
        |c: Vec3, rx: f32, rz: f32, ang: f32| c + Vec3::new(rx * ang.sin(), 0.0, -rz * ang.cos());
    for (ang, flip) in [(arc.0, false), (arc.1, true)] {
        for w in rings.windows(2) {
            let (o0, o1) = (
                point(w[0].0, w[0].1, w[0].2, ang),
                point(w[1].0, w[1].1, w[1].2, ang),
            );
            let (i0, i1) = (
                point(w[0].0, w[0].1 - 0.005, w[0].2 - 0.005, ang),
                point(w[1].0, w[1].1 - 0.005, w[1].2 - 0.005, ang),
            );
            let q = if flip {
                [o0, i0, i1, o1]
            } else {
                [i0, o0, o1, i1]
            };
            art.quad(q, Mat::new(layer::CLOTH, 0.5, 0.36, 0.14));
        }
    }
}

/// A small iron lantern hung at the belt, its horn panes dull and unlit:
/// a ring to hang it by, a peaked cap, the panes and a base.
fn lantern(art: &mut Art, top: Vec3) {
    let iron = Mat::new(layer::IRON, 0.8, 0.74, 0.68);
    let horn = Mat::new(layer::PLAIN, 0.3, 0.2, 0.09);
    let at = |y: f32| Affine3A::from_translation(top + Vec3::Y * y);
    art.lathe(at(-0.1), &[(0.0, 0.027), (0.012, 0.027)], 6, PI / 6.0, iron);
    art.lathe(
        at(-0.1),
        &[(0.012, 0.022), (0.06, 0.022)],
        6,
        PI / 6.0,
        horn,
    );
    art.lathe(
        at(-0.1),
        &[(0.06, 0.029), (0.075, 0.022), (0.09, 0.0)],
        6,
        PI / 6.0,
        iron,
    );
    // Four bars down the panes.
    for k in 0..3 {
        let a = TAU * k as f32 / 3.0;
        let off = Vec3::new(0.024 * a.sin(), 0.0, -0.024 * a.cos());
        art.beam(
            top + off + Vec3::Y * -0.088,
            top + off + Vec3::Y * -0.04,
            Vec2::splat(0.003),
            Vec2::splat(0.003),
            iron,
        );
    }
    art.beam(
        top + Vec3::Y * -0.012,
        top,
        Vec2::splat(0.004),
        Vec2::splat(0.004),
        iron,
    );
}

// ---------------------------------------------------------------------------
// The trainer.

const TRAINER_NECK: Vec3 = Vec3::new(0.0, 0.858, 0.004);
/// The middle of his head from the top of his neck.
const TRAINER_HEAD: Vec3 = Vec3::new(0.0, 0.068, -0.016);
/// His head, a little bigger than the merchant's: a big old man.
const TRAINER_HEAD_SCALE: f32 = 1.06;

/// An old weapon-master standing square, broad in the chest, his arms
/// folded: bald and grey-bearded, a scar through his brow, a leather
/// jerkin laced over a quilted coat, mail at the shoulders and to mid
/// thigh, a sword at his left hip, heavy boots.
pub(super) fn trainer(art: &mut Art) {
    let trousers = Mat::new(layer::CLOTH, 0.17, 0.15, 0.1);
    art.mirrored(|a| {
        a.smooth(ROUND, |a| {
            a.sweep(
                &[
                    (Vec3::new(0.078, 0.47, 0.0), 0.056, 0.058),
                    (Vec3::new(0.086, 0.27, -0.01), 0.046, 0.048),
                    (Vec3::new(0.092, 0.12, 0.0), 0.04, 0.042),
                ],
                7,
                PI / 7.0,
                Vec3::NEG_Z,
                false,
                trousers,
            );
        });
        boot(a, 0.092, 0.22, 1.18);
    });
    // Mail to mid thigh, under the jerkin.
    let mail = [
        (Vec3::new(0.0, 0.33, 0.008), 0.172, 0.142),
        (Vec3::new(0.0, 0.44, 0.006), 0.162, 0.132),
        (Vec3::new(0.0, 0.52, 0.006), 0.157, 0.126),
    ];
    dressed(
        art,
        sheet::MAIL,
        &mail,
        12,
        &[0.0, 0.008, 0.0, 0.012, 0.004],
    );
    // The jerkin: broad in the chest, the shoulders square, laced up the
    // front, its skirt over the mail.
    let jerkin = [
        (Vec3::new(0.0, 0.43, 0.008), 0.178, 0.148),
        (Vec3::new(0.0, 0.53, 0.008), 0.165, 0.13),
        (Vec3::new(0.0, 0.62, 0.01), 0.178, 0.132),
        (Vec3::new(0.0, 0.71, 0.012), 0.2, 0.138),
        (Vec3::new(0.0, 0.78, 0.014), 0.212, 0.132),
        (Vec3::new(0.0, 0.83, 0.012), 0.15, 0.108),
        (Vec3::new(0.0, 0.858, 0.008), 0.068, 0.064),
    ];
    dressed(art, sheet::JERKIN, &jerkin, 12, &[]);
    art.smooth(ROUND, |a| {
        lid(
            a,
            jerkin[6],
            ROUND_ARC,
            12,
            1.0,
            Vec3::new(0.0, 0.866, 0.008),
            true,
            PAINTED,
        );
    });
    // A wide belt with an iron buckle.
    let belt = [
        (Vec3::new(0.0, 0.5, 0.008), 0.171, 0.137),
        (Vec3::new(0.0, 0.55, 0.008), 0.169, 0.134),
    ];
    art.smooth(ROUND, |a| hull(a, &belt, ROUND_ARC, 12, 1.0, &[], BELT));
    art.block(
        Vec3::new(-0.026, 0.505, -0.136),
        Vec3::new(0.026, 0.546, -0.124),
        Mat::new(layer::IRON, 0.9, 0.84, 0.76),
    );
    sword(art);
    trainer_arms(art);
    art.part(part::HEAD, |a| {
        let centre = TRAINER_NECK + TRAINER_HEAD;
        a.smooth(ROUND, |a| {
            a.limb(
                TRAINER_NECK - Vec3::new(0.0, 0.04, 0.0),
                centre + Vec3::new(0.0, -0.05, 0.014),
                0.05,
                0.042,
                7,
                SKIN,
            );
        });
        a.scaled(centre, TRAINER_HEAD_SCALE, |a| {
            a.transformed(Affine3A::from_translation(centre), |a| {
                head(a, sheet::TRAINER_HEAD, true, true);
            });
        });
    });
}

/// A sword in its scabbard at his left hip, hung back from the belt.
fn sword(art: &mut Art) {
    let guard = Vec3::new(-0.205, 0.5, -0.03);
    let down = Vec3::new(-0.08, -0.94, 0.33).normalize();
    let across = down.cross(Vec3::X).normalize();
    let scabbard = Mat::new(layer::LEATHER, 0.42, 0.34, 0.27);
    let iron = Mat::new(layer::IRON, 0.85, 0.8, 0.74);
    art.beam(
        guard + down * 0.012,
        guard + down * 0.43,
        Vec2::new(0.02, 0.009),
        Vec2::new(0.015, 0.008),
        scabbard,
    );
    art.beam(
        guard + down * 0.4,
        guard + down * 0.445,
        Vec2::new(0.017, 0.01),
        Vec2::new(0.008, 0.006),
        iron,
    );
    art.beam(
        guard - across * 0.05,
        guard + across * 0.05,
        Vec2::splat(0.008),
        Vec2::splat(0.007),
        iron,
    );
    art.limb(
        guard,
        guard - down * 0.1,
        0.012,
        0.011,
        6,
        Mat::new(layer::LEATHER, 0.6, 0.5, 0.4),
    );
    art.smooth(60.0, |a| {
        a.ball(guard - down * 0.118, Vec3::splat(0.019), 6, 4, iron)
    });
}

/// His arms, folded across his chest: the right forearm under, the left
/// over it, each hand at the other arm.
fn trainer_arms(art: &mut Art) {
    let bracer = Mat::new(layer::LEATHER, 0.7, 0.6, 0.5);
    for (shoulder, elbow, wrist) in [
        (
            Vec3::new(0.198, 0.785, 0.012),
            Vec3::new(0.205, 0.588, -0.104),
            Vec3::new(-0.128, 0.6, -0.166),
        ),
        (
            Vec3::new(-0.198, 0.785, 0.012),
            Vec3::new(-0.205, 0.655, -0.116),
            Vec3::new(0.13, 0.69, -0.19),
        ),
    ] {
        // The upper arm in its quilted sleeve, mail over its top.
        sleeve(art, sheet::QUILT, elbow, shoulder, 0.045, 0.05, 8);
        let mail_end = shoulder.lerp(elbow, 0.5);
        sleeve(
            art,
            sheet::MAIL,
            mail_end,
            shoulder + Vec3::Y * 0.012,
            0.056,
            0.061,
            8,
        );
        // The forearm, bracered.
        sleeve(art, sheet::QUILT, wrist, elbow, 0.033, 0.041, 8);
        let dir = (wrist - elbow).normalize();
        art.smooth(ROUND, |a| {
            a.tube(
                elbow.lerp(wrist, 0.5),
                elbow.lerp(wrist, 0.96),
                0.041,
                0.037,
                8,
                bracer,
            );
        });
        art.smooth(ROUND, |a| {
            a.ball(
                wrist + dir * 0.03,
                Vec3::new(0.026, 0.024, 0.03),
                7,
                4,
                SKIN,
            );
        });
    }
}
