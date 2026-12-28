//! Builds [Town] as it is seen (spec 4.1b): the ground of the square, the
//! houses round it, the town's wall and its gate, and the dark roofs, the
//! steeple, the tower and the trees seen beyond them, all as one static
//! mesh, and the lit windows that glow in the house fronts. What stands
//! where is [`dungeon::town`]; what stands on the square (people, stalls,
//! lanterns) is drawn by [`crate::town_art`].
//!
//! World layout as everywhere: tile `(x, y)` covers `x..x+1` along world X
//! and `y..y+1` along world Z, +Y up. There is no ceiling: the town is
//! under the open sky.
//!
//! The houses stand along the edge of the open ground. Each straight run of
//! house fronts is cut into houses two to four tiles wide, each a closed
//! solid of its own: a ground storey of rubble or timber and plaster, an
//! upper storey that jetties out over the square on brackets, and a steep
//! roof of shingles or thatch, its ridge along the front or its gable end
//! to the square. Being closed, no house shows the sky through itself, and
//! where houses of different heights meet, the taller one's side and gable
//! stand over the lower roof. At an outside corner the house on the
//! east-west front turns the corner, its side the first stretch of the
//! other front; at an inside corner it reaches on behind the other front's
//! houses, so the corner is filled. Only what can be seen from the open
//! ground is built: nothing under the ground storeys, no backs below the
//! roofs of the houses behind.
//!
//! There is no shadow casting, so the shade light cannot give is baked into
//! the vertex tints, as in [`crate::floor_mesh`]: walls dark at their foot
//! and under the jetties and eaves, into inside corners and under every
//! overhang; the ground dark along the walls, darker in the corners and in
//! the lane, with slow damp and worn patches across the square.

use std::f32::consts::TAU;

use dungeon::{Front, Mark, TownPlan};
use engine::{
    MeshData, Scene, Vertex,
    glam::{Mat4, Vec2, Vec3},
};

use crate::{
    actors::{ModelSet, standing},
    models::Model,
    textures::layer,
};

/// A lit window in a house front, glowing from inside.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Window {
    /// The middle of its pane, in world space, on the face of the house.
    pub pos: Vec3,
    /// Out of the house, into the square: a unit vector on the ground.
    pub facing: Vec2,
    /// Its width and height.
    pub size: Vec2,
}

// ---------------------------------------------------------------------------
// Measurements, in tiles. The player's eyes are at 0.82.

/// A house's ground storey: from the ground to where its upper storey sits.
const GROUND_STOREY: (f32, f32) = (1.15, 1.38);
/// How far a timber upper storey jetties out over the square.
const JETTY: (f32, f32) = (0.15, 0.21);
/// A house's eaves: the top of its walls, under the roof.
pub const EAVES: (f32, f32) = (2.25, 2.75);
/// How far a house's ridge rises over its eaves.
const RISE: (f32, f32) = (1.0, 1.45);
/// How deep a house is, from its front back into the block.
const DEPTH: (f32, f32) = (1.2, 1.5);
/// How deep a house at an outside corner is: the first house round the
/// corner stands against its back.
const CORNER_DEPTH: f32 = 1.4;
/// How far a house on an east-west front reaches past an inside corner,
/// behind the houses of the other front, to fill the corner.
const CORNER_REACH: f32 = DEPTH.1;
/// How wide houses are cut, as near as the fronts allow.
const HOUSE_WIDTH: f32 = 2.7;
/// The narrowest a house is cut where a front allows more than one.
const HOUSE_NARROWEST: f32 = 1.9;
/// How far the eaves overhang the front and back walls, and a roof's verge
/// a free gable.
const EAVE_OUT: f32 = 0.2;
const VERGE_OUT: f32 = 0.12;
/// How far the roof of a house with its gable to the square reaches out
/// over that gable.
const GABLE_OUT: f32 = 0.16;
/// How thick a roof of shingles and one of thatch is at its edges.
const SHINGLE_THICK: f32 = 0.06;
const THATCH_THICK: f32 = 0.15;
/// The timbers of a framed storey: how broad and how far proud of the
/// plaster.
const TIMBER: f32 = 0.09;
const TIMBER_PROUD: f32 = 0.035;
/// A door: its width, and the most its height may be.
const DOOR_WIDTH: f32 = 0.48;
const DOOR_HEIGHT: f32 = 1.02;
/// The lowest a window's sill may sit.
pub const SILL_LEAST: f32 = 0.45;
/// How far in front of its wall a window's glass sits, and a lit window's
/// glow a little further.
const PANE_PROUD: f32 = 0.012;
const GLOW_PROUD: f32 = 0.02;

/// The town's wall: the height of its walkway, how thick it is, and how far
/// it runs along the north side either way, far past the square into the
/// night.
pub const RAMPART_HEIGHT: f32 = 4.6;
const RAMPART_THICK: f32 = 1.2;
const RAMPART_SPAN: (f32, f32) = (-30.0, 57.0);
/// Its merlons: width, the crenel between, height and depth.
const MERLON: (f32, f32, f32, f32) = (0.5, 0.36, 0.62, 0.4);
/// The coping course along the top of its face: how tall, how proud.
const COPING: (f32, f32) = (0.14, 0.06);
/// The rampart's dressed stone: one picture every this many tiles.
const ASHLAR: f32 = 1.25;

/// The gate: half the width of its opening, where its arch springs, and how
/// far back its doors are set in the wall.
const GATE_HALF: f32 = 0.85;
const GATE_SPRING: f32 = 1.75;
const GATE_RECESS: f32 = 0.45;
/// The band of voussoirs round the arch: how broad and how proud.
const ARCHIVOLT: (f32, f32) = (0.2, 0.05);
/// The towers either side of the gate: how far their inner faces are from
/// its middle, how wide they are, how far they stand into the square (the
/// batter at their foot a little further), and how tall.
const TOWER_INNER: f32 = 1.15;
const TOWER_WIDTH: f32 = 1.25;
const TOWER_OUT: f32 = 0.2;
const BATTER: (f32, f32) = (0.1, 0.55);
pub const TOWER_HEIGHT: f32 = 6.4;

/// The well's ring of big setts: inner and outer radius about its middle.
const WELL_RING: (f32, f32) = (0.52, 1.0);
/// The gutter down the south of the square and the lane: half its width
/// and how deep it is sunk.
const GUTTER: (f32, f32) = (0.1, 0.035);

/// A lit window's glow: firelight seen through horn or thick glass, a
/// deep amber (linear RGB), and how strong at full.
pub const WINDOW_GLOW: Vec3 = Vec3::new(1.0, 0.5, 0.17);
pub const WINDOW_STRENGTH: f32 = 1.3;
/// An unlit window's glass: near black, a little cold.
const DARK_GLASS: Vec3 = Vec3::new(0.11, 0.11, 0.125);

// ---------------------------------------------------------------------------
// Numbers from places.

fn hash(a: i32, b: i32, c: u32) -> u32 {
    let mut h = (a as u32).wrapping_mul(0x9e37_79b1)
        ^ (b as u32).wrapping_mul(0x85eb_ca77)
        ^ c.wrapping_mul(0xc2b2_ae3d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^ (h >> 15)
}

/// A run of numbers from 0 to 1 drawn from one seed: a house's character.
struct Dice(u32);

impl Dice {
    fn roll(&mut self) -> f32 {
        self.0 = hash(self.0 as i32, 0x51, 0x7e3);
        (self.0 & 0xffff) as f32 / 65535.0
    }

    fn within(&mut self, (a, b): (f32, f32)) -> f32 {
        a + (b - a) * self.roll()
    }

    fn chance(&mut self, p: f32) -> bool {
        self.roll() < p
    }
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// `table` (heights rising, with a value at each) read at `x`, straight
/// between its points and held flat beyond its ends.
fn ramp(table: &[(f32, f32)], x: f32) -> f32 {
    let i = table.iter().rposition(|&(h, _)| h <= x).unwrap_or(0);
    let i = i.min(table.len() - 2);
    let ((x0, k0), (x1, k1)) = (table[i], table[i + 1]);
    k0 + (k1 - k0) * ((x - x0) / (x1 - x0)).clamp(0.0, 1.0)
}

/// Smooth value noise over the ground, about 0 to 1, with cells `cell`
/// tiles across.
fn ground_noise(x: f32, z: f32, cell: f32, seed: u32) -> f32 {
    let (gx, gz) = (x / cell, z / cell);
    let (ix, iz) = (gx.floor(), gz.floor());
    let fade = |t: f32| t * t * (3.0 - 2.0 * t);
    let (tx, tz) = (fade(gx - ix), fade(gz - iz));
    let at =
        |dx: i32, dz: i32| (hash(ix as i32 + dx, iz as i32 + dz, seed) & 0xffff) as f32 / 65535.0;
    let top = at(0, 0) + (at(1, 0) - at(0, 0)) * tx;
    let bottom = at(0, 1) + (at(1, 1) - at(0, 1)) * tx;
    top + (bottom - top) * tz
}

// ---------------------------------------------------------------------------
// Faces.

/// How a face is painted: its texture layer, laid flat across the face at
/// one picture every `scale` tiles and shifted by `shift` pictures, and its
/// tint.
#[derive(Debug, Clone, Copy)]
struct Paint {
    layer: u32,
    scale: f32,
    shift: Vec2,
    tint: Vec3,
}

impl Paint {
    const fn new(layer: u32, scale: f32, tint: Vec3) -> Paint {
        Paint {
            layer,
            scale,
            shift: Vec2::ZERO,
            tint,
        }
    }

    fn shifted(self, shift: Vec2) -> Paint {
        Paint { shift, ..self }
    }

    fn tinted(self, k: Vec3) -> Paint {
        Paint {
            tint: self.tint * k,
            ..self
        }
    }
}

/// The normal of the polygon `pts` by Newell's method: the way its winding
/// turns, counter-clockwise seen from the front.
fn newell(pts: &[Vec3]) -> Vec3 {
    let mut n = Vec3::ZERO;
    for (i, a) in pts.iter().enumerate() {
        let b = pts[(i + 1) % pts.len()];
        n += Vec3::new(
            (a.y - b.y) * (a.z + b.z),
            (a.z - b.z) * (a.x + b.x),
            (a.x - b.x) * (a.y + b.y),
        );
    }
    n.normalize_or_zero()
}

/// Where `p` falls in a picture laid flat over a face with normal `n`: U
/// to the right seen from the front, V down it (or across X and down Z on
/// a flat face).
fn planar_uv(n: Vec3, p: Vec3, paint: &Paint) -> Vec2 {
    let (tu, tv) = if n.y.abs() > 0.99 {
        (Vec3::X, Vec3::Z)
    } else {
        let right = Vec3::Y.cross(n).normalize();
        (right, right.cross(n))
    };
    Vec2::new(p.dot(tu), p.dot(tv)) / paint.scale + paint.shift
}

/// Adds the polygon `pts` (convex, or at least every corner seen from the
/// first), turned to face `facing`, its corners shaded by `shade` and its
/// texture laid flat over it, or by `uvs` if given.
fn face_with(
    mesh: &mut MeshData,
    pts: &[Vec3],
    uvs: Option<&[Vec2]>,
    facing: Vec3,
    paint: &Paint,
    shade: &dyn Fn(Vec3) -> f32,
) {
    let mut n = newell(pts);
    if n == Vec3::ZERO {
        return;
    }
    // Turned round if wound the wrong way, keeping the first corner first.
    let mut order: Vec<usize> = (0..pts.len()).collect();
    if n.dot(facing) < 0.0 {
        order[1..].reverse();
        n = -n;
    }
    let base = mesh.vertices.len() as u32;
    for &i in &order {
        let p = pts[i];
        let uv = match uvs {
            Some(uvs) => uvs[i],
            None => planar_uv(n, p, paint),
        };
        mesh.vertices.push(Vertex {
            position: p.to_array(),
            normal: n.to_array(),
            uv: uv.to_array(),
            tint: (paint.tint * shade(p)).to_array(),
            layer: paint.layer,
        });
    }
    for i in 1..pts.len() as u32 - 1 {
        mesh.indices
            .extend_from_slice(&[base, base + i, base + i + 1]);
    }
}

fn face(
    mesh: &mut MeshData,
    pts: &[Vec3],
    facing: Vec3,
    paint: &Paint,
    shade: &dyn Fn(Vec3) -> f32,
) {
    face_with(mesh, pts, None, facing, paint, shade);
}

/// Shades evenly.
fn even(k: f32) -> impl Fn(Vec3) -> f32 {
    move |_| k
}

/// Adds the rectangle from `origin` along `right` and `up`, facing
/// `right × up`, cut along the fractions `cols` and `rows` (each from 0 to
/// 1) so that `shade` can vary over it.
#[allow(clippy::too_many_arguments)]
fn grid(
    mesh: &mut MeshData,
    origin: Vec3,
    right: Vec3,
    up: Vec3,
    cols: &[f32],
    rows: &[f32],
    paint: &Paint,
    shade: &dyn Fn(Vec3) -> f32,
) {
    let facing = right.cross(up);
    for r in rows.windows(2) {
        for c in cols.windows(2) {
            let at = |a: f32, b: f32| origin + right * a + up * b;
            face(
                mesh,
                &[
                    at(c[0], r[0]),
                    at(c[1], r[0]),
                    at(c[1], r[1]),
                    at(c[0], r[1]),
                ],
                facing,
                paint,
                shade,
            );
        }
    }
}

/// Adds a box: every point `origin + a * edges[0] + b * edges[1] + c *
/// edges[2]` for `a`, `b` and `c` in 0..1, each face turned outwards; any
/// face whose outward direction is within a few degrees of one in `skip`
/// is left off.
fn cuboid(
    mesh: &mut MeshData,
    origin: Vec3,
    edges: [Vec3; 3],
    paint: &Paint,
    shade: &dyn Fn(Vec3) -> f32,
    skip: &[Vec3],
) {
    let centre = origin + (edges[0] + edges[1] + edges[2]) * 0.5;
    for k in 0..3 {
        let (e1, e2) = (edges[(k + 1) % 3], edges[(k + 2) % 3]);
        for far in [false, true] {
            let p = if far { origin + edges[k] } else { origin };
            let out = (p + (e1 + e2) * 0.5 - centre).normalize();
            if skip.iter().any(|s| s.normalize().dot(out) > 0.97) {
                continue;
            }
            face(mesh, &[p, p + e1, p + e1 + e2, p + e2], out, paint, shade);
        }
    }
}

/// Adds a squared timber (or bar) from `a` to `b`, `width` across along
/// `side` and `thick` deep the third way, its end faces left on.
#[allow(clippy::too_many_arguments)]
fn strut(
    mesh: &mut MeshData,
    a: Vec3,
    b: Vec3,
    side: Vec3,
    width: f32,
    thick: f32,
    paint: &Paint,
    shade: &dyn Fn(Vec3) -> f32,
) {
    let along = b - a;
    let third = along.normalize().cross(side).normalize();
    cuboid(
        mesh,
        a - side * width * 0.5 - third * thick * 0.5,
        [along, side * width, third * thick],
        paint,
        shade,
        &[],
    );
}

// ---------------------------------------------------------------------------
// The edges of the open ground.

/// How a straight run of fronts ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum End {
    /// Another front faces across its end: the corner of a room.
    Inside,
    /// The ground opens round its end: a corner of the block.
    Outside,
    /// It goes on in the same line, built of something else.
    Abut,
}

/// A straight run of fronts of one kind along the edge of the open ground.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Run {
    /// Its left end, as seen from the open ground.
    start: Vec2,
    /// Along it, left to right as seen from the open ground: a unit vector.
    along: Vec2,
    len: f32,
    front: Front,
    /// How it ends at its start and at its end.
    ends: [End; 2],
}

impl Run {
    /// Out of the fronts into the open ground.
    fn out(&self) -> Vec2 {
        Vec2::new(-self.along.y, self.along.x)
    }

    fn east_west(&self) -> bool {
        self.along.y == 0.0
    }

    fn frame(&self) -> Frame {
        let out = self.out();
        Frame {
            origin: Vec3::new(self.start.x, 0.0, self.start.y),
            along: Vec3::new(self.along.x, 0.0, self.along.y),
            out: Vec3::new(out.x, 0.0, out.y),
        }
    }
}

/// Positions measured on a run: `s` along it from its start, `u` out of
/// its line into the open ground, `y` up.
#[derive(Debug, Clone, Copy)]
struct Frame {
    origin: Vec3,
    along: Vec3,
    out: Vec3,
}

impl Frame {
    fn at(&self, s: f32, u: f32, y: f32) -> Vec3 {
        self.origin + self.along * s + self.out * u + Vec3::Y * y
    }

    /// How far along the run `p` is.
    fn s_of(&self, p: Vec3) -> f32 {
        (p - self.origin).dot(self.along)
    }
}

fn built(plan: &TownPlan, p: Vec2) -> bool {
    plan.front(p.x.floor() as i32, p.y.floor() as i32).is_some()
}

/// Every straight run of fronts round the open ground.
fn runs(plan: &TownPlan) -> Vec<Run> {
    const SIDES: [(i32, i32, [f32; 2], [f32; 2]); 4] = [
        (0, -1, [0.0, 0.0], [1.0, 0.0]),
        (1, 0, [1.0, 0.0], [1.0, 1.0]),
        (0, 1, [1.0, 1.0], [0.0, 1.0]),
        (-1, 0, [0.0, 1.0], [0.0, 0.0]),
    ];
    let f = &plan.floor;
    let mut edges: Vec<(Vec2, Vec2, Front)> = Vec::new();
    for y in 0..f.height as i32 {
        for x in 0..f.width as i32 {
            if plan.front(x, y).is_some() {
                continue;
            }
            let corner = Vec2::new(x as f32, y as f32);
            for (dx, dy, l, r) in SIDES {
                if let Some(kind) = plan.front(x + dx, y + dy) {
                    edges.push((corner + Vec2::from(l), corner + Vec2::from(r), kind));
                }
            }
        }
    }
    let next = |end: Vec2, along: Vec2, kind: Front| {
        edges
            .iter()
            .find(|&&(l, r, k)| l == end && r - l == along && k == kind)
            .copied()
    };
    let mut runs = Vec::new();
    for &(l, r, kind) in &edges {
        let along = r - l;
        if edges
            .iter()
            .any(|&(l2, r2, k2)| r2 == l && r2 - l2 == along && k2 == kind)
        {
            continue;
        }
        let mut end = r;
        while let Some((_, r2, _)) = next(end, along, kind) {
            end = r2;
        }
        let out = Vec2::new(-along.y, along.x);
        let ending = |p: Vec2, beyond: Vec2| {
            let q = p + beyond * 0.5;
            if built(plan, q + out * 0.5) {
                End::Inside
            } else if built(plan, q - out * 0.5) {
                End::Abut
            } else {
                End::Outside
            }
        };
        runs.push(Run {
            start: l,
            along,
            len: (end - l).length(),
            front: kind,
            ends: [ending(l, -along), ending(end, along)],
        });
    }
    runs
}

// ---------------------------------------------------------------------------
// The houses.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Roof {
    /// The ridge runs along the front, the eaves to the square.
    Eaves,
    /// The ridge runs back from the front: a gable end to the square.
    Gable,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct HouseWindow {
    /// The middle of the window along the run.
    s: f32,
    sill: f32,
    size: Vec2,
    /// In the upper storey (or the gable), so on its jettied front.
    upper: bool,
    lit: bool,
    /// Shuttered fast.
    shut: bool,
}

/// One house: where it stands on its run and what it is like.
#[derive(Debug, Clone, PartialEq)]
struct House {
    run: Run,
    /// Its span along the run: past either end of the run where it reaches
    /// into a corner.
    s: (f32, f32),
    /// What of its front faces the open ground.
    shown: (f32, f32),
    /// Whether each end (at `s.0`, at `s.1`) stands free at an outside
    /// corner of the block.
    free: [bool; 2],
    depth: f32,
    ground: f32,
    jetty: f32,
    eaves: f32,
    ridge: f32,
    roof: Roof,
    thatch: bool,
    stone_ground: bool,
    stone_upper: bool,
    /// Where along the run its chimney stands, if it has one.
    chimney: Option<f32>,
    /// Where along the run its door is, if its front shows enough for one.
    door: Option<f32>,
    windows: Vec<HouseWindow>,
    /// Where along the run a sign hangs out from its upper storey.
    sign: Option<f32>,
    plaster: Vec3,
    stone: Vec3,
    timber: Vec3,
    roofing: Vec3,
    shutters: Vec3,
    /// How far its textures are shifted, so neighbours differ.
    shift: Vec2,
}

impl House {
    fn thick(&self) -> f32 {
        if self.thatch {
            THATCH_THICK
        } else {
            SHINGLE_THICK
        }
    }

    /// The span of the upper storey, which jetties round a free end.
    fn upper(&self) -> (f32, f32) {
        (
            if self.free[0] {
                self.s.0 - self.jetty
            } else {
                self.s.0
            },
            if self.free[1] {
                self.s.1 + self.jetty
            } else {
                self.s.1
            },
        )
    }

    /// What of the upper storey's front faces the open ground.
    fn upper_shown(&self) -> (f32, f32) {
        let (u0, u1) = self.upper();
        (
            if self.free[0] { u0 } else { self.shown.0 },
            if self.free[1] { u1 } else { self.shown.1 },
        )
    }
}

/// Limewash, ochre wash, faded madder, grey and dirt: what the houses'
/// plaster is tinted.
const WASHES: [Vec3; 5] = [
    Vec3::new(1.0, 0.97, 0.9),
    Vec3::new(1.0, 0.86, 0.62),
    Vec3::new(0.98, 0.8, 0.72),
    Vec3::new(0.84, 0.87, 0.86),
    Vec3::new(0.8, 0.73, 0.62),
];

/// Every house round the square, always the same.
fn houses(plan: &TownPlan) -> Vec<House> {
    let all = runs(plan);
    let mut houses = Vec::new();
    // The east-west fronts first: they turn the outside corners.
    let order = all
        .iter()
        .filter(|r| r.front == Front::House && r.east_west())
        .chain(
            all.iter()
                .filter(|r| r.front == Front::House && !r.east_west()),
        );
    for run in order {
        let ew = run.east_west();
        let mut span = (0.0, run.len);
        let mut free = [false, false];
        match run.ends[0] {
            End::Inside if ew => span.0 -= CORNER_REACH,
            End::Outside if ew => free[0] = true,
            End::Outside => span.0 += CORNER_DEPTH,
            _ => {}
        }
        match run.ends[1] {
            End::Inside if ew => span.1 += CORNER_REACH,
            End::Outside if ew => free[1] = true,
            End::Outside => span.1 -= CORNER_DEPTH,
            _ => {}
        }
        let length = span.1 - span.0;
        if length <= 0.5 {
            continue;
        }
        let seed = hash(run.start.x as i32, run.start.y as i32, 0x40e5);
        let mut dice = Dice(seed);
        let most = (length / HOUSE_NARROWEST).floor().max(1.0) as usize;
        let n = ((length / HOUSE_WIDTH).round().max(1.0) as usize).min(most);
        let weights: Vec<f32> = (0..n).map(|_| 0.75 + 0.5 * dice.roll()).collect();
        let total: f32 = weights.iter().sum();
        let mut at = span.0;
        for (i, w) in weights.iter().enumerate() {
            let width = w / total * length;
            let s = (at, if i + 1 == n { span.1 } else { at + width });
            at = s.1;
            let first = i == 0;
            let last = i + 1 == n;
            let free = [free[0] && first, free[1] && last];
            let shown = (s.0.max(0.0), s.1.min(run.len));
            houses.push(house(run, s, shown, free, &mut dice));
        }
    }
    // The lit windows: about a third of the houses have one or two, and a
    // sign hangs from two of the houses on the square.
    let mut signs = 0;
    for (i, h) in houses.iter_mut().enumerate() {
        let mut dice = Dice(hash(i as i32, 0x11, 0x5167));
        let n = h.windows.len();
        if n > 0 && dice.chance(0.4) {
            let count = 1 + usize::from(dice.chance(0.4));
            let first = (dice.roll() * n as f32) as usize;
            let mut lit = 0;
            for k in 0..n {
                let w = &mut h.windows[(first + k) % n];
                if lit < count && !w.shut && (w.upper || dice.chance(0.5)) {
                    w.lit = true;
                    lit += 1;
                }
            }
        }
        let width = h.upper_shown().1 - h.upper_shown().0;
        if signs < 2 && h.eaves >= 2.6 && width > 1.5 && dice.chance(0.6) {
            // At whichever end of the front is further from an inside
            // corner, clear of the houses round it.
            let (a, b) = h.upper_shown();
            let corners = inside_corners(&h.run);
            let room = |s: f32| {
                corners
                    .iter()
                    .map(|c| (s - c).abs())
                    .fold(f32::MAX, f32::min)
            };
            h.sign = Some(if room(b - 0.25) >= room(a + 0.25) {
                b - 0.25
            } else {
                a + 0.25
            });
            signs += 1;
        }
    }
    houses
}

/// One house on `run` over the span `s`, of which `shown` faces the open
/// ground, its character from `dice`.
fn house(run: &Run, s: (f32, f32), shown: (f32, f32), free: [bool; 2], dice: &mut Dice) -> House {
    let width = s.1 - s.0;
    let shown_width = shown.1 - shown.0;
    let stone_ground = dice.chance(0.55);
    let stone_upper = stone_ground && dice.chance(0.3);
    let jetty = if stone_upper { 0.0 } else { dice.within(JETTY) };
    let ground = dice.within(GROUND_STOREY);
    let eaves = dice.within(EAVES);
    // A gable to the square only on a house whose whole front shows.
    let whole = shown == s;
    let roof = if width <= 3.0 && whole && !free.contains(&true) && dice.chance(0.5) {
        Roof::Gable
    } else {
        Roof::Eaves
    };
    let thatch = dice.chance(0.35);
    let ridge = eaves + dice.within(RISE);
    let depth = if free.contains(&true) {
        CORNER_DEPTH
    } else {
        dice.within(DEPTH)
    };
    // The door, then windows across the upper storey and one beside the
    // door below if there is room.
    let door = (shown_width >= 1.0).then(|| {
        let margin = 0.45;
        shown.0 + margin + (shown_width - 2.0 * margin) * dice.within((0.15, 0.85))
    });
    let mut windows = Vec::new();
    let shut = |dice: &mut Dice| dice.chance(0.4);
    let (u0, u1) = (
        if free[0] { s.0 - jetty } else { shown.0 },
        if free[1] { s.1 + jetty } else { shown.1 },
    );
    let upper_width = u1 - u0;
    let count = ((upper_width - 0.3) / 0.85).floor().clamp(1.0, 3.0) as usize;
    let size = Vec2::new(dice.within((0.32, 0.4)), dice.within((0.42, 0.5)));
    let sill = ground + dice.within((0.32, 0.42));
    let size = Vec2::new(size.x, size.y.min(eaves - 0.22 - sill));
    if upper_width > 0.7 {
        for k in 0..count {
            let at = u0 + upper_width * (k as f32 + 0.5) / count as f32;
            windows.push(HouseWindow {
                s: at,
                sill,
                size,
                upper: true,
                lit: false,
                shut: shut(dice),
            });
        }
    }
    if let Some(d) = door
        && shown_width >= 1.7
    {
        // Beside the door, on whichever side has more room.
        let left = d - shown.0;
        let right = shown.1 - d;
        let at = if left > right {
            (shown.0 + d - DOOR_WIDTH * 0.5) * 0.5
        } else {
            (shown.1 + d + DOOR_WIDTH * 0.5) * 0.5
        };
        if (at - d).abs() > 0.6 {
            windows.push(HouseWindow {
                s: at,
                sill: dice.within((0.5, 0.6)).max(SILL_LEAST),
                size: Vec2::new(0.4, 0.38),
                upper: false,
                lit: false,
                shut: shut(dice),
            });
        }
    }
    if roof == Roof::Gable {
        // A small window up in the gable.
        windows.push(HouseWindow {
            s: (s.0 + s.1) * 0.5,
            sill: eaves + 0.12,
            size: Vec2::new(0.24, 0.3),
            upper: true,
            lit: false,
            shut: false,
        });
    }
    let chimney = dice.chance(0.45).then(|| {
        if dice.chance(0.5) {
            shown.0 + 0.45
        } else {
            shown.1 - 0.45
        }
    });
    let wash = WASHES[(dice.roll() * WASHES.len() as f32) as usize % WASHES.len()];
    let plaster = wash * dice.within((0.74, 0.92));
    let stone = Vec3::splat(dice.within((0.82, 1.02))) * Vec3::new(1.0, 0.98, 0.94);
    let timber = Vec3::splat(dice.within((0.55, 0.78))) * Vec3::new(1.0, 0.93, 0.86);
    let roofing = if thatch {
        Vec3::splat(dice.within((0.8, 0.98))) * Vec3::new(1.0, 0.96, 0.88)
    } else {
        Vec3::splat(dice.within((0.82, 1.0)))
            * Vec3::new(1.0, dice.within((0.92, 1.0)), dice.within((0.86, 1.0)))
    };
    let shutters = Vec3::splat(dice.within((0.55, 0.8)))
        * [
            Vec3::new(1.0, 0.9, 0.8),
            Vec3::new(0.8, 0.9, 0.85),
            Vec3::new(1.0, 0.75, 0.65),
        ][(dice.roll() * 2.99) as usize];
    let shift = Vec2::new(dice.roll(), dice.roll());
    House {
        run: *run,
        s,
        shown,
        free,
        depth,
        ground,
        jetty,
        eaves,
        ridge,
        roof,
        thatch,
        stone_ground,
        stone_upper,
        chimney,
        door,
        windows,
        sign: None,
        plaster,
        stone,
        timber,
        roofing,
        shutters,
        shift,
    }
}

/// The inside corners along `run`, as distances along it.
fn inside_corners(run: &Run) -> Vec<f32> {
    let mut at = Vec::new();
    if run.ends[0] == End::Inside {
        at.push(0.0);
    }
    if run.ends[1] == End::Inside {
        at.push(run.len);
    }
    at
}

/// How much darker a wall is near an inside corner at any of `corners`.
fn corner_shade(corners: &[f32], s: f32) -> f32 {
    corners
        .iter()
        .map(|&c| 0.6 + 0.4 * smoothstep(0.0, 0.35, (s - c).abs()))
        .product()
}

/// Fractions across `(a, b)` to cut a wall at, for the shade of the inside
/// corners in it.
fn corner_cuts(corners: &[f32], (a, b): (f32, f32)) -> Vec<f32> {
    let mut cuts = vec![a, b];
    for &c in corners {
        for x in [c - 0.35, c, c + 0.35] {
            if x > a + 0.02 && x < b - 0.02 {
                cuts.push(x);
            }
        }
    }
    cuts.sort_by(f32::total_cmp);
    cuts.dedup_by(|x, y| (*x - *y).abs() < 0.02);
    cuts.iter().map(|x| (x - a) / (b - a)).collect()
}

fn build_house(mesh: &mut MeshData, h: &House) {
    let f = h.run.frame();
    let (s0, s1) = h.s;
    let (us0, us1) = h.upper();
    let (d, g, j, e, r) = (h.depth, h.ground, h.jetty, h.eaves, h.ridge);
    let t = h.thick();
    let corners = inside_corners(&h.run);
    let (along, out) = (f.along, f.out);
    let stone = Paint::new(layer::HOUSE_STONE, 1.0, h.stone).shifted(h.shift);
    let plaster = Paint::new(layer::PLASTER, 1.0, h.plaster).shifted(h.shift);
    let timber = Paint::new(layer::BEAM, 1.0, h.timber).shifted(h.shift);
    let roofing = Paint::new(
        if h.thatch {
            layer::THATCH
        } else {
            layer::SHINGLES
        },
        1.0,
        h.roofing,
    )
    .shifted(h.shift);
    let under = timber.tinted(Vec3::splat(0.6));

    // The ground storey's front: dark at its foot and under the jetty.
    let under_jetty = if j > 0.0 { 0.6 } else { 0.85 };
    let ground_rows = [
        (-0.04, 0.5),
        (0.0, 0.52),
        (0.3, 0.84),
        (g - 0.3, 1.0),
        (g, under_jetty),
    ];
    let shade_ground = |p: Vec3| ramp(&ground_rows, p.y) * corner_shade(&corners, f.s_of(p));
    let rows = ground_rows.map(|(y, _)| (y + 0.04) / (g + 0.04));
    grid(
        mesh,
        f.at(s0, 0.0, -0.04),
        along * (s1 - s0),
        Vec3::Y * (g + 0.04),
        &corner_cuts(&corners, (s0, s1)),
        &rows,
        if h.stone_ground { &stone } else { &plaster },
        &shade_ground,
    );
    // The upper storey's front: dark under the eaves, and a gable over it.
    let upper_rows = [
        (g, 0.8),
        (g + 0.2, 1.0),
        (e - 0.3, 1.0),
        (e, if h.roof == Roof::Eaves { 0.55 } else { 0.95 }),
    ];
    let shade_upper = |p: Vec3| ramp(&upper_rows, p.y) * corner_shade(&corners, f.s_of(p));
    let upper_paint = if h.stone_upper { &stone } else { &plaster };
    grid(
        mesh,
        f.at(us0, j, g),
        along * (us1 - us0),
        Vec3::Y * (e - g),
        &corner_cuts(&corners, (us0, us1)),
        &upper_rows.map(|(y, _)| (y - g) / (e - g)),
        upper_paint,
        &shade_upper,
    );
    // The jetty's underside, along the front and round a free end.
    if j > 0.0 {
        face(
            mesh,
            &[
                f.at(s0, 0.0, g),
                f.at(s1, 0.0, g),
                f.at(s1, j, g),
                f.at(s0, j, g),
            ],
            Vec3::NEG_Y,
            &under,
            &even(0.55),
        );
        for (end, (a, b)) in [(0, (us0, s0)), (1, (s1, us1))] {
            if h.free[end] {
                face(
                    mesh,
                    &[f.at(a, -d, g), f.at(b, -d, g), f.at(b, j, g), f.at(a, j, g)],
                    Vec3::NEG_Y,
                    &under,
                    &even(0.55),
                );
            }
        }
    }
    // The ends: the ground storey's only where it stands free, the upper
    // storey's always (it shows over a lower neighbour), up into the roof.
    let roof_edge = if h.roof == Roof::Gable { t } else { 0.0 };
    for (end, s_end) in [(0, us0), (1, us1)] {
        let facing = if end == 0 { -along } else { along };
        let side_shade = |p: Vec3| ramp(&upper_rows, p.y) * 0.9;
        let top = if h.roof == Roof::Gable && !h.free[end] {
            e + roof_edge
        } else {
            e
        };
        let pts = [
            f.at(s_end, -d, g),
            f.at(s_end, j, g),
            f.at(s_end, j, top),
            f.at(s_end, -d, top),
        ];
        face(mesh, &pts, facing, upper_paint, &side_shade);
        if h.free[end] {
            let s_ground = if end == 0 { s0 } else { s1 };
            let (a, b) = if end == 0 {
                (f.at(s_ground, -d, -0.04), f.at(s_ground, 0.0, -0.04))
            } else {
                (f.at(s_ground, 0.0, -0.04), f.at(s_ground, -d, -0.04))
            };
            grid(
                mesh,
                a,
                b - a,
                Vec3::Y * (g + 0.04),
                &[0.0, 1.0],
                &rows,
                if h.stone_ground { &stone } else { &plaster },
                &|p: Vec3| ramp(&ground_rows, p.y),
            );
        }
    }
    // The back, over the roofs of the houses behind.
    face(
        mesh,
        &[
            f.at(us0, -d, g),
            f.at(us1, -d, g),
            f.at(us1, -d, e),
            f.at(us0, -d, e),
        ],
        -out,
        upper_paint,
        &even(0.7),
    );

    match h.roof {
        Roof::Eaves => build_eaves_roof(mesh, h, &f, &roofing, &under, upper_paint),
        Roof::Gable => build_gable_roof(mesh, h, &f, &roofing, &under, upper_paint),
    }

    // The chimney: rubble, sooted at the top.
    if let Some(sc) = h.chimney {
        let (sc, uc) = match h.roof {
            Roof::Eaves => (sc, (j - d) * 0.5 - 0.3),
            Roof::Gable => (sc.clamp(us0 + 0.35, us1 - 0.35), -d + 0.45),
        };
        let top = (r + 0.42).min(RAMPART_HEIGHT - 0.15);
        let base = f.at(sc - 0.17, uc - 0.15, e);
        let shade = |p: Vec3| if p.y > top - 0.15 { 0.45 } else { 0.85 };
        cuboid(
            mesh,
            base,
            [along * 0.34, out * 0.3, Vec3::Y * (top - e)],
            &stone,
            &shade,
            &[Vec3::NEG_Y],
        );
    }

    build_front_details(mesh, h, &f, &stone, &timber);
}

fn build_eaves_roof(
    mesh: &mut MeshData,
    h: &House,
    f: &Frame,
    roofing: &Paint,
    under: &Paint,
    gable: &Paint,
) {
    let (us0, us1) = h.upper();
    let (d, j, e, r, t) = (h.depth, h.jetty, h.eaves, h.ridge, h.thick());
    let (along, out) = (f.along, f.out);
    let ur = (j - d) * 0.5;
    let tan = (r - (e + t)) / (j - ur);
    let top = |u: f32| r - (u - ur).abs() * tan;
    let (uf, ub) = (j + EAVE_OUT, -d - EAVE_OUT);
    let (yf, yb) = (top(uf), top(ub));
    let rs0 = if h.free[0] { us0 - VERGE_OUT } else { us0 };
    let rs1 = if h.free[1] { us1 + VERGE_OUT } else { us1 };
    // The slopes, darker towards the eaves.
    let slope_shade = |p: Vec3| 0.74 + 0.3 * smoothstep(yf.min(yb), r, p.y);
    for (edge, sign) in [(uf, 1.0), (ub, -1.0)] {
        let mid = edge + (ur - edge) * 0.3;
        for (a, b) in [(edge, mid), (mid, ur)] {
            face(
                mesh,
                &[
                    f.at(rs0, a, top(a)),
                    f.at(rs1, a, top(a)),
                    f.at(rs1, b, top(b)),
                    f.at(rs0, b, top(b)),
                ],
                out * sign + Vec3::Y,
                roofing,
                &slope_shade,
            );
        }
        // The eave's edge and the underside back to the wall.
        let y_edge = top(edge);
        let wall = if sign > 0.0 { j } else { -d };
        face(
            mesh,
            &[
                f.at(rs0, edge, y_edge - t),
                f.at(rs1, edge, y_edge - t),
                f.at(rs1, edge, y_edge),
                f.at(rs0, edge, y_edge),
            ],
            out * sign,
            roofing,
            &even(0.6),
        );
        face(
            mesh,
            &[
                f.at(rs0, wall, e),
                f.at(rs1, wall, e),
                f.at(rs1, edge, y_edge - t),
                f.at(rs0, edge, y_edge - t),
            ],
            Vec3::NEG_Y,
            under,
            &even(0.4),
        );
    }
    // The ends: a gable with the roof's edge over it where it stands free,
    // else the gable and the roof's end flush together.
    for (end, s_end, s_verge) in [(0, us0, rs0), (1, us1, rs1)] {
        let facing = if end == 0 { -along } else { along };
        let at = |s: f32, (u, y): (f32, f32)| f.at(s, u, y);
        let gable_shade = |p: Vec3| 0.9 - 0.25 * smoothstep(e, r, p.y);
        if h.free[end] {
            face(
                mesh,
                &[(-d, e), (j, e), (ur, r - t)].map(|p| at(s_end, p)),
                facing,
                gable,
                &gable_shade,
            );
            for chevron in [
                [(ur, r - t), (uf, yf - t), (uf, yf), (ur, r)],
                [(ub, yb - t), (ur, r - t), (ur, r), (ub, yb)],
            ] {
                face(
                    mesh,
                    &chevron.map(|p| at(s_verge, p)),
                    facing,
                    roofing,
                    &even(0.6),
                );
            }
            for (a, b) in [((j, e), (ur, r - t)), ((ur, r - t), (-d, e))] {
                face(
                    mesh,
                    &[at(s_end, a), at(s_end, b), at(s_verge, b), at(s_verge, a)],
                    Vec3::NEG_Y,
                    under,
                    &even(0.4),
                );
            }
        } else {
            let section = [
                (ur, r),
                (ub, yb),
                (ub, yb - t),
                (-d, e),
                (j, e),
                (uf, yf - t),
                (uf, yf),
            ];
            face(
                mesh,
                &section.map(|p| at(s_end, p)),
                facing,
                gable,
                &gable_shade,
            );
        }
    }
}

fn build_gable_roof(
    mesh: &mut MeshData,
    h: &House,
    f: &Frame,
    roofing: &Paint,
    under: &Paint,
    gable: &Paint,
) {
    let (us0, us1) = h.upper();
    let (d, j, e, r, t) = (h.depth, h.jetty, h.eaves, h.ridge, h.thick());
    let (along, out) = (f.along, f.out);
    let sm = (us0 + us1) * 0.5;
    let tan = (r - (e + t)) / (sm - us0);
    let top = |s: f32| r - (s - sm).abs() * tan;
    let es0 = if h.free[0] { us0 - EAVE_OUT } else { us0 };
    let es1 = if h.free[1] { us1 + EAVE_OUT } else { us1 };
    let (uf, ub) = (j + GABLE_OUT, -d);
    let low = top(es0).min(top(es1));
    let slope_shade = |p: Vec3| 0.74 + 0.3 * smoothstep(low, r, p.y);
    for (edge, sign) in [(es0, -1.0), (es1, 1.0)] {
        let mid = edge + (sm - edge) * 0.3;
        for (a, b) in [(edge, mid), (mid, sm)] {
            face(
                mesh,
                &[
                    f.at(a, ub, top(a)),
                    f.at(a, uf, top(a)),
                    f.at(b, uf, top(b)),
                    f.at(b, ub, top(b)),
                ],
                along * sign + Vec3::Y,
                roofing,
                &slope_shade,
            );
        }
        let end = usize::from(sign > 0.0);
        if h.free[end] {
            let wall = if sign > 0.0 { us1 } else { us0 };
            let y_edge = top(edge);
            face(
                mesh,
                &[
                    f.at(edge, ub, y_edge - t),
                    f.at(edge, uf, y_edge - t),
                    f.at(edge, uf, y_edge),
                    f.at(edge, ub, y_edge),
                ],
                along * sign,
                roofing,
                &even(0.6),
            );
            face(
                mesh,
                &[
                    f.at(wall, ub, e),
                    f.at(wall, j, e),
                    f.at(edge, j, y_edge - t),
                    f.at(edge, ub, y_edge - t),
                ],
                Vec3::NEG_Y,
                under,
                &even(0.4),
            );
        }
    }
    // The gable to the square, the roof's edge standing out over it with
    // its underside, and the gable at the back.
    let gable_shade = |p: Vec3| 0.95 - 0.3 * smoothstep(e, r, p.y);
    for (u, facing) in [(j, out), (ub, -out)] {
        face(
            mesh,
            &[f.at(us0, u, e), f.at(us1, u, e), f.at(sm, u, r - t)],
            facing,
            gable,
            &gable_shade,
        );
    }
    for (u, facing) in [(uf, out), (ub, -out)] {
        for (a, b) in [(es0, sm), (sm, es1)] {
            face(
                mesh,
                &[
                    f.at(a, u, top(a) - t),
                    f.at(b, u, top(b) - t),
                    f.at(b, u, top(b)),
                    f.at(a, u, top(a)),
                ],
                facing,
                roofing,
                &even(0.6),
            );
        }
    }
    for (a, b) in [(es0, sm), (sm, es1)] {
        face(
            mesh,
            &[
                f.at(a, j, top(a) - t),
                f.at(b, j, top(b) - t),
                f.at(b, uf, top(b) - t),
                f.at(a, uf, top(a) - t),
            ],
            Vec3::NEG_Y,
            under,
            &even(0.4),
        );
    }
}

/// The front's timbers, door, windows and sign.
fn build_front_details(mesh: &mut MeshData, h: &House, f: &Frame, stone: &Paint, timber: &Paint) {
    let (along, out) = (f.along, f.out);
    let (g, j, e) = (h.ground, h.jetty, h.eaves);
    let (vs0, vs1) = h.upper_shown();
    let lit_timber = |p: Vec3| if p.y < g + 0.02 { 0.7 } else { 0.95 };
    let wood = Paint::new(layer::WOOD, 1.0, h.shutters).shifted(h.shift);
    // A squared timber on the face `u` from `a` to `b` (along, up).
    let member =
        |mesh: &mut MeshData, u: f32, (sa, ya): (f32, f32), (sb, yb): (f32, f32), proud: f32| {
            cuboid(
                mesh,
                f.at(sa, u, ya),
                [along * (sb - sa), out * proud, Vec3::Y * (yb - ya)],
                timber,
                &lit_timber,
                &[-out],
            );
        };

    if vs1 - vs0 > 0.2 && !h.stone_upper {
        // A framed upper storey: the jetty's beam along the foot, a plate
        // under the eaves, posts at the ends and between the windows, a
        // rail under the windows, and braces.
        let top_plate = if h.roof == Roof::Eaves {
            e - 0.1
        } else {
            e - 0.08
        };
        member(mesh, j, (vs0, g), (vs1, g + 0.12), TIMBER_PROUD + 0.01);
        member(mesh, j, (vs0, top_plate), (vs1, e), TIMBER_PROUD);
        let mut posts = vec![vs0, vs1 - TIMBER];
        let uppers: Vec<&HouseWindow> =
            h.windows.iter().filter(|w| w.upper && w.sill < e).collect();
        for pair in uppers.windows(2) {
            posts.push((pair[0].s + pair[1].s) * 0.5 - TIMBER * 0.5);
        }
        for &p in &posts {
            member(
                mesh,
                j,
                (p, g + 0.12),
                (p + TIMBER, top_plate),
                TIMBER_PROUD,
            );
        }
        if let Some(w) = uppers.first() {
            let rail = w.sill - 0.1;
            member(mesh, j, (vs0, rail), (vs1, rail + 0.07), TIMBER_PROUD);
            // A brace in each end panel, from the foot of the end post up
            // to the rail.
            for (from, dir) in [(vs0 + TIMBER, 1.0), (vs1 - TIMBER, -1.0)] {
                let nearest = uppers
                    .iter()
                    .map(|w| (w.s - from) * dir - w.size.x * 0.5 - 0.06)
                    .fold(f32::MAX, f32::min);
                let reach = nearest.min(0.5);
                if reach > 0.22 {
                    let a = f.at(from + dir * 0.02, j + TIMBER_PROUD * 0.5, g + 0.12);
                    let b = f.at(from + dir * reach, j + TIMBER_PROUD * 0.5, rail);
                    strut(
                        mesh,
                        a,
                        b,
                        out,
                        TIMBER_PROUD,
                        TIMBER * 0.8,
                        timber,
                        &lit_timber,
                    );
                }
            }
        }
    }
    if j > 0.0 {
        // Joists' ends under the jetty, and a bracket at each end of the
        // front.
        let (a, b) = (h.shown.0.max(h.s.0), h.shown.1.min(h.s.1));
        let n = ((b - a) / 0.38).floor() as usize;
        for k in 0..n {
            let s = a + (b - a) * (k as f32 + 0.5) / n as f32;
            cuboid(
                mesh,
                f.at(s - 0.03, 0.0, g - 0.07),
                [along * 0.06, out * (j + 0.02), Vec3::Y * 0.07],
                timber,
                &even(0.5),
                &[-out, Vec3::Y],
            );
        }
        for s in [a + 0.08, b - 0.08] {
            strut(
                mesh,
                f.at(s, 0.02, g - 0.42),
                f.at(s, j - 0.02, g - 0.05),
                along,
                0.07,
                0.07,
                timber,
                &even(0.6),
            );
        }
    }
    if !h.stone_ground {
        // A framed ground storey on a low stone plinth.
        let (a, b) = h.shown;
        cuboid(
            mesh,
            f.at(a, 0.0, -0.04),
            [along * (b - a), out * 0.03, Vec3::Y * 0.32],
            stone,
            &|p: Vec3| if p.y < 0.1 { 0.5 } else { 0.75 },
            &[-out, Vec3::NEG_Y],
        );
        member(mesh, 0.0, (a, 0.28), (b, 0.38), TIMBER_PROUD);
        member(mesh, 0.0, (a, g - 0.1), (b, g), TIMBER_PROUD);
        for p in [a, b - TIMBER] {
            member(mesh, 0.0, (p, 0.38), (p + TIMBER, g - 0.1), TIMBER_PROUD);
        }
    }

    // The door: planks in a heavy frame, shut, a worn step before it.
    if let Some(sd) = h.door {
        let height = DOOR_HEIGHT.min(g - 0.16);
        let half = DOOR_WIDTH * 0.5;
        let door = Paint::new(layer::DOOR, 1.0, h.shutters * 0.95);
        face_with(
            mesh,
            &[
                f.at(sd - half, 0.015, 0.0),
                f.at(sd + half, 0.015, 0.0),
                f.at(sd + half, 0.015, height),
                f.at(sd - half, 0.015, height),
            ],
            Some(&[
                Vec2::new(0.0, 1.0),
                Vec2::new(1.0, 1.0),
                Vec2::new(1.0, 0.0),
                Vec2::new(0.0, 0.0),
            ]),
            out,
            &door,
            &|p: Vec3| 0.55 + 0.35 * (p.y / height).min(1.0),
        );
        let surround = if h.stone_ground {
            Paint::new(layer::RAMPART, ASHLAR, h.stone * 0.95)
        } else {
            *timber
        };
        let w = if h.stone_ground { 0.12 } else { 0.08 };
        for s in [sd - half - w, sd + half] {
            cuboid(
                mesh,
                f.at(s, 0.0, 0.0),
                [along * w, out * 0.05, Vec3::Y * height],
                &surround,
                &|p: Vec3| 0.6 + 0.35 * (p.y / height).min(1.0),
                &[-out, Vec3::NEG_Y],
            );
        }
        cuboid(
            mesh,
            f.at(sd - half - w - 0.04, 0.0, height),
            [
                along * (DOOR_WIDTH + 2.0 * w + 0.08),
                out * 0.06,
                Vec3::Y * 0.12,
            ],
            &surround,
            &even(0.9),
            &[-out],
        );
        cuboid(
            mesh,
            f.at(sd - half - 0.08, -0.02, -0.04),
            [along * (DOOR_WIDTH + 0.16), out * 0.16, Vec3::Y * 0.11],
            &Paint::new(layer::RAMPART, ASHLAR, Vec3::new(0.72, 0.7, 0.66)),
            &|p: Vec3| if p.y > 0.05 { 0.9 } else { 0.55 },
            &[-out, Vec3::NEG_Y],
        );
    }

    // The windows: a timber frame and sill, glass, and shutters thrown
    // open or shut fast.
    for w in &h.windows {
        let u = if w.upper { j } else { 0.0 };
        let (s, sill, hw, ht) = (w.s, w.sill, w.size.x * 0.5, w.size.y);
        let frame = |mesh: &mut MeshData, a: (f32, f32), b: (f32, f32), proud: f32| {
            cuboid(
                mesh,
                f.at(a.0, u, a.1),
                [along * (b.0 - a.0), out * proud, Vec3::Y * (b.1 - a.1)],
                timber,
                &even(0.8),
                &[-out],
            );
        };
        frame(mesh, (s - hw - 0.05, sill), (s - hw, sill + ht), 0.045);
        frame(mesh, (s + hw, sill), (s + hw + 0.05, sill + ht), 0.045);
        frame(
            mesh,
            (s - hw - 0.07, sill + ht),
            (s + hw + 0.07, sill + ht + 0.06),
            0.05,
        );
        frame(
            mesh,
            (s - hw - 0.08, sill - 0.05),
            (s + hw + 0.08, sill),
            0.06,
        );
        if !w.lit && !w.shut {
            face_with(
                mesh,
                &[
                    f.at(s - hw, u + PANE_PROUD, sill),
                    f.at(s + hw, u + PANE_PROUD, sill),
                    f.at(s + hw, u + PANE_PROUD, sill + ht),
                    f.at(s - hw, u + PANE_PROUD, sill + ht),
                ],
                Some(&[
                    Vec2::new(0.0, 1.0),
                    Vec2::new(1.0, 1.0),
                    Vec2::new(1.0, 0.0),
                    Vec2::new(0.0, 0.0),
                ]),
                out,
                &Paint::new(layer::WINDOW, 1.0, DARK_GLASS),
                &even(1.0),
            );
        }
        if w.shut {
            cuboid(
                mesh,
                f.at(s - hw, u, sill),
                [along * (2.0 * hw), out * 0.03, Vec3::Y * ht],
                &wood,
                &even(0.75),
                &[-out],
            );
        } else if w.size.x > 0.3 {
            for (a, b) in [
                (s - hw - 0.05 - hw, s - hw - 0.05),
                (s + hw + 0.05, s + hw + 0.05 + hw),
            ] {
                cuboid(
                    mesh,
                    f.at(a, u, sill + 0.01),
                    [along * (b - a), out * 0.022, Vec3::Y * (ht - 0.02)],
                    &wood,
                    &even(0.7),
                    &[-out],
                );
            }
        }
    }

    // A sign on an iron bracket, hung out over the square.
    if let Some(ss) = h.sign {
        let iron = Paint::new(layer::IRON, 1.0, Vec3::splat(0.8));
        let y = e - 0.14;
        strut(
            mesh,
            f.at(ss, j, y),
            f.at(ss, j + 0.62, y),
            along,
            0.035,
            0.035,
            &iron,
            &even(0.8),
        );
        strut(
            mesh,
            f.at(ss, j, y - 0.3),
            f.at(ss, j + 0.4, y - 0.02),
            along,
            0.03,
            0.03,
            &iron,
            &even(0.8),
        );
        let board = Paint::new(layer::WOOD, 1.0, Vec3::new(0.62, 0.36, 0.25));
        cuboid(
            mesh,
            f.at(ss - 0.015, j + 0.2, y - 0.43),
            [along * 0.03, out * 0.36, Vec3::Y * 0.3],
            &board,
            &even(0.85),
            &[],
        );
        for u in [j + 0.24, j + 0.52] {
            strut(
                mesh,
                f.at(ss, u, y - 0.13),
                f.at(ss, u, y - 0.02),
                along,
                0.012,
                0.012,
                &iron,
                &even(0.7),
            );
        }
    }
}

// ---------------------------------------------------------------------------
// The ground.

/// How far `p` on the ground is from the walls near it, across X and
/// across Z (a wall round a corner counting a little further), looking
/// two tiles out; `f32::MAX` where there is none that near.
fn wall_reach(plan: &TownPlan, p: Vec2) -> (f32, f32) {
    let (tx, tz) = (p.x.floor() as i32 - 2, p.y.floor() as i32 - 2);
    let (mut dx, mut dz) = (f32::MAX, f32::MAX);
    for z in tz..tz + 5 {
        for x in tx..tx + 5 {
            if plan.front(x, z).is_none() {
                continue;
            }
            // Distance to the tile square, along each axis.
            let ex = (x as f32 - p.x).max(p.x - (x + 1) as f32).max(0.0);
            let ez = (z as f32 - p.y).max(p.y - (z + 1) as f32).max(0.0);
            if ez == 0.0 {
                dx = dx.min(ex);
            }
            if ex == 0.0 {
                dz = dz.min(ez);
            }
            if ex > 0.0 && ez > 0.0 {
                let d = ex.hypot(ez);
                dx = dx.min(d * 1.2);
            }
        }
    }
    (dx, dz)
}

/// How much darker the ground is at `p` for the walls near it: dirt and
/// shadow gather along their feet and in the corners.
fn ground_shade(plan: &TownPlan, p: Vec2) -> f32 {
    let (dx, dz) = wall_reach(plan, p);
    let foot = |d: f32| 0.6 + 0.4 * smoothstep(0.0, 0.55, d);
    let broad =
        0.62 * ground_noise(p.x, p.y, 4.3, 0x6a1) + 0.38 * ground_noise(p.x, p.y, 1.7, 0x6a2);
    foot(dx) * foot(dz) * (0.8 + 0.34 * broad)
}

/// The ways worn across the square, from the gate past the portal to the
/// well, and from the well to the lane, the stall and the trainer: their
/// ends on the ground.
fn ways(plan: &TownPlan) -> Vec<(Vec2, Vec2)> {
    let mid = |(x, z): (u32, u32)| Vec2::new(x as f32 + 0.5, z as f32 + 0.5);
    let (gx, gz) = gate_at(plan);
    let gate = Vec2::new(gx, gz);
    let portal = mid(plan.one(Mark::Portal));
    let arrival = mid(plan.one(Mark::Arrival));
    let well = mid(plan.one(Mark::Well));
    // The ways to the well stop short of it: what grows round its foot
    // is trodden only where people stand to draw.
    let to_well = |from: Vec2| well + (from - well).normalize_or_zero() * 2.0;
    // Customers stand on the square's side of the stall, pupils on the
    // trainer's.
    let stall = mid(plan.one(Mark::Stall)) + Vec2::X;
    let trainer = mid(plan.one(Mark::Trainer)) - Vec2::X;
    let lane = lane(plan).map_or(well + Vec2::Y * 5.0, |r| {
        Vec2::new(r.x as f32 + r.w as f32 * 0.5, r.y as f32)
    });
    let mut ways = vec![
        (gate, portal),
        (portal, arrival),
        (arrival, to_well(arrival)),
    ];
    for end in [lane, stall, trainer] {
        ways.push((to_well(end), end));
    }
    ways
}

/// How far `p` is from the nearest of `ways`.
fn off_way(ways: &[(Vec2, Vec2)], p: Vec2) -> f32 {
    ways.iter()
        .map(|&(a, b)| {
            let ab = b - a;
            let t = ((p - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
            p.distance(a + ab * t)
        })
        .fold(f32::MAX, f32::min)
}

/// How much moss and weed grows in the cobbles' joints at `p`, 0 to 1:
/// thick at the foot of the walls and thickest in the corners, round the
/// well's ring, and none on the ways people tread.
fn moss(plan: &TownPlan, ways: &[(Vec2, Vec2)], p: Vec2) -> f32 {
    let (dx, dz) = wall_reach(plan, p);
    let near = |d: f32| 1.0 - smoothstep(0.25, 1.7, d);
    let walls = 1.0 - (1.0 - near(dx)) * (1.0 - near(dz));
    let (wx, wz) = plan.one(Mark::Well);
    let well = Vec2::new(wx as f32 + 0.5, wz as f32 + 0.5);
    let ring = 1.0 - smoothstep(1.3, 2.4, p.distance(well));
    let trodden = 1.0 - smoothstep(0.45, 1.1, off_way(ways, p));
    // Lusher in some stretches than others.
    let lush = 0.8 + 0.4 * ground_noise(p.x, p.y, 2.3, 0x3a5);
    (walls.max(ring) * (1.0 - trodden) * lush).min(1.0)
}

/// Which growth of cobbles to lay at `p`, 0 bare, 1 mossy, 2 overgrown:
/// by [`moss`], dithered by a roll on `(a, b)` (a number for the piece of
/// ground laid there) so the edges between them are ragged.
fn moss_tier(plan: &TownPlan, ways: &[(Vec2, Vec2)], p: Vec2, (a, b): (i32, i32)) -> usize {
    let roll = (hash(a, b, 0x3055) & 0xffff) as f32 / 65535.0;
    let score = moss(plan, ways, p) + 0.5 * (roll - 0.5);
    if score > 0.62 {
        2
    } else if score > 0.3 {
        1
    } else {
        0
    }
}

/// The room the lane is: the one the cart stands in.
fn lane(plan: &TownPlan) -> Option<dungeon::Room> {
    let (cx, cy) = plan.one(Mark::Cart);
    plan.floor
        .rooms
        .iter()
        .copied()
        .find(|r| r.contains(cx, cy))
}

/// The open ground: cobbles, a ring of big setts round the well, a gutter
/// down the south of the square and the lane, packed earth in the lane.
/// Moss packs the cobbles' joints where nobody walks (see [`moss`]).
fn build_ground(mesh: &mut MeshData, plan: &TownPlan) {
    let floor = &plan.floor;
    let (wx, wz) = plan.one(Mark::Well);
    let (wx, wz) = (wx as i32, wz as i32);
    let lane = lane(plan);
    let in_lane = |x: i32, z: i32| lane.is_some_and(|r| r.contains(x as u32, z as u32));
    let in_well = |x: i32, z: i32| (x - wx).abs() <= 1 && (z - wz).abs() <= 1;
    let gutter_x = wx;
    let gutter_from = wz + 2;
    let in_gutter = |x: i32, z: i32| x == gutter_x && z >= gutter_from;
    // Each tile one variant of the setts, and each piece of it (a third of
    // a tile or so) that variant bare, mossy or overgrown: the three are
    // the same stones, so the moss comes and goes across a tile.
    let variant = |x: i32, z: i32| (hash(x, z, 0xc0) >> 8) as usize % layer::COBBLE_SET.len();
    let ways = ways(plan);
    let grown = |v: usize, p: Vec3, id: (i32, i32)| {
        let tier = moss_tier(plan, &ways, Vec2::new(p.x, p.z), id);
        Paint::new(layer::COBBLE_TIERS[tier][v], 1.0, Vec3::ONE)
    };
    let shade = |p: Vec3| ground_shade(plan, Vec2::new(p.x, p.z));
    const CUTS: [f32; 4] = [0.0, 0.3, 0.7, 1.0];
    for z in 0..floor.height as i32 {
        for x in 0..floor.width as i32 {
            if plan.front(x, z).is_some() || in_well(x, z) {
                continue;
            }
            let earth = in_lane(x, z);
            let (fx, fz) = (x as f32, z as f32);
            let gutter = in_gutter(x, z);
            let xs: Vec<f32> = if gutter {
                let (a, b) = (0.5 - GUTTER.0, 0.5 + GUTTER.0);
                vec![0.0, 0.3, a, b, 0.7, 1.0]
            } else {
                CUTS.to_vec()
            };
            for (i, c) in xs.windows(2).enumerate() {
                for (j, r) in CUTS.windows(2).enumerate() {
                    let sunk = gutter && (c[0] - (0.5 - GUTTER.0)).abs() < 1e-5;
                    let y = if sunk { -GUTTER.1 } else { 0.0 };
                    let at = |a: f32, b: f32| Vec3::new(fx + a, y, fz + b);
                    let paint = if sunk {
                        Paint::new(layer::RAMPART, ASHLAR, Vec3::new(0.5, 0.52, 0.55))
                    } else if earth {
                        Paint::new(layer::EARTH, 1.0, Vec3::new(0.82, 0.8, 0.78))
                    } else {
                        let middle = at(0.5 * (c[0] + c[1]), 0.5 * (r[0] + r[1]));
                        grown(variant(x, z), middle, (x * 8 + i as i32, z * 8 + j as i32))
                    };
                    face(
                        mesh,
                        &[
                            at(c[0], r[1]),
                            at(c[1], r[1]),
                            at(c[1], r[0]),
                            at(c[0], r[0]),
                        ],
                        Vec3::Y,
                        &paint,
                        &shade,
                    );
                }
            }
            if gutter {
                // The gutter's sides, and its ends where it starts and
                // where it runs under a front.
                let (a, b) = (fx + 0.5 - GUTTER.0, fx + 0.5 + GUTTER.0);
                let side = Paint::new(layer::RAMPART, ASHLAR, Vec3::new(0.45, 0.46, 0.48));
                let wall = |mesh: &mut MeshData, p: Vec3, q: Vec3, facing: Vec3| {
                    face(
                        mesh,
                        &[p, q, q + Vec3::Y * GUTTER.1, p + Vec3::Y * GUTTER.1],
                        facing,
                        &side,
                        &even(0.6),
                    );
                };
                let lo = -GUTTER.1;
                wall(
                    mesh,
                    Vec3::new(a, lo, fz),
                    Vec3::new(a, lo, fz + 1.0),
                    Vec3::X,
                );
                wall(
                    mesh,
                    Vec3::new(b, lo, fz),
                    Vec3::new(b, lo, fz + 1.0),
                    Vec3::NEG_X,
                );
                if z == gutter_from {
                    wall(mesh, Vec3::new(a, lo, fz), Vec3::new(b, lo, fz), Vec3::Z);
                }
                if plan.front(x, z + 1).is_some() {
                    wall(
                        mesh,
                        Vec3::new(a, lo, fz + 1.0),
                        Vec3::new(b, lo, fz + 1.0),
                        Vec3::NEG_Z,
                    );
                }
            }
        }
    }
    let v = variant(wx, wz);
    build_well_ground(
        mesh,
        (wx, wz),
        layer::COBBLE_SET[v],
        &|p: Vec3, i: usize| grown(v, p, (wx * 8, wz * 8 + 100 + i as i32)),
        &shade,
    );
}

/// The three tiles each way about the well: cobbles under it (`under`), a
/// ring of big setts round it, and cobbles out to the square's edge of the
/// patch, painted piece by piece by `round` (given the middle of the piece
/// and its number).
fn build_well_ground(
    mesh: &mut MeshData,
    (wx, wz): (i32, i32),
    under: u32,
    round: &dyn Fn(Vec3, usize) -> Paint,
    shade: &dyn Fn(Vec3) -> f32,
) {
    const STEPS: usize = 24;
    let c = Vec3::new(wx as f32 + 0.5, 0.0, wz as f32 + 0.5);
    let ray = |i: usize| {
        let a = TAU * i as f32 / STEPS as f32;
        Vec3::new(a.cos(), 0.0, a.sin())
    };
    let cobbles = Paint::new(under, 1.0, Vec3::ONE);
    let setts = Paint::new(layer::RAMPART, ASHLAR, Vec3::new(0.78, 0.76, 0.72));
    let (r0, r1) = WELL_RING;
    for i in 0..STEPS {
        let (a, b) = (ray(i), ray(i + 1));
        // Under the well, darker where its rim overhangs.
        face(
            mesh,
            &[c, c + b * r0, c + a * r0],
            Vec3::Y,
            &cobbles,
            &|p: Vec3| if (p - c).length() > 0.1 { 0.55 } else { 0.7 },
        );
        // The ring: its picture laid round it, two courses of setts.
        let ua = i as f32 / STEPS as f32 * 4.0;
        let ub = (i + 1) as f32 / STEPS as f32 * 4.0;
        let (va, vb) = (0.0, (r1 - r0) / ASHLAR);
        face_with(
            mesh,
            &[c + a * r1, c + a * r0, c + b * r0, c + b * r1],
            Some(&[
                Vec2::new(ua, va),
                Vec2::new(ua, vb),
                Vec2::new(ub, vb),
                Vec2::new(ub, va),
            ]),
            Vec3::Y,
            &setts,
            &|p: Vec3| {
                shade(p)
                    * if (p - c).length() < r0 + 0.01 {
                        0.7
                    } else {
                        0.95
                    }
            },
        );
        // Out to the edge of the patch, three tiles square, mossy where
        // nobody stands to draw.
        let to_edge = |d: Vec3| d * (1.5 / d.x.abs().max(d.z.abs()));
        let piece = [c + a * r1, c + b * r1, c + to_edge(b), c + to_edge(a)];
        let middle = piece.iter().copied().sum::<Vec3>() * 0.25;
        face(mesh, &piece, Vec3::Y, &round(middle, i), shade);
    }
}

// ---------------------------------------------------------------------------
// The town's wall and its gate.

/// Where the gate is: the middle of its opening along X, and the line of
/// the wall's face along Z.
fn gate_at(plan: &TownPlan) -> (f32, f32) {
    let f = &plan.floor;
    for y in 0..f.height as i32 {
        for x in 0..f.width as i32 {
            if plan.front(x, y) == Some(Front::Gate) {
                return (x as f32 + 0.5, y as f32 + 1.0);
            }
        }
    }
    (f.width as f32 * 0.5, 1.0)
}

/// The arch over the gate: its curve from the left springing to the
/// apex to the right springing, as (x, y), and the middle of the circle
/// each point is on.
fn gate_arch(gx: f32) -> Vec<(Vec2, Vec2)> {
    const STEPS: usize = 7;
    let a = GATE_HALF;
    let radius = 1.5 * a;
    let apex_angle = (-1.0f32 / 3.0).acos();
    let mut pts = Vec::new();
    for i in 0..=STEPS {
        let t =
            std::f32::consts::PI + (apex_angle - std::f32::consts::PI) * i as f32 / STEPS as f32;
        let centre = Vec2::new(gx + 0.5 * a, GATE_SPRING);
        pts.push((centre + Vec2::new(t.cos(), t.sin()) * radius, centre));
    }
    for i in (0..STEPS).rev() {
        let (p, _) = pts[i];
        let centre = Vec2::new(gx - 0.5 * a, GATE_SPRING);
        pts.push((Vec2::new(2.0 * gx - p.x, p.y), centre));
    }
    pts
}

/// The top of the gate's opening over `x`.
pub fn gate_top() -> f32 {
    GATE_SPRING + GATE_HALF * 2.0f32.sqrt()
}

fn build_rampart(mesh: &mut MeshData, plan: &TownPlan) {
    let (gx, wz) = gate_at(plan);
    let h = RAMPART_HEIGHT;
    let ashlar = Paint::new(layer::RAMPART, ASHLAR, Vec3::ONE);
    let corners: Vec<f32> = runs(plan)
        .iter()
        .filter(|r| r.front == Front::Rampart)
        .flat_map(|r| {
            let mut c = Vec::new();
            if r.ends[0] == End::Inside {
                c.push(r.start.x);
            }
            if r.ends[1] == End::Inside {
                c.push(r.start.x + r.along.x * r.len);
            }
            c
        })
        .collect();
    let face_rows = [
        (0.0, 0.52),
        (0.5, 0.8),
        (1.4, 1.0),
        (h - COPING.0 - 0.3, 1.0),
        (h - COPING.0, 0.78),
    ];
    let shade = |p: Vec3| {
        let k: f32 = corners
            .iter()
            .map(|&c| 0.6 + 0.4 * smoothstep(0.0, 0.45, (p.x - c).abs()))
            .product();
        ramp(&face_rows, p.y) * k
    };
    let rows: Vec<f32> = face_rows.iter().map(|&(y, _)| y / (h - COPING.0)).collect();
    let tower_l = (gx - TOWER_INNER - TOWER_WIDTH, gx - TOWER_INNER);
    let tower_r = (gx + TOWER_INNER, gx + TOWER_INNER + TOWER_WIDTH);
    // The plain face either side of the towers.
    for (a, b) in [(RAMPART_SPAN.0, tower_l.0), (tower_r.1, RAMPART_SPAN.1)] {
        let mut cuts = vec![a, b];
        for &c in &corners {
            for x in [c - 0.45, c, c + 0.45] {
                if x > a && x < b {
                    cuts.push(x);
                }
            }
        }
        cuts.sort_by(f32::total_cmp);
        let cols: Vec<f32> = cuts.iter().map(|x| (x - a) / (b - a)).collect();
        grid(
            mesh,
            Vec3::new(a, 0.0, wz),
            Vec3::X * (b - a),
            Vec3::Y * (h - COPING.0),
            &cols,
            &rows,
            &ashlar,
            &shade,
        );
    }
    // The coping along the top of the face, and the merlons over it.
    let coping = |mesh: &mut MeshData, a: f32, b: f32, y: f32| {
        cuboid(
            mesh,
            Vec3::new(a, y - COPING.0, wz - 0.3),
            [
                Vec3::X * (b - a),
                Vec3::Z * (0.3 + COPING.1),
                Vec3::Y * COPING.0,
            ],
            &ashlar,
            &|p: Vec3| if p.y < y - 0.01 { 0.55 } else { 0.95 },
            &[Vec3::NEG_Z],
        );
    };
    let (mw, mg, mh, md) = MERLON;
    let merlons = |mesh: &mut MeshData, a: f32, b: f32, y: f32| {
        let n = ((b - a + mg) / (mw + mg)).floor().max(1.0) as usize;
        let gap = if n > 1 {
            (b - a - n as f32 * mw) / (n - 1) as f32
        } else {
            0.0
        };
        for k in 0..n {
            let x = a + k as f32 * (mw + gap);
            cuboid(
                mesh,
                Vec3::new(x, y, wz - md),
                [Vec3::X * mw, Vec3::Z * md, Vec3::Y * mh],
                &ashlar,
                &|p: Vec3| if p.y > y + mh - 0.01 { 1.0 } else { 0.85 },
                &[Vec3::NEG_Y, Vec3::NEG_Z],
            );
        }
    };
    for (a, b) in [
        (RAMPART_SPAN.0, tower_l.0),
        (tower_l.1, tower_r.0),
        (tower_r.1, RAMPART_SPAN.1),
    ] {
        coping(mesh, a, b, h);
        merlons(mesh, a, b, h);
    }
    // Its far ends, out in the dark.
    for (x, facing) in [(RAMPART_SPAN.0, Vec3::NEG_X), (RAMPART_SPAN.1, Vec3::X)] {
        face(
            mesh,
            &[
                Vec3::new(x, 0.0, wz - RAMPART_THICK),
                Vec3::new(x, 0.0, wz),
                Vec3::new(x, h, wz),
                Vec3::new(x, h, wz - RAMPART_THICK),
            ],
            facing,
            &ashlar,
            &even(0.6),
        );
    }

    build_gate(mesh, gx, wz, &ashlar, &shade, &rows);
    for (a, b) in [tower_l, tower_r] {
        build_tower(mesh, a, b, wz, &ashlar);
    }
}

/// The wall between the towers with the gate in it: a pointed arch ringed
/// with voussoirs, its doors set back in it.
fn build_gate(
    mesh: &mut MeshData,
    gx: f32,
    wz: f32,
    ashlar: &Paint,
    shade: &dyn Fn(Vec3) -> f32,
    rows: &[f32],
) {
    let h = RAMPART_HEIGHT - COPING.0;
    let arch = gate_arch(gx);
    let (left, right) = (gx - TOWER_INNER, gx + TOWER_INNER);
    let (open0, open1) = (gx - GATE_HALF, gx + GATE_HALF);
    // The piers either side of the opening.
    for (a, b) in [(left, open0), (open1, right)] {
        grid(
            mesh,
            Vec3::new(a, 0.0, wz),
            Vec3::X * (b - a),
            Vec3::Y * h,
            &[0.0, 1.0],
            rows,
            ashlar,
            shade,
        );
    }
    // Over the arch: a strip of wall above each stretch of the curve.
    for pair in arch.windows(2) {
        let (p, q) = (pair[0].0, pair[1].0);
        face(
            mesh,
            &[
                Vec3::new(p.x, p.y, wz),
                Vec3::new(q.x, q.y, wz),
                Vec3::new(q.x, h, wz),
                Vec3::new(p.x, h, wz),
            ],
            Vec3::Z,
            ashlar,
            shade,
        );
    }
    // The opening's sides and the underside of the arch, in shadow.
    let reveal = ashlar.tinted(Vec3::splat(0.85));
    let back = wz - GATE_RECESS;
    for (x, facing) in [(open0, Vec3::X), (open1, Vec3::NEG_X)] {
        face(
            mesh,
            &[
                Vec3::new(x, 0.0, wz),
                Vec3::new(x, 0.0, back),
                Vec3::new(x, GATE_SPRING, back),
                Vec3::new(x, GATE_SPRING, wz),
            ],
            facing,
            &reveal,
            &|p: Vec3| 0.35 + 0.25 * smoothstep(back, wz, p.z),
        );
    }
    for pair in arch.windows(2) {
        let ((p, cp), (q, _)) = (pair[0], pair[1]);
        let mid = (p + q) * 0.5;
        let inward = (cp - mid).normalize();
        face(
            mesh,
            &[
                Vec3::new(p.x, p.y, wz),
                Vec3::new(q.x, q.y, wz),
                Vec3::new(q.x, q.y, back),
                Vec3::new(p.x, p.y, back),
            ],
            Vec3::new(inward.x, inward.y, 0.0),
            &reveal,
            &|p: Vec3| 0.3 + 0.25 * smoothstep(back, wz, p.z),
        );
    }
    // The doors: two leaves of planks and iron, meeting in the middle.
    let leaf = Paint::new(layer::GATE, 1.0, Vec3::new(0.95, 0.9, 0.86));
    let apex = gate_top();
    let half = arch.len() / 2;
    for (side, curve) in [(0, &arch[..=half]), (1, &arch[half..])] {
        for pair in curve.windows(2) {
            let (p, q) = (pair[0].0, pair[1].0);
            // U from the hanging edge (0) to the meeting edge (1).
            let u = |x: f32| {
                if side == 0 {
                    (x - open0) / GATE_HALF
                } else {
                    (open1 - x) / GATE_HALF
                }
            };
            let v = |y: f32| 1.0 - y / apex;
            let pts = [
                Vec3::new(p.x, 0.0, back),
                Vec3::new(q.x, 0.0, back),
                Vec3::new(q.x, q.y, back),
                Vec3::new(p.x, p.y, back),
            ];
            face_with(
                mesh,
                &pts,
                Some(&[
                    Vec2::new(u(p.x), v(0.0)),
                    Vec2::new(u(q.x), v(0.0)),
                    Vec2::new(u(q.x), v(q.y)),
                    Vec2::new(u(p.x), v(p.y)),
                ]),
                Vec3::Z,
                &leaf,
                &|p: Vec3| 0.42 + 0.3 * (p.y / apex),
            );
        }
    }
    // The threshold under them.
    face(
        mesh,
        &[
            Vec3::new(open0, 0.04, back),
            Vec3::new(open1, 0.04, back),
            Vec3::new(open1, 0.04, wz),
            Vec3::new(open0, 0.04, wz),
        ],
        Vec3::Y,
        ashlar,
        &even(0.5),
    );
    face(
        mesh,
        &[
            Vec3::new(open0, 0.0, wz),
            Vec3::new(open1, 0.0, wz),
            Vec3::new(open1, 0.04, wz),
            Vec3::new(open0, 0.04, wz),
        ],
        Vec3::Z,
        ashlar,
        &even(0.5),
    );
    // The voussoirs: a band of wedge stones round the arch, a little proud,
    // their picture laid round the curve so the joints run to its centre.
    let (broad, proud) = ARCHIVOLT;
    let z = wz + proud;
    let mut run = 0.0;
    for pair in arch.windows(2) {
        let ((p, cp), (q, cq)) = (pair[0], pair[1]);
        let (po, qo) = (
            p + (p - cp).normalize() * broad,
            q + (q - cq).normalize() * broad,
        );
        let len = (q - p).length();
        let (ua, ub) = (run / ASHLAR, (run + len) / ASHLAR);
        run += len;
        let v = broad / ASHLAR;
        let at = |p: Vec2, z: f32| Vec3::new(p.x, p.y, z);
        face_with(
            mesh,
            &[at(p, z), at(q, z), at(qo, z), at(po, z)],
            Some(&[
                Vec2::new(ua, v),
                Vec2::new(ub, v),
                Vec2::new(ub, 0.0),
                Vec2::new(ua, 0.0),
            ]),
            Vec3::Z,
            ashlar,
            &even(0.95),
        );
        // Its outer edge and its inner edge.
        let mid = (po + qo) * 0.5;
        face(
            mesh,
            &[at(po, wz), at(qo, wz), at(qo, z), at(po, z)],
            Vec3::new(mid.x - cp.x, mid.y - cp.y, 0.0),
            ashlar,
            &even(0.8),
        );
        face(
            mesh,
            &[at(p, wz), at(q, wz), at(q, z), at(p, z)],
            Vec3::new(cp.x - p.x, cp.y - p.y, 0.0),
            ashlar,
            &even(0.6),
        );
    }
    // The jambs' faces below the springing, proud like the voussoirs.
    for (x0, x1) in [(open0 - broad, open0), (open1, open1 + broad)] {
        cuboid(
            mesh,
            Vec3::new(x0, 0.0, wz),
            [Vec3::X * (x1 - x0), Vec3::Z * proud, Vec3::Y * GATE_SPRING],
            ashlar,
            &|p: Vec3| ramp(&[(0.0, 0.5), (0.6, 0.85), (1.5, 0.95)], p.y),
            &[Vec3::NEG_Z, Vec3::NEG_Y, Vec3::Y],
        );
    }
    // A keystone over the apex, where the two curves of voussoirs meet.
    let apex = gate_top();
    cuboid(
        mesh,
        Vec3::new(gx - 0.13, apex - 0.06, wz),
        [
            Vec3::X * 0.26,
            Vec3::Z * (proud + 0.03),
            Vec3::Y * (broad + 0.16),
        ],
        ashlar,
        &even(0.95),
        &[Vec3::NEG_Z],
    );
}

/// A square tower beside the gate, standing a little into the square and
/// over the wall, battered at its foot, with arrow slits and merlons.
fn build_tower(mesh: &mut MeshData, x0: f32, x1: f32, wz: f32, ashlar: &Paint) {
    let th = TOWER_HEIGHT;
    let front = wz + TOWER_OUT;
    let back = wz - RAMPART_THICK - 0.5;
    let rows = [
        (0.0, 0.55),
        (0.6, 0.82),
        (1.5, 1.0),
        (th - 0.4, 0.95),
        (th, 0.85),
    ];
    let shade = |p: Vec3| ramp(&rows, p.y);
    // A little darker than the wall, and darker still at its arrises, so
    // it stands out from the face it rises from.
    let ashlar = &ashlar.tinted(Vec3::new(0.88, 0.86, 0.84));
    let arris = |p: Vec3| {
        let edge = (p.x - x0).min(x1 - p.x);
        shade(p) * (0.72 + 0.28 * smoothstep(0.0, 0.2, edge))
    };
    grid(
        mesh,
        Vec3::new(x0, BATTER.1, front),
        Vec3::X * (x1 - x0),
        Vec3::Y * (th - BATTER.1),
        &[0.0, 0.16, 0.84, 1.0],
        &[0.0, 0.2, 0.8, 1.0],
        ashlar,
        &arris,
    );
    // The batter: a sloping skirt at the foot.
    let foot = front + BATTER.0;
    face(
        mesh,
        &[
            Vec3::new(x0 - BATTER.0, 0.0, foot),
            Vec3::new(x1 + BATTER.0, 0.0, foot),
            Vec3::new(x1, BATTER.1, front),
            Vec3::new(x0, BATTER.1, front),
        ],
        Vec3::new(0.0, 0.2, 1.0),
        ashlar,
        &|p: Vec3| if p.y < 0.1 { 0.5 } else { 0.75 },
    );
    // The sides: low down only as far as the wall's face, over the wall
    // their whole depth.
    for (x, facing, sign) in [(x0, Vec3::NEG_X, -1.0), (x1, Vec3::X, 1.0)] {
        let pts_low = [
            Vec3::new(x, BATTER.1, wz),
            Vec3::new(x, BATTER.1, front),
            Vec3::new(x, RAMPART_HEIGHT, front),
            Vec3::new(x, RAMPART_HEIGHT, wz),
        ];
        face(mesh, &pts_low, facing, ashlar, &shade);
        face(
            mesh,
            &[
                Vec3::new(x, RAMPART_HEIGHT, back),
                Vec3::new(x, RAMPART_HEIGHT, front),
                Vec3::new(x, th, front),
                Vec3::new(x, th, back),
            ],
            facing,
            ashlar,
            &shade,
        );
        let xb = x + sign * BATTER.0;
        face(
            mesh,
            &[
                Vec3::new(xb, 0.0, wz),
                Vec3::new(xb, 0.0, foot),
                Vec3::new(x, BATTER.1, front),
                Vec3::new(x, BATTER.1, wz),
            ],
            facing + Vec3::Y * 0.2,
            ashlar,
            &even(0.55),
        );
    }
    // Arrow slits, dark.
    let slit = Paint::new(layer::PLAIN, 1.0, Vec3::new(0.03, 0.03, 0.035));
    let xm = (x0 + x1) * 0.5;
    for y in [2.4, 4.9] {
        face(
            mesh,
            &[
                Vec3::new(xm - 0.04, y, front + 0.005),
                Vec3::new(xm + 0.04, y, front + 0.005),
                Vec3::new(xm + 0.04, y + 0.62, front + 0.005),
                Vec3::new(xm - 0.04, y + 0.62, front + 0.005),
            ],
            Vec3::Z,
            &slit,
            &even(1.0),
        );
    }
    // A course where it rises over the wall, and merlons round its top.
    cuboid(
        mesh,
        Vec3::new(x0 - 0.05, RAMPART_HEIGHT - COPING.0, back),
        [
            Vec3::X * (x1 - x0 + 0.1),
            Vec3::Z * (front + 0.05 - back),
            Vec3::Y * COPING.0,
        ],
        ashlar,
        &|p: Vec3| {
            if p.y < RAMPART_HEIGHT - 0.01 {
                0.55
            } else {
                0.9
            }
        },
        &[Vec3::NEG_Z],
    );
    let (_, _, mh, _) = MERLON;
    let block = |mesh: &mut MeshData, xa: f32, xb: f32, za: f32, zb: f32| {
        cuboid(
            mesh,
            Vec3::new(xa, th, za),
            [Vec3::X * (xb - xa), Vec3::Z * (zb - za), Vec3::Y * mh],
            ashlar,
            &|p: Vec3| if p.y > th + mh - 0.01 { 1.0 } else { 0.85 },
            &[Vec3::NEG_Y],
        );
    };
    let c = 0.35;
    let depth = front - back;
    block(mesh, x0, x0 + c, front - c, front);
    block(mesh, x1 - c, x1, front - c, front);
    block(mesh, x0, x0 + c, back, back + c);
    block(mesh, x1 - c, x1, back, back + c);
    block(mesh, xm - 0.14, xm + 0.14, front - 0.3, front);
    block(mesh, xm - 0.14, xm + 0.14, back, back + 0.3);
    let zm = back + depth * 0.5;
    block(mesh, x0, x0 + 0.3, zm - 0.16, zm + 0.16);
    block(mesh, x1 - 0.3, x1, zm - 0.16, zm + 0.16);
}

// ---------------------------------------------------------------------------
// Beyond the square.
//
// Over the square's roofs the town goes on, and over its wall the country:
// two rows of further roofs on the south, east and west, a steeple among
// them, a tower and the crowns of big trees beyond the wall, all near
// black against the sky, and paler the further off they stand, as the
// night air takes them into the horizon's colour. None of it can be
// reached or is on the plan; it is only ever seen over what stands round
// the square, so it is plain shapes: walls with nothing in them, roofs,
// chimneys, crossed cards for the trees. How high each thing stands is
// worked out from what it has to clear: the square's own skyline, seen
// from the middle of the square (and, for what stands beyond the town's
// wall, which is taller than any roof, from the south of the square). And
// nothing of it stands in front of the moon from wherever the moon is
// seen over the square's roofs.

/// How dark the town beyond the square is, as a tint on its roofs: near
/// black, so it stands as a shape against the sky.
const FAR_TINT: f32 = 0.22;
/// How far a far house's ridge rises over its eaves, as a share of the
/// span under it: steep, so its gables read at a distance.
const FAR_PITCH: (f32, f32) = (0.6, 0.85);
/// How far over the square's skyline, seen from where it is worked out
/// from, the near row and the far row rise (as height over distance), and
/// a tree over the houses round it.
const NEAR_CLEAR: (f32, f32) = (0.015, 0.07);
const FAR_CLEAR: (f32, f32) = (0.0, 0.07);
const TREE_CLEAR: f32 = 0.025;
/// How far either way of the moon, and under it, nothing stands, as seen
/// from the square: room for the moon and its ring.
const MOON_CLEAR: f32 = 4.0 * std::f32::consts::PI / 180.0;
/// Steps of bearing in a [`Horizon`], all the way round.
const BEARINGS: usize = 720;

/// The bearing of `d` (along X and Z) seen from above: 0 north (-Z), a
/// quarter turn east (+X), as the camera's yaw, from 0 to a whole turn.
fn bearing(d: Vec2) -> f32 {
    d.x.atan2(-d.y).rem_euclid(TAU)
}

/// The angle from bearing `b` to bearing `a`, the short way round.
fn turn_between(a: f32, b: f32) -> f32 {
    (a - b + std::f32::consts::PI).rem_euclid(TAU) - std::f32::consts::PI
}

fn flat(p: Vec3) -> Vec2 {
    Vec2::new(p.x, p.z)
}

/// Where the square is looked out from, to work out what must clear its
/// roofs: the middle of its open ground (leaving out the lane), and a tile
/// in from the south side of it, the one place where much is seen over the
/// town's wall.
fn lookouts(plan: &TownPlan) -> (Vec2, Vec2) {
    let f = &plan.floor;
    let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
    for y in 0..f.height as i32 {
        let open: Vec<i32> = (0..f.width as i32)
            .filter(|&x| plan.front(x, y).is_none())
            .collect();
        if let (Some(&a), Some(&b), true) = (open.first(), open.last(), open.len() >= 6) {
            lo = lo.min(Vec2::new(a as f32, y as f32));
            hi = hi.max(Vec2::new(b as f32 + 1.0, y as f32 + 1.0));
        }
    }
    let middle = (lo + hi) * 0.5;
    (middle, Vec2::new(middle.x, hi.y - 1.0))
}

/// Every edge of the square's mesh that stands above a man: what makes
/// its skyline.
fn skyline_edges(square: &MeshData) -> Vec<[Vec3; 2]> {
    let mut edges = Vec::new();
    for t in square.indices.chunks(3) {
        let p = [0, 1, 2].map(|i| Vec3::from(square.vertices[t[i] as usize].position));
        if p.iter().all(|p| p.y < 1.5) {
            continue;
        }
        for i in 0..3 {
            edges.push([p[i], p[(i + 1) % 3]]);
        }
    }
    edges
}

/// The square's skyline seen from one place on its ground at eye height:
/// for each step of bearing all the way round, how steeply the highest
/// thing built round the square there rises above the eyes, as its height
/// over the eyes over its distance.
struct Horizon {
    from: Vec2,
    rise: Vec<f32>,
}

impl Horizon {
    fn new(edges: &[[Vec3; 2]], from: Vec2) -> Horizon {
        let eye = crate::player::EYE_HEIGHT;
        let step = TAU / BEARINGS as f32;
        let mut rise = vec![f32::NEG_INFINITY; BEARINGS];
        for &[a, b] in edges {
            let (da, db) = (flat(a) - from, flat(b) - from);
            // Enough points along it that none of the steps it crosses is
            // missed.
            let span = da.perp_dot(db).atan2(da.dot(db)).abs();
            let n = ((span / step) * 2.0).ceil().clamp(1.0, 2000.0) as usize;
            for i in 0..=n {
                let p = a.lerp(b, i as f32 / n as f32);
                let d = flat(p) - from;
                let dist = d.length();
                if dist < 0.25 {
                    continue;
                }
                let k = ((bearing(d) / step) as usize).min(BEARINGS - 1);
                rise[k] = rise[k].max((p.y - eye) / dist);
            }
        }
        Horizon { from, rise }
    }

    /// How high the skyline rises over the bearings within `half` of
    /// `centre`, one by one.
    fn across(&self, centre: f32, half: f32) -> impl Iterator<Item = f32> + '_ {
        let step = TAU / BEARINGS as f32;
        let a = ((centre - half) / step).floor() as i64;
        let b = ((centre + half) / step).ceil() as i64;
        (a..=b).map(|i| self.rise[i.rem_euclid(BEARINGS as i64) as usize].max(0.0))
    }

    /// The highest the skyline rises within `half` of `centre`.
    #[cfg(test)]
    fn over(&self, centre: f32, half: f32) -> f32 {
        self.across(centre, half).fold(0.0, f32::max)
    }

    /// How high the skyline rises within `half` of `centre` on the whole:
    /// what something standing there has to clear to be seen over it,
    /// here a little and there more, as the roofs in front go up and down.
    fn mean(&self, centre: f32, half: f32) -> f32 {
        let (sum, n) = self
            .across(centre, half)
            .fold((0.0, 0), |(s, n), r| (s + r, n + 1));
        sum / n as f32
    }
}

/// The bearing of the middle of `corners` from `from`, and how far either
/// side of it they reach.
fn spread(from: Vec2, corners: &[Vec2]) -> (f32, f32) {
    let middle = corners.iter().copied().sum::<Vec2>() / corners.len() as f32;
    let centre = bearing(middle - from);
    let half = corners
        .iter()
        .map(|&c| turn_between(bearing(c - from), centre).abs())
        .fold(0.0, f32::max);
    (centre, half)
}

/// The moon over [Town], and every place on the square it is seen from
/// over the square's own roofs.
struct Moon {
    bearing: f32,
    /// The steepest anything may rise towards it: its height less
    /// [`MOON_CLEAR`].
    rise: f32,
    seen_from: Vec<Vec2>,
}

impl Moon {
    fn over(plan: &TownPlan, square: &MeshData) -> Moon {
        let dir = crate::world::TOWN_SKY.moon_dir.normalize();
        let tall: Vec<[Vec3; 3]> = square
            .indices
            .chunks(3)
            .map(|t| [0, 1, 2].map(|i| Vec3::from(square.vertices[t[i] as usize].position)))
            .filter(|p| p.iter().any(|p| p.y > 1.0))
            .collect();
        let f = &plan.floor;
        let mut seen_from = Vec::new();
        for z in 0..f.height as i32 {
            for x in 0..f.width as i32 {
                if plan.front(x, z).is_some() {
                    continue;
                }
                let at = Vec2::new(x as f32 + 0.5, z as f32 + 0.5);
                let eye = Vec3::new(at.x, crate::player::EYE_HEIGHT, at.y);
                if !tall.iter().any(|&t| crosses(t, eye, dir)) {
                    seen_from.push(at);
                }
            }
        }
        let height = dir.y.asin();
        Moon {
            bearing: bearing(flat(dir)),
            rise: (height - MOON_CLEAR).tan(),
            seen_from,
        }
    }

    /// The highest something standing on `corners` may reach and still
    /// keep clear of the moon from everywhere it is seen.
    fn cap(&self, corners: &[Vec2]) -> f32 {
        let mut cap = f32::INFINITY;
        for &v in &self.seen_from {
            let (centre, half) = spread(v, corners);
            if turn_between(centre, self.bearing).abs() < half + MOON_CLEAR {
                let near = corners
                    .iter()
                    .map(|&c| c.distance(v))
                    .fold(f32::MAX, f32::min);
                // The lowest eyes see the most of it over the roofs.
                let eyes = crate::races::Race::Gnome.def().eyes;
                cap = cap.min(eyes + self.rise * near);
            }
        }
        cap
    }
}

/// Whether the ray from `o` along `dir` passes through the triangle `t`,
/// from either side.
fn crosses([a, b, c]: [Vec3; 3], o: Vec3, dir: Vec3) -> bool {
    let (e1, e2) = (b - a, c - a);
    let p = dir.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1e-9 {
        return false;
    }
    let q = o - a;
    let u = q.dot(p) / det;
    let w = dir.dot(q.cross(e1)) / det;
    u >= 0.0 && w >= 0.0 && u + w <= 1.0 && e2.dot(q.cross(e1)) / det > 1e-4
}

/// How high things beyond the square must stand to be seen over it.
struct Sight<'a> {
    horizon: &'a Horizon,
    moon: &'a Moon,
}

impl Sight<'_> {
    /// The height something standing on `corners` should reach: `clear`
    /// (as height over distance) over the square's skyline behind which
    /// it stands, but no higher than keeps it clear of the moon.
    fn top(&self, corners: &[Vec2], clear: f32) -> f32 {
        self.wanted(corners, clear).min(self.moon.cap(corners))
    }

    /// The height something standing on `corners` should reach to rise
    /// `clear` over the square's skyline, the moon left aside.
    fn wanted(&self, corners: &[Vec2], clear: f32) -> f32 {
        let from = self.horizon.from;
        let (centre, half) = spread(from, corners);
        let middle = corners.iter().copied().sum::<Vec2>() / corners.len() as f32;
        crate::player::EYE_HEIGHT
            + (self.horizon.mean(centre, half) + clear) * middle.distance(from)
    }
}

/// The corners of a footprint `width` along `along` by `depth` across it,
/// round `centre`.
fn footprint(centre: Vec2, along: Vec2, width: f32, depth: f32) -> [Vec2; 4] {
    let across = Vec2::new(-along.y, along.x);
    let (a, b) = (along * width * 0.5, across * depth * 0.5);
    [
        centre - a - b,
        centre + a - b,
        centre + a + b,
        centre - a + b,
    ]
}

/// A house of the town beyond the square, `width` along `along` and
/// `depth` across, round `centre`: free at both ends, no jetty, nothing in
/// its walls. Its colours are near black.
#[allow(clippy::too_many_arguments)]
fn far_house(
    centre: Vec2,
    along: Vec2,
    width: f32,
    depth: f32,
    eaves: f32,
    ridge: f32,
    roof: Roof,
    dice: &mut Dice,
) -> House {
    let out = Vec2::new(-along.y, along.x);
    let run = Run {
        start: centre - along * width * 0.5 + out * depth * 0.5,
        along,
        len: width,
        front: Front::House,
        ends: [End::Outside; 2],
    };
    let k = FAR_TINT * dice.within((0.8, 1.15));
    let thatch = dice.chance(0.35);
    let wash = WASHES[(dice.roll() * WASHES.len() as f32) as usize % WASHES.len()];
    House {
        run,
        s: (0.0, width),
        shown: (0.0, width),
        free: [true, true],
        depth,
        ground: eaves * 0.5,
        jetty: 0.0,
        eaves,
        ridge,
        roof,
        thatch,
        stone_ground: dice.chance(0.5),
        stone_upper: false,
        chimney: None,
        door: None,
        windows: Vec::new(),
        sign: None,
        plaster: wash * k * 0.5,
        stone: Vec3::splat(k * 0.8),
        timber: Vec3::splat(k * 0.6),
        roofing: Vec3::splat(k)
            * if thatch {
                Vec3::new(1.0, 0.95, 0.85)
            } else {
                Vec3::ONE
            },
        shutters: Vec3::ZERO,
        shift: Vec2::new(dice.roll(), dice.roll()),
    }
}

/// A far house as a dark shape: its walls up from the ground, its roof,
/// and a chimney standing at `chimney` (along, across, top) if it has one.
fn build_far_house(mesh: &mut MeshData, h: &House, chimney: Option<(f32, f32, f32)>) {
    let f = h.run.frame();
    let (w, d, e) = (h.s.1, h.depth, h.eaves);
    let wall = if h.stone_ground {
        Paint::new(layer::HOUSE_STONE, 1.0, h.stone)
    } else {
        Paint::new(layer::PLASTER, 1.0, h.plaster)
    }
    .shifted(h.shift);
    let roofing = Paint::new(
        if h.thatch {
            layer::THATCH
        } else {
            layer::SHINGLES
        },
        1.0,
        h.roofing,
    )
    .shifted(h.shift);
    let under = Paint::new(layer::BEAM, 1.0, h.timber).shifted(h.shift);
    let shade = |p: Vec3| 0.6 + 0.3 * smoothstep(0.0, e, p.y);
    for (corners, facing) in [
        ([(0.0, 0.0), (w, 0.0)], f.out),
        ([(w, -d), (0.0, -d)], -f.out),
        ([(0.0, -d), (0.0, 0.0)], -f.along),
        ([(w, 0.0), (w, -d)], f.along),
    ] {
        let [(s0, u0), (s1, u1)] = corners;
        face(
            mesh,
            &[
                f.at(s0, u0, 0.0),
                f.at(s1, u1, 0.0),
                f.at(s1, u1, e),
                f.at(s0, u0, e),
            ],
            facing,
            &wall,
            &shade,
        );
    }
    match h.roof {
        Roof::Eaves => build_eaves_roof(mesh, h, &f, &roofing, &under, &wall),
        Roof::Gable => build_gable_roof(mesh, h, &f, &roofing, &under, &wall),
    }
    if let Some((s, u, top)) = chimney {
        let stone = Paint::new(layer::HOUSE_STONE, 1.0, h.stone).shifted(h.shift);
        cuboid(
            mesh,
            f.at(s - 0.25, u - 0.22, e),
            [f.along * 0.5, f.out * 0.44, Vec3::Y * (top - e)],
            &stone,
            &even(0.8),
            &[Vec3::NEG_Y],
        );
    }
}

/// A big tree beyond the square: three cards crossed through one another,
/// each `width` across, the crown's picture on both faces, standing on
/// `centre` and reaching up to `top`.
fn build_tree(mesh: &mut MeshData, centre: Vec2, width: f32, top: f32, turn: f32) {
    let paint = Paint::new(layer::CROWN, 1.0, Vec3::new(0.62, 0.66, 0.58));
    let inset = 0.5 / crate::textures::SIZE as f32;
    let uvs = [
        Vec2::new(inset, 1.0 - inset),
        Vec2::new(1.0 - inset, 1.0 - inset),
        Vec2::new(1.0 - inset, inset),
        Vec2::new(inset, inset),
    ];
    let bottom = top - width * 1.15;
    let shade = |p: Vec3| 0.55 + 0.45 * smoothstep(bottom, top, p.y);
    let foot = Vec3::new(centre.x, bottom, centre.y);
    for k in 0..3 {
        let a = turn + k as f32 * TAU / 6.0;
        let right = Vec3::new(a.cos(), 0.0, a.sin()) * width * 0.5;
        let up = Vec3::Y * (top - bottom);
        let pts = [
            foot - right,
            foot + right,
            foot + right + up,
            foot - right + up,
        ];
        let n = right.cross(up);
        for facing in [n, -n] {
            face_with(mesh, &pts, Some(&uvs), facing, &paint, &shade);
        }
    }
}

/// A square tower `side` across on `centre`, turned by `turn`, its walls
/// up to `eaves` and a spire on them up to `tip`: a slender one with small
/// pinnacles at the corners round its foot if `pinnacles`, else a cap
/// standing out over the walls.
fn build_tower_far(
    mesh: &mut MeshData,
    centre: Vec2,
    side: f32,
    eaves: f32,
    tip: f32,
    turn: f32,
    pinnacles: bool,
) {
    let stone = Paint::new(layer::HOUSE_STONE, 1.0, Vec3::splat(FAR_TINT * 0.8));
    let roofing = Paint::new(layer::SHINGLES, 1.0, Vec3::splat(FAR_TINT));
    let along = Vec2::new(turn.cos(), turn.sin());
    let corners = footprint(centre, along, side, side).map(|c| Vec3::new(c.x, 0.0, c.y));
    let ax = Vec3::new(along.x, 0.0, along.y) * side;
    let az = Vec3::new(-along.y, 0.0, along.x) * side;
    cuboid(
        mesh,
        corners[0],
        [ax, az, Vec3::Y * eaves],
        &stone,
        &|p: Vec3| 0.6 + 0.3 * smoothstep(0.0, eaves, p.y),
        &[Vec3::NEG_Y, Vec3::Y],
    );
    // The spire: inside the pinnacles, or standing a little out over the
    // walls with its underside.
    let apex = Vec3::new(centre.x, tip, centre.y);
    let middle = Vec3::new(centre.x, eaves, centre.y);
    let reach = if pinnacles { 0.85 } else { 1.1 };
    let base: Vec<Vec3> = corners
        .iter()
        .map(|&c| middle + (Vec3::new(c.x, eaves, c.z) - middle) * reach)
        .collect();
    for i in 0..4 {
        let (a, b) = (base[i], base[(i + 1) % 4]);
        let out = ((a + b) * 0.5 - middle).normalize();
        face(
            mesh,
            &[a, b, apex],
            out + Vec3::Y * 0.2,
            &roofing,
            &|p: Vec3| 0.75 + 0.25 * smoothstep(eaves, tip, p.y),
        );
    }
    if !pinnacles {
        face(mesh, &base, Vec3::NEG_Y, &stone, &even(0.4));
    } else {
        let h = (tip - eaves) * 0.2;
        for &c in &corners {
            let c = Vec3::new(c.x, eaves, c.z);
            let r = (middle - c).normalize() * side * 0.12;
            let sq = [c, c + r.cross(Vec3::Y), c + r * 2.0, c - r.cross(Vec3::Y)];
            let top = c + r + Vec3::Y * h;
            for i in 0..4 {
                let (a, b) = (sq[i], sq[(i + 1) % 4]);
                let out = ((a + b) * 0.5 - (c + r)).normalize();
                face(mesh, &[a, b, top], out, &roofing, &even(0.8));
            }
        }
    }
}

/// A row of the town beyond the square: houses, and now and then a tree,
/// along the line from `from` to `to`, each set back from it by up to
/// `back`, away from the square, and rising over the square's skyline by
/// somewhere in `clear`.
struct Row {
    from: Vec2,
    to: Vec2,
    back: f32,
    clear: (f32, f32),
}

fn build_row(mesh: &mut MeshData, row: &Row, sight: &Sight, dice: &mut Dice) {
    let line = row.to - row.from;
    let len = line.length();
    let dir = line / len;
    let mut away = Vec2::new(-dir.y, dir.x);
    if away.dot(row.from - sight.horizon.from) < 0.0 {
        away = -away;
    }
    let mut t = dice.within((0.0, 1.0));
    while t < len {
        let back = dice.within((0.0, row.back));
        if dice.chance(0.2) {
            let width = dice.within((3.4, 5.0));
            let centre = row.from + dir * (t + width * 0.5) + away * (back + width * 0.3);
            let corners = footprint(centre, dir, width, width * 0.6);
            let top = sight.top(&corners, dice.within(row.clear) + TREE_CLEAR);
            build_tree(mesh, centre, width, top, dice.roll() * TAU);
            t += width * dice.within((0.6, 0.95));
            continue;
        }
        let span = dice.within((2.4, 4.0));
        let depth = dice.within((2.2, 3.4));
        let along = Vec2::from_angle(dice.within((-0.4, 0.4))).rotate(dir);
        let roof = if dice.chance(0.4) {
            Roof::Gable
        } else {
            Roof::Eaves
        };
        let centre = row.from + dir * (t + span * 0.5) + away * (back + depth * 0.5);
        let corners = footprint(centre, along, span, depth);
        let rise = dice.within(FAR_PITCH)
            * match roof {
                Roof::Gable => span,
                Roof::Eaves => depth,
            };
        let cap = sight.moon.cap(&corners);
        let ridge = sight.wanted(&corners, dice.within(row.clear)).min(cap);
        let h = far_house(centre, along, span, depth, ridge - rise, ridge, roof, dice);
        let stack = dice.within((0.5, 0.9));
        let chimney = (dice.chance(0.45) && ridge + stack <= cap).then(|| {
            let (s, u) = match roof {
                Roof::Eaves => (
                    span * if dice.chance(0.5) { 0.2 } else { 0.8 },
                    -depth * 0.5 + dice.within((-0.3, 0.3)),
                ),
                Roof::Gable => (
                    span * dice.within((0.3, 0.7)),
                    -depth * dice.within((0.25, 0.75)),
                ),
            };
            (s, u, ridge + stack)
        });
        // One held down out of the moon's way so far it would not show
        // over the square at all is left out.
        if ridge - rise > 1.0 {
            build_far_house(mesh, &h, chimney);
        }
        t += span + dice.within((-0.2, 0.8));
    }
}

/// What is seen of the town and the country beyond the square, over its
/// roofs and its wall: never on the plan, never in reach. `square` is the
/// square's own mesh, whose skyline it stands over.
fn build_beyond(plan: &TownPlan, square: &MeshData) -> MeshData {
    let (middle, south) = lookouts(plan);
    let edges = skyline_edges(square);
    let moon = Moon::over(plan, square);
    let from_middle = Horizon::new(&edges, middle);
    let from_south = Horizon::new(&edges, south);
    let town = Sight {
        horizon: &from_middle,
        moon: &moon,
    };
    let country = Sight {
        horizon: &from_south,
        moon: &moon,
    };
    let (w, h) = (plan.floor.width as f32, plan.floor.height as f32);
    let mut mesh = MeshData::default();
    // The near row six to twelve tiles behind the square's house fronts,
    // the far row sixteen to twenty-two, on the south, east and west. The
    // far rows stop short of the corners, where seen end on from across
    // the square they would heap up into one pale mass.
    let (top, gate) = (3.0, middle.x);
    let rows = [
        (
            Vec2::new(-6.0, h + 4.0),
            Vec2::new(w + 6.0, h + 4.0),
            2.5,
            NEAR_CLEAR,
        ),
        (
            Vec2::new(w + 6.0, top),
            Vec2::new(w + 6.0, h + 2.0),
            2.5,
            NEAR_CLEAR,
        ),
        (
            Vec2::new(-6.0, h + 2.0),
            Vec2::new(-6.0, top),
            2.5,
            NEAR_CLEAR,
        ),
        (
            Vec2::new(-11.0, h + 12.0),
            Vec2::new(w + 11.0, h + 12.0),
            3.0,
            FAR_CLEAR,
        ),
        (
            Vec2::new(w + 15.0, top),
            Vec2::new(w + 15.0, h + 4.0),
            2.5,
            FAR_CLEAR,
        ),
        (
            Vec2::new(-15.0, h + 4.0),
            Vec2::new(-15.0, top),
            2.5,
            FAR_CLEAR,
        ),
    ];
    for (i, (from, to, back, clear)) in rows.into_iter().enumerate() {
        let row = Row {
            from,
            to,
            back,
            clear,
        };
        build_row(
            &mut mesh,
            &row,
            &town,
            &mut Dice(hash(i as i32, 0x5c, 0xbe70)),
        );
    }
    // A steeple between the rows to the south, off to the east of the lane
    // so it stands apart from the moon, near enough that the night air
    // leaves it dark: only its spire shows, well over the roofs round it.
    let at = Vec2::new(gate + 5.5, h + 9.0);
    let side = 1.9;
    let tip = town.top(&footprint(at, Vec2::X, side, side), 0.16);
    let eaves = (tip - side * 4.5).max(1.0);
    build_tower_far(&mut mesh, at, side, eaves, tip, 0.15, true);
    // Beyond the wall, the country: a tower on the rise to the north-west
    // and a belt of big trees, their crowns over the wall.
    let at = Vec2::new(gate - 12.5, -8.5);
    let side = 3.4;
    let tip = country.top(&footprint(at, Vec2::X, side, side), 0.14);
    build_tower_far(&mut mesh, at, side, tip - side * 0.9, tip, -0.3, false);
    let mut dice = Dice(0x7ee5);
    let mut x = -14.0;
    while x < w + 15.0 {
        let width = dice.within((4.0, 6.0));
        if dice.chance(0.8) && (x - at.x).abs() > 3.0 {
            let centre = Vec2::new(x, -dice.within((5.0, 13.0)));
            let corners = footprint(centre, Vec2::X, width, width * 0.6);
            let top = country.top(&corners, dice.within((0.02, 0.08)));
            build_tree(&mut mesh, centre, width, top, dice.roll() * TAU);
        }
        x += width * dice.within((0.7, 1.1));
    }
    mesh
}

// ---------------------------------------------------------------------------
// The whole of it.

/// The square itself: its ground, its houses and the town's wall.
fn build_square(plan: &TownPlan) -> MeshData {
    let mut mesh = MeshData::default();
    build_ground(&mut mesh, plan);
    for h in houses(plan) {
        build_house(&mut mesh, &h);
    }
    build_rampart(&mut mesh, plan);
    mesh
}

/// The whole of the town that does not move, as one mesh: the square and
/// what is seen beyond it.
pub fn build(plan: &TownPlan) -> MeshData {
    let mut mesh = build_square(plan);
    let beyond = build_beyond(plan, &mesh);
    let base = mesh.vertices.len() as u32;
    mesh.vertices.extend_from_slice(&beyond.vertices);
    mesh.indices.extend(beyond.indices.iter().map(|i| base + i));
    mesh
}

/// The lit windows of the houses round the square. Always the same.
pub fn windows(plan: &TownPlan) -> Vec<Window> {
    let mut out = Vec::new();
    for h in houses(plan) {
        let f = h.run.frame();
        for w in h.windows.iter().filter(|w| w.lit) {
            let u = if w.upper { h.jetty } else { 0.0 };
            out.push(Window {
                pos: f.at(w.s, u + GLOW_PROUD, w.sill + w.size.y * 0.5),
                facing: h.run.out(),
                size: w.size,
            });
        }
    }
    out
}

/// How bright a lit window burns at `time`, around 1: a fire inside,
/// seen through the glass, stirring slowly.
pub fn window_flicker(window: &Window, time: f32) -> f32 {
    let h =
        (window.pos.x * 12.9898 + window.pos.z * 78.233 + window.pos.y * 3.7).sin() * 43_758.547;
    let p = (h - h.floor()) * TAU;
    1.0 + 0.06 * (time * 1.9 + p).sin()
        + 0.04 * (time * 4.7 + 1.7 * p).sin()
        + 0.025 * (time * 9.3 + 2.9 * p).sin()
}

/// Draws the glow of each lit window. `brightness` (0 to 1) scales it, for
/// fades.
pub fn draw_windows(
    scene: &mut Scene,
    models: &ModelSet,
    windows: &[Window],
    time: f32,
    brightness: f32,
) {
    let pane = models.id(Model::WindowPane);
    let brightness = brightness.clamp(0.0, 1.0);
    for w in windows {
        let yaw = w.facing.x.atan2(-w.facing.y);
        let at = standing(Vec2::new(w.pos.x, w.pos.z), yaw)
            * Mat4::from_translation(Vec3::Y * (w.pos.y - w.size.y * 0.5))
            * Mat4::from_scale(Vec3::new(w.size.x, w.size.y, 1.0));
        scene.draw_glow(
            pane,
            at,
            WINDOW_GLOW * WINDOW_STRENGTH * window_flicker(w, time) * brightness,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dungeon::town;

    fn triangles(mesh: &MeshData) -> impl Iterator<Item = [Vertex; 3]> + '_ {
        mesh.indices
            .chunks(3)
            .map(|t| [0, 1, 2].map(|i| mesh.vertices[t[i] as usize]))
    }

    /// Where a ray from `o` along `dir` first meets a triangle turned
    /// towards it, within `reach`: how far, and that triangle's normal.
    fn cast(mesh: &MeshData, o: Vec3, dir: Vec3, reach: f32) -> Option<(f32, Vec3)> {
        let mut best: Option<(f32, Vec3)> = None;
        for [a, b, c] in triangles(mesh) {
            let n = Vec3::from(a.normal);
            if n.dot(dir) >= 0.0 {
                continue;
            }
            let [pa, pb, pc] = [a, b, c].map(|v| Vec3::from(v.position));
            let (e1, e2) = (pb - pa, pc - pa);
            let p = dir.cross(e2);
            let det = e1.dot(p);
            if det.abs() < 1e-9 {
                continue;
            }
            let q = o - pa;
            let u = q.dot(p) / det;
            let w = dir.dot(q.cross(e1)) / det;
            if u < -1e-5 || w < -1e-5 || u + w > 1.0 + 1e-5 {
                continue;
            }
            let t = e2.dot(q.cross(e1)) / det;
            if t > 0.0 && t <= reach && best.is_none_or(|(bt, _)| t < bt) {
                best = Some((t, n));
            }
        }
        best
    }

    fn open(plan: &TownPlan, p: Vec3) -> bool {
        !built(plan, Vec2::new(p.x, p.z))
    }

    /// The distance from `p` on the ground to the nearest built-on tile.
    fn to_built(plan: &TownPlan, p: Vec2) -> f32 {
        let (tx, tz) = (p.x.floor() as i32, p.y.floor() as i32);
        let mut best = f32::MAX;
        for z in tz - 2..=tz + 2 {
            for x in tx - 2..=tx + 2 {
                if plan.front(x, z).is_some() {
                    let ex = (x as f32 - p.x).max(p.x - (x + 1) as f32).max(0.0);
                    let ez = (z as f32 - p.y).max(p.y - (z + 1) as f32).max(0.0);
                    best = best.min(ex.hypot(ez));
                }
            }
        }
        best
    }

    #[test]
    fn the_town_is_the_same_every_time() {
        let plan = town();
        assert_eq!(build(&plan), build(&plan));
        assert_eq!(windows(&plan), windows(&plan));
        assert_eq!(houses(&plan), houses(&plan));
    }

    #[test]
    fn every_open_tile_has_ground() {
        let plan = town();
        let mesh = build(&plan);
        let f = &plan.floor;
        for z in 0..f.height as i32 {
            for x in 0..f.width as i32 {
                if plan.front(x, z).is_some() {
                    continue;
                }
                for (a, b) in [(0.35, 0.35), (0.65, 0.35), (0.35, 0.65), (0.65, 0.65)] {
                    let o = Vec3::new(x as f32 + a, 1.1, z as f32 + b);
                    let (t, n) = cast(&mesh, o, Vec3::NEG_Y, 2.0)
                        .unwrap_or_else(|| panic!("no ground at {o}"));
                    assert!(
                        (1.1 - t).abs() <= GUTTER.1 + 1e-3,
                        "ground at {o} is at {}",
                        1.1 - t
                    );
                    assert!(n.y > 0.99, "ground at {o} faces {n}");
                }
            }
        }
    }

    #[test]
    fn every_front_is_closed_from_the_ground_to_the_eaves() {
        // Look at every front from a little way out on the open ground,
        // all along it and from the foot of it to the eaves (or near the
        // top of the town's wall): something faces back every time.
        let plan = town();
        let mesh = build(&plan);
        for run in runs(&plan) {
            let top = if run.front == Front::House {
                EAVES.0 - 0.05
            } else {
                RAMPART_HEIGHT - 0.2
            };
            let f = run.frame();
            let n = (run.len / 0.1).round() as usize;
            for i in 0..n {
                let s = (i as f32 + 0.5) * run.len / n as f32;
                let mut y = 0.03;
                while y < top {
                    let o = f.at(s, 0.5, y);
                    assert!(
                        cast(&mesh, o, -f.out, 1.1).is_some(),
                        "a hole in the {:?} front at {o}",
                        run.front
                    );
                    y += 0.1;
                }
            }
        }
    }

    #[test]
    fn faces_are_wound_to_match_their_normals_and_none_are_slivers() {
        let mesh = build(&town());
        for [a, b, c] in triangles(&mesh) {
            let [pa, pb, pc] = [a, b, c].map(|v| Vec3::from(v.position));
            let cross = (pb - pa).cross(pc - pa);
            assert!(cross.length() > 1e-6, "sliver at {pa} {pb} {pc}");
            for v in [a, b, c] {
                let stated = Vec3::from(v.normal);
                assert!((stated.length() - 1.0).abs() < 1e-4);
                assert!(
                    cross.normalize().dot(stated) > 0.99,
                    "face at {pa} wound against {stated}"
                );
            }
        }
    }

    #[test]
    fn fronts_face_out_into_the_open_ground() {
        // Every face that lies along a front faces out of the building
        // into the square, and so does the ground.
        let plan = town();
        let mesh = build(&plan);
        let runs = runs(&plan);
        let mut along_fronts = 0;
        for [a, b, c] in triangles(&mesh) {
            let n = Vec3::from(a.normal);
            let ps = [a, b, c].map(|v| Vec3::from(v.position));
            if ps.iter().all(|p| p.y.abs() < 1e-4) {
                assert!(n.y > 0.99, "ground at {} faces {n}", ps[0]);
                continue;
            }
            // Walls, not the ends of trims pressed against a neighbour.
            let area = (ps[1] - ps[0]).cross(ps[2] - ps[0]).length() * 0.5;
            if ![layer::HOUSE_STONE, layer::PLASTER, layer::RAMPART].contains(&a.layer)
                || area < 0.02
            {
                continue;
            }
            for run in &runs {
                let f = run.frame();
                let on = ps.iter().all(|&p| {
                    let s = f.s_of(p);
                    (p - f.origin).dot(f.out).abs() < 1e-3 && s > -1e-3 && s < run.len + 1e-3
                });
                if on {
                    along_fronts += 1;
                    assert!(
                        n.dot(f.out) > 0.99,
                        "face at {ps:?} on layer {} faces {n}, along {run:?}",
                        a.layer
                    );
                }
            }
        }
        assert!(along_fronts > 100);
    }

    #[test]
    fn nothing_stands_out_over_the_ground_below_head_height() {
        // Below 2 tiles only jetties, eaves, steps, sills and the towers'
        // batter reach out over the open ground, and none more than 0.32.
        let plan = town();
        let mesh = build(&plan);
        for v in &mesh.vertices {
            let p = Vec3::from(v.position);
            if p.y <= 1e-3 || p.y >= 2.0 || !open(&plan, p) {
                continue;
            }
            let d = to_built(&plan, Vec2::new(p.x, p.z));
            assert!(d <= 0.32, "{p} stands {d} out over the square");
        }
    }

    #[test]
    fn houses_are_tall_with_their_ridges_over_their_eaves() {
        let plan = town();
        let houses = houses(&plan);
        assert!(houses.len() >= 18, "{} houses", houses.len());
        for h in &houses {
            assert!(h.eaves >= EAVES.0 && h.eaves <= EAVES.1);
            assert!(h.ground >= 1.1 && h.ground <= h.eaves - 0.8);
            assert!(h.ridge >= h.eaves + 0.9, "{} over {}", h.ridge, h.eaves);
            assert!(h.ridge >= 3.2 && h.ridge <= 4.2, "ridge {}", h.ridge);
            assert!(h.jetty <= 0.22);
        }
        // Their eaves and ridges are ragged, not one line.
        let spread = |k: fn(&House) -> f32| {
            let v: Vec<f32> = houses.iter().map(k).collect();
            v.iter().copied().fold(f32::MIN, f32::max) - v.iter().copied().fold(f32::MAX, f32::min)
        };
        assert!(spread(|h| h.eaves) > 0.3);
        assert!(spread(|h| h.ridge) > 0.6);
        // Both kinds of roof, both coverings, and chimneys on some.
        assert!(houses.iter().any(|h| h.roof == Roof::Gable));
        assert!(houses.iter().any(|h| h.roof == Roof::Eaves));
        assert!(houses.iter().any(|h| h.thatch) && houses.iter().any(|h| !h.thatch));
        assert!(houses.iter().filter(|h| h.chimney.is_some()).count() >= 4);
        assert!(houses.iter().filter(|h| h.door.is_some()).count() >= houses.len() / 2);
        // And the roofs in the mesh stand where the houses say.
        let mesh = build_square(&plan);
        let roof_top = mesh
            .vertices
            .iter()
            .filter(|v| v.layer == layer::SHINGLES || v.layer == layer::THATCH)
            .map(|v| v.position[1])
            .fold(0.0, f32::max);
        assert!((3.2..=4.2 + 1e-3).contains(&roof_top), "{roof_top}");
    }

    #[test]
    fn the_wall_stands_over_every_house_and_the_gate_is_where_the_plan_says() {
        // Every house round the square, that is: the town beyond it stands
        // higher on purpose, to be seen over them.
        let plan = town();
        let mesh = build_square(&plan);
        let houses_top = mesh
            .vertices
            .iter()
            .filter(|v| {
                [
                    layer::HOUSE_STONE,
                    layer::PLASTER,
                    layer::SHINGLES,
                    layer::THATCH,
                ]
                .contains(&v.layer)
            })
            .map(|v| v.position[1])
            .fold(0.0, f32::max);
        assert!(houses_top < RAMPART_HEIGHT, "{houses_top}");
        let wall_top = mesh
            .vertices
            .iter()
            .filter(|v| v.layer == layer::RAMPART)
            .map(|v| v.position[1])
            .fold(0.0, f32::max);
        assert!(wall_top >= RAMPART_HEIGHT + MERLON.2 - 1e-3);
        // The gate's leaves fill the opening in the gate's own tile, a
        // great deal taller than a man.
        let (gx, gy) = (0..plan.floor.width as i32)
            .flat_map(|x| (0..plan.floor.height as i32).map(move |y| (x, y)))
            .find(|&(x, y)| plan.front(x, y) == Some(Front::Gate))
            .unwrap();
        let leaves: Vec<Vec3> = mesh
            .vertices
            .iter()
            .filter(|v| v.layer == layer::GATE)
            .map(|v| Vec3::from(v.position))
            .collect();
        assert!(!leaves.is_empty());
        let (lo, hi) = leaves.iter().fold(
            (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
            |(lo, hi), &p| (lo.min(p), hi.max(p)),
        );
        assert!(((lo.x + hi.x) * 0.5 - (gx as f32 + 0.5)).abs() < 1e-3);
        assert!(lo.z >= gy as f32 && hi.z <= gy as f32 + 1.0);
        assert!(hi.y > 2.5 && lo.y.abs() < 1e-3);
        // The portal stands before it.
        let (px, py) = plan.one(Mark::Portal);
        assert_eq!((px as i32, py as i32 - 1), (gx, gy + 1));
    }

    #[test]
    fn a_few_windows_are_lit_and_all_in_house_fronts() {
        let plan = town();
        let houses = houses(&plan);
        let lit = windows(&plan);
        let lit_houses = houses
            .iter()
            .filter(|h| h.windows.iter().any(|w| w.lit))
            .count();
        assert!(lit.len() >= 5, "{} lit", lit.len());
        assert!(
            lit_houses * 5 >= houses.len() && lit_houses * 2 <= houses.len(),
            "{lit_houses} of {} houses lit",
            houses.len()
        );
        for w in &lit {
            assert!((w.facing.length() - 1.0).abs() < 1e-5);
            assert!(w.facing.x == 0.0 || w.facing.y == 0.0);
            let flat = Vec2::new(w.pos.x, w.pos.z);
            let behind = flat - w.facing * 0.35;
            let before = flat + w.facing * 0.45;
            assert_eq!(
                plan.front(behind.x.floor() as i32, behind.y.floor() as i32),
                Some(Front::House),
                "window at {} is not in a house",
                w.pos
            );
            assert!(!built(&plan, before), "window at {} faces no square", w.pos);
            assert!(w.pos.y - w.size.y * 0.5 >= SILL_LEAST);
            assert!(w.size.x > 0.2 && w.size.y > 0.25);
        }
    }

    #[test]
    fn moss_grows_where_nobody_walks_and_the_trodden_ways_are_bare() {
        // Tally the cobbled ground, by area, by how overgrown it is and
        // where it lies: at the foot of a wall, round the well's ring, on a
        // way people tread, or out in the open away from all of them.
        let plan = town();
        let mesh = build(&plan);
        let ways = ways(&plan);
        let (wx, wz) = plan.one(Mark::Well);
        let well = Vec2::new(wx as f32 + 0.5, wz as f32 + 0.5);
        let tier_of = |l: u32| (0..3).find(|&t| layer::COBBLE_TIERS[t].contains(&l));
        // [foot of a wall, round the well, on a way, open] by tier.
        let mut area = [[0.0f32; 3]; 4];
        let mut total = [0.0f32; 3];
        for [a, b, c] in triangles(&mesh) {
            let Some(tier) = tier_of(a.layer) else {
                continue;
            };
            let ps = [a, b, c].map(|v| Vec3::from(v.position));
            let mid = (ps[0] + ps[1] + ps[2]) / 3.0;
            let p = Vec2::new(mid.x, mid.z);
            let size = (ps[1] - ps[0]).cross(ps[2] - ps[0]).length() * 0.5;
            total[tier] += size;
            let place = if off_way(&ways, p) < 0.4 {
                2
            } else if off_way(&ways, p) < 1.2 {
                continue;
            } else if to_built(&plan, p) < 0.5 {
                0
            } else if (1.0..1.5).contains(&p.distance(well)) {
                1
            } else if to_built(&plan, p) > 2.5 && p.distance(well) > 2.6 {
                3
            } else {
                continue;
            };
            area[place][tier] += size;
        }
        let share = |place: usize, tiers: &[usize]| {
            tiers.iter().map(|&t| area[place][t]).sum::<f32>() / area[place].iter().sum::<f32>()
        };
        assert!(share(0, &[1, 2]) > 0.85, "foot of the walls {:?}", area[0]);
        assert!(share(0, &[2]) > 0.6, "foot of the walls {:?}", area[0]);
        assert!(share(1, &[1, 2]) > 0.75, "round the well {:?}", area[1]);
        assert!(share(2, &[0]) == 1.0, "on the ways {:?}", area[2]);
        assert!(share(3, &[0]) > 0.95, "in the open {:?}", area[3]);
        // All three are laid, and most of the square is bare.
        assert!(total.iter().all(|&a| a > 5.0), "{total:?}");
        assert!(total[0] > total[1] + total[2], "{total:?}");
    }

    #[test]
    fn it_stays_cheap() {
        let tris = build(&town()).indices.len() / 3;
        assert!(tris < 25_000, "{tris} triangles");
    }

    #[test]
    fn the_town_beyond_is_off_the_plan_cheap_and_part_of_the_mesh() {
        let plan = town();
        let square = build_square(&plan);
        let beyond = build_beyond(&plan, &square);
        let (w, h) = (plan.floor.width as f32, plan.floor.height as f32);
        for v in &beyond.vertices {
            let p = Vec3::from(v.position);
            assert!(
                p.x < 0.0 || p.x > w || p.z < 0.0 || p.z > h,
                "{p} is over the plan"
            );
        }
        let tris = beyond.indices.len() / 3;
        assert!((800..=3_500).contains(&tris), "{tris} triangles beyond");
        for kind in [layer::CROWN, layer::SHINGLES, layer::THATCH] {
            assert!(beyond.vertices.iter().any(|v| v.layer == kind), "{kind}");
        }
        let all = build(&plan);
        assert_eq!(
            all.indices.len(),
            square.indices.len() + beyond.indices.len()
        );
    }

    /// The first triangle the ray from `o` along `dir` meets, from either
    /// side, as its index.
    fn first_hit(mesh: &MeshData, o: Vec3, dir: Vec3) -> Option<usize> {
        let mut best: Option<(f32, usize)> = None;
        for (i, t) in mesh.indices.chunks(3).enumerate() {
            let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(mesh.vertices[t[k] as usize].position));
            let (e1, e2) = (b - a, c - a);
            let p = dir.cross(e2);
            let det = e1.dot(p);
            if det.abs() < 1e-9 {
                continue;
            }
            let q = o - a;
            let u = q.dot(p) / det;
            let w = dir.dot(q.cross(e1)) / det;
            if u < 0.0 || w < 0.0 || u + w > 1.0 {
                continue;
            }
            let d = e2.dot(q.cross(e1)) / det;
            if d > 1e-4 && best.is_none_or(|(bd, _)| d < bd) {
                best = Some((d, i));
            }
        }
        best.map(|(_, i)| i)
    }

    #[test]
    fn the_town_beyond_shows_over_the_square_from_its_middle_and_edges() {
        // Looking out just over the square's own skyline, bearing by
        // bearing across a fan, the first thing met is often the town
        // beyond (or, north, the country over the wall), not the sky.
        let plan = town();
        let square = build_square(&plan);
        let mesh = build(&plan);
        let first_beyond = square.indices.len() / 3;
        let edges = skyline_edges(&square);
        let (middle, south) = lookouts(&plan);
        let (ax, az) = plan.one(Mark::Arrival);
        let arrival = Vec2::new(ax as f32 + 0.5, az as f32 + 0.5);
        let (west, east) = (Vec2::new(2.0, middle.y), Vec2::new(25.0, middle.y));
        let deg = |d: f32| d.to_radians();
        for (name, from, facing, least) in [
            ("south from the middle", middle, deg(180.0), 0.4),
            ("south from the arrival", arrival, deg(180.0), 0.6),
            ("east from the middle", middle, deg(90.0), 0.5),
            ("east from the west side", west, deg(90.0), 0.5),
            ("west from the middle", middle, deg(270.0), 0.5),
            ("west from the east side", east, deg(270.0), 0.5),
            ("north from the south side", south, deg(0.0), 0.4),
        ] {
            let horizon = Horizon::new(&edges, from);
            let eye = Vec3::new(from.x, crate::player::EYE_HEIGHT, from.y);
            let (mut seen, mut looks) = (0, 0);
            for k in -15..=15 {
                let b = facing + deg(2.0 * k as f32);
                let rise = horizon.over(b, 0.0) + 0.01;
                let dir = Vec3::new(b.sin(), rise, -b.cos()).normalize();
                looks += 1;
                if first_hit(&mesh, eye, dir).is_some_and(|i| i >= first_beyond) {
                    seen += 1;
                }
            }
            let share = seen as f32 / looks as f32;
            assert!(share >= least, "{name}: beyond seen on {share} of the fan");
        }
    }

    #[test]
    fn nothing_beyond_stands_before_the_moon() {
        let plan = town();
        let square = build_square(&plan);
        let beyond = build_beyond(&plan, &square);
        let moon = Moon::over(&plan, &square);
        let (ax, az) = plan.one(Mark::Arrival);
        assert!(
            moon.seen_from
                .contains(&Vec2::new(ax as f32 + 0.5, az as f32 + 0.5)),
            "the moon is seen from where the player arrives"
        );
        let dir = crate::world::TOWN_SKY.moon_dir.normalize();
        let side = dir.cross(Vec3::Y).normalize();
        let up = side.cross(dir);
        let off = (MOON_CLEAR * 0.75).tan();
        let stands = moon
            .seen_from
            .iter()
            .flat_map(|&v| crate::player::every_eyes().map(|high| (v, high)));
        for (v, high) in stands {
            let eye = Vec3::new(v.x, high, v.y);
            for k in 0..9 {
                let a = k as f32 * TAU / 8.0;
                let d = if k == 8 {
                    dir
                } else {
                    (dir + (side * a.cos() + up * a.sin()) * off).normalize()
                };
                assert!(
                    first_hit(&beyond, eye, d).is_none(),
                    "something beyond stands before the moon seen from {v}"
                );
            }
        }
    }

    #[test]
    fn textures_are_laid_at_a_steady_density() {
        // Pixels per tile across each face: about the dungeon's walls'
        // (256 a tile) on everything that repeats; the gate's leaves,
        // doors and windows are each one picture over the whole thing, and
        // so is a far tree's crown over each of its cards.
        let mesh = build(&town());
        let once = [layer::GATE, layer::WINDOW, layer::DOOR, layer::CROWN];
        for [a, b, c] in triangles(&mesh) {
            if once.contains(&a.layer) {
                continue;
            }
            let [pa, pb, pc] = [a, b, c].map(|v| Vec3::from(v.position));
            let area = (pb - pa).cross(pc - pa).length();
            if area < 1e-4 {
                continue;
            }
            let [ta, tb, tc] = [a, b, c].map(|v| Vec2::from(v.uv));
            let uv_area = (tb - ta).perp_dot(tc - ta).abs();
            let density = (uv_area / area).sqrt() * crate::textures::SIZE as f32;
            assert!(
                (150.0..=300.0).contains(&density),
                "{density} pixels a tile at {pa} on layer {}",
                a.layer
            );
        }
    }
}
