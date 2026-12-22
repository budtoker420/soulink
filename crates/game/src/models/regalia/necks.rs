//! What is worn at the neck, each laid down with its loop spread and what
//! hangs on it to the front. The hanging is far bigger than life, as every
//! jewel here is, so that it can be told at a glance.

use super::bench::*;
use super::*;
use crate::textures::regalia::{FILIGREE, LIKENESS, MEDAL, RUNES};

const LAID: IconView = IconView::new(8.0, 70.0, 0.0);

pub(super) fn work(base: Base) -> Work {
    match base {
        Base::Talisman => Work::new(talisman, Pose::Laid, LAID).lit(talisman_rune),
        Base::Pendant => Work::new(pendant, Pose::Laid, LAID).lit(pendant_drop),
        Base::Torc => Work::new(torc, Pose::Laid, IconView::new(12.0, 58.0, 0.0)).lit(torc_stones),
        Base::Locket => Work::new(locket, Pose::Laid, LAID).lit(locket_stone),
        Base::Choker => {
            Work::new(choker, Pose::Stood, IconView::new(16.0, 26.0, 0.0)).lit(choker_stone)
        }
        Base::Rosary => Work::new(rosary, Pose::Laid, LAID).lit(rosary_stone),
        Base::Medallion => Work::new(medallion, Pose::Laid, LAID).lit(medallion_stones),
        Base::Collar => {
            Work::new(collar, Pose::Laid, IconView::new(8.0, 62.0, 0.0)).lit(collar_stones)
        }
        _ => Work::new(amulet, Pose::Laid, LAID).lit(amulet_stone),
    }
}

/// Where a pendant's middle hangs, under a loop whose foot is at y = 0.
const HUNG: Vec3 = Vec3::new(0.0, -0.052, 0.0);

/// The plain amulet: a brass chain and a round boss of brass rayed like a
/// sun, a stone in the middle of it.
fn amulet(art: &mut Art) {
    chain(art, &necklace(26, 0.085, 0.165), 0.0062, BRASS);
    boss(
        art,
        HUNG,
        &[(0.0, 0.037), (0.005, 0.039), (0.009, 0.034), (0.01, 0.024)],
        12,
        BRASS,
    );
    for k in 0..12 {
        let a = TAU * k as f32 / 12.0;
        let out = Vec3::new(a.sin(), a.cos(), 0.0);
        if k == 0 {
            continue;
        }
        let (r0, r1) = if k % 2 == 0 {
            (0.034, 0.062)
        } else {
            (0.034, 0.052)
        };
        art.lathe(
            along(
                HUNG + out * r0 + Vec3::NEG_Z * 0.005,
                HUNG + out * r1 + Vec3::NEG_Z * 0.004,
                0.0095,
                0.0045,
            ),
            &[(0.0, 1.0), (1.0, 0.0)],
            4,
            0.0,
            OLD_BRASS,
        );
    }
    art.transformed(
        Affine3A::from_translation(Vec3::new(0.0, -0.007, -0.004))
            * Affine3A::from_rotation_x(PI / 2.0),
        |a| a.hoop(Vec3::ZERO, Vec2::splat(0.0085), 0.003, 8, 4, BRASS),
    );
    collet(
        art,
        HUNG + Vec3::NEG_Z * 0.008,
        Vec3::NEG_Z,
        0.018,
        0.009,
        BRASS,
    );
}

fn amulet_stone(art: &mut Art) {
    cabochon(
        art,
        HUNG + Vec3::NEG_Z * 0.0145,
        0.0195,
        0.0195,
        0.011,
        LIGHT,
    );
}

/// The talisman's slip of bone: half its width, its foot and its head.
const SLIP: (f32, f32, f32) = (0.031, -0.108, -0.008);

/// A slip of old bone on a thong, runes cut down both sides of it and one
/// great rune in the middle, a tooth hung either side.
fn talisman(art: &mut Art) {
    let loop_of: Vec<(Vec3, f32, f32)> = necklace(20, 0.08, 0.16)[..20]
        .iter()
        .map(|&p| (p, 0.0042, 0.0042))
        .collect();
    art.smooth(75.0, |a| hoop_of(a, &loop_of, 5, 0.0, Vec3::Z, DARK_HIDE));
    let (w, foot, head) = SLIP;
    let outline = [
        (-w, foot + 0.012),
        (-w + 0.01, foot),
        (w - 0.012, foot + 0.002),
        (w, foot + 0.016),
        (w - 0.003, head - 0.012),
        (w - 0.016, head),
        (-w + 0.014, head),
        (-w + 0.002, head - 0.014),
    ];
    cutout(art, &outline, -0.011, 0.0, OLD_BONE, OLD_BONE);
    for s in [1.0f32, -1.0] {
        let x = s * (w - 0.0085);
        plaque(
            art,
            -0.0116,
            &[
                (x - 0.0065, foot + 0.017),
                (x + 0.0065, foot + 0.017),
                (x + 0.0065, head - 0.016),
                (x - 0.0065, head - 0.016),
            ],
            RUNES,
            dyed(0.95, 0.82, 0.6),
        );
    }
    // Bound to the thong with cord.
    for y in [head - 0.004, head - 0.0095] {
        cord(
            art,
            &[
                Vec3::new(w - 0.008, y, -0.008),
                Vec3::new(0.0, y, -0.0135),
                Vec3::new(-w + 0.008, y, -0.008),
            ],
            0.0034,
            4,
            CORD,
        );
    }
    bead(art, Vec3::new(0.0, 0.0, -0.005), 0.009, CORD);
    for s in [1.0f32, -1.0] {
        let top = Vec3::new(s * 0.036, 0.018, -0.004);
        bead(art, top + Vec3::Y * 0.003, 0.007, BRASS);
        art.smooth(70.0, |a| {
            a.sweep(
                &[
                    (top, 0.006, 0.005),
                    (top + Vec3::new(s * 0.004, -0.016, 0.0), 0.0062, 0.005),
                    (top + Vec3::new(s * 0.013, -0.036, 0.0), 0.0, 0.0),
                ],
                5,
                0.0,
                Vec3::Z,
                false,
                IVORY,
            );
        });
    }
}

fn talisman_rune(art: &mut Art) {
    let (y0, y1) = (SLIP.1 + 0.022, SLIP.2 - 0.022);
    let mid = (y0 + y1) / 2.0;
    strokes(
        art,
        -0.0128,
        0.0027,
        &[
            ((0.0, y0), (0.0, y1)),
            ((0.0, y1), (0.0115, y1 - 0.013)),
            ((0.0, y1), (-0.0115, y1 - 0.013)),
            ((0.0115, mid - 0.004), (-0.0115, mid + 0.006)),
            ((0.0, y0), (0.01, y0 - 0.006)),
        ],
        LIGHT,
    );
}

/// A long drop of cut crystal in a silver claw on a fine silver chain.
fn pendant(art: &mut Art) {
    chain(art, &necklace(30, 0.082, 0.17), 0.0046, SILVER);
    let cap = Vec3::new(0.0, -0.012, -0.016);
    boss_down(art, cap);
    // Four claws down over its shoulders, one under it the whole way.
    for k in 0..4 {
        let a = TAU * (k as f32 + 0.5) / 4.0;
        let out = Vec3::new(a.sin(), 0.0, -a.cos());
        art.sweep(
            &[
                (cap + out * 0.0125, 0.0035, 0.0025),
                (cap + out * 0.0185 + Vec3::NEG_Y * 0.018, 0.0032, 0.0022),
                (cap + out * 0.0165 + Vec3::NEG_Y * 0.036, 0.0, 0.0),
            ],
            4,
            0.0,
            out,
            false,
            SILVER,
        );
    }
    bar(
        art,
        &[
            cap + Vec3::new(0.0, 0.0, 0.0135),
            cap + Vec3::new(0.0, -0.05, 0.0175),
            cap + Vec3::new(0.0, -0.094, 0.004),
        ],
        0.0035,
        0.003,
        SILVER,
    );
    art.transformed(
        Affine3A::from_translation(Vec3::new(0.0, -0.001, -0.008))
            * Affine3A::from_rotation_x(PI / 2.0),
        |a| a.hoop(Vec3::ZERO, Vec2::splat(0.0085), 0.0028, 8, 4, SILVER),
    );
}

/// The pendant's cap: a little bell of silver, mouth down.
fn boss_down(art: &mut Art, at: Vec3) {
    art.smooth(50.0, |a| {
        a.lathe(
            Affine3A::from_translation(at),
            &[
                (-0.006, 0.0165),
                (0.0, 0.0155),
                (0.006, 0.009),
                (0.013, 0.004),
            ],
            8,
            0.0,
            SILVER,
        );
    });
}

fn pendant_drop(art: &mut Art) {
    art.lathe(
        Affine3A::from_translation(Vec3::new(0.0, -0.012, -0.016)),
        &[
            (-0.095, 0.0),
            (-0.066, 0.0165),
            (-0.03, 0.0165),
            (-0.004, 0.0105),
        ],
        6,
        0.0,
        LIGHT,
    );
}

/// The two ends of the torc, where its stones are.
const TORC_R: f32 = 0.092;
const TORC_GAP: f32 = 0.4;

fn torc_end(s: f32) -> Vec3 {
    Vec3::new(s * TORC_R * TORC_GAP.sin(), -TORC_R * TORC_GAP.cos(), 0.0)
}

/// A chieftain's torc: a rod of gold as thick as a thumb, twisted, bent
/// round open at the front, a great knob on each end.
fn torc(art: &mut Art) {
    let n = 30;
    let points: Vec<(Vec3, f32)> = (0..=n)
        .map(|k| {
            let a = TORC_GAP + (TAU - 2.0 * TORC_GAP) * k as f32 / n as f32;
            // Swelling to its middle.
            let r = 0.0115 + 0.004 * (PI * k as f32 / n as f32).sin();
            (Vec3::new(TORC_R * a.sin(), -TORC_R * a.cos(), 0.0), r)
        })
        .collect();
    twisted(art, &points, 0.62, false, BRASS);
    for s in [1.0f32, -1.0] {
        let at = torc_end(s);
        let way = Vec3::new(-s * TORC_GAP.cos(), -TORC_GAP.sin(), 0.0);
        art.smooth(50.0, |a| {
            a.lathe(
                along(at - way * 0.024, at + way * 0.022, 1.0, 1.0),
                &[
                    (0.0, 0.013),
                    (0.08, 0.018),
                    (0.2, 0.018),
                    (0.28, 0.013),
                    (0.45, 0.021),
                    (0.75, 0.0235),
                    (0.95, 0.017),
                    (1.0, 0.009),
                ],
                8,
                0.0,
                BRASS,
            );
        });
    }
}

fn torc_stones(art: &mut Art) {
    for s in [1.0f32, -1.0] {
        let way = Vec3::new(-s * TORC_GAP.cos(), -TORC_GAP.sin(), 0.0);
        cabochon(
            art,
            torc_end(s) + way * 0.006 + Vec3::NEG_Z * 0.0175,
            0.0125,
            0.0125,
            0.0105,
            LIGHT,
        );
    }
}

/// The hinge of the open locket and each half's size.
const LEAF: Vec2 = Vec2::new(0.032, 0.041);

/// A silver locket fallen open: a likeness in one half, the other worked
/// all over in wire and swung out from it.
fn locket(art: &mut Art) {
    chain(art, &necklace(18, 0.08, 0.16), 0.0058, SILVER);
    let half = |art: &mut Art, skin: Rect, m: Mat| {
        let face = oval(12, (0.0, 0.0), LEAF.x, LEAF.y);
        cutout(art, &face, -0.004, 0.004, SILVER, TARNISHED);
        let rim: Vec<(Vec3, f32, f32)> = face
            .iter()
            .map(|&(x, y)| (Vec3::new(x, y, -0.004), 0.004, 0.005))
            .collect();
        art.smooth(60.0, |a| hoop_of(a, &rim, 3, 0.0, Vec3::Z, SILVER));
        plaque(
            art,
            -0.0048,
            &oval(12, (0.0, 0.0), LEAF.x - 0.003, LEAF.y - 0.003),
            skin,
            m,
        );
    };
    let hang = Vec3::new(-0.022, -0.056, -0.004);
    art.transformed(Affine3A::from_translation(hang), |a| {
        half(a, LIKENESS, PATCH)
    });
    // The other half, off its hinge and tipped up from the floor.
    let swung = Affine3A::from_translation(hang + Vec3::new(LEAF.x + 0.003, 0.0, 0.0))
        * Affine3A::from_rotation_y(0.62)
        * Affine3A::from_translation(Vec3::new(LEAF.x + 0.003, 0.0, 0.0));
    art.transformed(swung, |a| half(a, FILIGREE, dyed(0.95, 0.96, 1.0)));
    art.limb(
        hang + Vec3::new(LEAF.x + 0.002, -0.014, -0.004),
        hang + Vec3::new(LEAF.x + 0.002, 0.014, -0.004),
        0.0045,
        0.0045,
        6,
        SILVER,
    );
    cord(
        art,
        &[
            hang + Vec3::new(0.0, 0.04, -0.002),
            Vec3::new(-0.01, -0.004, -0.004),
            Vec3::ZERO,
        ],
        0.0036,
        4,
        SILVER,
    );
    collet(
        art,
        hang + Vec3::new(0.0, LEAF.y + 0.005, 0.0),
        Vec3::NEG_Z,
        0.009,
        0.01,
        SILVER,
    );
}

fn locket_stone(art: &mut Art) {
    cut(
        art,
        Vec3::new(-0.022, -0.056 + LEAF.y + 0.005, -0.0095),
        Vec3::NEG_Z,
        0.0098,
        0.0085,
        8,
        LIGHT,
    );
}

/// The choker's band, bent as it is worn: (across, deep, high).
const THROAT: Vec3 = Vec3::new(0.092, 0.078, 0.044);

/// A choker: a broad band of black hide standing as it would round a
/// throat, open at the back with its ties loose, silver studs round it and a
/// stone in front.
fn choker(art: &mut Art) {
    let half = PI * 0.88;
    let ring = |a: f32, y: f32, out: f32| {
        Vec3::new((THROAT.x + out) * a.sin(), y, -(THROAT.y + out) * a.cos())
    };
    let dark = Mat::new(layer::LEATHER, 0.72, 0.5, 0.44);
    art.smooth(60.0, |art| {
        art.drape(
            Vec3::ZERO,
            (-half, half),
            18,
            &[(0.0, THROAT.x, THROAT.y), (THROAT.z, THROAT.x, THROAT.y)],
            &[0.0],
            dark,
            Some(DARK_HIDE),
        );
        // Its two edges, bound in silver.
        for y in [0.003, THROAT.z] {
            let path: Vec<(Vec3, f32, f32)> = (0..=18)
                .map(|k| {
                    (
                        ring(-half + 2.0 * half * k as f32 / 18.0, y, 0.0),
                        0.0032,
                        0.0032,
                    )
                })
                .collect();
            art.sweep(&path, 3, 0.0, Vec3::Y, false, SILVER);
        }
    });
    for k in 0..10 {
        let a = -half + 2.0 * half * (k as f32 + 0.5) / 10.0;
        if a.abs() < 0.4 {
            continue;
        }
        let n = Vec3::new(a.sin(), 0.0, -a.cos());
        art.lathe(
            stem(ring(a, THROAT.z / 2.0, 0.0), n),
            &[(0.0, 0.0125), (0.0085, 0.0)],
            4,
            0.0,
            SILVER,
        );
    }
    collet(
        art,
        ring(0.0, THROAT.z / 2.0 + 0.001, -0.002),
        Vec3::NEG_Z,
        0.0215,
        0.013,
        SILVER,
    );
    // The drop under it lies against the floor; the ties at the back.
    for s in [1.0f32, -1.0] {
        let from = ring(s * half, 0.022, 0.0);
        cord(
            art,
            &[
                from,
                from + Vec3::new(s * 0.004, -0.012, 0.02),
                from + Vec3::new(s * 0.016, -0.0195, 0.036),
            ],
            0.0028,
            4,
            CORD,
        );
    }
}

fn choker_stone(art: &mut Art) {
    cabochon(
        art,
        Vec3::new(0.0, THROAT.z / 2.0 + 0.001, -THROAT.y - 0.0075),
        0.0225,
        0.0225,
        0.0115,
        LIGHT,
    );
}

/// A string of beads for telling prayers: `bead` ones with a bigger one of
/// `mark` after every sixth, and a tail of three to the wheel that ends it.
pub(super) fn beads(art: &mut Art, small: Mat, mark: Mat, wheel: Mat) {
    let string = necklace(26, 0.088, 0.16);
    art.smooth(85.0, |a| {
        for (k, &p) in string[..26].iter().enumerate() {
            let (r, m) = if k % 6 == 0 {
                (0.0135, mark)
            } else {
                (0.0098, small)
            };
            a.ball(p, Vec3::splat(r), 6, 2, m);
        }
        for (y, r, m) in [
            (-0.022, 0.0098, small),
            (-0.041, 0.0098, small),
            (-0.062, 0.0125, mark),
        ] {
            a.ball(Vec3::new(0.002, y, 0.0), Vec3::splat(r), 6, 2, m);
        }
    });
    let at = Vec3::new(0.002, -0.097, 0.0);
    art.transformed(
        Affine3A::from_translation(at) * Affine3A::from_rotation_x(PI / 2.0),
        |a| a.hoop(Vec3::ZERO, Vec2::splat(0.0225), 0.0042, 12, 4, wheel),
    );
    for k in 0..3 {
        let a = PI * k as f32 / 3.0;
        let d = Vec3::new(a.sin(), a.cos(), 0.0) * 0.0225;
        art.tube(at - d, at + d, 0.003, 0.003, 4, wheel);
    }
}

fn rosary(art: &mut Art) {
    beads(art, Mat::new(layer::WOOD, 0.75, 0.42, 0.28), BRASS, BRASS);
}

fn rosary_stone(art: &mut Art) {
    cabochon(
        art,
        Vec3::new(0.002, -0.097, -0.002),
        0.01,
        0.01,
        0.008,
        LIGHT,
    );
}

/// Where the medallion hangs, and its radius.
const MEDALLION: (Vec3, f32) = (Vec3::new(0.0, -0.062, -0.002), 0.054);

/// A magistrate's medallion: a broad struck disc of brass, a tower under a
/// moon on it, on a wide ribbon of faded red.
fn medallion(art: &mut Art) {
    let ribbon = Mat::new(layer::CLOTH, 0.46, 0.12, 0.09);
    let path = necklace(16, 0.074, 0.16);
    for s in [1.0f32, -1.0] {
        let side: Vec<Vec3> = path[..9]
            .iter()
            .enumerate()
            .map(|(k, p)| {
                Vec3::new(
                    s * p.x.abs(),
                    p.y,
                    -0.004 - 0.004 * f32::from(k % 2 == 0) - 0.002 * s,
                )
            })
            .collect();
        bar(art, &side, 0.0135, 0.0035, ribbon);
    }
    let (at, r) = MEDALLION;
    boss(
        art,
        at,
        &[
            (-0.004, 0.9 * r),
            (0.0, r),
            (0.008, r),
            (0.0105, 0.93 * r),
            (0.0085, 0.86 * r),
        ],
        20,
        BRASS,
    );
    let face: Vec<(f32, f32)> = oval(20, (at.x, at.y), 0.9 * r, 0.9 * r);
    plaque(art, at.z - 0.0095, &face, MEDAL, dyed(1.0, 0.74, 0.36));
    // The bar it hangs from.
    art.block(
        Vec3::new(-0.024, -0.011, -0.014),
        Vec3::new(0.024, 0.003, -0.001),
        BRASS,
    );
    collet(
        art,
        Vec3::new(0.0, -0.004, -0.012),
        Vec3::NEG_Z,
        0.009,
        0.008,
        BRASS,
    );
}

fn medallion_stones(art: &mut Art) {
    cut(
        art,
        Vec3::new(0.0, -0.004, -0.0185),
        Vec3::NEG_Z,
        0.01,
        0.008,
        8,
        LIGHT,
    );
}

/// A point of the collar `a` round from its foot and `r` out: it lies
/// lower towards its outer edge.
fn collar_at(a: f32, u: f32) -> Vec3 {
    let inner = 0.062;
    let deep = 0.022 + 0.05 * (0.5 + 0.5 * a.cos());
    let r = inner + deep * u;
    Vec3::new(1.04 * r * a.sin(), -r * a.cos(), -0.02 + 0.014 * u * u)
}

/// A broad collar of gold: a crescent of plates worked over in wire,
/// deepest at the breast, a corded edge and a row of stones along it.
fn collar(art: &mut Art) {
    let half = 2.55;
    let n = 18;
    let grid: Vec<Vec<Node>> = [0.0f32, 0.5, 1.0]
        .iter()
        .map(|&u| {
            (0..=n)
                .map(|k| {
                    let a = half - 2.0 * half * k as f32 / n as f32;
                    // The crescent hangs: its outer edge is the lower.
                    node(collar_at(a, u), k as f32 * 0.42, u * 0.98)
                })
                .collect()
        })
        .collect();
    art.smooth(50.0, |a| {
        sheet(a, &grid, Some(FILIGREE), |_, _| dyed(1.05, 0.76, 0.36))
    });
    for (u, r) in [(0.0, 0.0048), (1.0, 0.0056)] {
        let path: Vec<(Vec3, f32, f32)> = (0..=n)
            .map(|k| {
                let a = -half + 2.0 * half * k as f32 / n as f32;
                (collar_at(a, u) + Vec3::Z * 0.001, r, r)
            })
            .collect();
        art.smooth(60.0, |a| a.sweep(&path, 4, 0.0, Vec3::Z, true, BRASS));
    }
    // Its underside, so that it is a thing and not a skin.
    let under: Vec<Vec<Node>> = [1.0f32, 0.0]
        .iter()
        .map(|&u| {
            (0..=6)
                .map(|k| {
                    node(
                        collar_at(half - 2.0 * half * k as f32 / 6.0, u) + Vec3::Z * 0.004,
                        0.0,
                        0.0,
                    )
                })
                .collect()
        })
        .collect();
    sheet(art, &under, None, |_, _| OLD_BRASS);
    for a in COLLAR_STONES {
        let at = collar_at(a, 0.52);
        art.lathe(
            stem(at + Vec3::Z * 0.002, Vec3::new(0.0, 0.0, -1.0)),
            &[(0.0, 0.0165), (0.006, 0.0145)],
            6,
            0.0,
            BRASS,
        );
    }
}

const COLLAR_STONES: [f32; 5] = [0.0, 0.62, -0.62, 1.22, -1.22];

fn collar_stones(art: &mut Art) {
    for a in COLLAR_STONES {
        let r = 0.0125 - 0.0022 * a.abs();
        cabochon(
            art,
            collar_at(a, 0.52) + Vec3::NEG_Z * 0.0036,
            r,
            r,
            0.009,
            LIGHT,
        );
    }
}
