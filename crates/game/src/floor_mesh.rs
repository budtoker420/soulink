//! Builds one static mesh for a whole floor.
//!
//! World layout: tile `(x, y)` covers `x..x+1` along world X and `y..y+1`
//! along world Z, with +Y up. Every walkable tile gets a floor and a ceiling
//! quad; wall quads go only on faces between a walkable tile and a blocking one,
//! so solid rock and hidden secret doors cost nothing and look identical.
//!
//! A gate or a barred door still shut blocks, but is built as the open
//! doorway it will be, with no leaf in it: its leaf is a model that swings
//! ([`crate::doors`]).

use dungeon::Tile;
use engine::{
    MeshData,
    glam::{Vec2, Vec3},
};

use crate::{
    grid::TileGrid,
    rock::{self, Rock},
    strata::Finish,
    textures::layer,
};

/// Height of walls and ceilings.
pub const WALL_HEIGHT: f32 = 1.5;
/// Height of the lintel over a doorway.
pub const DOOR_HEIGHT: f32 = 1.1;

const WHITE: Vec3 = Vec3::ONE;
const DOOR_TINT: Vec3 = Vec3::new(1.0, 0.9, 0.8);
/// The timber of a door frame, a little darker than the leaf.
const FRAME_TINT: Vec3 = Vec3::new(0.85, 0.8, 0.74);
/// A door frame's posts: how far they reach across the opening from its
/// edge, and how far past the edge over the wall beside it.
const POST_IN: f32 = 0.09;
const POST_OUT: f32 = 0.05;
/// How far the frame stands proud of the wall, and how deep into the
/// passage it goes.
const FRAME_PROUD: f32 = 0.035;
const FRAME_DEEP: f32 = 0.16;
/// The lintel beam: how far below and above the top of the opening it
/// reaches, and how far past the posts either side.
const BEAM_BELOW: f32 = 0.1;
const BEAM_ABOVE: f32 = 0.05;
const BEAM_PAST: f32 = 0.08;
/// The beams across the ceiling: how wide and how deep, how many rows of
/// tiles apart, and how far into its row each runs.
const CEILING_BEAM: (f32, f32) = (0.12, 0.1);
const BEAM_EVERY: i32 = 2;
const BEAM_AT: f32 = 0.25;
/// The tell on a hidden door: its stones are a touch darker and colder than
/// the wall around them. Same texture and shape, so it takes a careful eye.
pub const SECRET_TELL: Vec3 = Vec3::new(0.80, 0.82, 0.88);

/// A side of a tile: neighbour offset, plus the face's bottom edge running
/// left to right as seen from inside the tile, relative to the tile's corner.
struct Side {
    dx: i32,
    dy: i32,
    left: Vec3,
    right: Vec3,
}

const SIDES: [Side; 4] = [
    // North wall (towards row y-1): faces south.
    Side {
        dx: 0,
        dy: -1,
        left: Vec3::new(0.0, 0.0, 0.0),
        right: Vec3::new(1.0, 0.0, 0.0),
    },
    // East wall: faces west.
    Side {
        dx: 1,
        dy: 0,
        left: Vec3::new(1.0, 0.0, 0.0),
        right: Vec3::new(1.0, 0.0, 1.0),
    },
    // South wall: faces north.
    Side {
        dx: 0,
        dy: 1,
        left: Vec3::new(1.0, 0.0, 1.0),
        right: Vec3::new(0.0, 0.0, 1.0),
    },
    // West wall: faces east.
    Side {
        dx: -1,
        dy: 0,
        left: Vec3::new(0.0, 0.0, 1.0),
        right: Vec3::new(0.0, 0.0, 0.0),
    },
];

/// How much darker a wall is where it meets the floor: grime and damp
/// gather low down, and the torches sit high.
const WALL_FOOT: f32 = 0.62;
/// A wall's shade from foot to top, at the heights its vertices are on:
/// dark at the foot, full through the middle, and falling into shadow under
/// the ceiling.
const WALL_ROWS: [(f32, f32); 5] = [
    (0.0, WALL_FOOT),
    (0.5, 0.84),
    (0.95, 1.0),
    (1.25, 1.0),
    (1.5, 0.6),
];
/// Across a wall, where its vertices are (as fractions), and how dark it
/// gets at an inside corner, falling over the last fifth before it.
const WALL_COLUMNS: [f32; 5] = [0.0, 0.2, 0.5, 0.8, 1.0];
const WALL_CORNER: f32 = 0.62;
/// How much darker a floor or ceiling corner gets for each wall that meets
/// it: dirt gathers along the walls and in the corners, shadow overhead.
const FLOOR_EDGE: f32 = 0.09;
const CEILING_EDGE: f32 = 0.13;
/// How dark the ceiling gets either side of a beam, and the floor under
/// one, and how far from the beam's edge the shadow reaches.
const BEAM_SHADOW_CEILING: f32 = 0.6;
const BEAM_SHADOW_FLOOR: f32 = 0.88;
const BEAM_SHADOW_REACH: f32 = 0.15;
/// Soot over a wall torch: it rises in a fan from just under the flame,
/// darkest at the top of the wall straight above it.
const SOOT_FROM: f32 = 0.95;
const SOOT_TOP: f32 = 0.5;
const SOOT_SIDE: f32 = 0.85;

fn tile_hash(x: i32, y: i32, salt: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x9e37_79b1) ^ (y as u32).wrapping_mul(0x85eb_ca77) ^ salt;
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2_ae3d);
    h ^ (h >> 16)
}

/// Small per-face brightness jitter so repeated textures look less uniform.
fn jitter(x: i32, y: i32, salt: u32) -> f32 {
    0.88 + 0.17 * ((tile_hash(x, y, salt) & 0xff) as f32 / 255.0)
}

/// One of `variants`, picked by tile and salt, so the repeat of one texture
/// breaks up. The variants fit together on every side.
fn pick(variants: &[u32], x: i32, y: i32, salt: u32) -> u32 {
    variants[(tile_hash(x, y, salt) >> 8) as usize % variants.len()]
}

/// Multiplies the tint of the last quad's vertices by `k`, one factor per
/// corner in the order they were pushed.
fn shade_last_quad(mesh: &mut MeshData, k: [f32; 4]) {
    let n = mesh.vertices.len();
    for (v, k) in mesh.vertices[n - 4..].iter_mut().zip(k) {
        v.tint = (Vec3::from(v.tint) * k).to_array();
    }
}

/// Adds a vertical quad on the edge `left`..`right` (as seen from the side it
/// faces), spanning heights `bottom`..`top`. Texture V is anchored to the floor
/// so stone courses line up across neighbouring faces.
fn push_wall(
    mesh: &mut MeshData,
    left: Vec3,
    right: Vec3,
    bottom: f32,
    top: f32,
    tint: Vec3,
    layer: u32,
) {
    push_wall_part(mesh, [left, right], [0.0, 1.0], bottom, top, tint, layer);
}

/// [`push_wall`] for part of a face: the edge `ends`, with texture U
/// running over `u` along it, so parts of one face line up.
fn push_wall_part(
    mesh: &mut MeshData,
    ends: [Vec3; 2],
    u: [f32; 2],
    bottom: f32,
    top: f32,
    tint: Vec3,
    layer: u32,
) {
    let [left, right] = ends;
    let along = right - left;
    let normal = Vec3::new(-along.z, 0.0, along.x).normalize();
    let corners = [
        left + Vec3::Y * bottom,
        right + Vec3::Y * bottom,
        right + Vec3::Y * top,
        left + Vec3::Y * top,
    ];
    let uvs = [
        Vec2::new(u[0], 1.0 - bottom),
        Vec2::new(u[1], 1.0 - bottom),
        Vec2::new(u[1], 1.0 - top),
        Vec2::new(u[0], 1.0 - top),
    ];
    mesh.push_quad(corners, uvs, normal, tint, layer);
}

/// The wall's shade at `height`: see [`WALL_ROWS`].
fn foot(height: f32) -> f32 {
    let i = WALL_ROWS
        .iter()
        .rposition(|&(h, _)| h <= height)
        .unwrap_or(0)
        .min(WALL_ROWS.len() - 2);
    let ((h0, k0), (h1, k1)) = (WALL_ROWS[i], WALL_ROWS[i + 1]);
    k0 + (k1 - k0) * ((height - h0) / (h1 - h0)).clamp(0.0, 1.0)
}

/// Adds the quads of a grid over the parallelogram `origin + u * du + v *
/// dv`, its lines at the fractions `us` and `vs` (both rising), with each
/// vertex's texture coordinates and shade from `uv` and `shade` at its
/// fractions. The corners go round as [`MeshData::push_quad`] wants them
/// when `du` then `dv` turn counter-clockwise seen from the front.
#[allow(clippy::too_many_arguments)]
fn push_grid(
    mesh: &mut MeshData,
    origin: Vec3,
    [du, dv]: [Vec3; 2],
    us: &[f32],
    vs: &[f32],
    uv: impl Fn(f32, f32) -> Vec2,
    normal: Vec3,
    tint: Vec3,
    layer: u32,
    shade: impl Fn(f32, f32) -> f32,
) {
    for v in vs.windows(2) {
        for u in us.windows(2) {
            let at = [(u[0], v[0]), (u[1], v[0]), (u[1], v[1]), (u[0], v[1])];
            mesh.push_quad(
                at.map(|(a, b)| origin + du * a + dv * b),
                at.map(|(a, b)| uv(a, b)),
                normal,
                tint,
                layer,
            );
            shade_last_quad(mesh, at.map(|(a, b)| shade(a, b)));
        }
    }
}

/// Adds a full-height wall face on `left`..`right` (as seen from the side
/// it faces), shaded by height ([`WALL_ROWS`]), darker towards an inside
/// corner at either end (`corners`), and if a torch hangs in its middle,
/// with a fan of soot above the flame, darkest straight above. A `rough`
/// one is cut finer, to be bent ([`crate::rock`]).
#[allow(clippy::too_many_arguments)]
fn push_shaded_wall(
    mesh: &mut MeshData,
    [left, right]: [Vec3; 2],
    tint: Vec3,
    layer: u32,
    corners: [bool; 2],
    sooted: bool,
    rough: bool,
) {
    let along = right - left;
    let normal = Vec3::new(-along.z, 0.0, along.x).normalize();
    let rows = WALL_ROWS.map(|(h, _)| h / WALL_HEIGHT);
    let (columns, heights): (&[f32], &[f32]) = if rough {
        (&rock::LINES, &rock::LINES)
    } else {
        (&WALL_COLUMNS, &rows)
    };
    let corner = |u: f32| {
        let fall = |d: f32| WALL_CORNER + (1.0 - WALL_CORNER) * (d / 0.2).min(1.0);
        let mut k = 1.0;
        if corners[0] {
            k *= fall(u);
        }
        if corners[1] {
            k *= fall(1.0 - u);
        }
        k
    };
    let soot = |u: f32, h: f32| {
        if !sooted || h <= SOOT_FROM {
            return 1.0;
        }
        let t = (h - SOOT_FROM) / (WALL_HEIGHT - SOOT_FROM);
        let fan = SOOT_SIDE + (SOOT_TOP - SOOT_SIDE) * (1.0 - (u - 0.5).abs() * 2.0);
        1.0 + (fan - 1.0) * t
    };
    push_grid(
        mesh,
        left,
        [along, Vec3::Y * WALL_HEIGHT],
        columns,
        heights,
        |u, v| Vec2::new(u, 1.0 - v * WALL_HEIGHT),
        normal,
        tint,
        layer,
        |u, v| {
            let h = v * WALL_HEIGHT;
            foot(h) * corner(u) * soot(u, h)
        },
    );
}

/// Adds a floor (`up`) or ceiling over tile `(x, z)` at `height`, shaded
/// towards its corners by `corners` (at (x0, z0), (x1, z0), (x0, z1), (x1,
/// z1)) and, if a beam crosses it at `beam` (its middle, as a fraction
/// down the tile), darker in a strip `beam_shadow` either side. A `rough`
/// one is cut finer, to be bent ([`crate::rock`]).
#[allow(clippy::too_many_arguments)]
fn push_shaded_flat(
    mesh: &mut MeshData,
    (x, z, height): (f32, f32, f32),
    up: bool,
    tint: Vec3,
    layer: u32,
    corners: [f32; 4],
    beam: Option<f32>,
    beam_shadow: f32,
    rough: bool,
) {
    // Lines down the tile, as fractions of z from its near edge.
    let xs: &[f32] = if rough { &rock::LINES } else { &[0.0, 1.0] };
    let mut zs = xs.to_vec();
    if let Some(b) = beam {
        let half = CEILING_BEAM.0 * 0.5;
        zs = vec![
            0.0,
            (b - half - BEAM_SHADOW_REACH).max(0.0),
            b - half,
            b + half,
            (b + half + BEAM_SHADOW_REACH).min(1.0),
            1.0,
        ];
    }
    let beam_k = |dz: f32| match beam {
        Some(b) => {
            let d = ((dz - b).abs() - CEILING_BEAM.0 * 0.5).max(0.0);
            beam_shadow + (1.0 - beam_shadow) * (d / BEAM_SHADOW_REACH).min(1.0)
        }
        None => 1.0,
    };
    let shade = |u: f32, dz: f32| {
        let [c00, c10, c01, c11] = corners;
        let near = c00 + (c10 - c00) * u;
        let far = c01 + (c11 - c01) * u;
        (near + (far - near) * dz) * beam_k(dz)
    };
    if up {
        // From the far edge back, so the quads face up.
        let vs: Vec<f32> = zs.iter().rev().map(|z| 1.0 - z).collect();
        push_grid(
            mesh,
            Vec3::new(x, height, z + 1.0),
            [Vec3::X, Vec3::NEG_Z],
            xs,
            &vs,
            |u, v| Vec2::new(u, 1.0 - v),
            Vec3::Y,
            tint,
            layer,
            |u, v| shade(u, 1.0 - v),
        );
    } else {
        push_grid(
            mesh,
            Vec3::new(x, height, z),
            [Vec3::X, Vec3::Z],
            xs,
            &zs,
            |u, v| Vec2::new(u, v),
            Vec3::NEG_Y,
            tint,
            layer,
            shade,
        );
    }
}

/// Adds a box: every point `origin + s * a + t * b + u * c` for `s`, `t`
/// and `u` in 0..1, with all six faces turned outwards. The texture runs
/// at one repeat per unit, its V (down the picture) along each face's
/// longer edge, so a timber's grain runs along its length.
fn push_box(mesh: &mut MeshData, origin: Vec3, edges: [Vec3; 3], tint: Vec3, layer: u32) {
    let centre = origin + (edges[0] + edges[1] + edges[2]) * 0.5;
    for k in 0..3 {
        let (mut e1, mut e2) = (edges[(k + 1) % 3], edges[(k + 2) % 3]);
        for far in [false, true] {
            let p = if far { origin + edges[k] } else { origin };
            let face_mid = p + (e1 + e2) * 0.5;
            let normal = (face_mid - centre).normalize();
            if e1.cross(e2).dot(normal) < 0.0 {
                std::mem::swap(&mut e1, &mut e2);
            }
            let (l1, l2) = (e1.length(), e2.length());
            let uv = |a: f32, b: f32| {
                if l1 <= l2 {
                    Vec2::new(a * l1, b * l2)
                } else {
                    Vec2::new(b * l2, a * l1)
                }
            };
            mesh.push_quad(
                [p, p + e1, p + e1 + e2, p + e2],
                [uv(0.0, 0.0), uv(1.0, 0.0), uv(1.0, 1.0), uv(0.0, 1.0)],
                normal,
                tint,
                layer,
            );
        }
    }
}

/// Adds a heavy timber frame round the mouth of a doorway on the edge
/// `left`..`right` (as seen from inside the door's tile): a post at each
/// end that has a wall beside it (`posts`), and a lintel beam across the
/// top, standing a little proud of the wall outside.
fn push_door_frame(mesh: &mut MeshData, left: Vec3, right: Vec3, posts: [bool; 2]) {
    let along = (right - left).normalize();
    let inward = Vec3::new(-along.z, 0.0, along.x);
    let depth = inward * (FRAME_PROUD + FRAME_DEEP);
    let out = -inward * FRAME_PROUD;
    let post_top = Vec3::Y * (DOOR_HEIGHT - BEAM_BELOW);
    let width = along * (POST_IN + POST_OUT);
    if posts[0] {
        push_box(
            mesh,
            left - along * POST_OUT + out,
            [width, depth, post_top],
            FRAME_TINT,
            layer::BEAM,
        );
    }
    if posts[1] {
        push_box(
            mesh,
            right - along * POST_IN + out,
            [width, depth, post_top],
            FRAME_TINT,
            layer::BEAM,
        );
    }
    let span = right - left + along * 2.0 * (POST_OUT + BEAM_PAST);
    push_box(
        mesh,
        left - along * (POST_OUT + BEAM_PAST) + out + post_top,
        [span, depth, Vec3::Y * (BEAM_BELOW + BEAM_ABOVE)],
        FRAME_TINT,
        layer::BEAM,
    );
}

/// Adds the leaf of an open door, swung back flat against the passage side
/// `left`..`right` (as seen from inside the door's tile), hinged behind the
/// frame at the end `hinge_left` names.
fn push_door_leaf(mesh: &mut MeshData, left: Vec3, right: Vec3, hinge_left: bool) {
    const THICK: f32 = 0.05;
    const LENGTH: f32 = 0.75;
    let along = right - left;
    let inward = Vec3::new(-along.z, 0.0, along.x).normalize();
    let start = if hinge_left {
        FRAME_DEEP + 0.01
    } else {
        1.0 - FRAME_DEEP - 0.01 - LENGTH
    };
    let a = left + along * start + Vec3::Y * 0.01;
    let b = left + along * (start + LENGTH) + Vec3::Y * 0.01;
    let height = DOOR_HEIGHT - BEAM_BELOW - 0.05;
    push_box(
        mesh,
        a + inward * 0.005,
        [b - a, inward * THICK, Vec3::Y * height],
        FRAME_TINT,
        layer::BEAM,
    );
    // Planks and iron bands on the face that shows.
    let face = inward * (THICK + 0.01);
    push_wall(
        mesh,
        a + face,
        b + face,
        0.01,
        0.01 + height,
        DOOR_TINT,
        layer::DOOR,
    );
}

/// The stairs down: a well sunk into the tile inside a kerb at floor level,
/// with steps going down towards its far (+z) side.
const STAIR_KERB: f32 = 12.0 / 128.0;
const STAIR_STEPS: usize = 5;
const STAIR_DROP: f32 = 0.12;
/// The well's shade: its walls fall from `STAIR_TOP` at the kerb to
/// `STAIR_BOTTOM` at the bottom, and each step is darker than the last.
const STAIR_TOP: f32 = 0.75;
const STAIR_BOTTOM: f32 = 0.18;

/// Adds an upward-facing rectangle `x0..x1` by `z0..z1` at `height`, its
/// texture laid as on a whole floor tile whose near corner is `tile`, so
/// pieces of one tile line up.
#[allow(clippy::too_many_arguments)]
fn push_up_rect(
    mesh: &mut MeshData,
    tile: (f32, f32),
    (x0, x1): (f32, f32),
    (z0, z1): (f32, f32),
    height: f32,
    tint: Vec3,
    layer: u32,
) {
    let uv = |x: f32, z: f32| Vec2::new(x - tile.0, z - tile.1);
    mesh.push_quad(
        [
            Vec3::new(x0, height, z1),
            Vec3::new(x1, height, z1),
            Vec3::new(x1, height, z0),
            Vec3::new(x0, height, z0),
        ],
        [uv(x0, z1), uv(x1, z1), uv(x1, z0), uv(x0, z0)],
        Vec3::Y,
        tint,
        layer,
    );
}

/// Adds the stairs down on tile `(x, z)`: a kerb of pale stone at floor
/// level (the stairs layer's own kerb), and inside it a well with real
/// steps of floor stone going down, their risers and the well's walls in
/// the wall's stone, darker the deeper they go.
fn push_stair_well(mesh: &mut MeshData, (x, z): (f32, f32), floor: u32, wall: u32) {
    let k = STAIR_KERB;
    let (a, b) = (k, 1.0 - k);
    let tile = (x, z);
    // The kerb, four strips round the well.
    for (xs, zs) in [
        ((0.0, 1.0), (0.0, a)),
        ((0.0, 1.0), (b, 1.0)),
        ((0.0, a), (a, b)),
        ((b, 1.0), (a, b)),
    ] {
        push_up_rect(
            mesh,
            tile,
            (x + xs.0, x + xs.1),
            (z + zs.0, z + zs.1),
            0.0,
            WHITE,
            layer::STAIRS,
        );
    }
    let deep = STAIR_STEPS as f32 * STAIR_DROP;
    let wall_shade = |h: f32| STAIR_TOP + (STAIR_BOTTOM - STAIR_TOP) * (-h / deep);
    let run = (b - a) / STAIR_STEPS as f32;
    for j in 0..STAIR_STEPS {
        let (top, bottom) = (-(j as f32) * STAIR_DROP, -((j + 1) as f32) * STAIR_DROP);
        let z0 = z + a + j as f32 * run;
        let t = j as f32 / (STAIR_STEPS - 1) as f32;
        // The tread.
        push_up_rect(
            mesh,
            tile,
            (x + a, x + b),
            (z0, z0 + run),
            bottom,
            Vec3::splat(0.85 + (0.3 - 0.85) * t),
            floor,
        );
        // The riser down to it from the step above, facing down the stairs.
        push_wall(
            mesh,
            Vec3::new(x + a, 0.0, z0),
            Vec3::new(x + b, 0.0, z0),
            bottom,
            top,
            Vec3::ONE,
            wall,
        );
        shade_last_quad(mesh, [bottom, bottom, top, top].map(wall_shade));
    }
    // The well's walls: the far end, and the two sides, going down past the
    // lowest step.
    for (l, r) in [((b, b), (a, b)), ((a, b), (a, a)), ((b, a), (b, b))] {
        push_wall(
            mesh,
            Vec3::new(x + l.0, 0.0, z + l.1),
            Vec3::new(x + r.0, 0.0, z + r.1),
            -deep,
            0.0,
            Vec3::ONE,
            wall,
        );
        shade_last_quad(mesh, [-deep, -deep, 0.0, 0.0].map(wall_shade));
    }
}

/// Builds the static mesh for every tile of `grid`.
#[cfg(test)]
pub fn build(grid: &impl TileGrid) -> MeshData {
    build_with_soot(grid, &[])
}

/// [`build_finished`] all in the stone of the first floor's passages.
#[cfg(test)]
pub fn build_with_soot(grid: &impl TileGrid, torches: &[((u32, u32), (i32, i32))]) -> MeshData {
    build_finished(grid, torches, &[], |_, _| crate::strata::finish(1, None))
}

/// Builds the static mesh for every tile of `grid`, with soot over a torch
/// on each wall face in `torches`: the open tile in front of it and the
/// step from that tile to the wall. `flat` is where else something is set in
/// a wall that needs it flat: the foot of the wall under each. `finish` says
/// what each open tile is made of: its floor and ceiling and the walls that
/// face it.
pub fn build_finished(
    grid: &impl TileGrid,
    torches: &[((u32, u32), (i32, i32))],
    flat: &[Vec2],
    finish: impl Fn(i32, i32) -> Finish,
) -> MeshData {
    let mut mesh = MeshData::default();
    let rock = Rock::new(grid, torches, &finish).flat_at(flat);
    let doorway = |x: i32, y: i32| {
        let tile = grid.tile(x, y);
        tile == Tile::Door || tile.is_shut_door()
    };
    // Whether a tile is stone: a door that is shut is a way through.
    let solid = |x: i32, y: i32| grid.blocks(x, y) && !doorway(x, y);
    let (w, h) = grid.size();
    for ty in 0..h as i32 {
        for tx in 0..w as i32 {
            let tile = grid.tile(tx, ty);
            if solid(tx, ty) {
                continue;
            }
            let corner = Vec3::new(tx as f32, 0.0, ty as f32);
            let (fx, fz) = (tx as f32, ty as f32);
            let made = finish(tx, ty);
            let shade = made.tint * jitter(tx, ty, 1);
            let is_door = doorway(tx, ty);

            // Floor and ceiling, each darker towards its corners by the walls
            // that meet there, and either side of a beam overhead.
            let walls_at = |cx: i32, cz: i32| {
                [(cx - 1, cz - 1), (cx, cz - 1), (cx - 1, cz), (cx, cz)]
                    .iter()
                    .filter(|&&(x, z)| solid(x, z))
                    .count() as f32
            };
            let corners = |k: f32| {
                [(tx, ty), (tx + 1, ty), (tx, ty + 1), (tx + 1, ty + 1)]
                    .map(|(cx, cz)| 1.0 - k * walls_at(cx, cz))
            };
            let beam =
                (made.beams && !is_door && ty.rem_euclid(BEAM_EVERY) == 0).then_some(BEAM_AT);
            if tile == Tile::StairsDown {
                push_stair_well(
                    &mut mesh,
                    (fx, fz),
                    pick(&made.floors, tx, ty, 3),
                    pick(&made.walls, tx, ty, 4),
                );
            } else {
                push_shaded_flat(
                    &mut mesh,
                    (fx, fz, 0.0),
                    true,
                    shade * made.floor_tint,
                    pick(&made.floors, tx, ty, 3),
                    corners(FLOOR_EDGE),
                    beam,
                    BEAM_SHADOW_FLOOR,
                    false,
                );
            }
            // The floor stays flat; what is built from here on may bend.
            let first = mesh.vertices.len();
            let rough = made.rough && !is_door;
            // A doorway is a low stone passage through the wall.
            push_shaded_flat(
                &mut mesh,
                (fx, fz, if is_door { DOOR_HEIGHT } else { WALL_HEIGHT }),
                false,
                made.tint * jitter(tx, ty, 2),
                made.ceiling,
                corners(CEILING_EDGE),
                beam,
                BEAM_SHADOW_CEILING,
                rough,
            );
            // Heavy timber beams run across the ceiling every other row,
            // clear of the doorways' lower ceilings.
            if beam.is_some() {
                push_box(
                    &mut mesh,
                    Vec3::new(
                        fx,
                        WALL_HEIGHT - CEILING_BEAM.1,
                        fz + BEAM_AT - CEILING_BEAM.0 * 0.5,
                    ),
                    [Vec3::X, Vec3::Z * CEILING_BEAM.0, Vec3::Y * CEILING_BEAM.1],
                    FRAME_TINT,
                    layer::BEAM,
                );
            }
            // An open door's leaf lies back against one side of the passage,
            // hinged behind the frame of one of its mouths. (Not one that
            // is hung as a model.)
            let leaf = (is_door && !grid.hung(tx, ty)).then(|| tile_hash(tx, ty, 20));
            let mut leaf_done = false;

            for (i, side) in SIDES.iter().enumerate() {
                let (nx, ny) = (tx + side.dx, ty + side.dy);
                let left = corner + side.left;
                let right = corner + side.right;
                if solid(nx, ny) {
                    if is_door {
                        // The passage's stone sides.
                        let tint = made.tint * jitter(tx, ty, 10 + i as u32);
                        let wall = pick(&made.walls, tx, ty, 10 + i as u32);
                        push_wall(&mut mesh, left, right, 0.0, DOOR_HEIGHT, tint, wall);
                        shade_last_quad(
                            &mut mesh,
                            [WALL_FOOT, WALL_FOOT, foot(DOOR_HEIGHT), foot(DOOR_HEIGHT)],
                        );
                        // The leaf, on the first side its hash allows, hinged
                        // at a mouth that has a frame.
                        if let Some(h) = leaf
                            && !leaf_done
                            && (h & 1 == 0 || i >= 2)
                        {
                            let mouth = |k: usize| {
                                let s = &SIDES[k];
                                let (mx, my) = (tx + s.dx, ty + s.dy);
                                !solid(mx, my) && !doorway(mx, my)
                            };
                            let (at_left, at_right) = (mouth((i + 3) % 4), mouth((i + 1) % 4));
                            if at_left || at_right {
                                let hinge_left = if at_left && at_right {
                                    h & 2 == 0
                                } else {
                                    at_left
                                };
                                push_door_leaf(&mut mesh, left, right, hinge_left);
                                leaf_done = true;
                            }
                        }
                    } else {
                        let mut tint = made.tint * jitter(tx, ty, 10 + i as u32);
                        if grid.tile(nx, ny) == Tile::SecretDoor {
                            tint *= SECRET_TELL;
                        }
                        let wall = pick(&made.walls, tx, ty, 10 + i as u32);
                        let sooted = torches.iter().any(|&((x, y), step)| {
                            (x as i32, y as i32) == (tx, ty) && step == (side.dx, side.dy)
                        });
                        let corners = [(i + 3) % 4, (i + 1) % 4]
                            .map(|k| solid(tx + SIDES[k].dx, ty + SIDES[k].dy));
                        push_shaded_wall(
                            &mut mesh,
                            [left, right],
                            tint,
                            wall,
                            corners,
                            sooted,
                            rough,
                        );
                    }
                } else if is_door && !doorway(nx, ny) {
                    // The stone over the opening, facing out of the doorway
                    // towards the neighbouring tile, in line with the wall
                    // either side; and the timber frame round the mouth.
                    let beside = finish(nx, ny);
                    let tint = beside.tint * jitter(tx, ty, 30 + i as u32);
                    let wall = pick(&beside.walls, tx, ty, 30 + i as u32);
                    push_wall(&mut mesh, right, left, DOOR_HEIGHT, WALL_HEIGHT, tint, wall);
                    shade_last_quad(
                        &mut mesh,
                        [
                            foot(DOOR_HEIGHT),
                            foot(DOOR_HEIGHT),
                            foot(WALL_HEIGHT),
                            foot(WALL_HEIGHT),
                        ],
                    );
                    let posts = [
                        solid(tx + SIDES[(i + 3) % 4].dx, ty + SIDES[(i + 3) % 4].dy),
                        solid(tx + SIDES[(i + 1) % 4].dx, ty + SIDES[(i + 1) % 4].dy),
                    ];
                    push_door_frame(&mut mesh, left, right, posts);
                }
            }
            if rough {
                rock::hang_roots(&mut mesh, (fx, fz), tile_hash(tx, ty, 40));
                rock.bend_mesh(&mut mesh, first);
            }
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::AsciiGrid;

    fn quads_with_layer(mesh: &MeshData, layer: u32) -> usize {
        mesh.vertices
            .chunks(4)
            .filter(|q| q[0].layer == layer)
            .count()
    }

    /// How many whole faces of `area` the quads in `layers` add up to:
    /// walls and floors are cut into several quads for their shading.
    fn faces(mesh: &MeshData, layers: &[u32], area: f32) -> usize {
        let total: f32 = mesh
            .vertices
            .chunks(4)
            .filter(|q| layers.contains(&q[0].layer))
            .map(|q| {
                let [a, b, d] = [q[0], q[1], q[3]].map(|v| Vec3::from(v.position));
                (b - a).cross(d - a).length()
            })
            .sum();
        (total / area).round() as usize
    }

    #[test]
    fn single_open_tile_is_a_closed_box() {
        let mesh = build(&AsciiGrid::new(&["###", "#.#", "###"]));
        assert_eq!(faces(&mesh, &layer::WALLS, WALL_HEIGHT), 4);
        assert_eq!(faces(&mesh, &layer::FLOORS, 1.0), 1);
        assert_eq!(faces(&mesh, &[layer::CEILING], 1.0), 1);
        let all: Vec<u32> = (0..layer::COUNT).collect();
        assert_eq!(faces(&mesh, &all, 1.0), 4 * 3 / 2 + 2);
    }

    #[test]
    fn no_faces_between_open_tiles_or_inside_rock() {
        // Two open tiles side by side: 2 floors, 2 ceilings, 6 walls.
        let mesh = build(&AsciiGrid::new(&["####", "#..#", "####"]));
        assert_eq!(faces(&mesh, &layer::WALLS, WALL_HEIGHT), 6);
        let all: Vec<u32> = (0..layer::COUNT).collect();
        assert_eq!(faces(&mesh, &all, 0.5), (6 * 3 + 4 * 2) / 1);
    }

    #[test]
    fn open_tiles_on_the_grid_edge_are_still_walled_in() {
        let mesh = build(&AsciiGrid::new(&["."]));
        assert_eq!(faces(&mesh, &layer::WALLS, WALL_HEIGHT), 4);
    }

    #[test]
    fn secret_door_is_a_wall_with_only_a_faint_tell() {
        let plain = build(&AsciiGrid::new(&["#####", "#.#.#", "#####"]));
        let secret = build(&AsciiGrid::new(&["#####", "#.S.#", "#####"]));
        // Same quads in the same places with the same texture; the only
        // difference is the tint of the two faces that are the hidden door.
        assert_eq!(plain.vertices.len(), secret.vertices.len());
        let mut tinted_faces = 0;
        for (p, s) in plain.vertices.chunks(4).zip(secret.vertices.chunks(4)) {
            for (a, b) in p.iter().zip(s) {
                assert_eq!(a.position, b.position);
                assert_eq!(a.normal, b.normal);
                assert_eq!(a.uv, b.uv);
                assert_eq!(a.layer, b.layer);
            }
            if p[0].tint != s[0].tint {
                tinted_faces += 1;
                assert!(layer::WALLS.contains(&s[0].layer));
                let expect = Vec3::from(p[0].tint) * SECRET_TELL;
                assert!((Vec3::from(s[0].tint) - expect).length() < 1e-6);
            }
        }
        // Each face is cut into a grid of quads for its shading.
        let per_face = (WALL_COLUMNS.len() - 1) * (WALL_ROWS.len() - 1);
        assert_eq!(tinted_faces, 2 * per_face);
    }

    #[test]
    fn walls_face_into_the_open_tile() {
        let mesh = build(&AsciiGrid::new(&["###", "#.#", "###"]));
        let centre = Vec3::new(1.5, 0.75, 1.5);
        for q in mesh.vertices.chunks(4) {
            let n = Vec3::from(q[0].normal);
            let p = Vec3::from(q[0].position);
            assert!(
                n.dot(centre - p) > 0.0,
                "face at {p} with normal {n} faces away"
            );
            // Winding agrees with the stated normal (front faces are CCW).
            let [a, b, c] = [q[0], q[1], q[2]].map(|v| Vec3::from(v.position));
            assert!((b - a).cross(c - a).normalize().dot(n) > 0.99);
        }
    }

    #[test]
    fn variants_break_up_a_long_wall_and_floor() {
        let mesh = build(&AsciiGrid::new(&[
            "##############",
            "#............#",
            "#............#",
            "##############",
        ]));
        for set in [layer::WALLS, layer::FLOORS] {
            for l in set {
                assert!(quads_with_layer(&mesh, l) > 0, "variant {l} never used");
            }
        }
    }

    #[test]
    fn walls_floors_and_ceilings_darken_into_their_corners() {
        // A room five by five: rows 2 and 4 have beams overhead.
        let mesh = build(&AsciiGrid::new(&[
            "#######", "#.....#", "#.....#", "#.....#", "#.....#", "#.....#", "#######",
        ]));
        let luma = |v: &engine::Vertex| Vec3::from(v.tint).element_sum() / 3.0;
        let walls: Vec<&engine::Vertex> = mesh
            .vertices
            .iter()
            .filter(|v| layer::WALLS.contains(&v.layer))
            .collect();
        // Down a wall: dark at the foot, full in the middle, darker again
        // under the ceiling; and darker into an inside corner.
        let at = |x: f32, z: f32, h: f32| {
            walls
                .iter()
                .find(|v| {
                    (Vec3::from(v.position) - Vec3::new(x, h, z)).length() < 1e-4
                        && v.normal == [0.0, 0.0, 1.0]
                })
                .map(|v| luma(v) / jitter(3, 1, 10))
                .unwrap()
        };
        assert!(at(3.5, 1.0, 0.0) < at(3.5, 1.0, 1.25) - 0.3);
        assert!(at(3.5, 1.0, 1.5) < at(3.5, 1.0, 1.25) - 0.3);
        assert!(at(1.0, 1.0, 1.25) < at(1.2, 1.0, 1.25) - 0.3);
        // Floors and ceilings: a tile in the middle of the room, with no
        // beam over it, is evenly lit; one by a wall is not; and under a
        // beam a strip goes darker.
        for (flats, k) in [
            (layer::FLOORS.to_vec(), BEAM_SHADOW_FLOOR),
            (vec![layer::CEILING], BEAM_SHADOW_CEILING),
        ] {
            let tile = |tx: f32, tz: f32| -> Vec<f32> {
                mesh.vertices
                    .chunks(4)
                    .filter(|q| flats.contains(&q[0].layer))
                    .filter(|q| {
                        let [x, _, z] = (Vec3::from(q[0].position) + Vec3::from(q[2].position))
                            .to_array()
                            .map(|c| c * 0.5);
                        (tx..tx + 1.0).contains(&x) && (tz..tz + 1.0).contains(&z)
                    })
                    .flatten()
                    .map(luma)
                    .collect()
            };
            let spread = |l: &[f32]| {
                l.iter().copied().fold(0.0, f32::max) - l.iter().copied().fold(f32::MAX, f32::min)
            };
            assert!(spread(&tile(3.0, 3.0)) < 1e-5);
            assert!(spread(&tile(1.0, 3.0)) > 0.05);
            let beamed = tile(3.0, 2.0);
            let (lo, hi) = (
                beamed.iter().copied().fold(f32::MAX, f32::min),
                beamed.iter().copied().fold(0.0, f32::max),
            );
            assert!((lo / hi - k).abs() < 0.02, "{lo} / {hi} vs {k}");
        }
    }

    #[test]
    fn beams_cross_the_ceiling_every_other_row_but_not_in_doorways() {
        let mesh = build(&AsciiGrid::new(&[
            "#####", "#...#", "#...#", "##+##", "#...#", "#####",
        ]));
        let beams: Vec<&[engine::Vertex]> = mesh
            .vertices
            .chunks(4)
            .filter(|q| q[0].layer == layer::BEAM)
            .collect();
        // Rows 2 and 4 have three open tiles each; row 3 is the doorway,
        // whose frames are beams too, but under its own lintel.
        let overhead = beams
            .iter()
            .filter(|q| q.iter().all(|v| v.position[1] >= WALL_HEIGHT - 0.1 - 1e-5))
            .count();
        assert_eq!(overhead, 6 * 6);
        for q in &beams {
            let n = Vec3::from(q[0].normal);
            let [a, b, c] = [q[0], q[1], q[2]].map(|v| Vec3::from(v.position));
            assert!((b - a).cross(c - a).normalize().dot(n) > 0.99);
        }
    }

    #[test]
    fn the_head_clears_every_lintel_and_beam_the_player_walks_under() {
        use crate::player::{EYE_HEIGHT, RADIUS};
        // Two rooms with beams overhead, joined by a doorway.
        let grid = AsciiGrid::new(&["#####", "#...#", "#...#", "##+##", "#...#", "#####"]);
        let mesh = build(&grid);
        // Everywhere the player can stand, on a fine grid.
        let mut stands = Vec::new();
        for i in 0..5 * 25 {
            for j in 0..6 * 25 {
                let p = Vec2::new(i as f32, j as f32) / 25.0;
                if !crate::collision::overlaps_wall(&grid, p, RADIUS) {
                    stands.push(p);
                }
            }
        }
        assert!(stands.len() > 1000);
        // Anything over or near the eyes (further out than the camera's
        // near plane reaches however it turns) leaves room for the crown
        // of the head; only the floor is lower.
        let near = engine::Camera::default().near;
        let reach = 3.0 * near;
        let headroom = 0.15;
        assert!(headroom > near + 0.05);
        let mut under = 0;
        for q in mesh.vertices.chunks(4) {
            let ys = q.iter().map(|v| v.position[1]);
            let (low, high) = ys.fold((f32::MAX, f32::MIN), |(l, h), y| (l.min(y), h.max(y)));
            if high <= 0.0 {
                continue;
            }
            let (lo, hi) = q.iter().fold(
                (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)),
                |(lo, hi), v| {
                    let p = Vec2::new(v.position[0], v.position[2]);
                    (lo.min(p), hi.max(p))
                },
            );
            if stands.iter().any(|&p| p.distance(p.clamp(lo, hi)) < reach) {
                assert!(
                    low >= EYE_HEIGHT + headroom,
                    "{lo} to {hi} comes down to {low}"
                );
                under += 1;
            }
        }
        // The lintels and the beams of both rooms were among them.
        assert!(under > 2 * 6 + 2 * 3 * 6, "{under}");
    }

    #[test]
    fn soot_rises_over_a_torch_darkest_straight_above() {
        let grid = AsciiGrid::new(&["###", "#.#", "###"]);
        let plain = build(&grid);
        // A torch over tile (1, 1) on its north wall.
        let sooted = build_with_soot(&grid, &[((1, 1), (0, -1))]);
        assert_eq!(sooted.quad_count(), plain.quad_count());
        let luma = |v: &engine::Vertex| Vec3::from(v.tint).element_sum();
        let north: Vec<&engine::Vertex> = sooted
            .vertices
            .iter()
            .filter(|v| v.normal == [0.0, 0.0, 1.0] && layer::WALLS.contains(&v.layer))
            .collect();
        let top = |x: f32| {
            north
                .iter()
                .filter(|v| (v.position[0] - x).abs() < 1e-4 && v.position[1] == WALL_HEIGHT)
                .map(|v| luma(v))
                .fold(f32::MAX, f32::min)
        };
        assert!(top(1.5) < top(1.0) && top(1.5) < top(2.0));
        let other = plain
            .vertices
            .iter()
            .find(|v| v.position[1] == WALL_HEIGHT && layer::WALLS.contains(&v.layer))
            .unwrap();
        assert!(top(1.0) < luma(other) + 1e-6);
    }

    #[test]
    fn door_and_stairs_are_marked() {
        let mesh = build(&AsciiGrid::new(&["#######", "#..+.>#", "#######"]));
        // The door's leaf shows its planks once; two frames of two posts
        // and a lintel are three boxes each.
        assert_eq!(quads_with_layer(&mesh, layer::DOOR), 1);
        assert_eq!(quads_with_layer(&mesh, layer::BEAM), 2 * 3 * 6 + 6);
        assert_eq!(quads_with_layer(&mesh, layer::STAIRS), 4);
    }

    #[test]
    fn the_stairs_are_a_well_of_real_steps_inside_a_kerb() {
        let mesh = build(&AsciiGrid::new(&["###", "#>#", "###"]));
        let on_tile = |q: &&[engine::Vertex]| {
            q.iter().all(|v| {
                let [x, _, z] = v.position;
                (1.0..=2.0).contains(&x) && (1.0..=2.0).contains(&z)
            })
        };
        let quads: Vec<&[engine::Vertex]> = mesh.vertices.chunks(4).filter(on_tile).collect();
        // The kerb lies at floor level.
        for q in quads.iter().filter(|q| q[0].layer == layer::STAIRS) {
            assert!(q.iter().all(|v| v.position[1] == 0.0));
        }
        // The treads step down, each lower and darker than the last.
        let mut treads: Vec<(f32, f32, f32)> = quads
            .iter()
            .filter(|q| layer::FLOORS.contains(&q[0].layer) && q[0].position[1] < 0.0)
            .map(|q| {
                (
                    q[0].position[2].min(q[2].position[2]),
                    q[0].position[1],
                    q[0].tint[0],
                )
            })
            .collect();
        treads.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert_eq!(treads.len(), STAIR_STEPS);
        for w in treads.windows(2) {
            assert!(w[1].1 < w[0].1 && w[1].2 < w[0].2);
        }
        // Every face of the well faces into it, and its winding agrees.
        let centre = Vec3::new(1.5, -0.2, 1.5);
        for q in quads
            .iter()
            .filter(|q| q[0].position[1] < 0.0 || q[1].position[1] < 0.0)
        {
            let n = Vec3::from(q[0].normal);
            let [a, b, c] = [q[0], q[1], q[2]].map(|v| Vec3::from(v.position));
            assert!((b - a).cross(c - a).normalize().dot(n) > 0.99);
            let ys: Vec<f32> = q.iter().map(|v| v.position[1]).collect();
            let full = ys.contains(&0.0) && ys.iter().any(|&y| y <= -0.59);
            if n.y == 0.0 && full {
                // The well's walls face into it.
                assert!(n.dot(centre - (a + c) * 0.5) > 0.0, "{n}");
            } else if n.y == 0.0 {
                // A riser faces down the stairs.
                assert_eq!(n, Vec3::Z);
            }
        }
    }

    #[test]
    fn a_doorway_is_a_stone_passage_with_timber_round_its_mouths() {
        let mesh = build(&AsciiGrid::new(&["#####", "#.+.#", "#####"]));
        let door_tile = |q: &[engine::Vertex]| {
            let mid = (Vec3::from(q[0].position) + Vec3::from(q[2].position)) * 0.5;
            (2.0..=3.0).contains(&mid.x) && (1.0..=2.0).contains(&mid.z)
        };
        let quads: Vec<&[engine::Vertex]> =
            mesh.vertices.chunks(4).filter(|q| door_tile(q)).collect();
        // Stone sides and floor as elsewhere, the rock ceiling lowered.
        let sides = quads
            .iter()
            .filter(|q| layer::WALLS.contains(&q[0].layer))
            .count();
        assert_eq!(sides, 4, "two passage sides and the stone over each mouth");
        assert_eq!(
            quads
                .iter()
                .filter(|q| layer::FLOORS.contains(&q[0].layer))
                .count(),
            1
        );
        let ceiling: Vec<_> = quads
            .iter()
            .filter(|q| q[0].layer == layer::CEILING)
            .collect();
        assert_eq!(ceiling.len(), 1);
        assert!((ceiling[0][0].position[1] - DOOR_HEIGHT).abs() < 1e-6);
        // Every box face turns outwards: its winding agrees with its normal.
        for q in mesh
            .vertices
            .chunks(4)
            .filter(|q| q[0].layer == layer::BEAM)
        {
            let n = Vec3::from(q[0].normal);
            let [a, b, c] = [q[0], q[1], q[2]].map(|v| Vec3::from(v.position));
            assert!((b - a).cross(c - a).normalize().dot(n) > 0.99);
        }
    }
}
