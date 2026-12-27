//! Moving a circle through the tile grid without passing through walls.
//!
//! Positions are in tile units on the ground plane: `x` east, `y` south
//! (the floor's row index), so tile `(tx, ty)` covers `[tx, tx+1) x [ty, ty+1)`.

use engine::glam::Vec2;

use crate::grid::TileGrid;

/// How far past contact a push-out goes, so the next check sees clear space.
const SKIN: f32 = 1e-4;

/// Moves a circle of `radius` from `pos` by `delta`, stopping at and sliding
/// along blocking tiles. The move is split into sub-steps no longer than half
/// the radius, so nothing can tunnel through a wall or a corner however fast it goes.
pub fn move_circle(grid: &impl TileGrid, pos: Vec2, delta: Vec2, radius: f32) -> Vec2 {
    if !delta.is_finite() {
        return pos;
    }
    let max_step = (radius * 0.5).max(1e-3);
    let steps = (delta.length() / max_step).ceil().clamp(1.0, 4096.0) as u32;
    let step = delta / steps as f32;
    let mut p = pos;
    for _ in 0..steps {
        p = resolve(grid, p + step, radius);
    }
    p
}

/// Pushes a circle at `p` out of any blocking tiles it overlaps.
pub fn resolve(grid: &impl TileGrid, mut p: Vec2, radius: f32) -> Vec2 {
    for _ in 0..8 {
        let mut moved = false;
        let (x0, x1) = ((p.x - radius).floor() as i32, (p.x + radius).floor() as i32);
        let (y0, y1) = ((p.y - radius).floor() as i32, (p.y + radius).floor() as i32);
        for ty in y0..=y1 {
            for tx in x0..=x1 {
                if !grid.blocks(tx, ty) {
                    continue;
                }
                let min = Vec2::new(tx as f32, ty as f32);
                let closest = p.clamp(min, min + Vec2::ONE);
                let away = p - closest;
                let dist2 = away.length_squared();
                if dist2 >= radius * radius {
                    continue;
                }
                if dist2 > 1e-12 {
                    let dist = dist2.sqrt();
                    p += away / dist * (radius - dist + SKIN);
                } else {
                    // Centre inside the tile: leave by the nearest open side.
                    p = push_out_of_tile(grid, p, tx, ty, radius);
                }
                moved = true;
            }
        }
        if !moved {
            break;
        }
    }
    p
}

fn push_out_of_tile(grid: &impl TileGrid, p: Vec2, tx: i32, ty: i32, radius: f32) -> Vec2 {
    let (fx, fy) = (tx as f32, ty as f32);
    let options = [
        (p.x - fx, Vec2::new(fx - radius - SKIN, p.y), (-1, 0)),
        (
            fx + 1.0 - p.x,
            Vec2::new(fx + 1.0 + radius + SKIN, p.y),
            (1, 0),
        ),
        (p.y - fy, Vec2::new(p.x, fy - radius - SKIN), (0, -1)),
        (
            fy + 1.0 - p.y,
            Vec2::new(p.x, fy + 1.0 + radius + SKIN),
            (0, 1),
        ),
    ];
    options
        .iter()
        .filter(|(_, _, (dx, dy))| !grid.blocks(tx + dx, ty + dy))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .or_else(|| options.iter().min_by(|a, b| a.0.total_cmp(&b.0)))
        .map_or(p, |o| o.1)
}

/// Whether a circle at `p` overlaps any blocking tile (with a small tolerance).
pub fn overlaps_wall(grid: &impl TileGrid, p: Vec2, radius: f32) -> bool {
    // So far out that no tile is named rightly, the ones round it say nothing.
    if grid.blocks(p.x.floor() as i32, p.y.floor() as i32) {
        return true;
    }
    let r = radius - 1e-3;
    let (x0, x1) = ((p.x - r).floor() as i32, (p.x + r).floor() as i32);
    let (y0, y1) = ((p.y - r).floor() as i32, (p.y + r).floor() as i32);
    (y0..=y1).any(|ty| {
        (x0..=x1).any(|tx| {
            if !grid.blocks(tx, ty) {
                return false;
            }
            let min = Vec2::new(tx as f32, ty as f32);
            (p - p.clamp(min, min + Vec2::ONE)).length_squared() < r * r
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::AsciiGrid;

    const R: f32 = 0.28;
    /// Run speed per 60 Hz tick, a bit over the game's real run speed.
    const FAST: f32 = 0.12;

    fn walk(grid: &AsciiGrid, start: Vec2, dir: Vec2, ticks: u32) -> Vec2 {
        let mut p = start;
        for _ in 0..ticks {
            p = move_circle(grid, p, dir.normalize() * FAST, R);
            assert!(!overlaps_wall(grid, p, R), "inside a wall at {p}");
        }
        p
    }

    fn tile_of(p: Vec2) -> (i32, i32) {
        (p.x.floor() as i32, p.y.floor() as i32)
    }

    #[test]
    fn walking_into_a_wall_stops_at_it() {
        let g = AsciiGrid::new(&["#####", "#...#", "#####"]);
        let p = walk(&g, Vec2::new(1.5, 1.5), Vec2::X, 100);
        assert!((p.x - (4.0 - R)).abs() < 0.01, "stopped at {p}");
        assert!((p.y - 1.5).abs() < 1e-4, "drifted sideways to {p}");
    }

    #[test]
    fn nowhere_off_the_grid_is_clear_of_walls() {
        let g = AsciiGrid::new(&["#####", "#...#", "#####"]);
        for far in [-1.0e30, -3.0e9, -5.0, 9.0, 3.0e9, 1.0e30] {
            assert!(overlaps_wall(&g, Vec2::new(far, 1.5), R), "{far}");
            assert!(overlaps_wall(&g, Vec2::new(1.5, far), R), "{far}");
        }
    }

    #[test]
    fn huge_single_move_cannot_tunnel() {
        let g = AsciiGrid::new(&["#####", "#.#.#", "#####"]);
        let p = move_circle(&g, Vec2::new(1.5, 1.5), Vec2::new(50.0, 0.0), R);
        assert_eq!(tile_of(p), (1, 1));
        assert!(!overlaps_wall(&g, p, R));
    }

    #[test]
    fn slides_along_a_wall() {
        let g = AsciiGrid::new(&["#######", "#.....#", "#.....#", "#######"]);
        // Push diagonally into the north wall: north motion stops, east motion continues.
        let start = Vec2::new(1.5, 1.5);
        let p = walk(&g, start, Vec2::new(1.0, -1.0), 15);
        assert!(
            (p.y - (1.0 + R)).abs() < 0.01,
            "not resting on the wall: {p}"
        );
        assert!(p.x > start.x + 0.8, "did not slide east: {p}");
    }

    #[test]
    fn cannot_cut_a_corner() {
        // Two open tiles touching only at a corner.
        let g = AsciiGrid::new(&["####", "#.##", "##.#", "####"]);
        let p = walk(&g, Vec2::new(1.5, 1.5), Vec2::new(1.0, 1.0), 200);
        assert_eq!(tile_of(p), (1, 1), "slipped through the corner to {p}");
    }

    #[test]
    fn rounds_an_outside_corner_without_snagging() {
        let g = AsciiGrid::new(&["#####", "#...#", "#.#.#", "#...#", "#####"]);
        // Walk south along the left corridor, then east along the bottom.
        let p = walk(&g, Vec2::new(1.5, 1.5), Vec2::Y, 40);
        let p = walk(&g, p, Vec2::X, 40);
        assert_eq!(tile_of(p), (3, 3));
    }

    #[test]
    fn passes_through_a_one_tile_corridor_and_a_door() {
        let g = AsciiGrid::new(&["#########", "#...+...#", "#########"]);
        let p = walk(&g, Vec2::new(1.5, 1.5), Vec2::X, 100);
        assert_eq!(tile_of(p), (7, 1), "blocked at {p}");
    }

    #[test]
    fn corridor_entrance_does_not_snag_when_slightly_off_centre() {
        let g = AsciiGrid::new(&["######", "#....#", "#.####", "#.####", "#....#", "######"]);
        // From the top room, walk south into the 1-wide corridor slightly off its centre line.
        let p = walk(&g, Vec2::new(1.4, 1.5), Vec2::Y, 60);
        assert_eq!(tile_of(p), (1, 4));
    }

    #[test]
    fn secret_door_blocks_like_a_wall() {
        let g = AsciiGrid::new(&["#######", "#..S..#", "#######"]);
        let p = walk(&g, Vec2::new(1.5, 1.5), Vec2::X, 100);
        assert!((p.x - (3.0 - R)).abs() < 0.01, "stopped at {p}");
    }

    #[test]
    fn stairs_are_walkable() {
        let g = AsciiGrid::new(&["#####", "#.>.#", "#####"]);
        let p = walk(&g, Vec2::new(1.5, 1.5), Vec2::X, 100);
        assert_eq!(tile_of(p), (3, 1));
    }

    #[test]
    fn outside_the_grid_is_solid() {
        let g = AsciiGrid::new(&["...", "...", "..."]);
        let p = walk(&g, Vec2::new(1.5, 1.5), Vec2::NEG_X, 100);
        assert!((p.x - R).abs() < 0.01);
    }

    #[test]
    fn starting_inside_a_wall_gets_pushed_out() {
        let g = AsciiGrid::new(&["#####", "#.#.#", "#####"]);
        let p = resolve(&g, Vec2::new(2.3, 1.5), R);
        assert!(!overlaps_wall(&g, p, R), "still overlapping at {p}");
    }

    #[test]
    fn nan_motion_is_ignored() {
        let g = AsciiGrid::new(&["###", "#.#", "###"]);
        let start = Vec2::new(1.5, 1.5);
        assert_eq!(move_circle(&g, start, Vec2::new(f32::NAN, 0.0), R), start);
    }
}
