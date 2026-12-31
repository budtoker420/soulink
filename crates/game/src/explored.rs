//! What the player has seen of the floor they are on: the fog of war. The map
//! shows a tile only once it is marked here.
//!
//! Pure logic: no drawing. One of these belongs to one floor and starts with
//! nothing seen.

use engine::glam::Vec2;

use crate::grid::TileGrid;

/// How far the player sees for the map, in tiles from their eye to a tile's
/// middle. The enemy bar's reach ([`crate::hud::SIGHT_RANGE`]), so any foe
/// the player can pick out stands on mapped ground. It is a little under
/// twice the reach of a wall torch, so a room is mapped whole from most
/// places inside it, yet well short of where the fog swallows the view, so
/// a long corridor still has to be walked to be mapped.
pub const SIGHT_RADIUS: f32 = 9.0;

/// Where in a tile a line of sight may end for the tile to count as seen,
/// as offsets from its top-left corner: the middle first, then near each
/// corner, so a tile glimpsed past the edge of a doorway is seen too.
const SIGHT_POINTS: [(f32, f32); 5] = [(0.5, 0.5), (0.2, 0.2), (0.8, 0.2), (0.2, 0.8), (0.8, 0.8)];

/// The eight tiles around a tile.
const AROUND: [(i32, i32); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];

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

    /// Every tile, row by row, seen or not: what a save keeps.
    pub fn bits(&self) -> &[bool] {
        &self.seen
    }

    /// A map of a `width` x `height` floor from its tiles row by row, as
    /// [`Explored::bits`] gives them. `None` if there are not exactly
    /// enough of them.
    pub fn from_bits(width: u32, height: u32, seen: Vec<bool>) -> Option<Self> {
        (seen.len() == width as usize * height as usize).then_some(Self {
            width,
            height,
            seen,
        })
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
    #[cfg(test)]
    pub fn count(&self) -> usize {
        self.seen.iter().filter(|&&s| s).count()
    }

    /// Marks every tile as seen.
    #[cfg(test)]
    pub fn reveal_all(&mut self) {
        self.seen.fill(true);
    }

    /// Marks what a player whose eye is at `eye` (in tile units, as
    /// [`crate::player::Player::pos`]) sees of `grid`, all the way round and
    /// out to `radius` tiles. Returns how many tiles were news.
    ///
    /// An open tile is seen when a straight line from the eye reaches it
    /// without crossing anything that [`TileGrid::blocks`]: walls and unfound
    /// secret doors stop sight, doors do not, and two walls that meet at a
    /// corner leave no gap to see through. A blocking tile is seen when an
    /// open tile around it, diagonals included, has been seen, so what is
    /// mapped comes with its walls. Nothing is ever unmarked.
    ///
    /// An eye that is not finite, off the floor or inside a wall, or a
    /// radius that is negative or not finite, sees nothing.
    pub fn reveal_from(&mut self, grid: &impl TileGrid, eye: Vec2, radius: f32) -> usize {
        if !eye.is_finite() || !radius.is_finite() || radius < 0.0 {
            return 0;
        }
        let here = (eye.x.floor() as i32, eye.y.floor() as i32);
        if self.index(here.0, here.1).is_none() || grid.blocks(here.0, here.1) {
            return 0;
        }
        let (width, height) = (self.width as i32, self.height as i32);
        let x0 = ((eye.x - radius).floor() as i32).max(0);
        let x1 = ((eye.x + radius).ceil() as i32).min(width - 1);
        let y0 = ((eye.y - radius).floor() as i32).max(0);
        let y1 = ((eye.y + radius).ceil() as i32).min(height - 1);
        let mut news = 0;
        for y in y0..=y1 {
            for x in x0..=x1 {
                if grid.blocks(x, y) {
                    continue;
                }
                if !self.is_seen(x, y) {
                    let middle = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                    let in_view = (x, y) == here
                        || (middle.distance_squared(eye) <= radius * radius
                            && in_sight(grid, eye, (x, y)));
                    if !in_view {
                        continue;
                    }
                    self.mark(x, y);
                    news += 1;
                }
                // Also for a tile seen before: it may have been a hidden door
                // seen as a wall, whose far side was not mapped then.
                news += self.mark_walls_around(grid, x, y);
            }
        }
        news
    }

    /// Marks what a player would have seen after walking everywhere they can
    /// get to on foot from the tile `from`, looking around from the middle
    /// of every tile on the way with a sight of `radius`. Returns how many
    /// tiles were news. Behind an unfound secret door is out of reach and
    /// out of sight; from a tile that blocks, nothing is reached.
    pub fn reveal_reachable(
        &mut self,
        grid: &impl TileGrid,
        from: (i32, i32),
        radius: f32,
    ) -> usize {
        let Some(start) = self.index(from.0, from.1) else {
            return 0;
        };
        if grid.blocks(from.0, from.1) {
            return 0;
        }
        let mut reached = vec![false; self.seen.len()];
        reached[start] = true;
        let mut queue = vec![from];
        let mut news = 0;
        while let Some((x, y)) = queue.pop() {
            news += self.reveal_from(grid, Vec2::new(x as f32 + 0.5, y as f32 + 0.5), radius);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if let Some(i) = self.index(nx, ny)
                    && !reached[i]
                    && !grid.blocks(nx, ny)
                {
                    reached[i] = true;
                    queue.push((nx, ny));
                }
            }
        }
        news
    }

    /// Marks the whole of `grid`: what a player would have seen after
    /// standing on every open tile of it, with a sight of `radius`, those
    /// behind doors still shut and all.
    pub fn reveal_whole(&mut self, grid: &impl TileGrid, radius: f32) {
        for y in 0..self.height as i32 {
            for x in 0..self.width as i32 {
                self.reveal_from(grid, Vec2::new(x as f32 + 0.5, y as f32 + 0.5), radius);
            }
        }
    }

    /// Marks the blocking tiles around the open tile at `(x, y)`. Returns how
    /// many were news.
    fn mark_walls_around(&mut self, grid: &impl TileGrid, x: i32, y: i32) -> usize {
        let mut news = 0;
        for (dx, dy) in AROUND {
            let (nx, ny) = (x + dx, y + dy);
            if grid.blocks(nx, ny) && self.mark(nx, ny) {
                news += 1;
            }
        }
        news
    }
}

/// Whether a straight line from `eye` reaches any of the tile's
/// [`SIGHT_POINTS`] without crossing a blocking tile.
fn in_sight(grid: &impl TileGrid, eye: Vec2, tile: (i32, i32)) -> bool {
    SIGHT_POINTS.iter().any(|&(ox, oy)| {
        let point = Vec2::new(tile.0 as f32 + ox, tile.1 as f32 + oy);
        clear_line(grid, eye, point, tile)
    })
}

/// Whether the straight line from `from` to `to`, which lies in `target`,
/// crosses no blocking tile on its way there.
///
/// The line is walked tile by tile through every tile it touches, stepping
/// across one edge at a time, so it cannot slip between two walls that meet
/// only at a corner: passing exactly through the corner counts as entering
/// one of them.
fn clear_line(grid: &impl TileGrid, from: Vec2, to: Vec2, target: (i32, i32)) -> bool {
    let mut tile = (from.x.floor() as i32, from.y.floor() as i32);
    let d = to - from;
    let axis = |p: f32, d: f32, t: i32| -> (i32, f32, f32) {
        // Step direction, the line's progress (0 to 1) to the first edge
        // crossed on this axis, and the progress between crossings.
        if d > 0.0 {
            (1, (t as f32 + 1.0 - p) / d, 1.0 / d)
        } else if d < 0.0 {
            (-1, (p - t as f32) / -d, -1.0 / d)
        } else {
            (0, f32::INFINITY, f32::INFINITY)
        }
    };
    let (step_x, mut next_x, delta_x) = axis(from.x, d.x, tile.0);
    let (step_y, mut next_y, delta_y) = axis(from.y, d.y, tile.1);
    // A line from one tile to another crosses exactly this many edges.
    let edges = (target.0 - tile.0).abs() + (target.1 - tile.1).abs();
    for _ in 0..edges {
        if next_x < next_y {
            tile.0 += step_x;
            next_x += delta_x;
        } else {
            tile.1 += step_y;
            next_y += delta_y;
        }
        if tile == target {
            return true;
        }
        if grid.blocks(tile.0, tile.1) {
            return false;
        }
    }
    tile == target
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use dungeon::Floor;
    use engine::{InputState, KeyCode};

    use super::*;
    use crate::{
        grid::AsciiGrid,
        player::Player,
        run::Run,
        world::{self, Phase, World},
    };

    /// The tiles of `grid` marked in `e`, as a picture: `#`/`.` seen, `?` not.
    fn picture(e: &Explored, grid: &impl TileGrid) -> String {
        let (w, h) = grid.size();
        let mut s = String::new();
        for y in 0..h as i32 {
            for x in 0..w as i32 {
                s.push(match (e.is_seen(x, y), grid.blocks(x, y)) {
                    (false, _) => '?',
                    (true, true) => '#',
                    (true, false) => '.',
                });
            }
            s.push('\n');
        }
        s
    }

    /// What is seen of `grid` from `eye` with a fresh map.
    fn seen_from(grid: &impl TileGrid, eye: Vec2, radius: f32) -> Explored {
        let mut e = Explored::for_grid(grid);
        let news = e.reveal_from(grid, eye, radius);
        assert_eq!(news, e.count());
        e
    }

    /// Eyes all over the open rectangle `x0..=x1` by `y0..=y1` (in tiles),
    /// kept a body's width clear of its edges.
    fn eyes_in(x0: i32, y0: i32, x1: i32, y1: i32) -> Vec<Vec2> {
        let mut eyes = Vec::new();
        let inset = crate::player::RADIUS;
        let (w, h) = ((x1 + 1 - x0) as f32, (y1 + 1 - y0) as f32);
        for i in 0..=8 {
            for j in 0..=8 {
                eyes.push(Vec2::new(
                    x0 as f32 + inset + (w - 2.0 * inset) * i as f32 / 8.0,
                    y0 as f32 + inset + (h - 2.0 * inset) * j as f32 / 8.0,
                ));
            }
        }
        eyes
    }

    #[test]
    fn a_room_is_seen_whole_with_its_walls_and_nothing_past_them() {
        let grid = AsciiGrid::new(&[
            "############",
            "#....#.....#",
            "#....#.....#",
            "#....#.....#",
            "#....#.....#",
            "############",
        ]);
        for eye in eyes_in(1, 1, 4, 4) {
            let e = seen_from(&grid, eye, SIGHT_RADIUS);
            assert_eq!(
                picture(&e, &grid),
                "\
                ######??????\n\
                #....#??????\n\
                #....#??????\n\
                #....#??????\n\
                #....#??????\n\
                ######??????\n",
                "from {eye}"
            );
        }
    }

    #[test]
    fn a_doorway_shows_the_corridor_beyond_it() {
        let grid = AsciiGrid::new(&[
            "###############",
            "#...#######...#",
            "#...+.........#",
            "#...#######...#",
            "###############",
        ]);
        let e = seen_from(&grid, Vec2::new(1.5, 2.5), SIGHT_RADIUS);
        assert_eq!(
            picture(&e, &grid),
            "\
            #####??????????\n\
            #...#######????\n\
            #..........????\n\
            #...#######????\n\
            #####??????????\n",
            "the corridor's far walls border only walls"
        );
    }

    #[test]
    fn sight_stops_at_the_radius() {
        let grid = AsciiGrid::new(&[
            "################################",
            "#..............................#",
            "################################",
        ]);
        let e = seen_from(&grid, Vec2::new(1.5, 1.5), 5.0);
        for x in 1..=6 {
            assert!(e.is_seen(x, 1), "{x} is within 5 tiles");
        }
        for x in 7..31 {
            assert!(!e.is_seen(x, 1), "{x} is past 5 tiles");
        }
        // The last tile seen comes with its walls, and no more of them.
        assert!(e.is_seen(7, 0) && e.is_seen(7, 2));
        assert!(!e.is_seen(8, 0) && !e.is_seen(8, 2));

        // With no reach at all the tile underfoot is still seen.
        let e = seen_from(&grid, Vec2::new(10.1, 1.9), 0.0);
        assert!(e.is_seen(10, 1));
        assert!(!e.is_seen(9, 1) && !e.is_seen(11, 1));
        assert_eq!(e.count(), 7, "the tile and the six walls around it");

        // The game's own sight reaches nine tiles.
        let e = seen_from(&grid, Vec2::new(1.5, 1.5), SIGHT_RADIUS);
        assert!(e.is_seen(10, 1) && !e.is_seen(11, 1));
    }

    #[test]
    fn a_bend_in_a_corridor_hides_what_is_round_it() {
        let grid = AsciiGrid::new(&[
            "##########",
            "#........#",
            "#.########",
            "#.########",
            "#.########",
            "#.########",
            "#.########",
            "#.########",
            "##########",
        ]);
        // Three tiles and more back from the bend, from either side of the
        // corridor.
        for y in [5.5, 6.5, 7.5] {
            for x in [1.28, 1.5, 1.72] {
                let e = seen_from(&grid, Vec2::new(x, y), SIGHT_RADIUS);
                assert_eq!(
                    picture(&e, &grid),
                    "\
                    ###???????\n\
                    #.????????\n\
                    #.#???????\n\
                    #.#???????\n\
                    #.#???????\n\
                    #.#???????\n\
                    #.#???????\n\
                    #.#???????\n\
                    ###???????\n",
                    "from ({x}, {y})"
                );
            }
        }
        // Closer, a glimpse past the corner; round it, the rest shows.
        let e = seen_from(&grid, Vec2::new(1.3, 2.5), SIGHT_RADIUS);
        assert!(e.is_seen(2, 1) && !e.is_seen(5, 1));
        let e = seen_from(&grid, Vec2::new(1.5, 1.5), SIGHT_RADIUS);
        assert!((1..=8).all(|x| e.is_seen(x, 1)));
    }

    #[test]
    fn walls_meeting_at_a_corner_leave_no_gap_to_see_through() {
        let grid = AsciiGrid::new(&[
            "#########",
            "#...#####",
            "#...#####",
            "#...#####",
            "####....#",
            "####....#",
            "####....#",
            "#########",
        ]);
        // Eyes on the exact diagonal through the corner, and all about.
        let mut eyes = eyes_in(1, 1, 3, 3);
        eyes.extend([1.5, 2.0, 2.5, 3.0, 3.5, 3.72].map(|t| Vec2::new(t, t)));
        for eye in eyes {
            let e = seen_from(&grid, eye, SIGHT_RADIUS);
            assert_eq!(
                picture(&e, &grid),
                "\
                #####????\n\
                #...#????\n\
                #...#????\n\
                #...#????\n\
                ####?????\n\
                ?????????\n\
                ?????????\n\
                ?????????\n",
                "from {eye}"
            );
        }
        // And the same the other way.
        let mut eyes = eyes_in(4, 4, 7, 6);
        eyes.extend([4.28, 4.5, 5.0].map(|t| Vec2::new(t, t)));
        for eye in eyes {
            let e = seen_from(&grid, eye, SIGHT_RADIUS);
            assert!(!(1..=3).any(|y| (1..=3).any(|x| e.is_seen(x, y))), "{eye}");
        }
    }

    #[test]
    fn a_secret_room_stays_dark_until_its_door_is_found() {
        let hidden = AsciiGrid::new(&[
            "##########",
            "#....#...#",
            "#....S...#",
            "#....#...#",
            "##########",
        ]);
        let found = AsciiGrid::new(&[
            "##########",
            "#....#...#",
            "#....+...#",
            "#....#...#",
            "##########",
        ]);
        let eye = Vec2::new(2.5, 2.5);
        let mut e = seen_from(&hidden, eye, SIGHT_RADIUS);
        assert_eq!(
            picture(&e, &hidden),
            "\
            ######????\n\
            #....#????\n\
            #....#????\n\
            #....#????\n\
            ######????\n"
        );
        // Looking again changes nothing while the door is hidden.
        assert_eq!(e.reveal_from(&hidden, eye, SIGHT_RADIUS), 0);

        // Found, the door lets sight through from the same spot.
        assert!(e.reveal_from(&found, eye, SIGHT_RADIUS) > 0);
        assert!((5..=9).all(|x| e.is_seen(x, 2)));
        // And from the doorway the whole room shows.
        e.reveal_from(&found, Vec2::new(5.5, 2.5), SIGHT_RADIUS);
        assert_eq!(
            picture(&e, &found),
            "\
            ##########\n\
            #....#...#\n\
            #........#\n\
            #....#...#\n\
            ##########\n"
        );
    }

    #[test]
    fn a_found_door_seen_as_a_wall_brings_in_its_far_walls() {
        // The door was mapped as a wall from the corridor; found while the
        // room behind it is out of sight, its far side's walls are still
        // what borders a seen open tile.
        let hidden = AsciiGrid::new(&["#######", "#....S.", "#######"]);
        let found = AsciiGrid::new(&["#######", "#....+.", "#######"]);
        let mut e = seen_from(&hidden, Vec2::new(1.5, 1.5), SIGHT_RADIUS);
        assert!(e.is_seen(5, 1) && !e.is_seen(6, 0));
        e.reveal_from(&found, Vec2::new(1.5, 1.5), 4.0);
        assert!(e.is_seen(6, 0) && e.is_seen(6, 2));
        assert!(!e.is_seen(6, 1), "the open tile past it is out of range");
    }

    #[test]
    fn seen_stays_seen_and_only_news_is_counted() {
        let grid = AsciiGrid::new(&[
            "##############",
            "#....#.......#",
            "#....+.......#",
            "#....#.......#",
            "##############",
        ]);
        let mut e = Explored::for_grid(&grid);
        let a = Vec2::new(1.5, 1.5);
        let first = e.reveal_from(&grid, a, SIGHT_RADIUS);
        assert!(first > 0);
        assert_eq!(first, e.count());
        assert_eq!(e.reveal_from(&grid, a, SIGHT_RADIUS), 0);
        let before = e.clone();

        let b = Vec2::new(11.5, 3.5);
        let second = e.reveal_from(&grid, b, SIGHT_RADIUS);
        assert!(second > 0);
        assert_eq!(e.count(), first + second);
        let (w, h) = e.size();
        for y in 0..h as i32 {
            for x in 0..w as i32 {
                assert!(
                    !before.is_seen(x, y) || e.is_seen(x, y),
                    "({x}, {y}) was forgotten"
                );
            }
        }
        // A smaller look from the same spots adds nothing.
        assert_eq!(e.reveal_from(&grid, a, 2.0), 0);
        assert_eq!(e.reveal_from(&grid, b, 2.0), 0);
        // Everything open is seen from somewhere, and stays seen.
        assert_eq!(e.reveal_from(&grid, Vec2::new(6.5, 2.5), SIGHT_RADIUS), 0);
        assert_eq!(e.count(), 14 * 5);
    }

    #[test]
    fn bad_eyes_and_radii_see_nothing() {
        let grid = AsciiGrid::new(&["#####", "#...#", "#...#", "#####"]);
        let mut e = Explored::for_grid(&grid);
        let ok = Vec2::new(2.5, 1.5);
        for eye in [
            Vec2::new(f32::NAN, 1.5),
            Vec2::new(2.5, f32::INFINITY),
            Vec2::new(f32::NEG_INFINITY, f32::NAN),
            Vec2::new(-0.5, 1.5),
            Vec2::new(2.5, -3.0),
            Vec2::new(5.0, 1.5),
            Vec2::new(1e30, -1e30),
            Vec2::new(3e9, 3e9),
            Vec2::new(0.5, 0.5),
            Vec2::new(4.0, 2.0),
        ] {
            assert_eq!(e.reveal_from(&grid, eye, SIGHT_RADIUS), 0, "{eye}");
        }
        for radius in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -1.0, -0.0001] {
            assert_eq!(e.reveal_from(&grid, ok, radius), 0, "{radius}");
        }
        assert_eq!(e.reveal_reachable(&grid, (-1, 1), SIGHT_RADIUS), 0);
        assert_eq!(e.reveal_reachable(&grid, (0, 0), SIGHT_RADIUS), 0);
        assert_eq!(e.reveal_reachable(&grid, (1, 1), f32::NAN), 0);
        assert_eq!(e.count(), 0);

        // A huge but finite reach is no trouble.
        assert_eq!(e.reveal_from(&grid, ok, 1e30), 20);
        // Nor is a map the wrong size for the grid, or of nothing at all.
        let mut small = Explored::new(2, 2);
        small.reveal_from(&grid, Vec2::new(1.5, 1.5), SIGHT_RADIUS);
        assert!(small.is_seen(1, 1) && small.is_seen(0, 0));
        let mut empty = Explored::new(0, 0);
        assert_eq!(empty.reveal_from(&grid, ok, SIGHT_RADIUS), 0);
        assert_eq!(empty.reveal_reachable(&grid, (1, 1), SIGHT_RADIUS), 0);
    }

    #[test]
    fn walking_everywhere_maps_all_but_hidden_rooms() {
        let rows = [
            "################",
            "#....#.........#",
            "#....+....######",
            "#....#....S....#",
            "###########....#",
            "#..#########...#",
            "################",
        ];
        let hidden = AsciiGrid::new(&rows);
        let mut e = Explored::for_grid(&hidden);
        assert!(e.reveal_reachable(&hidden, (1, 1), SIGHT_RADIUS) > 0);
        assert_eq!(
            picture(&e, &hidden),
            "\
            ################\n\
            #....#.........#\n\
            #.........######\n\
            #....#....#?????\n\
            ###########?????\n\
            ????????????????\n\
            ????????????????\n"
        );
        // Walking again finds nothing new.
        assert_eq!(e.reveal_reachable(&hidden, (8, 1), SIGHT_RADIUS), 0);

        let opened = rows.map(|r| r.replace('S', "+"));
        let found = AsciiGrid::new(&opened.each_ref().map(String::as_str));
        assert!(e.reveal_reachable(&found, (1, 1), SIGHT_RADIUS) > 0);
        assert_eq!(
            picture(&e, &found),
            "\
            ################\n\
            #....#.........#\n\
            #.........######\n\
            #....#.........#\n\
            ###########....#\n\
            ??????????##...#\n\
            ???????????#####\n",
            "the sealed pocket stays dark: it cannot be walked to"
        );
    }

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

    // ----- on generated floors, in play --------------------------------------

    const DT: f32 = 1.0 / 60.0;

    fn centre(tile: (i32, i32)) -> Vec2 {
        Vec2::new(tile.0 as f32 + 0.5, tile.1 as f32 + 0.5)
    }

    fn entrance(floor: &Floor) -> (i32, i32) {
        (floor.entrance.0 as i32, floor.entrance.1 as i32)
    }

    fn ticks(world: &mut World, keys: &[KeyCode], n: u32) {
        let mut input = InputState::default();
        for &k in keys {
            input.key(k, true);
        }
        for _ in 0..n {
            world.tick(&input, DT);
            input.end_tick();
        }
    }

    fn ticks_for(seconds: f32) -> u32 {
        (seconds / DT).ceil() as u32 + 1
    }

    /// Every walkable tile reachable on foot from `from`, each with the step
    /// it was first reached from.
    fn walk_from(
        floor: &Floor,
        from: (i32, i32),
    ) -> std::collections::HashMap<(i32, i32), (i32, i32)> {
        let mut came_from = std::collections::HashMap::from([(from, from)]);
        let mut queue = std::collections::VecDeque::from([from]);
        while let Some((x, y)) = queue.pop_front() {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let next = (x + dx, y + dy);
                if !floor.blocks(next.0, next.1) && !came_from.contains_key(&next) {
                    came_from.insert(next, (x, y));
                    queue.push_back(next);
                }
            }
        }
        came_from
    }

    /// What a fresh map of `floor` holds after one look from `eye`.
    fn first_look(floor: &Floor, eye: Vec2) -> Explored {
        let mut e = Explored::for_grid(floor);
        e.reveal_from(floor, eye, SIGHT_RADIUS);
        e
    }

    fn open_seen(e: &Explored, floor: &Floor) -> HashSet<(i32, i32)> {
        let mut out = HashSet::new();
        for y in 0..floor.height as i32 {
            for x in 0..floor.width as i32 {
                if e.is_seen(x, y) && !floor.blocks(x, y) {
                    out.insert((x, y));
                }
            }
        }
        out
    }

    fn calm(run: Run) -> World {
        let mut world = World::new(run);
        world.combat.enemies.clear();
        world
    }

    #[test]
    fn a_new_world_has_seen_round_its_entrance_and_no_further() {
        for seed in 1..=8 {
            let world = World::new(Run::new(seed));
            let floor = &world.floor;
            let (ex, ey) = entrance(floor);
            assert_eq!(world.explored.size(), (floor.width, floor.height));
            for (dx, dy) in AROUND.into_iter().chain([(0, 0)]) {
                assert!(world.explored.is_seen(ex + dx, ey + dy), "seed {seed}");
            }
            let seen = open_seen(&world.explored, floor);
            for &(x, y) in &seen {
                assert!(
                    centre((x, y)).distance(centre((ex, ey))) <= SIGHT_RADIUS,
                    "seed {seed}: ({x}, {y}) is out of sight"
                );
            }
            let reachable = walk_from(floor, (ex, ey)).len();
            assert!(
                seen.len() * 3 < reachable,
                "seed {seed}: {} of {reachable} tiles seen at the start",
                seen.len()
            );
            assert_eq!(world.explored, first_look(floor, world.player.pos));
        }
    }

    #[test]
    fn walking_maps_the_way() {
        for seed in [1, 2, 3, 7, 42] {
            let mut world = calm(Run::new(seed));
            let start = world.explored.count();
            let (from, to) = (entrance(&world.floor), {
                let s = world.floor.stairs;
                (s.0 as i32, s.1 as i32)
            });
            let came_from = walk_from(&world.floor, from);
            let mut path = vec![to];
            while *path.last().unwrap() != from {
                path.push(came_from[path.last().unwrap()]);
            }
            path.reverse();
            let mut before = world.explored.clone();
            for &tile in &path {
                world.player = Player::new(centre(tile), 0.0);
                ticks(&mut world, &[], 1);
                assert!(world.explored.is_seen(tile.0, tile.1), "seed {seed}");
                let (w, h) = before.size();
                for y in 0..h as i32 {
                    for x in 0..w as i32 {
                        assert!(!before.is_seen(x, y) || world.explored.is_seen(x, y));
                    }
                }
                before = world.explored.clone();
            }
            assert!(world.explored.count() > start, "seed {seed}");

            // Walking for real maps as the player goes.
            let mut world = calm(Run::new(seed));
            let start = world.explored.clone();
            ticks(&mut world, &[KeyCode::KeyW, KeyCode::ShiftLeft], 240);
            let p = world.player.pos;
            assert!(
                p.distance(centre(entrance(&world.floor))) > 2.0,
                "seed {seed}"
            );
            let mut expected = start;
            expected.reveal_from(&world.floor, p, SIGHT_RADIUS);
            assert!(
                world
                    .explored
                    .is_seen(p.x.floor() as i32, p.y.floor() as i32)
            );
            assert!(world.explored.count() >= expected.count());
        }
    }

    #[test]
    fn each_floor_down_starts_a_fresh_map() {
        for seed in [1, 4, 9] {
            let mut world = calm(Run::new(seed));
            world.explore_everything();
            let top = world.explored.count();
            world.player = Player::new(
                centre((world.floor.stairs.0 as i32, world.floor.stairs.1 as i32)),
                0.0,
            );
            ticks(&mut world, &[world::USE_KEY], 1);
            ticks(&mut world, &[], ticks_for(world::FADE_TIME));
            assert_eq!(world.run.depth, 2);
            assert!(matches!(world.phase, Phase::Arriving { .. }));
            world.combat.enemies.clear();
            assert_eq!(world.explored, first_look(&world.floor, world.player.pos));
            assert!(world.explored.count() * 3 < top, "seed {seed}");

            // Arriving, the player can already move and the map follows.
            let far = *walk_from(&world.floor, entrance(&world.floor))
                .keys()
                .max_by_key(|t| (t.0 - entrance(&world.floor).0).abs())
                .unwrap();
            assert!(!world.explored.is_seen(far.0, far.1));
            world.player = Player::new(centre(far), 0.0);
            ticks(&mut world, &[], 1);
            assert!(matches!(world.phase, Phase::Arriving { .. }));
            assert!(world.explored.is_seen(far.0, far.1), "seed {seed}");
        }
    }

    #[test]
    fn a_new_run_after_death_starts_a_fresh_map() {
        let mut world = calm(Run::at_depth(8, 3));
        world.explore_everything();
        world.phase = Phase::Dead {
            t: world::DEATH_PAUSE,
        };
        ticks(&mut world, &[KeyCode::Enter], 1);
        assert_eq!(world.phase, Phase::Playing);
        // The new run starts in town, which is known ground: all of it is
        // on the map, and none of the old floor.
        assert!(world.town.is_some());
        let known = world.explored.clone();
        world.explore_everything();
        assert_eq!(world.explored, known);
        // Its first floor starts unseen.
        world.leave_town();
        assert_eq!(world.run.depth, 1);
        assert_eq!(world.player.pos, centre(entrance(&world.floor)));
        assert_eq!(world.explored, first_look(&world.floor, world.player.pos));
    }

    #[test]
    fn a_floor_chart_maps_the_floor_but_no_secret_room_and_is_kept_if_no_use() {
        use crate::{
            items::{Consumable, Place},
            potions::{Drink, on_the_belt},
            save::format::Save,
        };
        let read = |world: &mut World| {
            on_the_belt(world, Consumable::FloorChart);
            let got = world.drink_belt(0);
            let left = world.character.inventory.get(Place::Belt(0));
            assert_eq!(left.is_none(), matches!(got, Drink::Drank(_)), "{got:?}");
            got
        };
        let mut secret_rooms = 0;
        for seed in 1..=12 {
            let mut world = calm(Run::at_depth(seed, 1 + seed as u32 % 5));
            assert!(matches!(read(&mut world), Drink::Drank(_)), "seed {seed}");
            let floor = &world.floor;
            let reachable = walk_from(floor, entrance(floor)).into_keys();
            let seen = open_seen(&world.explored, floor);
            assert_eq!(seen, reachable.collect::<HashSet<_>>(), "seed {seed}");
            for room in floor.rooms.iter().filter(|r| r.secret) {
                secret_rooms += 1;
                assert!(!seen.iter().any(|&(x, y)| room.contains(x as u32, y as u32)));
            }
            // A second has nothing to add, and the map is kept in a save.
            assert_eq!(read(&mut world), Drink::Refused("It shows nothing new"));
            let text = world.to_save(5).unwrap().to_text();
            let back = World::from_save(&Save::parse(&text).unwrap());
            assert_eq!(back.explored, world.explored, "seed {seed}");
            world.combat.fighter.health = 0.0;
            assert_eq!(read(&mut world), Drink::Refused("You are dead"));
        }
        assert!(secret_rooms > 0);
        let mut town = World::new(Run::new(1));
        town.enter_town(1);
        let known = Drink::Refused("You know your way about town");
        assert_eq!(read(&mut town), known);
    }

    #[test]
    fn exploring_everything_maps_where_the_player_can_walk_and_no_more() {
        let mut secret_floors = 0;
        for seed in 1..=12 {
            let mut world = World::new(Run::at_depth(seed, 1 + seed as u32 % 5));
            world.explore_everything();
            let floor = &world.floor;
            let reachable = walk_from(floor, entrance(floor));
            let seen = open_seen(&world.explored, floor);
            assert_eq!(
                seen,
                reachable.keys().copied().collect::<HashSet<_>>(),
                "seed {seed}"
            );
            // With the walls round all of it.
            for &(x, y) in reachable.keys() {
                for (dx, dy) in AROUND {
                    assert!(
                        world.explored.is_seen(x + dx, y + dy) || !floor.blocks(x + dx, y + dy)
                    );
                }
            }
            let secret: Vec<_> = floor.rooms.iter().filter(|r| r.secret).copied().collect();
            if secret.is_empty() {
                continue;
            }
            secret_floors += 1;
            for room in &secret {
                assert!(!seen.iter().any(|&(x, y)| room.contains(x as u32, y as u32)));
            }

            // With every secret door found, the secret rooms are on the map.
            let mut world = World::new(Run::at_depth(seed, 1 + seed as u32 % 5));
            for (x, y) in world.floor.secret_doors() {
                world.floor.reveal_secret_door(x, y);
            }
            world.explore_everything();
            for room in &secret {
                for y in room.y..room.y + room.h {
                    for x in room.x..room.x + room.w {
                        assert!(world.explored.is_seen(x as i32, y as i32), "seed {seed}");
                    }
                }
            }
        }
        assert!(
            secret_floors >= 5,
            "only {secret_floors} floors had a secret room"
        );
    }
}
