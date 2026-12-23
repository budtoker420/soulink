//! Floor generation. Pure logic: no graphics, no I/O, deterministic per seed.
//!
//! # Algorithm
//!
//! 1. Scatter rectangular rooms at random, rejecting any that come within
//!    three tiles of another, so each room keeps its own wall ring and there is
//!    a free lane between rings for corridors.
//! 2. Mark a few small rooms as secret.
//! 3. Join the ordinary rooms along a minimum spanning tree of their centres,
//!    then add a few extra links so the layout has loops. Each link is a
//!    1-tile corridor routed by a turn-penalised shortest path through the
//!    rock between rooms, with a [`Tile::Door`] where it pierces a room's wall.
//! 4. Repair anything left unconnected, and drop whatever still can't be
//!    reached (refilled with rock).
//! 5. Attach each secret room to the existing corridors or rooms through a
//!    single [`Tile::SecretDoor`].
//! 6. Trim corridors back to one tile wide where they bulged at bends and
//!    junctions, without cutting anything off.
//! 7. Put the entrance in a random ordinary room and the stairs in the
//!    ordinary room farthest from it on foot. On a boss floor the first room
//!    placed is a larger arena; the entrance goes in the room farthest from it
//!    on foot and the stairs in the arena's far side.
//! 8. Place spawns: the sub-boss or boss first, then chests, then enemies,
//!    which keep clear of a sub-boss so that it stands alone: see [`Spawn`].
//!
//! All randomness comes from a SplitMix64 stream seeded from the seed and
//! depth, so a floor depends only on `(seed, params)`.
//!
//! # Run structure
//!
//! Floors come in layers of [`LAYER_LENGTH`]. Positions 2 and 4 of a layer
//! are [`FloorKind::SubBoss`] floors, position 5 is a [`FloorKind::Boss`]
//! floor; see [`floor_kind`], [`layer_position`] and [`layer_number`].
//!
//! # [Town]
//!
//! One place is not generated: [`town`] is laid out by hand, the same every
//! time. It is a [`Floor`] like any other, of [`FloorKind::Town`].

mod generator;
mod placement;
mod town;

pub use town::{Front, Mark, TownPlan, town};

#[cfg(test)]
mod tests;

/// Smallest width or height [`generate`] builds; smaller requests are raised to it.
pub const MIN_FLOOR_SIZE: u32 = 12;
/// Largest width or height [`generate`] builds; larger requests are lowered to it.
pub const MAX_FLOOR_SIZE: u32 = 512;

/// Floors in one layer of the run. The last floor of each layer is a boss floor.
pub const LAYER_LENGTH: u32 = 5;

/// No enemy, sub-boss or boss is placed fewer than this many steps (4-way,
/// on foot) from the entrance, so the player never starts in a fight.
pub const SAFE_DISTANCE: u32 = 6;

/// A sub-boss stands alone: no enemy or elite is placed fewer than this many
/// tiles from it in a straight line, whichever room it is in, nor any enemy
/// in its room at all. It is how far off the commonest enemy, the skeleton,
/// notices the player.
pub const SUB_BOSS_CLEARANCE: u32 = 8;

/// Where a depth falls in its layer, `1..=LAYER_LENGTH`. Depth is 1-based;
/// 0 is treated as 1.
pub fn layer_position(depth: u32) -> u32 {
    (depth.max(1) - 1) % LAYER_LENGTH + 1
}

/// Which layer a depth belongs to, starting at 1. Depth 0 is treated as 1.
pub fn layer_number(depth: u32) -> u32 {
    (depth.max(1) - 1) / LAYER_LENGTH + 1
}

/// The kind of floor at a depth: a boss on the last floor of each layer, a
/// sub-boss on the 2nd and 4th, otherwise normal. Depth 0 is treated as 1.
pub fn floor_kind(depth: u32) -> FloorKind {
    match layer_position(depth) {
        2 | 4 => FloorKind::SubBoss,
        LAYER_LENGTH => FloorKind::Boss,
        _ => FloorKind::Normal,
    }
}

/// What a floor holds besides ordinary enemies, from the run structure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FloorKind {
    Normal,
    /// One guaranteed sub-boss somewhere on the floor, alone in its room
    /// ([`Floor::sub_boss_room`]).
    SubBoss,
    /// A boss in a large arena that also holds the stairs ([`Floor::boss_room`]).
    Boss,
    /// Not a floor of the dungeon at all: [Town], the safe hub between
    /// layers, laid out by hand ([`town`]). [`generate`] never builds one.
    Town,
}

/// What a [`Spawn`] puts on its tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpawnKind {
    /// An ordinary enemy, scaled by depth.
    Enemy,
    /// An elite: a tougher one of the ordinary enemies. Only ever sealed in
    /// a secret room.
    Elite,
    /// A chest. Solid: it blocks movement, but is never placed where it could
    /// cut any walkable tile off from the rest.
    Chest,
    SubBoss,
    Boss,
}

impl SpawnKind {
    /// Whether this spawn fights the player.
    pub fn is_hostile(self) -> bool {
        !matches!(self, SpawnKind::Chest)
    }

    /// Whether this spawn's tile blocks movement while it is there.
    pub fn blocks_movement(self) -> bool {
        matches!(self, SpawnKind::Chest)
    }

    /// The character [`Floor::to_ascii_with_spawns`] draws for this spawn.
    pub fn to_char(self) -> char {
        match self {
            SpawnKind::Enemy => 'e',
            SpawnKind::Elite => 'E',
            SpawnKind::Chest => 'c',
            SpawnKind::SubBoss => 'b',
            SpawnKind::Boss => 'B',
        }
    }
}

/// Something placed on a floor tile when the floor is generated.
///
/// Rules every floor keeps:
/// - each spawn is on a plain [`Tile::Floor`] tile inside a room (never a
///   corridor, door, the stairs or the entrance tile), not orthogonally next
///   to a door or secret door, and no two spawns share a tile;
/// - hostile spawns are never in the entrance room, nor fewer than
///   [`SAFE_DISTANCE`] steps from the entrance, nor in a secret room, save
///   for the one [`SpawnKind::Elite`] some secret rooms hold (and there is
///   no way to that one until its door is found);
/// - every secret room has two chests; other rooms get one now and then.
///   Chests go in a corner or against a wall when they can, and with all of
///   them treated as solid every walkable tile is still connected;
/// - exactly one [`SpawnKind::SubBoss`] on a sub-boss floor, in
///   [`Floor::sub_boss_room`], and it stands alone: no ordinary enemy is in
///   that room, and no other hostile spawn, an elite in a secret room
///   included, is fewer than [`SUB_BOSS_CLEARANCE`] tiles from it in a
///   straight line, whichever room that is. A chest may share its room;
/// - exactly one [`SpawnKind::Boss`] on a boss floor, in
///   [`Floor::boss_room`], which holds no ordinary enemies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Spawn {
    pub x: u32,
    pub y: u32,
    pub kind: SpawnKind,
}

/// One cell of a floor's grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tile {
    /// Solid rock. Blocks movement and sight.
    Wall,
    /// Open ground.
    Floor,
    /// A doorway between a room and a corridor. Walkable.
    Door,
    /// A hidden door into a secret room. Looks like a wall until found.
    SecretDoor,
    /// The stairs down to the next floor. Walkable.
    StairsDown,
}

impl Tile {
    /// Whether the player can stand on this tile. An unfound secret door
    /// blocks movement like the wall it imitates.
    pub fn is_walkable(self) -> bool {
        matches!(self, Tile::Floor | Tile::Door | Tile::StairsDown)
    }

    /// The character [`Floor::to_ascii`] draws for this tile.
    pub fn to_char(self) -> char {
        match self {
            Tile::Wall => '#',
            Tile::Floor => '.',
            Tile::Door => '+',
            Tile::SecretDoor => 'S',
            Tile::StairsDown => '>',
        }
    }
}

/// A rectangular room, in tile coordinates. `x`/`y` is its top-left floor tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Room {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    /// Reached only through a [`Tile::SecretDoor`].
    pub secret: bool,
}

impl Room {
    pub fn center(&self) -> (u32, u32) {
        (self.x + self.w / 2, self.y + self.h / 2)
    }

    /// Whether `(x, y)` is one of this room's floor tiles (its walls excluded).
    pub fn contains(&self, x: u32, y: u32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
}

/// Knobs for [`generate`].
#[derive(Debug, Clone, PartialEq)]
pub struct GenParams {
    pub width: u32,
    pub height: u32,
    /// How deep this floor is, starting at 1. Deeper floors may be larger or denser.
    pub depth: u32,
}

impl Default for GenParams {
    fn default() -> Self {
        Self {
            width: 64,
            height: 64,
            depth: 1,
        }
    }
}

/// A generated floor: a `width` x `height` grid of tiles, row-major, y down.
#[derive(Debug, Clone, PartialEq)]
pub struct Floor {
    pub width: u32,
    pub height: u32,
    tiles: Vec<Tile>,
    pub rooms: Vec<Room>,
    /// Tile the player starts on.
    pub entrance: (u32, u32),
    /// Tile holding the stairs down. On a boss floor it is inside
    /// [`Floor::boss_room`].
    pub stairs: (u32, u32),
    /// The depth this floor was built for, at least 1.
    pub depth: u32,
    /// What this floor holds, from [`floor_kind`] of its depth.
    pub kind: FloorKind,
    /// On a boss floor, the index into [`Floor::rooms`] of the boss arena.
    pub boss_room: Option<usize>,
    /// On a sub-boss floor, the index into [`Floor::rooms`] of the room the
    /// sub-boss waits in. It holds no ordinary enemies.
    pub sub_boss_room: Option<usize>,
    /// Enemies, chests and bosses, in placement order. See [`Spawn`].
    pub spawns: Vec<Spawn>,
}

impl Floor {
    /// The tile at `(x, y)`. Anything outside the grid is [`Tile::Wall`].
    pub fn tile(&self, x: i32, y: i32) -> Tile {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return Tile::Wall;
        }
        self.tiles[(y as u32 * self.width + x as u32) as usize]
    }

    pub fn tiles(&self) -> &[Tile] {
        &self.tiles
    }

    /// The room whose floor covers `(x, y)`, if any.
    pub fn room_at(&self, x: u32, y: u32) -> Option<&Room> {
        self.rooms.iter().find(|r| r.contains(x, y))
    }

    /// Index into [`Floor::rooms`] of the room whose floor covers `(x, y)`.
    pub fn room_index_at(&self, x: u32, y: u32) -> Option<usize> {
        self.rooms.iter().position(|r| r.contains(x, y))
    }

    /// The spawn on `(x, y)`, if any.
    pub fn spawn_at(&self, x: u32, y: u32) -> Option<&Spawn> {
        self.spawns.iter().find(|s| (s.x, s.y) == (x, y))
    }

    /// Spawns inside room `room` (an index into [`Floor::rooms`]); none if
    /// the index is out of range.
    pub fn spawns_in(&self, room: usize) -> impl Iterator<Item = &Spawn> + '_ {
        let r = self.rooms.get(room).copied();
        self.spawns
            .iter()
            .filter(move |s| r.is_some_and(|r| r.contains(s.x, s.y)))
    }

    /// The free tiles of the room `(x, y)` is in where a hostile spawn may
    /// stand by the rules every [`Spawn`] keeps, nearest to `(x, y)` first:
    /// where the rest of a pack goes whose first stands there. None in the
    /// entrance room, a secret one or a sub-boss's, nor for a tile outside
    /// every room, and none fewer than [`SUB_BOSS_CLEARANCE`] tiles from a
    /// sub-boss.
    pub fn prowl(&self, x: u32, y: u32) -> Vec<(u32, u32)> {
        placement::prowl(self, (x, y))
    }

    /// Spawns of one kind.
    pub fn spawns_of(&self, kind: SpawnKind) -> impl Iterator<Item = &Spawn> + '_ {
        self.spawns.iter().filter(move |s| s.kind == kind)
    }

    /// Positions of every still-hidden secret door, in row-major order.
    pub fn secret_doors(&self) -> Vec<(u32, u32)> {
        self.positions_of(Tile::SecretDoor)
    }

    /// Turns the secret door at `(x, y)` into an ordinary [`Tile::Door`].
    /// Returns whether there was a secret door there.
    pub fn reveal_secret_door(&mut self, x: u32, y: u32) -> bool {
        if x >= self.width || y >= self.height {
            return false;
        }
        let i = (y * self.width + x) as usize;
        if self.tiles[i] == Tile::SecretDoor {
            self.tiles[i] = Tile::Door;
            true
        } else {
            false
        }
    }

    /// A text picture of the floor, one line per row: `#` wall, `.` floor,
    /// `+` door, `S` secret door, `>` stairs, `@` entrance.
    pub fn to_ascii(&self) -> String {
        let mut s = String::with_capacity(((self.width + 1) * self.height) as usize);
        for y in 0..self.height {
            for x in 0..self.width {
                if (x, y) == self.entrance {
                    s.push('@');
                } else {
                    s.push(self.tiles[(y * self.width + x) as usize].to_char());
                }
            }
            s.push('\n');
        }
        s
    }

    /// Like [`Floor::to_ascii`], with spawns drawn over their tiles: `e`
    /// enemy, `E` elite, `c` chest, `b` sub-boss, `B` boss.
    pub fn to_ascii_with_spawns(&self) -> String {
        let mut grid: Vec<Vec<char>> = self
            .to_ascii()
            .lines()
            .map(|l| l.chars().collect())
            .collect();
        for s in &self.spawns {
            if let Some(c) = grid
                .get_mut(s.y as usize)
                .and_then(|row| row.get_mut(s.x as usize))
            {
                *c = s.kind.to_char();
            }
        }
        let mut out = String::with_capacity(((self.width + 1) * self.height) as usize);
        for row in grid {
            out.extend(row);
            out.push('\n');
        }
        out
    }

    fn positions_of(&self, tile: Tile) -> Vec<(u32, u32)> {
        let w = self.width as usize;
        self.tiles
            .iter()
            .enumerate()
            .filter(|&(_, &t)| t == tile)
            .map(|(i, _)| ((i % w) as u32, (i / w) as u32))
            .collect()
    }
}

/// Generates a floor. The same `seed` and `params` always give the same floor.
///
/// `params.width` and `params.height` are clamped to
/// [`MIN_FLOOR_SIZE`]..=[`MAX_FLOOR_SIZE`], so the returned floor's size can
/// differ from the request; read it from [`Floor::width`] and [`Floor::height`].
/// A depth of 0 is treated as 1.
pub fn generate(seed: u64, params: &GenParams) -> Floor {
    generator::generate(seed, params)
}
