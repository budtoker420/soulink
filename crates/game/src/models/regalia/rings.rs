//! Rings, many times bigger than life so that they can be seen: each is
//! modelled as it is drawn, its hoop to the viewer and its bezel at the top,
//! and lies on the side of its hoop.

use super::bench::*;
use super::*;
use crate::textures::regalia::{RUNES, Stroke};

/// From in front of the stone and over it, the picture turned so that the
/// stone is at the top.
const HELD_UP: IconView = IconView::new(24.0, 46.0, 180.0);

/// A ring's hoop, to the middle of its metal.
const R: f32 = 0.05;

pub(super) fn work(base: Base) -> Work {
    match base {
        Base::Band => Work::new(band, Pose::Ring, IconView::new(20.0, 40.0, 180.0)).lit(band_lines),
        Base::Signet => {
            Work::new(signet, Pose::Ring, IconView::new(22.0, 36.0, 180.0)).lit(signet_device)
        }
        Base::Seal => {
            Work::new(seal, Pose::Ring, IconView::new(26.0, 36.0, 180.0)).lit(seal_device)
        }
        Base::Loop => Work::new(wire, Pose::Ring, HELD_UP).lit(wire_bead),
        Base::Coil => Work::new(coil, Pose::Ring, IconView::new(20.0, 48.0, 180.0)).lit(coil_eyes),
        Base::ClawRing => {
            Work::new(claw, Pose::Ring, IconView::new(10.0, 62.0, 180.0)).lit(claw_stone)
        }
        Base::Knuckle => {
            Work::new(knuckle, Pose::Ring, IconView::new(16.0, 44.0, 180.0)).lit(knuckle_stone)
        }
        _ => Work::new(ring, Pose::Ring, HELD_UP).lit(ring_stone),
    }
}

/// The plain ring: a gold hoop, a cut stone standing up in four claws.
fn ring(art: &mut Art) {
    finger_hoop(art, R, 0.0072, 0.0062, 6, BRASS);
    let at = Vec3::Y * (R + 0.003);
    art.smooth(50.0, |a| {
        a.lathe(
            stem(at, Vec3::Y),
            &[
                (0.0, 0.0075),
                (0.009, 0.0095),
                (0.014, 0.016),
                (0.018, 0.0165),
            ],
            8,
            PI / 8.0,
            BRASS,
        );
    });
    for k in 0..4 {
        let a = TAU * (k as f32 + 0.5) / 4.0;
        let out = Vec3::new(a.sin(), 0.0, a.cos());
        art.beam(
            at + out * 0.012 + Vec3::Y * 0.009,
            at + out * 0.0195 + Vec3::Y * 0.031,
            Vec2::splat(0.0028),
            Vec2::splat(0.0022),
            BRASS,
        );
    }
}

fn ring_stone(art: &mut Art) {
    art.lathe(
        stem(Vec3::Y * (R + 0.017), Vec3::Y),
        &[(0.0, 0.009), (0.011, 0.0205), (0.021, 0.0125)],
        8,
        PI / 8.0,
        LIGHT,
    );
}

/// The band's outer face and half its width.
const BAND: (f32, f32) = (R + 0.004, 0.0185);

/// A broad flat band of silver with runes cut all the way round it between
/// two raised edges.
fn band(art: &mut Art) {
    let (out, half) = BAND;
    let n = 24;
    let ring_at = |r: f32, z: f32, k: usize| {
        let a = TAU * k as f32 / n as f32;
        Vec3::new(r * a.sin(), r * a.cos(), z)
    };
    // The face, looked at from outside: round it one way, and its width
    // the other.
    let grid: Vec<Vec<Node>> = [-half, half]
        .iter()
        .map(|&z| {
            (0..=n)
                .rev()
                .map(|k| node(ring_at(out, z, k), 0.5 + 0.5 * z / half, k as f32 / 12.0))
                .collect()
        })
        .collect();
    art.smooth(60.0, |a| {
        sheet(a, &grid, Some(RUNES), |_, _| dyed(0.33, 0.34, 0.36));
        // The inside of it.
        let inner = R - 0.004;
        let grid: Vec<Vec<Node>> = [-half, half]
            .iter()
            .map(|&z| {
                (0..=n)
                    .map(|k| node(ring_at(inner, z, k), 0.0, 0.0))
                    .collect()
            })
            .collect();
        sheet(a, &grid, None, |_, _| TARNISHED);
    });
    for z in [-half, half] {
        let path: Vec<(Vec3, f32, f32)> = (0..n)
            .map(|k| (ring_at(R + 0.0012, z, k), 0.0062, 0.0042))
            .collect();
        art.smooth(60.0, |a| hoop_of(a, &path, 4, PI / 4.0, Vec3::Z, SILVER));
    }
}

/// Two hair lines of light inside its edges.
fn band_lines(art: &mut Art) {
    let (out, half) = BAND;
    // Round the front of it, from side to side of the finger.
    let n = 12;
    let at = |z: f32, k: usize| {
        let a = 1.5 * (2.0 * k as f32 / n as f32 - 1.0);
        let r = out + 0.0009;
        Vec3::new(r * a.sin(), r * a.cos(), z)
    };
    art.smooth(80.0, |art| {
        for s in [-1.0f32, 1.0] {
            let (z0, z1) = (s * half * 0.66 - 0.0014, s * half * 0.66 + 0.0014);
            for k in 0..n {
                art.quad([at(z0, k), at(z1, k), at(z1, k + 1), at(z0, k + 1)], LIGHT);
            }
        }
    });
}

/// How high the signet's face stands, and its half width and depth.
const SIGNET: (f32, f32, f32) = (R + 0.021, 0.027, 0.021);

/// An oval disc laid on the top of a ring, thickening down into its hoop.
fn face_up(art: &mut Art, high: f32, rx: f32, rz: f32, deep: f32, m: Mat) {
    let xf = Affine3A::from_mat3_translation(
        Mat3::from_cols(Vec3::X * rx, Vec3::Y, Vec3::Z * rz),
        Vec3::Y * high,
    );
    art.smooth(45.0, |a| {
        a.lathe(
            xf,
            &[
                (-deep, 0.45),
                (-0.4 * deep, 0.8),
                (-0.0045, 1.0),
                (0.0, 0.94),
                (-0.002, 0.84),
            ],
            16,
            0.0,
            m,
        );
    });
}

/// A gentleman's signet: heavy gold, its shoulders swelling up to a broad
/// oval face with his device cut in it.
fn signet(art: &mut Art) {
    let path: Vec<(Vec3, f32, f32)> = (0..20)
        .map(|k| {
            let a = TAU * k as f32 / 20.0;
            let swell = (0.5 + 0.5 * a.cos()).powi(2);
            (
                Vec3::new(R * a.sin(), R * a.cos(), 0.0),
                0.006 + 0.006 * swell,
                0.0072 + 0.0085 * swell,
            )
        })
        .collect();
    art.smooth(60.0, |a| hoop_of(a, &path, 6, 0.0, Vec3::Z, BRASS));
    let (high, rx, rz) = SIGNET;
    face_up(art, high, rx, rz, 0.018, BRASS);
}

/// Strokes of light on the top of a ring's bezel at `high`: each from (x,
/// z) to (x, z).
fn on_top(art: &mut Art, high: f32, half: f32, lines: &[Stroke]) {
    for &(a, b) in lines {
        let (a, b) = (Vec2::from(a), Vec2::from(b));
        let d = (b - a).normalize() * half;
        let n = d.perp();
        up_quad(
            art,
            [a - d - n, b + d - n, b + d + n, a - d + n].map(|p| Vec3::new(p.x, high, p.y)),
            LIGHT,
        );
    }
}

/// A sickle moon and three stars.
fn signet_device(art: &mut Art) {
    let high = SIGNET.0 - 0.0005;
    let arc: Vec<(f32, f32)> = (0..=6)
        .map(|k| {
            let a = -2.1 + 4.2 * k as f32 / 6.0;
            (-0.003 + 0.0125 * a.cos(), 0.0125 * a.sin())
        })
        .collect();
    let lines: Vec<((f32, f32), (f32, f32))> = arc.windows(2).map(|w| (w[0], w[1])).collect();
    on_top(art, high, 0.0019, &lines);
    for (x, z) in [(-0.0125, 0.0), (-0.004, 0.0055), (-0.004, -0.0055)] {
        on_top(art, high, 0.0017, &[((x - 0.0008, z), (x + 0.0008, z))]);
    }
}

/// The height of the seal's face and half its breadth.
const SEAL: (f32, f32) = (R + 0.036, 0.022);

/// A seal to press in wax: a tall stepped eight-sided stamp of dark stone
/// in bronze, on a square-cut hoop.
fn seal(art: &mut Art) {
    let path: Vec<(Vec3, f32, f32)> = (0..12)
        .map(|k| {
            let a = TAU * (k as f32 + 0.5) / 12.0;
            (Vec3::new(R * a.sin(), R * a.cos(), 0.0), 0.0085, 0.0125)
        })
        .collect();
    // Faceted, not rounded: it was cut with a file.
    hoop_of(art, &path, 4, PI / 4.0, Vec3::Z, BRONZE);
    let (high, half) = SEAL;
    let turn = PI / 8.0;
    for (y0, r0, y1, r1, m) in [
        (R, 0.017, R + 0.008, 0.02, BRONZE),
        (R + 0.008, 0.0265, R + 0.014, 0.0265, BRONZE),
        (R + 0.014, 0.0205, high - 0.006, half, BRONZE),
        (
            high - 0.006,
            half + 0.0035,
            high - 0.001,
            half + 0.0035,
            BRONZE,
        ),
        (
            high - 0.001,
            half,
            high,
            half - 0.0015,
            Mat::new(layer::PLAIN, 0.11, 0.1, 0.1),
        ),
    ] {
        art.lathe(Affine3A::IDENTITY, &[(y0, r0), (y1, r1)], 8, turn, m);
    }
    for s in [1.0f32, -1.0] {
        bead(art, Vec3::new(s * 0.021, R + 0.002, 0.0), 0.0095, BRONZE);
    }
}

/// A key's wards in a square: what it prints.
fn seal_device(art: &mut Art) {
    let high = SEAL.0 + 0.0009;
    let e = 0.0115;
    on_top(
        art,
        high,
        0.0017,
        &[
            ((-e, -e), (e, -e)),
            ((e, -e), (e, e)),
            ((e, e), (-e, e)),
            ((-e, e), (-e, -e)),
            ((0.0, -e), (0.0, 0.004)),
            ((-0.0055, 0.004), (0.0055, 0.004)),
        ],
    );
}

/// The wire loop's bead.
const PEARL: Vec3 = Vec3::new(0.0, R + 0.012, 0.0);

/// The poorest ring there is: two strands of wire twisted together and bent
/// round, their ends wound about one small bead.
fn wire(art: &mut Art) {
    let n = 34;
    for strand in 0..2 {
        let path: Vec<(Vec3, f32, f32)> = (0..n)
            .map(|k| {
                let a = TAU * k as f32 / n as f32;
                let w = a * 9.0 + PI * strand as f32;
                let r = R + 0.0036 * w.cos();
                (
                    Vec3::new(r * a.sin(), r * a.cos(), 0.0036 * w.sin()),
                    0.0032,
                    0.0032,
                )
            })
            .collect();
        art.smooth(80.0, |a| {
            hoop_of(
                a,
                &path,
                3,
                0.0,
                Vec3::Z,
                if strand == 0 { BRONZE } else { BRASS },
            );
        });
    }
    // The two ends, wound round the bead and out.
    for s in [1.0f32, -1.0] {
        cord(
            art,
            &[
                PEARL + Vec3::new(s * 0.026, -0.014, 0.0),
                PEARL + Vec3::new(s * 0.016, -0.002, s * 0.006),
                PEARL + Vec3::new(s * 0.006, 0.006, s * 0.0115),
                PEARL + Vec3::new(-s * 0.01, 0.007, s * 0.007),
            ],
            0.0028,
            4,
            BRASS,
        );
    }
}

fn wire_bead(art: &mut Art) {
    art.smooth(80.0, |a| a.ball(PEARL, Vec3::splat(0.0118), 8, 5, LIGHT));
}

/// Where the coiled snake's head lies.
const SNAKE: Vec3 = Vec3::new(0.012, R + 0.014, -0.022);

/// A snake of dark bronze wound two and a half times round the finger, its
/// head lifted from the coil and its tail drawn out fine.
fn coil(art: &mut Art) {
    let n = 46;
    let mut path: Vec<(Vec3, f32, f32)> = (0..=n)
        .map(|k| {
            let v = k as f32 / n as f32;
            let a = -0.35 - TAU * 2.35 * v;
            let r = 0.0066 * (1.0 - v).powf(0.45) + 0.0006;
            let wave = 0.0025 * (a * 3.0).sin();
            (
                Vec3::new(R * a.sin(), R * a.cos(), -0.017 + 0.036 * v + wave),
                r,
                r,
            )
        })
        .collect();
    // The neck, up and forward to the head.
    path.insert(0, (Vec3::new(-0.002, R + 0.0055, -0.0195), 0.006, 0.006));
    path.insert(0, (SNAKE + Vec3::new(-0.006, -0.002, 0.0), 0.0065, 0.006));
    let scales = Mat::new(layer::STEEL, 0.4, 0.42, 0.24);
    art.smooth(80.0, |a| {
        a.sweep(&path, 4, PI / 4.0, Vec3::Z, false, scales)
    });
    art.smooth(70.0, |a| {
        a.sweep(
            &[
                (SNAKE + Vec3::new(-0.008, -0.002, 0.0), 0.005, 0.006),
                (SNAKE, 0.008, 0.0115),
                (SNAKE + Vec3::new(0.012, -0.001, 0.0), 0.006, 0.0085),
                (SNAKE + Vec3::new(0.022, -0.005, 0.0), 0.0, 0.0),
            ],
            6,
            0.0,
            Vec3::Z,
            true,
            scales,
        );
    });
}

fn coil_eyes(art: &mut Art) {
    art.smooth(80.0, |art| {
        for s in [1.0f32, -1.0] {
            art.ball(
                SNAKE + Vec3::new(0.0055, 0.0055, s * 0.007),
                Vec3::splat(0.0038),
                6,
                3,
                LIGHT,
            );
        }
    });
}

/// Where the claw's stone is set.
const TALON: Vec3 = Vec3::new(0.0, R + 0.006, -0.012);

/// A ring for a hand that means harm: a talon of black horn as long as the
/// finger, set in a silver sheath on the hoop and curving over.
fn claw(art: &mut Art) {
    finger_hoop(art, R * 0.9, 0.0105, 0.0065, 6, TARNISHED);
    let horn = Mat::new(layer::BONE, 0.3, 0.25, 0.21);
    let root = Vec3::Y * (R * 0.9);
    art.smooth(60.0, |a| {
        a.sweep(
            &[
                (root + Vec3::new(0.012, -0.006, 0.0), 0.01, 0.0105),
                (root + Vec3::new(0.004, 0.012, 0.0), 0.0175, 0.0155),
                (root + Vec3::new(-0.003, 0.026, 0.0), 0.018, 0.0155),
                (root + Vec3::new(-0.0065, 0.036, 0.0), 0.0165, 0.0145),
            ],
            8,
            0.0,
            Vec3::Z,
            true,
            SILVER,
        );
        a.sweep(
            &[
                (root + Vec3::new(-0.005, 0.03, 0.0), 0.0142, 0.0125),
                (root + Vec3::new(-0.009, 0.052, 0.0), 0.0135, 0.0115),
                (root + Vec3::new(-0.005, 0.078, 0.0), 0.0108, 0.009),
                (root + Vec3::new(0.01, 0.1, 0.0), 0.0068, 0.0055),
                (root + Vec3::new(0.034, 0.114, 0.0), 0.0, 0.0),
            ],
            8,
            0.0,
            Vec3::Z,
            false,
            horn,
        );
    });
    // Bound at the lip of the sheath.
    art.smooth(60.0, |a| {
        a.sweep(
            &[
                (root + Vec3::new(-0.0055, 0.032, 0.0), 0.0185, 0.0165),
                (root + Vec3::new(-0.0072, 0.039, 0.0), 0.0175, 0.0155),
            ],
            8,
            0.0,
            Vec3::Z,
            true,
            BRASS,
        );
    });
}

fn claw_stone(art: &mut Art) {
    cabochon(
        art,
        TALON + Vec3::new(0.002, 0.012, -0.002),
        0.0095,
        0.0125,
        0.0085,
        LIGHT,
    );
}

/// Half the span between the knuckle ring's two hoops.
const PAIR: f32 = 0.031;

/// A plate over two fingers at once: two iron hoops joined by a heavy bar,
/// a spike at each end of it and a stone between.
fn knuckle(art: &mut Art) {
    for x in [PAIR, -PAIR] {
        art.transformed(Affine3A::from_translation(Vec3::X * x), |a| {
            let path: Vec<(Vec3, f32, f32)> = (0..14)
                .map(|k| {
                    let a = TAU * k as f32 / 14.0;
                    (
                        Vec3::new(0.0285 * a.sin(), 0.0285 * a.cos(), 0.0),
                        0.0062,
                        0.0092,
                    )
                })
                .collect();
            a.smooth(60.0, |a| hoop_of(a, &path, 5, 0.0, Vec3::Z, IRON));
        });
    }
    let y = 0.032;
    art.taper(
        Affine3A::from_translation(Vec3::Y * y),
        0.0,
        Vec2::new(0.066, 0.0125),
        0.013,
        Vec2::new(0.058, 0.0095),
        STEEL,
    );
    for x in [0.047, 0.023, -0.023, -0.047] {
        art.lathe(
            stem(Vec3::new(x, y + 0.011, 0.0), Vec3::Y),
            &[(0.0, 0.0105), (0.005, 0.009), (0.026, 0.0)],
            4,
            PI / 4.0,
            STEEL,
        );
    }
    collet(
        art,
        Vec3::new(0.0, y + 0.01, 0.0),
        Vec3::Y,
        0.0085,
        0.01,
        BRASS,
    );
}

fn knuckle_stone(art: &mut Art) {
    cut(
        art,
        Vec3::new(0.0, 0.0505, 0.0),
        Vec3::Y,
        0.0098,
        0.0085,
        8,
        LIGHT,
    );
}
