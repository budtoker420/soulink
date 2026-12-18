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
//! 6. Put the entrance in a random ordinary room and the stairs in the
//!    ordinary room farthest from it on foot.
//!
//! All randomness comes from a SplitMix64 stream seeded from the seed and
//! depth, so a floor depends only on `(seed, params)`.

mod generator;

#[cfg(test)]
mod tests;

/// Smallest width or height [`generate`] builds; smaller requests are raised to it.
pub const MIN_FLOOR_SIZE: u32 = 12;
/// Largest width or height [`generate`] builds; larger requests are lowered to it.
pub const MAX_FLOOR_SIZE: u32 = 512;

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
    /// Tile holding the stairs down.
    pub stairs: (u32, u32),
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
