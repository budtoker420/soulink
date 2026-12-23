//! The bows and the crossbows. Every string runs where the plain bow's
//! does, behind the grip, so that an arrow lies on each alike.

use super::*;
use crate::textures::arsenal::{CASE, HORN};

/// Yew and other bow woods.
const YEW: Mat = Mat::new(layer::WOOD, 0.82, 0.8, 0.86);
/// A waxed string.
const STRING: Mat = Mat::new(layer::PLAIN, 0.5, 0.45, 0.36);
/// Horn at nocks and nuts.
const NOCK: Mat = Mat::new(layer::BONE, 0.42, 0.4, 0.42);

/// A point up one limb of a bow: how high, how far back, its half width
/// and its half depth.
type Limb = (f32, f32, f32, f32);

/// The stave of a bow from the tip of its lower limb to that of its upper,
/// both the same, through the grip at the origin.
fn stave(limb: &[Limb]) -> Vec<(Vec3, f32, f32)> {
    let at = |s: f32| move |&(y, z, rx, rz): &Limb| (Vec3::new(0.0, s * y, z), rx, rz);
    let mut path: Vec<_> = limb.iter().rev().map(at(-1.0)).collect();
    path.extend(limb.iter().map(at(1.0)));
    path
}

/// The leather where the bow is held, bulging forward.
fn bow_grip(art: &mut Art, half: f32, r: f32) {
    let xf = Affine3A::from_scale_rotation_translation(
        Vec3::new(1.0, 1.0, 1.2),
        Quat::IDENTITY,
        Vec3::new(0.0, 0.0, -0.002),
    );
    let profile = [
        (-half, 0.9 * r),
        (0.013 - half, r),
        (half - 0.013, r),
        (half, 0.9 * r),
    ];
    bound_grip(art, xf, &profile, 8, SWORD_GRIP);
}

/// The string, straight between the two nocks at (+-`y`, `z`).
fn bowstring(art: &mut Art, y: f32, z: f32) {
    let r = Vec2::splat(0.0017);
    art.beam(Vec3::new(0.0, -y, z), Vec3::new(0.0, y, z), r, r, STRING);
}

/// A longbow: a tall, slim, shallow bow of one piece of yew, pale sapwood
/// down its back and dark heart within, whipped with
/// green thread, its tips long horn. About 1.05 high.
pub(super) fn longbow(art: &mut Art) {
    let limb: Vec<Limb> = [0.05f32, 0.16, 0.27, 0.38, 0.455, 0.505]
        .into_iter()
        .map(|y| {
            let t = (y - 0.05) / 0.455;
            (
                y,
                0.094 * (y / 0.5).powi(2),
                0.0125 - 0.0065 * t,
                0.0065 - 0.0032 * t,
            )
        })
        .collect();
    let half = |dz: f32| -> Vec<(Vec3, f32, f32)> {
        stave(&limb)
            .into_iter()
            .map(|(p, rx, rz)| (p + Vec3::Z * dz * rz, rx, rz))
            .collect()
    };
    art.smooth(60.0, |a| {
        a.with_grain(Vec3::Y, |a| {
            // The back, pale; the belly, dark.
            a.sweep(
                &half(-0.75),
                6,
                0.0,
                Vec3::Z,
                true,
                Mat::new(layer::BONE, 0.72, 0.66, 0.54),
            );
            a.sweep(
                &half(0.75),
                6,
                0.0,
                Vec3::Z,
                true,
                Mat::new(layer::WOOD, 0.6, 0.42, 0.38),
            );
        });
    });
    bow_grip(art, 0.055, 0.0152);
    // Whipped with green thread, twice up each limb.
    let green = Mat {
        tint: Vec3::new(0.24, 0.32, 0.15),
        ..OWN
    };
    for s in [-1.0f32, 1.0] {
        for (y0, y1, rx, rz) in [(0.19, 0.225, 0.0122, 0.0118), (0.345, 0.37, 0.0098, 0.0094)] {
            let at = |y: f32| Vec3::new(0.0, s * y, 0.094 * (y / 0.5).powi(2));
            let ring = [(at(y0), rx, rz), (at(y1), rx, rz)];
            // On a better bow the inner one is a sleeve of metal, the upper
            // with a stone in it.
            if art.fine(Rarity::Rare) && y0 < 0.3 {
                let sleeve = art.fitting(HEAD);
                art.smooth(40.0, |a| a.sweep(&ring, 6, 0.0, Vec3::Z, false, sleeve));
                if s > 0.0 {
                    let mid = at((y0 + y1) / 2.0) + Vec3::X * 0.0106;
                    set_stones(art, mid, 0.0066, false);
                }
                continue;
            }
            skinned(art, &ring, 6, Vec3::Z, CORD, (0.0, 1.0), green);
        }
    }
    for s in [-1.0f32, 1.0] {
        let tip = [
            (Vec3::new(0.0, 0.482 * s, 0.086), 0.0082, 0.0088),
            (Vec3::new(0.0, 0.512 * s, 0.097), 0.0062, 0.0066),
            (Vec3::new(0.0, 0.529 * s, 0.093), 0.0, 0.0),
        ];
        art.smooth(70.0, |a| a.sweep(&tip, 6, 0.0, Vec3::Z, true, NOCK));
    }
    bowstring(art, 0.498, 0.098);
    // A legendary one has a thread of inlay down the dark of each limb.
    for s in [-1.0f32, 1.0] {
        let path = [0.07f32, 0.16, 0.27, 0.38, 0.45].map(|y| {
            let t = (y - 0.05) / 0.455;
            let z = 0.094 * (y / 0.5).powi(2) + 0.75 * (0.0065 - 0.0032 * t);
            (Vec3::new(0.0, s * y, z), 0.866 * (0.0125 - 0.0065 * t))
        });
        thread(art, &path, 0.0021);
    }
}

/// A recurve: limbs that bow back and then turn their tips right round
/// forward, whipped with red thread. About 0.85 high.
pub(super) fn recurve(art: &mut Art) {
    let limb: [Limb; 9] = [
        (0.045, 0.0, 0.0145, 0.0125),
        (0.1, 0.012, 0.016, 0.0095),
        (0.17, 0.044, 0.0158, 0.0082),
        (0.24, 0.08, 0.0145, 0.0076),
        (0.3, 0.096, 0.0125, 0.0072),
        (0.35, 0.088, 0.0105, 0.007),
        (0.388, 0.058, 0.009, 0.0068),
        (0.402, 0.018, 0.008, 0.0062),
        (0.394, -0.012, 0.0072, 0.0056),
    ];
    let path = stave(&limb);
    art.smooth(70.0, |a| {
        a.with_grain(Vec3::Y, |a| {
            a.sweep(
                &path,
                6,
                0.0,
                Vec3::NEG_Z,
                true,
                Mat::new(layer::WOOD, 0.84, 0.56, 0.46),
            );
        });
    });
    bow_grip(art, 0.055, 0.0165);
    // The whippings, square to the limb where each is.
    for s in [-1.0f32, 1.0] {
        for (a, b, r) in [
            ((0.108, 0.0155), (0.138, 0.0285), 0.0168),
            ((0.262, 0.088), (0.288, 0.0945), 0.0152),
        ] {
            let p = |(y, z): (f32, f32)| Vec3::new(0.0, s * y, z);
            let dye = Mat {
                tint: MADDER,
                ..OWN
            };
            skinned(
                art,
                &[(p(a), r, 0.7 * r), (p(b), r, 0.7 * r)],
                6,
                Vec3::Z,
                CORD,
                (0.0, 1.0),
                dye,
            );
        }
    }
    // The string lies along the belly of each tip before it leaves it.
    let r = Vec2::splat(0.0017);
    for s in [-1.0f32, 1.0] {
        let p = |y: f32, z: f32| Vec3::new(0.0, s * y, z);
        art.beam(p(0.332, 0.1015), p(0.397, 0.062), r, r, STRING);
    }
    bowstring(art, 0.334, 0.101);
    // A better one's grip is held in a collar at either end, the upper one
    // with a stone in it, and a legendary one has a thread of inlay along
    // each limb and round with its tip.
    grip_collars(
        art,
        [
            (0.053, 0.0, 0.0158, 0.0185),
            (0.062, 0.0015, 0.0178, 0.0188),
            (0.083, 0.0068, 0.0174, 0.0138),
        ],
    );
    set_stones(art, Vec3::new(0.0162, 0.0715, 0.0038), 0.0064, true);
    for s in [-1.0f32, 1.0] {
        let path: Vec<_> = limb[1..8]
            .iter()
            .map(|&(y, z, rx, _)| (Vec3::new(0.0, s * y, z), 0.866 * rx))
            .collect();
        thread(art, &path, 0.0022);
    }
}

/// A shortbow: a horseman's stubby bow, deeply bent, its limbs left
/// round as they grew and bound in hide at the grip. About 0.62 high.
pub(super) fn shortbow(art: &mut Art) {
    let limb: Vec<Limb> = [0.045f32, 0.11, 0.17, 0.225, 0.27, 0.298]
        .into_iter()
        .map(|y| {
            let t = (y - 0.045) / 0.253;
            (
                y,
                0.112 * (y / 0.3).powf(1.9),
                0.0165 - 0.0075 * t,
                0.0128 - 0.0055 * t,
            )
        })
        .collect();
    barked(
        art,
        &stave(&limb),
        8,
        Mat {
            tint: Vec3::new(1.1, 1.02, 0.95),
            ..OWN
        },
    );
    bow_grip(art, 0.05, 0.0178);
    // Hide sewn on at the ends of the grip, and lashings out along it.
    let hide = Mat::new(layer::LEATHER, 0.95, 0.84, 0.76);
    for s in [-1.0f32, 1.0] {
        let sewn = [
            (Vec3::new(0.0, 0.046 * s, 0.002), 0.0205, 0.0215),
            (Vec3::new(0.0, 0.062 * s, 0.0045), 0.0225, 0.0225),
            (Vec3::new(0.0, 0.106 * s, 0.0145), 0.0165, 0.0142),
        ];
        art.smooth(50.0, |a| a.sweep(&sewn, 7, 0.0, Vec3::Z, false, hide));
        let lash = [
            (Vec3::new(0.0, 0.168 * s, 0.037), 0.0155, 0.0125),
            (Vec3::new(0.0, 0.2 * s, 0.052), 0.0145, 0.0118),
        ];
        skinned(
            art,
            &lash,
            6,
            Vec3::Z,
            CORD,
            (0.0, 1.0),
            Mat {
                tint: Vec3::new(0.62, 0.52, 0.42),
                ..OWN
            },
        );
        let tip = [
            (Vec3::new(0.0, 0.287 * s, 0.103), 0.0105, 0.0095),
            (Vec3::new(0.0, 0.316 * s, 0.119), 0.0, 0.0),
        ];
        art.sweep(&tip, 6, 0.0, Vec3::Z, true, IVORY);
    }
    bowstring(art, 0.295, 0.1155);
    // A better one's hide is held down by a collar at either end of the grip,
    // the upper one with a stone in it; a legendary one is lettered out along
    // each limb.
    grip_collars(
        art,
        [
            (0.05, 0.002, 0.0224, 0.023),
            (0.06, 0.0043, 0.025, 0.025),
            (0.073, 0.0068, 0.0232, 0.0228),
        ],
    );
    stones(art, Vec3::new(0.0229, 0.0615, 0.0045), 0.0072);
    for s in [-1.0f32, 1.0] {
        let at = |y: f32| {
            let t = (y - 0.045) / 0.253;
            let z = 0.112 * (y / 0.3).powf(1.9);
            (Vec3::new(0.0, s * y, z), 0.93 * (0.0165 - 0.0075 * t))
        };
        letters(art, at(0.112), at(0.165), 0.0092, 3);
    }
}

/// A warbow: an angle of two straight limbs as thick as a wrist, banded in iron, with plates over
/// the grip and spiked iron at the tips. About 1.05 high.
pub(super) fn warbow(art: &mut Art) {
    let iron = art.fitting(HEAD);
    // All but straight from the grip out, so that the two limbs make an
    // angle where the plain bow makes a curve.
    let bend = |y: f32| 0.1 * (y / 0.46).powf(1.12) - 0.012;
    let limb: Vec<Limb> = [0.05f32, 0.15, 0.25, 0.35, 0.445]
        .into_iter()
        .map(|y| {
            let t = (y - 0.05) / 0.395;
            (y, bend(y), 0.0235 - 0.009 * t, 0.0215 - 0.0085 * t)
        })
        .collect();
    let path = stave(&limb);
    let red = Mat::new(layer::WOOD, 0.78, 0.56, 0.5);
    art.smooth(70.0, |a| {
        a.with_grain(Vec3::Y, |a| a.sweep(&path, 6, 0.0, Vec3::Z, true, red));
    });
    bow_grip(art, 0.056, 0.0225);
    for s in [-1.0f32, 1.0] {
        let at = |y: f32| Vec3::new(0.0, s * y, bend(y));
        for (y, r) in [(0.066, 0.0275), (0.178, 0.0248), (0.29, 0.0215)] {
            let ring = [(at(y), r, 0.95 * r), (at(y + 0.026), 0.98 * r, 0.93 * r)];
            art.smooth(50.0, |a| a.sweep(&ring, 8, PI / 8.0, Vec3::Z, true, iron));
        }
        // The tip: an iron shoe drawn out to a spike.
        let tip = [
            (at(0.4), 0.0195, 0.0185),
            (at(0.418), 0.0205, 0.0195),
            (at(0.452), 0.0155, 0.0145),
            (at(0.522), 0.0, 0.0),
        ];
        art.smooth(35.0, |a| a.sweep(&tip, 6, 0.0, Vec3::Z, true, iron));
    }
    bowstring(art, 0.452, bend(0.46) + 0.013);
    // A better one's stone is in the first ring over the grip; a legendary one
    // is lettered between the rings of each limb.
    set_stones(art, Vec3::new(0.0251, 0.079, bend(0.079)), 0.0092, false);
    for s in [-1.0f32, 1.0] {
        let at = |y: f32| {
            let rx = 0.0235 - 0.009 * (y - 0.05) / 0.395;
            (Vec3::new(0.0, s * y, bend(y)), 0.87 * rx)
        };
        letters(art, at(0.104), at(0.17), 0.012, 3);
        letters(art, at(0.218), at(0.284), 0.0115, 3);
    }
}

/// A hornbow: two great ringed horns joined at the hand by a brass sleeve,
/// their tips curling away forward. About 0.8 high.
pub(super) fn hornbow(art: &mut Art) {
    let brass = art.fitting(GOLD);
    for s in [-1.0f32, 1.0] {
        let horn: Vec<_> = [
            (0.045, -0.006, 0.0215, 0.0225),
            (0.1, 0.008, 0.0225, 0.0235),
            (0.16, 0.04, 0.0205, 0.0215),
            (0.22, 0.077, 0.0175, 0.0185),
            (0.275, 0.098, 0.0145, 0.0155),
            (0.325, 0.097, 0.0115, 0.0125),
            (0.368, 0.073, 0.0085, 0.0095),
            (0.39, 0.034, 0.0052, 0.0058),
            (0.386, 0.002, 0.0, 0.0),
        ]
        .into_iter()
        .map(|(y, z, rx, rz)| (Vec3::new(0.0, s * y, z), rx, rz))
        .collect();
        skinned(art, &horn, 7, Vec3::NEG_Z, HORN, (0.0, 1.0), OWN);
        let sleeve: Vec<_> = [
            (0.046, -0.0055, 0.0235),
            (0.056, -0.004, 0.0258),
            (0.078, 0.001, 0.0252),
            (0.086, 0.0035, 0.022),
        ]
        .into_iter()
        .map(|(y, z, r)| (Vec3::new(0.0, s * y, z), r, r))
        .collect();
        art.smooth(50.0, |a| {
            a.sweep(&sleeve, 8, PI / 8.0, Vec3::Z, true, brass)
        });
        let ring = [
            (Vec3::new(0.0, 0.3175 * s, 0.0975), 0.0145, 0.0155),
            (Vec3::new(0.0, 0.334 * s, 0.094), 0.0138, 0.0148),
        ];
        art.smooth(50.0, |a| a.sweep(&ring, 8, PI / 8.0, Vec3::Z, true, brass));
    }
    bow_grip(art, 0.052, 0.0185);
    bowstring(art, 0.326, 0.11);
    // A better one's stone is in the upper sleeve; a legendary one is lettered
    // up each horn.
    set_stones(art, Vec3::new(0.0236, 0.067, -0.0015), 0.0088, false);
    for s in [-1.0f32, 1.0] {
        letters(
            art,
            (Vec3::new(0.0, 0.1 * s, 0.009), 0.0221),
            (Vec3::new(0.0, 0.166 * s, 0.0435), 0.0199),
            0.0106,
            4,
        );
    }
}

// ---------------------------------------------------------------------------
// The crossbows.

/// A crossbow's stock from its nose at `z0` back to `z1`, its top level
/// with the bolt, `wide` and `deep` at half.
fn tiller(art: &mut Art, z0: f32, z1: f32, wide: f32, deep: f32, wood: Mat) {
    art.with_grain(Vec3::Z, |a| {
        a.beam(
            Vec3::new(0.0, -0.005 - deep, z0),
            Vec3::new(0.0, -0.005 - deep, z1),
            Vec2::new(0.92 * wide, 0.9 * deep),
            Vec2::new(wide, deep),
            wood,
        );
    });
}

/// A butt from the end of the stock at `z0`, dropping `drop` by `z1`.
fn shoulder(art: &mut Art, (z0, z1): (f32, f32), drop: f32, half: (Vec2, Vec2), wood: Mat) {
    art.with_grain(Vec3::Z, |a| {
        a.beam(
            Vec3::new(0.0, -0.005 - half.0.y, z0),
            Vec3::new(0.0, -0.005 - half.0.y - drop, z1),
            half.0,
            half.1,
            wood,
        );
    });
}

/// The fore-grip, wound round the stock at the origin (see the plain
/// [`crossbow`]'s, whose place and girth it keeps).
fn fore_grip(art: &mut Art) {
    let xf = Affine3A::from_translation(Vec3::new(0.0, -0.027, 0.0))
        * Affine3A::from_rotation_x(PI / 2.0);
    art.transformed(xf, |a| {
        a.smooth(70.0, |a| {
            for k in 0..3 {
                let at = |k: usize| -0.055 + 0.11 * k as f32 / 3.0;
                let (lo, hi) = (at(k), at(k + 1));
                a.wrapped(
                    layer::GEAR,
                    GRIP,
                    Vec3::Y * lo,
                    Vec3::Y * hi,
                    Vec3::NEG_Z,
                    TAU,
                    |a| {
                        a.revolve(
                            ID,
                            &[(lo, 0.0285), (hi, 0.0285)],
                            8,
                            PI / 8.0,
                            false,
                            SWORD_GRIP,
                        )
                    },
                );
            }
        });
    });
}

/// A prod through `half`, `(x, z, half height, half depth)` from the middle
/// out, the same to both sides, at the height of the bolt.
fn prod(art: &mut Art, half: &[(f32, f32, f32, f32)], m: Mat) {
    let at = |s: f32| {
        move |&(x, z, ry, rz): &(f32, f32, f32, f32)| (Vec3::new(s * x, -0.012, z), rz, ry)
    };
    let mut path: Vec<_> = half.iter().rev().map(at(-1.0)).collect();
    path.extend(half.iter().map(at(1.0)));
    art.smooth(60.0, |a| {
        a.with_grain(Vec3::X, |a| a.sweep(&path, 6, 0.0, Vec3::Y, true, m))
    });
}

/// The string from both tips at (`x`, `z`) back to the nut that holds it at
/// `nut`, and the nut.
fn spanned(art: &mut Art, (x, z): (f32, f32), nut: f32, r: f32) {
    let c = Vec3::new(0.0, -0.001, nut);
    for s in [-1.0f32, 1.0] {
        art.beam(
            Vec3::new(s * x, -0.012, z),
            c,
            Vec2::splat(r),
            Vec2::splat(r),
            STRING,
        );
    }
    art.cuboid(c, Vec3::new(0.0095, 0.007, 0.0085), NOCK);
}

/// An iron ring in front to stand on while spanning it.
fn stirrup(art: &mut Art, z: f32, wide: f32, long: f32, r: f32) {
    let iron = art.fitting(HEAD);
    art.smooth(80.0, |a| {
        a.hoop(
            Vec3::new(0.0, -0.026, z),
            Vec2::new(wide, long),
            r,
            8,
            4,
            iron,
        );
    });
}

/// The long trigger under the stock.
fn tickler(art: &mut Art, z0: f32, z1: f32) {
    let iron = art.fitting(HEAD);
    art.beam(
        Vec3::new(0.0, -0.046, z0),
        Vec3::new(0.0, -0.1, z1),
        Vec2::new(0.004, 0.005),
        Vec2::new(0.0045, 0.006),
        iron,
    );
}

/// An arbalest: a siege crossbow with a prod of steel as thick as two
/// thumbs, iron cheeks on its stock, and a windlass with two cranks at its
/// butt to span it. About 0.85 long and 0.62 across.
pub(super) fn arbalest(art: &mut Art) {
    let iron = art.fitting(HEAD);
    tiller(art, -0.32, 0.3, 0.0235, 0.0245, OAK);
    fore_grip(art);
    prod(
        art,
        &[
            (0.03, -0.29, 0.0205, 0.0195),
            (0.12, -0.284, 0.0195, 0.0185),
            (0.21, -0.262, 0.0165, 0.0155),
            (0.285, -0.226, 0.0125, 0.0122),
            (0.3175, -0.204, 0.0105, 0.0085),
        ],
        Mat::new(layer::STEEL, 0.62, 0.63, 0.68),
    );
    art.cuboid(
        Vec3::new(0.0, -0.02, -0.288),
        Vec3::new(0.034, 0.0245, 0.027),
        iron,
    );
    // Cords lashing the prod in.
    for s in [-1.0f32, 1.0] {
        art.beam(
            Vec3::new(0.046 * s, -0.012, -0.31),
            Vec3::new(0.02 * s, -0.012, -0.225),
            Vec2::new(0.0065, 0.0225),
            Vec2::new(0.0065, 0.0155),
            SWORD_GRIP,
        );
    }
    stirrup(art, -0.375, 0.041, 0.052, 0.0072);
    spanned(art, (0.31, -0.198), 0.155, 0.0026);
    // Iron along the stock's cheeks, and where the nut turns.
    art.mirrored(|a| {
        a.block(
            Vec3::new(0.0215, -0.046, 0.1),
            Vec3::new(0.0262, -0.008, 0.215),
            iron,
        );
    });
    // The windlass: a drum across the butt, a plate over it, cords from it
    // to the nut, and a crank either side, one up and one down.
    let drum = Vec3::new(0.0, -0.022, 0.335);
    art.cuboid(
        Vec3::new(0.0, -0.028, 0.3175),
        Vec3::new(0.0275, 0.03, 0.032),
        iron,
    );
    let across = |c: Vec3| Affine3A::from_translation(c) * Affine3A::from_rotation_z(-PI / 2.0);
    art.smooth(60.0, |a| {
        a.lathe(
            across(drum + Vec3::Z * 0.026),
            &[(-0.082, 0.0135), (0.082, 0.0135)],
            8,
            PI / 8.0,
            OAK,
        );
    });
    for s in [-1.0f32, 1.0] {
        art.beam(
            Vec3::new(0.0335 * s, -0.008, 0.352),
            Vec3::new(0.0125 * s, 0.001, 0.172),
            Vec2::splat(0.0026),
            Vec2::splat(0.0026),
            STRING,
        );
        let hub = drum + Vec3::new(0.086 * s, 0.0, 0.026);
        let arm = hub + Vec3::new(0.004 * s, 0.034 * s, 0.062 * s);
        art.beam(
            hub,
            arm,
            Vec2::new(0.0062, 0.0085),
            Vec2::new(0.0052, 0.007),
            iron,
        );
        art.smooth(60.0, |a| {
            a.limb(arm, arm + Vec3::X * 0.062 * s, 0.0102, 0.0112, 6, HAFT);
        });
    }
    tickler(art, 0.12, 0.27);
    // A better one's stones are in its cheeks; a legendary one is lettered
    // along the stock in front of the hand.
    set_stones(art, Vec3::new(0.0262, -0.027, 0.1575), 0.0115, true);
    letters(
        art,
        (Vec3::new(0.0, -0.0295, -0.07), 0.0225),
        (Vec3::new(0.0, -0.0295, -0.2), 0.0221),
        0.0138,
        5,
    );
    groove_lines(art, (-0.255, -0.0071), (0.142, -0.0056), 0.012);
}

/// A latchbow: a hunter's light crossbow with a prod of wood that turns its
/// tips forward, a stock like a fowling piece's, and the lever that latches
/// its string back lying folded along the top. About 0.72 long.
pub(super) fn latchbow(art: &mut Art) {
    let brass = art.fitting(GOLD);
    let walnut = Mat::new(layer::WOOD, 0.74, 0.56, 0.48);
    tiller(art, -0.31, 0.13, 0.0145, 0.0205, walnut);
    shoulder(
        art,
        (0.125, 0.355),
        0.03,
        (Vec2::new(0.0148, 0.021), Vec2::new(0.024, 0.044)),
        walnut,
    );
    art.cuboid(
        Vec3::new(0.0, -0.078, 0.358),
        Vec3::new(0.0245, 0.0445, 0.0048),
        brass,
    );
    fore_grip(art);
    prod(
        art,
        &[
            (0.02, -0.27, 0.0155, 0.0135),
            (0.075, -0.262, 0.0145, 0.0125),
            (0.13, -0.232, 0.0125, 0.0105),
            (0.175, -0.205, 0.0105, 0.0092),
            (0.212, -0.208, 0.0088, 0.0078),
            (0.236, -0.245, 0.0072, 0.0066),
        ],
        YEW,
    );
    // Whipped to the stock with cord, crossed over the top.
    for s in [-1.0f32, 1.0] {
        art.beam(
            Vec3::new(-0.021 * s, 0.003, -0.29),
            Vec3::new(0.021 * s, 0.003, -0.25),
            Vec2::new(0.0062, 0.0028),
            Vec2::new(0.0062, 0.0028),
            IVORY,
        );
    }
    art.cuboid(
        Vec3::new(0.0, -0.018, -0.27),
        Vec3::new(0.0205, 0.0195, 0.0185),
        SWORD_GRIP,
    );
    stirrup(art, -0.332, 0.024, 0.029, 0.0038);
    spanned(art, (0.208, -0.199), 0.105, 0.0018);
    // The latch: two claws at the string, one long steel lever back.
    let pivot = Vec3::new(0.0, 0.0065, 0.16);
    art.beam(
        pivot,
        Vec3::new(0.0, 0.0105, 0.31),
        Vec2::new(0.0068, 0.0032),
        Vec2::new(0.0092, 0.0032),
        GREY,
    );
    art.smooth(60.0, |a| {
        a.ball(
            Vec3::new(0.0, 0.0105, 0.3175),
            Vec3::new(0.0125, 0.0085, 0.0125),
            6,
            4,
            brass,
        )
    });
    for s in [-1.0f32, 1.0] {
        art.beam(
            pivot,
            Vec3::new(0.0165 * s, 0.0055, 0.098),
            Vec2::new(0.0045, 0.0032),
            Vec2::new(0.0032, 0.0028),
            GREY,
        );
        art.lathe(
            Affine3A::from_translation(pivot + Vec3::new(0.0205 * s, -0.012, 0.0))
                * Affine3A::from_rotation_z(-PI / 2.0),
            &[(-0.0045, 0.0088), (0.0045, 0.0088)],
            6,
            0.0,
            brass,
        );
    }
    tickler(art, 0.1, 0.23);
    // A better one's stones are on the pins its latch turns on; a legendary
    // one is lettered along the stock in front of the hand.
    set_stones(art, Vec3::new(0.025, -0.0055, 0.16), 0.0066, false);
    letters(
        art,
        (Vec3::new(0.0, -0.0255, -0.07), 0.0141),
        (Vec3::new(0.0, -0.0255, -0.235), 0.0137),
        0.0125,
        6,
    );
    groove_lines(art, (-0.236, -0.0067), (0.09, -0.0052), 0.0085);
}

/// A repeater: a box of bolts stands over the stock, and a lever hinged at
/// its side works the string, drops the bolt and looses it in one stroke.
/// About 0.68 long.
pub(super) fn repeater(art: &mut Art) {
    let (iron, brass) = (art.fitting(HEAD), art.fitting(GOLD));
    tiller(art, -0.3, 0.27, 0.0175, 0.0215, OAK);
    fore_grip(art);
    // Two bows, one over the other, bound together.
    prod(
        art,
        &[
            (0.02, -0.268, 0.0145, 0.0095),
            (0.08, -0.258, 0.0135, 0.009),
            (0.15, -0.226, 0.0112, 0.0078),
            (0.205, -0.182, 0.0085, 0.0062),
        ],
        YEW,
    );
    let short: Vec<_> = [-0.135f32, -0.08, 0.0, 0.08, 0.135]
        .into_iter()
        .map(|x| (Vec3::new(x, -0.012, -0.238 + 2.1 * x * x), 0.0085, 0.0115))
        .collect();
    art.smooth(60.0, |a| {
        a.with_grain(Vec3::X, |a| a.sweep(&short, 6, 0.0, Vec3::Y, true, OAK))
    });
    art.cuboid(
        Vec3::new(0.0, -0.018, -0.255),
        Vec3::new(0.022, 0.0215, 0.027),
        iron,
    );
    spanned(art, (0.2, -0.176), 0.1, 0.0019);
    // The magazine, its sides painted boards, its lid a plank.
    let (lo, hi) = (
        Vec3::new(-0.0265, 0.004, -0.165),
        Vec3::new(0.0265, 0.074, 0.085),
    );
    for s in [-1.0f32, 1.0] {
        let right = Vec3::NEG_Z * (hi.z - lo.z) * s;
        let x = if s > 0.0 { hi.x } else { lo.x };
        let corner = Vec3::new(x, hi.y, if s > 0.0 { hi.z } else { lo.z });
        let down = Vec3::Y * (lo.y - hi.y);
        art.projected(layer::ARSENAL, CASE, corner, right, down, |a| {
            a.quad(
                [corner + down, corner + down + right, corner + right, corner],
                OWN,
            );
        });
    }
    let wood = Mat::new(layer::WOOD, 0.66, 0.58, 0.58);
    art.with_grain(Vec3::Z, |a| {
        for z in [lo.z, hi.z] {
            a.block(
                Vec3::new(lo.x, lo.y, z - 0.003),
                Vec3::new(hi.x, hi.y, z + 0.003),
                wood,
            );
        }
        a.block(
            Vec3::new(lo.x - 0.004, hi.y, lo.z - 0.007),
            Vec3::new(hi.x + 0.004, hi.y + 0.008, hi.z + 0.007),
            wood,
        );
    });
    // Brass straps over the lid.
    for z in [-0.125, 0.045] {
        art.block(
            Vec3::new(lo.x - 0.006, hi.y - 0.022, z - 0.0085),
            Vec3::new(hi.x + 0.006, hi.y + 0.0105, z + 0.0085),
            brass,
        );
    }
    // The lever: iron arms from a pin in the stock, over behind the box,
    // to a bar of a handle.
    art.mirrored(|a| {
        a.beam(
            Vec3::new(0.0255, -0.02, 0.115),
            Vec3::new(0.0305, 0.066, 0.262),
            Vec2::new(0.0042, 0.0092),
            Vec2::new(0.0042, 0.0078),
            iron,
        );
    });
    let across = Affine3A::from_translation(Vec3::new(0.0, 0.068, 0.268))
        * Affine3A::from_rotation_z(-PI / 2.0);
    turned(
        art,
        across,
        &[
            (-0.07, 0.0105),
            (-0.064, 0.0145),
            (0.0, 0.0125),
            (0.064, 0.0145),
            (0.07, 0.0105),
        ],
        true,
        HAFT,
    );
    // A straight butt, for the hip and not the shoulder.
    shoulder(
        art,
        (0.265, 0.36),
        0.012,
        (Vec2::new(0.0178, 0.022), Vec2::new(0.0225, 0.034)),
        OAK,
    );
    // A better one has a stone in either side of its box; a legendary one is
    // lettered along its lid, between the straps.
    stones(art, Vec3::new(hi.x, 0.039, -0.04), 0.0115);
    let lid = |z: f32| Vec3::new(0.0, hi.y + 0.008, z);
    runes(art, lid(0.029), Vec3::NEG_Z, Vec3::Y, 0.015, 5, 0.8);
}

/// A handbow: a duellist's little crossbow, a steel prod no longer than a
/// forearm on a short dark stock, brass all over, with a pistol's curled
/// grip. About 0.5 long and 0.32 across.
pub(super) fn handbow(art: &mut Art) {
    let brass = art.fitting(GOLD);
    let ebony = Mat::new(layer::WOOD, 0.46, 0.36, 0.36);
    tiller(art, -0.225, 0.125, 0.0155, 0.021, ebony);
    fore_grip(art);
    prod(
        art,
        &[
            (0.018, -0.196, 0.0118, 0.0088),
            (0.07, -0.186, 0.0112, 0.0082),
            (0.118, -0.156, 0.009, 0.0068),
            (0.15, -0.117, 0.0068, 0.0052),
        ],
        Mat::new(layer::STEEL, 0.66, 0.68, 0.74),
    );
    // Little brass balls on its tips.
    for s in [-1.0f32, 1.0] {
        art.smooth(70.0, |a| {
            a.ball(
                Vec3::new(0.153 * s, -0.012, -0.112),
                Vec3::splat(0.0105),
                6,
                4,
                brass,
            );
        });
    }
    art.cuboid(
        Vec3::new(0.0, -0.018, -0.196),
        Vec3::new(0.0212, 0.0195, 0.0175),
        brass,
    );
    art.taper(
        along(
            Vec3::new(0.0, -0.024, -0.212),
            Vec3::new(0.0, -0.024, -0.25),
            1.0,
            1.0,
        ),
        0.0,
        Vec2::new(0.0165, 0.0165),
        1.0,
        Vec2::new(0.0065, 0.0065),
        brass,
    );
    spanned(art, (0.147, -0.11), 0.078, 0.0016);
    art.mirrored(|a| {
        a.block(
            Vec3::new(0.0138, -0.04, 0.058),
            Vec3::new(0.0182, -0.01, 0.122),
            brass,
        );
    });
    // The grip, curling down and back to a brass cap.
    let grip: Vec<_> = [
        (-0.024, 0.115, 0.0155, 0.0205),
        (-0.032, 0.158, 0.0155, 0.0195),
        (-0.052, 0.193, 0.0165, 0.0192),
        (-0.082, 0.214, 0.0178, 0.0205),
    ]
    .into_iter()
    .map(|(y, z, rx, rz)| (Vec3::new(0.0, y, z), rx, rz))
    .collect();
    art.smooth(60.0, |a| {
        a.with_grain(Vec3::Z, |a| {
            a.sweep(&grip, 8, PI / 8.0, Vec3::Y, false, ebony)
        });
    });
    let cap = [
        (Vec3::new(0.0, -0.08, 0.2125), 0.0195, 0.0222),
        (Vec3::new(0.0, -0.092, 0.219), 0.0185, 0.021),
        (Vec3::new(0.0, -0.101, 0.223), 0.0, 0.0),
    ];
    art.smooth(60.0, |a| a.sweep(&cap, 8, PI / 8.0, Vec3::Z, true, brass));
    // A short trigger in a guard.
    link(
        art,
        Vec3::new(0.0, -0.058, 0.098),
        Vec3::Z,
        true,
        Vec2::new(0.017, 0.026),
        (0.003, 8),
        brass,
    );
    // A better one's stones are in its lock plates; a legendary one is lettered
    // along the stock in front of the hand.
    stones(art, Vec3::new(0.0182, -0.025, 0.09), 0.0082);
    letters(
        art,
        (Vec3::new(0.0, -0.026, -0.065), 0.0151),
        (Vec3::new(0.0, -0.026, -0.172), 0.0146),
        0.0116,
        5,
    );
    groove_lines(art, (-0.176, -0.0067), (0.066, -0.0053), 0.0085);
}

/// A stonebow: a fowler's crossbow that throws pebbles. Its stock is thin
/// and dips in the middle, its string is double with a pouch between, and
/// a sight stands in front like a little gate. About 0.7 long.
pub(super) fn stonebow(art: &mut Art) {
    let brass = art.fitting(GOLD);
    let pear = Mat::new(layer::WOOD, 0.94, 0.72, 0.56);
    // The stock, sagging between prod and nut to let the pouch fly clear.
    let stock: Vec<_> = [
        (-0.018, -0.3, 0.0125, 0.0145),
        (-0.022, -0.24, 0.0125, 0.0155),
        (-0.028, -0.12, 0.0115, 0.0135),
        (-0.028, 0.03, 0.0125, 0.0145),
        (-0.022, 0.13, 0.0145, 0.0185),
        (-0.028, 0.2, 0.0145, 0.0185),
        (-0.05, 0.29, 0.0165, 0.0225),
        (-0.062, 0.36, 0.0195, 0.0265),
    ]
    .into_iter()
    .map(|(y, z, rx, rz)| (Vec3::new(0.0, y, z), rx, rz))
    .collect();
    art.smooth(60.0, |a| {
        a.with_grain(Vec3::Z, |a| {
            a.sweep(&stock, 6, PI / 6.0, Vec3::Y, true, pear)
        });
    });
    fore_grip(art);
    prod(
        art,
        &[
            (0.02, -0.272, 0.0135, 0.0082),
            (0.09, -0.268, 0.0128, 0.0078),
            (0.17, -0.246, 0.0108, 0.0068),
            (0.235, -0.205, 0.0078, 0.0054),
        ],
        Mat::new(layer::STEEL, 0.52, 0.53, 0.58),
    );
    art.cuboid(
        Vec3::new(0.0, -0.016, -0.272),
        Vec3::new(0.0195, 0.0175, 0.0165),
        brass,
    );
    // The sight: two posts and a wire with a bead on it.
    art.mirrored(|a| {
        a.beam(
            Vec3::new(0.0165, 0.0, -0.272),
            Vec3::new(0.0245, 0.052, -0.276),
            Vec2::new(0.0035, 0.0035),
            Vec2::new(0.0028, 0.0028),
            brass,
        );
    });
    art.block(
        Vec3::new(-0.0265, 0.049, -0.278),
        Vec3::new(0.0265, 0.0525, -0.2745),
        brass,
    );
    art.ball(
        Vec3::new(0.0, 0.05, -0.276),
        Vec3::splat(0.0068),
        6,
        4,
        IVORY,
    );
    // The double string, held apart by two pegs, and the pouch.
    let r = Vec2::splat(0.0016);
    for s in [-1.0f32, 1.0] {
        let tip = Vec3::new(0.232 * s, -0.012, -0.199);
        let peg = Vec3::new(0.118 * s, -0.005, -0.055);
        for d in [-1.0f32, 1.0] {
            let off = Vec3::new(0.0075 * d * s, 0.0, 0.0092 * d);
            art.beam(tip, peg + off, r, r, STRING);
            art.beam(
                peg + off,
                Vec3::new(0.017 * s, 0.0015, 0.09 + 0.0085 * d),
                r,
                r,
                STRING,
            );
        }
        art.beam(
            peg - Vec3::new(0.0095 * s, 0.0, 0.0115),
            peg + Vec3::new(0.0095 * s, 0.0, 0.0115),
            Vec2::splat(0.0034),
            Vec2::splat(0.0034),
            IVORY,
        );
    }
    art.taper(
        along(
            Vec3::new(0.0, 0.0, 0.074),
            Vec3::new(0.0, 0.0, 0.107),
            1.0,
            1.0,
        ),
        0.0,
        Vec2::new(0.019, 0.0085),
        1.0,
        Vec2::new(0.0165, 0.0105),
        SWORD_GRIP,
    );
    // A stone in it, ready.
    art.smooth(60.0, |a| {
        a.ball(
            Vec3::new(0.0, 0.0065, 0.078),
            Vec3::splat(0.0135),
            6,
            3,
            Mat::new(layer::IRON, 1.25, 1.25, 1.2),
        );
    });
    // The lever that locks the string back, standing up behind.
    art.beam(
        Vec3::new(0.0, -0.004, 0.13),
        Vec3::new(0.0, 0.022, 0.255),
        Vec2::new(0.0062, 0.0042),
        Vec2::new(0.0098, 0.0042),
        brass,
    );
    tickler(art, 0.12, 0.21);
    // A better one's stone is on the end of that lever; a legendary one has a thread of
    // inlay along either side of its stock.
    set_stone(
        art,
        Vec3::new(0.0, 0.0235, 0.2425),
        Vec3::new(0.0, 0.979, -0.204),
        0.0074,
        false,
    );
    thread(
        art,
        &[
            (Vec3::new(0.0, -0.022, -0.24), 0.0125),
            (Vec3::new(0.0, -0.028, -0.12), 0.0115),
            (Vec3::new(0.0, -0.028, -0.06), 0.0119),
        ],
        0.0024,
    );
}
