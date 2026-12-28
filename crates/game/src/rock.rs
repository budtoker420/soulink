//! Living rock: how the walls and the roof of a cave are bent out of the
//! square ([`crate::strata::Finish::rough`]).
//!
//! A floor is laid out in tiles whatever it was cut from, and its mesh is
//! built flat ([`crate::floor_mesh`]). A cave is then bent: every point of
//! its walls and roof is moved by an amount that depends only on where the
//! point is, so faces that met still meet and nothing opens. The walls lean
//! in towards the roof and swell and hollow, the roof comes down to meet
//! them and hangs lower in some places than others, and the corners are
//! rounded off. Rock only ever comes further into the room, never less, so
//! the floor (which stays flat, for everything stands on it) always runs in
//! under it.
//!
//! It is all looks. What the player walks into is still the square wall,
//! and the rock never comes so far out that the eye could get inside it.
//! It dies away to nothing beside doorways, against rooms of dressed stone
//! and round wall torches, levers and the like, which are built for a flat
//! wall.

use dungeon::Tile;
use engine::{
    MeshData,
    glam::{Vec2, Vec3},
};

use crate::{floor_mesh::WALL_HEIGHT, grid::TileGrid, strata::Finish, textures::layer};

/// How far the walls lean in at the top, and how far they swell at most, on
/// top of that.
const LEAN: f32 = 0.14;
const SWELL: f32 = 0.13;
/// What share of the swelling is left at the foot of a wall, where things
/// stand against it.
const FOOT: f32 = 0.5;
/// How far the roof comes down where it meets a straight wall, and how far
/// it rises and hangs of itself.
const DROOP: f32 = 0.13;
const HANG: f32 = 0.17;
/// How much darker a hollow is than a swelling, painted in.
const HOLLOW: f32 = 0.55;
/// The lines a face of rock is cut into along either side, as fractions,
/// so that it can bend.
pub const LINES: [f32; 7] = [0.0, 0.17, 0.34, 0.5, 0.66, 0.83, 1.0];

/// How high up its wall a torch begins, and whatever else is fixed to one:
/// a lever's arm hangs low.
const TORCH_FROM: f32 = 0.7;
const FITTING_FROM: f32 = 0.3;

/// The rock about one corner of the tiles.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Corner {
    /// Away from the walls that meet here: a unit out from a straight one,
    /// slantwise and less from a corner, nothing in the open.
    push: Vec2,
    /// The share of the four tiles about it that are wall.
    walls: f32,
    /// 1 where rock may bend, 0 where it must stay as it was built.
    rough: f32,
}

/// The shape of a floor's rock.
#[derive(Debug, Clone, PartialEq)]
pub struct Rock {
    /// By corner, a row of `across` for each line of tiles.
    corners: Vec<Corner>,
    across: usize,
    /// The foot of the wall under the middle of each torch and of all else
    /// that is fixed to one, and how high up the wall it begins.
    fixed: Vec<(Vec2, f32)>,
}

impl Rock {
    /// The rock of `grid`, whose open tiles are made of what `finish` says,
    /// with torches hung on it: for each, the open tile before it and the
    /// step from that to its wall. (What else is fixed to its walls the
    /// grid says: [`TileGrid::fittings`].)
    pub fn new(
        grid: &impl TileGrid,
        torches: &[((u32, u32), (i32, i32))],
        finish: impl Fn(i32, i32) -> Finish,
    ) -> Self {
        let (w, h) = grid.size();
        let across = w as usize + 1;
        let mut corners = Vec::with_capacity(across * (h as usize + 1));
        for cz in 0..=h as i32 {
            for cx in 0..=w as i32 {
                let mut corner = Corner {
                    rough: 1.0,
                    ..Corner::default()
                };
                for (dx, dz) in [(-1, -1), (0, -1), (-1, 0), (0, 0)] {
                    let (x, z) = (cx + dx, cz + dz);
                    let to = Vec2::new(dx as f32 + 0.5, dz as f32 + 0.5);
                    let tile = grid.tile(x, z);
                    // A door still shut is a doorway for all that.
                    if grid.blocks(x, z) && !tile.is_shut_door() {
                        corner.push -= to;
                        corner.walls += 0.25;
                    } else if tile == Tile::Door || tile.is_shut_door() || !finish(x, z).rough {
                        corner.rough = 0.0;
                    }
                }
                // Solid rock all round: nothing is seen of it.
                if corner.walls > 0.99 {
                    corner.rough = 0.0;
                }
                corners.push(corner);
            }
        }
        let foot = |&((x, z), (dx, dz)): &((u32, u32), (i32, i32))| {
            let middle = Vec2::new(x as f32 + 0.5, z as f32 + 0.5);
            middle + Vec2::new(dx as f32, dz as f32) * 0.5
        };
        let hung = torches.iter().map(|t| (foot(t), TORCH_FROM));
        let fitted = grid.fittings().into_iter();
        let fitted = fitted.map(|f| (f.foot, FITTING_FROM));
        Rock {
            corners,
            across,
            fixed: hung.chain(fitted).collect(),
        }
    }

    /// The rock about a point on the ground, eased between its corners.
    fn about(&self, x: f32, z: f32) -> Corner {
        let down = self.corners.len() / self.across;
        let cx = (x.floor().max(0.0) as usize).min(self.across - 2);
        let cz = (z.floor().max(0.0) as usize).min(down - 2);
        let (u, v) = (
            (x - cx as f32).clamp(0.0, 1.0),
            (z - cz as f32).clamp(0.0, 1.0),
        );
        let mut out = Corner::default();
        for (dx, dz, k) in [
            (0, 0, (1.0 - u) * (1.0 - v)),
            (1, 0, u * (1.0 - v)),
            (0, 1, (1.0 - u) * v),
            (1, 1, u * v),
        ] {
            let c = self.corners[(cz + dz) * self.across + cx + dx];
            out.push += c.push * k;
            out.walls += c.walls * k;
            out.rough += c.rough * k;
        }
        out
    }

    /// How far a point is let go from the wall as built: 0 by a torch or a
    /// lever, 1 half a tile off.
    fn clear(&self, p: Vec3) -> f32 {
        self.fixed.iter().fold(1.0, |k: f32, (t, from)| {
            let aside = Vec2::new(p.x, p.z).distance(*t);
            if aside > 0.6 {
                return k;
            }
            let over = (from - p.y).max(p.y - 1.35).max(0.0);
            k.min(smoothstep(0.2, 0.52, aside.hypot(over)))
        })
    }

    /// Where the rock carries a point of a flat wall or roof.
    pub fn bend(&self, p: Vec3) -> Vec3 {
        let about = self.about(p.x, p.z);
        let k = about.rough * self.clear(p);
        if k <= 0.0 {
            return p;
        }
        let high = (p.y / WALL_HEIGHT).clamp(0.0, 1.0);
        let out =
            LEAN * high * high.sqrt() + SWELL * (FOOT + (1.0 - FOOT) * high.sqrt()) * swell(p);
        let hang = DROOP * 2.0 * about.walls + HANG * (lumps(p * 1.9 + 31.7) - 0.35);
        let push = about.push * (out * k);
        Vec3::new(p.x + push.x, p.y - hang * k * high * high, p.z + push.y)
    }

    /// Whether anything fixed to a wall hangs over a point of it.
    pub fn hung(&self, p: Vec3) -> bool {
        self.clear(p) <= 0.0
    }

    /// Where a point `p` of a flat wall that looks along `out` is seen: on
    /// one of the flat triangles a face of rock is cut into ([`LINES`]),
    /// which lies a little off the bend itself.
    pub fn face(&self, p: Vec3, out: Vec3) -> Vec3 {
        // As the mesh is built: left to right seen from before it, and up.
        let along = Vec3::new(out.z, 0.0, -out.x);
        let cell = |x: f32| {
            let i = LINES.iter().rposition(|&l| l <= x).unwrap_or(0);
            let (lo, hi) = (
                LINES[i.min(LINES.len() - 2)],
                LINES[(i + 1).min(LINES.len() - 1)],
            );
            (lo, hi, (x - lo) / (hi - lo))
        };
        let (u, v) = (
            p.dot(along).rem_euclid(1.0),
            (p.y / WALL_HEIGHT).clamp(0.0, 1.0),
        );
        let ((u0, u1, a), (v0, v1, b)) = (cell(u), cell(v));
        let at = |to_u: f32, to_v: f32| {
            self.bend(p + along * (to_u - u) + Vec3::Y * ((to_v - v) * WALL_HEIGHT))
        };
        let (near, far) = (at(u0, v0), at(u1, v1));
        // Cut from the foot of its left side to the head of its right.
        if a >= b {
            let foot = at(u1, v0);
            near + (foot - near) * a + (far - foot) * b
        } else {
            let head = at(u0, v1);
            near + (head - near) * b + (far - head) * a
        }
    }

    /// Bends the vertices of `mesh` from the `first` on, which must have
    /// been built flat: moves them, turns their normals to the bent surface
    /// and darkens the hollows.
    pub fn bend_mesh(&self, mesh: &mut MeshData, first: usize) {
        const STEP: f32 = 0.04;
        for v in &mut mesh.vertices[first..] {
            let (p, n) = (Vec3::from(v.position), Vec3::from(v.normal));
            let about = self.about(p.x, p.z);
            let k = about.rough * self.clear(p);
            if k <= 0.0 {
                continue;
            }
            let (a, b) = n.any_orthonormal_pair();
            let across = |d: Vec3| self.bend(p + d * STEP) - self.bend(p - d * STEP);
            let turned = across(a).cross(across(b)).normalize_or(n);
            v.normal = (turned * turned.dot(n).signum()).to_array();
            v.position = self.bend(p).to_array();
            let shade = 1.0 - HOLLOW * k * (0.75 - swell(p)).max(0.0);
            v.tint = (Vec3::from(v.tint) * shade).to_array();
        }
    }
}

/// How many tiles in a hundred have roots hanging through their roof.
const ROOTED: u32 = 26;

/// Hangs a clump of dead roots from the flat roof over tile (`x`, `z`), if
/// any come through there: two cards crossed, seen from either side, to be
/// bent with the roof they hang from. They end over the player's head.
/// `roll` is the tile's own random number.
pub fn hang_roots(mesh: &mut MeshData, (x, z): (f32, f32), roll: u32) {
    if roll % 100 >= ROOTED {
        return;
    }
    let part = |shift: u32| (roll >> shift & 0xff) as f32 / 255.0;
    let foot = Vec2::new(x + 0.25 + 0.5 * part(8), z + 0.25 + 0.5 * part(16));
    let (half, long) = (0.30 + 0.16 * part(12), 0.34 + 0.16 * part(20));
    // A little way up into the roof, which may bend away from them.
    let top = WALL_HEIGHT + 0.04;
    for turn in [0.0, 1.35] {
        let a = part(4) * std::f32::consts::TAU + turn;
        let along = Vec3::new(a.cos(), 0.0, a.sin()) * half;
        let normal = Vec3::new(-a.sin(), 0.0, a.cos());
        let middle = Vec3::new(foot.x, top, foot.y);
        for face in [1.0, -1.0] {
            let along = along * face;
            let down = Vec3::Y * long;
            mesh.push_quad(
                [
                    middle - along - down,
                    middle + along - down,
                    middle + along,
                    middle - along,
                ],
                [
                    Vec2::new(0.5 - 0.5 * face, 1.0),
                    Vec2::new(0.5 + 0.5 * face, 1.0),
                    Vec2::new(0.5 + 0.5 * face, 0.0),
                    Vec2::new(0.5 - 0.5 * face, 0.0),
                ],
                normal * face,
                Vec3::ONE,
                layer::ROOTS,
            );
        }
    }
}

/// How far the rock swells at `p`, 0 to 1: big slow shoulders with smaller
/// ones on them, drawn out along the way the beds of rock lie.
fn swell(p: Vec3) -> f32 {
    let p = Vec3::new(p.x, p.y * 1.7, p.z);
    let n = 0.68 * lumps(p * 1.45) + 0.32 * lumps(p * 3.3 + 17.3);
    smoothstep(0.2, 0.8, n)
}

/// Smooth noise through space, 0 to 1, about one lump to a unit.
fn lumps(p: Vec3) -> f32 {
    let cell = p.floor();
    let f = p - cell;
    let f = f * f * (Vec3::splat(3.0) - 2.0 * f);
    let at = |dx: i32, dy: i32, dz: i32| {
        let c = cell.as_ivec3();
        let mut h = ((c.x + dx) as u32).wrapping_mul(0x9e37_79b1)
            ^ ((c.y + dy) as u32).wrapping_mul(0x85eb_ca77)
            ^ ((c.z + dz) as u32).wrapping_mul(0xc2b2_ae3d);
        h ^= h >> 15;
        h = h.wrapping_mul(0x2c1b_3c6d);
        ((h ^ (h >> 12)) & 0xffff) as f32 / 65535.0
    };
    let row = |dy, dz| at(0, dy, dz) + (at(1, dy, dz) - at(0, dy, dz)) * f.x;
    let sheet = |dz| row(0, dz) + (row(1, dz) - row(0, dz)) * f.y;
    sheet(0) + (sheet(1) - sheet(0)) * f.z
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{grid::AsciiGrid, player, strata};

    /// A floor of the Caves, with a doorway and a passage off its room.
    fn cave() -> AsciiGrid {
        AsciiGrid::new(&[
            "##########",
            "#....#...#",
            "#....+...#",
            "#....#####",
            "#..#.....#",
            "##########",
        ])
    }

    fn rock(torches: &[((u32, u32), (i32, i32))]) -> Rock {
        Rock::new(&cave(), torches, |_, _| strata::finish(11, None))
    }

    #[test]
    fn rock_comes_into_the_room_and_never_reaches_the_eye() {
        let (grid, rock) = (cave(), rock(&[]));
        let mut most = 0.0f32;
        // Along the north wall of the room, and the west.
        for i in 0..=80 {
            for j in 0..=30 {
                let (along, y) = (1.0 + i as f32 * 0.05, j as f32 * 0.05);
                let p = Vec3::new(along, y, 1.0);
                let q = rock.bend(p);
                assert!(q.z >= p.z - 1e-5, "{p} went back to {q}");
                most = most.max(q.z - p.z);
                if y <= player::EYE_HEIGHT + 0.2 {
                    assert!(q.z - p.z < player::RADIUS - 0.08, "{q}");
                }
                // The foot of a wall stays on the ground.
                assert!(y > 0.0 || q.y == 0.0);
            }
        }
        assert!(most > 0.1, "the rock hardly stirs: {most}");
        // The roof hangs lowest by the walls, and always well overhead.
        for z in 0..grid.size().1 * 4 {
            for x in 0..grid.size().0 * 4 {
                let q = rock.bend(Vec3::new(x as f32 / 4.0, WALL_HEIGHT, z as f32 / 4.0));
                assert!(
                    q.y > player::EYE_HEIGHT + 0.3 && q.y < WALL_HEIGHT + 0.06,
                    "{q}"
                );
            }
        }
    }

    #[test]
    fn a_point_on_a_face_of_rock_is_on_the_mesh_that_is_drawn() {
        let (grid, rock) = (cave(), rock(&[]));
        let mesh = crate::floor_mesh::build_finished(&grid, &[], |_, _| strata::finish(11, None));
        let corner = |i: &u32| Vec3::from(mesh.vertices[*i as usize].position);
        let triangles: Vec<_> = mesh
            .indices
            .chunks(3)
            .map(|t| {
                let [a, b, c] = [corner(&t[0]), corner(&t[1]), corner(&t[2])];
                (a, b, c, (b - a).cross(c - a).normalize_or_zero())
            })
            .collect();
        // How far the nearest triangle that `p` is over is from it.
        let off = |p: Vec3| {
            let over = triangles.iter().filter(|&&(a, b, c, n)| {
                let inside = |a: Vec3, b: Vec3| (b - a).cross(p - a).dot(n) >= -1e-4;
                n != Vec3::ZERO && inside(a, b) && inside(b, c) && inside(c, a)
            });
            over.map(|&(a, _, _, n)| (p - a).dot(n).abs())
                .fold(f32::MAX, f32::min)
        };
        let mut bent = 0;
        for (foot, out) in [
            (Vec3::new(2.0, 0.0, 1.0), Vec3::Z),
            (Vec3::new(2.0, 0.0, 5.0), Vec3::NEG_Z),
            (Vec3::new(1.0, 0.0, 2.0), Vec3::X),
            (Vec3::new(3.0, 0.0, 4.0), Vec3::NEG_X),
        ] {
            let along = Vec3::new(out.z, 0.0, -out.x).abs();
            for i in 0..100 {
                let (a, b) = ((i % 10) as f32, (i / 10) as f32);
                let p = foot + along * (0.05 + 0.09 * a) + Vec3::Y * (0.07 + 0.14 * b);
                let q = rock.face(p, out);
                bent += usize::from(q.distance(p) > 0.02);
                assert!(off(q) < 1e-3, "{p} is seen at {q}, {} off", off(q));
            }
        }
        assert!(bent > 200, "{bent}");
    }

    #[test]
    fn doorways_and_torches_and_dressed_stone_keep_their_flat_walls() {
        let bent = rock(&[((2, 1), (0, -1))]);
        for y in [0.8, 1.1, 1.3] {
            for x in [2.4, 2.5, 2.6] {
                let p = Vec3::new(x, y, 1.0);
                assert_eq!(bent.bend(p), p);
                assert_ne!(rock(&[]).bend(p), p);
            }
        }
        for y in [0.0, 0.7, 1.5] {
            for z in [2.0, 2.5, 3.0] {
                let p = Vec3::new(5.0, y, z);
                assert_eq!(bent.bend(p), p, "beside the door");
            }
        }
        // In the Cellars nothing bends at all.
        let flat = Rock::new(&cave(), &[], |_, _| strata::finish(1, None));
        for i in 0..200 {
            let p = Vec3::new(0.05 * i as f32, 1.3, 0.03 * i as f32);
            assert_eq!(flat.bend(p), p);
        }
    }
}
