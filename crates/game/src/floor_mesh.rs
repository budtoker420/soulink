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

/// Small per-face brightness jitter so repeated textures look less uniform.
fn jitter(x: i32, y: i32, salt: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9e37_79b1) ^ (y as u32).wrapping_mul(0x85eb_ca77) ^ salt;
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2_ae3d);
    h ^= h >> 16;
    0.88 + 0.17 * ((h & 0xff) as f32 / 255.0)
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
    let along = right - left;
    let normal = Vec3::new(-along.z, 0.0, along.x).normalize();
    let corners = [
        left + Vec3::Y * bottom,
        right + Vec3::Y * bottom,
        right + Vec3::Y * top,
        left + Vec3::Y * top,
    ];
    let uvs = [
        Vec2::new(0.0, 1.0 - bottom),
        Vec2::new(1.0, 1.0 - bottom),
        Vec2::new(1.0, 1.0 - top),
        Vec2::new(0.0, 1.0 - top),
    ];
    mesh.push_quad(corners, uvs, normal, tint, layer);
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
pub fn build(grid: &impl TileGrid) -> MeshData {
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
                Tile::Door => (layer::DOOR, DOOR_TINT * 0.75),
                _ => (layer::FLOOR, shade),
            };
            push_flat(&mut mesh, fx, fz, 0.0, true, floor_tint, floor_layer);
            if is_door {
                push_flat(
                    &mut mesh,
                    fx,
                    fz,
                    DOOR_HEIGHT,
                    false,
                    DOOR_TINT,
                    layer::DOOR,
                );
            } else {
                push_flat(
                    &mut mesh,
                    fx,
                    fz,
                    WALL_HEIGHT,
                    false,
                    Vec3::splat(jitter(tx, ty, 2)),
                    layer::CEILING,
                );
            }

            for (i, side) in SIDES.iter().enumerate() {
                let (nx, ny) = (tx + side.dx, ty + side.dy);
                let left = corner + side.left;
                let right = corner + side.right;
                if grid.blocks(nx, ny) {
                    if is_door {
                        // Wooden jambs either side of the doorway.
                        push_wall(
                            &mut mesh,
                            left,
                            right,
                            0.0,
                            DOOR_HEIGHT,
                            DOOR_TINT,
                            layer::DOOR,
                        );
                    } else {
                        let mut tint = Vec3::splat(jitter(tx, ty, 10 + i as u32));
                        if grid.tile(nx, ny) == Tile::SecretDoor {
                            tint *= SECRET_TELL;
                        }
                        push_wall(&mut mesh, left, right, 0.0, WALL_HEIGHT, tint, layer::WALL);
                    }
                } else if is_door && grid.tile(nx, ny) != Tile::Door {
                    // Lintel above the opening, facing out of the doorway
                    // towards the neighbouring tile.
                    push_wall(
                        &mut mesh,
                        right,
                        left,
                        DOOR_HEIGHT,
                        WALL_HEIGHT,
                        DOOR_TINT,
                        layer::DOOR,
                    );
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

    #[test]
    fn single_open_tile_is_a_closed_box() {
        let mesh = build(&AsciiGrid::new(&["###", "#.#", "###"]));
        assert_eq!(mesh.quad_count(), 6);
        assert_eq!(quads_with_layer(&mesh, layer::WALL), 4);
        assert_eq!(quads_with_layer(&mesh, layer::FLOOR), 1);
        assert_eq!(quads_with_layer(&mesh, layer::CEILING), 1);
    }

    #[test]
    fn no_faces_between_open_tiles_or_inside_rock() {
        // Two open tiles side by side: 2 floors, 2 ceilings, 6 walls.
        let mesh = build(&AsciiGrid::new(&["####", "#..#", "####"]));
        assert_eq!(quads_with_layer(&mesh, layer::WALL), 6);
        assert_eq!(mesh.quad_count(), 10);
    }

    #[test]
    fn open_tiles_on_the_grid_edge_are_still_walled_in() {
        let mesh = build(&AsciiGrid::new(&["."]));
        assert_eq!(quads_with_layer(&mesh, layer::WALL), 4);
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
                assert_eq!(s[0].layer, layer::WALL);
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
    fn door_and_stairs_are_marked() {
        let mesh = build(&AsciiGrid::new(&["#######", "#..+.>#", "#######"]));
        // Door: floor, lowered ceiling, two jambs, two lintels.
        assert_eq!(quads_with_layer(&mesh, layer::DOOR), 6);
        assert_eq!(quads_with_layer(&mesh, layer::STAIRS), 1);
    }
}
