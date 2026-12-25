//! A read-only view of a tile grid, so movement and mesh building work on a
//! generated [`dungeon::Floor`] and on small hand-drawn grids in tests alike.

use dungeon::{Floor, Tile};

pub trait TileGrid {
    /// Width and height in tiles.
    fn size(&self) -> (u32, u32);
    /// The tile at `(x, y)`; anything outside the grid is [`Tile::Wall`].
    fn tile(&self, x: i32, y: i32) -> Tile;

    /// Whether a tile stops movement (walls, unfound secret doors, and
    /// gates and barred doors still shut do).
    fn blocks(&self, x: i32, y: i32) -> bool {
        !self.tile(x, y).is_walkable()
    }
}

impl TileGrid for Floor {
    fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    fn tile(&self, x: i32, y: i32) -> Tile {
        Floor::tile(self, x, y)
    }
}

/// A grid drawn as text, for tests: `#` wall, `.` floor, `+` door,
/// `S` secret door, `>` stairs down, `G` a gate still shut, `=` a barred
/// door still shut.
#[cfg(test)]
pub struct AsciiGrid {
    width: u32,
    height: u32,
    tiles: Vec<Tile>,
}

#[cfg(test)]
impl AsciiGrid {
    pub fn new(rows: &[&str]) -> Self {
        let height = rows.len() as u32;
        let width = rows.iter().map(|r| r.len()).max().unwrap_or(0) as u32;
        let mut tiles = vec![Tile::Wall; (width * height) as usize];
        for (y, row) in rows.iter().enumerate() {
            for (x, c) in row.chars().enumerate() {
                tiles[y * width as usize + x] = match c {
                    '#' => Tile::Wall,
                    '.' => Tile::Floor,
                    '+' => Tile::Door,
                    'S' => Tile::SecretDoor,
                    '>' => Tile::StairsDown,
                    'G' => Tile::Gate,
                    '=' => Tile::Barred,
                    other => panic!("unknown tile character {other:?}"),
                };
            }
        }
        Self {
            width,
            height,
            tiles,
        }
    }
}

#[cfg(test)]
impl TileGrid for AsciiGrid {
    fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    fn tile(&self, x: i32, y: i32) -> Tile {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return Tile::Wall;
        }
        self.tiles[(y as u32 * self.width + x as u32) as usize]
    }
}
