//! The parts of traps: the plate in the floor each is sprung by, which says
//! what it springs, and what does the harm: the slit in the wall and its dart,
//! the spikes, the nozzle the fire comes out of.

use super::*;
use crate::traps::PLATE_HALF;

/// The plate's joint, showing as a dark line round the slab.
const JOINT: Mat = Mat::new(layer::PLAIN, 0.02, 0.018, 0.016);
/// How wide that is, and how high the slab stands.
const JOINT_WIDE: f32 = 0.016;
const PROUD: f32 = 0.036;
/// The slab: floor stone, darker than the floor for being whole. The paving
/// is broken up by its joints, and a clean slab as light as its flags shouts.
const STONE: Mat = Mat::new(layer::FLOOR, 0.47, 0.49, 0.52);
const IRON: Mat = Mat::new(layer::IRON, 0.62, 0.58, 0.54);
const LIP: Mat = Mat::new(layer::IRON, 0.8, 0.75, 0.7);

/// The pressure plate: one dressed slab, and nothing on it.
pub(super) fn pressure_plate(art: &mut Art) {
    slab(art, 1, 1, |_| Vec3::ONE);
}

/// A plate's slab, its arris broken all round and a corner chipped off,
/// standing in a dark joint. `stain` is what the stone is multiplied by at a
/// place on it, `(x, z)`, worked out at each corner of `rings` rings of its top,
/// every side of them cut in `split`.
fn slab(art: &mut Art, rings: usize, split: usize, stain: impl Fn(Vec2) -> Vec3) {
    let h = PLATE_HALF;
    // The joint lies all but flush with the floor, under the slab.
    art.quad(
        [(-h, h), (h, h), (h, -h), (-h, -h)].map(|(x, z)| Vec3::new(x, 0.012, z)),
        JOINT,
    );
    // The outline, the south-east corner knocked off it.
    let outline = |k: f32, chip: f32| -> Vec<Vec2> {
        let corners = [
            (-k, -k),
            (k, -k),
            (k, k - chip),
            (k - 0.7 * chip, k),
            (-k, k),
        ]
        .map(Vec2::from);
        (0..corners.len() * split)
            .map(|i| {
                let (from, to) = (corners[i / split], corners[(i / split + 1) % corners.len()]);
                from.lerp(to, (i % split) as f32 / split as f32)
            })
            .collect()
    };
    let foot = outline(h - JOINT_WIDE, 0.07);
    let top = outline(h - JOINT_WIDE - 0.014, 0.066);
    let at = |p: Vec2, y: f32| Vec3::new(p.x, y, p.y);
    let first = art.mesh.vertices.len();
    for k in 0..foot.len() {
        let next = (k + 1) % foot.len();
        // Wound to face out, as seen from outside with the floor below.
        art.quad(
            [
                at(foot[next], 0.0),
                at(foot[k], 0.0),
                at(top[k], PROUD),
                at(top[next], PROUD),
            ],
            STONE,
        );
        let ring = |k: usize, i: usize| at(top[k] * (i as f32 / rings as f32), PROUD);
        art.tri(ring(k, 0), ring(next, 1), ring(k, 1), STONE);
        for i in 1..rings {
            art.quad(
                [ring(k, i), ring(next, i), ring(next, i + 1), ring(k, i + 1)],
                STONE,
            );
        }
    }
    for v in &mut art.mesh.vertices[first..] {
        let [x, y, z] = v.position;
        // Cut from the middle of one flag, so that no joint of the paving runs
        // across it.
        v.uv = [
            FLAG.x + (x + 0.3 * y) * FLAG_SCALE,
            FLAG.y + (z + 0.3 * y) * FLAG_SCALE,
        ];
        v.tint = (Vec3::from(v.tint) * stain(Vec2::new(x, z))).to_array();
    }
}

/// The middle of the flag of the floor's picture the slab is cut from, and
/// how much of the picture goes by in a tile of it.
const FLAG: Vec2 = Vec2::new(0.374, 0.375);
const FLAG_SCALE: f32 = 0.42;

/// The slit: a plate of old iron pinned to the wall by its corners, and a
/// narrow mouth through it between two lips, with nothing to be seen inside.
pub(super) fn dart_slit(art: &mut Art) {
    let (wide, high, thick) = (0.12, 0.07, 0.014);
    art.taper(
        Affine3A::from_rotation_x(-PI / 2.0),
        0.0,
        Vec2::new(wide, high),
        thick,
        Vec2::new(wide - 0.008, high - 0.008),
        IRON,
    );
    // The mouth, and the lips over and under it.
    let (long, half) = (0.078, 0.017);
    front_poly(
        art,
        -thick - 0.001,
        &[(-long, -half), (long, -half), (long, half), (-long, half)],
        SOCKET,
    );
    for y in [-1.0, 1.0] {
        art.cuboid(
            Vec3::new(0.0, y * (half + 0.007), -thick - 0.005),
            Vec3::new(long + 0.01, 0.007, 0.006),
            LIP,
        );
    }
    art.smooth(70.0, |a| {
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            a.ball(
                Vec3::new(x * (wide - 0.018), y * (high - 0.018), -thick),
                Vec3::new(0.009, 0.009, 0.006),
                6,
                3,
                LIP,
            );
        }
    });
}

/// A dart in flight along -Z: a spike of dark steel ground bright at the
/// point, on a short stock with three stub vanes of tin. About 0.34 long, and
/// stouter than an arrow, to be seen coming.
pub(super) fn dart(art: &mut Art) {
    art.scaled(Vec3::ZERO, 1.4, dart_as_drawn);
}

fn dart_as_drawn(art: &mut Art) {
    let steel = Mat::new(layer::STEEL, 0.78, 0.8, 0.86);
    let iron = Mat::new(layer::IRON, 0.72, 0.68, 0.64);
    let stock = Mat::new(layer::WOOD, 0.62, 0.56, 0.5);
    let vane = Mat::new(layer::IRON, 0.95, 0.9, 0.84);
    let at = |z: f32| Vec3::new(0.0, 0.0, z);
    // The point, four-sided, swelling to its shoulder.
    art.cone(at(-0.045), at(-0.12), 0.0085, 4, steel);
    art.limb(at(-0.02), at(-0.045), 0.0055, 0.0085, 4, iron);
    art.smooth(80.0, |a| {
        a.with_grain(Vec3::Z, |a| {
            a.limb(at(0.115), at(-0.02), 0.0062, 0.0055, 5, stock);
        });
    });
    for k in 0..3 {
        let a = PI / 2.0 + TAU * k as f32 / 3.0;
        let out = Vec3::new(a.cos(), a.sin(), 0.0);
        let p = |z: f32, h: f32| out * h + Vec3::Z * z;
        art.sheet(
            &[
                p(0.06, 0.005),
                p(0.12, 0.005),
                p(0.12, 0.018),
                p(0.092, 0.017),
            ],
            vane,
            vane,
        );
    }
}

/// How far what lies on a slab stands over it.
const LAID: f32 = 0.0015;

/// Soft lobes round the middle, from -1 to 1: no stain has a round edge.
fn lobes(p: Vec2) -> f32 {
    let a = p.y.atan2(p.x);
    0.6 * (3.0 * a + 0.7).sin() + 0.4 * (7.0 * a + 2.1).sin()
}

fn smoothstep(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A flat shape lying on a slab, a fan about `points[0]`. The points go round
/// as they are seen with +X to the right and +Z up.
fn lying(art: &mut Art, points: &[Vec2], m: Mat) {
    let at = |p: Vec2| Vec3::new(p.x, PROUD + LAID, p.y);
    for two in points[1..].windows(2) {
        art.tri(at(points[0]), at(two[1]), at(two[0]), m);
    }
}

/// What they are ground to: bright, for it is the points that tell of them.
const POINT: Mat = Mat::new(layer::STEEL, 1.15, 1.15, 1.2);

/// Where the spikes come up, in rows of three.
fn spike_holes() -> impl Iterator<Item = Vec2> {
    (0..9).map(|i| Vec2::new((i % 3) as f32 - 1.0, (i / 3) as f32 - 1.0) * 0.155)
}

/// The spike trap's plate: a slab bored through nine times, black in the
/// holes, with the points standing in them and old blood run down into some.
pub(super) fn spike_plate(art: &mut Art) {
    // Where it was shed, and how wide.
    let shed = [
        (-0.1, 0.06, 0.13),
        (0.06, 0.15, 0.1),
        (0.13, -0.12, 0.09),
        (-0.02, -0.07, 0.07),
    ];
    slab(art, 4, 4, |p| {
        let thick = shed
            .iter()
            .map(|&(x, z, wide)| (-(p - Vec2::new(x, z)).length_squared() / (wide * wide)).exp())
            .sum::<f32>();
        Vec3::ONE.lerp(Vec3::new(0.3, 0.13, 0.1), thick.min(0.75))
    });
    for hole in spike_holes() {
        let rim: Vec<Vec2> = (0..8)
            .map(|k| hole + 0.048 * Vec2::from_angle(TAU * k as f32 / 8.0))
            .collect();
        lying(art, &rim, SOCKET);
        let at = |y: f32| Vec3::new(hole.x, y, hole.y);
        art.cone(at(PROUD), at(PROUD + 0.026), 0.02, 4, POINT);
    }
}

/// How high the tallest of the spikes stands.
pub const SPIKES_HIGH: f32 = 0.55;

/// The spikes, all the way up: nine bars of iron as they stand in the holes of
/// [`spike_plate`], ground to points, no two quite of a height.
pub(super) fn spikes(art: &mut Art) {
    for (i, hole) in spike_holes().enumerate() {
        let high = if i == 4 {
            SPIKES_HIGH
        } else {
            0.475 + 0.011 * ((i * 5) % 7) as f32
        };
        let at = |y: f32| Vec3::new(hole.x, y, hole.y);
        let shoulder = high - 0.15;
        art.limb(at(0.0), at(shoulder), 0.024, 0.021, 5, IRON);
        art.cone(at(shoulder), at(high), 0.021, 5, POINT);
    }
}

/// The flame trap's plate: a slab baked pale in the middle, burnt black all
/// round its edge, and split by the heat.
pub(super) fn flame_plate(art: &mut Art) {
    slab(art, 5, 5, |p| {
        let out = p.abs().max_element() / PLATE_HALF + 0.1 * lobes(p);
        Vec3::new(1.3, 1.08, 0.86).lerp(Vec3::new(0.06, 0.055, 0.055), smoothstep(0.4, 0.78, out))
    });
    let crack = Mat::new(layer::PLAIN, 0.03, 0.022, 0.018);
    // Each from the edge in, to nothing.
    for [a, b, c] in [
        [(-0.24, -0.1), (-0.09, -0.06), (0.03, -0.1)],
        [(0.08, 0.24), (0.03, 0.1), (-0.05, 0.03)],
        [(0.24, 0.0), (0.13, 0.03), (0.06, -0.02)],
    ] {
        let [a, b, c] = [a, b, c].map(Vec2::from);
        let wide = (c - a).normalize().perp() * 0.007;
        let half = 0.7 * wide;
        lying(art, &[a - wide, b - half, b + half, a + wide], crack);
        lying(art, &[b - half, c, b + half], crack);
    }
}

/// The nozzle a flame trap burns from: an iron flange bolted to the wall, a
/// short pipe out of it with a flared, black mouth, and the soot of every time
/// before climbing the wall above.
pub(super) fn flame_nozzle(art: &mut Art) {
    // Half of its outline each, from the foot up: the smoke's, and the burnt
    // heart of it.
    let smoke = [
        (0.07, 0.0),
        (0.115, 0.1),
        (0.085, 0.17),
        (0.1, 0.25),
        (0.05, 0.31),
        (0.045, 0.38),
    ];
    let heart = [
        (0.05, 0.0),
        (0.075, 0.1),
        (0.05, 0.18),
        (0.045, 0.24),
        (0.02, 0.28),
    ];
    for (z, edge, top, m) in [
        (
            -0.002,
            &smoke[..],
            (-0.02, 0.45),
            Mat::new(layer::WALL, 0.3, 0.28, 0.27),
        ),
        (
            -0.004,
            &heart[..],
            (0.01, 0.34),
            Mat::new(layer::PLAIN, 0.022, 0.02, 0.02),
        ),
    ] {
        let at = |(x, y): (f32, f32)| Vec3::new(x, y, z);
        // Leaning a little, and the left side not the right one's twin.
        let side = |k: f32| edge.iter().map(move |&(x, y)| (k * x - 0.05 * y, y));
        let right: Vec<_> = side(1.0).chain([top]).collect();
        let left: Vec<_> = side(-0.86).chain([top]).collect();
        for (r, l) in right.windows(2).zip(left.windows(2)) {
            art.tri(at(r[0]), at(l[0]), at(l[1]), m);
            art.tri(at(r[0]), at(l[1]), at(r[1]), m);
        }
    }
    let out = Affine3A::from_rotation_x(-PI / 2.0);
    art.smooth(40.0, |a| {
        a.lathe(out, &[(0.0, 0.1), (0.014, 0.094)], 10, PI / 10.0, IRON);
        a.lathe(
            out,
            &[(0.01, 0.052), (0.05, 0.043), (0.09, 0.066), (0.1, 0.066)],
            10,
            PI / 10.0,
            LIP,
        );
        for k in 0..5 {
            let way = Vec2::from_angle(PI / 2.0 + TAU * k as f32 / 5.0) * 0.075;
            a.ball(way.extend(-0.014), Vec3::new(0.01, 0.01, 0.007), 6, 3, LIP);
        }
    });
    let bore: Vec<(f32, f32)> = (0..10)
        .map(|k| (Vec2::from_angle(TAU * k as f32 / 10.0) * 0.052).into())
        .collect();
    front_poly(art, -0.101, &bore, SOCKET);
}

/// The gas trap's plate: an iron grate let into the middle of a slab, with
/// nothing to be seen under its bars, and round it the stone eaten yellow.
pub(super) fn gas_vent(art: &mut Art) {
    slab(art, 5, 4, |p| {
        let out = p.length() / PLATE_HALF + 0.11 * lobes(p);
        Vec3::new(1.5, 1.5, 0.16).lerp(Vec3::splat(0.85), smoothstep(0.7, 1.15, out))
    });
    const HALF: f32 = 0.165;
    const RIM: f32 = 0.018;
    let corner = |x: f32, z: f32| Vec2::new(x, z) * HALF;
    lying(
        art,
        &[
            corner(-1.0, -1.0),
            corner(1.0, -1.0),
            corner(1.0, 1.0),
            corner(-1.0, 1.0),
        ],
        SOCKET,
    );
    for side in [-1.0, 1.0] {
        let y = PROUD + 0.003;
        art.cuboid(
            Vec3::new(0.0, y, side * HALF),
            Vec3::new(HALF + RIM, 0.01, RIM),
            LIP,
        );
        art.cuboid(
            Vec3::new(side * HALF, y, 0.0),
            Vec3::new(RIM, 0.01, HALF - RIM),
            LIP,
        );
    }
    // Few and low, for a plate is seen along the floor, and the black between
    // them is what says grate.
    for k in 0..4 {
        art.cuboid(
            Vec3::new((k as f32 - 1.5) * 0.066, PROUD + 0.001, 0.0),
            Vec3::new(0.01, 0.006, HALF - RIM),
            IRON,
        );
    }
}
