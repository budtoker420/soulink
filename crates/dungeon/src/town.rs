//! [Town]: the one place in the game that is laid out by hand and not
//! generated. A market square under the open sky, inside the town's wall:
//! the wall and its gate along the north side with the portal before the
//! gate, houses round the other three sides, a well in the middle, and a
//! lane leading off south to a dead end where a cart stands. The merchant keeps a stall
//! on the west side of the square and the trainer a practice post on the
//! east; the jeweller sits behind a showcase in the square's north-east
//! corner. A corner at the lane's dead end is kept for one who trades out
//! of sight. No enemies, no chests, no secret doors, no stairs.

use crate::{Floor, FloorKind, Room, Tile};

/// The place, drawn as text. Whatever is not open ground is built on, and
/// its letter says with what (see [`Front`]): `#` a house, `W` the town's
/// wall, `G` the gate in it. `.` is open ground, and so is every other
/// letter, which marks what stands there (see [`Mark`]).
const PLAN: [&str; 17] = [
    "WWWWWWWWWWWWWGWWWWWWWWWWWWW",
    "######...............######",
    "######.......P.......######",
    "######...............######",
    "######.......@.......######",
    "#k........................#",
    "#.......................jJ#",
    "#.........................#",
    "#.l.......b..w..b.......l.#",
    "#..........n...n.........k#",
    "######...........d...######",
    "######Ms...l...l....T######",
    "######...............######",
    "############...############",
    "############...############",
    "############.cB############",
    "###########################",
];

/// The square from north to south, and the lane off it, as rooms.
const ROOMS: [Room; 4] = [
    Room {
        x: 6,
        y: 1,
        w: 15,
        h: 4,
        secret: false,
    },
    Room {
        x: 1,
        y: 5,
        w: 25,
        h: 5,
        secret: false,
    },
    Room {
        x: 6,
        y: 10,
        w: 15,
        h: 3,
        secret: false,
    },
    Room {
        x: 12,
        y: 13,
        w: 3,
        h: 3,
        secret: false,
    },
];

/// What a tile that is not open ground is built of, and so what faces the
/// square from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Front {
    /// A house: its front is on the square.
    House,
    /// The town's own wall: tall dressed stone.
    Rampart,
    /// The great gate in the town's wall, shut.
    Gate,
}

/// Something that stands on open ground in [Town].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mark {
    /// The portal back down into the dungeon.
    Portal,
    /// Where the player stands on arriving, in front of the portal.
    Arrival,
    Merchant,
    /// The merchant's stall, between the merchant and the square.
    Stall,
    Trainer,
    /// The trainer's practice post.
    Dummy,
    Brazier,
    /// The well in the middle of the square.
    Well,
    /// A lantern on a post.
    Lantern,
    /// The cart left standing in the lane.
    Cart,
    /// A heap of barrels, crates and sacks.
    Stack,
    Bench,
    Jeweller,
    /// The jeweller's showcase, between the jeweller and the square.
    Showcase,
    /// The black market trader's corner, at the dead end behind the cart.
    /// The game has somebody in it for a Thief and for nobody else.
    Smuggler,
}

impl Mark {
    /// The letter the plan marks it with.
    fn letter(self) -> char {
        match self {
            Mark::Portal => 'P',
            Mark::Arrival => '@',
            Mark::Merchant => 'M',
            Mark::Stall => 's',
            Mark::Trainer => 'T',
            Mark::Dummy => 'd',
            Mark::Brazier => 'b',
            Mark::Well => 'w',
            Mark::Lantern => 'l',
            Mark::Cart => 'c',
            Mark::Stack => 'k',
            Mark::Bench => 'n',
            Mark::Jeweller => 'J',
            Mark::Showcase => 'j',
            Mark::Smuggler => 'B',
        }
    }

    pub const ALL: [Mark; 15] = [
        Mark::Portal,
        Mark::Arrival,
        Mark::Merchant,
        Mark::Stall,
        Mark::Trainer,
        Mark::Dummy,
        Mark::Brazier,
        Mark::Well,
        Mark::Lantern,
        Mark::Cart,
        Mark::Stack,
        Mark::Bench,
        Mark::Jeweller,
        Mark::Showcase,
        Mark::Smuggler,
    ];

    /// Whether the player cannot walk through it. They arrive on open
    /// ground; everything else that is marked stands in the way.
    pub fn is_solid(self) -> bool {
        self != Mark::Arrival
    }
}

/// [Town] and where everything in it stands.
#[derive(Debug, Clone, PartialEq)]
pub struct TownPlan {
    /// The place itself: a [`FloorKind::Town`] floor with no spawns. Its
    /// entrance is where the player arrives; having no stairs, its
    /// [`Floor::stairs`] is the portal's tile.
    pub floor: Floor,
    /// What stands where, in row-major order.
    pub marks: Vec<(Mark, (u32, u32))>,
    /// What each tile is built of, row-major; `None` for open ground.
    fronts: Vec<Option<Front>>,
}

impl TownPlan {
    /// The tiles marked `mark`, in row-major order.
    pub fn all(&self, mark: Mark) -> impl Iterator<Item = (u32, u32)> + '_ {
        self.marks
            .iter()
            .filter(move |(m, _)| *m == mark)
            .map(|&(_, tile)| tile)
    }

    /// The one tile marked `mark`.
    ///
    /// # Panics
    /// If the plan marks none: every [`Mark`] is on it at least once.
    pub fn one(&self, mark: Mark) -> (u32, u32) {
        self.all(mark).next().expect("the plan marks it")
    }

    /// What the tile at `(x, y)` is built of: `None` for open ground, and
    /// a house for anything outside the plan (the town goes on beyond it).
    pub fn front(&self, x: i32, y: i32) -> Option<Front> {
        let f = &self.floor;
        if x < 0 || y < 0 || x >= f.width as i32 || y >= f.height as i32 {
            return Some(Front::House);
        }
        self.fronts[(y as u32 * f.width + x as u32) as usize]
    }
}

/// [Town]. Always the same.
pub fn town() -> TownPlan {
    let height = PLAN.len() as u32;
    let width = PLAN[0].len() as u32;
    let mut tiles = Vec::with_capacity((width * height) as usize);
    let mut fronts = Vec::with_capacity((width * height) as usize);
    let mut marks = Vec::new();
    for (y, row) in PLAN.iter().enumerate() {
        debug_assert_eq!(row.len() as u32, width);
        for (x, c) in row.chars().enumerate() {
            let front = match c {
                '#' => Some(Front::House),
                'W' => Some(Front::Rampart),
                'G' => Some(Front::Gate),
                _ => None,
            };
            fronts.push(front);
            tiles.push(if front.is_some() {
                Tile::Wall
            } else {
                Tile::Floor
            });
            if let Some(mark) = Mark::ALL.into_iter().find(|m| m.letter() == c) {
                marks.push((mark, (x as u32, y as u32)));
            }
        }
    }
    let find = |mark: Mark| {
        marks
            .iter()
            .find(|(m, _)| *m == mark)
            .map(|&(_, tile)| tile)
            .expect("the plan marks it")
    };
    let (portal, arrival) = (find(Mark::Portal), find(Mark::Arrival));
    TownPlan {
        floor: Floor {
            width,
            height,
            tiles,
            rooms: ROOMS.to_vec(),
            entrance: arrival,
            stairs: portal,
            depth: 1,
            kind: FloorKind::Town,
            boss_room: None,
            sub_boss_room: None,
            spawns: Vec::new(),
            gates: Vec::new(),
            barred: Vec::new(),
            traps: Vec::new(),
        },
        marks,
        fronts,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashSet, VecDeque};

    fn reachable(floor: &Floor, blocked: &[(u32, u32)]) -> HashSet<(u32, u32)> {
        let mut seen = HashSet::from([floor.entrance]);
        let mut queue = VecDeque::from([floor.entrance]);
        while let Some((x, y)) = queue.pop_front() {
            for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
                let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                let next = (nx as u32, ny as u32);
                if floor.tile(nx, ny).is_walkable() && !blocked.contains(&next) && seen.insert(next)
                {
                    queue.push_back(next);
                }
            }
        }
        seen
    }

    #[test]
    fn the_town_is_always_the_same_and_holds_no_danger() {
        let plan = town();
        assert_eq!(plan, town());
        let f = &plan.floor;
        assert_eq!(f.kind, FloorKind::Town);
        assert!(f.spawns.is_empty());
        assert!(f.secret_doors().is_empty());
        assert!(f.tiles().iter().all(|&t| t != Tile::StairsDown));
        assert_eq!(f.entrance, plan.one(Mark::Arrival));
        assert_eq!(f.stairs, plan.one(Mark::Portal));
        assert_eq!(f.tiles().len() as u32, f.width * f.height);
    }

    #[test]
    fn the_town_is_built_up_all_round() {
        let plan = town();
        let f = &plan.floor;
        let (w, h) = (f.width as i32, f.height as i32);
        for x in 0..w {
            assert_eq!(f.tile(x, 0), Tile::Wall);
            assert_eq!(f.tile(x, h - 1), Tile::Wall);
        }
        for y in 0..h {
            assert_eq!(f.tile(0, y), Tile::Wall);
            assert_eq!(f.tile(w - 1, y), Tile::Wall);
        }
        // Whatever blocks is built of something, and open ground of nothing.
        for y in -1..=h {
            for x in -1..=w {
                let open = f.tile(x, y).is_walkable();
                assert_eq!(plan.front(x, y).is_none(), open, "({x}, {y})");
            }
        }
        // The town's wall runs along the north side, with one gate in it,
        // and everything else is houses.
        let gates: Vec<i32> = (0..w)
            .filter(|&x| plan.front(x, 0) == Some(Front::Gate))
            .collect();
        assert_eq!(gates.len(), 1);
        for x in 0..w {
            assert_ne!(plan.front(x, 0), Some(Front::House));
            for y in 1..h {
                assert!(matches!(plan.front(x, y), None | Some(Front::House)));
            }
        }
        // The portal stands before the gate.
        assert_eq!(plan.one(Mark::Portal).0 as i32, gates[0]);
    }

    #[test]
    fn every_open_tile_is_in_one_room_and_every_room_is_open() {
        let f = town().floor;
        for y in 0..f.height {
            for x in 0..f.width {
                let rooms = f.rooms.iter().filter(|r| r.contains(x, y)).count();
                let open = f.tile(x as i32, y as i32).is_walkable();
                assert_eq!(rooms, usize::from(open), "({x}, {y})");
            }
        }
    }

    #[test]
    fn everything_stands_on_open_ground_on_a_tile_of_its_own() {
        let plan = town();
        let tiles: HashSet<_> = plan.marks.iter().map(|&(_, tile)| tile).collect();
        assert_eq!(tiles.len(), plan.marks.len());
        for &(mark, (x, y)) in &plan.marks {
            assert_eq!(plan.floor.tile(x as i32, y as i32), Tile::Floor, "{mark:?}");
        }
        for mark in Mark::ALL {
            assert!(
                plan.all(mark).next().is_some(),
                "{mark:?} is not on the plan"
            );
        }
        // One of each of the things there is one of.
        for mark in [
            Mark::Portal,
            Mark::Arrival,
            Mark::Merchant,
            Mark::Stall,
            Mark::Trainer,
            Mark::Dummy,
            Mark::Well,
            Mark::Cart,
            Mark::Smuggler,
        ] {
            assert_eq!(plan.all(mark).count(), 1, "{mark:?}");
        }
        assert_eq!(plan.all(Mark::Brazier).count(), 2);
        assert_eq!(plan.all(Mark::Lantern).count(), 4);
    }

    #[test]
    fn the_player_can_walk_up_to_everyone_round_what_stands_in_the_way() {
        let plan = town();
        let solid: Vec<(u32, u32)> = plan
            .marks
            .iter()
            .filter(|(m, _)| m.is_solid() && *m != Mark::Portal)
            .map(|&(_, tile)| tile)
            .collect();
        let reach = reachable(&plan.floor, &solid);
        let beside = |(x, y): (u32, u32)| {
            [(0, -1), (1, 0), (0, 1), (-1, 0)]
                .into_iter()
                .any(|(dx, dy)| reach.contains(&((x as i32 + dx) as u32, (y as i32 + dy) as u32)))
        };
        for mark in [
            Mark::Trainer,
            Mark::Stall,
            Mark::Portal,
            Mark::Well,
            Mark::Smuggler,
        ] {
            assert!(beside(plan.one(mark)), "{mark:?} cannot be walked up to");
        }
        // Nothing is cut off by what stands in the way.
        for y in 0..plan.floor.height {
            for x in 0..plan.floor.width {
                let open = plan.floor.tile(x as i32, y as i32).is_walkable();
                if open && !solid.contains(&(x, y)) {
                    assert!(reach.contains(&(x, y)), "({x}, {y}) is cut off");
                }
            }
        }
    }

    #[test]
    fn the_player_arrives_in_front_of_the_portal_facing_the_square() {
        let plan = town();
        let (p, a) = (plan.one(Mark::Portal), plan.one(Mark::Arrival));
        assert_eq!(p.0, a.0, "straight in front");
        assert_eq!(a.1, p.1 + 2, "two tiles out: clear of the portal's reach");
        // The merchant is to the west and the trainer to the east, both
        // further into the square than the player arrives, and the stall
        // is between the merchant and the square.
        let (m, t) = (plan.one(Mark::Merchant), plan.one(Mark::Trainer));
        assert!(m.0 < a.0 && t.0 > a.0);
        assert!(m.1 > a.1 && t.1 > a.1);
        assert_eq!(plan.one(Mark::Stall), (m.0 + 1, m.1));
        // The well is straight ahead.
        assert_eq!(plan.one(Mark::Well).0, a.0);
    }
}
