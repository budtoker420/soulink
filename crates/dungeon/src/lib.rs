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
//! 5. Attach each secret room through a single [`Tile::SecretDoor`], set
//!    where the way in leaves open ground: in the wall of an ordinary room
//!    or the side of a corridor that runs on past it. From outside it is a
//!    stretch of wall like any other, with no passage leading up to it, and
//!    whatever is dug between it and its room is hidden behind it. No
//!    passage anywhere on a floor is a dead end.
//! 6. Trim corridors back to one tile wide where they bulged at bends and
//!    junctions, without cutting anything off.
//! 7. Put the entrance in a random ordinary room and the stairs in the
//!    ordinary room farthest from it on foot. On a boss floor the first room
//!    placed is a larger arena; the entrance goes in the room farthest from it
//!    on foot and the stairs in the arena's far side.
//! 8. Shut a room or two that lead nowhere behind a [`Gate`], as vaults,
//!    each with its lever somewhere outside.
//! 9. Dig the shorter ways round: straight through up to [`LINK_MAX_DIG`]
//!    tiles of rock between two places a long walk apart, each one only if
//!    it takes [`LINK_MIN_SAVING`] steps off the walk it takes to see the
//!    whole floor and leave it. Each is shut by a [`Barred`] door that opens
//!    from its far side, or by a [`Gate`] whose lever is there.
//! 10. Place spawns: the sub-boss or boss first, then chests, then enemies,
//!     which keep clear of a sub-boss so that it stands alone: see [`Spawn`].
//! 11. Lay the dart traps: see [`DartTrap`].
//!
//! Nothing in 8 or 9 closes a way that was open, so the stairs, every
//! lever and every ordinary room but a vault can be walked to with every
//! door on the floor still shut.
//!
//! All randomness comes from SplitMix64 streams seeded from the seed and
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
mod works;

pub use town::{Front, Mark, TownPlan, town};
pub use works::{
    LINK_APART, LINK_LEVER_REACH, LINK_MAX_DIG, LINK_MIN_SAVING, TRAP_FAR, TRAP_NEAR, TRAP_SPACING,
    VAULT_LEVER_FAR, VAULT_LEVER_NEAR,
};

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
/// - every secret room has two chests; other rooms get one now and then,
///   and a vault always has one, which is one of those and not one more:
///   for each vault some other room goes without;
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
    /// A door shut by a lever somewhere else on the floor ([`Gate`]). Blocks
    /// movement and sight until its lever is pulled, then it is a
    /// [`Tile::Door`] for good.
    Gate,
    /// A door barred on one side ([`Barred`]). Blocks movement and sight
    /// until it is opened from that side, then it is a [`Tile::Door`] for
    /// good.
    Barred,
}

impl Tile {
    /// Whether the player can stand on this tile. An unfound secret door
    /// blocks movement like the wall it imitates, and a gate or a barred
    /// door like the shut door it is.
    pub fn is_walkable(self) -> bool {
        matches!(self, Tile::Floor | Tile::Door | Tile::StairsDown)
    }

    /// A gate or a barred door still shut: a door anyone can see, that
    /// will be walkable once it is opened.
    pub fn is_shut_door(self) -> bool {
        matches!(self, Tile::Gate | Tile::Barred)
    }

    /// Any doorway, open, shut or hidden: a tile in a wall line with wall
    /// on both sides of it.
    pub fn is_doorway(self) -> bool {
        matches!(
            self,
            Tile::Door | Tile::SecretDoor | Tile::Gate | Tile::Barred
        )
    }

    /// The character [`Floor::to_ascii`] draws for this tile.
    pub fn to_char(self) -> char {
        match self {
            Tile::Wall => '#',
            Tile::Floor => '.',
            Tile::Door => '+',
            Tile::SecretDoor => 'S',
            Tile::StairsDown => '>',
            Tile::Gate => 'G',
            Tile::Barred => '=',
        }
    }
}

/// A lever on a wall. Whoever stands on `at`, which is open ground, and
/// faces the wall tile one `face` step from it can pull it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Lever {
    pub at: (u32, u32),
    /// The step from `at` to the wall tile the lever is on: one of
    /// `(0, -1)`, `(1, 0)`, `(0, 1)`, `(-1, 0)`.
    pub face: (i32, i32),
}

/// A door a lever opens: a [`Tile::Gate`] at `door` until then.
///
/// Rules every floor keeps:
/// - the lever can be reached from the entrance with every gate and every
///   barred door on the floor shut, so no floor needs a door opened to
///   open another;
/// - the stairs and every ordinary room that is not a vault can be reached
///   with all of them shut too: a gate closes a vault or a shorter way
///   round, never the only way;
/// - a vault holds a chest and nothing that fights, and its lever is
///   [`VAULT_LEVER_NEAR`] to [`VAULT_LEVER_FAR`] steps from its gate; the
///   lever of a gate on a shorter way round is within
///   [`LINK_LEVER_REACH`] steps of the gate's far side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Gate {
    pub door: (u32, u32),
    pub lever: Lever,
    /// The index into [`Floor::rooms`] of the vault this is the one door
    /// of, or `None` for a gate on a shorter way round.
    pub vault: Option<usize>,
}

/// A door that opens from one side only: a [`Tile::Barred`] at `door`
/// until someone standing on `from`, the tile next to it that the bar is
/// on, opens it. It shuts a shorter way round, dug through the rock, at
/// the end of it that is the farther from the entrance on foot, which is
/// the end the bar is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Barred {
    pub door: (u32, u32),
    pub from: (u32, u32),
}

/// A dart trap: a pressure plate on the floor tile `plate`, and a slit in
/// the wall tile `slit` that looses darts along `dir` over the plate when
/// something steps on it.
///
/// Rules every floor keeps:
/// - `plate` is plain [`Tile::Floor`] with no spawn on it, neither the
///   entrance nor next to the stairs, and `slit` is [`Tile::Wall`];
/// - from the tile in front of the slit to the plate is a straight line of
///   walkable tiles along `dir`, the plate two to six tiles from the slit,
///   with no chest in the way of the darts;
/// - none in the entrance room or fewer than [`SAFE_DISTANCE`] steps from
///   the entrance, in a boss's or sub-boss's room, a vault, or anywhere
///   hidden behind a secret door.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DartTrap {
    pub plate: (u32, u32),
    pub slit: (u32, u32),
    /// The step a dart flies by, from the slit towards the plate.
    pub dir: (i32, i32),
    /// In a corridor, the step from the plate's tile to the wall the
    /// plate lies against, which leaves a lane along the other wall;
    /// `(0, 0)` for a plate in the middle of its tile, in a room.
    pub against: (i32, i32),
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
    /// The doors levers open, as the floor was made: one stays listed
    /// after it is opened. See [`Gate`].
    pub gates: Vec<Gate>,
    /// The doors that open from one side, as the floor was made. See
    /// [`Barred`].
    pub barred: Vec<Barred>,
    /// The dart traps. See [`DartTrap`].
    pub traps: Vec<DartTrap>,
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

    /// The secret door still unfound that shuts `(x, y)` in: the one on
    /// the edge of all that can be walked to from there. For a tile of a
    /// secret room or of the passage to it, that is the room's door. `None`
    /// for a tile nothing can stand on, or one no secret door is in reach
    /// of; where several are, the first in row-major order.
    pub fn secret_door_into(&self, x: u32, y: u32) -> Option<(u32, u32)> {
        if !self.tile(x as i32, y as i32).is_walkable() {
            return None;
        }
        let w = self.width;
        let mut seen = vec![false; self.tiles.len()];
        seen[(y * w + x) as usize] = true;
        let mut stack = vec![(x, y)];
        let mut found: Option<(u32, u32)> = None;
        while let Some((x, y)) = stack.pop() {
            for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
                let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                let tile = self.tile(nx, ny);
                let n = (nx as u32, ny as u32);
                if tile == Tile::SecretDoor {
                    if found.is_none_or(|(fx, fy)| (n.1, n.0) < (fy, fx)) {
                        found = Some(n);
                    }
                } else if tile.is_walkable() && !seen[(n.1 * w + n.0) as usize] {
                    seen[(n.1 * w + n.0) as usize] = true;
                    stack.push(n);
                }
            }
        }
        found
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

    /// Positions of every gate and barred door still shut, in row-major
    /// order.
    pub fn shut_doors(&self) -> Vec<(u32, u32)> {
        let w = self.width as usize;
        self.tiles
            .iter()
            .enumerate()
            .filter(|&(_, &t)| t.is_shut_door())
            .map(|(i, _)| ((i % w) as u32, (i / w) as u32))
            .collect()
    }

    /// Turns the gate or barred door at `(x, y)` into an ordinary
    /// [`Tile::Door`]. Returns whether one was shut there.
    pub fn open_door(&mut self, x: u32, y: u32) -> bool {
        if x >= self.width || y >= self.height {
            return false;
        }
        let i = (y * self.width + x) as usize;
        if self.tiles[i].is_shut_door() {
            self.tiles[i] = Tile::Door;
            true
        } else {
            false
        }
    }

    /// The gate whose door is at `(x, y)`, open or shut.
    pub fn gate_at(&self, x: u32, y: u32) -> Option<&Gate> {
        self.gates.iter().find(|g| g.door == (x, y))
    }

    /// The barred door at `(x, y)`, open or shut.
    pub fn barred_at(&self, x: u32, y: u32) -> Option<&Barred> {
        self.barred.iter().find(|b| b.door == (x, y))
    }

    /// Per tile, row-major: whether it is open ground hidden behind a
    /// secret door still unfound, so that nothing on the entrance's side
    /// of that door can be walked to it, with every gate and barred door
    /// counted as open. A secret room and the passage to it are, until
    /// the door is found.
    pub fn hidden(&self) -> Vec<bool> {
        let w = self.width;
        let mut reached = vec![false; self.tiles.len()];
        let through = |t: Tile| t.is_walkable() || t.is_shut_door();
        let (ex, ey) = self.entrance;
        if through(self.tile(ex as i32, ey as i32)) {
            reached[(ey * w + ex) as usize] = true;
            let mut stack = vec![(ex, ey)];
            while let Some((x, y)) = stack.pop() {
                for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
                    let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                    if through(self.tile(nx, ny)) {
                        let i = (ny as u32 * w + nx as u32) as usize;
                        if !reached[i] {
                            reached[i] = true;
                            stack.push((nx as u32, ny as u32));
                        }
                    }
                }
            }
        }
        self.tiles
            .iter()
            .zip(&reached)
            .map(|(t, &r)| t.is_walkable() && !r)
            .collect()
    }

    /// A floor drawn by hand, one string per row, for tests and pictures:
    /// `#` wall, `.` floor, `+` door, `S` secret door, `>` stairs, `G` a
    /// gate, `=` a barred door, and `@` the entrance, on open floor. A
    /// short row is filled out with wall. It is a [`FloorKind::Normal`]
    /// floor of depth 1 with no rooms and nothing on it: whoever draws it
    /// gives it its [`Floor::rooms`], [`Floor::spawns`], [`Floor::gates`],
    /// [`Floor::barred`] and [`Floor::traps`]. Without an `@` the entrance
    /// is the first open tile, and without a `>` the stairs are the
    /// entrance's tile.
    ///
    /// # Panics
    /// On any other character.
    pub fn from_ascii(rows: &[&str]) -> Floor {
        let height = rows.len() as u32;
        let width = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0) as u32;
        let mut tiles = vec![Tile::Wall; (width * height) as usize];
        let (mut entrance, mut stairs, mut first) = (None, None, None);
        for (y, row) in rows.iter().enumerate() {
            for (x, c) in row.chars().enumerate() {
                let at = (x as u32, y as u32);
                let tile = match c {
                    '#' => Tile::Wall,
                    '.' => Tile::Floor,
                    '+' => Tile::Door,
                    'S' => Tile::SecretDoor,
                    '>' => Tile::StairsDown,
                    'G' => Tile::Gate,
                    '=' => Tile::Barred,
                    '@' => {
                        entrance = Some(at);
                        Tile::Floor
                    }
                    other => panic!("unknown tile character {other:?}"),
                };
                if tile == Tile::StairsDown {
                    stairs = Some(at);
                }
                if tile.is_walkable() && first.is_none() {
                    first = Some(at);
                }
                tiles[y * width as usize + x] = tile;
            }
        }
        let entrance = entrance.or(first).unwrap_or((0, 0));
        Floor {
            width,
            height,
            tiles,
            rooms: Vec::new(),
            entrance,
            stairs: stairs.unwrap_or(entrance),
            depth: 1,
            kind: FloorKind::Normal,
            boss_room: None,
            sub_boss_room: None,
            spawns: Vec::new(),
            gates: Vec::new(),
            barred: Vec::new(),
            traps: Vec::new(),
        }
    }

    /// A text picture of the floor, one line per row: `#` wall, `.` floor,
    /// `+` door, `S` secret door, `>` stairs, `G` a gate still shut, `=` a
    /// barred door still shut, `@` entrance.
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

    /// Like [`Floor::to_ascii`], with what is on the floor drawn over its
    /// tiles: `e` enemy, `E` elite, `c` chest, `b` sub-boss, `B` boss, and
    /// under those `L` where a lever is pulled from, `^` a dart trap's
    /// plate and `*` the wall its slit is in.
    pub fn to_ascii_with_spawns(&self) -> String {
        let mut grid: Vec<Vec<char>> = self
            .to_ascii()
            .lines()
            .map(|l| l.chars().collect())
            .collect();
        let mut draw = |(x, y): (u32, u32), glyph: char| {
            if let Some(c) = grid
                .get_mut(y as usize)
                .and_then(|row| row.get_mut(x as usize))
            {
                *c = glyph;
            }
        };
        for g in &self.gates {
            draw(g.lever.at, 'L');
        }
        for t in &self.traps {
            draw(t.plate, '^');
            draw(t.slit, '*');
        }
        for s in &self.spawns {
            draw((s.x, s.y), s.kind.to_char());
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
