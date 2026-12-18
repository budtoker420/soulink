//! Floor generation. Pure logic: no graphics, no I/O, deterministic per seed.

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
        Self { width: 64, height: 64, depth: 1 }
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
}

/// Generates a floor. The same `seed` and `params` always give the same floor.
///
/// Placeholder: one walled room. The real generator replaces this body.
pub fn generate(_seed: u64, params: &GenParams) -> Floor {
    let (w, h) = (params.width.max(5), params.height.max(5));
    let mut tiles = vec![Tile::Wall; (w * h) as usize];
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            tiles[(y * w + x) as usize] = Tile::Floor;
        }
    }
    let stairs = (w - 2, h - 2);
    tiles[(stairs.1 * w + stairs.0) as usize] = Tile::StairsDown;
    Floor {
        width: w,
        height: h,
        tiles,
        rooms: vec![Room { x: 1, y: 1, w: w - 2, h: h - 2, secret: false }],
        entrance: (1, 1),
        stairs,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_floor() {
        let p = GenParams::default();
        assert_eq!(generate(7, &p), generate(7, &p));
    }

    #[test]
    fn out_of_bounds_is_wall() {
        let f = generate(1, &GenParams::default());
        assert_eq!(f.tile(-1, 0), Tile::Wall);
        assert_eq!(f.tile(0, f.height as i32), Tile::Wall);
    }
}
