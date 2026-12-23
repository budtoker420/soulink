//! What breaks rather than cuts: the maces and clubs, and the two-handed
//! hammers.

use super::{
    daggers::{collar, gems, uncapped, written},
    *,
};
use crate::textures::arsenal::{ENDGRAIN, HOOPED, STONE};

/// A one-handed haft with an iron pommel, bound for the hand, up to `top`.
fn haft(art: &mut Art, top: f32, wood: Mat) {
    let metal = art.fitting(HEAD);
    art.smooth(70.0, |a| {
        a.ball(
            Vec3::new(0.0, -0.082, 0.0),
            Vec3::new(0.0215, 0.019, 0.0215),
            8,
            4,
            metal,
        );
    });
    uncapped(art, |a| {
        bound_grip(
            a,
            ID,
            &[(-0.07, 0.015), (0.0, 0.0165), (0.062, 0.015)],
            8,
            SWORD_GRIP,
        )
    });
    turned(art, ID, &[(0.06, 0.0148), (top, 0.0138)], false, wood);
}

/// A two-handed haft, a little deeper than it is wide, from an iron butt
/// up to `top`.
fn long_haft(art: &mut Art, top: f32, wood: Mat) -> Affine3A {
    let oval = Affine3A::from_scale(Vec3::new(1.0, 1.0, 1.2));
    butt(art, oval, -0.212, 0.0178);
    turned(art, oval, &[(-0.185, 0.0178), (top, 0.0162)], false, wood);
    grip(art, oval, -0.075, 0.075, 0.0192);
    oval
}

/// Up the Y axis, laid along Z through `c`: for heads modelled upright and
/// laid across their hafts, their tops behind.
fn crosswise(c: Vec3) -> Affine3A {
    Affine3A::from_translation(c) * Affine3A::from_rotation_x(PI / 2.0)
}

/// A ball of iron at `c`, spiked all over: `high` out to the points.
fn spiked_ball(art: &mut Art, c: Vec3, r: f32, high: f32, rings: &[(f32, usize)]) {
    art.smooth(70.0, |a| a.ball(c, Vec3::splat(r), 8, 5, HEAD));
    for &(tilt, n) in rings {
        let tilt = tilt.to_radians();
        for k in 0..n {
            // Rings are turned half a step from each other.
            let a = TAU * (k as f32 + if tilt.abs() < 0.1 { 0.0 } else { 0.5 }) / n as f32;
            let out = Vec3::new(tilt.cos() * a.sin(), tilt.sin(), -tilt.cos() * a.cos());
            spike(
                art,
                c + out * r * 0.9,
                c + out * high,
                0.24 * r + 0.001,
                GREY,
            );
        }
    }
}

/// A morningstar: a ball of iron stuck all over with spikes, on a short
/// haft. About 0.6 long.
pub(super) fn morningstar(art: &mut Art) {
    let metal = art.fitting(HEAD);
    haft(art, 0.36, HAFT);
    art.smooth(50.0, |a| {
        a.revolve(
            ID,
            &[
                (0.3175, 0.0145),
                (0.325, 0.0205),
                (0.352, 0.0185),
                (0.37, 0.023),
            ],
            8,
            PI / 8.0,
            false,
            metal,
        );
    });
    let c = Vec3::Y * 0.41;
    spiked_ball(
        art,
        c,
        0.0575,
        0.098,
        &[(90.0, 1), (45.0, 4), (0.0, 8), (-42.0, 4)],
    );
    gems(art, 0.0, 0.339, 0.0072);
    written(art, &[(0.0, 0.07), (0.0, 0.305)], 0.0098, 8);
}

/// A flail: a haft shod in iron, a chain over its end, and a spiked ball
/// hanging in front. About 0.55 long.
pub(super) fn flail(art: &mut Art) {
    let metal = art.fitting(HEAD);
    haft(art, 0.375, OAK);
    art.smooth(45.0, |a| {
        a.revolve(
            ID,
            &[
                (0.3, 0.0165),
                (0.306, 0.0185),
                (0.372, 0.0195),
                (0.386, 0.016),
                (0.392, 0.0),
            ],
            8,
            PI / 8.0,
            false,
            metal,
        );
    });
    // The eye in its cap, and four links down to the ball.
    link(
        art,
        Vec3::new(0.0, 0.4, 0.0),
        Vec3::Y,
        true,
        Vec2::new(0.0125, 0.014),
        (0.0042, 6),
        HEAD,
    );
    let hang = [
        (0.418f32, -0.012f32),
        (0.426, -0.05),
        (0.392, -0.083),
        (0.331, -0.094),
    ];
    for (i, w) in hang.windows(2).enumerate() {
        let (a, b) = (
            Vec3::new(0.0, w[0].0, w[0].1),
            Vec3::new(0.0, w[1].0, w[1].1),
        );
        let d = (b - a).normalize();
        let long = 0.5 * (b - a).length() + 0.0045;
        link(
            art,
            (a + b) / 2.0,
            d,
            i % 2 == 0,
            Vec2::new(0.0098, long),
            (0.0036, 6),
            GREY,
        );
    }
    let c = Vec3::new(0.0, 0.283, -0.095);
    spiked_ball(
        art,
        c,
        0.0425,
        0.064,
        &[(45.0, 4), (0.0, 6), (-45.0, 4), (-90.0, 1)],
    );
    gems(art, 0.0, 0.339, 0.0076);
    written(art, &[(0.0, 0.07), (0.0, 0.29)], 0.0098, 8);
}

/// A club: a limb of a tree with the bark still on its head, an iron hoop
/// to keep it from splitting and long nails driven through it. About 0.62
/// long.
pub(super) fn club(art: &mut Art) {
    let metal = art.fitting(HEAD);
    let path: Vec<_> = [
        (-0.108, 0.0, 0.002, 0.0, 0.0),
        (-0.106, 0.0, 0.002, 0.0155, 0.0165),
        (-0.088, 0.0, 0.001, 0.0195, 0.0205),
        (-0.05, 0.0, 0.0, 0.0152, 0.0158),
        (0.07, 0.0, 0.0, 0.0162, 0.0168),
        (0.17, 0.002, 0.003, 0.0215, 0.0235),
        (0.26, 0.002, 0.0, 0.032, 0.0345),
        (0.36, 0.0, -0.005, 0.0425, 0.0465),
        (0.44, 0.001, -0.007, 0.047, 0.0525),
        (0.495, 0.0, -0.007, 0.0405, 0.044),
        (0.516, 0.0, -0.007, 0.0225, 0.0245),
        (0.52, 0.0, -0.007, 0.0, 0.0),
    ]
    .into_iter()
    .map(|(y, x, z, rx, rz)| (Vec3::new(x, y, z), rx, rz))
    .collect();
    barked(
        art,
        &path,
        10,
        Mat {
            tint: Vec3::new(1.15, 1.1, 1.08),
            ..OWN
        },
    );
    grip(art, ID, -0.066, 0.066, 0.0185);
    hooped(
        art,
        Affine3A::from_scale(Vec3::new(1.0, 1.0, 1.08)),
        0.292,
        0.322,
        0.0435,
        metal,
    );
    // Nails, each through and out at its own slant.
    for (deg, y, tilt) in [
        (0.0f32, 0.462f32, 14.0f32),
        (8.0, 0.366, -6.0),
        (62.0, 0.42, 8.0),
        (118.0, 0.47, 16.0),
        (112.0, 0.36, 0.0),
        (178.0, 0.405, -4.0),
        (186.0, 0.482, 26.0),
        (242.0, 0.36, 4.0),
        (250.0, 0.462, 14.0),
        (305.0, 0.408, 6.0),
    ] {
        let (a, tilt) = (deg.to_radians(), tilt.to_radians());
        let out = Vec3::new(tilt.cos() * a.sin(), tilt.sin(), -tilt.cos() * a.cos());
        let c = Vec3::new(0.0, y, -0.006) + out * 0.036;
        spike(art, c, c + out * 0.054, 0.0082, GREY);
    }
    gems(art, 0.0, 0.307, 0.0102);
    written(art, &[(0.002, 0.074), (0.002, 0.278)], 0.0125, 5);
}

/// A cudgel: a blackthorn stick, crooked and studded with the stumps of
/// its thorns, its root left on for a knob, with a thong for the wrist.
/// About 0.52 long.
pub(super) fn cudgel(art: &mut Art) {
    let metal = art.fitting(HEAD);
    let thorn = Mat {
        tint: Vec3::new(0.72, 0.56, 0.52),
        ..OWN
    };
    let path: Vec<_> = [
        (-0.1, 0.0, 0.0, 0.0),
        (-0.097, 0.0, 0.0145, 0.0145),
        (-0.06, 0.0, 0.0148, 0.0148),
        (0.07, 0.0, 0.0142, 0.0142),
        (0.15, 0.009, 0.0145, 0.0152),
        (0.24, -0.006, 0.0158, 0.0158),
        (0.325, 0.004, 0.0182, 0.0188),
        (0.352, 0.0, 0.0245, 0.026),
        (0.382, -0.014, 0.041, 0.0475),
        (0.415, -0.02, 0.0435, 0.051),
        (0.444, -0.02, 0.031, 0.0375),
        (0.456, -0.02, 0.0, 0.0),
    ]
    .into_iter()
    .map(|(y, z, rx, rz)| (Vec3::new(0.0, y, z), rx, rz))
    .collect();
    barked(art, &path, 8, thorn);
    grip(art, ID, -0.062, 0.062, 0.0168);
    // Stumps where the thorns were cut away, and warts on the root.
    for (deg, y, z, r, long) in [
        (185.0f32, 0.14f32, 0.008f32, 0.0085f32, 0.029f32),
        (10.0, 0.215, -0.002, 0.0085, 0.032),
        (170.0, 0.29, 0.0, 0.009, 0.032),
        (90.0, 0.25, -0.004, 0.0075, 0.027),
        (270.0, 0.18, 0.004, 0.0075, 0.027),
        (20.0, 0.415, -0.04, 0.0165, 0.042),
        (200.0, 0.4, 0.0, 0.0165, 0.046),
        (100.0, 0.425, -0.02, 0.0155, 0.052),
    ] {
        let a = deg.to_radians();
        let c = Vec3::new(0.0, y, z);
        let out = Vec3::new(a.sin(), 0.32, -a.cos());
        art.smooth(70.0, |art| {
            art.limb(
                c,
                c + out * long,
                r,
                0.5 * r,
                5,
                Mat::new(layer::WOOD, 0.5, 0.38, 0.36),
            );
        });
    }
    // The thong, looped through the butt.
    let loops: Vec<_> = [
        (-0.078, 0.014),
        (-0.1, 0.036),
        (-0.13, 0.042),
        (-0.152, 0.024),
        (-0.142, 0.004),
        (-0.1, 0.0),
    ]
    .into_iter()
    .map(|(y, z)| (Vec3::new(0.0, y, z), 0.0042, 0.0022))
    .collect();
    art.smooth(80.0, |a| {
        a.sweep(&loops, 4, 0.0, Vec3::X, false, SWORD_GRIP)
    });
    // A better one is shod under its knob, and there its stone is.
    let neck = Affine3A::from_translation(Vec3::new(0.0, 0.0, 0.002));
    collar(art, neck, 0.314, 0.338, 0.0222, metal);
    gems(art, 0.002, 0.326, 0.0072);
    written(
        art,
        &[(0.001, 0.07), (0.008, 0.145), (0.007, 0.166)],
        0.0085,
        3,
    );
}

/// A smith's hammer: a square face in front, a wedge of a peen behind, on
/// a plain waisted haft with its wedge showing. About 0.53 long.
pub(super) fn hammer(art: &mut Art) {
    let metal = art.fitting(HEAD);
    let ash = Mat::new(layer::WOOD, 0.95, 0.86, 0.78);
    let oval = Affine3A::from_scale(Vec3::new(0.85, 1.0, 1.2));
    turned(
        art,
        oval,
        &[
            (-0.105, 0.0),
            (-0.102, 0.0135),
            (-0.085, 0.0195),
            (-0.05, 0.0165),
            (0.1, 0.0168),
            (0.24, 0.0135),
            (0.42, 0.0155),
        ],
        false,
        ash,
    );
    art.taper(
        oval,
        0.415,
        Vec2::new(0.013, 0.014),
        0.428,
        Vec2::new(0.0125, 0.0135),
        ash,
    );
    grip(art, oval, -0.062, 0.062, 0.0188);
    let y = 0.378;
    art.taper(
        ID,
        0.342,
        Vec2::new(0.0275, 0.0315),
        0.414,
        Vec2::new(0.0275, 0.0315),
        metal,
    );
    // The neck, and the face with its edges broken.
    let fore = |z0: f32, h0: Vec2, z1: f32, h1: Vec2, art: &mut Art, m: Mat| {
        art.taper(
            along(Vec3::new(0.0, y, z0), Vec3::new(0.0, y, z1), 1.0, 1.0),
            0.0,
            h0,
            1.0,
            h1,
            m,
        );
    };
    fore(
        -0.03,
        Vec2::new(0.024, 0.031),
        -0.052,
        Vec2::new(0.022, 0.029),
        art,
        HEAD,
    );
    fore(
        -0.05,
        Vec2::new(0.0305, 0.038),
        -0.092,
        Vec2::new(0.0315, 0.039),
        art,
        HEAD,
    );
    fore(
        -0.092,
        Vec2::new(0.0315, 0.039),
        -0.099,
        Vec2::new(0.026, 0.033),
        art,
        GREY,
    );
    // The peen, drawn down to a blunt line across the haft.
    fore(
        0.03,
        Vec2::new(0.0275, 0.034),
        0.1,
        Vec2::new(0.0265, 0.0065),
        art,
        HEAD,
    );
    fore(
        0.1,
        Vec2::new(0.0265, 0.0065),
        0.106,
        Vec2::new(0.0245, 0.0035),
        art,
        GREY,
    );
    gems(art, 0.0, 0.378, 0.0105);
    written(art, &[(0.0, 0.07), (0.0, 0.33)], 0.0105, 8);
}

/// A maul: a block of dressed stone strapped to the end of a beam with iron
/// and wedged there. About 0.93 long.
pub(super) fn maul(art: &mut Art) {
    let metal = art.fitting(HEAD);
    let oval = long_haft(art, 0.63, OAK);
    let c = Vec3::new(0.0, 0.565, -0.01);
    let rough = Mat {
        tint: Vec3::new(0.86, 0.88, 0.94),
        ..OWN
    };
    // The stone, its edges knocked off, each of its six sides the painted
    // face.
    let (hx, hy, hz) = (0.066f32, 0.066f32, 0.112f32);
    let b = 0.014;
    let ring = |z: f32, k: f32| -> [Vec3; 8] {
        let (x, y) = (hx - k, hy - k);
        [
            (x, y - b),
            (x - b, y),
            (b - x, y),
            (-x, y - b),
            (-x, b - y),
            (b - x, -y),
            (x - b, -y),
            (x, b - y),
        ]
        .map(|(x, y)| c + Vec3::new(x, y, z))
    };
    let rings = [
        ring(-hz, b),
        ring(b - hz, 0.0),
        ring(hz - b, 0.0),
        ring(hz, b),
    ];
    let first = art.mesh.vertices.len();
    let m = Mat {
        layer: layer::ARSENAL,
        ..rough
    };
    for w in rings.windows(2) {
        for k in 0..8 {
            let j = (k + 1) % 8;
            art.quad([w[0][k], w[0][j], w[1][j], w[1][k]], m);
        }
    }
    for k in 1..7 {
        art.tri(rings[0][0], rings[0][k + 1], rings[0][k], m);
        art.tri(rings[3][0], rings[3][k], rings[3][k + 1], m);
    }
    for v in &mut art.mesh.vertices[first..] {
        let (p, n) = (Vec3::from(v.position) - c, Vec3::from(v.normal).abs());
        let (s, t) = if n.x > 0.6 {
            (p.z / hz, p.y / hy)
        } else if n.y > 0.6 {
            (p.z / hz, p.x / hx)
        } else {
            (p.x / hx, p.y / hy)
        };
        v.uv = STONE.uv(0.5 + 0.5 * s, 0.5 - 0.5 * t);
    }
    // Two straps round it, a collar under it and a wedge over it.
    for z in [-0.052, 0.036] {
        let at = c + Vec3::Z * z;
        art.cuboid(at, Vec3::new(hx + 0.0045, hy + 0.0045, 0.0125), metal);
    }
    hooped(art, oval, 0.47, 0.5, 0.0235, metal);
    langets(art, 0.36, 0.5, 0.0175);
    art.cuboid(
        Vec3::new(0.0, 0.638, 0.0),
        Vec3::new(0.013, 0.01, 0.022),
        OAK,
    );
    gems(art, 0.0, 0.485, 0.0112);
    written(art, &[(0.0, 0.083), (0.0, 0.345)], 0.0118, 8);
}

/// A sledge: a quarryman's hammer, a long eight-sided bar of iron with the
/// same bright face at both ends, on a plain ash haft. About 0.83 long.
pub(super) fn sledge(art: &mut Art) {
    let metal = art.fitting(HEAD);
    let ash = Mat::new(layer::WOOD, 0.95, 0.86, 0.78);
    let oval = Affine3A::from_scale(Vec3::new(0.95, 1.0, 1.25));
    turned(
        art,
        oval,
        &[
            (-0.215, 0.0),
            (-0.212, 0.014),
            (-0.196, 0.0205),
            (-0.16, 0.0178),
            (0.4, 0.0162),
            (0.6, 0.0178),
        ],
        false,
        ash,
    );
    art.taper(
        oval,
        0.595,
        Vec2::new(0.0145, 0.0155),
        0.612,
        Vec2::new(0.0135, 0.0145),
        ash,
    );
    grip(art, oval, -0.075, 0.075, 0.0194);
    let c = crosswise(Vec3::new(0.0, 0.558, 0.0));
    art.revolve(
        c,
        &[
            (-0.128, 0.0375),
            (-0.122, 0.044),
            (-0.05, 0.0425),
            (-0.034, 0.038),
            (0.034, 0.038),
            (0.05, 0.0425),
            (0.122, 0.044),
            (0.128, 0.0375),
        ],
        8,
        PI / 8.0,
        false,
        HEAD,
    );
    // The faces, beaten bright.
    let bright = Mat::new(layer::STEEL, 0.62, 0.62, 0.66);
    for s in [-1.0f32, 1.0] {
        let (a, b) = (
            Vec3::new(0.0, 0.558, 0.12 * s),
            Vec3::new(0.0, 0.558, 0.13 * s),
        );
        art.limb(a, b, 0.0385, 0.0355, 8, bright);
    }
    art.cuboid(
        Vec3::new(0.0, 0.558, 0.0),
        Vec3::new(0.0395, 0.043, 0.031),
        metal,
    );
    collar(art, oval, 0.484, 0.504, 0.0212, metal);
    gems(art, 0.0, 0.558, 0.0128);
    written(art, &[(0.0, 0.083), (0.0, 0.47)], 0.0118, 9);
}

/// A mallet: a tent-pitcher's great drum of wood, hooped with iron at both
/// ends, on a haft through its middle. About 0.85 long.
pub(super) fn mallet(art: &mut Art) {
    let metal = art.fitting(HEAD);
    let oval = long_haft(art, 0.645, HAFT);
    let c = Vec3::new(0.0, 0.55, 0.0);
    let (r, half) = (0.076f32, 0.132f32);
    let at = |z: f32, r: f32| (c + Vec3::Z * z, r, r);
    skinned(
        art,
        &[
            at(-half, 0.95 * r),
            at(0.02 - half, r),
            at(-0.03, 1.05 * r),
            at(0.03, 1.05 * r),
            at(half - 0.02, r),
            at(half, 0.95 * r),
        ],
        10,
        Vec3::Y,
        HOOPED,
        (0.0, 1.0),
        OWN,
    );
    // Its two ends, sawn across.
    for s in [-1.0f32, 1.0] {
        let end = c + Vec3::Z * s * half;
        let right = Vec3::X * s * 2.0 * r;
        art.projected(
            layer::ARSENAL,
            ENDGRAIN,
            end - right / 2.0 + Vec3::Y * r,
            right,
            Vec3::NEG_Y * 2.0 * r,
            |a| {
                a.revolve(
                    along(end, end + Vec3::Z * s * 0.004, 1.0, 1.0),
                    &[(0.0, 0.95 * r), (1.0, 0.0)],
                    10,
                    PI / 10.0,
                    false,
                    OWN,
                );
            },
        );
    }
    hooped(art, oval, 0.44, 0.462, 0.0205, metal);
    art.cuboid(
        Vec3::new(0.0, 0.642, 0.0),
        Vec3::new(0.013, 0.009, 0.021),
        OAK,
    );
    // A better one is hooped a third time, round its middle, and has
    // a collar under it for its stone.
    if art.fine(Rarity::Rare) {
        art.revolve(
            along(c - Vec3::Z * 0.017, c + Vec3::Z * 0.017, 1.0, 1.0),
            &[
                (0.0, 1.04 * r),
                (0.12, 1.09 * r),
                (0.88, 1.09 * r),
                (1.0, 1.04 * r),
            ],
            10,
            PI / 10.0,
            false,
            metal,
        );
    }
    collar(art, oval, 0.406, 0.438, 0.0228, metal);
    gems(art, 0.0, 0.422, 0.0114);
    written(art, &[(0.0, 0.083), (0.0, 0.39)], 0.0118, 9);
}

/// A Lucerne hammer: four claws in front, a beak behind and a long square
/// spike over them, on a slim haft strapped with iron. About 1 long.
pub(super) fn lucerne(art: &mut Art) {
    let metal = art.fitting(GREY);
    long_haft(art, 0.53, HAFT);
    langets(art, 0.27, 0.49, 0.0165);
    art.taper(
        ID,
        0.475,
        Vec2::new(0.0205, 0.0255),
        0.56,
        Vec2::new(0.0205, 0.0255),
        metal,
    );
    // The spike, a leaf of four flats.
    art.revolve(
        ID,
        &[
            (0.558, 0.0235),
            (0.588, 0.0135),
            (0.625, 0.0185),
            (0.79, 0.0),
        ],
        4,
        0.0,
        false,
        GREY,
    );
    // The claws splay from one neck and turn in at their points.
    art.taper(
        along(
            Vec3::new(0.0, 0.518, -0.022),
            Vec3::new(0.0, 0.518, -0.06),
            1.0,
            1.0,
        ),
        0.0,
        Vec2::new(0.0165, 0.021),
        1.0,
        Vec2::new(0.0265, 0.031),
        GREY,
    );
    for (x, y) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let p = |ox: f32, oy: f32, z: f32| Vec3::new(ox * x, 0.518 + oy * y, z);
        let claw = [
            (p(0.016, 0.02, -0.052), 0.0125, 0.0125),
            (p(0.03, 0.041, -0.088), 0.0095, 0.0095),
            (p(0.03, 0.043, -0.142), 0.0, 0.0),
        ];
        art.sweep(&claw, 4, 0.0, Vec3::Y, false, GREY);
    }
    let beak = [
        (Vec3::new(0.0, 0.523, 0.02), 0.0125, 0.0225),
        (Vec3::new(0.0, 0.527, 0.085), 0.0095, 0.0155),
        (Vec3::new(0.0, 0.502, 0.168), 0.0, 0.0),
    ];
    art.sweep(&beak, 4, 0.0, Vec3::Y, false, GREY);
    gems(art, 0.0, 0.5175, 0.0102);
    written(art, &[(0.0, 0.083), (0.0, 0.262)], 0.0112, 5);
}

/// A crowbill: one long black beak curving forward and down from the eye,
/// ground bright at its point, with a small hammer to weigh it behind.
/// About 0.85 long.
pub(super) fn crowbill(art: &mut Art) {
    let metal = art.fitting(HEAD);
    let oval = long_haft(art, 0.6, OAK);
    langets(art, 0.38, 0.52, 0.0168);
    art.taper(
        ID,
        0.505,
        Vec2::new(0.0245, 0.031),
        0.602,
        Vec2::new(0.0225, 0.028),
        metal,
    );
    hooped(art, oval, 0.6, 0.614, 0.0175, metal);
    let beak: Vec<_> = [
        (0.565, -0.02, 0.0205, 0.038),
        (0.577, -0.07, 0.0185, 0.0315),
        (0.565, -0.118, 0.0155, 0.0245),
        (0.53, -0.158, 0.012, 0.0175),
        (0.48, -0.184, 0.0085, 0.0115),
    ]
    .into_iter()
    .map(|(y, z, rx, rz)| (Vec3::new(0.0, y, z), rx, rz))
    .collect();
    art.smooth(40.0, |a| a.sweep(&beak, 6, 0.0, Vec3::Y, false, HEAD));
    let point = [
        (Vec3::new(0.0, 0.484, -0.1825), 0.0088, 0.012),
        (Vec3::new(0.0, 0.415, -0.195), 0.0, 0.0),
    ];
    art.sweep(&point, 6, 0.0, Vec3::Y, false, GREY);
    let back = |z0: f32, h0: f32, z1: f32, h1: f32, art: &mut Art, m: Mat| {
        art.taper(
            along(
                Vec3::new(0.0, 0.558, z0),
                Vec3::new(0.0, 0.558, z1),
                1.0,
                1.0,
            ),
            0.0,
            Vec2::splat(h0),
            1.0,
            Vec2::splat(h1),
            m,
        );
    };
    back(0.026, 0.021, 0.058, 0.019, art, HEAD);
    back(0.056, 0.029, 0.09, 0.0295, art, HEAD);
    back(0.09, 0.0295, 0.097, 0.024, art, GREY);
    gems(art, 0.0, 0.5535, 0.0108);
    written(art, &[(0.0, 0.083), (0.0, 0.365)], 0.0112, 8);
}
