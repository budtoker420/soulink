//! Property tests for the generator, run over many seeds and shapes.

use std::collections::VecDeque;

use super::*;

/// Shapes and depths to test, with how many seeds to run each over.
fn configs() -> Vec<(GenParams, u64)> {
    let p = |width, height, depth| GenParams {
        width,
        height,
        depth,
    };
    vec![
        (GenParams::default(), 150),
        (p(40, 24, 1), 300),
        (p(12, 12, 1), 300),
        (p(16, 10, 1), 300),
        (p(20, 20, 3), 300),
        (p(100, 30, 2), 150),
        (p(30, 100, 4), 150),
        (p(80, 80, 6), 60),
        (p(64, 64, 12), 100),
        (p(13, 47, 1), 200),
    ]
}

fn for_each_floor(mut check: impl FnMut(u64, &GenParams, &Floor)) {
    for (p, seeds) in configs() {
        for seed in 0..seeds {
            let seed = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ seed;
            check(seed, &p, &generate(seed, &p));
        }
    }
}

fn at(f: &Floor, x: u32, y: u32) -> Tile {
    f.tile(x as i32, y as i32)
}

/// Tiles reachable from `start`, by 4-way steps over walkable tiles, and
/// with `through_doors` over secret doors, gates and barred doors too.
fn flood(f: &Floor, start: (u32, u32), through_doors: bool) -> Vec<bool> {
    let w = f.width as usize;
    let pass = |t: Tile| t.is_walkable() || (through_doors && t.is_doorway());
    let mut seen = vec![false; f.tiles().len()];
    if !pass(at(f, start.0, start.1)) {
        return seen;
    }
    let mut queue = VecDeque::from([start]);
    seen[start.1 as usize * w + start.0 as usize] = true;
    while let Some((x, y)) = queue.pop_front() {
        for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
            let (nx, ny) = (x as i32 + dx, y as i32 + dy);
            if pass(f.tile(nx, ny)) {
                let i = ny as usize * w + nx as usize;
                if !seen[i] {
                    seen[i] = true;
                    queue.push_back((nx as u32, ny as u32));
                }
            }
        }
    }
    seen
}

fn room_tiles(r: &Room) -> impl Iterator<Item = (u32, u32)> + '_ {
    (r.y..r.y + r.h).flat_map(move |y| (r.x..r.x + r.w).map(move |x| (x, y)))
}

/// The wall ring around a room, corners included.
fn ring(r: &Room) -> Vec<(u32, u32)> {
    let mut v = Vec::new();
    for x in r.x - 1..=r.x + r.w {
        v.push((x, r.y - 1));
        v.push((x, r.y + r.h));
    }
    for y in r.y..r.y + r.h {
        v.push((r.x - 1, y));
        v.push((r.x + r.w, y));
    }
    v
}

/// Whether room `i` of `f` is a vault: shut behind a lever's gate.
fn is_vault(f: &Floor, i: usize) -> bool {
    f.gates.iter().any(|g| g.vault == Some(i))
}

fn ctx(seed: u64, p: &GenParams, f: &Floor) -> String {
    format!("seed {seed} params {p:?}\n{}", f.to_ascii())
}

#[test]
fn same_seed_same_floor() {
    for (p, seeds) in configs() {
        for seed in 0..seeds.min(40) {
            assert_eq!(generate(seed, &p), generate(seed, &p), "seed {seed} {p:?}");
        }
    }
}

#[test]
fn different_seeds_usually_differ() {
    for (p, _) in configs() {
        let floors: Vec<Floor> = (0..60).map(|s| generate(s, &p)).collect();
        let mut distinct = 0;
        for (i, f) in floors.iter().enumerate() {
            if !floors[..i].contains(f) {
                distinct += 1;
            }
        }
        assert!(
            distinct >= 55,
            "{p:?}: only {distinct} distinct floors of 60"
        );
    }
}

#[test]
fn depth_changes_the_floor() {
    let a = generate(
        5,
        &GenParams {
            depth: 1,
            ..GenParams::default()
        },
    );
    let b = generate(
        5,
        &GenParams {
            depth: 2,
            ..GenParams::default()
        },
    );
    assert_ne!(a, b);
}

#[test]
fn size_is_clamped_and_tiles_match() {
    for_each_floor(|seed, p, f| {
        assert_eq!(
            f.width,
            p.width.clamp(MIN_FLOOR_SIZE, MAX_FLOOR_SIZE),
            "seed {seed}"
        );
        assert_eq!(
            f.height,
            p.height.clamp(MIN_FLOOR_SIZE, MAX_FLOOR_SIZE),
            "seed {seed}"
        );
        assert_eq!(f.tiles().len(), (f.width * f.height) as usize);
    });
}

#[test]
fn border_is_all_wall() {
    for_each_floor(|seed, p, f| {
        for x in 0..f.width {
            assert_eq!(at(f, x, 0), Tile::Wall, "{}", ctx(seed, p, f));
            assert_eq!(at(f, x, f.height - 1), Tile::Wall, "{}", ctx(seed, p, f));
        }
        for y in 0..f.height {
            assert_eq!(at(f, 0, y), Tile::Wall, "{}", ctx(seed, p, f));
            assert_eq!(at(f, f.width - 1, y), Tile::Wall, "{}", ctx(seed, p, f));
        }
    });
}

#[test]
fn out_of_bounds_is_wall() {
    let f = generate(1, &GenParams::default());
    assert_eq!(f.tile(-1, 0), Tile::Wall);
    assert_eq!(f.tile(0, -1), Tile::Wall);
    assert_eq!(f.tile(f.width as i32, 0), Tile::Wall);
    assert_eq!(f.tile(0, f.height as i32), Tile::Wall);
    assert_eq!(f.tile(i32::MIN, i32::MAX), Tile::Wall);
}

#[test]
fn rooms_in_bounds_separate_and_open() {
    for_each_floor(|seed, p, f| {
        let c = || ctx(seed, p, f);
        assert!(f.rooms.iter().filter(|r| !r.secret).count() >= 2, "{}", c());
        for (i, r) in f.rooms.iter().enumerate() {
            assert!(r.w >= 1 && r.h >= 1, "{}", c());
            // Room plus wall ring inside the grid; ring may be the border.
            assert!(r.x >= 1 && r.y >= 1, "{}", c());
            assert!(r.x + r.w < f.width && r.y + r.h < f.height, "{}", c());
            for (x, y) in room_tiles(r) {
                let t = at(f, x, y);
                assert!(
                    t == Tile::Floor || t == Tile::StairsDown,
                    "room tile {x},{y} is {t:?}\n{}",
                    c()
                );
            }
            for (x, y) in ring(r) {
                let t = at(f, x, y);
                assert!(
                    t == Tile::Wall || t.is_doorway(),
                    "ring tile {x},{y} of room {r:?} is {t:?}\n{}",
                    c()
                );
            }
            for o in &f.rooms[i + 1..] {
                // At least one wall tile between floors: the ring-grown rect of
                // one must not touch the other's floor.
                let overlap = r.x < o.x + o.w + 1
                    && o.x < r.x + r.w + 1
                    && r.y < o.y + o.h + 1
                    && o.y < r.y + r.h + 1;
                assert!(!overlap, "rooms {r:?} and {o:?} touch\n{}", c());
            }
        }
    });
}

#[test]
fn every_open_room_and_stairs_reachable_but_no_secret_room_or_vault() {
    for_each_floor(|seed, p, f| {
        let c = || ctx(seed, p, f);
        let w = f.width as usize;
        let seen = flood(f, f.entrance, false);
        assert!(
            seen[f.stairs.1 as usize * w + f.stairs.0 as usize],
            "stairs cut off\n{}",
            c()
        );
        // With every door on the floor shut, at that.
        for (i, r) in f.rooms.iter().enumerate() {
            let shut_away = r.secret || is_vault(f, i);
            for (x, y) in room_tiles(r) {
                let reached = seen[y as usize * w + x as usize];
                assert_eq!(reached, !shut_away, "room {r:?} tile {x},{y}\n{}", c());
            }
        }
    });
}

#[test]
fn everything_reachable_through_its_doors() {
    for_each_floor(|seed, p, f| {
        let seen = flood(f, f.entrance, true);
        for (i, &t) in f.tiles().iter().enumerate() {
            if t != Tile::Wall {
                assert!(seen[i], "orphan {t:?} at index {i}\n{}", ctx(seed, p, f));
            }
        }
        // And with every secret door revealed and every shut one opened,
        // it's all walkable.
        let mut g = f.clone();
        for (x, y) in f.secret_doors() {
            assert!(g.reveal_secret_door(x, y));
        }
        for (x, y) in f.shut_doors() {
            assert!(g.open_door(x, y));
        }
        assert!(g.secret_doors().is_empty() && g.shut_doors().is_empty());
        let seen = flood(&g, g.entrance, false);
        for r in &g.rooms {
            let (x, y) = r.center();
            assert!(seen[(y * g.width + x) as usize], "{}", ctx(seed, p, f));
        }
    });
}

/// The four tiles next to `(x, y)`.
fn beside(x: u32, y: u32) -> [(i32, i32); 4] {
    [(0, -1), (1, 0), (0, 1), (-1, 0)].map(|(dx, dy)| (x as i32 + dx, y as i32 + dy))
}

#[test]
fn hidden_space_is_one_secret_door_from_the_rest() {
    for_each_floor(|seed, p, f| {
        let c = || ctx(seed, p, f);
        let w = f.width as usize;
        let secret_rooms: Vec<&Room> = f.rooms.iter().filter(|r| r.secret).collect();
        assert_eq!(f.secret_doors().len(), secret_rooms.len(), "{}", c());
        let hidden = f.hidden();
        let open = flood(f, f.entrance, false);
        let mut doors_used = Vec::new();
        for r in secret_rooms {
            // The room's own wall has one way through it and no more.
            let ways: Vec<(u32, u32)> = ring(r)
                .into_iter()
                .filter(|&(x, y)| at(f, x, y) != Tile::Wall)
                .collect();
            assert_eq!(ways.len(), 1, "secret room {r:?}\n{}", c());
            // All that can be walked to from inside it is hidden, holds no
            // other room, and has one secret door on it.
            let inside = flood(f, r.center(), false);
            let mut doors = Vec::new();
            for (i, _) in inside.iter().enumerate().filter(|&(_, &in_it)| in_it) {
                let (x, y) = ((i % w) as u32, (i / w) as u32);
                assert!(hidden[i] && !open[i], "{x},{y} of {r:?}\n{}", c());
                assert!(
                    f.room_at(x, y).is_none_or(|o| o == r),
                    "{r:?} opens on another room\n{}",
                    c()
                );
                for (nx, ny) in beside(x, y) {
                    if f.tile(nx, ny) == Tile::SecretDoor && !doors.contains(&(nx, ny)) {
                        doors.push((nx, ny));
                    }
                }
            }
            assert_eq!(doors.len(), 1, "secret room {r:?}\n{}", c());
            let (cx, cy) = r.center();
            let door = (doors[0].0 as u32, doors[0].1 as u32);
            assert_eq!(f.secret_door_into(cx, cy), Some(door), "{}", c());
            assert!(!doors_used.contains(&doors[0]), "a door for two\n{}", c());
            doors_used.push(doors[0]);
        }
        // Nothing is hidden but what a secret room accounts for.
        for (i, &h) in hidden.iter().enumerate() {
            let (x, y) = ((i % w) as u32, (i / w) as u32);
            if h {
                assert!(
                    beside(x, y).iter().all(|&(nx, ny)| {
                        f.tile(nx, ny) == Tile::SecretDoor
                            || !f.tile(nx, ny).is_walkable()
                            || hidden[ny as usize * w + nx as usize]
                    }),
                    "hidden {x},{y} is open to the rest\n{}",
                    c()
                );
            }
        }
    });
}

#[test]
fn a_secret_door_is_a_stretch_of_wall_with_nothing_leading_up_to_it() {
    let (mut in_rooms, mut in_corridors) = (0, 0);
    for_every_floor(|seed, p, f| {
        let c = || ctx(seed, p, f);
        let w = f.width as usize;
        let hidden = f.hidden();
        for (x, y) in f.secret_doors() {
            // One side of it is open to the rest of the floor.
            let outside: Vec<(i32, i32)> = beside(x, y)
                .into_iter()
                .filter(|&(nx, ny)| {
                    f.tile(nx, ny).is_walkable() && !hidden[ny as usize * w + nx as usize]
                })
                .collect();
            assert_eq!(outside.len(), 1, "secret door {x},{y}\n{}", c());
            let (ox, oy) = (outside[0].0 as u32, outside[0].1 as u32);
            if let Some(room) = f.room_index_at(ox, oy) {
                // In a room's wall, like the wall either side of it; never
                // a boss arena's.
                in_rooms += 1;
                assert_ne!(Some(room), f.boss_room, "secret door {x},{y}\n{}", c());
                continue;
            }
            // In the side of a corridor that goes on both ways past it, if
            // only to a door that is shut: not the end of a passage that
            // leads nowhere else.
            in_corridors += 1;
            assert_eq!(at(f, ox, oy), Tile::Floor, "secret door {x},{y}\n{}", c());
            let on = beside(ox, oy)
                .into_iter()
                .filter(|&(nx, ny)| f.tile(nx, ny).is_walkable() || f.tile(nx, ny).is_shut_door())
                .count();
            assert!(on >= 2, "secret door {x},{y} ends a passage\n{}", c());
        }
    });
    // Both kinds are common.
    assert!(
        in_rooms > 200 && in_corridors > 200,
        "{in_rooms} {in_corridors}"
    );
}

#[test]
fn no_passage_is_a_dead_end() {
    // Every corridor tile and every door has a way on at two sides at
    // least, a shut or a secret door counting as one: nothing on a floor
    // runs up to a blank wall.
    for_each_floor(|seed, p, f| {
        for y in 0..f.height {
            for x in 0..f.width {
                let t = at(f, x, y);
                if !t.is_walkable() || f.room_at(x, y).is_some() {
                    continue;
                }
                let ways = beside(x, y)
                    .into_iter()
                    .filter(|&(nx, ny)| {
                        let n = f.tile(nx, ny);
                        n.is_walkable() || n.is_doorway()
                    })
                    .count();
                assert!(ways >= 2, "dead end at {x},{y}\n{}", ctx(seed, p, f));
            }
        }
    });
}

#[test]
fn secret_doors_face_a_walkable_tile_outside_the_room() {
    for_each_floor(|seed, p, f| {
        for (x, y) in f.secret_doors() {
            let outside = [(0, -1), (1, 0), (0, 1), (-1, 0)].iter().any(|&(dx, dy)| {
                let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                f.tile(nx, ny).is_walkable()
                    && f.room_at(nx as u32, ny as u32).is_none_or(|r| !r.secret)
            });
            assert!(
                outside,
                "secret door {x},{y} not findable\n{}",
                ctx(seed, p, f)
            );
        }
    });
}

#[test]
fn default_floors_have_secret_rooms() {
    for seed in 0..300 {
        let f = generate(seed, &GenParams::default());
        assert!(
            f.rooms.iter().any(|r| r.secret),
            "seed {seed}\n{}",
            f.to_ascii()
        );
    }
    for seed in 0..300 {
        let f = generate(
            seed,
            &GenParams {
                width: 40,
                height: 24,
                depth: 1,
            },
        );
        assert!(
            f.rooms.iter().any(|r| r.secret),
            "seed {seed}\n{}",
            f.to_ascii()
        );
    }
}

#[test]
fn doors_sit_in_a_wall_line() {
    for_each_floor(|seed, p, f| {
        for y in 0..f.height as i32 {
            for x in 0..f.width as i32 {
                let t = f.tile(x, y);
                if !t.is_doorway() {
                    continue;
                }
                let horizontal = f.tile(x - 1, y) == Tile::Wall && f.tile(x + 1, y) == Tile::Wall;
                let vertical = f.tile(x, y - 1) == Tile::Wall && f.tile(x, y + 1) == Tile::Wall;
                assert!(
                    horizontal || vertical,
                    "{t:?} at {x},{y}\n{}",
                    ctx(seed, p, f)
                );
                // The other two sides lead somewhere: a room and a corridor.
                let (a, b) = if horizontal {
                    (f.tile(x, y - 1), f.tile(x, y + 1))
                } else {
                    (f.tile(x - 1, y), f.tile(x + 1, y))
                };
                assert!(
                    a != Tile::Wall && b != Tile::Wall,
                    "{t:?} at {x},{y} leads nowhere\n{}",
                    ctx(seed, p, f)
                );
            }
        }
    });
}

#[test]
fn entrance_and_stairs_in_different_open_rooms() {
    for_each_floor(|seed, p, f| {
        let c = || ctx(seed, p, f);
        let (ex, ey) = f.entrance;
        let (sx, sy) = f.stairs;
        assert_eq!(at(f, ex, ey), Tile::Floor, "{}", c());
        assert_eq!(at(f, sx, sy), Tile::StairsDown, "{}", c());
        assert_eq!(
            f.tiles().iter().filter(|&&t| t == Tile::StairsDown).count(),
            1,
            "{}",
            c()
        );
        let er = f.room_at(ex, ey).expect("entrance in a room");
        let sr = f.room_at(sx, sy).expect("stairs in a room");
        assert!(!er.secret && !sr.secret, "{}", c());
        assert_ne!(er, sr, "{}", c());
    });
}

#[test]
fn stairs_are_the_farthest_room() {
    // Walking distance from the entrance to the stairs is at least that to
    // every other ordinary room's centre, with every door on the floor shut
    // (a vault cannot be walked to at all).
    for seed in 0..100 {
        let f = generate(seed, &GenParams::default());
        let w = f.width as usize;
        let mut dist = vec![u32::MAX; f.tiles().len()];
        let mut queue = VecDeque::from([f.entrance]);
        dist[f.entrance.1 as usize * w + f.entrance.0 as usize] = 0;
        while let Some((x, y)) = queue.pop_front() {
            let d = dist[y as usize * w + x as usize];
            for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
                let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                if f.tile(nx, ny).is_walkable() && dist[ny as usize * w + nx as usize] == u32::MAX {
                    dist[ny as usize * w + nx as usize] = d + 1;
                    queue.push_back((nx as u32, ny as u32));
                }
            }
        }
        let to_stairs = dist[f.stairs.1 as usize * w + f.stairs.0 as usize];
        for (i, r) in f.rooms.iter().enumerate() {
            if r.secret || is_vault(&f, i) {
                continue;
            }
            let (x, y) = r.center();
            assert!(
                dist[y as usize * w + x as usize] <= to_stairs,
                "seed {seed}"
            );
        }
    }
}

#[test]
fn layouts_have_loops() {
    // A loop exists if some door can be walled up without cutting anything
    // off. Most default floors should have one.
    let mut with_loop = 0;
    let n = 60;
    for seed in 0..n {
        let f = generate(seed, &GenParams::default());
        let base = flood(&f, f.entrance, false).iter().filter(|&&b| b).count();
        let doors: Vec<usize> = (0..f.tiles().len())
            .filter(|&i| f.tiles()[i] == Tile::Door)
            .collect();
        let has_loop = doors.iter().any(|&i| {
            let mut g = f.clone();
            g.tiles[i] = Tile::Wall;
            flood(&g, g.entrance, false).iter().filter(|&&b| b).count() == base - 1
        });
        if has_loop {
            with_loop += 1;
        }
    }
    assert!(
        with_loop * 10 >= n * 8,
        "only {with_loop} of {n} floors have a loop"
    );
}

#[test]
fn rooms_vary_in_size() {
    let f = generate(3, &GenParams::default());
    let first = (f.rooms[0].w, f.rooms[0].h);
    assert!(f.rooms.iter().any(|r| (r.w, r.h) != first));
    assert!(f.rooms.len() >= 6, "{}", f.to_ascii());
}

#[test]
fn deeper_floors_are_busier() {
    let count = |depth: u32| -> (usize, usize) {
        (0..60).fold((0, 0), |(rooms, secret), seed| {
            let f = generate(
                seed,
                &GenParams {
                    depth,
                    ..GenParams::default()
                },
            );
            (
                rooms + f.rooms.len(),
                secret + f.rooms.iter().filter(|r| r.secret).count(),
            )
        })
    };
    let (rooms1, secret1) = count(1);
    let (rooms9, secret9) = count(9);
    assert!(
        secret9 > secret1,
        "secret rooms: depth 1 {secret1}, depth 9 {secret9}"
    );
    assert!(
        rooms9 >= rooms1,
        "rooms: depth 1 {rooms1}, depth 9 {rooms9}"
    );
}

#[test]
fn tiny_and_odd_params_do_not_panic() {
    let sizes = [0, 1, 2, 3, 5, 11, 12, 13, 17];
    let depths = [0, 1, 2, 50, u32::MAX];
    for &width in &sizes {
        for &height in &sizes {
            for &depth in &depths {
                for seed in [0, 1, 42, u64::MAX] {
                    let p = GenParams {
                        width,
                        height,
                        depth,
                    };
                    let f = generate(seed, &p);
                    assert!(f.width >= MIN_FLOOR_SIZE && f.height >= MIN_FLOOR_SIZE);
                    assert!(
                        flood(&f, f.entrance, false)[(f.stairs.1 * f.width + f.stairs.0) as usize]
                    );
                }
            }
        }
    }
    // Huge requests are clamped rather than allocating the moon.
    for p in [
        GenParams {
            width: u32::MAX,
            height: 12,
            depth: 1,
        },
        GenParams {
            width: 12,
            height: u32::MAX,
            depth: u32::MAX,
        },
    ] {
        let f = generate(9, &p);
        assert!(f.width <= MAX_FLOOR_SIZE && f.height <= MAX_FLOOR_SIZE);
    }
}

#[test]
fn largest_floor_builds() {
    let p = GenParams {
        width: MAX_FLOOR_SIZE,
        height: MAX_FLOOR_SIZE,
        depth: 3,
    };
    let f = generate(77, &p);
    let seen = flood(&f, f.entrance, false);
    for r in f.rooms.iter().filter(|r| !r.secret) {
        let (x, y) = r.center();
        assert!(seen[(y * f.width + x) as usize]);
    }
}

#[test]
fn ascii_dump_shape_and_glyphs() {
    let f = generate(
        11,
        &GenParams {
            width: 40,
            height: 24,
            depth: 1,
        },
    );
    let s = f.to_ascii();
    let lines: Vec<&str> = s.lines().collect();
    assert_eq!(lines.len(), 24);
    assert!(lines.iter().all(|l| l.chars().count() == 40));
    assert_eq!(s.matches('@').count(), 1);
    assert_eq!(s.matches('>').count(), 1);
    assert!(s.chars().all(|c| "#.+S>@G=\n".contains(c)));
    assert_eq!(
        lines[f.entrance.1 as usize].as_bytes()[f.entrance.0 as usize],
        b'@'
    );
}

// ---- run structure and placements -----------------------------------------

/// Sizes to run every depth of the first three layers over, with seeds each.
fn placement_configs() -> Vec<(GenParams, u64)> {
    let sizes: [(u32, u32, u64); 9] = [
        (64, 64, 14),
        (48, 24, 30),
        (40, 24, 30),
        (12, 12, 40),
        (16, 10, 40),
        (20, 20, 30),
        (13, 47, 30),
        (100, 30, 12),
        (30, 100, 12),
    ];
    let mut v = Vec::new();
    for depth in 1..=15 {
        for &(width, height, seeds) in &sizes {
            v.push((
                GenParams {
                    width,
                    height,
                    depth,
                },
                seeds,
            ));
        }
    }
    v
}

fn for_each_placed_floor(mut check: impl FnMut(u64, &GenParams, &Floor)) {
    for (p, seeds) in placement_configs() {
        for seed in 0..seeds {
            let seed = seed.wrapping_mul(0xD1B5_4A32_D192_ED03) ^ (seed << 7);
            check(seed, &p, &generate(seed, &p));
        }
    }
}

/// Walking distances from `start` over walkable tiles; `u32::MAX` if unreachable.
fn walk(f: &Floor, start: (u32, u32)) -> Vec<u32> {
    let w = f.width as usize;
    let mut dist = vec![u32::MAX; f.tiles().len()];
    dist[start.1 as usize * w + start.0 as usize] = 0;
    let mut queue = VecDeque::from([start]);
    while let Some((x, y)) = queue.pop_front() {
        let d = dist[y as usize * w + x as usize];
        for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
            let (nx, ny) = (x as i32 + dx, y as i32 + dy);
            if f.tile(nx, ny).is_walkable() && dist[ny as usize * w + nx as usize] == u32::MAX {
                dist[ny as usize * w + nx as usize] = d + 1;
                queue.push_back((nx as u32, ny as u32));
            }
        }
    }
    dist
}

fn ctx_spawns(seed: u64, p: &GenParams, f: &Floor) -> String {
    format!("seed {seed} params {p:?}\n{}", f.to_ascii_with_spawns())
}

/// Whether `(x, y)` is fewer than [`SUB_BOSS_CLEARANCE`] tiles in a straight
/// line from the floor's sub-boss, if it has one.
fn crowds_sub_boss(f: &Floor, x: u32, y: u32) -> bool {
    f.spawns_of(SpawnKind::SubBoss).any(|b| {
        x.abs_diff(b.x).pow(2) + y.abs_diff(b.y).pow(2) < SUB_BOSS_CLEARANCE * SUB_BOSS_CLEARANCE
    })
}

/// Every rule from [`Spawn`]'s docs, plus the boss and sub-boss room rules.
fn check_spawn_rules(seed: u64, p: &GenParams, f: &Floor) {
    let c = || ctx_spawns(seed, p, f);
    let w = f.width as usize;
    let dist = walk(f, f.entrance);
    let entrance_room = f
        .room_index_at(f.entrance.0, f.entrance.1)
        .expect("entrance in a room");
    let mut seen = std::collections::HashSet::new();
    for s in &f.spawns {
        let (x, y) = (s.x, s.y);
        assert!(seen.insert((x, y)), "two spawns on {x},{y}\n{}", c());
        assert_eq!(at(f, x, y), Tile::Floor, "{s:?}\n{}", c());
        assert_ne!((x, y), f.entrance, "{s:?}\n{}", c());
        let room = f.room_index_at(x, y);
        assert!(room.is_some(), "{s:?} not in a room\n{}", c());
        let room = room.unwrap();
        for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
            let t = f.tile(x as i32 + dx, y as i32 + dy);
            assert!(
                t != Tile::Door && t != Tile::SecretDoor,
                "{s:?} blocks a doorway\n{}",
                c()
            );
        }
        let d = dist[y as usize * w + x as usize];
        if s.kind == SpawnKind::Elite {
            // Sealed in with the chests: no way to it from the entrance.
            assert!(f.rooms[room].secret, "{s:?} out in the open\n{}", c());
            assert_eq!(d, u32::MAX, "{s:?} can be walked to\n{}", c());
        } else if s.kind.is_hostile() {
            assert_ne!(room, entrance_room, "{s:?} in entrance room\n{}", c());
            assert!(!f.rooms[room].secret, "{s:?} in a secret room\n{}", c());
            assert!(
                d != u32::MAX && d >= SAFE_DISTANCE,
                "{s:?} {d} steps from the entrance\n{}",
                c()
            );
        }
        if s.kind == SpawnKind::Enemy {
            assert_ne!(Some(room), f.boss_room, "enemy in boss room\n{}", c());
            assert_ne!(Some(room), f.sub_boss_room, "enemy by sub-boss\n{}", c());
        }
        if matches!(s.kind, SpawnKind::Enemy | SpawnKind::Elite) {
            assert!(!crowds_sub_boss(f, x, y), "{s:?} by sub-boss\n{}", c());
        }
    }
    for (i, r) in f.rooms.iter().enumerate() {
        let in_room = |k| f.spawns_in(i).filter(|s| s.kind == k).count();
        if r.secret {
            assert_eq!(
                in_room(SpawnKind::Chest),
                2,
                "secret room {r:?} is short of chests\n{}",
                c()
            );
            assert!(in_room(SpawnKind::Elite) <= 1, "{r:?}\n{}", c());
            assert_eq!(
                f.spawns_in(i).count(),
                2 + in_room(SpawnKind::Elite),
                "secret room {r:?} holds something else\n{}",
                c()
            );
        } else {
            assert_eq!(in_room(SpawnKind::Elite), 0, "{r:?}\n{}", c());
        }
    }

    let count = |k| f.spawns_of(k).count();
    assert_eq!(f.kind, floor_kind(p.depth), "{}", c());
    assert_eq!(f.depth, p.depth.max(1));
    match f.kind {
        FloorKind::Normal => {
            assert_eq!(
                count(SpawnKind::SubBoss) + count(SpawnKind::Boss),
                0,
                "{}",
                c()
            );
            assert_eq!((f.boss_room, f.sub_boss_room), (None, None));
        }
        FloorKind::SubBoss => {
            assert_eq!(count(SpawnKind::SubBoss), 1, "{}", c());
            assert_eq!(count(SpawnKind::Boss), 0, "{}", c());
            assert_eq!(f.boss_room, None);
            let room = f.sub_boss_room.expect("sub-boss room recorded");
            let r = &f.rooms[room];
            assert!(!r.secret && room != entrance_room, "{}", c());
            let sb = f.spawns_of(SpawnKind::SubBoss).next().unwrap();
            assert!(r.contains(sb.x, sb.y), "sub-boss outside its room\n{}", c());
        }
        FloorKind::Boss => {
            assert_eq!(count(SpawnKind::Boss), 1, "{}", c());
            assert_eq!(count(SpawnKind::SubBoss), 0, "{}", c());
            assert_eq!(f.sub_boss_room, None);
            let room = f.boss_room.expect("boss room recorded");
            let r = &f.rooms[room];
            assert!(!r.secret && room != entrance_room, "{}", c());
            assert!(
                r.contains(f.stairs.0, f.stairs.1),
                "stairs outside boss room\n{}",
                c()
            );
            let b = f.spawns_of(SpawnKind::Boss).next().unwrap();
            assert!(r.contains(b.x, b.y), "boss outside its room\n{}", c());
            assert_ne!((b.x, b.y), f.stairs);
        }
        FloorKind::Town => panic!("the generator built a town\n{}", c()),
    }
}

#[test]
fn run_structure_helpers() {
    use FloorKind::*;
    let expected = [
        Normal, SubBoss, Normal, SubBoss, Boss, //
        Normal, SubBoss, Normal, SubBoss, Boss, //
        Normal, SubBoss, Normal, SubBoss, Boss,
    ];
    for depth in 1..=15u32 {
        let i = (depth - 1) as usize;
        assert_eq!(floor_kind(depth), expected[i], "depth {depth}");
        assert_eq!(layer_position(depth), depth - 5 * (depth - 1).div_euclid(5));
        assert_eq!(layer_position(depth), (i % 5) as u32 + 1);
        assert_eq!(layer_number(depth), (i / 5) as u32 + 1);
    }
    // Depth 0 is depth 1.
    assert_eq!(
        (floor_kind(0), layer_position(0), layer_number(0)),
        (Normal, 1, 1)
    );
    // Huge depths: no overflow, still in step.
    assert_eq!(layer_position(u32::MAX), 5);
    assert_eq!(floor_kind(u32::MAX), Boss);
    assert_eq!(layer_number(u32::MAX), 858_993_459);
    assert_eq!(floor_kind(u32::MAX - 1), SubBoss);
    assert_eq!(floor_kind(u32::MAX - 4), Normal);
    assert_eq!(layer_number(u32::MAX - 4), 858_993_459);
    assert_eq!(layer_number(u32::MAX - 5), 858_993_458);
    assert_eq!(
        (floor_kind(1_000_000), layer_number(1_000_000)),
        (Boss, 200_000)
    );
    assert_eq!(
        (floor_kind(1_000_002), layer_number(1_000_002)),
        (SubBoss, 200_001)
    );
    // A generated floor carries its depth and kind; depth 0 is built as 1.
    let f = generate(
        3,
        &GenParams {
            depth: 0,
            ..GenParams::default()
        },
    );
    assert_eq!((f.depth, f.kind), (1, Normal));
    assert_eq!(
        f,
        generate(
            3,
            &GenParams {
                depth: 1,
                ..GenParams::default()
            }
        )
    );
}

#[test]
fn spawns_follow_the_rules() {
    for_each_placed_floor(check_spawn_rules);
}

#[test]
fn existing_configs_follow_spawn_rules() {
    for_each_floor(check_spawn_rules);
}

#[test]
fn chests_never_cut_the_floor_off() {
    for_each_placed_floor(|seed, p, f| {
        let c = || ctx_spawns(seed, p, f);
        let mut g = f.clone();
        for s in f.spawns_of(SpawnKind::Chest) {
            g.tiles[(s.y * f.width + s.x) as usize] = Tile::Wall;
        }
        // Without secret doors: every non-chest tile of every ordinary room,
        // and the stairs.
        let seen = flood(&g, g.entrance, false);
        let w = f.width as usize;
        assert!(
            seen[f.stairs.1 as usize * w + f.stairs.0 as usize],
            "{}",
            c()
        );
        for (i, r) in f.rooms.iter().enumerate() {
            if r.secret || is_vault(f, i) {
                continue;
            }
            for (x, y) in room_tiles(r) {
                if g.tile(x as i32, y as i32) != Tile::Wall {
                    assert!(
                        seen[y as usize * w + x as usize],
                        "{x},{y} cut off\n{}",
                        c()
                    );
                }
            }
        }
        // Through every door: every tile that isn't rock or a chest.
        let seen = flood(&g, g.entrance, true);
        for (i, &t) in g.tiles().iter().enumerate() {
            if t != Tile::Wall {
                assert!(seen[i], "tile {i} cut off by chests\n{}", c());
            }
        }
    });
}

#[test]
fn spawns_are_deterministic() {
    for (p, seeds) in placement_configs() {
        for seed in 0..seeds.min(6) {
            let a = generate(seed, &p);
            let b = generate(seed, &p);
            assert_eq!(a.spawns, b.spawns, "seed {seed} {p:?}");
            assert_eq!(a, b, "seed {seed} {p:?}");
        }
    }
}

#[test]
fn boss_room_is_the_big_far_arena() {
    let mut clearly_larger = 0;
    let mut boss_floors = 0;
    for_each_placed_floor(|seed, p, f| {
        if f.kind != FloorKind::Boss {
            return;
        }
        let c = || ctx_spawns(seed, p, f);
        let b = f.boss_room.unwrap();
        let br = f.rooms[b];
        let area = |r: &Room| r.w * r.h;
        let next = f
            .rooms
            .iter()
            .enumerate()
            .filter(|&(i, r)| i != b && !r.secret)
            .map(|(_, r)| area(r))
            .max()
            .unwrap_or(0);
        assert!(area(&br) >= next, "boss room not the largest\n{}", c());
        if p.width >= 40 && p.height >= 24 {
            boss_floors += 1;
            if area(&br) * 10 >= next * 13 {
                clearly_larger += 1;
            }
        }
        // The entrance is the ordinary room farthest from the arena on foot.
        let from_boss = walk(f, br.center());
        let w = f.width as usize;
        let at_centre = |r: &Room| {
            let (x, y) = r.center();
            from_boss[y as usize * w + x as usize]
        };
        let to_entrance = from_boss[f.entrance.1 as usize * w + f.entrance.0 as usize];
        for (i, r) in f.rooms.iter().enumerate() {
            if r.secret || is_vault(f, i) {
                continue;
            }
            assert!(at_centre(r) <= to_entrance, "room {r:?} farther\n{}", c());
        }
        // And the stairs are on the arena's far side from the entrance.
        let from_entrance = walk(f, f.entrance);
        let d = |(x, y): (u32, u32)| from_entrance[y as usize * w + x as usize];
        assert!(d(f.stairs) >= d(br.center()), "{}", c());
    });
    assert!(
        clearly_larger * 10 >= boss_floors * 9,
        "arena clearly larger on only {clearly_larger} of {boss_floors} roomy boss floors"
    );
}

#[test]
fn sub_boss_prefers_big_far_rooms() {
    // On roomy floors the sub-boss room is in the farther half from the
    // entrance and at least as big as the median ordinary room.
    let mut far = 0;
    let mut big = 0;
    let mut total = 0;
    for seed in 0..200u64 {
        let p = GenParams {
            depth: [2, 4, 7, 9][seed as usize % 4],
            ..GenParams::default()
        };
        let f = generate(seed, &p);
        let room = f.sub_boss_room.unwrap();
        let entrance_room = f.room_index_at(f.entrance.0, f.entrance.1).unwrap();
        let dist = walk(&f, f.entrance);
        let at_centre = |r: &Room| {
            let (x, y) = r.center();
            dist[(y * f.width + x) as usize]
        };
        let others: Vec<&Room> = f
            .rooms
            .iter()
            .enumerate()
            .filter(|&(i, r)| !r.secret && i != entrance_room)
            .map(|(_, r)| r)
            .collect();
        let mut ds: Vec<u32> = others.iter().map(|r| at_centre(r)).collect();
        let mut areas: Vec<u32> = others.iter().map(|r| r.w * r.h).collect();
        ds.sort_unstable();
        areas.sort_unstable();
        let r = &f.rooms[room];
        total += 1;
        if at_centre(r) >= ds[ds.len() / 2] {
            far += 1;
        }
        if r.w * r.h >= areas[areas.len() / 2] {
            big += 1;
        }
    }
    assert!(far * 10 >= total * 9, "far on {far} of {total}");
    assert!(big * 10 >= total * 9, "big on {big} of {total}");
}

#[test]
fn a_sub_boss_stands_alone() {
    let (mut floors, mut enemies, mut chests, mut next_door) = (0, 0, 0, 0);
    for depth in [2, 4, 7, 9, 12, 14] {
        for seed in 0..150u64 {
            let p = GenParams {
                depth,
                ..GenParams::default()
            };
            let f = generate(seed, &p);
            let c = || ctx_spawns(seed, &p, &f);
            assert_eq!(f.spawns_of(SpawnKind::SubBoss).count(), 1, "{}", c());
            let boss = f.spawns_of(SpawnKind::SubBoss).next().unwrap();
            let room = f.sub_boss_room.expect("sub-boss room recorded");
            assert_eq!(f.room_index_at(boss.x, boss.y), Some(room), "{}", c());
            // It has its room to itself, but for a chest at times.
            for s in f.spawns_in(room).filter(|s| *s != boss) {
                assert_eq!(s.kind, SpawnKind::Chest, "{s:?}\n{}", c());
                chests += 1;
            }
            // Nor does anything stand near it in the rooms about.
            for s in &f.spawns {
                if matches!(s.kind, SpawnKind::Enemy | SpawnKind::Elite) {
                    assert!(!crowds_sub_boss(&f, s.x, s.y), "{s:?}\n{}", c());
                }
            }
            // And no pack may creep in, neither round an enemy the floor
            // has nor from the middle of any room.
            let spawns = f.spawns.iter().map(|s| (s.x, s.y));
            for (x, y) in spawns.chain(f.rooms.iter().map(Room::center)) {
                for (tx, ty) in f.prowl(x, y) {
                    assert_ne!(f.room_index_at(tx, ty), Some(room), "{}", c());
                    assert!(!crowds_sub_boss(&f, tx, ty), "({tx}, {ty})\n{}", c());
                }
            }
            assert!(f.prowl(boss.x, boss.y).is_empty(), "{}", c());
            let here = f.spawns_of(SpawnKind::Enemy).count();
            assert!(here >= 5, "only {here} enemies\n{}", c());
            enemies += here;
            // A room within reach of it may still hold some, farther off.
            next_door += usize::from(f.rooms.iter().enumerate().any(|(i, r)| {
                i != room
                    && room_tiles(r).any(|(x, y)| crowds_sub_boss(&f, x, y))
                    && f.spawns_in(i).any(|s| s.kind == SpawnKind::Enemy)
            }));
            floors += 1;
        }
    }
    // The rest of the floor is as full as ever.
    assert!(
        enemies > 15 * floors,
        "{enemies} enemies on {floors} floors"
    );
    assert!(chests > 0 && next_door > 0, "{chests} {next_door}");
}

#[test]
fn enemies_scale_with_room_size_and_depth() {
    // Enemies per eligible room tile, summed over many floors.
    let density = |depth: u32| -> f64 {
        let (mut enemies, mut area) = (0usize, 0u32);
        for seed in 0..60 {
            let f = generate(
                seed,
                &GenParams {
                    depth,
                    ..GenParams::default()
                },
            );
            let entrance_room = f.room_index_at(f.entrance.0, f.entrance.1).unwrap();
            for (i, r) in f.rooms.iter().enumerate() {
                if !r.secret && i != entrance_room && Some(i) != f.boss_room {
                    area += r.w * r.h;
                }
            }
            enemies += f.spawns_of(SpawnKind::Enemy).count();
        }
        enemies as f64 / f64::from(area)
    };
    let (d1, d11, d31) = (density(1), density(11), density(31));
    assert!(d1 > 0.01, "depth 1 density {d1}");
    assert!(d11 > d1 * 1.3, "depth 1 {d1} vs depth 11 {d11}");
    assert!(d31 > d11 * 1.3, "depth 11 {d11} vs depth 31 {d31}");
    // Layer 1 is gentle: a few enemies a floor, not a horde.
    let f = generate(1, &GenParams::default());
    let n = f.spawns_of(SpawnKind::Enemy).count();
    assert!(
        (1..=30).contains(&n),
        "{n} enemies on depth 1\n{}",
        f.to_ascii_with_spawns()
    );

    // Bigger rooms hold more enemies, and some eligible rooms hold none.
    let (mut small, mut small_n, mut large, mut large_n, mut empty) = (0, 0, 0, 0, 0);
    for seed in 0..100 {
        let f = generate(
            seed,
            &GenParams {
                depth: 8,
                ..GenParams::default()
            },
        );
        let entrance_room = f.room_index_at(f.entrance.0, f.entrance.1).unwrap();
        for (i, r) in f.rooms.iter().enumerate() {
            if r.secret || i == entrance_room {
                continue;
            }
            let n = f
                .spawns_in(i)
                .filter(|s| s.kind == SpawnKind::Enemy)
                .count();
            if n == 0 {
                empty += 1;
            }
            if r.w * r.h <= 30 {
                small += n;
                small_n += 1;
            } else if r.w * r.h >= 80 {
                large += n;
                large_n += 1;
            }
        }
    }
    let (small, large) = (small as f64 / small_n as f64, large as f64 / large_n as f64);
    assert!(large > small * 2.0, "small rooms {small} vs large {large}");
    assert!(empty > 50, "only {empty} empty rooms");
}

#[test]
fn chests_sit_in_corners_and_ordinary_rooms_get_some() {
    let (mut chests, mut cornered, mut walled, mut ordinary) = (0, 0, 0, 0);
    for seed in 0..100 {
        let f = generate(seed, &GenParams::default());
        for s in f.spawns_of(SpawnKind::Chest) {
            let walls = [(0, -1), (1, 0), (0, 1), (-1, 0)]
                .iter()
                .filter(|&&(dx, dy)| f.tile(s.x as i32 + dx, s.y as i32 + dy) == Tile::Wall)
                .count();
            chests += 1;
            cornered += usize::from(walls >= 2);
            walled += usize::from(walls >= 1);
            ordinary += usize::from(!f.room_at(s.x, s.y).unwrap().secret);
        }
    }
    assert!(
        cornered * 10 >= chests * 8,
        "{cornered} of {chests} in corners"
    );
    assert!(
        walled * 100 >= chests * 98,
        "{walled} of {chests} against a wall"
    );
    assert!(ordinary > 50, "only {ordinary} chests in ordinary rooms");
}

/// Some secret rooms have an elite sealed in with the chests, most do not,
/// and it stands clear of the door so the way in is never corked.
#[test]
fn some_secret_rooms_hold_an_elite() {
    let (mut rooms, mut elites) = (0, 0);
    for seed in 0..300 {
        let p = GenParams {
            depth: 1 + (seed % 12) as u32,
            ..Default::default()
        };
        let f = generate(seed, &p);
        rooms += f.rooms.iter().filter(|r| r.secret).count();
        for s in f.spawns_of(SpawnKind::Elite) {
            elites += 1;
            let room = f.room_at(s.x, s.y).expect("elite in a room");
            assert!(room.secret, "{}", ctx_spawns(seed, &p, &f));
            // Walled in: the tiles it can reach hold no way out.
            let reach = flood(&f, (s.x, s.y), false);
            let out = reach[(f.entrance.1 * f.width + f.entrance.0) as usize];
            assert!(!out, "{}", ctx_spawns(seed, &p, &f));
        }
    }
    assert!(rooms > 300, "only {rooms} secret rooms");
    // Two rooms in five, give or take.
    assert!(
        elites * 100 > rooms * 30 && elites * 100 < rooms * 50,
        "{elites} elites in {rooms} secret rooms"
    );
}

#[test]
fn tiny_and_extreme_params_place_spawns_safely() {
    let sizes = [0, 1, 3, 11, 12, 13, 14, 17, 19];
    let depths = [
        0,
        1,
        2,
        3,
        4,
        5,
        9,
        10,
        15,
        50,
        1_000_000,
        u32::MAX - 1,
        u32::MAX,
    ];
    for &width in &sizes {
        for &height in &sizes {
            for &depth in &depths {
                for seed in [0, 1, 42, u64::MAX] {
                    let p = GenParams {
                        width,
                        height,
                        depth,
                    };
                    check_spawn_rules(seed, &p, &generate(seed, &p));
                }
            }
        }
    }
    for p in [
        GenParams {
            width: u32::MAX,
            height: 12,
            depth: 5,
        },
        GenParams {
            width: 12,
            height: u32::MAX,
            depth: 4,
        },
        GenParams {
            width: MAX_FLOOR_SIZE,
            height: MAX_FLOOR_SIZE,
            depth: u32::MAX,
        },
    ] {
        check_spawn_rules(9, &p, &generate(9, &p));
    }
}

#[test]
fn corridors_are_one_tile_wide() {
    // A 2x2 block of corridor tiles is a bulge. Only blocks the tidy pass
    // must keep (beside a door) may remain, and those are rare.
    let mut blocks = 0;
    let mut floors = 0;
    for (p, seeds) in configs() {
        for seed in 0..seeds.min(60) {
            let f = generate(seed, &p);
            floors += 1;
            let corridor =
                |x: u32, y: u32| at(&f, x, y) == Tile::Floor && f.room_at(x, y).is_none();
            for y in 0..f.height - 1 {
                for x in 0..f.width - 1 {
                    if corridor(x, y)
                        && corridor(x + 1, y)
                        && corridor(x, y + 1)
                        && corridor(x + 1, y + 1)
                    {
                        blocks += 1;
                    }
                }
            }
        }
    }
    assert!(
        blocks * 20 <= floors,
        "{blocks} bulges over {floors} floors"
    );
}

#[test]
fn ascii_overlay_draws_spawns() {
    let p = GenParams {
        width: 48,
        height: 24,
        depth: 5,
    };
    let f = generate(7, &p);
    let s = f.to_ascii_with_spawns();
    let lines: Vec<&[u8]> = s.lines().map(str::as_bytes).collect();
    assert_eq!(lines.len(), 24);
    assert!(lines.iter().all(|l| l.len() == 48));
    assert_eq!(s.matches('B').count(), 1);
    for sp in &f.spawns {
        assert_eq!(
            lines[sp.y as usize][sp.x as usize] as char,
            sp.kind.to_char()
        );
    }
    // Everything else matches the plain dump.
    let plain = f.to_ascii();
    for (a, b) in plain.chars().zip(s.chars()) {
        assert!(a == b || "eEcbBL^*".contains(b));
    }
}

#[test]
fn spawn_queries() {
    let f = generate(
        3,
        &GenParams {
            depth: 10,
            ..GenParams::default()
        },
    );
    assert!(!f.spawns.is_empty());
    for s in &f.spawns {
        assert_eq!(f.spawn_at(s.x, s.y), Some(s));
        let room = f.room_index_at(s.x, s.y).unwrap();
        assert!(f.spawns_in(room).any(|t| t == s));
        assert_eq!(Some(&f.rooms[room]), f.room_at(s.x, s.y));
    }
    assert_eq!(f.spawn_at(f.entrance.0, f.entrance.1), None);
    assert_eq!(f.spawns_in(usize::MAX).count(), 0);
    let total: usize = (0..f.rooms.len()).map(|i| f.spawns_in(i).count()).sum();
    assert_eq!(total, f.spawns.len());
    assert!(SpawnKind::Chest.blocks_movement() && !SpawnKind::Chest.is_hostile());
    assert!(SpawnKind::Boss.is_hostile() && !SpawnKind::Enemy.blocks_movement());
}

#[test]
fn a_pack_prowls_only_where_a_hostile_may_stand() {
    let mut found = 0;
    for_each_placed_floor(|seed, p, f| {
        let dist = walk(f, f.entrance);
        for s in f.spawns.iter().filter(|s| s.kind.is_hostile()) {
            let room = f.room_at(s.x, s.y).unwrap();
            let tiles = f.prowl(s.x, s.y);
            if room.secret {
                assert!(tiles.is_empty(), "{}", ctx_spawns(seed, p, f));
            }
            let mut last = 0;
            for &(x, y) in &tiles {
                let steps = dist[(y * f.width + x) as usize];
                let beside_a_door = [(0, -1), (1, 0), (0, 1), (-1, 0)]
                    .iter()
                    .any(|&(dx, dy)| f.tile(x as i32 + dx, y as i32 + dy) == Tile::Door);
                let away = x.abs_diff(s.x).pow(2) + y.abs_diff(s.y).pow(2);
                assert!(
                    room.contains(x, y)
                        && !room.contains(f.entrance.0, f.entrance.1)
                        && at(f, x, y) == Tile::Floor
                        && f.spawn_at(x, y).is_none()
                        && steps != u32::MAX
                        && steps >= SAFE_DISTANCE
                        && !beside_a_door
                        && away >= last,
                    "({x}, {y}) {}",
                    ctx_spawns(seed, p, f)
                );
                last = away;
            }
            found += tiles.len();
        }
        assert!(f.prowl(f.entrance.0, f.entrance.1).is_empty());
        assert!(f.prowl(u32::MAX, 0).is_empty());
    });
    assert!(found > 1000, "{found}");
}

#[test]
fn reveal_secret_door_only_changes_secret_doors() {
    let mut f = generate(4, &GenParams::default());
    let (x, y) = f.secret_doors()[0];
    assert!(!f.reveal_secret_door(f.entrance.0, f.entrance.1));
    assert!(!f.reveal_secret_door(u32::MAX, 0));
    assert!(f.reveal_secret_door(x, y));
    assert_eq!(at(&f, x, y), Tile::Door);
    assert!(!f.reveal_secret_door(x, y));
}

#[test]
fn a_floor_drawn_by_hand_is_what_was_drawn() {
    let f = Floor::from_ascii(&[
        "#########",
        "#@.G..S.#",
        "#.#####.#",
        "#.=...>",
        "#########",
    ]);
    assert_eq!((f.width, f.height), (9, 5));
    assert_eq!(f.entrance, (1, 1));
    assert_eq!(f.stairs, (6, 3));
    assert_eq!(at(&f, 1, 1), Tile::Floor);
    assert_eq!(at(&f, 3, 1), Tile::Gate);
    assert_eq!(at(&f, 6, 1), Tile::SecretDoor);
    assert_eq!(at(&f, 2, 3), Tile::Barred);
    assert_eq!(at(&f, 6, 3), Tile::StairsDown);
    // A short row is filled out with wall.
    assert_eq!(at(&f, 7, 3), Tile::Wall);
    assert_eq!(at(&f, 8, 3), Tile::Wall);
    assert_eq!((f.kind, f.depth), (FloorKind::Normal, 1));
    assert!(f.rooms.is_empty() && f.spawns.is_empty());
    assert!(f.gates.is_empty() && f.barred.is_empty() && f.traps.is_empty());
    // It draws back as it was drawn.
    let drawn = f.to_ascii();
    let mut rows = drawn.lines();
    assert_eq!(rows.next(), Some("#########"));
    assert_eq!(rows.next(), Some("#@.G..S.#"));
    assert_eq!(rows.nth(1), Some("#.=...>##"));
    // With no entrance marked it is the first open tile, and with no
    // stairs they are where the entrance is.
    let bare = Floor::from_ascii(&["###", "#..", "###"]);
    assert_eq!((bare.entrance, bare.stairs), ((1, 1), (1, 1)));
}

#[test]
fn a_shut_door_blocks_until_it_is_opened_and_then_is_a_door() {
    let mut f = Floor::from_ascii(&["#######", "#@G.=.#", "#######"]);
    for tile in [Tile::Gate, Tile::Barred] {
        assert!(!tile.is_walkable() && tile.is_shut_door() && tile.is_doorway());
    }
    assert!(Tile::Door.is_doorway() && !Tile::Door.is_shut_door());
    assert!(Tile::SecretDoor.is_doorway() && !Tile::SecretDoor.is_shut_door());
    assert!(!Tile::Wall.is_doorway() && !Tile::Floor.is_doorway());
    assert_eq!(f.shut_doors(), [(2, 1), (4, 1)]);
    // Nothing else opens, and a door opens once.
    assert!(!f.open_door(1, 1));
    assert!(!f.open_door(0, 0));
    assert!(!f.open_door(u32::MAX, 0));
    assert!(f.open_door(4, 1));
    assert_eq!(at(&f, 4, 1), Tile::Door);
    assert!(!f.open_door(4, 1));
    assert_eq!(f.shut_doors(), [(2, 1)]);
    // Neither is a secret door, to be found by searching.
    assert!(f.secret_doors().is_empty());
    assert_eq!(f.secret_door_into(1, 1), None);
    assert_eq!(f.secret_door_into(0, 0), None);
    assert!(!f.reveal_secret_door(2, 1));
}

#[test]
fn hidden_is_what_lies_behind_a_secret_door_and_not_behind_a_shut_one() {
    let mut f = Floor::from_ascii(&["###########", "#@.G..=..S.#", "###########"]);
    let hidden = |f: &Floor| -> Vec<u32> {
        let h = f.hidden();
        (0..f.width)
            .filter(|&x| h[(f.width + x) as usize])
            .collect()
    };
    // Past the gate and the barred door is shut off, but not hidden.
    assert_eq!(hidden(&f), [10]);
    assert!(f.reveal_secret_door(9, 1));
    assert!(hidden(&f).is_empty());
    // The gates and barred doors a floor was made with stay on its lists
    // when they are opened.
    let lever = Lever {
        at: (1, 1),
        face: (0, -1),
    };
    f.gates.push(Gate {
        door: (3, 1),
        lever,
        vault: None,
    });
    f.barred.push(Barred {
        door: (6, 1),
        from: (7, 1),
    });
    assert!(f.open_door(3, 1) && f.open_door(6, 1));
    assert_eq!(f.gate_at(3, 1).map(|g| g.lever), Some(lever));
    assert_eq!(f.barred_at(6, 1).map(|b| b.from), Some((7, 1)));
    assert!(f.gate_at(6, 1).is_none() && f.barred_at(3, 1).is_none());
}

// ---- doors that are shut, levers, dart traps --------------------------------

/// Steps from `start` to every tile of `f` as it stands; `u32::MAX` where
/// there is no way.
fn steps_from(f: &Floor, start: (u32, u32)) -> Vec<u32> {
    walk(f, start)
}

/// How many steps it takes to walk the whole of `f` and leave by its
/// stairs: from the entrance to the nearest room not yet seen, again and
/// again, a vault among them once its gate is open, and then to the
/// stairs. On the way every lever is pulled and every barred door opened
/// from the side it opens from, each when it is the nearest thing left to
/// do. With `plain`, the floor is walked as it would be without them: each
/// shorter way round walled up and each vault standing open.
fn full_clear(f: &Floor, plain: bool) -> u32 {
    let mut g = f.clone();
    let w = f.width as usize;
    // What there is to walk to, and the door that doing so opens.
    type Errand = ((u32, u32), Option<(u32, u32)>);
    let mut errands: Vec<Errand> = f
        .rooms
        .iter()
        .filter(|r| !r.secret)
        .map(|r| (r.center(), None))
        .collect();
    if plain {
        for gate in &f.gates {
            let i = (gate.door.1 * f.width + gate.door.0) as usize;
            g.tiles[i] = if gate.vault.is_some() {
                Tile::Door
            } else {
                Tile::Wall
            };
        }
        for barred in &f.barred {
            g.tiles[(barred.door.1 * f.width + barred.door.0) as usize] = Tile::Wall;
        }
    } else {
        errands.extend(f.gates.iter().map(|x| (x.lever.at, Some(x.door))));
        errands.extend(f.barred.iter().map(|x| (x.from, Some(x.door))));
    }
    let mut at = f.entrance;
    let mut total = 0;
    while !errands.is_empty() {
        let steps = steps_from(&g, at);
        let to = |&((x, y), _): &Errand| steps[y as usize * w + x as usize];
        let next = (0..errands.len())
            .min_by_key(|&i| (to(&errands[i]), i))
            .unwrap();
        let far = to(&errands[next]);
        assert_ne!(
            far,
            u32::MAX,
            "nothing left can be walked to\n{}",
            f.to_ascii()
        );
        let (place, door) = errands.remove(next);
        total += far;
        at = place;
        if let Some((x, y)) = door {
            assert!(g.open_door(x, y));
        }
    }
    let steps = steps_from(&g, at);
    total + steps[f.stairs.1 as usize * w + f.stairs.0 as usize]
}

/// Steps over `f` with every door on it shut, from `start`.
fn shut_steps(f: &Floor, start: (u32, u32)) -> impl Fn((u32, u32)) -> u32 {
    let steps = walk(f, start);
    let w = f.width;
    move |(x, y)| steps[(y * w + x) as usize]
}

/// Both sets of floors: the shapes, and the depths.
fn for_every_floor(mut check: impl FnMut(u64, &GenParams, &Floor)) {
    for_each_floor(&mut check);
    for_each_placed_floor(&mut check);
}

#[test]
fn levers_gates_and_barred_doors_keep_their_rules() {
    for_every_floor(|seed, p, f| {
        let c = || ctx_spawns(seed, p, f);
        let from_entrance = shut_steps(f, f.entrance);
        // The lists and the tiles agree.
        let mut doors: Vec<(u32, u32)> = Vec::new();
        for g in &f.gates {
            assert_eq!(at(f, g.door.0, g.door.1), Tile::Gate, "{}", c());
            doors.push(g.door);
        }
        for b in &f.barred {
            assert_eq!(at(f, b.door.0, b.door.1), Tile::Barred, "{}", c());
            doors.push(b.door);
        }
        doors.sort_by_key(|&(x, y)| (y, x));
        assert_eq!(doors, f.shut_doors(), "{}", c());

        // Every lever can be walked to and pulled with every door shut.
        let mut stood: Vec<(u32, u32)> = Vec::new();
        for g in &f.gates {
            let (x, y) = g.lever.at;
            let (wx, wy) = (x as i32 + g.lever.face.0, y as i32 + g.lever.face.1);
            assert_eq!(at(f, x, y), Tile::Floor, "lever {g:?}\n{}", c());
            assert_ne!(from_entrance(g.lever.at), u32::MAX, "lever {g:?}\n{}", c());
            assert_eq!(f.tile(wx, wy), Tile::Wall, "lever {g:?}\n{}", c());
            assert!(
                g.lever.face.0.abs() + g.lever.face.1.abs() == 1,
                "lever {g:?}\n{}",
                c()
            );
            // No doorway beside it along the wall.
            for (ax, ay) in [
                (-g.lever.face.1, g.lever.face.0),
                (g.lever.face.1, -g.lever.face.0),
            ] {
                assert!(
                    !f.tile(wx + ax, wy + ay).is_doorway(),
                    "lever {g:?}\n{}",
                    c()
                );
            }
            assert_ne!(g.lever.at, f.entrance, "{}", c());
            assert!(
                f.spawn_at(x, y).is_none(),
                "lever {g:?} under a spawn\n{}",
                c()
            );
            // Never in a boss's arena.
            if let Some(room) = f.room_index_at(x, y) {
                assert_ne!(Some(room), f.boss_room, "lever {g:?}\n{}", c());
            }
            assert!(!stood.contains(&g.lever.at), "{}", c());
            stood.push(g.lever.at);
        }
        // Every barred door opens from open ground next to it.
        for b in &f.barred {
            let (x, y) = b.from;
            assert_eq!(
                b.door.0.abs_diff(x) + b.door.1.abs_diff(y),
                1,
                "{b:?}\n{}",
                c()
            );
            assert_eq!(at(f, x, y), Tile::Floor, "{b:?}\n{}", c());
            assert_ne!(from_entrance(b.from), u32::MAX, "{b:?}\n{}", c());
            assert!(f.spawn_at(x, y).is_none(), "{b:?} under a spawn\n{}", c());
            assert!(!stood.contains(&b.from), "{}", c());
            stood.push(b.from);
        }
    });
}

#[test]
fn a_vault_is_a_room_with_one_gate_a_chest_and_its_lever_outside() {
    let (mut floors, mut with_vault, mut vaults) = (0, 0, 0);
    for_every_floor(|seed, p, f| {
        let c = || ctx_spawns(seed, p, f);
        floors += 1;
        with_vault += usize::from(f.gates.iter().any(|g| g.vault.is_some()));
        let (sx, sy) = f.stairs;
        let (ex, ey) = f.entrance;
        for g in f.gates.iter().filter(|g| g.vault.is_some()) {
            vaults += 1;
            let i = g.vault.unwrap();
            let r = f.rooms[i];
            assert!(!r.secret, "{}", c());
            assert!(!r.contains(sx, sy) && !r.contains(ex, ey), "{}", c());
            assert_ne!(Some(i), f.boss_room, "{}", c());
            assert_ne!(Some(i), f.sub_boss_room, "{}", c());
            // Its gate is the one way through its wall.
            let ways: Vec<(u32, u32)> = ring(&r)
                .into_iter()
                .filter(|&(x, y)| at(f, x, y) != Tile::Wall)
                .collect();
            assert_eq!(ways, [g.door], "vault {r:?}\n{}", c());
            // A chest inside and nothing that fights.
            assert!(
                f.spawns_in(i).any(|s| s.kind == SpawnKind::Chest),
                "vault {r:?} holds no chest\n{}",
                c()
            );
            assert!(
                f.spawns_in(i).all(|s| !s.kind.is_hostile()),
                "vault {r:?}\n{}",
                c()
            );
            // The lever is outside, a short walk from the gate.
            assert!(!r.contains(g.lever.at.0, g.lever.at.1), "{}", c());
            let outside = beside(g.door.0, g.door.1)
                .into_iter()
                .map(|(x, y)| (x as u32, y as u32))
                .find(|&(x, y)| at(f, x, y).is_walkable() && !r.contains(x, y))
                .expect("a way up to the gate");
            let away = shut_steps(f, outside)(g.lever.at);
            assert!(
                (VAULT_LEVER_NEAR..=VAULT_LEVER_FAR).contains(&away),
                "lever {away} steps from its vault {r:?}\n{}",
                c()
            );
        }
    });
    // Common, and not on every floor.
    assert!(
        with_vault * 10 > floors * 2 && with_vault * 10 < floors * 8,
        "{with_vault} of {floors}, {vaults} vaults"
    );
}

#[test]
fn no_vault_shuts_in_the_lever_of_another() {
    // Floors where the room the first vault's lever is in has one door and
    // leads nowhere, and so could be a vault itself.
    for (seed, width, height, depth) in [
        (244_255, 64, 64, 10),
        (130_922, 48, 48, 23),
        (481_668, 90, 40, 23),
    ] {
        let p = GenParams {
            width,
            height,
            depth,
        };
        let f = generate(seed, &p);
        assert!(!f.gates.is_empty(), "{}", ctx(seed, &p, &f));
        let steps = shut_steps(&f, f.entrance);
        for g in &f.gates {
            let c = || ctx_spawns(seed, &p, &f);
            assert_ne!(steps(g.lever.at), u32::MAX, "lever {g:?}\n{}", c());
        }
    }
}

#[test]
fn a_way_round_is_a_dig_through_rock_that_saves_a_long_walk() {
    for_every_floor(|seed, p, f| {
        let c = || ctx_spawns(seed, p, f);
        let links = f.barred.iter().map(|b| (b.door, None)).chain(
            f.gates
                .iter()
                .filter(|g| g.vault.is_none())
                .map(|g| (g.door, Some(g.lever))),
        );
        for (door, lever) in links {
            // The two ways off the door: both can be walked to with every
            // door shut, and the walk between them is a long one.
            let sides: Vec<(u32, u32)> = beside(door.0, door.1)
                .into_iter()
                .filter(|&(x, y)| f.tile(x, y).is_walkable())
                .map(|(x, y)| (x as u32, y as u32))
                .collect();
            assert_eq!(sides.len(), 2, "door {door:?}\n{}", c());
            let from_first = shut_steps(f, sides[0]);
            let round = from_first(sides[1]);
            assert_ne!(round, u32::MAX, "door {door:?} is the only way\n{}", c());
            assert!(
                round >= LINK_APART + 2,
                "door {door:?} saves only {round} steps\n{}",
                c()
            );
            // A gate's lever is close by one side of it.
            if let Some(lever) = lever {
                let near = sides
                    .iter()
                    .map(|&side| shut_steps(f, side)(lever.at))
                    .min()
                    .unwrap();
                assert!(near <= LINK_LEVER_REACH, "lever {near} steps off\n{}", c());
            }
        }
    });
}

#[test]
fn the_ways_round_shorten_a_full_clear() {
    // On the floors the game plays on, at a few depths: a tenth off the
    // walk at the least, and seldom a floor the longer for its vaults.
    for depth in [1, 3, 7] {
        let p = GenParams {
            depth,
            ..GenParams::default()
        };
        let n = 60;
        let (mut plain, mut worked, mut longer, mut with_way) = (0u64, 0u64, 0, 0);
        for seed in 0..n {
            let f = generate(seed, &p);
            let (a, b) = (full_clear(&f, true), full_clear(&f, false));
            plain += u64::from(a);
            worked += u64::from(b);
            longer += u32::from(b > a);
            with_way +=
                u32::from(!f.barred.is_empty() || f.gates.iter().any(|g| g.vault.is_none()));
        }
        assert!(
            worked * 10 <= plain * 9,
            "depth {depth}: {plain} steps without, {worked} with"
        );
        assert!(
            longer * 5 <= n as u32,
            "depth {depth}: {longer} of {n} longer"
        );
        assert!(
            with_way * 4 >= n as u32 * 3,
            "depth {depth}: {with_way} of {n} have a way round"
        );
    }
}

#[test]
fn dart_traps_keep_their_rules() {
    let (mut in_rooms, mut in_passages) = (0, 0);
    for_every_floor(|seed, p, f| {
        let c = || ctx_spawns(seed, p, f);
        let from_entrance = shut_steps(f, f.entrance);
        let hidden = f.hidden();
        for (i, t) in f.traps.iter().enumerate() {
            let (px, py) = t.plate;
            let (dx, dy) = t.dir;
            assert_eq!(dx.abs() + dy.abs(), 1, "{t:?}\n{}", c());
            assert_eq!(at(f, t.slit.0, t.slit.1), Tile::Wall, "{t:?}\n{}", c());
            assert_eq!(at(f, px, py), Tile::Floor, "{t:?}\n{}", c());
            // A straight line of plain floor from the slit to the plate.
            let away = t.slit.0.abs_diff(px) + t.slit.1.abs_diff(py);
            assert!((TRAP_NEAR..=TRAP_FAR).contains(&away), "{t:?}\n{}", c());
            for k in 1..=away as i32 {
                let (x, y) = (t.slit.0 as i32 + dx * k, t.slit.1 as i32 + dy * k);
                assert_eq!(f.tile(x, y), Tile::Floor, "{t:?} at {k}\n{}", c());
                assert_eq!(
                    f.room_index_at(x as u32, y as u32),
                    f.room_index_at(px, py),
                    "{t:?}\n{}",
                    c()
                );
                // A chest would stop every dart short of the plate.
                assert!(
                    f.spawn_at(x as u32, y as u32)
                        .is_none_or(|s| !s.kind.blocks_movement()),
                    "{t:?} behind a chest\n{}",
                    c()
                );
            }
            assert_eq!(
                (
                    t.slit.0 as i32 + dx * away as i32,
                    t.slit.1 as i32 + dy * away as i32
                ),
                (px as i32, py as i32),
                "{t:?}\n{}",
                c()
            );
            // Where the player gets to it, and not at once.
            let steps = from_entrance(t.plate);
            assert!(
                steps != u32::MAX && steps >= SAFE_DISTANCE,
                "{t:?}\n{}",
                c()
            );
            assert!(!hidden[(py * f.width + px) as usize], "{t:?}\n{}", c());
            let room = f.room_index_at(px, py);
            if let Some(room) = room {
                assert!(
                    !f.rooms[room].contains(f.entrance.0, f.entrance.1),
                    "{t:?}\n{}",
                    c()
                );
                assert_ne!(Some(room), f.boss_room, "{t:?}\n{}", c());
                assert_ne!(Some(room), f.sub_boss_room, "{t:?}\n{}", c());
                assert!(!is_vault(f, room), "{t:?}\n{}", c());
                assert_eq!(t.against, (0, 0), "{t:?}\n{}", c());
                in_rooms += 1;
            } else {
                // In a passage one tile wide, against one of its walls.
                let (ax, ay) = t.against;
                assert_eq!(ax.abs() + ay.abs(), 1, "{t:?}\n{}", c());
                assert_eq!(ax * dx + ay * dy, 0, "{t:?}\n{}", c());
                for side in [1, -1] {
                    let wall = f.tile(px as i32 + ax * side, py as i32 + ay * side);
                    assert_eq!(wall, Tile::Wall, "{t:?}\n{}", c());
                }
                in_passages += 1;
            }
            // Nothing else has the tile, and nothing is worked from it.
            assert!(f.spawn_at(px, py).is_none(), "{t:?}\n{}", c());
            assert!(
                f.gates.iter().all(|g| g.lever.at != t.plate),
                "{t:?}\n{}",
                c()
            );
            assert!(f.barred.iter().all(|b| b.from != t.plate), "{t:?}\n{}", c());
            for (nx, ny) in beside(px, py) {
                let n = f.tile(nx, ny);
                assert!(n != Tile::StairsDown && !n.is_doorway(), "{t:?}\n{}", c());
            }
            // No lever on the face the slit is in, no doorway beside it.
            let front = ((t.slit.0 as i32 + dx) as u32, (t.slit.1 as i32 + dy) as u32);
            assert!(
                f.gates
                    .iter()
                    .all(|g| g.lever.at != front || g.lever.face != (-dx, -dy)),
                "{t:?}\n{}",
                c()
            );
            for (ax, ay) in [(dy, dx), (-dy, -dx)] {
                let n = f.tile(t.slit.0 as i32 + ax, t.slit.1 as i32 + ay);
                assert!(!n.is_doorway(), "{t:?}\n{}", c());
            }
            // Apart from every other.
            for o in &f.traps[i + 1..] {
                assert_ne!(o.slit, t.slit, "{}", c());
                assert!(
                    o.plate.0.abs_diff(px) >= TRAP_SPACING
                        || o.plate.1.abs_diff(py) >= TRAP_SPACING,
                    "{t:?} and {o:?}\n{}",
                    c()
                );
            }
        }
    });
    assert!(
        in_rooms > 300 && in_passages > 300,
        "{in_rooms} {in_passages}"
    );
}

#[test]
fn traps_come_with_depth_and_the_first_floor_has_few() {
    let count = |depth: u32| -> (usize, usize) {
        let p = GenParams {
            depth,
            ..GenParams::default()
        };
        let traps: Vec<usize> = (0..60).map(|seed| generate(seed, &p).traps.len()).collect();
        (traps.iter().sum(), *traps.iter().max().unwrap())
    };
    let (first, most_first) = count(1);
    let (deep, most_deep) = count(9);
    assert!(most_first <= 2, "{most_first} on a first floor");
    assert!(first >= 60, "{first} on 60 first floors");
    assert!(deep > first * 2, "{deep} deep, {first} on the first");
    assert!(most_deep <= 8, "{most_deep}");
}

/// Prints what the shorter ways round save on a full clear of the floors
/// the game plays on. Run with `--ignored --nocapture`.
#[test]
#[ignore = "prints a table"]
fn what_the_ways_round_save() {
    for depth in [1, 3, 5, 7, 9, 12] {
        let p = GenParams {
            depth,
            ..GenParams::default()
        };
        let (mut plain, mut worked, mut worse, mut worst) = (0u64, 0u64, 0, 0i64);
        let (mut barred, mut gates, mut vaults, mut traps) = (0, 0, 0, 0);
        let n = 200;
        for seed in 0..n {
            let f = generate(seed, &p);
            let (a, b) = (full_clear(&f, true), full_clear(&f, false));
            plain += u64::from(a);
            worked += u64::from(b);
            if b > a {
                worse += 1;
            }
            worst = worst.max(i64::from(b) - i64::from(a));
            barred += f.barred.len();
            vaults += f.gates.iter().filter(|g| g.vault.is_some()).count();
            gates += f.gates.iter().filter(|g| g.vault.is_none()).count();
            traps += f.traps.len();
        }
        println!(
            "depth {depth:2}: full clear {} -> {} steps ({:+.1}%), longer on {worse} of {n} (by {worst} at worst); per floor {:.2} barred, {:.2} gates, {:.2} vaults, {:.2} traps",
            plain / n,
            worked / n,
            (worked as f64 / plain as f64 - 1.0) * 100.0,
            barred as f64 / n as f64,
            gates as f64 / n as f64,
            vaults as f64 / n as f64,
            traps as f64 / n as f64,
        );
    }
}
