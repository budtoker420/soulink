//! [Town]: the one place in the game that is laid out by hand and not
//! generated. A small vaulted hall with an apse for the portal at its north
//! end and an alcove either side: the merchant's to the west, the trainer's
//! to the east. No enemies, no chests, no secret doors, no stairs.

use crate::{Floor, FloorKind, Room, Tile};

/// The place, drawn as text: `#` wall, `.` open ground, and a letter for
/// each thing that stands on open ground (see [`TownPlan`]).
///
/// - `P` the portal, `@` where the player arrives, facing the hall;
/// - `M` the merchant behind their stall `s`;
/// - `T` the trainer, and their practice post `d`;
/// - `b` a brazier.
const PLAN: [&str; 11] = [
    "#########################",
    "###########.P.###########",
    "###########...###########",
    "######......@......######",
    "######.............######",
    "#........b.....b....d...#",
    "#Ms...................T.#",
    "#.......................#",
    "######...b.....b...######",
    "######.............######",
    "#########################",
];

/// The hall, the portal's apse and the two alcoves, as rooms.
const ROOMS: [Room; 4] = [
    Room {
        x: 6,
        y: 3,
        w: 13,
        h: 7,
        secret: false,
    },
    Room {
        x: 11,
        y: 1,
        w: 3,
        h: 2,
        secret: false,
    },
    Room {
        x: 1,
        y: 5,
        w: 5,
        h: 3,
        secret: false,
    },
    Room {
        x: 19,
        y: 5,
        w: 5,
        h: 3,
        secret: false,
    },
];

/// [Town] and where everything in it stands, each as a tile.
#[derive(Debug, Clone, PartialEq)]
pub struct TownPlan {
    /// The place itself: a [`FloorKind::Town`] floor with no spawns. Its
    /// entrance is [`TownPlan::arrival`]; having no stairs, its
    /// [`Floor::stairs`] is the portal's tile.
    pub floor: Floor,
    /// The portal back down into the dungeon.
    pub portal: (u32, u32),
    /// Where the player stands on arriving, in front of the portal.
    pub arrival: (u32, u32),
    pub merchant: (u32, u32),
    /// The merchant's stall, between the merchant and the hall.
    pub stall: (u32, u32),
    pub trainer: (u32, u32),
    /// The trainer's practice post.
    pub dummy: (u32, u32),
    pub braziers: Vec<(u32, u32)>,
}

/// [Town]. Always the same.
pub fn town() -> TownPlan {
    let height = PLAN.len() as u32;
    let width = PLAN[0].len() as u32;
    let mut tiles = Vec::with_capacity((width * height) as usize);
    let one = |c: char| -> (u32, u32) { find(c).next().expect("the plan marks it") };
    let (portal, arrival) = (one('P'), one('@'));
    let (merchant, stall) = (one('M'), one('s'));
    let (trainer, dummy) = (one('T'), one('d'));
    for row in PLAN {
        debug_assert_eq!(row.len() as u32, width);
        tiles.extend(row.chars().map(|c| match c {
            '#' => Tile::Wall,
            _ => Tile::Floor,
        }));
    }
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
        },
        portal,
        arrival,
        merchant,
        stall,
        trainer,
        dummy,
        braziers: find('b').collect(),
    }
}

/// Every tile the plan marks with `mark`, in row-major order.
fn find(mark: char) -> impl Iterator<Item = (u32, u32)> {
    PLAN.iter().enumerate().flat_map(move |(y, row)| {
        row.chars()
            .enumerate()
            .filter(move |&(_, c)| c == mark)
            .map(move |(x, _)| (x as u32, y as u32))
    })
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
        assert_eq!((f.entrance, f.stairs), (plan.arrival, plan.portal));
        assert_eq!(f.tiles().len() as u32, f.width * f.height);
    }

    #[test]
    fn the_town_is_walled_all_round() {
        let f = town().floor;
        for x in 0..f.width as i32 {
            assert_eq!(f.tile(x, 0), Tile::Wall);
            assert_eq!(f.tile(x, f.height as i32 - 1), Tile::Wall);
        }
        for y in 0..f.height as i32 {
            assert_eq!(f.tile(0, y), Tile::Wall);
            assert_eq!(f.tile(f.width as i32 - 1, y), Tile::Wall);
        }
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
        let mut all = vec![
            plan.portal,
            plan.arrival,
            plan.merchant,
            plan.stall,
            plan.trainer,
            plan.dummy,
        ];
        all.extend(&plan.braziers);
        assert_eq!(plan.braziers.len(), 4);
        let unique: HashSet<_> = all.iter().collect();
        assert_eq!(unique.len(), all.len());
        for &(x, y) in &all {
            assert_eq!(
                plan.floor.tile(x as i32, y as i32),
                Tile::Floor,
                "({x}, {y})"
            );
        }
    }

    #[test]
    fn the_player_can_walk_up_to_everyone_round_what_stands_in_the_way() {
        let plan = town();
        // What is solid: the stall, the post, the braziers and the two
        // people themselves.
        let mut solid = vec![plan.stall, plan.dummy, plan.merchant, plan.trainer];
        solid.extend(&plan.braziers);
        let reach = reachable(&plan.floor, &solid);
        let open = plan
            .floor
            .tiles()
            .iter()
            .filter(|t| t.is_walkable())
            .count();
        assert_eq!(reach.len(), open - solid.len(), "nothing is cut off");
        let beside = |(x, y): (u32, u32)| {
            [(0, -1), (1, 0), (0, 1), (-1, 0)]
                .into_iter()
                .any(|(dx, dy)| reach.contains(&((x as i32 + dx) as u32, (y as i32 + dy) as u32)))
        };
        assert!(beside(plan.trainer) && beside(plan.merchant) && beside(plan.stall));
        assert!(reach.contains(&plan.portal));
    }

    #[test]
    fn the_player_arrives_in_front_of_the_portal_facing_the_hall() {
        let plan = town();
        let (p, a) = (plan.portal, plan.arrival);
        assert_eq!(p.0, a.0, "straight in front");
        assert_eq!(a.1, p.1 + 2, "two tiles out: clear of the portal's reach");
        // The merchant is to the west and the trainer to the east.
        assert!(plan.merchant.0 < a.0 && plan.trainer.0 > a.0);
        assert_eq!(plan.stall, (plan.merchant.0 + 1, plan.merchant.1));
    }
}
