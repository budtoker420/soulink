//! Builds one static mesh for a whole floor.
//!
//! World layout: tile `(x, y)` covers `x..x+1` along world X and `y..y+1`
//! along world Z, with +Y up. Every walkable tile gets a floor and a ceiling
//! quad; wall quads go only on faces between a walkable tile and a blocking one,
//! so solid rock and hidden secret doors cost nothing and look identical.

use dungeon::Tile;
use engine::{
    MeshData,
    glam::{Vec2, Vec3},
};

use crate::{grid::TileGrid, textures::layer};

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

/// How much darker a wall is where it meets the floor than at its top:
/// grime and damp gather low down, and the torches sit high.
const WALL_FOOT: f32 = 0.62;
/// How much darker a floor corner gets for each wall that meets it: dirt
/// gathers along the walls and in the corners.
const FLOOR_EDGE: f32 = 0.09;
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

/// The wall's shade at `height`: darkest at its foot.
fn foot(height: f32) -> f32 {
    WALL_FOOT + (1.0 - WALL_FOOT) * (height / WALL_HEIGHT)
}

/// Adds a full-height wall face with a torch in its middle: below the
/// flame as any wall, above it a fan of soot, darkest straight above.
fn push_sooted_wall(mesh: &mut MeshData, left: Vec3, right: Vec3, tint: Vec3, layer: u32) {
    let mid = (left + right) * 0.5;
    let low = foot(SOOT_FROM);
    push_wall(mesh, left, right, 0.0, SOOT_FROM, tint, layer);
    shade_last_quad(mesh, [WALL_FOOT, WALL_FOOT, low, low]);
    push_wall_part(
        mesh,
        [left, mid],
        [0.0, 0.5],
        SOOT_FROM,
        WALL_HEIGHT,
        tint,
        layer,
    );
    shade_last_quad(mesh, [low, low, SOOT_TOP, SOOT_SIDE]);
    push_wall_part(
        mesh,
        [mid, right],
        [0.5, 1.0],
        SOOT_FROM,
        WALL_HEIGHT,
        tint,
        layer,
    );
    shade_last_quad(mesh, [low, low, SOOT_SIDE, SOOT_TOP]);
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

/// Adds a horizontal quad over tile `(x, z)` at `height`, facing up or down.
fn push_flat(mesh: &mut MeshData, x: f32, z: f32, height: f32, up: bool, tint: Vec3, layer: u32) {
    let (x0, x1, z0, z1) = (x, x + 1.0, z, z + 1.0);
    if up {
        mesh.push_quad(
            [
                Vec3::new(x0, height, z1),
                Vec3::new(x1, height, z1),
                Vec3::new(x1, height, z0),
                Vec3::new(x0, height, z0),
            ],
            [
                Vec2::new(0.0, 1.0),
                Vec2::new(1.0, 1.0),
                Vec2::new(1.0, 0.0),
                Vec2::new(0.0, 0.0),
            ],
            Vec3::Y,
            tint,
            layer,
        );
    } else {
        mesh.push_quad(
            [
                Vec3::new(x0, height, z0),
                Vec3::new(x1, height, z0),
                Vec3::new(x1, height, z1),
                Vec3::new(x0, height, z1),
            ],
            [
                Vec2::new(0.0, 0.0),
                Vec2::new(1.0, 0.0),
                Vec2::new(1.0, 1.0),
                Vec2::new(0.0, 1.0),
            ],
            Vec3::NEG_Y,
            tint,
            layer,
        );
    }
}

/// Builds the static mesh for every tile of `grid`.
#[cfg(test)]
pub fn build(grid: &impl TileGrid) -> MeshData {
    build_with_soot(grid, &[])
}

/// Builds the static mesh for every tile of `grid`, with soot over a torch
/// on each wall face in `torches`: the open tile in front of it and the
/// step from that tile to the wall.
pub fn build_with_soot(grid: &impl TileGrid, torches: &[((u32, u32), (i32, i32))]) -> MeshData {
    let mut mesh = MeshData::default();
    let (w, h) = grid.size();
    for ty in 0..h as i32 {
        for tx in 0..w as i32 {
            let tile = grid.tile(tx, ty);
            if !tile.is_walkable() {
                continue;
            }
            let corner = Vec3::new(tx as f32, 0.0, ty as f32);
            let (fx, fz) = (tx as f32, ty as f32);
            let shade = Vec3::splat(jitter(tx, ty, 1));
            let is_door = tile == Tile::Door;

            // Floor and ceiling.
            let (floor_layer, floor_tint) = match tile {
                Tile::StairsDown => (layer::STAIRS, WHITE),
                _ => (pick(&layer::FLOORS, tx, ty, 3), shade),
            };
            push_flat(&mut mesh, fx, fz, 0.0, true, floor_tint, floor_layer);
            if floor_layer != layer::STAIRS {
                // Darker towards each corner by the walls that meet there:
                // the corners go (x0, z1), (x1, z1), (x1, z0), (x0, z0).
                let corner_shade = |cx: i32, cz: i32| {
                    let walls = [(cx - 1, cz - 1), (cx, cz - 1), (cx - 1, cz), (cx, cz)]
                        .iter()
                        .filter(|&&(x, z)| grid.blocks(x, z))
                        .count();
                    1.0 - FLOOR_EDGE * walls as f32
                };
                shade_last_quad(
                    &mut mesh,
                    [
                        corner_shade(tx, ty + 1),
                        corner_shade(tx + 1, ty + 1),
                        corner_shade(tx + 1, ty),
                        corner_shade(tx, ty),
                    ],
                );
            }
            // A doorway is a low stone passage through the wall.
            push_flat(
                &mut mesh,
                fx,
                fz,
                if is_door { DOOR_HEIGHT } else { WALL_HEIGHT },
                false,
                Vec3::splat(jitter(tx, ty, 2)),
                layer::CEILING,
            );
            // Heavy timber beams run across the ceiling every other row,
            // clear of the doorways' lower ceilings.
            if !is_door && ty.rem_euclid(BEAM_EVERY) == 0 {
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
            // hinged behind the frame of one of its mouths.
            let leaf = is_door.then(|| tile_hash(tx, ty, 20));
            let mut leaf_done = false;

            for (i, side) in SIDES.iter().enumerate() {
                let (nx, ny) = (tx + side.dx, ty + side.dy);
                let left = corner + side.left;
                let right = corner + side.right;
                if grid.blocks(nx, ny) {
                    if is_door {
                        // The passage's stone sides.
                        let tint = Vec3::splat(jitter(tx, ty, 10 + i as u32));
                        let wall = pick(&layer::WALLS, tx, ty, 10 + i as u32);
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
                                !grid.blocks(mx, my) && grid.tile(mx, my) != Tile::Door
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
                        let mut tint = Vec3::splat(jitter(tx, ty, 10 + i as u32));
                        if grid.tile(nx, ny) == Tile::SecretDoor {
                            tint *= SECRET_TELL;
                        }
                        let wall = pick(&layer::WALLS, tx, ty, 10 + i as u32);
                        let sooted = torches.iter().any(|&((x, y), step)| {
                            (x as i32, y as i32) == (tx, ty) && step == (side.dx, side.dy)
                        });
                        if sooted {
                            push_sooted_wall(&mut mesh, left, right, tint, wall);
                        } else {
                            push_wall(&mut mesh, left, right, 0.0, WALL_HEIGHT, tint, wall);
                            shade_last_quad(&mut mesh, [WALL_FOOT, WALL_FOOT, 1.0, 1.0]);
                        }
                    }
                } else if is_door && grid.tile(nx, ny) != Tile::Door {
                    // The stone over the opening, facing out of the doorway
                    // towards the neighbouring tile, in line with the wall
                    // either side; and the timber frame round the mouth.
                    let tint = Vec3::splat(jitter(tx, ty, 30 + i as u32));
                    let wall = pick(&layer::WALLS, tx, ty, 30 + i as u32);
                    push_wall(&mut mesh, right, left, DOOR_HEIGHT, WALL_HEIGHT, tint, wall);
                    shade_last_quad(&mut mesh, [foot(DOOR_HEIGHT), foot(DOOR_HEIGHT), 1.0, 1.0]);
                    let posts = [
                        grid.blocks(tx + SIDES[(i + 3) % 4].dx, ty + SIDES[(i + 3) % 4].dy),
                        grid.blocks(tx + SIDES[(i + 1) % 4].dx, ty + SIDES[(i + 1) % 4].dy),
                    ];
                    push_door_frame(&mut mesh, left, right, posts);
                }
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

    fn quads_with_layers(mesh: &MeshData, layers: &[u32]) -> usize {
        layers.iter().map(|&l| quads_with_layer(mesh, l)).sum()
    }

    #[test]
    fn single_open_tile_is_a_closed_box() {
        let mesh = build(&AsciiGrid::new(&["###", "#.#", "###"]));
        assert_eq!(mesh.quad_count(), 6);
        assert_eq!(quads_with_layers(&mesh, &layer::WALLS), 4);
        assert_eq!(quads_with_layers(&mesh, &layer::FLOORS), 1);
        assert_eq!(quads_with_layer(&mesh, layer::CEILING), 1);
    }

    #[test]
    fn no_faces_between_open_tiles_or_inside_rock() {
        // Two open tiles side by side: 2 floors, 2 ceilings, 6 walls.
        let mesh = build(&AsciiGrid::new(&["####", "#..#", "####"]));
        assert_eq!(quads_with_layers(&mesh, &layer::WALLS), 6);
        assert_eq!(mesh.quad_count(), 10);
    }

    #[test]
    fn open_tiles_on_the_grid_edge_are_still_walled_in() {
        let mesh = build(&AsciiGrid::new(&["."]));
        assert_eq!(quads_with_layers(&mesh, &layer::WALLS), 4);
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
        assert_eq!(tinted_faces, 2);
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
    fn walls_darken_towards_the_floor_and_floors_towards_the_walls() {
        let mesh = build(&AsciiGrid::new(&[
            "#####", "#...#", "#...#", "#...#", "#####",
        ]));
        for q in mesh.vertices.chunks(4) {
            let luma = |v: &engine::Vertex| Vec3::from(v.tint).element_sum();
            if layer::WALLS.contains(&q[0].layer) {
                // Bottom corners first, top corners last.
                assert!(luma(&q[0]) < luma(&q[3]) && luma(&q[1]) < luma(&q[2]));
            }
            if layer::FLOORS.contains(&q[0].layer) {
                let mid = Vec3::from(q[0].position) + Vec3::from(q[2].position);
                let is_centre = (mid - Vec3::new(5.0, 0.0, 5.0)).length() < 1e-4;
                // The middle tile touches no wall; every other tile does.
                let lightest = q.iter().map(luma).fold(0.0, f32::max);
                let darkest = q.iter().map(luma).fold(f32::MAX, f32::min);
                assert_eq!(is_centre, (lightest - darkest).abs() < 1e-6, "{mid}");
            }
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
    fn soot_rises_over_a_torch_darkest_straight_above() {
        let grid = AsciiGrid::new(&["###", "#.#", "###"]);
        let plain = build(&grid);
        // A torch over tile (1, 1) on its north wall.
        let sooted = build_with_soot(&grid, &[((1, 1), (0, -1))]);
        assert_eq!(sooted.quad_count(), plain.quad_count() + 2);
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
        assert_eq!(quads_with_layer(&mesh, layer::STAIRS), 1);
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
