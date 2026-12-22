//! What is good for nothing but selling: the pieces a jeweller gives a
//! fair price for. Bigger and grander than what is worn for its worth, so
//! that they are known for loot at once.

use super::bench::*;
use super::*;
use crate::textures::regalia::{ENAMEL, FILIGREE};

const STOOD: IconView = IconView::new(24.0, 16.0, 0.0);
const LAID: IconView = IconView::new(10.0, 68.0, 0.0);

pub(super) fn work(what: Valuable) -> Work {
    match what {
        Valuable::Brooch => {
            Work::new(brooch, Pose::Laid, IconView::new(8.0, 66.0, 18.0)).lit(brooch_stones)
        }
        Valuable::Comb => Work::new(comb, Pose::Laid, LAID).lit(comb_stones),
        Valuable::Bangle => {
            Work::new(bangle, Pose::Stood, IconView::new(24.0, 38.0, 0.0)).lit(bangle_stone)
        }
        Valuable::Snuffbox => {
            Work::new(snuffbox, Pose::Stood, IconView::new(24.0, 44.0, 0.0)).lit(snuffbox_stone)
        }
        Valuable::Necklace => Work::new(necklace_of_drops, Pose::Laid, LAID).lit(necklace_stones),
        Valuable::Figurine => Work::new(figurine, Pose::Stood, STOOD).lit(figurine_stone),
        Valuable::Candlestick => {
            Work::new(candlestick, Pose::Stood, IconView::new(20.0, 16.0, 0.0))
                .lit(candlestick_stones)
        }
        Valuable::Goblet => Work::new(
            goblet,
            Pose::Tipped(0.0, 0.0, 96.0),
            IconView::new(24.0, 30.0, 0.0),
        )
        .lit(goblet_stones),
        Valuable::Ewer => {
            Work::new(ewer, Pose::Stood, IconView::new(14.0, 14.0, 0.0)).lit(ewer_stone)
        }
        Valuable::Circlet => {
            Work::new(circlet, Pose::Stood, IconView::new(18.0, 30.0, 0.0)).lit(circlet_stones)
        }
    }
}

/// Where the brooch's three stones are: on its two ends and its crown.
const BROOCH_R: f32 = 0.074;

fn on_brooch(a: f32) -> Vec3 {
    Vec3::new(BROOCH_R * a.sin(), -BROOCH_R * a.cos(), 0.0)
}

/// A cloak brooch: a ring broken at the foot between two broad worked ends,
/// and a pin longer than it is laid across.
fn brooch(art: &mut Art) {
    let gap = 0.5;
    let n = 15;
    let path: Vec<(Vec3, f32, f32)> = (0..=n)
        .map(|k| {
            let v = k as f32 / n as f32;
            let a = gap + (TAU - 2.0 * gap) * v;
            let wide = 0.0105 + 0.004 * (TAU * v).cos().abs();
            (on_brooch(a), wide, 0.0072)
        })
        .collect();
    art.smooth(45.0, |a| a.sweep(&path, 5, 0.0, Vec3::Z, true, BRASS));
    for s in [1.0f32, -1.0] {
        let at = on_brooch(s * gap);
        let face = |r: f32| oval(10, (at.x, at.y), r, r);
        cutout(art, &face(0.0265), -0.0085, 0.006, OLD_BRASS, BRASS);
        plaque(art, -0.0092, &face(0.024), FILIGREE, dyed(1.05, 0.78, 0.38));
        collet(
            art,
            at + Vec3::NEG_Z * 0.008,
            Vec3::NEG_Z,
            0.0105,
            0.008,
            BRASS,
        );
    }
    let crown = on_brooch(PI);
    boss(
        art,
        crown + Vec3::NEG_Z * 0.002,
        &[(0.0, 0.0225), (0.007, 0.0225), (0.0105, 0.0165)],
        8,
        BRASS,
    );
    collet(
        art,
        crown + Vec3::NEG_Z * 0.0085,
        Vec3::NEG_Z,
        0.0115,
        0.007,
        BRASS,
    );
    // The pin, slung on the ring at the viewer's left.
    let (from, to) = (
        Vec3::new(0.098, 0.03, -0.012),
        Vec3::new(-0.105, -0.03, -0.013),
    );
    art.smooth(60.0, |a| {
        a.lathe(
            along(from, to, 1.0, 1.0),
            &[
                (0.0, 0.0085),
                (0.06, 0.012),
                (0.16, 0.0062),
                (0.5, 0.0056),
                (0.8, 0.0048),
                (1.0, 0.0),
            ],
            6,
            0.0,
            SILVER,
        );
    });
}

fn brooch_stones(art: &mut Art) {
    for s in [1.0f32, -1.0] {
        cabochon(
            art,
            on_brooch(s * 0.5) + Vec3::NEG_Z * 0.0145,
            0.0115,
            0.0115,
            0.008,
            LIGHT,
        );
    }
    cut(
        art,
        on_brooch(PI) + Vec3::NEG_Z * 0.0145,
        Vec3::NEG_Z,
        0.0125,
        0.009,
        8,
        LIGHT,
    );
}

/// A lady's comb: a dozen long teeth of horn under a high gilt crest worked
/// in wire and set with three stones.
fn comb(art: &mut Art) {
    let horn = Mat::new(layer::BONE, 0.62, 0.44, 0.28);
    // The teeth, the outer pair stouter.
    for k in 0..11 {
        let u = k as f32 / 5.0 - 1.0;
        let half = if k == 0 || k == 10 { 0.0058 } else { 0.0034 };
        let long = 0.108 - 0.012 * u * u;
        art.with_grain(Vec3::Y, |a| {
            a.beam(
                Vec3::new(0.078 * u, 0.004, 0.002),
                Vec3::new(0.074 * u, -long, 0.0),
                Vec2::new(half, 0.0045),
                Vec2::new(half * 0.35, 0.0015),
                horn,
            );
        });
    }
    let crest: Vec<(f32, f32)> = [
        (-0.088, 0.0),
        (0.088, 0.0),
        (0.09, 0.026),
        (0.07, 0.046),
        (0.04, 0.062),
        (0.0, 0.076),
        (-0.04, 0.062),
        (-0.07, 0.046),
        (-0.09, 0.026),
    ]
    .to_vec();
    cutout(art, &crest, -0.006, 0.006, OLD_BRASS, BRASS);
    plaque(art, -0.0067, &crest, FILIGREE, dyed(1.05, 0.78, 0.38));
    // A bar along its foot and a corded edge over the crest.
    bar(
        art,
        &[
            Vec3::new(0.092, 0.005, -0.004),
            Vec3::new(-0.092, 0.005, -0.004),
        ],
        0.0062,
        0.013,
        BRASS,
    );
    let edge: Vec<Vec3> = crest[1..]
        .iter()
        .chain(&crest[..1])
        .map(|&(x, y)| Vec3::new(x, y, -0.003))
        .collect();
    cord(art, &edge, 0.0052, 4, BRASS);
    for (x, y) in [(0.07, 0.05), (0.04, 0.066), (-0.04, 0.066), (-0.07, 0.05)] {
        bead(art, Vec3::new(x, y, -0.003), 0.0092, SILVER);
    }
    bead(art, Vec3::new(0.0, 0.084, -0.003), 0.0115, SILVER);
    for (x, y, r) in COMB_STONES {
        collet(
            art,
            Vec3::new(x, y, -0.005),
            Vec3::NEG_Z,
            0.9 * r,
            0.008,
            BRASS,
        );
    }
}

const COMB_STONES: [(f32, f32, f32); 3] = [
    (0.0, 0.04, 0.0135),
    (0.048, 0.03, 0.0095),
    (-0.048, 0.03, 0.0095),
];

fn comb_stones(art: &mut Art) {
    for (x, y, r) in COMB_STONES {
        cabochon(art, Vec3::new(x, y, -0.0115), r, r, 0.0085, LIGHT);
    }
}

/// How high the bangle's middle stands, and its radius.
const BANGLE: (f32, f32) = (0.0185, 0.082);

/// A heavy bangle: a thick rope of metal between two plain rings, clasped
/// in front with a big square setting.
fn bangle(art: &mut Art) {
    let (y, r) = BANGLE;
    let n = 28;
    let rope: Vec<(Vec3, f32)> = (0..n)
        .map(|k| {
            let a = TAU * k as f32 / n as f32;
            (Vec3::new(r * a.sin(), y, -r * a.cos()), 0.0145)
        })
        .collect();
    art.smooth(50.0, |a| twisted_level(a, &rope, 0.55, SILVER));
    for dy in [-0.0135f32, 0.0135] {
        art.smooth(70.0, |a| {
            a.hoop(
                Vec3::Y * (y + dy),
                Vec2::splat(r + 0.001),
                0.005,
                20,
                3,
                BRASS,
            )
        });
    }
    // The clasp.
    let at = Vec3::new(0.0, y, -r - 0.004);
    art.lathe(
        stem(at, Vec3::NEG_Z),
        &[(-0.012, 0.034), (0.008, 0.034), (0.015, 0.027)],
        4,
        PI / 4.0,
        BRASS,
    );
}

fn twisted_level(art: &mut Art, points: &[(Vec3, f32)], turn: f32, m: Mat) {
    let n = points.len();
    let ring = |i: usize, spin: f32| -> [Vec3; 3] {
        let (p, r) = points[i % n];
        let out = Vec3::new(p.x, 0.0, p.z).normalize();
        std::array::from_fn(|k| {
            let a = spin + TAU * k as f32 / 3.0;
            p + out * (r * 0.72 * a.cos()) + Vec3::Y * (r * a.sin())
        })
    };
    // A whole number of thirds of a turn all round, so that it meets.
    let turn = (turn * n as f32 / (TAU / 3.0)).round() * (TAU / 3.0) / n as f32;
    for i in 0..n {
        let (lo, hi) = (ring(i, turn * i as f32), ring(i + 1, turn * (i + 1) as f32));
        for k in 0..3 {
            let k1 = (k + 1) % 3;
            art.quad([lo[k], lo[k1], hi[k1], hi[k]], m);
        }
    }
}

fn bangle_stone(art: &mut Art) {
    let (y, r) = BANGLE;
    art.lathe(
        stem(Vec3::new(0.0, y, -r - 0.0155), Vec3::NEG_Z),
        &[(0.0, 0.021), (0.005, 0.0225), (0.011, 0.0135)],
        4,
        PI / 4.0,
        LIGHT,
    );
}

/// Half the snuffbox's length and breadth, and the height of its sides.
const BOX: (f32, f32, f32) = (0.078, 0.056, 0.04);

/// A snuffbox: an oval box of gilt metal chased all round, a flower in
/// enamel filling its domed lid and a stone for a thumb-piece.
fn snuffbox(art: &mut Art) {
    let (rx, rz, high) = BOX;
    let flat = Affine3A::from_scale(Vec3::new(rx, 1.0, rz));
    let n = 16;
    let skin = |art: &mut Art, y0: f32, y1: f32, r: f32| {
        let grid: Vec<Vec<Node>> = [y1, y0]
            .iter()
            .map(|&y| {
                (0..=n)
                    .map(|k| {
                        let a = TAU * k as f32 / n as f32;
                        node(
                            Vec3::new(r * rx * a.cos(), y, -r * rz * a.sin()),
                            k as f32 / 4.0,
                            if y == y1 { 0.0 } else { 0.25 },
                        )
                    })
                    .collect()
            })
            .collect();
        art.smooth(60.0, |a| {
            sheet(a, &grid, Some(FILIGREE), |_, _| dyed(1.0, 0.74, 0.36))
        });
    };
    art.lathe(
        flat,
        &[(0.0, 0.9), (0.005, 1.04), (0.009, 1.0)],
        n,
        PI / 2.0,
        BRASS,
    );
    skin(art, 0.008, high - 0.004, 1.0);
    art.smooth(40.0, |a| {
        a.revolve(
            flat,
            &[
                (high - 0.005, 1.0),
                (high - 0.002, 1.06),
                (high + 0.004, 1.06),
                (high + 0.009, 0.96),
            ],
            n,
            PI / 2.0,
            false,
            BRASS,
        );
    });
    // The lid's enamel, domed.
    let rings = [(0.96f32, 0.008f32), (0.6, 0.016), (0.0, 0.0195)];
    let grid: Vec<Vec<Node>> = rings
        .iter()
        .map(|&(r, y)| {
            (0..=n)
                .map(|k| {
                    let a = TAU * k as f32 / n as f32;
                    let (x, z) = (r * a.cos(), -r * a.sin());
                    // Rows run outside in, so from the viewer over it they
                    // go round the other way.
                    node(
                        Vec3::new(rx * x, high + y, rz * z),
                        0.5 - x / 2.0,
                        0.5 - z / 2.0,
                    )
                })
                .collect::<Vec<_>>()
        })
        .collect();
    art.smooth(60.0, |a| sheet_up(a, &grid, ENAMEL));
    // The hinge behind and the setting in front.
    art.limb(
        Vec3::new(-0.026, high, rz + 0.004),
        Vec3::new(0.026, high, rz + 0.004),
        0.0052,
        0.0052,
        6,
        BRASS,
    );
    collet(
        art,
        Vec3::new(0.0, high - 0.004, -rz - 0.001),
        Vec3::NEG_Z,
        0.0098,
        0.009,
        BRASS,
    );
}

/// A [`sheet`] laid whichever way round makes it face up.
fn sheet_up(art: &mut Art, grid: &[Vec<Node>], skin: Rect) {
    let turned: Vec<Vec<Node>> = grid
        .iter()
        .map(|row| row.iter().rev().copied().collect())
        .collect();
    let a = &grid[0];
    let n = (grid[1][0].p - a[0].p).cross(grid[1][1].p - a[0].p);
    let up = if n.y > 0.0 { grid } else { &turned };
    sheet(art, up, Some(skin), |_, _| PATCH);
}

fn snuffbox_stone(art: &mut Art) {
    let (_, rz, high) = BOX;
    cabochon(
        art,
        Vec3::new(0.0, high - 0.004, -rz - 0.0085),
        0.0108,
        0.0108,
        0.008,
        LIGHT,
    );
}

/// A great lady's necklace: a string of great pearls, and five cut stones
/// in silver hanging from it, the longest in the middle.
fn necklace_of_drops(art: &mut Art) {
    art.smooth(85.0, |a| {
        // Pearls, small at the nape and great at the throat.
        let pearl = Mat::new(layer::PLAIN, 0.46, 0.41, 0.34);
        let path = necklace(17, 0.09, 0.165);
        for p in &path[..17] {
            a.ball(*p, Vec3::splat(0.0155 - 0.034 * p.y), 6, 3, pearl);
        }
    });
    for (x, y, long, r) in DROPS {
        // A cap over the stone and a point under it.
        let at = Vec3::new(x, y, -0.004);
        stud(art, at, Vec3::NEG_Z, 1.35 * r, SILVER);
        let foot = Vec3::new(x, y - 0.006 - long, -0.009);
        art.cone(
            foot + Vec3::Y * 0.006,
            foot - Vec3::Y * 0.006,
            0.42 * r,
            4,
            SILVER,
        );
    }
}

/// The hanging stones: where each is set (x, y), how long and how broad.
const DROPS: [(f32, f32, f32, f32); 5] = [
    (0.0, -0.022, 0.05, 0.0105),
    (0.032, -0.006, 0.034, 0.0085),
    (-0.032, -0.006, 0.034, 0.0085),
    (0.059, 0.02, 0.026, 0.0075),
    (-0.059, 0.02, 0.026, 0.0075),
];

fn necklace_stones(art: &mut Art) {
    for (x, y, long, r) in DROPS {
        let at = Vec3::new(x, y - 0.006, -0.009);
        art.lathe(
            Affine3A::from_translation(at),
            &[
                (-long, 0.0),
                (-0.62 * long, 1.15 * r),
                (-0.25 * long, 0.9 * r),
                (0.004, 0.0),
            ],
            6,
            0.0,
            LIGHT,
        );
    }
}

/// A little gilt dancer on a black drum, one arm up, her skirt flung out,
/// holding a stone over her head.
fn figurine(art: &mut Art) {
    let stone = Mat::new(layer::PLAIN, 0.12, 0.11, 0.105);
    upright(
        art,
        0.0,
        0.0,
        &[
            (0.0, 0.046),
            (0.006, 0.048),
            (0.01, 0.042),
            (0.026, 0.042),
            (0.036, 0.046),
        ],
        12,
        stone,
    );
    upright(
        art,
        0.0,
        0.0,
        &[(0.0135, 0.0435), (0.0225, 0.0435)],
        12,
        BRASS,
    );
    art.smooth(65.0, |art| {
        // The skirt, swung to one side, its hem in folds.
        let rings: Vec<Vec<Vec3>> = [
            (0.052f32, 0.044f32, 0.014f32),
            (0.075, 0.034, 0.009),
            (0.1, 0.021, 0.004),
            (0.122, 0.0135, 0.0),
        ]
        .iter()
        .map(|&(y, r, sway)| {
            (0..12)
                .map(|k| {
                    let a = TAU * k as f32 / 12.0;
                    let fold = 1.0 + 0.16 * (a * 5.0).sin() * (r / 0.044);
                    Vec3::new(
                        sway + r * fold * a.sin(),
                        y - 0.006 * (a - 1.2).cos() * (r / 0.044),
                        -r * fold * a.cos(),
                    )
                })
                .collect()
        })
        .collect();
        for pair in rings.windows(2) {
            for k in 0..12 {
                let k1 = (k + 1) % 12;
                art.quad([pair[0][k1], pair[0][k], pair[1][k], pair[1][k1]], BRASS);
            }
        }
        for k in 1..11 {
            art.tri(rings[0][0], rings[0][k], rings[0][k + 1], OLD_BRASS);
        }
        // Waist, breast and neck.
        art.sweep(
            &[
                (Vec3::new(0.0, 0.118, 0.0), 0.0135, 0.0115),
                (Vec3::new(-0.003, 0.132, 0.0), 0.0105, 0.009),
                (Vec3::new(-0.005, 0.15, -0.001), 0.0165, 0.0125),
                (Vec3::new(-0.005, 0.164, 0.0), 0.0145, 0.01),
                (Vec3::new(-0.004, 0.17, 0.0), 0.0055, 0.0055),
                (Vec3::new(-0.003, 0.182, 0.0), 0.0052, 0.0052),
            ],
            7,
            0.0,
            Vec3::Z,
            false,
            BRASS,
        );
        art.ball(
            Vec3::new(-0.001, 0.193, -0.001),
            Vec3::new(0.0112, 0.0135, 0.0125),
            7,
            4,
            BRASS,
        );
        art.ball(
            Vec3::new(0.001, 0.2, 0.0095),
            Vec3::splat(0.0085),
            6,
            4,
            OLD_BRASS,
        );
        // One leg, on its toe.
        art.sweep(
            &[
                (Vec3::new(0.004, 0.034, 0.0), 0.004, 0.004),
                (Vec3::new(0.005, 0.05, 0.0), 0.0075, 0.0075),
                (Vec3::new(0.006, 0.066, 0.0), 0.0085, 0.0085),
            ],
            6,
            0.0,
            Vec3::Z,
            false,
            BRASS,
        );
        // The arm that holds the stone up, and the other flung out.
        for path in [
            [
                (Vec3::new(-0.018, 0.161, 0.0), 0.0052),
                (Vec3::new(-0.034, 0.184, -0.002), 0.0046),
                (Vec3::new(-0.024, 0.21, -0.002), 0.004),
                (Vec3::new(-0.008, 0.222, -0.002), 0.0034),
            ],
            [
                (Vec3::new(0.009, 0.161, 0.0), 0.0052),
                (Vec3::new(0.032, 0.15, -0.004), 0.0046),
                (Vec3::new(0.054, 0.158, -0.008), 0.004),
                (Vec3::new(0.068, 0.166, -0.008), 0.0034),
            ],
        ] {
            let path: Vec<(Vec3, f32, f32)> = path.iter().map(|&(p, r)| (p, r, r)).collect();
            art.sweep(&path, 5, 0.0, Vec3::Z, true, BRASS);
        }
    });
}

fn figurine_stone(art: &mut Art) {
    art.lathe(
        Affine3A::from_translation(Vec3::new(-0.003, 0.226, -0.002)),
        &[(-0.004, 0.0), (0.01, 0.0135), (0.0195, 0.0085)],
        6,
        0.0,
        LIGHT,
    );
}

/// A tall altar candlestick, all knops and rings, on a three-footed base,
/// a stub of candle left in it.
fn candlestick(art: &mut Art) {
    upright(
        art,
        0.0,
        0.0,
        &[
            (0.014, 0.05),
            (0.022, 0.052),
            (0.034, 0.034),
            (0.044, 0.014),
            (0.054, 0.012),
            (0.062, 0.025),
            (0.072, 0.012),
            (0.1, 0.0165),
            (0.126, 0.0125),
            (0.138, 0.023),
            (0.15, 0.011),
            (0.17, 0.0145),
            (0.186, 0.038),
            (0.192, 0.041),
            (0.189, 0.02),
        ],
        10,
        BRASS,
    );
    for k in 0..3 {
        let a = TAU * (k as f32 + 0.5) / 3.0;
        let out = Vec3::new(a.sin(), 0.0, -a.cos());
        art.smooth(60.0, |art| {
            art.sweep(
                &[
                    (out * 0.036 + Vec3::Y * 0.022, 0.0105, 0.0085),
                    (out * 0.056 + Vec3::Y * 0.0165, 0.009, 0.0075),
                    (out * 0.067 + Vec3::Y * 0.0075, 0.0105, 0.0075),
                    (out * 0.076 + Vec3::Y * 0.007, 0.0, 0.0),
                ],
                5,
                0.0,
                Vec3::Y,
                false,
                BRASS,
            );
        });
    }
    let wax = Mat::new(layer::BONE, 1.0, 0.9, 0.68);
    upright(
        art,
        0.0,
        0.0,
        &[
            (0.189, 0.0165),
            (0.2, 0.0145),
            (0.23, 0.0135),
            (0.236, 0.011),
            (0.232, 0.004),
        ],
        7,
        wax,
    );
    let run = Vec3::new(0.39, 0.0, -0.92) * 0.0135;
    art.limb(
        run + Vec3::Y * 0.234,
        run * 1.1 + Vec3::Y * 0.205,
        0.003,
        0.0042,
        5,
        wax,
    );
    art.limb(
        Vec3::Y * 0.23,
        Vec3::new(0.003, 0.249, 0.0),
        0.0022,
        0.0018,
        4,
        HOLLOW,
    );
}

fn candlestick_stones(art: &mut Art) {
    for k in 0..6 {
        let a = TAU * k as f32 / 6.0;
        let out = Vec3::new(a.sin(), 0.0, -a.cos());
        cut(
            art,
            out * 0.0205 + Vec3::Y * 0.138,
            out,
            0.0062,
            0.005,
            6,
            LIGHT,
        );
    }
}

/// A tall wine goblet lying where it rolled: a deep flared bowl banded with
/// stones, a slim stem, a broad foot.
fn goblet(art: &mut Art) {
    upright(
        art,
        0.0,
        0.0,
        &[
            (0.0, 0.05),
            (0.005, 0.052),
            (0.011, 0.03),
            (0.022, 0.01),
            (0.06, 0.014),
            (0.07, 0.0075),
            (0.098, 0.0085),
            (0.108, 0.024),
            (0.125, 0.036),
            (0.16, 0.042),
            (0.212, 0.052),
            (0.212, 0.047),
            (0.165, 0.038),
            (0.13, 0.03),
        ],
        12,
        SILVER,
    );
    // Gilt bands either side of the stones.
    for (y, r) in [(0.144f32, 0.0402f32), (0.176, 0.0455)] {
        upright(
            art,
            0.0,
            0.0,
            &[
                (y - 0.0035, r - 0.0002),
                (y, r + 0.0025),
                (y + 0.0035, r + 0.0008),
            ],
            12,
            BRASS,
        );
    }
    // Its hollow, dark from the wine.
    disc(art, Vec3::Y * 0.1312, Vec3::Y, 0.0295, 10, OLD_BRASS);
}

fn goblet_stones(art: &mut Art) {
    for k in 0..8 {
        let a = TAU * (k as f32 + 0.5) / 8.0;
        let out = Vec3::new(a.sin(), 0.0, -a.cos());
        cut(
            art,
            out * 0.0425 + Vec3::Y * 0.16,
            out,
            0.0088,
            0.006,
            6,
            LIGHT,
        );
    }
}

/// A silver ewer for washing a lord's hands: a round belly, a slim neck, a
/// long lip, and a handle that rises over it.
fn ewer(art: &mut Art) {
    upright(
        art,
        0.0,
        0.0,
        &[
            (0.0, 0.036),
            (0.014, 0.024),
            (0.022, 0.018),
            (0.036, 0.034),
            (0.062, 0.054),
            (0.086, 0.057),
            (0.112, 0.046),
            (0.136, 0.025),
            (0.178, 0.02),
            (0.198, 0.028),
        ],
        12,
        SILVER,
    );
    upright(
        art,
        0.0,
        0.0,
        &[(0.148, 0.02), (0.153, 0.0245), (0.158, 0.02)],
        10,
        BRASS,
    );
    // The band round its belly.
    let n = 12;
    let grid: Vec<Vec<Node>> = [(0.092f32, 0.0572f32, 0.0f32), (0.066, 0.0562, 0.25)]
        .iter()
        .map(|&(y, r, t)| {
            (0..=n)
                .map(|k| {
                    let a = TAU * k as f32 / n as f32;
                    node(Vec3::new(r * a.cos(), y, -r * a.sin()), k as f32 / 3.0, t)
                })
                .collect()
        })
        .collect();
    art.smooth(60.0, |a| {
        sheet(a, &grid, Some(FILIGREE), |_, _| dyed(1.0, 0.76, 0.38))
    });
    art.smooth(60.0, |a| {
        // The lip, thrown forward to the viewer's right.
        a.sweep(
            &[
                (Vec3::new(-0.008, 0.166, 0.0), 0.013, 0.013),
                (Vec3::new(-0.026, 0.186, 0.0), 0.014, 0.0125),
                (Vec3::new(-0.05, 0.208, 0.0), 0.0085, 0.0095),
                (Vec3::new(-0.063, 0.214, 0.0), 0.0, 0.0),
            ],
            7,
            0.0,
            Vec3::Z,
            false,
            SILVER,
        );
        a.sweep(
            &[
                (Vec3::new(0.05, 0.076, 0.0), 0.0065, 0.0075),
                (Vec3::new(0.079, 0.092, 0.0), 0.0065, 0.0075),
                (Vec3::new(0.094, 0.135, 0.0), 0.006, 0.007),
                (Vec3::new(0.086, 0.19, 0.0), 0.006, 0.007),
                (Vec3::new(0.056, 0.226, 0.0), 0.006, 0.007),
                (Vec3::new(0.026, 0.218, 0.0), 0.0055, 0.0065),
                (Vec3::new(0.018, 0.196, 0.0), 0.005, 0.006),
            ],
            5,
            0.0,
            Vec3::Z,
            true,
            BRASS,
        );
    });
    bead(art, Vec3::new(0.057, 0.236, 0.0), 0.0105, BRASS);
    collet(
        art,
        Vec3::new(0.0, 0.079, -0.0555),
        Vec3::NEG_Z,
        0.0145,
        0.009,
        BRASS,
    );
}

fn ewer_stone(art: &mut Art) {
    cabochon(
        art,
        Vec3::new(0.0, 0.079, -0.063),
        0.0158,
        0.0158,
        0.0095,
        LIGHT,
    );
}

/// The circlet's front rises to a point; it is open behind.
fn on_circlet(a: f32) -> (Vec3, f32) {
    let front = (0.5 + 0.5 * a.cos()).powi(3);
    (
        Vec3::new(0.105 * a.sin(), 0.012, -0.092 * a.cos()),
        0.016 + 0.044 * front,
    )
}

/// A king's circlet for a plain day: a slim band of gold open at the back,
/// rising in front to a peak of leaves about one great stone, a smaller
/// either side.
fn circlet(art: &mut Art) {
    let half = 2.75;
    let n = 18;
    let row = |up: f32, out: f32, flip: bool| -> Vec<Node> {
        let mut row: Vec<Node> = (0..=n)
            .map(|k| {
                let a = half - 2.0 * half * k as f32 / n as f32;
                let (p, high) = on_circlet(a);
                let n = Vec3::new(p.x, 0.0, p.z).normalize();
                let lean = 0.006 * (high / 0.06) * up;
                node(
                    p + n * (out + lean) + Vec3::Y * (high * up - 0.012),
                    k as f32 * 0.3,
                    0.25 * (1.0 - up),
                )
            })
            .collect();
        if flip {
            row.reverse();
        }
        row
    };
    art.smooth(60.0, |a| {
        sheet(
            a,
            &[row(1.0, 0.003, false), row(0.0, 0.003, false)],
            Some(FILIGREE),
            |_, _| dyed(1.05, 0.78, 0.38),
        );
        sheet(
            a,
            &[row(1.0, 0.0, true), row(0.0, 0.0, true)],
            None,
            |_, _| OLD_BRASS,
        );
    });
    for up in [0.0, 1.0] {
        let path: Vec<(Vec3, f32, f32)> = row(up, 0.0015, false)
            .iter()
            .map(|n| (n.p, 0.0042, 0.0042))
            .collect();
        art.smooth(70.0, |a| a.sweep(&path, 3, 0.0, Vec3::Y, true, BRASS));
    }
    // Leaves standing up along the front, the tallest in the middle.
    for (a, long) in [
        (0.0f32, 0.034f32),
        (0.3, 0.026),
        (-0.3, 0.026),
        (0.62, 0.02),
        (-0.62, 0.02),
    ] {
        let (p, high) = on_circlet(a);
        let n = Vec3::new(p.x, 0.0, p.z).normalize();
        let foot = p + n * 0.007 + Vec3::Y * (high - 0.014);
        art.smooth(50.0, |art| {
            art.lathe(
                along(foot, foot + Vec3::Y * long + n * 0.005, 0.0095, 0.004),
                &[(0.0, 0.5), (0.4, 1.0), (1.0, 0.0)],
                4,
                0.0,
                BRASS,
            );
        });
    }
    for (a, r) in CIRCLET_STONES {
        let (at, n) = circlet_stone(a);
        collet(art, at - n * 0.004, n, 0.92 * r, 0.008, BRASS);
    }
}

const CIRCLET_STONES: [(f32, f32); 3] = [(0.0, 0.0165), (0.55, 0.0098), (-0.55, 0.0098)];

fn circlet_stone(a: f32) -> (Vec3, Vec3) {
    let (p, high) = on_circlet(a);
    let n = Vec3::new(p.x, 0.0, p.z).normalize();
    (p + n * 0.006 + Vec3::Y * (high * 0.5 - 0.012), n)
}

fn circlet_stones(art: &mut Art) {
    for (a, r) in CIRCLET_STONES {
        let (at, n) = circlet_stone(a);
        cut(art, at + n * 0.0035, n, r, 0.009, 8, LIGHT);
    }
}
