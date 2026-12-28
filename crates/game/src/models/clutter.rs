//! What gathers in a dungeon nobody keeps: cobwebs, dust, fallen stone and
//! old bones, and the clay urn with the shards it leaves when smashed.
//!
//! The cobwebs and the dust are built against walls: see each one's place
//! on [`Model`]. The rest lie or stand on y = 0 about the origin.
//!
//! The webs are thin two-sided sheets wearing the clutter sheet's web
//! patches, whose holes the renderer cuts out; they sag, overlap and trail
//! tatters. Everything here but the urn is cheap, since a floor holds many.

use engine::glam::EulerRot;

use super::*;
use crate::textures::clutter::{
    CLAY, CLAY_BREAK, CLAY_INSIDE, DUST, URN_HEIGHT, WEB, WEB_CURTAIN, WEB_TATTER,
};
use crate::textures::skeleton as skin;

/// How far a web keeps off the walls and the ceiling, so it never
/// flickers against them.
pub(super) const STAND_OFF: f32 = 0.004;
/// The ceiling's height.
const CEILING: f32 = 1.5;
/// The way a web sags: down, and a little out into the room.
const SAG: Vec3 = Vec3::new(0.0, -0.89, -0.45);

/// A small deterministic number in 0..1 for `i` and `salt`.
fn jitter(i: u32, salt: u32) -> f32 {
    let mut h = i.wrapping_mul(0x9e37_79b1) ^ salt.wrapping_mul(0x85eb_ca77) ^ 0x2545_f491;
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^= h >> 15;
    (h & 0xffff) as f32 / 65535.0
}

// ---------------------------------------------------------------------------
// Laying the clutter sheet over parts.

/// One triangle wearing the clutter sheet at `uv`, tinted by `tint`, wound
/// so its front faces `facing` (or as given, if `facing` is zero).
fn painted_tri(art: &mut Art, p: [Vec3; 3], uv: [[f32; 2]; 3], tint: f32, facing: Vec3) {
    let (p, uv) = if (p[1] - p[0]).cross(p[2] - p[0]).dot(facing) < 0.0 {
        ([p[0], p[2], p[1]], [uv[0], uv[2], uv[1]])
    } else {
        (p, uv)
    };
    let first = art.mesh.vertices.len();
    let m = Mat {
        tint: Vec3::splat(tint),
        layer: layer::CLUTTER,
    };
    art.tri(p[0], p[1], p[2], m);
    for (v, uv) in art.mesh.vertices[first..].iter_mut().zip(uv) {
        v.uv = uv;
    }
}

/// A quad wearing the clutter sheet, as two triangles wound as given
/// (anticlockwise from the front); with `both`, its back as well.
fn painted_quad(art: &mut Art, p: [Vec3; 4], uv: [[f32; 2]; 4], tint: f32, both: bool) {
    for [a, b, c] in [[0, 1, 2], [0, 2, 3]] {
        painted_tri(
            art,
            [p[a], p[b], p[c]],
            [uv[a], uv[b], uv[c]],
            tint,
            Vec3::ZERO,
        );
        if both {
            painted_tri(
                art,
                [p[a], p[c], p[b]],
                [uv[a], uv[c], uv[b]],
                tint,
                Vec3::ZERO,
            );
        }
    }
}

/// A sheet of `cols` by `rows` cells through the points `at(i, j)` gives,
/// each with its place on the clutter sheet. Each cell is wound from
/// (i, j) to (i + 1, j) to (i + 1, j + 1); with `both` it is two-sided.
fn painted_grid(
    art: &mut Art,
    (cols, rows): (usize, usize),
    at: impl Fn(usize, usize) -> (Vec3, [f32; 2]),
    tint: f32,
    both: bool,
) {
    for j in 0..rows {
        for i in 0..cols {
            let c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)].map(|(i, j)| at(i, j));
            painted_quad(art, c.map(|c| c.0), c.map(|c| c.1), tint, both);
        }
    }
}

/// Runs `f`, then turns what it built by `turn` about `pivot` and sets it
/// down with `pivot` over (x, z) = `at`, its lowest point on y = `floor`.
fn placed(art: &mut Art, pivot: Vec3, turn: Quat, at: Vec2, floor: f32, f: impl FnOnce(&mut Art)) {
    let first = art.mesh.vertices.len();
    f(art);
    let built = &mut art.mesh.vertices[first..];
    for v in built.iter_mut() {
        v.position = (turn * (Vec3::from(v.position) - pivot)).to_array();
        v.normal = (turn * Vec3::from(v.normal)).normalize().to_array();
    }
    let low = built.iter().map(|v| v.position[1]).fold(f32::MAX, f32::min);
    let shift = Vec3::new(at.x, floor - low, at.y);
    for v in built {
        v.position = (Vec3::from(v.position) + shift).to_array();
    }
}

/// An angular stone: a box of half size `half` with each corner pushed in
/// or out by up to `rough` of it, turned by `turn`, set down at `at` on
/// `floor`. `salt` picks its shape; its face shows the stone of `m` from
/// around `salt`'s own part of the texture.
#[allow(clippy::too_many_arguments)]
fn stone(
    art: &mut Art,
    half: Vec3,
    rough: f32,
    turn: Quat,
    at: Vec2,
    floor: f32,
    salt: u32,
    m: Mat,
) {
    let k = |i: usize, axis: u32| 1.0 - rough + 2.0 * rough * jitter(salt * 8 + i as u32, axis);
    // Built away from the origin so stones do not all show the same stone.
    let pivot = Vec3::new(jitter(salt, 7), jitter(salt, 8), jitter(salt, 9)) * 0.5;
    let corners: [Vec3; 8] = std::array::from_fn(|i| {
        pivot
            + Vec3::new(
                sign(i, 0) * half.x * k(i, 1),
                sign(i, 1) * half.y * k(i, 2),
                sign(i, 2) * half.z * k(i, 3),
            )
    });
    placed(art, pivot, turn, at, floor, |a| a.hexa(corners, m));
}

// ---------------------------------------------------------------------------
// The cobwebs.

/// One sheet of a corner web, fanning out of the corner from the
/// direction `from` (along the wall z = 0) round to `to` (along the wall
/// x = 0), `reach` long, sagging by up to `sag` in its middle, in `cols`
/// by `rings` cells. It wears the fan web across `s`, and `tint` shades it.
struct Fan {
    from: Vec3,
    to: Vec3,
    reach: f32,
    sag: f32,
    cols: usize,
    rings: usize,
    s: (f32, f32),
    tint: f32,
    salt: u32,
}

impl Fan {
    /// The point `i` of `cols` round the fan and `j` of `rings` out from
    /// the hub, and where it falls on the web patch.
    fn at(&self, i: usize, j: usize) -> (Vec3, [f32; 2]) {
        let a = i as f32 / self.cols as f32;
        let out = j as f32 / self.rings as f32;
        let hub = Vec3::new(STAND_OFF, CEILING - STAND_OFF, -STAND_OFF);
        let dir = self.from.lerp(self.to, a).normalize();
        // The middle of the fan reaches less far down; its hem is uneven.
        let mut reach = self.reach * (1.0 - 0.15 * (a * PI).sin());
        if j == self.rings {
            reach *= 0.92 + 0.16 * jitter(i as u32, self.salt);
        }
        let sag = self.sag * (a * PI).sin() * out.powf(1.3);
        let p = hub + dir * (reach * out) + Vec3::new(0.45, -0.89, -0.45).normalize() * sag;
        let s = self.s.0 + (self.s.1 - self.s.0) * a;
        (p, WEB.uv(s, out))
    }

    fn build(&self, art: &mut Art) {
        painted_grid(
            art,
            (self.cols, self.rings),
            |i, j| self.at(i, j),
            self.tint,
            true,
        );
    }
}

/// A tatter of web hanging from `top`: `length` long and `width` wide
/// across `across` (level), narrowing and swaying by `sway` at its end.
fn tatter(art: &mut Art, top: Vec3, across: Vec3, length: f32, width: f32, sway: Vec3, tint: f32) {
    let at = |i: usize, j: usize| {
        let t = j as f32 / 2.0;
        let middle = top + Vec3::NEG_Y * (length * t) + sway * (t * t);
        let half = 0.5 * width * (1.0 - 0.35 * t);
        let side = if i == 0 { -1.0 } else { 1.0 };
        (middle + across * (side * half), WEB_TATTER.uv(i as f32, t))
    };
    painted_grid(art, (1, 2), at, tint, true);
}

/// A web across a top corner: see [`Model::CobwebCorner`]. Three sagging
/// sheets fan out of the corner and overlap: a broad one slanting across
/// it, a shallow one just under the ceiling and a narrow steep one down
/// the corner, each anchored along both walls and torn at its hem, with
/// tatters hanging from it. It reaches about 0.5 along each wall and 0.5
/// down from the ceiling.
pub(super) fn cobweb_corner(art: &mut Art) {
    let broad = Fan {
        from: Vec3::new(0.7, -0.71, 0.0),
        to: Vec3::new(0.0, -0.71, -0.7),
        reach: 0.62,
        sag: 0.04,
        cols: 5,
        rings: 3,
        s: (0.0, 1.0),
        tint: 1.0,
        salt: 1,
    };
    let shallow = Fan {
        from: Vec3::new(1.0, -0.3, 0.0),
        to: Vec3::new(0.0, -0.3, -1.0),
        reach: 0.5,
        sag: 0.07,
        cols: 5,
        rings: 3,
        s: (1.0, 0.0),
        tint: 0.9,
        salt: 2,
    };
    let steep = Fan {
        from: Vec3::new(0.36, -0.93, 0.0),
        to: Vec3::new(0.0, -0.93, -0.36),
        reach: 0.44,
        sag: 0.03,
        cols: 3,
        rings: 2,
        s: (0.15, 0.85),
        tint: 0.82,
        salt: 3,
    };
    art.smooth(50.0, |art| {
        for fan in [&broad, &shallow, &steep] {
            fan.build(art);
        }
    });
    // Tatters hanging from the hems of the two big sheets.
    let diagonal = Vec3::new(1.0, 0.0, 1.0).normalize();
    for (fan, a, length, salt) in [
        (&broad, 0.35, 0.11, 4),
        (&broad, 0.7, 0.08, 5),
        (&shallow, 0.5, 0.13, 6),
    ] {
        let i = (a * fan.cols as f32).round() as usize;
        let (top, _) = fan.at(i, fan.rings);
        let top = top.lerp(fan.at(i, fan.rings - 1).0, 0.25);
        let sway = Vec3::new(0.012, 0.0, -0.012) * (2.0 * jitter(salt, 1) - 1.0);
        tatter(art, top, diagonal, length, 0.034, sway, 0.88);
    }
}

/// A web under the ceiling along a wall: see [`Model::CobwebSpan`]. A
/// curtain strung from the ceiling down to the wall, sagging between,
/// torn at its lower hem; a smaller sheet over half of it, and tatters
/// hanging free. About 0.9 wide, hanging 0.35 down the wall and reaching
/// 0.35 out.
pub(super) fn cobweb_span(art: &mut Art) {
    // A sheet across `x0..x1`, as deep as `depth` in its middle and less
    // towards its ends, from the ceiling (v = 0) to the wall (v = 1).
    let curtain = |u: f32, v: f32, (x0, x1): (f32, f32), depth: f32, sag: f32, salt: u32| {
        let x = x0 + (x1 - x0) * u;
        let w = depth * (0.3 + 0.7 * (u * PI).sin().max(0.0).powf(0.6));
        let top = Vec3::new(x, CEILING - STAND_OFF, -STAND_OFF - w);
        // The torn hem hangs a little lower and further from the wall in
        // places.
        let k = (u * 6.0).round() as u32;
        let hem = Vec3::new(
            x,
            CEILING - w * (0.88 + 0.17 * jitter(k, salt)),
            -STAND_OFF - 0.08 * w * jitter(k, salt + 1),
        );
        top.lerp(hem, v) + SAG * (sag * w * (v * PI).sin())
    };
    let main = |u: f32, v: f32| curtain(u, v, (-0.45, 0.45), 0.346, 0.2, 10);
    let over = |u: f32, v: f32| curtain(u, v, (-0.39, 0.09), 0.25, 0.32, 20);
    art.smooth(50.0, |art| {
        painted_grid(
            art,
            (6, 3),
            |i, j| {
                let (u, v) = (i as f32 / 6.0, j as f32 / 3.0);
                (main(u, v), WEB_CURTAIN.uv(u, v))
            },
            1.0,
            true,
        );
        painted_grid(
            art,
            (3, 2),
            |i, j| {
                let (u, v) = (i as f32 / 3.0, j as f32 / 2.0);
                (over(u, v), WEB_CURTAIN.uv(1.0 - 0.5 * u, v))
            },
            0.88,
            true,
        );
    });
    for (top, length, salt) in [
        (main(0.3, 0.7), 0.09, 11),
        (main(0.72, 0.66), 0.07, 12),
        (over(0.55, 0.8), 0.08, 13),
    ] {
        let sway = Vec3::new(0.012 * (2.0 * jitter(salt, 1) - 1.0), 0.0, -0.008);
        tatter(art, top, Vec3::X, length, 0.032, sway, 0.88);
    }
}

// ---------------------------------------------------------------------------
// The dust and the rubble.

/// A drift of dust against a wall: see [`Model::Dust`]. A low uneven
/// wedge about 0.9 wide, 0.08 up the wall at most, thinning to nothing
/// about 0.3 out with its edge lying on the floor, and a few pebbles in it.
pub(super) fn dust(art: &mut Art) {
    const COLS: usize = 8;
    const ROWS: usize = 4;
    let drift = |u: f32, v: f32| {
        let x = -0.45 + 0.9 * u;
        let lump = (u * 9.0 + 1.3).sin() * (v * 5.0 + 0.4).cos();
        let reach = 0.3
            * (0.45 + 0.55 * (u * PI).sin().max(0.0).powf(0.5))
            * (0.94 + 0.06 * (u * 13.0).sin());
        let rise =
            0.077 * (u * PI).sin().max(0.0).powf(0.6) * (1.0 - v).powf(1.7) * (1.0 + 0.15 * lump);
        Vec3::new(x, 0.003 + rise, -0.002 - reach * v)
    };
    art.smooth(60.0, |art| {
        painted_grid(
            art,
            (COLS, ROWS),
            |i, j| {
                let (u, v) = (i as f32 / COLS as f32, j as f32 / ROWS as f32);
                (drift(u, v), DUST.uv(u, v))
            },
            1.0,
            false,
        );
    });
    // Pebbles half sunk in it.
    for (n, (u, v, size)) in [
        (0.3, 0.4, 0.018),
        (0.62, 0.3, 0.024),
        (0.71, 0.62, 0.014),
        (0.45, 0.75, 0.012),
    ]
    .into_iter()
    .enumerate()
    {
        let p = drift(u, v);
        let half = Vec3::new(size, 0.7 * size, 0.85 * size);
        let turn = Quat::from_euler(EulerRot::YXZ, 1.7 * n as f32, 0.2, -0.15);
        let m = Mat::new(layer::WALLS[n % 3], 0.72, 0.68, 0.62);
        let floor = (p.y - 0.8 * half.y).max(0.0);
        stone(
            art,
            half,
            0.3,
            turn,
            Vec2::new(p.x, p.z),
            floor,
            40 + n as u32,
            m,
        );
    }
}

/// A heap of fallen stones: see [`Model::Rubble`]. Angular stones of the
/// walls' own stone, the biggest in the middle with one fallen on it, the
/// smallest chips and a couple rolled clear. Within about 0.3 of the
/// origin and 0.15 tall.
pub(super) fn rubble(art: &mut Art) {
    // (half size, where, its floor, yaw, pitch, roll)
    let stones = [
        (
            Vec3::new(0.085, 0.05, 0.065),
            (0.0, -0.01),
            0.0,
            0.3,
            0.08,
            -0.05,
        ),
        (
            Vec3::new(0.06, 0.04, 0.05),
            (0.11, 0.07),
            0.0,
            1.1,
            -0.2,
            0.15,
        ),
        (
            Vec3::new(0.055, 0.034, 0.045),
            (-0.11, 0.05),
            0.0,
            2.3,
            0.18,
            0.1,
        ),
        (
            Vec3::new(0.045, 0.03, 0.04),
            (-0.06, -0.11),
            0.0,
            0.7,
            -0.1,
            -0.25,
        ),
        (
            Vec3::new(0.04, 0.028, 0.035),
            (0.09, -0.1),
            0.0,
            2.9,
            0.25,
            0.0,
        ),
        // Fallen on the big one.
        (
            Vec3::new(0.045, 0.028, 0.038),
            (0.025, 0.0),
            0.058,
            1.9,
            0.3,
            0.22,
        ),
        // Rolled clear.
        (
            Vec3::new(0.03, 0.022, 0.028),
            (0.235, -0.06),
            0.0,
            0.5,
            0.1,
            0.3,
        ),
        (
            Vec3::new(0.026, 0.02, 0.024),
            (-0.19, -0.17),
            0.0,
            1.4,
            -0.3,
            0.1,
        ),
        // Chips.
        (
            Vec3::new(0.02, 0.012, 0.017),
            (-0.03, 0.13),
            0.0,
            0.9,
            0.0,
            0.2,
        ),
        (
            Vec3::new(0.017, 0.011, 0.02),
            (0.16, 0.15),
            0.0,
            2.2,
            0.2,
            0.0,
        ),
    ];
    for (n, (half, (x, z), floor, yaw, pitch, roll)) in stones.into_iter().enumerate() {
        let shade = 0.78 + 0.16 * jitter(n as u32, 50);
        let m = Mat::new(layer::WALLS[n % 3], shade, shade * 0.97, shade * 0.92);
        let turn = Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll);
        stone(
            art,
            half,
            0.3,
            turn,
            Vec2::new(x, z),
            floor,
            60 + n as u32,
            m,
        );
    }
}

// ---------------------------------------------------------------------------
// The bones.

/// Columns round the old skull, in degrees from the front towards its
/// right: four across the face, four behind.
const SKULL_COLUMNS: [f32; 8] = [0.0, 40.0, 80.0, 130.0, 180.0, 230.0, 280.0, 320.0];
/// The old skull's rings, foot to crown, as the skeleton's skull has them
/// (height, width, front, back, how flat the front is), only fewer: it
/// lies on the floor and wears the skeleton's painted face.
const SKULL_RINGS: [(f32, f32, f32, f32, f32); 5] = [
    (0.8285, 0.026, -0.088, -0.045, 1.0),
    (0.847, 0.049, -0.091, 0.022, 0.7),
    (0.869, 0.05, -0.092, 0.048, 0.5),
    (0.893, 0.053, -0.092, 0.054, 0.6),
    (0.927, 0.044, -0.068, 0.045, 1.0),
];

/// A point of the old skull at `deg` round from the front on a ring, with
/// the sockets sunk into the face.
fn skull_point(deg: f32, (y, rx, front, back, flat): (f32, f32, f32, f32, f32)) -> Vec3 {
    let a = deg.to_radians();
    let middle = (front + back) / 2.0;
    let c = a.cos();
    let z = if c >= 0.0 {
        middle - (middle - front) * c.powf(flat)
    } else {
        middle - (back - middle) * c
    };
    let x = rx * a.sin();
    let mut p = Vec3::new(x, y, z);
    if c > 0.2 {
        let [ex, ey, ew, eh] = skin::EYE;
        let d = ((x.abs() - ex) / ew).powi(2) + ((y - ey) / eh).powi(2);
        p.z += 0.016 * (1.0 - d).max(0.0);
    }
    p
}

/// A skull without its jaw, in the skeleton's skull space (about y = 0.89
/// over the origin, facing -Z), wearing the skeleton's painted face and
/// cranium.
fn old_skull(art: &mut Art, bone: Mat) {
    let mut rings: Vec<Vec<Vec3>> = Vec::with_capacity(SKULL_RINGS.len() + 2);
    rings.push(vec![Vec3::new(0.0, 0.8255, -0.064); SKULL_COLUMNS.len()]);
    for ring in SKULL_RINGS {
        rings.push(
            SKULL_COLUMNS
                .iter()
                .map(|&d| skull_point(d, ring))
                .collect(),
        );
    }
    rings.push(vec![Vec3::new(0.0, 0.951, -0.01); SKULL_COLUMNS.len()]);
    art.smooth(75.0, |art| {
        let w = skin::FACE_HALF_WIDTH;
        art.projected(
            layer::SKIN_SKELETON,
            skin::SKULL_FACE,
            Vec3::new(w, skin::FACE_TOP, 0.0),
            Vec3::new(-2.0 * w, 0.0, 0.0),
            Vec3::new(0.0, skin::FACE_BOTTOM - skin::FACE_TOP, 0.0),
            |art| shell(art, &rings, 6..10, bone),
        );
        let [foot, top, z] = skin::CRANIUM_AXIS;
        art.wrapped(
            layer::SKIN_SKELETON,
            skin::SKULL_BACK,
            Vec3::new(0.0, foot, z),
            Vec3::new(0.0, top, z),
            Vec3::Z,
            skin::BACK_SPREAD,
            |art| shell(art, &rings, 2..6, bone),
        );
    });
}

/// A long bone lying on the floor from `a` to `b` (x, z), resting on its
/// knuckles, wearing the skeleton's long-bone patch.
fn lying_bone(
    art: &mut Art,
    (a, b): (Vec2, Vec2),
    (ra, r, rb): (f32, f32, f32),
    lift: f32,
    sides: usize,
    m: Mat,
) {
    let a = Vec3::new(a.x, ra, a.y);
    let b = Vec3::new(b.x, rb + lift, b.y);
    // Set down by its lowest corner, whichever way its knuckles tilt it.
    placed(art, Vec3::ZERO, Quat::IDENTITY, Vec2::ZERO, 0.0, |art| {
        art.smooth(75.0, |art| {
            art.wrapped(
                layer::SKIN_SKELETON,
                skin::LONG,
                a,
                b,
                Vec3::Y,
                TAU,
                |art| {
                    long_bone(art, a, b, ra, r, rb, sides, m);
                },
            );
        });
    });
}

/// Old bones in a heap: see [`Model::Bones`]. A thigh bone with a shin
/// fallen across it, an arm bone, a piece of ribcage (a stretch of spine
/// with ribs arching over) and a skull on its side, all tan and old.
/// Within about 0.3 of the origin and 0.12 tall.
pub(super) fn bones(art: &mut Art) {
    let painted = Mat::new(layer::SKIN_SKELETON, 0.84, 0.79, 0.69);
    let bone = Mat::new(layer::BONE, 0.74, 0.68, 0.56);

    // The thigh bone, and the shin across it, one end up on the thigh.
    let thigh = (Vec2::new(-0.17, 0.06), Vec2::new(0.04, -0.03));
    lying_bone(art, thigh, (0.02, 0.011, 0.017), 0.0, 6, painted);
    let shin = (Vec2::new(-0.13, -0.09), Vec2::new(0.0, 0.1));
    lying_bone(art, shin, (0.016, 0.009, 0.014), 0.034, 6, painted);
    // An arm bone, off to one side.
    let arm = (Vec2::new(0.1, 0.13), Vec2::new(0.24, 0.04));
    lying_bone(art, arm, (0.013, 0.0075, 0.011), 0.0, 5, painted);

    // A stretch of spine along X with ribs arching up and over from it,
    // as half a ribcage lies once the rest has fallen away.
    placed(
        art,
        Vec3::ZERO,
        Quat::from_rotation_y(-0.5),
        Vec2::new(0.13, -0.13),
        0.0,
        |art| {
            art.smooth(75.0, |art| {
                art.limb(
                    Vec3::new(-0.06, 0.014, 0.05),
                    Vec3::new(0.06, 0.014, 0.05),
                    0.012,
                    0.011,
                    5,
                    bone,
                );
            });
            for x in [-0.04, 0.0, 0.04] {
                art.taper(
                    Affine3A::from_translation(Vec3::new(x, 0.014, 0.05)),
                    0.0,
                    Vec2::new(0.007, 0.011),
                    0.024,
                    Vec2::new(0.004, 0.006),
                    bone,
                );
            }
            art.smooth(75.0, |art| {
                for (k, x) in [-0.045f32, -0.015, 0.015, 0.045].into_iter().enumerate() {
                    let lean = 0.008 * k as f32;
                    let reach = 1.0 - 0.08 * k as f32;
                    let path: Vec<(Vec3, f32, f32)> = [
                        (0.0, 0.026, 0.048),
                        (0.004, 0.066, 0.02),
                        (0.01, 0.082, -0.03),
                        (0.016, 0.064, -0.08),
                        (0.02, 0.012, -0.105),
                    ]
                    .iter()
                    .map(|&(dx, y, z)| {
                        (
                            Vec3::new(x + dx + lean, y * reach, z * reach),
                            0.0065,
                            0.0035,
                        )
                    })
                    .collect();
                    art.sweep(&path, 3, 0.0, Vec3::X, false, bone);
                }
            });
        },
    );

    // The skull, on its side, its face turned out of the heap towards -Z.
    let turn = Quat::from_rotation_y(-0.5) * Quat::from_rotation_z(-(PI / 2.0 - 0.1));
    placed(
        art,
        Vec3::new(0.0, 0.888, -0.02),
        turn,
        Vec2::new(-0.14, -0.11),
        0.0,
        |art| {
            art.scaled(Vec3::new(0.0, 0.888, -0.02), 0.95, |art| {
                old_skull(art, painted)
            });
        },
    );
}

// ---------------------------------------------------------------------------
// The urn and its shards.

/// Sides round the urn.
const URN_SIDES: usize = 10;
/// The urn's outside, foot to lip: (height, radius). A foot ring, a
/// swelling belly, a high shoulder, a narrow neck and a rolled lip.
const URN_PROFILE: [(f32, f32); 13] = [
    (0.0, 0.058),
    (0.014, 0.064),
    (0.024, 0.06),
    (0.06, 0.09),
    (0.11, 0.12),
    (0.165, 0.13),
    (0.215, 0.124),
    (0.255, 0.098),
    (0.285, 0.066),
    (0.305, 0.05),
    (0.336, 0.05),
    (0.35, 0.06),
    (URN_HEIGHT, 0.057),
];
/// The urn's wall thickness.
const URN_WALL: f32 = 0.008;

/// The urn's outer radius at height `y`.
fn urn_radius(y: f32) -> f32 {
    let p = URN_PROFILE;
    let i = p
        .windows(2)
        .position(|w| y <= w[1].0)
        .unwrap_or(p.len() - 2);
    let ((y0, r0), (y1, r1)) = (p[i], p[i + 1]);
    r0 + (r1 - r0) * ((y - y0) / (y1 - y0)).clamp(0.0, 1.0)
}

/// The point on a turned surface at angle `a` (from -Z towards +X, as a
/// lathe's), height `y` and radius `r`.
fn round_point(a: f32, y: f32, r: f32) -> Vec3 {
    Vec3::new(r * a.sin(), y, -r * a.cos())
}

/// A tall clay urn: see [`Model::Urn`]. Turned and smooth-shaded, wearing
/// the clutter sheet's clay (glaze, a painted band round the shoulder,
/// cracks, grime at the foot), with the dark inside of its throat showing
/// over the rolled lip. About 0.26 across and 0.36 tall.
pub(super) fn urn(art: &mut Art) {
    let clay = Mat::new(layer::CLUTTER, 1.0, 1.0, 1.0);
    let phase = PI / URN_SIDES as f32;
    art.wrapped(
        layer::CLUTTER,
        CLAY,
        Vec3::ZERO,
        Vec3::Y * URN_HEIGHT,
        Vec3::NEG_Z,
        TAU,
        |art| {
            art.smooth(70.0, |art| {
                art.revolve(
                    Affine3A::IDENTITY,
                    &URN_PROFILE,
                    URN_SIDES,
                    phase,
                    false,
                    clay,
                );
            });
        },
    );
    // Over the lip and down the throat (listed downwards, so it faces in),
    // closed by the dark below.
    let throat = [
        (URN_HEIGHT, 0.057),
        (0.354, 0.046),
        (0.33, 0.042),
        (0.295, 0.044),
    ];
    art.wrapped(
        layer::CLUTTER,
        CLAY_INSIDE,
        Vec3::Y * 0.295,
        Vec3::Y * URN_HEIGHT,
        Vec3::NEG_Z,
        TAU,
        |art| {
            art.smooth(70.0, |art| {
                let inside = Mat::new(layer::CLUTTER, 0.85, 0.85, 0.85);
                art.revolve(Affine3A::IDENTITY, &throat, URN_SIDES, phase, false, inside);
            });
            let dark = Mat::new(layer::CLUTTER, 0.45, 0.45, 0.45);
            let ring: Vec<Vec3> = (0..URN_SIDES)
                .map(|k| round_point(phase + TAU * k as f32 / URN_SIDES as f32, 0.295, 0.044))
                .collect();
            for k in 1..URN_SIDES - 1 {
                art.tri(ring[0], ring[k + 1], ring[k], dark);
            }
        },
    );
}

/// What a smashed urn leaves: see [`Model::Shards`]. Its foot still
/// standing, broken off raggedly, dark inside, and curved shards of its
/// wall scattered round, some face up showing the glaze and the painted
/// band, some showing their dark insides, every break pale. Within about
/// 0.25 of the origin.
pub(super) fn shards(art: &mut Art) {
    foot(art);
    // (angle round the urn, height on it, size, face up, where, yaw)
    let pieces = [
        (0.4, 0.245, 0.045, true, (0.18, 0.06), 0.3),
        (-1.2, 0.235, 0.05, false, (-0.16, 0.08), 1.2),
        (2.0, 0.13, 0.052, true, (0.04, 0.18), 2.1),
        (-2.3, 0.1, 0.04, false, (0.16, -0.11), 0.7),
        (1.1, 0.2, 0.032, true, (-0.09, -0.16), 2.8),
        (-0.3, 0.165, 0.035, true, (-0.2, -0.04), 1.7),
        (2.6, 0.06, 0.028, false, (0.05, -0.2), 0.2),
    ];
    for (n, (angle, height, size, up, (x, z), yaw)) in pieces.into_iter().enumerate() {
        shard(art, n as u32, angle, height, size, up, Vec2::new(x, z), yaw);
    }
}

/// The urn's foot, broken off raggedly a few fingers up.
fn foot(art: &mut Art) {
    const SIDES: usize = 10;
    let phase = PI / SIDES as f32;
    let column = |k: usize| {
        let a = phase + TAU * k as f32 / SIDES as f32;
        // Mostly broken low, with one tooth left standing.
        let top = match k % SIDES {
            3 => 0.095,
            4 => 0.07,
            _ => 0.035 + 0.035 * jitter((k % SIDES) as u32, 70),
        };
        let outer_top = round_point(a, top, urn_radius(top));
        let inner_top = round_point(a, top, urn_radius(top) - URN_WALL);
        let inner_foot = round_point(a, 0.02, urn_radius(0.02) - URN_WALL);
        let s = k as f32 / SIDES as f32;
        (
            round_point(a, 0.0, urn_radius(0.0)),
            outer_top,
            inner_top,
            inner_foot,
            top,
            s,
        )
    };
    let up = |y: f32| 1.0 - y / URN_HEIGHT;
    art.smooth(60.0, |art| {
        for k in 0..SIDES {
            let (b0, t0, _, _, h0, s0) = column(k);
            let (b1, t1, _, _, h1, s1) = column(k + 1);
            let out = round_point(phase + TAU * (k as f32 + 0.5) / SIDES as f32, 0.0, 1.0);
            let uv = [
                CLAY.uv(s0, up(0.0)),
                CLAY.uv(s1, up(0.0)),
                CLAY.uv(s1, up(h1)),
                CLAY.uv(s0, up(h0)),
            ];
            painted_tri(art, [b0, b1, t1], [uv[0], uv[1], uv[2]], 1.0, out);
            painted_tri(art, [b0, t1, t0], [uv[0], uv[2], uv[3]], 1.0, out);
        }
    });
    for k in 0..SIDES {
        let (_, t0, i0, f0, h0, s0) = column(k);
        let (_, t1, i1, f1, h1, s1) = column(k + 1);
        let out = round_point(phase + TAU * (k as f32 + 0.5) / SIDES as f32, 0.0, 1.0);
        // The break across the wall's top, facing up and out.
        let rim = [
            CLAY_BREAK.uv(s0, 0.0),
            CLAY_BREAK.uv(s1, 0.0),
            CLAY_BREAK.uv(s1, 1.0),
            CLAY_BREAK.uv(s0, 1.0),
        ];
        let facing = Vec3::Y + 0.3 * out;
        painted_tri(art, [t0, t1, i1], [rim[0], rim[1], rim[2]], 1.0, facing);
        painted_tri(art, [t0, i1, i0], [rim[0], rim[2], rim[3]], 1.0, facing);
        // The inside of the wall, facing in.
        let inner = [
            CLAY_INSIDE.uv(s0, 1.0 - h0 / 0.1),
            CLAY_INSIDE.uv(s1, 1.0 - h1 / 0.1),
            CLAY_INSIDE.uv(s1, 0.8),
            CLAY_INSIDE.uv(s0, 0.8),
        ];
        painted_tri(
            art,
            [i0, i1, f1],
            [inner[0], inner[1], inner[2]],
            0.75,
            -out,
        );
        painted_tri(
            art,
            [i0, f1, f0],
            [inner[0], inner[2], inner[3]],
            0.75,
            -out,
        );
    }
    // The floor inside, in shadow.
    let ring: Vec<Vec3> = (0..SIDES).map(|k| column(k).3).collect();
    let floor_uv = |p: Vec3| CLAY_INSIDE.uv(0.5 + 3.0 * p.x, 0.5 + 3.0 * p.z);
    for k in 1..SIDES - 1 {
        let p = [ring[0], ring[k], ring[k + 1]];
        painted_tri(art, p, p.map(floor_uv), 0.5, Vec3::Y);
    }
}

/// Shard `n`: a curved piece of the urn's wall from `angle` round it and
/// `height` up it, about `size` across, lying on the floor at `at` turned
/// by `yaw`, its outside up if `up` and its inside up otherwise.
#[allow(clippy::too_many_arguments)]
fn shard(art: &mut Art, n: u32, angle: f32, height: f32, size: f32, up: bool, at: Vec2, yaw: f32) {
    const CORNERS: usize = 5;
    // The outline: five corners round the middle, each its own distance
    // out, on the urn's surface.
    let surface = |du: f32, dv: f32, depth: f32| {
        let y = height + dv;
        let r = urn_radius(y);
        round_point(angle + du / r, y, r - depth)
    };
    let outline: Vec<(f32, f32)> = (0..CORNERS)
        .map(|k| {
            let a = TAU * (k as f32 + 0.6 * jitter(n * 8 + k as u32, 80)) / CORNERS as f32;
            let reach = size * (0.55 + 0.45 * jitter(n * 8 + k as u32, 81));
            (reach * a.cos(), 0.8 * reach * a.sin())
        })
        .collect();
    let out_dir = round_point(angle, 0.0, 1.0);
    let middle = surface(0.0, 0.0, 0.0);
    // Where a point falls on the clay: as it was on the urn.
    let on_clay = |du: f32, dv: f32| {
        let s = (0.5 - (angle + du / urn_radius(height + dv)) / TAU).rem_euclid(1.0);
        CLAY.uv(s, 1.0 - (height + dv) / URN_HEIGHT)
    };
    let inside = |du: f32, dv: f32| CLAY_INSIDE.uv(0.5 + 4.0 * du, 0.5 + 4.0 * dv);
    let turn = Quat::from_rotation_y(yaw)
        * Quat::from_rotation_arc(out_dir, if up { Vec3::Y } else { Vec3::NEG_Y });
    placed(art, middle, turn, at, 0.0, |art| {
        art.smooth(40.0, |art| {
            for k in 0..CORNERS {
                let (a, b) = (outline[k], outline[(k + 1) % CORNERS]);
                let p = [
                    surface(0.0, 0.0, 0.0),
                    surface(a.0, a.1, 0.0),
                    surface(b.0, b.1, 0.0),
                ];
                let uv = [on_clay(0.0, 0.0), on_clay(a.0, a.1), on_clay(b.0, b.1)];
                painted_tri(art, p, uv, 1.0, out_dir);
                let p = [
                    surface(0.0, 0.0, URN_WALL),
                    surface(a.0, a.1, URN_WALL),
                    surface(b.0, b.1, URN_WALL),
                ];
                let uv = [inside(0.0, 0.0), inside(a.0, a.1), inside(b.0, b.1)];
                painted_tri(art, p, uv, 0.8, -out_dir);
            }
        });
        // The breaks round its edge.
        for k in 0..CORNERS {
            let (a, b) = (outline[k], outline[(k + 1) % CORNERS]);
            let p = [
                surface(a.0, a.1, 0.0),
                surface(b.0, b.1, 0.0),
                surface(b.0, b.1, URN_WALL),
                surface(a.0, a.1, URN_WALL),
            ];
            let (s0, s1) = (k as f32 / CORNERS as f32, (k + 1) as f32 / CORNERS as f32);
            let uv = [
                CLAY_BREAK.uv(s0, 0.0),
                CLAY_BREAK.uv(s1, 0.0),
                CLAY_BREAK.uv(s1, 1.0),
                CLAY_BREAK.uv(s0, 1.0),
            ];
            let facing = (p[0] + p[1]) / 2.0 - middle;
            painted_tri(art, [p[0], p[1], p[2]], [uv[0], uv[1], uv[2]], 1.0, facing);
            painted_tri(art, [p[0], p[2], p[3]], [uv[0], uv[2], uv[3]], 1.0, facing);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn points(m: Model) -> Vec<Vec3> {
        build(m)
            .vertices
            .iter()
            .map(|v| Vec3::from(v.position))
            .collect()
    }

    fn triangles(m: Model) -> usize {
        build(m).indices.len() / 3
    }

    /// Whether `uv` falls inside `r` on its sheet.
    fn on(r: Rect, uv: [f32; 2]) -> bool {
        let [lo, hi] = [r.uv(0.0, 0.0), r.uv(1.0, 1.0)];
        (lo[0] - 1e-5..=hi[0] + 1e-5).contains(&uv[0])
            && (lo[1] - 1e-5..=hi[1] + 1e-5).contains(&uv[1])
    }

    #[test]
    fn webs_keep_off_the_walls_and_ceiling_and_reach_their_size() {
        let ceiling = CEILING - STAND_OFF + 1e-5;
        let wall = -STAND_OFF + 1e-5;
        let corner = points(Model::CobwebCorner);
        for p in &corner {
            assert!(
                p.x >= -wall && p.z <= wall && p.y <= ceiling,
                "corner web at {p}"
            );
            assert!(
                p.x <= 0.55 && p.z >= -0.55 && p.y >= 0.9,
                "corner web at {p}"
            );
        }
        let (lo, hi) = corner.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), &p| {
            (lo.min(p), hi.max(p))
        });
        assert!(hi.x > 0.42 && lo.z < -0.42, "{lo} {hi}");
        assert!((0.92..1.1).contains(&lo.y), "{lo}");
        // None of it is in the eyes of the tallest, stood in the corner.
        let r = crate::player::RADIUS;
        let eyes = crate::player::every_eyes().into_iter().fold(0.0, f32::max);
        for p in &corner {
            let eye = Vec3::new(p.x.max(r), eyes, p.z.min(-r));
            assert!(
                p.distance(eye) > crate::player::near_corners(),
                "corner web at {p}"
            );
        }

        let span = points(Model::CobwebSpan);
        for p in &span {
            assert!(p.z <= wall && p.y <= ceiling, "span web at {p}");
            assert!(
                p.x.abs() <= 0.45 && p.z >= -0.4 && p.y >= 1.05,
                "span web at {p}"
            );
        }
        let (lo, hi) = span.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), &p| {
            (lo.min(p), hi.max(p))
        });
        assert!(
            hi.x - lo.x > 0.85 && lo.z < -0.32 && lo.y < 1.2,
            "{lo} {hi}"
        );
    }

    #[test]
    fn webs_are_two_sided_and_wear_only_the_web_patches() {
        for m in [Model::CobwebCorner, Model::CobwebSpan] {
            let mesh = build(m);
            let tris: Vec<[Vec3; 3]> = mesh
                .indices
                .chunks(3)
                .map(|t| [0, 1, 2].map(|i| Vec3::from(mesh.vertices[t[i] as usize].position)))
                .collect();
            for &[a, b, c] in &tris {
                let back = tris
                    .iter()
                    .any(|&t| [t, [t[1], t[2], t[0]], [t[2], t[0], t[1]]].contains(&[a, c, b]));
                assert!(back, "{}: no back to the face at {a}", m.name());
            }
            for v in &mesh.vertices {
                assert_eq!(v.layer, layer::CLUTTER);
                assert!(
                    [WEB, WEB_CURTAIN, WEB_TATTER].iter().any(|&r| on(r, v.uv)),
                    "{}: {:?}",
                    m.name(),
                    v.uv
                );
            }
        }
    }

    #[test]
    fn dust_lies_against_the_wall_and_dies_into_the_floor() {
        let mesh = build(Model::Dust);
        let edge = DUST.uv(0.0, 1.0)[1];
        for v in &mesh.vertices {
            let p = Vec3::from(v.position);
            assert!(p.x.abs() <= 0.45 && p.z <= 0.0 && p.z >= -0.3, "{p}");
            assert!(p.y >= 0.0 && p.y <= 0.085, "{p}");
            // The drift's outer edge lies flat on the floor.
            if v.layer == layer::CLUTTER && (v.uv[1] - edge).abs() < 1e-5 {
                assert!(p.y < 0.005, "edge at {p}");
            }
        }
        let top = mesh
            .vertices
            .iter()
            .map(|v| v.position[1])
            .fold(0.0, f32::max);
        assert!(top > 0.06, "{top}");
        // Faces up, as a drift on the floor.
        let up = mesh
            .vertices
            .iter()
            .filter(|v| v.layer == layer::CLUTTER)
            .all(|v| v.normal[1] > 0.3);
        assert!(up);
    }

    #[test]
    fn floor_clutter_lies_about_the_origin() {
        for (m, reach, tall) in [
            (Model::Rubble, 0.3, 0.15),
            (Model::Bones, 0.3, 0.12),
            (Model::Shards, 0.25, 0.1),
            (Model::Urn, 0.13, URN_HEIGHT),
        ] {
            let ps = points(m);
            let low = ps.iter().map(|p| p.y).fold(f32::MAX, f32::min);
            let high = ps.iter().map(|p| p.y).fold(f32::MIN, f32::max);
            assert!(low.abs() < 1e-4, "{} rests at {low}", m.name());
            assert!(high <= tall + 1e-4, "{} is {high} tall", m.name());
            for p in &ps {
                let r = Vec2::new(p.x, p.z).length();
                assert!(r <= reach + 0.02, "{} reaches {r} at {p}", m.name());
            }
        }
        // The rubble is the walls' own stone; the urn fits the circle it is
        // solid within, and is as tall as its clay.
        assert!(
            build(Model::Rubble)
                .vertices
                .iter()
                .all(|v| layer::WALLS.contains(&v.layer))
        );
        let urn = points(Model::Urn);
        assert!(urn.iter().all(|p| Vec2::new(p.x, p.z).length() <= 0.15));
        let high = urn.iter().map(|p| p.y).fold(0.0, f32::max);
        assert!((high - URN_HEIGHT).abs() < 1e-4);
        let wide = urn.iter().map(|p| p.x.abs()).fold(0.0, f32::max);
        assert!((0.12..=0.135).contains(&wide), "{wide}");
    }

    #[test]
    fn clutter_is_cheap() {
        for (m, most) in [
            (Model::CobwebCorner, 200),
            (Model::CobwebSpan, 200),
            (Model::Dust, 150),
            (Model::Shards, 250),
            (Model::Rubble, 160),
            (Model::Bones, 420),
            (Model::Urn, 340),
        ] {
            let n = triangles(m);
            assert!(n <= most, "{}: {n} triangles", m.name());
        }
    }
}
