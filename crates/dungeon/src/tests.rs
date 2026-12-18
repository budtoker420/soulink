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

/// Tiles reachable from `start`, by 4-way steps over walkable tiles, and over
/// secret doors too if `through_secret`.
fn flood(f: &Floor, start: (u32, u32), through_secret: bool) -> Vec<bool> {
    let w = f.width as usize;
    let pass = |t: Tile| t.is_walkable() || (through_secret && t == Tile::SecretDoor);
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
                    matches!(t, Tile::Wall | Tile::Door | Tile::SecretDoor),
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
fn every_open_room_and_stairs_reachable_but_no_secret_room() {
    for_each_floor(|seed, p, f| {
        let c = || ctx(seed, p, f);
        let w = f.width as usize;
        let seen = flood(f, f.entrance, false);
        assert!(
            seen[f.stairs.1 as usize * w + f.stairs.0 as usize],
            "stairs cut off\n{}",
            c()
        );
        for r in &f.rooms {
            for (x, y) in room_tiles(r) {
                let reached = seen[y as usize * w + x as usize];
                assert_eq!(reached, !r.secret, "room {r:?} tile {x},{y}\n{}", c());
            }
        }
    });
}

#[test]
fn everything_reachable_through_secret_doors() {
    for_each_floor(|seed, p, f| {
        let seen = flood(f, f.entrance, true);
        for (i, &t) in f.tiles().iter().enumerate() {
            if t != Tile::Wall {
                assert!(seen[i], "orphan {t:?} at index {i}\n{}", ctx(seed, p, f));
            }
        }
        // And with every secret door revealed, it's all walkable.
        let mut g = f.clone();
        for (x, y) in f.secret_doors() {
            assert!(g.reveal_secret_door(x, y));
        }
        assert!(g.secret_doors().is_empty());
        let seen = flood(&g, g.entrance, false);
        for r in &g.rooms {
            let (x, y) = r.center();
            assert!(seen[(y * g.width + x) as usize], "{}", ctx(seed, p, f));
        }
    });
}

#[test]
fn secret_rooms_have_exactly_one_secret_door_and_no_other_opening() {
    for_each_floor(|seed, p, f| {
        let c = || ctx(seed, p, f);
        let secret_rooms: Vec<&Room> = f.rooms.iter().filter(|r| r.secret).collect();
        assert_eq!(f.secret_doors().len(), secret_rooms.len(), "{}", c());
        for r in secret_rooms {
            let ring = ring(r);
            let secret = ring
                .iter()
                .filter(|&&(x, y)| at(f, x, y) == Tile::SecretDoor)
                .count();
            let other = ring
                .iter()
                .filter(|&&(x, y)| at(f, x, y) != Tile::Wall)
                .count()
                - secret;
            assert_eq!(secret, 1, "secret room {r:?}\n{}", c());
            assert_eq!(other, 0, "secret room {r:?} has an open side\n{}", c());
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
                if t != Tile::Door && t != Tile::SecretDoor {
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
    // every other ordinary room's centre.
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
        for r in f.rooms.iter().filter(|r| !r.secret) {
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
    assert!(s.chars().all(|c| "#.+S>@\n".contains(c)));
    assert_eq!(
        lines[f.entrance.1 as usize].as_bytes()[f.entrance.0 as usize],
        b'@'
    );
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
