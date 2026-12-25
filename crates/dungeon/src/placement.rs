//! Where enemies, chests, the sub-boss and the boss go on a finished layout.
//! The sub-boss or boss is placed first, so that everything after can keep
//! clear of it: nothing else hostile goes in a sub-boss's room or within
//! [`SUB_BOSS_CLEARANCE`] of it. See [`crate::Spawn`] for the rules every
//! floor keeps.

use std::cmp::Reverse;
use std::collections::VecDeque;

use crate::generator::{RING, Rng, ring_is_one_run};
use crate::{Floor, FloorKind, Room, SAFE_DISTANCE, SUB_BOSS_CLEARANCE, Spawn, SpawnKind, Tile};

const NONE: u32 = u32::MAX;
const DIRS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

/// One ordinary room in this many gets a chest.
const CHEST_ONE_IN: u32 = 5;
/// One room in this many that could hold enemies is left empty.
const EMPTY_ROOM_ONE_IN: u32 = 4;
/// Enemies per thousand floor tiles of a room at depth 1...
const ENEMY_DENSITY_BASE: u32 = 25;
/// ...plus this many per floor deeper...
const ENEMY_DENSITY_PER_DEPTH: u32 = 2;
/// ...counting at most this many floors (so density tops out at depth 61).
const ENEMY_DENSITY_DEPTH_CAP: u32 = 60;
/// Chests in every secret room.
const SECRET_CHESTS: u32 = 2;
/// Chests in every vault: one of the floor's own, kept behind the gate.
const VAULT_CHESTS: u32 = 1;
/// This many secret rooms in a hundred have an elite waiting inside.
const SECRET_ELITE_PERCENT: u32 = 40;

/// Enemies per thousand room tiles at `depth`.
pub(crate) fn enemy_density(depth: u32) -> u32 {
    ENEMY_DENSITY_BASE + ENEMY_DENSITY_PER_DEPTH * (depth.max(1) - 1).min(ENEMY_DENSITY_DEPTH_CAP)
}

/// Places every spawn on `floor`, whose entrance is in `rooms[entrance_room]`.
/// Returns the spawns and, on a sub-boss floor, the sub-boss's room.
pub(crate) fn place(
    floor: &Floor,
    rng: &mut Rng,
    entrance_room: usize,
) -> (Vec<Spawn>, Option<usize>) {
    let mut p = Placer::new(floor, rng, entrance_room);
    match floor.kind {
        FloorKind::Boss => p.place_boss(),
        FloorKind::SubBoss => p.place_sub_boss(),
        FloorKind::Normal | FloorKind::Town => {}
    }
    p.place_chests();
    p.place_enemies();
    // Last, so the rest of the floor is as it would be without them.
    p.place_secret_elites();
    (p.spawns, p.sub_boss_room)
}

struct Placer<'a> {
    f: &'a Floor,
    rng: &'a mut Rng,
    entrance_room: usize,
    /// Where the sub-boss stands and in which room, once it is placed.
    sub_boss: Option<(u32, u32)>,
    sub_boss_room: Option<usize>,
    /// Walking distance from the entrance; `NONE` if unreachable (secret rooms).
    dist: Vec<u32>,
    taken: Vec<bool>,
    chest: Vec<bool>,
    spawns: Vec<Spawn>,
}

impl<'a> Placer<'a> {
    fn new(f: &'a Floor, rng: &'a mut Rng, entrance_room: usize) -> Self {
        let n = f.tiles().len();
        Self {
            dist: walk_distances(f, f.entrance),
            f,
            rng,
            entrance_room,
            sub_boss: None,
            sub_boss_room: None,
            taken: vec![false; n],
            chest: vec![false; n],
            spawns: Vec::new(),
        }
    }

    fn idx(&self, x: u32, y: u32) -> usize {
        (y * self.f.width + x) as usize
    }

    /// A free plain floor tile, not the entrance, not beside a doorway and
    /// not where someone must stand to pull a lever or open a barred door.
    /// The caller makes sure it is inside a room.
    fn free(&self, x: u32, y: u32) -> bool {
        self.f.tile(x as i32, y as i32) == Tile::Floor
            && (x, y) != self.f.entrance
            && !self.taken[self.idx(x, y)]
            && !DIRS
                .iter()
                .any(|&(dx, dy)| self.f.tile(x as i32 + dx, y as i32 + dy).is_doorway())
            && !self.f.gates.iter().any(|g| g.lever.at == (x, y))
            && !self.f.barred.iter().any(|b| b.from == (x, y))
    }

    /// Whether a hostile spawn may stand on `(x, y)` in room `room`.
    fn hostile_ok(&self, room: usize, x: u32, y: u32) -> bool {
        let d = self.dist[self.idx(x, y)];
        room != self.entrance_room
            && !self.f.rooms[room].secret
            && self.free(x, y)
            && clear_of(self.sub_boss, x, y)
            && d != NONE
            && d >= SAFE_DISTANCE
    }

    /// Whether `(x, y)` can be walked (or would be, once every door on the
    /// floor is found and opened) and isn't a chest.
    fn passable(&self, x: i32, y: i32) -> bool {
        let t = self.f.tile(x, y);
        (t.is_walkable() || t.is_doorway()) && !self.chest[self.idx(x as u32, y as u32)]
    }

    /// Whether a chest on `(x, y)` keeps all passable tiles connected.
    fn chest_safe(&self, x: u32, y: u32) -> bool {
        let open = RING.map(|(dx, dy)| self.passable(x as i32 + dx, y as i32 + dy));
        ring_is_one_run(&open)
    }

    fn add(&mut self, x: u32, y: u32, kind: SpawnKind) {
        let i = self.idx(x, y);
        self.taken[i] = true;
        if kind.blocks_movement() {
            self.chest[i] = true;
        }
        self.spawns.push(Spawn { x, y, kind });
    }

    /// The tile of room `room` passing `ok` closest to the room's centre.
    fn nearest_centre(
        &self,
        room: usize,
        ok: impl Fn(&Self, u32, u32) -> bool,
    ) -> Option<(u32, u32)> {
        let r = self.f.rooms[room];
        let (cx, cy) = r.center();
        room_tiles(&r)
            .filter(|&(x, y)| ok(self, x, y))
            .min_by_key(|&(x, y)| (x.abs_diff(cx) + y.abs_diff(cy), y, x))
    }

    fn place_boss(&mut self) {
        let Some(room) = self.f.boss_room else { return };
        let spot = self
            .nearest_centre(room, |p, x, y| p.hostile_ok(room, x, y))
            // Never expected; an arena always has a free middle tile.
            .or_else(|| self.nearest_centre(room, |p, x, y| p.free(x, y)));
        if let Some((x, y)) = spot {
            self.add(x, y, SpawnKind::Boss);
        }
    }

    /// Prefers the larger rooms among the farther half from the entrance,
    /// then the rest of that half, then the nearer half.
    fn place_sub_boss(&mut self) {
        let f = self.f;
        let mut rooms: Vec<(u32, u32, usize)> = (0..f.rooms.len())
            .filter(|&i| i != self.entrance_room && !f.rooms[i].secret)
            .map(|i| {
                let r = &f.rooms[i];
                let (x, y) = r.center();
                (self.dist[self.idx(x, y)], r.w * r.h, i)
            })
            .filter(|&(d, _, _)| d != NONE)
            .collect();
        rooms.sort_by_key(|&(d, a, i)| (Reverse(d), Reverse(a), i));
        let half = rooms.len().div_ceil(2);
        rooms[..half].sort_by_key(|&(d, a, i)| (Reverse(a), Reverse(d), i));
        if half > 0 {
            // A little variety: either of the two largest far rooms.
            let pick = self.rng.index(half.min(2));
            rooms.swap(0, pick);
        }
        for (_, _, room) in rooms {
            if let Some((x, y)) = self.nearest_centre(room, |p, x, y| p.hostile_ok(room, x, y)) {
                self.add(x, y, SpawnKind::SubBoss);
                self.sub_boss = Some((x, y));
                self.sub_boss_room = Some(room);
                return;
            }
        }
    }

    /// How many chests each room gets, and then the chests. A vault's is
    /// one of the floor's ordinary chests kept behind a gate, not one more:
    /// for each vault, one room that would have had a chest goes without,
    /// while there is one.
    fn place_chests(&mut self) {
        let f = self.f;
        let vault = |room: usize| f.gates.iter().any(|g| g.vault == Some(room));
        let mut counts: Vec<u32> = (0..f.rooms.len())
            .map(|room| {
                if f.rooms[room].secret {
                    SECRET_CHESTS
                } else if vault(room) {
                    VAULT_CHESTS
                } else {
                    u32::from(self.rng.range(1, CHEST_ONE_IN) == 1)
                }
            })
            .collect();
        for _ in 0..(0..f.rooms.len()).filter(|&room| vault(room)).count() {
            let with: Vec<usize> = (0..f.rooms.len())
                .filter(|&room| !f.rooms[room].secret && !vault(room) && counts[room] > 0)
                .collect();
            if with.is_empty() {
                break;
            }
            counts[with[self.rng.index(with.len())]] -= 1;
        }
        for (room, count) in counts.into_iter().enumerate() {
            let r = f.rooms[room];
            for _ in 0..count {
                self.place_chest(&r);
            }
        }
    }

    /// One chest in `r`, in a corner if it can, else against a wall, else
    /// anywhere, never where it would cut a way through.
    fn place_chest(&mut self, r: &Room) {
        let mut best: Vec<(u32, u32)> = Vec::new();
        let mut best_walls = 0;
        for (x, y) in room_tiles(r) {
            if !self.free(x, y) || !self.chest_safe(x, y) {
                continue;
            }
            let walls = DIRS
                .iter()
                .filter(|&&(dx, dy)| self.f.tile(x as i32 + dx, y as i32 + dy) == Tile::Wall)
                .count();
            if best.is_empty() || walls > best_walls {
                best.clear();
                best_walls = walls;
            }
            if walls == best_walls {
                best.push((x, y));
            }
        }
        if !best.is_empty() {
            let (x, y) = best[self.rng.index(best.len())];
            self.add(x, y, SpawnKind::Chest);
        }
    }

    fn place_enemies(&mut self) {
        let density = enemy_density(self.f.depth);
        for room in 0..self.f.rooms.len() {
            let r = self.f.rooms[room];
            if r.secret
                || room == self.entrance_room
                || Some(room) == self.f.boss_room
                || Some(room) == self.sub_boss_room
            {
                continue;
            }
            if self.rng.range(1, EMPTY_ROOM_ONE_IN) == 1 {
                continue;
            }
            let area = r.w * r.h;
            // Rounded at random, so small rooms sometimes get one.
            let want = (area * density + self.rng.range(0, 999)) / 1000;
            let mut spots: Vec<(u32, u32)> = room_tiles(&r)
                .filter(|&(x, y)| self.hostile_ok(room, x, y))
                .collect();
            self.rng.shuffle(&mut spots);
            for &(x, y) in spots.iter().take(want as usize) {
                self.add(x, y, SpawnKind::Enemy);
            }
        }
    }

    /// An elite in some of the secret rooms, as near the middle as it can
    /// stand clear of a sub-boss, and none where it cannot. Sealed in until
    /// the door is found, so it may be any distance from the entrance.
    fn place_secret_elites(&mut self) {
        for room in 0..self.f.rooms.len() {
            if !self.f.rooms[room].secret {
                continue;
            }
            if self.rng.range(1, 100) > SECRET_ELITE_PERCENT {
                continue;
            }
            let spot =
                self.nearest_centre(room, |p, x, y| p.free(x, y) && clear_of(p.sub_boss, x, y));
            if let Some((x, y)) = spot {
                self.add(x, y, SpawnKind::Elite);
            }
        }
    }
}

/// Whether `(x, y)` is at least [`SUB_BOSS_CLEARANCE`] from the sub-boss's
/// tile. Anywhere is, on a floor without one.
fn clear_of(sub_boss: Option<(u32, u32)>, x: u32, y: u32) -> bool {
    sub_boss.is_none_or(|(bx, by)| {
        x.abs_diff(bx).pow(2) + y.abs_diff(by).pow(2) >= SUB_BOSS_CLEARANCE.pow(2)
    })
}

/// The tiles of the room round `(x, y)` where another hostile spawn could
/// stand, nearest first; none in the sub-boss's room, nor any too near it
/// next door. See [`Floor::prowl`].
pub(crate) fn prowl(f: &Floor, (x, y): (u32, u32)) -> Vec<(u32, u32)> {
    let Some(r) = f.room_at(x, y).filter(|r| !r.secret) else {
        return Vec::new();
    };
    if r.contains(f.entrance.0, f.entrance.1) {
        return Vec::new();
    }
    let sub_boss = f.spawns_of(SpawnKind::SubBoss).next().map(|s| (s.x, s.y));
    if sub_boss.is_some_and(|(bx, by)| r.contains(bx, by)) {
        return Vec::new();
    }
    let dist = walk_distances(f, f.entrance);
    let mut tiles: Vec<(u32, u32)> = room_tiles(r)
        .filter(|&(tx, ty)| {
            let steps = dist[(ty * f.width + tx) as usize];
            f.tile(tx as i32, ty as i32) == Tile::Floor
                && f.spawn_at(tx, ty).is_none()
                && clear_of(sub_boss, tx, ty)
                && steps != NONE
                && steps >= SAFE_DISTANCE
                && !DIRS
                    .iter()
                    .any(|&(dx, dy)| f.tile(tx as i32 + dx, ty as i32 + dy).is_doorway())
        })
        .collect();
    tiles.sort_by_key(|&(tx, ty)| (tx.abs_diff(x).pow(2) + ty.abs_diff(y).pow(2), ty, tx));
    tiles
}

fn room_tiles(r: &Room) -> impl Iterator<Item = (u32, u32)> + use<> {
    let r = *r;
    (r.y..r.y + r.h).flat_map(move |y| (r.x..r.x + r.w).map(move |x| (x, y)))
}

/// Walking distance from `start` over walkable tiles; `NONE` if unreachable.
fn walk_distances(f: &Floor, start: (u32, u32)) -> Vec<u32> {
    let w = f.width;
    let mut dist = vec![NONE; f.tiles().len()];
    if !f.tile(start.0 as i32, start.1 as i32).is_walkable() {
        return dist;
    }
    dist[(start.1 * w + start.0) as usize] = 0;
    let mut queue = VecDeque::from([start]);
    while let Some((x, y)) = queue.pop_front() {
        let d = dist[(y * w + x) as usize];
        for (dx, dy) in DIRS {
            let (nx, ny) = (x as i32 + dx, y as i32 + dy);
            if f.tile(nx, ny).is_walkable() {
                let i = (ny as u32 * w + nx as u32) as usize;
                if dist[i] == NONE {
                    dist[i] = d + 1;
                    queue.push_back((nx as u32, ny as u32));
                }
            }
        }
    }
    dist
}
