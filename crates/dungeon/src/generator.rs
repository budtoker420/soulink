//! The floor generator behind [`crate::generate`]. See the crate docs for the
//! outline of the algorithm.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::{
    Floor, FloorKind, GenParams, MAX_FLOOR_SIZE, MIN_FLOOR_SIZE, Room, Tile, floor_kind, placement,
    works::Works,
};

/// Minimum distance between two rooms' floors along at least one axis:
/// wall ring, a free lane for corridors, wall ring.
const ROOM_GAP: u32 = 3;
/// Smallest room side.
const MIN_ROOM_SIDE: u32 = 3;
/// Cap on room count, so the largest floors stay quick to build.
const MAX_ROOMS: usize = 400;
/// Marks "no tile" / "no state" in index arrays.
const NONE: u32 = u32::MAX;

/// Up, right, down, left. `(d + 2) % 4` is the opposite of `d`.
const DIRS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

/// The eight neighbours of a tile in order around it, starting north and
/// going clockwise. Each is orthogonally adjacent to the next.
pub(crate) const RING: [(i32, i32); 8] = [
    (0, -1),
    (1, -1),
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
];

/// Whether the open tiles around a tile (in [`RING`] order) form at most one
/// unbroken run, or the whole ring. If so, closing the middle tile can't
/// disconnect its open neighbours from each other: they still reach each
/// other around the ring, every step orthogonal. With one run the closed
/// ring tiles are also one run, so closing it can't join two walls either.
pub(crate) fn ring_is_one_run(open: &[bool; 8]) -> bool {
    (0..8).filter(|&i| open[i] && !open[(i + 7) % 8]).count() <= 1
}

/// Corridor routing costs.
const COST_NEW: u32 = 5;
const COST_REUSE: u32 = 3;
const COST_TURN: u32 = 4;
const COST_BESIDE_CORRIDOR: u32 = 6;

/// SplitMix64's output function: a strong 64-bit mixer.
fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// SplitMix64. Tiny, fast, and fully specified here, so floors never change
/// with a dependency's version.
pub(crate) struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        mix(self.0)
    }

    /// Uniform in `lo..=hi`; `lo` if the range is empty.
    pub(crate) fn range(&mut self, lo: u32, hi: u32) -> u32 {
        if hi <= lo {
            return lo;
        }
        let span = u128::from(hi - lo) + 1;
        lo + ((u128::from(self.next_u64()) * span) >> 64) as u32
    }

    /// Uniform index into a slice of length `len` (which must be non-zero).
    pub(crate) fn index(&mut self, len: usize) -> usize {
        self.range(0, len.saturating_sub(1) as u32) as usize
    }

    /// A stream of its own, split off this one without drawing from it:
    /// what draws from the new one leaves the rest of the floor as it was.
    pub(crate) fn fork(&self, salt: u64) -> Rng {
        Rng(mix(self.0 ^ mix(salt)))
    }

    pub(crate) fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = self.range(0, i as u32) as usize;
            v.swap(i, j);
        }
    }
}

/// A place a door could go: the wall tile itself, the rock tile just outside
/// it where a corridor would start, and the direction pointing outwards.
#[derive(Clone, Copy)]
struct DoorSpot {
    door: u32,
    outside: u32,
    out_dir: usize,
}

/// The way into a secret room: the tiles of the passage dug from outside
/// the room's own doorway (`spot`) to the secret door, in that order, and
/// the secret door. With no passage the secret door is the room's own.
struct Hidden {
    passage: Vec<u32>,
    secret: u32,
    spot: DoorSpot,
}

fn apart(a: &Room, b: &Room) -> bool {
    a.x + a.w + ROOM_GAP <= b.x
        || b.x + b.w + ROOM_GAP <= a.x
        || a.y + a.h + ROOM_GAP <= b.y
        || b.y + b.h + ROOM_GAP <= a.y
}

fn center_distance(a: &Room, b: &Room) -> u32 {
    let (ax, ay) = a.center();
    let (bx, by) = b.center();
    ax.abs_diff(bx) + ay.abs_diff(by)
}

struct Builder {
    w: u32,
    h: u32,
    tiles: Vec<Tile>,
    /// Border, room floors and room wall rings: everything corridors may not
    /// pass through.
    blocked: Vec<bool>,
    /// Open ground behind a secret door: secret rooms and the passages to
    /// them.
    hidden: Vec<bool>,
    rng: Rng,
    /// Search generation; bumping it invalidates the scratch arrays below.
    search: u32,
    /// Per tile: equals `search` when the tile is a goal of the current search.
    goal_mark: Vec<u32>,
    /// Per tile: the door tile to open when the search ends there, or `NONE`.
    goal_door: Vec<u32>,
    /// Per (tile, heading) state: equals `search` when `cost`/`prev` are valid.
    seen: Vec<u32>,
    cost: Vec<u32>,
    prev: Vec<u32>,
}

impl Builder {
    fn new(w: u32, h: u32, rng: Rng) -> Self {
        let n = (w * h) as usize;
        let mut blocked = vec![false; n];
        for y in 0..h {
            for x in 0..w {
                if x == 0 || y == 0 || x == w - 1 || y == h - 1 {
                    blocked[(y * w + x) as usize] = true;
                }
            }
        }
        Self {
            w,
            h,
            tiles: vec![Tile::Wall; n],
            blocked,
            hidden: vec![false; n],
            rng,
            search: 0,
            goal_mark: vec![0; n],
            goal_door: vec![NONE; n],
            seen: vec![0; n * 4],
            cost: vec![0; n * 4],
            prev: vec![NONE; n * 4],
        }
    }

    fn idx(&self, x: u32, y: u32) -> u32 {
        y * self.w + x
    }

    fn step(&self, t: u32, dir: usize) -> Option<u32> {
        let x = (t % self.w) as i32 + DIRS[dir].0;
        let y = (t / self.w) as i32 + DIRS[dir].1;
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 {
            None
        } else {
            Some(y as u32 * self.w + x as u32)
        }
    }

    fn tile(&self, t: u32) -> Tile {
        self.tiles[t as usize]
    }

    fn set(&mut self, t: u32, tile: Tile) {
        self.tiles[t as usize] = tile;
    }

    /// A carved corridor tile (room floors are blocked, so never count).
    fn is_corridor(&self, t: u32) -> bool {
        !self.blocked[t as usize] && self.tile(t) == Tile::Floor
    }

    /// A corridor tile anyone can walk to: not one of a hidden passage.
    fn is_open_corridor(&self, t: u32) -> bool {
        self.is_corridor(t) && !self.hidden[t as usize]
    }

    /// Whether the tiles either side of `t`, across heading `d`, are both
    /// solid rock: what a doorway needs to sit in a wall line.
    fn walled_across(&self, t: u32, d: usize) -> bool {
        [(d + 1) % 4, (d + 3) % 4].iter().all(|&side| {
            self.step(t, side)
                .is_some_and(|n| self.tile(n) == Tile::Wall)
        })
    }

    /// Free rock with nothing but rock on all four sides: what a hidden
    /// passage is dug through, so that it touches open ground nowhere.
    fn is_deep_rock(&self, t: u32) -> bool {
        !self.blocked[t as usize]
            && self.tile(t) == Tile::Wall
            && (0..4).all(|d| self.step(t, d).is_some_and(|n| self.tile(n) == Tile::Wall))
    }

    // ---- rooms ------------------------------------------------------------

    /// Longest side of an ordinary room on this floor. `w, h >= 12`, so it is
    /// at most `w - 4`: no room spans the floor.
    fn max_side(&self) -> u32 {
        (self.w.min(self.h) / 4 + 1).clamp(MIN_ROOM_SIDE, 12)
    }

    /// Sides of a boss arena for layout attempt `attempt`: half again the
    /// longest ordinary room side (at most 18), shrinking to that side by the
    /// last attempt so cramped floors still fit. Never smaller than any
    /// ordinary room, and never more than two fifths of the floor.
    fn arena_size(&mut self, attempt: u32) -> (u32, u32) {
        let max_side = self.max_side();
        let big = (max_side + max_side / 2).clamp(max_side, 18);
        let last = ATTEMPTS - 1;
        let side = big - (big - max_side) * attempt.min(last) / last;
        let short = self.rng.range((side * 3 / 4).max(max_side), side);
        let (a, b) = if self.rng.range(0, 1) == 0 {
            (side, short)
        } else {
            (short, side)
        };
        let cap = |n: u32| ((n - 2) * 2 / 5).max(MIN_ROOM_SIDE);
        (a.min(cap(self.w)), b.min(cap(self.h)))
    }

    /// Scatters rooms at random, or with `pack` just packs two minimum rooms
    /// into the top-left, which always fits and always connects. With
    /// `arena`, a room of that size is placed first, so it is `rooms[0]`.
    fn place_rooms(&mut self, depth: u32, pack: bool, arena: Option<(u32, u32)>) -> Vec<Room> {
        let (w, h) = (self.w, self.h);
        let area = (w - 2) * (h - 2);
        let max_side = self.max_side();
        let extra = (depth.min(17) - 1) / 2;
        let target = ((area / 130 + extra) as usize).clamp(2, MAX_ROOMS);
        let mut rooms: Vec<Room> = Vec::new();
        if let Some((aw, ah)) = arena.filter(|_| !pack) {
            rooms.push(Room {
                x: self.rng.range(1, w - 1 - aw),
                y: self.rng.range(1, h - 1 - ah),
                w: aw,
                h: ah,
                secret: false,
            });
        }
        let attempts = if pack { 0 } else { target * 40 };
        for _ in 0..attempts {
            if rooms.len() >= target {
                break;
            }
            let rw = self.rng.range(MIN_ROOM_SIDE, max_side);
            let rh = self.rng.range(MIN_ROOM_SIDE, max_side);
            let room = Room {
                x: self.rng.range(1, w - 1 - rw),
                y: self.rng.range(1, h - 1 - rh),
                w: rw,
                h: rh,
                secret: false,
            };
            if rooms.iter().all(|o| apart(o, &room)) {
                rooms.push(room);
            }
        }
        // Unlucky scatter (or `pack`): add minimum rooms in reading order.
        // On an empty floor of the minimum size this gives two side by side.
        let s = MIN_ROOM_SIDE;
        let mut y = 1;
        while rooms.len() < 2 && y + s < h {
            let mut x = 1;
            while rooms.len() < 2 && x + s < w {
                let room = Room {
                    x,
                    y,
                    w: s,
                    h: s,
                    secret: false,
                };
                if rooms.iter().all(|o| apart(o, &room)) {
                    rooms.push(room);
                }
                x += 1;
            }
            y += 1;
        }
        rooms
    }

    /// Flags a few of the smaller rooms as secret, always leaving at least two
    /// ordinary rooms for the entrance and the stairs. With `keep_first`,
    /// `rooms[0]` (a boss arena) is never chosen.
    fn choose_secrets(&mut self, rooms: &mut [Room], depth: u32, keep_first: bool) {
        let area = (self.w - 2) * (self.h - 2);
        let want = (1 + area / 3000 + (depth.min(13) - 1) / 4).min(4) as usize;
        let want = want.min(rooms.len().saturating_sub(2));
        if want == 0 {
            return;
        }
        let mut order: Vec<usize> = (usize::from(keep_first)..rooms.len()).collect();
        order.sort_by_key(|&i| (rooms[i].w * rooms[i].h, i));
        order.truncate((want * 2).min(rooms.len()));
        self.rng.shuffle(&mut order);
        for &i in order.iter().take(want) {
            rooms[i].secret = true;
        }
    }

    fn block_room(&mut self, r: &Room) {
        for y in r.y - 1..=r.y + r.h {
            for x in r.x - 1..=r.x + r.w {
                let i = self.idx(x, y) as usize;
                self.blocked[i] = true;
            }
        }
    }

    fn fill_room(&mut self, r: &Room, tile: Tile) {
        for y in r.y..r.y + r.h {
            for x in r.x..r.x + r.w {
                let i = self.idx(x, y);
                self.set(i, tile);
            }
        }
    }

    /// Wall tiles of `r` that could take a door: not a corner, with free rock
    /// outside, and not right beside another door in the same wall (so every
    /// door keeps wall on both sides). Existing doors are included only if
    /// `reuse` is set.
    fn door_spots(&self, r: &Room, reuse: bool) -> Vec<DoorSpot> {
        let mut spots = Vec::new();
        let mut consider = |door: (u32, u32), outside: (i64, i64), out_dir: usize| {
            let (ox, oy) = outside;
            if ox < 0 || oy < 0 || ox >= i64::from(self.w) || oy >= i64::from(self.h) {
                return;
            }
            let outside = self.idx(ox as u32, oy as u32);
            if self.blocked[outside as usize] {
                return;
            }
            let door = self.idx(door.0, door.1);
            let ok = match self.tile(door) {
                Tile::Door => reuse,
                Tile::Wall => {
                    // Neighbours along the wall line.
                    let along = [(out_dir + 1) % 4, (out_dir + 3) % 4];
                    along.iter().all(|&d| {
                        self.step(door, d)
                            .is_some_and(|n| !self.tile(n).is_doorway())
                    })
                }
                _ => false,
            };
            if ok {
                spots.push(DoorSpot {
                    door,
                    outside,
                    out_dir,
                });
            }
        };
        let (x0, y0) = (i64::from(r.x), i64::from(r.y));
        let (x1, y1) = (i64::from(r.x + r.w), i64::from(r.y + r.h));
        for x in r.x..r.x + r.w {
            consider((x, r.y - 1), (i64::from(x), y0 - 2), 0);
            consider((x, r.y + r.h), (i64::from(x), y1 + 1), 2);
        }
        for y in r.y..r.y + r.h {
            consider((r.x - 1, y), (x0 - 2, i64::from(y)), 3);
            consider((r.x + r.w, y), (x1 + 1, i64::from(y)), 1);
        }
        spots
    }

    // ---- corridor routing -------------------------------------------------

    /// Starts a new search: clears all goals.
    fn begin_search(&mut self) {
        self.search = self.search.wrapping_add(1);
        if self.search == 0 {
            // Wrapped: stale marks could alias the new generation.
            self.goal_mark.fill(0);
            self.seen.fill(0);
            self.search = 1;
        }
    }

    fn add_goal(&mut self, tile: u32, door: u32) {
        let t = tile as usize;
        if self.goal_mark[t] != self.search {
            self.goal_mark[t] = self.search;
            self.goal_door[t] = door;
        }
    }

    fn step_cost(&self, from: u32, to: u32, turn: bool, reuse: bool) -> u32 {
        let carved = self.is_corridor(to);
        let mut c = if carved && reuse {
            COST_REUSE
        } else {
            COST_NEW
        };
        // Discourage digging alongside an existing corridor (2-wide halls).
        if !carved
            && (0..4).any(|d| {
                self.step(to, d)
                    .is_some_and(|n| n != from && self.is_corridor(n))
            })
        {
            c += COST_BESIDE_CORRIDOR;
        }
        if turn {
            c += COST_TURN;
        }
        c
    }

    /// Cheapest corridor from any source to any goal of the current search,
    /// through unblocked tiles. Sources are `(tile, heading, starting cost)`.
    /// Returns the tiles from source to goal, inclusive.
    fn route(&mut self, sources: &[(u32, usize, u32)], reuse: bool) -> Option<Vec<u32>> {
        let generation = self.search;
        let mut heap = BinaryHeap::new();
        for &(t, d, c) in sources {
            if self.blocked[t as usize] {
                continue;
            }
            let s = t as usize * 4 + d;
            if self.seen[s] != generation || c < self.cost[s] {
                self.seen[s] = generation;
                self.cost[s] = c;
                self.prev[s] = NONE;
                heap.push(Reverse((c, s as u32)));
            }
        }
        while let Some(Reverse((c, s))) = heap.pop() {
            let su = s as usize;
            if self.cost[su] != c {
                continue; // stale entry
            }
            let (t, d) = (s / 4, su % 4);
            if self.goal_mark[t as usize] == generation {
                let mut path = Vec::new();
                let mut cur = s;
                while cur != NONE {
                    path.push(cur / 4);
                    cur = self.prev[cur as usize];
                }
                path.reverse();
                return Some(path);
            }
            for nd in 0..4 {
                if nd == (d + 2) % 4 {
                    continue;
                }
                let Some(nt) = self.step(t, nd) else { continue };
                if self.blocked[nt as usize] {
                    continue;
                }
                let nc = c + self.step_cost(t, nt, nd != d, reuse);
                let ns = nt as usize * 4 + nd;
                if self.seen[ns] != generation || nc < self.cost[ns] {
                    self.seen[ns] = generation;
                    self.cost[ns] = nc;
                    self.prev[ns] = s;
                    heap.push(Reverse((nc, ns as u32)));
                }
            }
        }
        None
    }

    /// Routes from `from`'s door spots to the current goals, then carves the
    /// corridor, opens the goal's door if it has one, and returns the source
    /// spot used. Goals must already be set.
    fn dig_from(&mut self, from: &[DoorSpot], reuse: bool) -> Option<DoorSpot> {
        let sources: Vec<(u32, usize, u32)> = from
            .iter()
            .map(|s| (s.outside, s.out_dir, self.rng.range(0, 3)))
            .collect();
        let path = self.route(&sources, reuse)?;
        let (first, last) = (path[0], path[path.len() - 1]);
        let spot = *from.iter().find(|s| s.outside == first)?;
        for &t in &path {
            self.set(t, Tile::Floor);
        }
        let goal_door = self.goal_door[last as usize];
        if goal_door != NONE {
            self.set(goal_door, Tile::Door);
        }
        Some(spot)
    }

    /// Digs a corridor joining rooms `a` and `b`, with a door into each.
    /// With `reuse`, existing doors and corridors are preferred; without, both
    /// doors are new, which is what makes a loop.
    fn connect(&mut self, a: &Room, b: &Room, reuse: bool) -> bool {
        let from = self.door_spots(a, reuse);
        let to = self.door_spots(b, reuse);
        if from.is_empty() || to.is_empty() {
            return false;
        }
        self.begin_search();
        for s in &to {
            self.add_goal(s.outside, s.door);
        }
        match self.dig_from(&from, reuse) {
            Some(spot) => {
                self.set(spot.door, Tile::Door);
                true
            }
            None => false,
        }
    }

    /// Joins secret room `s` to the rest of the floor through one secret
    /// door, set where the way in leaves open ground: in the side of a
    /// corridor, or in the wall of an ordinary room in `open`. From outside
    /// it is a stretch of wall like any other, with no passage leading up
    /// to it. Whatever is dug between it and the room is hidden behind it
    /// and touches open ground nowhere else. A room with a corridor right
    /// outside its own wall has the secret door in that wall.
    fn attach_secret(&mut self, s: &Room, open: &[Room]) -> bool {
        let from = self.door_spots(s, false);
        // The rock tile outside each place an ordinary room could take a
        // new door, and that door.
        let mut walls: Vec<(u32, u32)> = Vec::new();
        for r in open {
            for spot in self.door_spots(r, false) {
                if self.tile(spot.door) == Tile::Wall {
                    walls.push((spot.outside, spot.door));
                }
            }
        }
        walls.sort_unstable();
        let Some(way) = self.route_hidden(&from, &walls) else {
            return false;
        };
        for &t in &way.passage {
            self.set(t, Tile::Floor);
            self.hidden[t as usize] = true;
        }
        self.set(way.secret, Tile::SecretDoor);
        if way.secret != way.spot.door {
            // The room's own doorway, at the far end of the passage.
            self.set(way.spot.door, Tile::Door);
            self.hidden[way.spot.door as usize] = true;
        }
        self.fill_room(s, Tile::Floor);
        for y in s.y..s.y + s.h {
            for x in s.x..s.x + s.w {
                let i = self.idx(x, y) as usize;
                self.hidden[i] = true;
            }
        }
        true
    }

    /// The cheapest way from one of `from`, the door spots of a secret
    /// room, to open ground: through deep rock ([`Builder::is_deep_rock`])
    /// to a tile that can be the secret door. That is the rock tile
    /// straight ahead with an open corridor beyond it and rock either
    /// side, or the wall of an ordinary room (`walls`: the tile outside
    /// it, and it), or the secret room's own wall where a corridor already
    /// runs past it.
    fn route_hidden(&mut self, from: &[DoorSpot], walls: &[(u32, u32)]) -> Option<Hidden> {
        self.begin_search();
        let generation = self.search;
        let mut heap = BinaryHeap::new();
        // A corridor right outside: the room's own wall is the door.
        let mut beside: Vec<DoorSpot> = Vec::new();
        for spot in from {
            if self.is_open_corridor(spot.outside) {
                beside.push(*spot);
            } else if self.is_deep_rock(spot.outside) {
                let c = self.rng.range(0, 3);
                let st = spot.outside as usize * 4 + spot.out_dir;
                if self.seen[st] != generation || c < self.cost[st] {
                    self.seen[st] = generation;
                    self.cost[st] = c;
                    self.prev[st] = NONE;
                    heap.push(Reverse((c, st as u32)));
                }
            }
        }
        if !beside.is_empty() {
            let spot = beside[self.rng.index(beside.len())];
            return Some(Hidden {
                passage: Vec::new(),
                secret: spot.door,
                spot,
            });
        }
        while let Some(Reverse((c, st))) = heap.pop() {
            let su = st as usize;
            if self.cost[su] != c {
                continue; // stale entry
            }
            let (t, d) = (st / 4, su % 4);
            // Where the passage can end: an ordinary room's wall beside
            // it, or the side of a corridor straight ahead.
            let wall = walls
                .binary_search_by_key(&t, |&(outside, _)| outside)
                .ok()
                .map(|i| walls[i].1);
            let ahead = self.step(t, d).filter(|&n| {
                !self.blocked[n as usize]
                    && self.tile(n) == Tile::Wall
                    && self.walled_across(n, d)
                    && self
                        .step(n, d)
                        .is_some_and(|beyond| self.is_open_corridor(beyond))
            });
            if let Some(secret) = wall.or(ahead) {
                let mut passage = Vec::new();
                let mut cur = st;
                while cur != NONE {
                    passage.push(cur / 4);
                    cur = self.prev[cur as usize];
                }
                passage.reverse();
                let spot = *from.iter().find(|s| s.outside == passage[0])?;
                return Some(Hidden {
                    passage,
                    secret,
                    spot,
                });
            }
            for nd in 0..4 {
                if nd == (d + 2) % 4 {
                    continue;
                }
                let Some(nt) = self.step(t, nd) else { continue };
                if !self.is_deep_rock(nt) {
                    continue;
                }
                let nc = c + COST_NEW + if nd != d { COST_TURN } else { 0 };
                let ns = nt as usize * 4 + nd;
                if self.seen[ns] != generation || nc < self.cost[ns] {
                    self.seen[ns] = generation;
                    self.cost[ns] = nc;
                    self.prev[ns] = st;
                    heap.push(Reverse((nc, ns as u32)));
                }
            }
        }
        None
    }

    // ---- tidying -----------------------------------------------------------

    /// Narrows corridors where they bulged to two tiles wide at bends and
    /// junctions: in every 2x2 block of corridor tiles, walls up one tile
    /// whose removal can't change connectivity or loops (see
    /// [`ring_is_one_run`]). Tiles beside a door are left alone so every door
    /// keeps a corridor tile in front of it.
    fn tidy_corridors(&mut self) {
        let (w, h) = (self.w, self.h);
        for _ in 0..4 {
            let mut changed = false;
            for y in 1..h - 2 {
                for x in 1..w - 2 {
                    let block = [
                        self.idx(x, y),
                        self.idx(x + 1, y),
                        self.idx(x, y + 1),
                        self.idx(x + 1, y + 1),
                    ];
                    if !block.iter().all(|&t| self.is_corridor(t)) {
                        continue;
                    }
                    if let Some(&t) = block.iter().find(|&&t| self.can_wall_up(t)) {
                        self.set(t, Tile::Wall);
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }
    }

    /// Whether corridor tile `t` can become rock without cutting anything off,
    /// opening a door onto rock, or merging two separate walls (which would
    /// remove a loop).
    fn can_wall_up(&self, t: u32) -> bool {
        let beside_door =
            (0..4).any(|d| self.step(t, d).is_some_and(|n| self.tile(n).is_doorway()));
        if beside_door {
            return false;
        }
        let (x, y) = ((t % self.w) as i32, (t / self.w) as i32);
        let open = RING.map(|(dx, dy)| {
            let (nx, ny) = (x + dx, y + dy);
            nx >= 0
                && ny >= 0
                && nx < self.w as i32
                && ny < self.h as i32
                && self.tile(ny as u32 * self.w + nx as u32) != Tile::Wall
        });
        // All eight open would leave a pillar: a new loop. Not a bulge fix.
        !open.iter().all(|&o| o) && ring_is_one_run(&open)
    }

    // ---- reachability -----------------------------------------------------

    /// Walking distance from `start` over walkable tiles; `NONE` if unreachable.
    fn distances(&self, start: (u32, u32)) -> Vec<u32> {
        let mut dist = vec![NONE; self.tiles.len()];
        let s = self.idx(start.0, start.1);
        if !self.tile(s).is_walkable() {
            return dist;
        }
        let mut queue = std::collections::VecDeque::from([s]);
        dist[s as usize] = 0;
        while let Some(t) = queue.pop_front() {
            for d in 0..4 {
                if let Some(n) = self.step(t, d)
                    && dist[n as usize] == NONE
                    && self.tile(n).is_walkable()
                {
                    dist[n as usize] = dist[t as usize] + 1;
                    queue.push_back(n);
                }
            }
        }
        dist
    }

    fn reached(&self, dist: &[u32], r: &Room) -> bool {
        let (x, y) = r.center();
        dist[self.idx(x, y) as usize] != NONE
    }

    /// Joins the ordinary rooms: spanning tree, a few loops, then repairs.
    /// Returns which of `open` ended up connected to `open[0]`; everything
    /// else is refilled with rock.
    fn connect_open(&mut self, open: &[Room]) -> Vec<bool> {
        let n = open.len();
        // Prim's minimum spanning tree over room-centre distances.
        let mut in_tree = vec![false; n];
        let mut best = vec![(u32::MAX, 0usize); n];
        let mut linked: Vec<(usize, usize)> = Vec::new();
        let mut cur = 0;
        in_tree[0] = true;
        for _ in 1..n {
            for j in 0..n {
                if !in_tree[j] {
                    let d = center_distance(&open[cur], &open[j]);
                    if d < best[j].0 {
                        best[j] = (d, cur);
                    }
                }
            }
            let Some(next) = (0..n)
                .filter(|&j| !in_tree[j])
                .min_by_key(|&j| (best[j].0, j))
            else {
                break;
            };
            in_tree[next] = true;
            let from = best[next].1;
            if self.connect(&open[from], &open[next], true) {
                linked.push((from.min(next), from.max(next)));
            }
            cur = next;
        }

        // Loops: a few extra links between near neighbours not yet linked.
        if n >= 3 {
            for _ in 0..(n / 4).max(1) {
                let i = self.rng.index(n);
                let mut near: Vec<usize> = (0..n)
                    .filter(|&j| j != i && !linked.contains(&(i.min(j), i.max(j))))
                    .collect();
                near.sort_by_key(|&j| (center_distance(&open[i], &open[j]), j));
                near.truncate(3);
                if near.is_empty() {
                    continue;
                }
                let j = near[self.rng.index(near.len())];
                if self.connect(&open[i], &open[j], false) {
                    linked.push((i.min(j), i.max(j)));
                }
            }
        }

        // Repair: link each stranded room to the nearest reachable ones.
        let start = open[0].center();
        let mut given_up = vec![false; n];
        loop {
            let dist = self.distances(start);
            let Some(i) = (0..n).find(|&i| !given_up[i] && !self.reached(&dist, &open[i])) else {
                break;
            };
            let mut near: Vec<usize> = (0..n).filter(|&j| self.reached(&dist, &open[j])).collect();
            near.sort_by_key(|&j| (center_distance(&open[i], &open[j]), j));
            near.truncate(6);
            if !near
                .into_iter()
                .any(|j| self.connect(&open[i], &open[j], true))
            {
                given_up[i] = true;
            }
        }

        // Anything still cut off goes back to rock.
        let dist = self.distances(start);
        for (t, &d) in dist.iter().enumerate() {
            if d == NONE && self.tiles[t].is_walkable() {
                self.tiles[t] = Tile::Wall;
            }
        }
        open.iter().map(|r| self.reached(&dist, r)).collect()
    }
}

/// Layout attempts before falling back to the packed two-room layout. Only
/// cramped floors ever need a second attempt.
const ATTEMPTS: u32 = 8;

pub(crate) fn generate(seed: u64, params: &GenParams) -> Floor {
    let w = params.width.clamp(MIN_FLOOR_SIZE, MAX_FLOOR_SIZE);
    let h = params.height.clamp(MIN_FLOOR_SIZE, MAX_FLOOR_SIZE);
    let depth = params.depth.max(1);
    let mut rng = Rng(mix(seed) ^ mix(u64::from(depth) ^ 0xA076_1D64_78BD_642F));
    for attempt in 0..ATTEMPTS {
        let (floor, ok) = build(
            Builder::new(w, h, Rng(rng.next_u64())),
            depth,
            false,
            attempt,
        );
        if ok {
            return floor;
        }
    }
    // Always has two connected rooms; taken whatever it gives regardless.
    build(
        Builder::new(w, h, Rng(rng.next_u64())),
        depth,
        true,
        ATTEMPTS,
    )
    .0
}

/// One layout attempt. The flag is false if fewer than two ordinary rooms
/// ended up connected, leaving the entrance and stairs sharing a room.
fn build(mut b: Builder, depth: u32, pack: bool, attempt: u32) -> (Floor, bool) {
    let (w, h) = (b.w, b.h);
    let kind = floor_kind(depth);
    let arena = (kind == FloorKind::Boss && !pack).then(|| b.arena_size(attempt));
    let mut rooms = b.place_rooms(depth, pack, arena);
    b.choose_secrets(&mut rooms, depth, arena.is_some());
    for r in &rooms {
        b.block_room(r);
    }
    let open: Vec<Room> = rooms.iter().copied().filter(|r| !r.secret).collect();
    for r in &open {
        b.fill_room(r, Tile::Floor);
    }
    // `place_rooms` always yields a room and `choose_secrets` leaves two
    // ordinary ones (or the only one), so `open` is never empty, and
    // `connect_open` always keeps `open[0]` (the arena, if there is one).
    let kept = b.connect_open(&open);
    let open: Vec<Room> = open
        .iter()
        .zip(&kept)
        .filter(|&(_, &k)| k)
        .map(|(r, _)| *r)
        .collect();

    // No secret door goes in a boss arena's wall: its doorways are the
    // boss's to hold, and a bolt-hole off it would be one more.
    let takes_secrets = &open[usize::from(arena.is_some() && !open.is_empty())..];
    let mut secret = Vec::new();
    for r in rooms.iter().filter(|r| r.secret) {
        if b.attach_secret(r, takes_secrets) {
            secret.push(*r);
        }
    }
    b.tidy_corridors();

    let (entrance_room, stairs_room) = if kind == FloorKind::Boss && open.len() >= 2 {
        // The arena (or, without one, the largest room) is the boss room; the
        // entrance goes in the room farthest from it on foot.
        let boss = if arena.is_some() {
            0
        } else {
            (0..open.len())
                .max_by_key(|&i| (open[i].w * open[i].h, Reverse(i)))
                .unwrap_or(0)
        };
        let (bx, by) = open[boss].center();
        let from_boss = b.distances((bx, by));
        let entrance_room = (0..open.len())
            .filter(|&i| i != boss)
            .max_by_key(|&i| {
                let (x, y) = open[i].center();
                let d = from_boss[b.idx(x, y) as usize];
                (d != NONE, d, Reverse(i))
            })
            .unwrap_or(0);
        (entrance_room, Some(boss))
    } else {
        // Entrance in a random ordinary room; stairs in the one farthest on foot.
        (b.rng.index(open.len()), None)
    };
    let entrance = open[entrance_room].center();
    let dist = b.distances(entrance);
    let stairs = match stairs_room.filter(|&i| i != entrance_room) {
        // Boss floor: the arena tile farthest from the entrance, so the boss
        // stands between the player and the way down.
        Some(i) => {
            let r = open[i];
            (r.y..r.y + r.h)
                .flat_map(|y| (r.x..r.x + r.w).map(move |x| (x, y)))
                .filter(|&(x, y)| dist[b.idx(x, y) as usize] != NONE)
                .max_by_key(|&(x, y)| (dist[b.idx(x, y) as usize], Reverse((y, x))))
                .unwrap_or(r.center())
        }
        None => {
            let far = (0..open.len())
                .filter(|&i| i != entrance_room)
                .filter_map(|i| {
                    let (x, y) = open[i].center();
                    let d = dist[b.idx(x, y) as usize];
                    (d != NONE).then_some((d, i))
                })
                .max_by_key(|&(d, i)| (d, Reverse(i)));
            match far {
                Some((_, i)) => open[i].center(),
                // Only one ordinary room survived: stairs beside the entrance.
                None => (entrance.0 + 1, entrance.1),
            }
        }
    };
    let s = b.idx(stairs.0, stairs.1);
    b.set(s, Tile::StairsDown);

    let ok = open.len() >= 2;
    let entrance_rect = open[entrance_room];
    let boss_rect = stairs_room.map(|i| open[i]);
    let mut all: Vec<Room> = open;
    all.extend(secret);
    all.sort_by_key(|r| (r.y, r.x));
    let entrance_room = all.iter().position(|r| *r == entrance_rect).unwrap_or(0);
    let boss_room = boss_rect.and_then(|br| all.iter().position(|r| *r == br));
    let mut floor = Floor {
        width: w,
        height: h,
        tiles: b.tiles,
        rooms: all,
        entrance,
        stairs,
        depth,
        kind,
        boss_room,
        sub_boss_room: None,
        spawns: Vec::new(),
        gates: Vec::new(),
        barred: Vec::new(),
        traps: Vec::new(),
    };
    // The doors that are shut go in before anything is placed, so that
    // nothing hostile is put in a vault; the traps after, so that none is
    // put under anything. Each draws from a stream of its own.
    let mut works = Works::new(&mut floor, b.rng.fork(0x11D5), entrance_room);
    works.vaults();
    works.links();
    let (spawns, sub_boss_room) = placement::place(&floor, &mut b.rng, entrance_room);
    floor.spawns = spawns;
    floor.sub_boss_room = sub_boss_room;
    Works::new(&mut floor, b.rng.fork(0x7A95), entrance_room).traps();
    (floor, ok)
}
