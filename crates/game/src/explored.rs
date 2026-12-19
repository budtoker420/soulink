//! What the player has seen of the floor they are on: the fog of war. The map
//! shows a tile only once it is marked here.
//!
//! Pure logic: no drawing. One of these belongs to one floor and starts with
//! nothing seen.

// Until what reveals tiles and the map that reads them are both in.
#![allow(dead_code)]

use crate::grid::TileGrid;

/// Which tiles of a floor the player has seen, row-major like the floor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Explored {
    width: u32,
    height: u32,
    seen: Vec<bool>,
}

impl Explored {
    /// Nothing seen yet of a `width` x `height` floor.
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            seen: vec![false; width as usize * height as usize],
        }
    }

    /// Nothing seen yet of `grid`.
    pub fn for_grid(grid: &impl TileGrid) -> Self {
        let (width, height) = grid.size();
        Self::new(width, height)
    }

    /// Width and height in tiles.
    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return None;
        }
        Some(y as usize * self.width as usize + x as usize)
    }

    /// Whether the player has seen the tile at `(x, y)`. Nothing outside the
    /// floor is ever seen.
    pub fn is_seen(&self, x: i32, y: i32) -> bool {
        self.index(x, y).is_some_and(|i| self.seen[i])
    }

    /// Marks the tile at `(x, y)` as seen. Returns whether that was news;
    /// a tile outside the floor is ignored.
    pub fn mark(&mut self, x: i32, y: i32) -> bool {
        match self.index(x, y) {
            Some(i) if !self.seen[i] => {
                self.seen[i] = true;
                true
            }
            _ => false,
        }
    }

    /// How many tiles have been seen.
    pub fn count(&self) -> usize {
        self.seen.iter().filter(|&&s| s).count()
    }

    /// Marks every tile as seen.
    pub fn reveal_all(&mut self) {
        self.seen.fill(true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::AsciiGrid;

    #[test]
    fn a_new_floor_is_all_unseen() {
        let grid = AsciiGrid::new(&["#####", "#...#", "#####"]);
        let e = Explored::for_grid(&grid);
        assert_eq!(e.size(), (5, 3));
        assert_eq!(e.count(), 0);
        for y in 0..3 {
            for x in 0..5 {
                assert!(!e.is_seen(x, y));
            }
        }
    }

    #[test]
    fn marking_a_tile_is_news_only_once() {
        let mut e = Explored::new(4, 3);
        assert!(e.mark(3, 2));
        assert!(!e.mark(3, 2));
        assert!(e.is_seen(3, 2));
        assert!(!e.is_seen(2, 2), "its neighbours stay unseen");
        assert_eq!(e.count(), 1);
    }

    #[test]
    fn nothing_outside_the_floor_is_seen_or_marked() {
        let mut e = Explored::new(4, 3);
        for (x, y) in [(-1, 0), (0, -1), (4, 0), (0, 3), (i32::MAX, i32::MIN)] {
            assert!(!e.mark(x, y));
            assert!(!e.is_seen(x, y));
        }
        assert_eq!(e.count(), 0);
        // A row's end does not run on into the next row.
        e.mark(3, 0);
        assert!(!e.is_seen(-1, 1) && !e.is_seen(0, 1));
    }

    #[test]
    fn revealing_everything_sees_every_tile() {
        let mut e = Explored::new(4, 3);
        e.reveal_all();
        assert_eq!(e.count(), 12);
        assert!(e.is_seen(0, 0) && e.is_seen(3, 2));
        assert!(!e.is_seen(4, 2));
    }

    #[test]
    fn an_empty_floor_holds_nothing() {
        let mut e = Explored::new(0, 0);
        assert!(!e.mark(0, 0));
        assert_eq!(e.count(), 0);
    }
}
