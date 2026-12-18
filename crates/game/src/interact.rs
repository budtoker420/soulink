//! What the player is reaching for when they press the use key.

use engine::glam::Vec2;

use crate::grid::TileGrid;

/// How far the player can reach, in tiles, from the centre of their body.
pub const REACH: f32 = 1.3;

/// The first blocking tile along `dir` from `pos`, if one is within `reach`.
///
/// This is the wall (or hidden door) the player is looking at. `dir` need not
/// be normalised; a zero direction finds nothing.
pub fn facing_tile(grid: &impl TileGrid, pos: Vec2, dir: Vec2, reach: f32) -> Option<(i32, i32)> {
    let dir = dir.try_normalize()?;
    if !pos.is_finite() || !reach.is_finite() {
        return None;
    }
    // Walk the ray tile by tile (a grid traversal), so nothing is skipped
    // however shallow the angle.
    let mut tile = (pos.x.floor() as i32, pos.y.floor() as i32);
    let step = (dir.x.signum() as i32, dir.y.signum() as i32);
    // Distance along the ray between crossings of vertical / horizontal lines.
    let delta = Vec2::new(
        if dir.x != 0.0 {
            1.0 / dir.x.abs()
        } else {
            f32::INFINITY
        },
        if dir.y != 0.0 {
            1.0 / dir.y.abs()
        } else {
            f32::INFINITY
        },
    );
    let first = |p: f32, d: f32, t: i32| {
        if d > 0.0 {
            (t as f32 + 1.0 - p) / d
        } else if d < 0.0 {
            (p - t as f32) / -d
        } else {
            f32::INFINITY
        }
    };
    let mut next = Vec2::new(first(pos.x, dir.x, tile.0), first(pos.y, dir.y, tile.1));
    loop {
        let travelled = next.x.min(next.y);
        if travelled > reach {
            return None;
        }
        if next.x < next.y {
            tile.0 += step.0;
            next.x += delta.x;
        } else {
            tile.1 += step.1;
            next.y += delta.y;
        }
        if grid.blocks(tile.0, tile.1) {
            return Some(tile);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::AsciiGrid;

    fn room() -> AsciiGrid {
        AsciiGrid::new(&["#####", "#...#", "#...#", "#...#", "#####"])
    }

    #[test]
    fn finds_the_wall_straight_ahead() {
        let g = room();
        // Standing in the top-middle tile, facing north.
        let hit = facing_tile(&g, Vec2::new(2.5, 1.5), Vec2::new(0.0, -1.0), REACH);
        assert_eq!(hit, Some((2, 0)));
        let hit = facing_tile(&g, Vec2::new(3.5, 2.5), Vec2::new(1.0, 0.0), REACH);
        assert_eq!(hit, Some((4, 2)));
    }

    #[test]
    fn nothing_in_reach_across_the_room() {
        let g = room();
        // From the top row the south wall is 3.5 tiles away.
        assert_eq!(
            facing_tile(&g, Vec2::new(2.5, 1.5), Vec2::new(0.0, 1.0), REACH),
            None
        );
    }

    #[test]
    fn reach_is_measured_to_the_wall_face() {
        let g = room();
        let pos = Vec2::new(2.5, 2.5);
        // The north wall's face is 1.5 tiles away.
        assert_eq!(facing_tile(&g, pos, Vec2::new(0.0, -1.0), 1.49), None);
        assert_eq!(
            facing_tile(&g, pos, Vec2::new(0.0, -1.0), 1.51),
            Some((2, 0))
        );
    }

    #[test]
    fn shallow_angles_hit_the_nearer_wall() {
        let g = room();
        // Hugging the north wall and looking mostly east, slightly north:
        // the ray meets the north wall one tile along, not the east wall.
        let hit = facing_tile(&g, Vec2::new(1.5, 1.2), Vec2::new(1.0, -0.3), 3.0);
        assert_eq!(hit, Some((2, 0)));
    }

    #[test]
    fn a_secret_door_is_found_like_any_wall() {
        let g = AsciiGrid::new(&["#####", "#.S.#", "#####"]);
        let hit = facing_tile(&g, Vec2::new(1.5, 1.5), Vec2::new(1.0, 0.0), REACH);
        assert_eq!(hit, Some((2, 1)));
    }

    #[test]
    fn bad_input_finds_nothing() {
        let g = room();
        let pos = Vec2::new(2.5, 2.5);
        assert_eq!(facing_tile(&g, pos, Vec2::ZERO, REACH), None);
        assert_eq!(facing_tile(&g, pos, Vec2::new(f32::NAN, 1.0), REACH), None);
        assert_eq!(
            facing_tile(&g, Vec2::new(f32::NAN, 0.0), Vec2::X, REACH),
            None
        );
        assert_eq!(facing_tile(&g, pos, Vec2::X, f32::INFINITY), None);
    }
}
