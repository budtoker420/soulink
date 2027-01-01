//! Torches fixed to the walls of rooms: where they hang, how they flicker,
//! and how they are drawn and lit.
//!
//! Placement is worked out from a floor as generated and the run's seed, so
//! the same floor always has the same torches, and it leaves the floor
//! itself untouched. A room gets a few torches, spread around its walls so
//! it has pools of light with darker stretches between them; corridors get
//! none, and some rooms are left dark altogether (never the one the player
//! arrives in, nor a boss's or a sub-boss's), so that whole stretches of a
//! floor are only seen by a light the player brings. A torch never hangs on
//! a door, beside one, or on a secret door, nor where a lever or the slit of
//! a trap is, and never in a secret room (its light would show through the
//! walls and give the room away). Secret doors count as plain wall when torches are spread
//! out, so where the torches hang says nothing about where one is.

use std::f32::consts::TAU;

use dungeon::{Floor, Tile};
use engine::{
    Scene,
    glam::{Mat4, Vec2, Vec3},
};

use crate::{
    actors::{self, ModelSet},
    fire::{Flame, Seen},
    grid::TileGrid,
    models::{Model, SCONCE_FLAME_BASE},
    rng::Rng,
    world::FOG_END,
};

/// A torch's light: warm amber firelight, linear RGB, and how strong it is.
pub const TORCH_LIGHT: Vec3 = Vec3::new(1.0, 0.64, 0.34);
pub const TORCH_INTENSITY: f32 = 3.7;
/// Where a torch's light fades to nothing: a pool a few tiles across, with
/// real dark between torches.
pub const TORCH_RADIUS: f32 = 5.9;
/// Most torches lit in one frame, the ones nearest the camera. The engine
/// takes [`engine::MAX_LIGHTS`] in all; the rest is left for bolts and
/// their bursts.
pub const LIT_TORCHES: usize = 10;
/// Torches further than this from the camera are not drawn: the fog has
/// swallowed them.
const DRAW_DISTANCE: f32 = FOG_END + 1.0;
/// How far out from its wall a torch's light sits, and how high.
const LIGHT_OUT: f32 = 0.25;
const LIGHT_HEIGHT: f32 = 1.18;

/// About one torch per this many tiles of a room's wall, at least one and
/// at most [`MAX_PER_ROOM`].
const WALL_PER_TORCH: f32 = 14.0;
const MAX_PER_ROOM: usize = 4;
/// The share of rooms that hang no torch at all: about two in five.
pub const DARK_ROOMS: f32 = 0.4;
/// Torches in the same room hang at least this far apart.
pub const MIN_SPACING: f32 = 4.0;
/// Names this purpose's random stream.
const SALT: u64 = 0x0074_6f72_6368_6573;

/// The four ways from a tile to a wall beside it.
const STEPS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

/// One torch on a wall.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Torch {
    /// The open room tile it hangs over.
    pub tile: (u32, u32),
    /// The step from that tile to the wall tile it is fixed to.
    pub wall: (i32, i32),
    /// Where in its flicker it is, in radians: each torch keeps its own.
    pub phase: f32,
    /// Put out by the player (see [`crate::stealth`]), for good.
    pub out: bool,
}

impl Torch {
    /// The wall tile it is fixed to.
    pub fn wall_tile(&self) -> (i32, i32) {
        (
            self.tile.0 as i32 + self.wall.0,
            self.tile.1 as i32 + self.wall.1,
        )
    }

    /// Out of the wall, into the room, on the ground plane.
    pub fn facing(&self) -> Vec2 {
        Vec2::new(-self.wall.0 as f32, -self.wall.1 as f32)
    }

    /// The foot of the wall face it hangs on, under the middle of the torch.
    pub fn mount(&self) -> Vec2 {
        let centre = Vec2::new(self.tile.0 as f32 + 0.5, self.tile.1 as f32 + 0.5);
        centre - self.facing() * 0.5
    }

    /// The sconce's transform: model space's wall plane on the wall face,
    /// its -Z out into the room.
    pub fn transform(&self) -> Mat4 {
        let f = self.facing();
        actors::standing(self.mount(), f.x.atan2(-f.y))
    }

    /// Where its light comes from: in front of the flame, off the wall.
    pub fn light_pos(&self) -> Vec3 {
        let p = self.mount() + self.facing() * LIGHT_OUT;
        Vec3::new(p.x, LIGHT_HEIGHT, p.y)
    }

    /// How bright it burns at `time`, around 1.
    pub fn flicker(&self, time: f32) -> f32 {
        let p = self.phase;
        1.0 + 0.07 * (time * 7.3 + p).sin()
            + 0.045 * (time * 13.1 + p * 1.7).sin()
            + 0.025 * (time * 23.9 + p * 2.3).sin()
    }
}

/// Where the torches hang on `floor`, which must be as generated (before
/// any secret door is found), for the run with `seed`. The same floor and
/// seed always give the same torches, in the same order.
pub fn place(floor: &Floor, seed: u64) -> Vec<Torch> {
    let mut rng = Rng::for_floor(seed, floor.depth, SALT);
    let mut torches = Vec::new();
    let fitted: Vec<_> = floor.fittings().into_iter().map(|f| f.face).collect();
    let always_lit = [
        floor.room_index_at(floor.entrance.0, floor.entrance.1),
        floor.boss_room,
        floor.sub_boss_room,
    ];
    for (index, room) in floor.rooms.iter().enumerate().filter(|(_, r)| !r.secret) {
        let mut spots = Vec::new();
        for y in room.y..room.y + room.h {
            for x in room.x..room.x + room.w {
                for wall in STEPS {
                    if hangs(floor, (x, y), wall, room.w.min(room.h))
                        && !fitted.contains(&((x, y), wall))
                    {
                        spots.push(Torch {
                            tile: (x, y),
                            wall,
                            phase: 0.0,
                            out: false,
                        });
                    }
                }
            }
        }
        if spots.is_empty() {
            continue;
        }
        // Left dark: rolled for every room, so the ones that must be lit
        // take the same from the stream as the rest.
        let dark = rng.chance(DARK_ROOMS);
        if dark && !always_lit.contains(&Some(index)) {
            continue;
        }
        let wall_len = 2.0 * (room.w + room.h) as f32;
        let wanted = ((wall_len / WALL_PER_TORCH).round() as usize).clamp(1, MAX_PER_ROOM);

        // Spread them out: a random first spot, then each time the spot
        // furthest from every one taken so far, until there are enough or
        // the rest would crowd.
        let mut chosen = vec![spots[(rng.unit() * spots.len() as f32) as usize]];
        while chosen.len() < wanted {
            let gap = |s: &Torch| {
                chosen
                    .iter()
                    .map(|c| c.mount().distance(s.mount()))
                    .fold(f32::MAX, f32::min)
            };
            let Some((best, far)) = spots
                .iter()
                .map(|s| (*s, gap(s)))
                .reduce(|a, b| if b.1 > a.1 { b } else { a })
            else {
                break;
            };
            if far < MIN_SPACING {
                break;
            }
            chosen.push(best);
        }
        for mut torch in chosen {
            torch.phase = rng.range(0.0, TAU);
            // A spot on a secret door was spread out with like any other
            // wall, so leaving it dark here tells nothing.
            if floor.tile(torch.wall_tile().0, torch.wall_tile().1) == Tile::Wall {
                torches.push(torch);
            }
        }
    }
    torches
}

/// Whether a torch may hang on the wall one `wall` step from room tile
/// `tile`: the tile is plain floor, the wall is solid (a secret door counts
/// as solid), there is no door beside it along the wall, open or shut, and
/// in a room at least `narrow` tiles across it is not tucked into a corner.
fn hangs(floor: &Floor, tile: (u32, u32), wall: (i32, i32), narrow: u32) -> bool {
    let (x, y) = (tile.0 as i32, tile.1 as i32);
    if floor.tile(x, y) != Tile::Floor {
        return false;
    }
    let (wx, wy) = (x + wall.0, y + wall.1);
    if !matches!(floor.tile(wx, wy), Tile::Wall | Tile::SecretDoor) {
        return false;
    }
    // Along the wall, both ways.
    for (ax, ay) in [(-wall.1, wall.0), (wall.1, -wall.0)] {
        let beside = floor.tile(wx + ax, wy + ay);
        if beside == Tile::Door || beside.is_shut_door() {
            return false;
        }
        if narrow >= 3 && !floor.tile(x + ax, y + ay).is_walkable() {
            return false;
        }
    }
    true
}

/// One torch's light this frame: position, colour, radius and facing, as
/// [`Scene::wall_light`] takes them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TorchLight {
    pub position: Vec3,
    pub color: Vec3,
    pub radius: f32,
    pub facing: Vec3,
}

/// The lights of the [`LIT_TORCHES`] torches nearest `camera` at `time`,
/// nearest first, burning `color`, scaled by `brightness` (0 to 1, for fades).
pub fn lights(
    torches: &[Torch],
    color: Vec3,
    camera: Vec3,
    time: f32,
    brightness: f32,
) -> Vec<TorchLight> {
    let mut near: Vec<(f32, &Torch)> = torches
        .iter()
        .filter(|t| !t.out)
        .map(|t| (t.light_pos().distance_squared(camera), t))
        .filter(|(d2, _)| d2.sqrt() < DRAW_DISTANCE + TORCH_RADIUS)
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near.truncate(LIT_TORCHES);
    let brightness = brightness.clamp(0.0, 1.0);
    near.into_iter()
        .map(|(_, t)| {
            let f = t.facing();
            TorchLight {
                position: t.light_pos(),
                color: color * TORCH_INTENSITY * t.flicker(time) * brightness,
                radius: TORCH_RADIUS,
                facing: Vec3::new(f.x, 0.0, f.y),
            }
        })
        .collect()
}

/// Adds the torches near `camera` to `scene`: each sconce, its flame turned
/// to `camera` as it burns ([`crate::fire`]), and the nearest ones' light. `brightness` (0 to 1)
/// dims light and flame alike, for fades.
pub fn draw(
    scene: &mut Scene,
    models: &ModelSet,
    torches: &[Torch],
    color: Vec3,
    camera: Vec3,
    time: f32,
    brightness: f32,
) {
    let brightness = brightness.clamp(0.0, 1.0);
    let sconce = models.id(Model::Sconce);
    for t in torches {
        let at = t.transform();
        if at.transform_point3(SCONCE_FLAME_BASE).distance(camera) > DRAW_DISTANCE {
            continue;
        }
        if t.out {
            scene.draw(models.id(Model::SconceOut), at, Vec3::ONE);
            continue;
        }
        scene.draw(sconce, at, Vec3::ONE);
        // The flame burns as bright as the light it throws.
        let flame = Flame {
            foot: at.transform_point3(SCONCE_FLAME_BASE),
            up: Vec3::Y,
            size: 1.0,
            phase: t.phase,
        };
        let glow = t.flicker(time) * brightness;
        flame.draw(scene, models, Seen::From(camera), time, glow);
    }
    for l in lights(torches, color, camera, time, brightness) {
        scene.wall_light(l.position, l.color, l.radius, l.facing);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::Run;

    /// A spread of floors: shallow, deep, sub-boss and boss floors.
    fn floors() -> Vec<(Floor, u64)> {
        let mut out = Vec::new();
        for seed in 1..=24u64 {
            for depth in [1, 3, 5, 7] {
                out.push((Run::at_depth(seed, depth).generate_floor(), seed));
            }
        }
        out
    }

    #[test]
    fn placement_is_deterministic_and_follows_the_seed() {
        let floor = Run::new(7).generate_floor();
        assert_eq!(place(&floor, 7), place(&floor, 7));
        assert_ne!(place(&floor, 7), place(&floor, 8));
        // Placing torches leaves the floor as it was.
        let before = floor.clone();
        place(&floor, 7);
        assert_eq!(floor, before);
    }

    #[test]
    fn every_torch_hangs_on_a_plain_wall_over_an_open_room_tile() {
        for (floor, seed) in floors() {
            for t in place(&floor, seed) {
                let (x, y) = (t.tile.0 as i32, t.tile.1 as i32);
                assert_eq!(floor.tile(x, y), Tile::Floor, "{t:?}");
                let room = floor
                    .room_at(t.tile.0, t.tile.1)
                    .unwrap_or_else(|| panic!("torch in a corridor: {t:?}"));
                assert!(!room.secret, "torch in a secret room: {t:?}");
                let (wx, wy) = t.wall_tile();
                assert!(STEPS.contains(&t.wall));
                // Never on a door or a secret door: on solid wall.
                assert_eq!(floor.tile(wx, wy), Tile::Wall, "{t:?}");
                // Nor right beside a doorway.
                for (ax, ay) in [(-t.wall.1, t.wall.0), (t.wall.1, -t.wall.0)] {
                    assert_ne!(floor.tile(wx + ax, wy + ay), Tile::Door, "{t:?}");
                }
                assert!((0.0..TAU).contains(&t.phase));
            }
        }
    }

    #[test]
    fn rooms_get_pools_of_light_with_dark_between() {
        let (mut rooms, mut lit, mut total) = (0, 0, 0);
        for (floor, seed) in floors() {
            let torches = place(&floor, seed);
            total += torches.len();
            for (i, room) in floor.rooms.iter().enumerate().filter(|(_, r)| !r.secret) {
                let mine: Vec<&Torch> = torches
                    .iter()
                    .filter(|t| floor.room_index_at(t.tile.0, t.tile.1) == Some(i))
                    .collect();
                rooms += 1;
                lit += usize::from(!mine.is_empty());
                assert!(mine.len() <= MAX_PER_ROOM);
                for a in &mine {
                    for b in &mine {
                        if a != b {
                            assert!(
                                a.mount().distance(b.mount()) >= MIN_SPACING - 1e-3,
                                "crowded in {room:?}"
                            );
                        }
                    }
                }
            }
        }
        // Most rooms are lit and a good share are left dark: about two in
        // five, less the ones that are always lit.
        let share = lit as f32 / rooms as f32;
        assert!((0.55..0.72).contains(&share), "{lit} of {rooms} rooms lit");
        assert!(total >= lit && total <= lit * MAX_PER_ROOM);
    }

    #[test]
    fn the_way_in_and_a_boss_are_never_left_dark() {
        let (mut bosses, mut sub_bosses) = (0, 0);
        for (floor, seed) in floors() {
            let torches = place(&floor, seed);
            let lit = |room: Option<usize>| {
                torches
                    .iter()
                    .any(|t| floor.room_index_at(t.tile.0, t.tile.1) == room)
            };
            let entrance = floor.room_index_at(floor.entrance.0, floor.entrance.1);
            assert!(
                entrance.is_some() && lit(entrance),
                "seed {seed}: {floor:?}"
            );
            for room in [floor.boss_room, floor.sub_boss_room].into_iter().flatten() {
                assert!(lit(Some(room)), "seed {seed} depth {}", floor.depth);
            }
            bosses += usize::from(floor.boss_room.is_some());
            sub_bosses += usize::from(floor.sub_boss_room.is_some());
        }
        assert!(bosses > 0 && sub_bosses > 0);
    }

    #[test]
    fn secret_doors_never_hold_a_torch() {
        let mut checked = 0;
        for (floor, seed) in floors() {
            let secrets = floor.secret_doors();
            if secrets.is_empty() {
                continue;
            }
            checked += 1;
            for t in place(&floor, seed) {
                let (wx, wy) = t.wall_tile();
                assert!(!secrets.contains(&(wx as u32, wy as u32)));
            }
        }
        assert!(checked > 10, "only {checked} floors had a secret door");
    }

    #[test]
    fn a_secret_door_is_spread_around_like_wall() {
        // A face on a secret door is a candidate like any wall (so the
        // torches around it land where they would on plain wall) and is
        // only dropped once chosen. A doorway is not a candidate at all.
        for (floor, _) in floors() {
            for (sx, sy) in floor.secret_doors() {
                let (sx, sy) = (sx as i32, sy as i32);
                for (dx, dy) in STEPS {
                    let (x, y) = (sx - dx, sy - dy);
                    if floor.tile(x, y) != Tile::Floor
                        || floor.room_at(x as u32, y as u32).is_none()
                    {
                        continue;
                    }
                    let room = floor.room_at(x as u32, y as u32).unwrap();
                    let wall_only = {
                        // The same face judged on its own merits, door aside.
                        let along = [(-dy, dx), (dy, -dx)];
                        along.iter().all(|&(ax, ay)| {
                            floor.tile(sx + ax, sy + ay) != Tile::Door
                                && (room.w.min(room.h) < 3
                                    || floor.tile(x + ax, y + ay).is_walkable())
                        })
                    };
                    assert_eq!(
                        hangs(&floor, (x as u32, y as u32), (dx, dy), room.w.min(room.h)),
                        wall_only
                    );
                }
            }
        }
    }

    #[test]
    fn the_nearest_torches_are_lit_and_each_flickers_on_its_own() {
        let floor = Run::new(3).generate_floor();
        let torches = place(&floor, 3);
        assert!(torches.len() > LIT_TORCHES, "{} torches", torches.len());
        let camera = Vec3::new(
            floor.entrance.0 as f32 + 0.5,
            0.62,
            floor.entrance.1 as f32 + 0.5,
        );
        let lit = lights(&torches, TORCH_LIGHT, camera, 1.0, 1.0);
        assert!(lit.len() <= LIT_TORCHES && !lit.is_empty());
        assert!(
            lit.len() + 6 <= engine::MAX_LIGHTS,
            "no room left for bolts"
        );
        let far = |l: &TorchLight| l.position.distance(camera);
        for pair in lit.windows(2) {
            assert!(far(&pair[0]) <= far(&pair[1]));
        }
        // None left out is nearer than the furthest lit.
        let furthest = far(lit.last().unwrap());
        let nearer = torches
            .iter()
            .filter(|t| t.light_pos().distance(camera) < furthest - 1e-4)
            .count();
        assert!(nearer < lit.len());
        for l in &lit {
            assert!(l.color.x > l.color.y && l.color.y > l.color.z, "not warm");
            assert!((l.facing.length() - 1.0).abs() < 1e-5 && l.facing.y == 0.0);
        }

        // Each keeps its own rhythm, and all of them stay near full strength.
        let a = Torch {
            phase: 0.0,
            ..torches[0]
        };
        let b = Torch {
            phase: 2.0,
            ..torches[0]
        };
        assert_ne!(a.flicker(0.5), b.flicker(0.5));
        for i in 0..400 {
            let f = a.flicker(i as f32 * 0.037);
            assert!((0.8..1.2).contains(&f), "{f}");
        }

        // A fade to black puts them out.
        assert!(
            lights(&torches, TORCH_LIGHT, camera, 1.0, 0.0)
                .iter()
                .all(|l| l.color == Vec3::ZERO)
        );
    }

    #[test]
    fn a_torch_hangs_on_its_wall_facing_the_room() {
        let t = Torch {
            tile: (4, 6),
            wall: (0, -1),
            phase: 0.0,
            out: false,
        };
        // On the north face of tile (4, 6), facing south into the room.
        assert_eq!(t.mount(), Vec2::new(4.5, 6.0));
        assert_eq!(t.facing(), Vec2::new(0.0, 1.0));
        let m = t.transform();
        let out = m.transform_vector3(Vec3::NEG_Z);
        assert!((out - Vec3::Z).length() < 1e-5, "{out}");
        // The flame is off the wall, in the room, below the ceiling.
        let flame = m.transform_point3(SCONCE_FLAME_BASE);
        assert!(flame.z > 6.1 && flame.z < 6.4, "{flame}");
        assert!(flame.y > 0.9 && flame.y < crate::floor_mesh::WALL_HEIGHT - 0.25);
        let light = t.light_pos();
        assert!(light.z > 6.0 && light.z - 6.0 < engine::scene::WALL_LIGHT_BEHIND);
    }
}
