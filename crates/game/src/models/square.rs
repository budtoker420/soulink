//! What stands about the Town's square and says that people live and trade
//! there: the well in its middle, the lantern posts that light it, a
//! handcart left in the lane, merchants' heaps of goods and plank benches.
//! Each stands on y = 0 about the origin, its front to -Z, and keeps within
//! the radius the Town gives it (`town::FixtureKind::radius`) wherever the
//! player could walk into it: only what is overhead (the well's roof, a
//! lantern on its bracket) reaches further.
//!
//! These are a poor town's things in daily use: weathered, mended and kept,
//! not the dungeon's rot. Their wood is a shade fresher than the dungeon's,
//! their stone dressed, their iron blackened rather than rusted through.

use super::brute::{hull, lid};
use super::fixtures::timber;
use super::*;
use crate::textures::props::{
    BARREL_PROFILE, CRATE_HALF, CRATE_HEIGHT, CRATE_SIDE, CRATE_SPRUNG, CRATE_TOP_BOARDS, STAVES,
};

/// Squared timber in use outdoors: posts, frames, planks.
const TIMBER: Mat = Mat::new(layer::WOOD, 0.8, 0.72, 0.6);
/// Timber the weather has silvered: the well's posts, the cart.
const WEATHERED: Mat = Mat::new(layer::WOOD, 0.72, 0.68, 0.62);
const DARK_TIMBER: Mat = Mat::new(layer::WOOD, 0.5, 0.45, 0.4);
/// Blackened iron: the lantern, the crank, the tyres.
const IRON: Mat = Mat::new(layer::IRON, 0.6, 0.56, 0.52);
const ROPE: Mat = Mat::new(layer::CLOTH, 0.62, 0.52, 0.34);
/// Sacking, and an oiled canvas tarpaulin.
const BURLAP: Mat = Mat::new(layer::CLOTH, 0.6, 0.5, 0.34);
const TARP: Mat = Mat::new(layer::CLOTH, 0.4, 0.38, 0.27);
/// What the dungeon's barrels and crates are tinted with when they are in
/// use here: warmer and a little brighter, the grey of rot gone.
const FRESH: Vec3 = Vec3::new(1.12, 1.05, 0.9);

/// A six-faced solid whose corner on the (+X, top, +Z) side of its own
/// frame, as each flag says, is `corner`'s: wound outwards whichever way
/// that frame turns.
fn solid(art: &mut Art, corner: impl Fn(bool, bool, bool) -> Vec3, m: Mat) {
    let mut c: [Vec3; 8] = std::array::from_fn(|i| corner(i & 1 != 0, i & 2 != 0, i & 4 != 0));
    if (c[1] - c[0]).cross(c[2] - c[0]).dot(c[4] - c[0]) < 0.0 {
        c = std::array::from_fn(|i| c[i ^ 1]);
    }
    art.hexa(c, m);
}

/// A steady pseudo-random number in 0..1 for `k`, by `seed`: how one stone
/// or shingle differs from the next.
fn jitter(k: u32, seed: u32) -> f32 {
    let h = (k.wrapping_mul(2_654_435_761) ^ seed.wrapping_mul(40_503))
        .wrapping_mul(2_246_822_519)
        .rotate_right(13)
        .wrapping_mul(3_266_489_917);
    ((h >> 8) & 0xffff) as f32 / 65_536.0
}

/// A frame whose local Y runs along +X: revolving about it turns something
/// round an axle lying across the model.
fn across_at(p: Vec3) -> Affine3A {
    Affine3A::from_translation(p) * Affine3A::from_rotation_z(-PI / 2.0)
}

/// Adds the triangles of `mesh` that `keep` takes (given their corners in
/// the mesh's own space), placed by `xf` (a rotation, uniform scale and
/// translation), every tint multiplied by `tint`.
fn reuse(
    art: &mut Art,
    mesh: &MeshData,
    xf: Affine3A,
    tint: Vec3,
    keep: impl Fn([Vec3; 3]) -> bool,
) {
    let mut moved = vec![u32::MAX; mesh.vertices.len()];
    for t in mesh.indices.chunks_exact(3) {
        let corners = [0, 1, 2].map(|k| Vec3::from(mesh.vertices[t[k] as usize].position));
        if !keep(corners) {
            continue;
        }
        for &i in t {
            let slot = &mut moved[i as usize];
            if *slot == u32::MAX {
                let mut v = mesh.vertices[i as usize];
                v.position = xf.transform_point3(Vec3::from(v.position)).to_array();
                v.normal = xf
                    .transform_vector3(Vec3::from(v.normal))
                    .normalize()
                    .to_array();
                v.tint = (Vec3::from(v.tint) * tint).to_array();
                *slot = art.mesh.vertices.len() as u32;
                art.mesh.vertices.push(v);
            }
            art.mesh.indices.push(*slot);
        }
    }
}

/// A sack of meal or grain, built standing on its foot about the origin
/// and then placed by `place`: lumpy, slumped (`squash` below 1 settles it
/// lower and wider), gathered and tied with rope at the neck.
fn sack(art: &mut Art, place: Affine3A, squash: f32, m: Mat) {
    let wide = 1.0 + 0.6 * (1.0 - squash);
    let ring =
        |y: f32, rx: f32, rz: f32, dz: f32| (Vec3::new(0.0, y * squash, dz), rx * wide, rz * wide);
    let rings = [
        ring(0.0, 0.07, 0.06, 0.0),
        ring(0.05, 0.088, 0.078, 0.002),
        ring(0.15, 0.084, 0.074, -0.003),
        ring(0.2, 0.034, 0.03, 0.004),
        ring(0.24, 0.042, 0.036, 0.006),
    ];
    let segments = 7;
    art.transformed(place, |a| {
        a.smooth(70.0, |a| {
            hull(a, &rings, (-PI, PI), segments, 1.0, &[], m);
            lid(a, rings[0], (-PI, PI), segments, 1.0, Vec3::ZERO, false, m);
            lid(
                a,
                rings[4],
                (-PI, PI),
                segments,
                1.0,
                Vec3::new(0.0, 0.25 * squash, 0.006),
                true,
                m,
            );
        });
        let neck = 0.2 * squash;
        a.tube(
            Vec3::new(0.0, neck - 0.008, 0.004),
            Vec3::new(0.0, neck + 0.012, 0.005),
            0.04 * wide,
            0.038 * wide,
            6,
            ROPE,
        );
    });
}

// ---------------------------------------------------------------------------
// The well.

/// The kerb: the top of its wall, its corners' radius and how many sides
/// it has; the coping of dressed slabs on it, from its inner to its outer
/// edge; the shaft inside.
const KERB_TOP: f32 = 0.4;
const KERB_R: f32 = 0.395;
const KERB_SIDES: usize = 12;
const COPING: (f32, f32) = (0.262, 0.43);
const SHAFT_R: f32 = 0.27;
/// The posts stand on the coping this far either side.
const WELL_POST_X: f32 = 0.335;
/// The roof: the top of its ridge, its eaves (height, and how far out
/// front and back), and how far it reaches either side.
const RIDGE: f32 = 1.4;
const EAVES: (f32, f32) = (1.12, 0.37);
const ROOF_HALF: f32 = 0.47;
/// The windlass's axle height, and where its bucket hangs.
const WINDLASS: f32 = 0.78;
const BUCKET_AT: Vec3 = Vec3::new(-0.06, 0.44, -0.05);

/// The town's well: a round kerb of hand-laid stone, waist high, capped
/// with dressed slabs, the shaft going down dark to black water. Two posts
/// stand on the kerb carrying a ridge beam and a little pitched roof of
/// wooden shingles, and between them a windlass: a log drum with rope
/// wound on it, an iron crank on the right, the rope running down to a
/// bucket hung over the water. About 0.86 across and 1.43 to the ridge.
pub(super) fn well(art: &mut Art) {
    let n = KERB_SIDES;
    let step = TAU / n as f32;
    // The stones are laid at the dungeon wall's own size: courses about a
    // hand high.
    let density = art.density;
    art.density = 1.0;
    // A footing of bigger stones, stepping in to the kerb's wall.
    art.revolve(
        Affine3A::IDENTITY,
        &[(0.0, 0.42), (0.045, 0.418), (0.06, KERB_R)],
        n,
        0.0,
        false,
        Mat::new(layer::WALL_3, 0.92, 0.86, 0.78),
    );
    art.revolve(
        Affine3A::IDENTITY,
        &[(0.06, KERB_R), (KERB_TOP, KERB_R)],
        n,
        0.0,
        false,
        Mat::new(layer::WALL, 1.12, 1.05, 0.94),
    );
    // The shaft: stone going down into the dark.
    art.revolve(
        Affine3A::IDENTITY,
        &[(KERB_TOP, SHAFT_R), (0.24, SHAFT_R)],
        n,
        0.0,
        false,
        Mat::new(layer::WALL, 0.42, 0.39, 0.35),
    );
    art.revolve(
        Affine3A::IDENTITY,
        &[(0.24, SHAFT_R), (0.07, SHAFT_R)],
        n,
        0.0,
        false,
        Mat::new(layer::WALL, 0.12, 0.11, 0.1),
    );
    art.density = density;
    // Black water far down, a faint cold sheen on it.
    art.revolve(
        Affine3A::IDENTITY,
        &[(0.07, SHAFT_R), (0.07, 0.0)],
        n,
        0.0,
        false,
        Mat::new(layer::PLAIN, 0.03, 0.04, 0.045),
    );
    // The coping: one dressed slab over each side of the kerb, each set a
    // little differently, worn lower at its outer edge.
    let coping = Mat::new(layer::WALL_2, 1.2, 1.14, 1.04);
    for k in 0..n {
        let (a0, a1) = (k as f32 * step, (k + 1) as f32 * step);
        let top = 0.45 + 0.011 * jitter(k as u32, 3);
        let sag = 0.004 + 0.006 * jitter(k as u32, 4);
        solid(
            art,
            |x, up, inner| {
                let a = if x { a1 } else { a0 };
                let r = if inner { COPING.0 } else { COPING.1 };
                let y = match (up, inner) {
                    (false, _) => KERB_TOP - 0.006,
                    (true, true) => top,
                    (true, false) => top - sag,
                };
                Vec3::new(r * a.sin(), y, -r * a.cos())
            },
            coping,
        );
    }
    // The posts, standing on the coping either side.
    for side in [-1.0f32, 1.0] {
        let x = side * WELL_POST_X;
        timber(
            art,
            Vec3::new(x - 0.032, KERB_TOP - 0.01, -0.034),
            Vec3::new(x + 0.032, RIDGE - 0.05, 0.034),
            WEATHERED,
        );
    }
    well_roof(art);
    windlass(art);
}

/// The well's roof: a ridge beam on the posts' heads, a boarded slope
/// either side with four courses of shingles on it, each course's thick
/// butt standing proud of the one below, and a cap along the ridge.
fn well_roof(art: &mut Art) {
    timber(
        art,
        Vec3::new(-ROOF_HALF + 0.02, RIDGE - 0.07, -0.03),
        Vec3::new(ROOF_HALF - 0.02, RIDGE - 0.01, 0.03),
        DARK_TIMBER,
    );
    let peak = RIDGE + 0.005;
    let (drop, run) = (peak - EAVES.0, EAVES.1);
    let len = drop.hypot(run);
    // Past the eaves a little, as shingles hang over.
    let reach = len + 0.035;
    let rows = 4;
    let course = reach / rows as f32;
    for (side, seed) in [(-1.0f32, 10u32), (1.0, 20)] {
        let down = Vec3::new(0.0, -drop, side * run) / len;
        let out = Vec3::new(0.0, run, side * drop) / len;
        let at = |x: f32, s: f32, h: f32| Vec3::Y * peak + Vec3::X * x + down * s + out * h;
        solid(
            art,
            |x, up, far| {
                at(
                    if x { ROOF_HALF } else { -ROOF_HALF },
                    if far { reach } else { 0.0 },
                    if up { 0.0 } else { -0.02 },
                )
            },
            DARK_TIMBER,
        );
        // The shingles, course by course from the eaves up, each course in
        // two runs that meet at a stagger.
        for row in 0..rows {
            let k = seed + row as u32;
            let butt = reach - row as f32 * course;
            let head = (butt - course - 0.04).max(0.0);
            let split = -0.12 + 0.24 * jitter(k, 1);
            for (piece, (x0, x1)) in [
                (-ROOF_HALF - 0.01, split - 0.003),
                (split + 0.003, ROOF_HALF + 0.01),
            ]
            .into_iter()
            .enumerate()
            {
                let k = k * 2 + piece as u32;
                let butt = butt + 0.012 * (jitter(k, 2) - 0.5);
                let shade = 0.48 + 0.14 * jitter(k, 3);
                let m = Mat::new(layer::WOOD, shade, shade * 0.92, shade * 0.82);
                art.with_grain(down, |a| {
                    solid(
                        a,
                        |x, up, far| {
                            let s = if far { butt } else { head };
                            let h = match (up, far) {
                                (false, _) => 0.0005,
                                (true, false) => 0.004,
                                (true, true) => 0.021,
                            };
                            at(if x { x1 } else { x0 }, s, h)
                        },
                        m,
                    );
                });
            }
        }
    }
    // A cap along the ridge over the shingles' heads.
    art.with_grain(Vec3::X, |a| {
        solid(
            a,
            |x, up, back| {
                let x = if x {
                    ROOF_HALF + 0.01
                } else {
                    -ROOF_HALF - 0.01
                };
                let z = if back { 1.0 } else { -1.0 };
                if up {
                    Vec3::new(x, RIDGE + 0.028, z * 0.006)
                } else {
                    Vec3::new(x, RIDGE - 0.03, z * 0.05)
                }
            },
            DARK_TIMBER,
        );
    });
}

/// The windlass between the well's posts: an axle through both, a log
/// drum with the rope wound on it, an iron crank and wooden grip on the
/// right, and the rope down to a bucket hung over the water.
fn windlass(art: &mut Art) {
    let axle = |x: f32| Vec3::new(x, WINDLASS, 0.0);
    // The iron axle, through the posts.
    art.revolve(
        across_at(axle(-WELL_POST_X - 0.045)),
        &[(0.0, 0.014), (2.0 * WELL_POST_X + 0.105, 0.014)],
        6,
        PI / 6.0,
        true,
        IRON,
    );
    // The drum: a log, and the rope wound round part of it.
    art.with_grain(Vec3::X, |a| {
        a.smooth(50.0, |a| {
            a.revolve(
                across_at(axle(-0.29)),
                &[(0.0, 0.05), (0.58, 0.05)],
                8,
                PI / 8.0,
                true,
                WEATHERED,
            );
        });
    });
    art.smooth(50.0, |a| {
        a.revolve(
            across_at(axle(-0.15)),
            &[(0.0, 0.056), (0.18, 0.056)],
            8,
            PI / 8.0,
            true,
            ROPE,
        );
    });
    // The crank: a bent iron arm down from the axle's end, a wooden grip
    // on it.
    let elbow = Vec3::new(WELL_POST_X + 0.06, WINDLASS - 0.12, -0.03);
    art.beam(
        axle(WELL_POST_X + 0.06),
        elbow,
        Vec2::new(0.011, 0.007),
        Vec2::new(0.011, 0.007),
        IRON,
    );
    art.with_grain(Vec3::X, |a| {
        a.limb(
            elbow - Vec3::X * 0.004,
            elbow + Vec3::X * 0.046,
            0.011,
            0.01,
            6,
            TIMBER,
        );
    });
    // The rope off the front of the drum, down to the bucket's bail.
    let bail = BUCKET_AT + Vec3::Y * 0.17;
    art.limb(
        Vec3::new(BUCKET_AT.x, WINDLASS, -0.054),
        bail,
        0.0065,
        0.006,
        4,
        ROPE,
    );
    bucket(art, BUCKET_AT);
}

/// A wooden bucket standing on `foot`: tapering staves, dark and wet
/// inside, two iron hoops, an iron bail over the top.
fn bucket(art: &mut Art, foot: Vec3) {
    let place = Affine3A::from_translation(foot);
    let (h, r0, r1) = (0.13, 0.06, 0.073);
    art.with_grain(Vec3::Y, |a| {
        a.revolve(
            place,
            &[(0.0, 0.0), (0.0, r0), (h, r1), (h, r1 - 0.007)],
            8,
            PI / 8.0,
            false,
            TIMBER,
        );
    });
    art.revolve(
        place,
        &[(h, r1 - 0.007), (0.03, r0 - 0.006), (0.03, 0.0)],
        8,
        PI / 8.0,
        false,
        Mat::new(layer::WOOD, 0.25, 0.22, 0.2),
    );
    for y in [0.025f32, 0.105] {
        let r = r0 + (r1 - r0) * y / h + 0.003;
        art.revolve(
            place,
            &[(y - 0.008, r), (y + 0.008, r + 0.0015)],
            8,
            PI / 8.0,
            false,
            IRON,
        );
    }
    let p = |x: f32, y: f32| foot + Vec3::new(x, y, 0.0);
    art.smooth(60.0, |a| {
        a.sweep(
            &[
                (p(r1 + 0.004, h - 0.02), 0.0045, 0.0045),
                (p(0.045, h + 0.038), 0.0045, 0.0045),
                (p(-0.045, h + 0.038), 0.0045, 0.0045),
                (p(-r1 - 0.004, h - 0.02), 0.0045, 0.0045),
            ],
            4,
            PI / 4.0,
            Vec3::Z,
            true,
            IRON,
        );
    });
}

// ---------------------------------------------------------------------------
// The lantern post.

/// Where a lantern post's light burns, in its model space: in the middle
/// of the lantern, which hangs from the bracket out in front of the post.
pub const LANTERN_FLAME: Vec3 = Vec3::new(0.0, 1.125, -0.31);
/// The lantern's glazed body: its bottom and top, and how far out from
/// the middle its panes are and reach either side.
const LANTERN_BODY: (f32, f32) = (1.05, 1.2);
const PANE: f32 = 0.054;
const PANE_HALF: f32 = 0.0515;
/// Its corner bars: how far out from the middle, and half their width.
const LANTERN_BAR: (f32, f32) = (0.058, 0.0065);

/// A lantern on a post: a squared post set in a block of stone, capped,
/// with a bracket arm and its brace out in front at the top, and hung from
/// the arm on a hook and ring an iron lantern: a square cage of four panes
/// of horn between corner bars, a bar down the middle of each, a pierced
/// pyramid cap and a drip below. Its panes are [`Model::LanternGlass`].
/// About 1.47 tall; nothing but the post and its block below 0.9.
pub(super) fn lantern_post(art: &mut Art) {
    art.block(
        Vec3::new(-0.069, 0.0, -0.069),
        Vec3::new(0.069, 0.075, 0.069),
        Mat::new(layer::WALL_2, 1.05, 1.0, 0.92),
    );
    let top = 1.43;
    art.with_grain(Vec3::Y, |a| {
        a.taper(
            Affine3A::IDENTITY,
            0.07,
            Vec2::splat(0.031),
            top,
            Vec2::splat(0.027),
            WEATHERED,
        );
    });
    art.taper(
        Affine3A::IDENTITY,
        top,
        Vec2::splat(0.038),
        top + 0.045,
        Vec2::ZERO,
        DARK_TIMBER,
    );
    // The bracket: an arm through the post and a brace under it.
    let c = LANTERN_FLAME;
    timber(
        art,
        Vec3::new(-0.021, 1.335, c.z - 0.05),
        Vec3::new(0.021, 1.38, 0.045),
        TIMBER,
    );
    art.with_grain(Vec3::new(0.0, 1.0, -1.0), |a| {
        a.beam(
            Vec3::new(0.0, 1.13, -0.028),
            Vec3::new(0.0, 1.345, -0.215),
            Vec2::splat(0.0135),
            Vec2::splat(0.0135),
            TIMBER,
        );
    });
    // The hook and the ring the lantern hangs by.
    let ring = Vec3::new(c.x, 1.303, c.z);
    art.beam(
        Vec3::new(c.x, 1.338, c.z),
        ring + Vec3::Y * 0.012,
        Vec2::splat(0.004),
        Vec2::splat(0.004),
        IRON,
    );
    art.transformed(
        Affine3A::from_rotation_translation(Quat::from_rotation_z(PI / 2.0), ring),
        |a| a.hoop(Vec3::ZERO, Vec2::splat(0.016), 0.0038, 6, 3, IRON),
    );
    lantern(art, c);
}

/// The lantern's iron, about its middle `c`.
fn lantern(art: &mut Art, c: Vec3) {
    let (y0, y1) = LANTERN_BODY;
    let at = |x: f32, y: f32, z: f32| Vec3::new(c.x + x, y, c.z + z);
    let plate = 0.066;
    // Bottom and top plates, the cap and its chimney, the drip.
    art.block(at(-plate, y0 - 0.014, -plate), at(plate, y0, plate), IRON);
    art.block(at(-plate, y1, -plate), at(plate, y1 + 0.014, plate), IRON);
    art.taper(
        Affine3A::from_translation(at(0.0, 0.0, 0.0)),
        y1 + 0.014,
        Vec2::splat(0.062),
        y1 + 0.072,
        Vec2::splat(0.014),
        IRON,
    );
    art.lathe(
        Affine3A::from_translation(at(0.0, y1 + 0.066, 0.0)),
        &[(0.0, 0.016), (0.024, 0.016)],
        6,
        PI / 6.0,
        IRON,
    );
    art.cone(
        at(0.0, y0 - 0.013, 0.0),
        at(0.0, y0 - 0.045, 0.0),
        0.022,
        4,
        IRON,
    );
    // The corner bars, and a bar down the middle of each pane.
    let (out, half) = LANTERN_BAR;
    for (sx, sz) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        let (x, z) = (sx * out, sz * out);
        art.block(at(x - half, y0, z - half), at(x + half, y1, z + half), IRON);
    }
    let (near, far) = (PANE + 0.0005, PANE + 0.004);
    for side in [-1.0f32, 1.0] {
        let (a, b) = if side < 0.0 {
            (-far, -near)
        } else {
            (near, far)
        };
        art.block(at(-0.0035, y0, a), at(0.0035, y1, b), IRON);
        art.block(at(a, y0, -0.0035), at(b, y1, 0.0035), IRON);
    }
}

/// The lantern's four panes of horn, drawn glowing in the post's model
/// space: each a little fan about its middle, warm yellow where the flame
/// behind it shows through and deepening to amber at its edges.
pub(super) fn lantern_glass(art: &mut Art) {
    let c = LANTERN_FLAME;
    let (y0, y1) = LANTERN_BODY;
    let first = art.mesh.vertices.len();
    let m = Mat::new(layer::PLAIN, 1.0, 1.0, 1.0);
    for out in [Vec3::NEG_Z, Vec3::X, Vec3::Z, Vec3::NEG_X] {
        let across = Vec3::Y.cross(out) * PANE_HALF;
        let base = Vec3::new(c.x, 0.0, c.z) + out * PANE;
        let corners = [
            base - across + Vec3::Y * y0,
            base + across + Vec3::Y * y0,
            base + across + Vec3::Y * y1,
            base - across + Vec3::Y * y1,
        ];
        let middle = base + Vec3::Y * c.y;
        for k in 0..4 {
            let (p, q) = (corners[k], corners[(k + 1) % 4]);
            if (p - middle).cross(q - middle).dot(out) > 0.0 {
                art.tri(middle, p, q, m);
            } else {
                art.tri(middle, q, p, m);
            }
        }
    }
    let core = Vec3::new(1.0, 0.8, 0.46);
    let edge = Vec3::new(0.66, 0.38, 0.15);
    let corner = Vec3::new(PANE, 0.0, PANE_HALF).length();
    let far = corner.hypot((y1 - c.y).max(c.y - y0));
    for v in &mut art.mesh.vertices[first..] {
        let d = Vec3::from(v.position).distance(c);
        let t = ((d - PANE) / (far - PANE)).clamp(0.0, 1.0);
        v.tint = core.lerp(edge, t).to_array();
    }
}

// ---------------------------------------------------------------------------
// The cart.

/// The cart's wheels: their radius, how far out each stands from the
/// middle, and the width of their rims; where the axle is along the cart.
const WHEEL_R: f32 = 0.18;
const WHEEL_X: f32 = 0.235;
const RIM: f32 = 0.028;
const CART_AXLE_Z: f32 = 0.16;
/// The shafts: how far ahead of the axle they reach and how high above it
/// they run, and their half width and depth at the bed and at the tips.
const SHAFT_TIP: f32 = 0.6;
const SHAFT_X: f32 = 0.12;
const SHAFT_Y: f32 = 0.025;
const SHAFT_HALF: Vec2 = Vec2::new(0.017, 0.02);
const TIP_HALF: Vec2 = Vec2::new(0.012, 0.014);
/// The bed: from its front to its back, as measured from the axle, and
/// half its width.
const BED: (f32, f32) = (-0.24, 0.27);
const BED_HALF: f32 = 0.185;

/// How far the cart tips forward, in radians, to rest its shafts' tips on
/// the ground with its wheels on it too.
pub(super) fn cart_tilt() -> f32 {
    let y = SHAFT_Y - TIP_HALF.y;
    y.atan2(SHAFT_TIP) + (WHEEL_R / y.hypot(SHAFT_TIP)).asin()
}

/// A two-wheeled handcart left standing, tipped forward on its shafts'
/// tips: a box bed of boards on two long shafts that run on ahead for
/// handles, an axle tree under it, spoked wheels shod with iron. In its
/// bed a rolled tarpaulin against the front board and two sacks. Its
/// length lies along Z, the shafts to the front (-Z); about 0.8 long and
/// 0.53 across the wheels.
pub(super) fn cart(art: &mut Art) {
    let tilt = cart_tilt();
    let bed = Affine3A::from_translation(Vec3::new(0.0, WHEEL_R, CART_AXLE_Z))
        * Affine3A::from_rotation_x(-tilt);
    art.transformed(bed, |a| {
        let (front, back) = BED;
        let floor = (0.045, 0.063);
        // The floor, its boards running along the cart.
        timber(
            a,
            Vec3::new(-BED_HALF + 0.01, floor.0, front),
            Vec3::new(BED_HALF - 0.01, floor.1, back),
            WEATHERED,
        );
        // The sides, the front board and the lower tailboard.
        for side in [-1.0f32, 1.0] {
            let (x0, x1) = if side < 0.0 {
                (-BED_HALF, -BED_HALF + 0.02)
            } else {
                (BED_HALF - 0.02, BED_HALF)
            };
            timber(
                a,
                Vec3::new(x0, floor.0, front),
                Vec3::new(x1, 0.17, back),
                WEATHERED,
            );
            // A stake up each corner, standing proud.
            for z in [front + 0.012, back - 0.012] {
                timber(
                    a,
                    Vec3::new(side * (BED_HALF + 0.007) - 0.011, floor.0, z - 0.012),
                    Vec3::new(side * (BED_HALF + 0.007) + 0.011, 0.2, z + 0.012),
                    DARK_TIMBER,
                );
            }
        }
        timber(
            a,
            Vec3::new(-BED_HALF + 0.02, floor.1, front),
            Vec3::new(BED_HALF - 0.02, 0.17, front + 0.02),
            WEATHERED,
        );
        timber(
            a,
            Vec3::new(-BED_HALF + 0.02, floor.1, back - 0.02),
            Vec3::new(BED_HALF - 0.02, 0.145, back),
            WEATHERED,
        );
        // The shafts, under the bed and on ahead, worn narrower at the
        // grips; a bar between them in front of the bed.
        for side in [-1.0f32, 1.0] {
            let x = side * SHAFT_X;
            a.with_grain(Vec3::Z, |a| {
                a.beam(
                    Vec3::new(x, SHAFT_Y, back),
                    Vec3::new(x, SHAFT_Y, -SHAFT_TIP),
                    SHAFT_HALF,
                    TIP_HALF,
                    TIMBER,
                );
            });
        }
        a.with_grain(Vec3::X, |a| {
            a.beam(
                Vec3::new(-SHAFT_X, SHAFT_Y, -0.36),
                Vec3::new(SHAFT_X, SHAFT_Y, -0.36),
                Vec2::splat(0.011),
                Vec2::splat(0.011),
                TIMBER,
            );
            // The axle tree.
            a.beam(
                Vec3::new(-WHEEL_X, 0.0, 0.0),
                Vec3::new(WHEEL_X, 0.0, 0.0),
                Vec2::splat(0.022),
                Vec2::splat(0.022),
                DARK_TIMBER,
            );
        });
        // A tarpaulin rolled up against the front board, and two sacks
        // lying in the bed.
        let roll = 0.04;
        a.smooth(60.0, |a| {
            a.revolve(
                across_at(Vec3::new(-0.15, floor.1 + roll, front + 0.02 + roll)),
                &[
                    (0.0, roll - 0.006),
                    (0.008, roll),
                    (0.292, roll),
                    (0.3, roll - 0.006),
                ],
                7,
                0.0,
                true,
                TARP,
            );
        });
        for (x, z, turn, squash) in [
            (-0.075f32, 0.1f32, 0.15f32, 0.85f32),
            (0.08, 0.12, -0.25, 0.8),
        ] {
            // Lying on its side, its neck to the back, settled into the bed.
            let lie = Affine3A::from_translation(Vec3::new(x, floor.1 + 0.06, z - 0.09))
                * Affine3A::from_rotation_y(turn)
                * Affine3A::from_rotation_x(PI / 2.0);
            sack(a, lie, squash, BURLAP);
        }
    });
    // The wheels, upright on the ground whatever the tilt.
    for side in [-1.0f32, 1.0] {
        wheel(art, Vec3::new(side * WHEEL_X, WHEEL_R, CART_AXLE_Z));
    }
}

/// A spoked wheel about `hub`, in the plane across X: a wooden felloe in
/// ten pieces shod with an iron tyre, six spokes, a turned hub on the
/// axle. A corner of the tyre is at the bottom, on the ground.
fn wheel(art: &mut Art, hub: Vec3) {
    let sides = 10;
    let phase = PI / 2.0;
    let inner = WHEEL_R - 0.032;
    let start = hub - Vec3::X * (RIM / 2.0);
    art.revolve(
        across_at(start),
        &[(RIM, WHEEL_R), (RIM, inner), (0.0, inner), (0.0, WHEEL_R)],
        sides,
        phase,
        false,
        WEATHERED,
    );
    art.revolve(
        across_at(start),
        &[(0.0, WHEEL_R), (RIM, WHEEL_R)],
        sides,
        phase,
        false,
        IRON,
    );
    for k in 0..6 {
        let a = TAU * k as f32 / 6.0 + 0.2;
        let dir = Vec3::new(0.0, a.cos(), a.sin());
        art.with_grain(dir, |a| {
            a.beam(
                hub + dir * 0.03,
                hub + dir * (inner + 0.004),
                Vec2::new(0.009, 0.011),
                Vec2::new(0.007, 0.009),
                TIMBER,
            );
        });
    }
    art.smooth(50.0, |a| {
        a.lathe(
            across_at(hub - Vec3::X * 0.04),
            &[(0.0, 0.022), (0.025, 0.036), (0.055, 0.036), (0.08, 0.022)],
            6,
            0.0,
            DARK_TIMBER,
        );
    });
}

// ---------------------------------------------------------------------------
// The merchants' heaps.

/// A cask in use: the dungeon barrel's painted staves (hoops and all)
/// over a plainer, lighter build, tinted fresh, its head sunk inside a rim
/// of the staves' ends; with `both` its foot is finished the same, for a
/// cask lying on its side. About 0.33 across and 0.44 tall, standing on
/// y = 0 about the origin.
fn cask(art: &mut Art, place: Affine3A, both: bool) {
    let n = 12;
    let profile: Vec<(f32, f32)> = [0, 1, 3, 5, 6].map(|i| BARREL_PROFILE[i]).to_vec();
    let (h, end_r) = profile[profile.len() - 1];
    let fresh = Mat::new(layer::PROPS, FRESH.x, FRESH.y, FRESH.z);
    let head = Mat::new(layer::WOOD, 0.78, 0.7, 0.58);
    let shadow = Mat::new(layer::WOOD, 0.35, 0.31, 0.27);
    art.transformed(place, |a| {
        a.wrapped(
            layer::PROPS,
            STAVES,
            Vec3::ZERO,
            Vec3::Y * h,
            Vec3::NEG_Z,
            TAU,
            |a| {
                a.smooth(25.0, |a| {
                    a.revolve(Affine3A::IDENTITY, &profile, n, 0.0, false, fresh);
                });
            },
        );
        let rim = end_r - 0.014;
        let sunk = 0.018;
        a.revolve(
            Affine3A::IDENTITY,
            &[(h, end_r), (h, rim)],
            n,
            0.0,
            false,
            Mat::new(layer::WOOD, 0.62, 0.55, 0.45),
        );
        a.revolve(
            Affine3A::IDENTITY,
            &[(h, rim), (h - sunk, rim)],
            n,
            0.0,
            false,
            shadow,
        );
        a.with_grain(Vec3::X, |a| {
            a.revolve(
                Affine3A::IDENTITY,
                &[(h - sunk, rim), (h - sunk, 0.0)],
                n,
                0.0,
                false,
                head,
            );
        });
        if both {
            // The same seen from below: each part wound to face out of
            // the foot.
            a.revolve(
                Affine3A::IDENTITY,
                &[(0.0, rim), (0.0, profile[0].1)],
                n,
                0.0,
                false,
                Mat::new(layer::WOOD, 0.62, 0.55, 0.45),
            );
            a.revolve(
                Affine3A::IDENTITY,
                &[(sunk, rim), (0.0, rim)],
                n,
                0.0,
                false,
                shadow,
            );
            a.with_grain(Vec3::X, |a| {
                a.revolve(
                    Affine3A::IDENTITY,
                    &[(sunk, 0.0), (sunk, rim)],
                    n,
                    0.0,
                    false,
                    Mat::new(layer::WOOD, 0.7, 0.62, 0.5),
                );
            });
        }
    });
}

/// The dungeon's crate, mended and in use: its torn-up board gone and a
/// new plank nailed over the gap, tinted fresh. Placed by `place`.
fn mended_crate(art: &mut Art, place: Affine3A) {
    let top = CRATE_HEIGHT;
    reuse(art, &build(Model::Crate), place, FRESH, |t| {
        (t[0].y + t[1].y + t[2].y) / 3.0 <= top + 1e-3
    });
    let bw = 2.0 * CRATE_HALF / CRATE_TOP_BOARDS as f32;
    let z = -CRATE_HALF + (CRATE_SPRUNG as f32 + 0.5) * bw;
    art.transformed(place, |a| {
        timber(
            a,
            Vec3::new(-CRATE_HALF - 0.004, top, z - bw / 2.0 + 0.004),
            Vec3::new(CRATE_HALF + 0.004, top + 0.013, z + bw / 2.0 - 0.004),
            Mat::new(layer::WOOD, 0.95, 0.85, 0.68),
        );
    });
}

/// A small nailed box, its sides wearing the crate's picture shrunk to
/// fit, its lid plain boards. `half` is half its width and depth.
fn box_of_goods(art: &mut Art, place: Affine3A, half: Vec2, height: f32) {
    let first = art.mesh.vertices.len();
    art.block(
        Vec3::new(-half.x, 0.0, -half.y),
        Vec3::new(half.x, height, half.y),
        Mat::new(layer::PROPS, FRESH.x, FRESH.y, FRESH.z),
    );
    for v in &mut art.mesh.vertices[first..] {
        let (p, n) = (Vec3::from(v.position), Vec3::from(v.normal));
        if n.y.abs() > 0.5 {
            v.layer = layer::WOOD;
            v.tint = [0.86, 0.77, 0.62];
            v.uv = [p.x * 2.0, p.z * 2.0];
        } else {
            let s = if n.x.abs() > 0.5 {
                (p.z * n.x.signum() + half.y) / (2.0 * half.y)
            } else {
                (-p.x * n.z.signum() + half.x) / (2.0 * half.x)
            };
            v.uv = CRATE_SIDE.uv(s, 1.0 - p.y / height);
        }
    }
    for v in &mut art.mesh.vertices[first..] {
        v.position = place.transform_point3(Vec3::from(v.position)).to_array();
        v.normal = place
            .transform_vector3(Vec3::from(v.normal))
            .normalize()
            .to_array();
    }
}

/// A merchant's heap of goods waiting to be sold or carried off: a crate
/// with a small box on it, a cask standing beside them and another lying
/// on its side in front, sacks slumped against them. About 0.8 across and
/// 0.48 tall.
pub(super) fn stack(art: &mut Art) {
    let place = |x: f32, y: f32, z: f32, turn: f32, scale: f32| {
        Affine3A::from_scale_rotation_translation(
            Vec3::splat(scale),
            Quat::from_rotation_y(turn),
            Vec3::new(x, y, z),
        )
    };
    let k = 0.85;
    mended_crate(art, place(0.13, 0.0, 0.11, 0.2, k));
    box_of_goods(
        art,
        place(0.11, (CRATE_HEIGHT + 0.013) * k, 0.12, -0.35, 1.0),
        Vec2::new(0.11, 0.085),
        0.15,
    );
    cask(art, place(-0.225, 0.0, 0.12, 0.6, 0.95), false);
    // On its side across the front, along X, a hoop's width off the
    // ground.
    let r = BARREL_PROFILE[3].1 * 0.8;
    let h = BARREL_PROFILE[6].0 * 0.8;
    let lying = Affine3A::from_translation(Vec3::new(-0.04, r, -0.22))
        * Affine3A::from_rotation_y(0.12)
        * Affine3A::from_translation(Vec3::new(-h / 2.0, 0.0, 0.0))
        * Affine3A::from_rotation_z(-PI / 2.0)
        * Affine3A::from_scale(Vec3::splat(0.8));
    cask(art, lying, true);
    // Sacks: one slumped against the standing cask, one leaning on the
    // crate.
    let lean = |x: f32, z: f32, turn: f32, back: f32| {
        Affine3A::from_translation(Vec3::new(x, 0.0, z))
            * Affine3A::from_rotation_y(turn)
            * Affine3A::from_rotation_x(back)
    };
    for (at, squash, m) in [
        (lean(-0.3, -0.02, 0.9, 0.22), 0.8, BURLAP),
        (
            lean(0.25, -0.17, -0.5, 0.18),
            0.9,
            Mat::new(layer::CLOTH, 0.52, 0.46, 0.33),
        ),
    ] {
        // Leaning tips its foot; it settles back onto the ground.
        let first = art.mesh.vertices.len();
        sack(art, at, squash, m);
        let low = art.mesh.vertices[first..]
            .iter()
            .map(|v| v.position[1])
            .fold(f32::MAX, f32::min);
        for v in &mut art.mesh.vertices[first..] {
            v.position[1] -= low;
        }
    }
}

// ---------------------------------------------------------------------------
// The bench.

/// A plain bench: two planks side by side on a trestle at each end (two
/// splayed legs under a cross-piece, braced low), a rail between the
/// trestles. Its length lies across X; about 0.61 long and 0.25 high.
pub(super) fn bench(art: &mut Art) {
    let (seat, thick) = (0.25, 0.034);
    let (half_x, half_z) = (0.305, 0.064);
    // The planks, one a shade darker, with a sliver of gap between.
    for (z0, z1, m) in [
        (-half_z, -0.002, TIMBER),
        (0.002, half_z, Mat::new(layer::WOOD, 0.74, 0.66, 0.55)),
    ] {
        timber(
            art,
            Vec3::new(-half_x, seat - thick, z0),
            Vec3::new(half_x, seat, z1),
            m,
        );
    }
    for side in [-1.0f32, 1.0] {
        let x = side * 0.235;
        // The cross-piece under the planks.
        timber(
            art,
            Vec3::new(x - 0.02, seat - thick - 0.03, -0.075),
            Vec3::new(x + 0.02, seat - thick, 0.075),
            WEATHERED,
        );
        // Two legs splayed front and back, and outwards a little, sawn
        // level at the foot.
        let head = seat - thick - 0.02;
        for z in [-1.0f32, 1.0] {
            let centre = |y: f32| {
                let k = 1.0 - y / head;
                Vec3::new(x + side * 0.02 * k, y, z * (0.045 + 0.047 * k))
            };
            art.with_grain(Vec3::Y, |a| {
                solid(
                    a,
                    |px, up, pz| {
                        let sx = if px { 0.016 } else { -0.016 };
                        let sz = if pz { 0.016 } else { -0.016 };
                        centre(if up { head } else { 0.0 }) + Vec3::new(sx, 0.0, sz)
                    },
                    WEATHERED,
                );
            });
        }
        // Braced low between the legs.
        art.with_grain(Vec3::Z, |a| {
            a.beam(
                Vec3::new(x + side * 0.014, 0.07, -0.08),
                Vec3::new(x + side * 0.014, 0.07, 0.08),
                Vec2::splat(0.011),
                Vec2::splat(0.011),
                WEATHERED,
            );
        });
    }
    art.with_grain(Vec3::X, |a| {
        a.beam(
            Vec3::new(-0.25, 0.07, 0.0),
            Vec3::new(0.25, 0.07, 0.0),
            Vec2::splat(0.012),
            Vec2::splat(0.012),
            WEATHERED,
        );
    });
}
