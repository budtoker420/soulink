//! A read-only view of a tile grid, so movement and mesh building work on a
//! generated [`dungeon::Floor`] and on small hand-drawn grids in tests alike.

use dungeon::{Floor, Tile};
use engine::glam::Vec2;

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

    /// Whether the door on a tile has a leaf drawn apart from the floor's
    /// mesh ([`crate::doors`]), which then builds none in it: every gate
    /// and barred door, shut or since opened.
    fn hung(&self, x: i32, y: i32) -> bool {
        self.tile(x, y).is_shut_door()
    }

    /// What is fixed to the walls other than torches: the levers, and the
    /// slits of the dart traps. No torch hangs on a face that has one,
    /// nothing gathers over it, and rock is flat for it.
    fn fittings(&self) -> Vec<Fitting> {
        Vec::new()
    }
}

/// Something fixed to a wall: see [`TileGrid::fittings`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fitting {
    /// The wall face it is on: the open tile before it, and the step from
    /// that to its wall.
    pub face: ((u32, u32), (i32, i32)),
    /// The foot of the wall under the middle of it, which need not be the
    /// middle of the face: a slit is in line with its plate, and in a
    /// passage that lies to one side.
    pub foot: Vec2,
}

impl TileGrid for Floor {
    fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    fn tile(&self, x: i32, y: i32) -> Tile {
        Floor::tile(self, x, y)
    }

    fn hung(&self, x: i32, y: i32) -> bool {
        match (u32::try_from(x), u32::try_from(y)) {
            (Ok(x), Ok(y)) => self.gate_at(x, y).is_some() || self.barred_at(x, y).is_some(),
            _ => false,
        }
    }

    fn fittings(&self) -> Vec<Fitting> {
        let levers = self.gates.iter().map(|g| Fitting {
            face: (g.lever.at, g.lever.face),
            foot: crate::doors::mount(&g.lever),
        });
        let slits = self.traps.iter().map(|t| {
            let before = (
                t.slit.0.wrapping_add_signed(t.dir.0),
                t.slit.1.wrapping_add_signed(t.dir.1),
            );
            Fitting {
                face: (before, (-t.dir.0, -t.dir.1)),
                foot: crate::traps::mouth(t),
            }
        });
        levers.chain(slits).collect()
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
