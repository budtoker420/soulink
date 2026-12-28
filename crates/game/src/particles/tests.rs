use super::*;
use crate::grid::AsciiGrid;

const DT: f32 = 1.0 / 60.0;
const EYE: Vec3 = Vec3::new(2.5, 0.82, 2.5);
const SOUTH: Vec2 = Vec2::Y;

/// A room the eye stands in, and another behind a wall.
fn rooms() -> AsciiGrid {
    AsciiGrid::new(&[
        "#########",
        "#.......#",
        "#.......#",
        "#.......#",
        "#.......#",
        "#########",
        "#.......#",
        "#########",
    ])
}

/// Three tiles from the eye, at chest height, in plain sight.
fn before() -> Vec3 {
    Vec3::new(4.5, 0.6, 3.5)
}

fn run(p: &mut Particles, grid: &AsciiGrid, seconds: f32) {
    for _ in 0..(seconds / DT).round() as u32 {
        p.step(grid, EYE, DT);
    }
}

fn thrown(effect: Effect, strength: f32) -> Particles {
    let mut p = Particles::default();
    p.burst(effect, before(), Vec3::X, strength);
    p.step(&rooms(), EYE, DT);
    p
}

#[test]
fn every_effect_is_listed_once_in_the_order_it_is_declared() {
    for (i, effect) in Effect::ALL.into_iter().enumerate() {
        assert_eq!(effect as usize, i, "{effect:?}");
    }
    // The last declared; a new one after it is one more to list.
    assert_eq!(Effect::ALL.len(), Effect::Pound as usize + 1);
}

#[test]
fn every_row_is_small_short_lived_and_sane() {
    for effect in Effect::ALL {
        let def = effect.def();
        let rising = |(lo, hi): (f32, f32)| lo >= 0.0 && lo <= hi;
        assert!((1.0..=30.0).contains(&def.count), "{effect:?}");
        // Only what a pistol blows out goes any faster.
        let blown = matches!(effect, Effect::Powder | Effect::Grain);
        let fastest = if blown { 10.0 } else { 3.0 };
        assert!(rising(def.speed) && def.speed.1 <= fastest, "{effect:?}");
        assert!((0.0..=PI).contains(&def.spread), "{effect:?}");
        assert!((0.0..=0.6).contains(&def.from), "{effect:?}");
        assert!(rising(def.life) && def.life.0 > 0.0, "{effect:?}");
        // Nothing larger than a thumb but a puff of smoke, and nothing too
        // small to see.
        let puff = matches!(def.look, Look::Puff(_));
        let largest = if puff { 0.16 } else { 0.03 };
        assert!(rising(def.size) && def.size.0 >= 0.004, "{effect:?}");
        assert!(def.size.1 <= largest && def.long >= 1.0, "{effect:?}");
        assert!((0.0..=0.05).contains(&def.streak), "{effect:?}");
        assert!((0.0..=0.5).contains(&def.gathers), "{effect:?}");
        assert!((0.0..=4.0).contains(&def.drag), "{effect:?}");
        assert!(def.gravity.abs() <= 6.0, "{effect:?}");
        assert!(def.colours.iter().all(|&c| c <= 0xff_ff_ff), "{effect:?}");
        // Only a little dust hangs about in the air, and powder smoke for a
        // breath or two.
        let longest = match effect {
            Effect::Haze => 8.0,
            Effect::Powder => 2.7,
            _ => 1.5,
        };
        assert!(def.life.1 <= longest, "{effect:?}");
        match def.landing {
            Landing::Lies { seconds, wide } => {
                assert!((1.0..=10.0).contains(&seconds), "{effect:?}");
                assert!((1.0..=2.0).contains(&wide), "{effect:?}");
                // What lies is a thing, and time to fall is allowed it.
                assert_eq!(def.look, Look::Lit, "{effect:?}");
                assert!(def.gravity > 1.0, "{effect:?}");
            }
            Landing::Stains { wide } => {
                assert!((2.0..=8.0).contains(&wide), "{effect:?}");
                assert!(def.gravity > 1.0 && def.look == Look::Lit, "{effect:?}");
                // All the way down from the head of the tallest, thrown up.
                assert!(def.life.0 >= 1.3, "{effect:?}");
            }
            Landing::Gone => {}
        }
        match def.look {
            Look::Lit => {}
            Look::Glow(bright) => assert!(bright > 0.0 && bright <= 2.0, "{effect:?}"),
            // One over another burns out soon enough.
            Look::Puff(bright) => assert!(bright > 0.0 && bright <= 0.25, "{effect:?}"),
        }
    }
}

#[test]
fn blood_is_dull_and_red_and_never_bright() {
    for hex in Effect::Blood.def().colours {
        let c = colour(hex);
        assert!(c.x > 4.0 * c.y && c.x > 4.0 * c.z, "{hex:x}");
        assert!(c.x < 0.25, "{hex:x} is too bright");
    }
}

#[test]
fn there_are_never_more_than_the_most_and_no_memory_is_asked_for() {
    let grid = rooms();
    let mut p = Particles::default();
    let room = |p: &Particles| {
        [
            p.live.capacity(),
            p.asked.capacity(),
            p.stains.list.capacity(),
        ]
    };
    let had = room(&p);
    for i in 0..300 {
        for _ in 0..2 * MOST_ASKED {
            p.burst(Effect::ALL[i % Effect::ALL.len()], before(), Vec3::Y, 9.0);
        }
        assert!(p.asked.len() <= MOST_ASKED);
        p.step(&grid, EYE, DT);
        assert!(p.len() <= MOST);
    }
    assert_eq!(p.len(), MOST);
    assert_eq!(room(&p), had);
    // The newest are thrown even so: the oldest made way for them.
    p.burst(Effect::Raise, before(), Vec3::Y, 1.0);
    let before = p.count(Effect::Raise);
    p.step(&grid, EYE, DT);
    assert!(p.count(Effect::Raise) + 1 >= before);
    assert!(
        p.live
            .iter()
            .any(|f| f.effect == Effect::Raise && f.age == 0.0)
    );
}

#[test]
fn strength_says_how_many_and_no_strength_says_none() {
    let some = |strength| thrown(Effect::Blood, strength).len() as f32;
    let row = Effect::Blood.def().count;
    assert!((some(1.0) - row).abs() <= 1.0);
    assert!((some(2.0) - 2.0 * row).abs() <= 1.0);
    // Never past the strongest, whatever is asked.
    assert!(some(50.0) <= STRONGEST * row + 1.0);
    for none in [0.0, -1.0, f32::NAN] {
        assert_eq!(some(none), 0.0);
    }
    // Nor for a place or a way that is no place and no way.
    let mut p = Particles::default();
    p.burst(Effect::Blood, Vec3::NAN, Vec3::X, 1.0);
    p.burst(Effect::Blood, before(), Vec3::splat(f32::INFINITY), 1.0);
    assert!(p.asked.is_empty());
    // A fraction of a fleck is a chance of one.
    let mut p = Particles::default();
    for _ in 0..40 {
        p.burst(Effect::Trail, before(), Vec3::ZERO, 0.5);
    }
    p.step(&rooms(), EYE, DT);
    assert!((8..=32).contains(&p.len()), "{}", p.len());
}

#[test]
fn they_fly_along_the_burst_as_far_off_it_as_the_row_says() {
    for effect in Effect::ALL {
        let def = effect.def();
        let p = thrown(effect, 3.0);
        assert!(p.len() > 0, "{effect:?}");
        for f in &p.live {
            let speed = f.vel.length();
            assert!(speed <= 1.41 * def.speed.1, "{effect:?}");
            if speed > 1e-4 {
                let off = (f.vel / speed).dot(Vec3::X);
                assert!(off >= def.spread.cos() - 1e-3, "{effect:?}: {off}");
            }
            assert!(f.pos.distance(before()) <= 1.8 * def.from, "{effect:?}");
        }
    }
}

#[test]
fn every_one_is_gone_when_its_time_is_up_and_what_lies_lasts_longer() {
    let grid = rooms();
    for effect in Effect::ALL {
        let def = effect.def();
        let mut p = thrown(effect, 2.0);
        match def.landing {
            Landing::Gone => {
                run(&mut p, &grid, def.life.1 + 0.1);
                assert_eq!(p.len(), 0, "{effect:?}");
            }
            Landing::Lies { seconds, .. } => {
                run(&mut p, &grid, def.life.1 + 0.1);
                let lie = p.len();
                assert!(lie > 0, "{effect:?}: none lie");
                assert!(p.live.iter().all(|f| f.lying && f.vel == Vec3::ZERO));
                // Flat on the floor, each at a height of its own.
                assert!(p.live.iter().all(|f| (0.001..0.01).contains(&f.pos.y)));
                run(&mut p, &grid, 0.5 * seconds);
                assert_eq!(p.len(), lie, "{effect:?}: gone too soon");
                run(&mut p, &grid, seconds);
                assert_eq!(p.len(), 0, "{effect:?}");
            }
            // None of these lie as flecks: see `stains`.
            Landing::Stains { .. } => {
                run(&mut p, &grid, def.life.1 + 0.1);
                assert_eq!(p.len(), 0, "{effect:?}");
                assert!(!p.stains.list.is_empty(), "{effect:?}: none lie");
            }
        }
    }
}

#[test]
fn they_dwindle_and_never_wink_out() {
    let grid = rooms();
    let mut p = thrown(Effect::Splinter, 1.0);
    let mut last = f32::MAX;
    for _ in 0..1200 {
        p.step(&grid, EYE, DT);
        let Some(f) = p.live.iter().max_by(|a, b| a.roll.total_cmp(&b.roll)) else {
            break;
        };
        if f.lying {
            assert!(f.share() <= last + 1e-6);
            last = f.share();
        }
    }
    assert!(last < 0.05, "{last}");
    // Light that gathers starts from nothing.
    assert_eq!(thrown(Effect::Lift, 1.0).live[0].share(), 0.0);
    assert_eq!(thrown(Effect::Spark, 1.0).live[0].share(), 1.0);
}

#[test]
fn walls_and_the_floor_stop_them() {
    let grid = rooms();
    let mut p = Particles::default();
    for way in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z, Vec3::NEG_Y] {
        for effect in Effect::ALL {
            p.burst(effect, Vec3::new(1.3, 0.5, 1.3), way, 1.0);
        }
        for _ in 0..90 {
            p.step(&grid, EYE, DT);
            for f in &p.live {
                let (x, z) = tile(f.pos);
                assert!(!grid.blocks(x, z), "{:?} in a wall", f.effect);
                assert!(f.pos.y > 0.0, "{:?} under the floor", f.effect);
            }
        }
    }
}

#[test]
fn nothing_is_thrown_far_off_or_behind_a_wall() {
    let grid = rooms();
    let mut p = Particles::default();
    p.burst(Effect::Blood, Vec3::new(4.5, 0.6, 6.5), Vec3::X, 3.0);
    p.step(&grid, EYE, DT);
    assert_eq!(p.len(), 0);
    let (wall, floor) = ("#".repeat(32), format!("#{}#", ".".repeat(30)));
    let hall = AsciiGrid::new(&[&wall, &floor, &wall]);
    let eye = Vec3::new(1.5, 0.82, 1.5);
    p.burst(Effect::Blood, eye + Vec3::X * (FAR + 0.5), Vec3::X, 3.0);
    p.step(&hall, eye, DT);
    assert_eq!(p.len(), 0);
    p.burst(Effect::Blood, eye + Vec3::X * (FAR - 0.5), Vec3::X, 3.0);
    p.step(&hall, eye, DT);
    assert!(p.len() > 0);
}

#[test]
fn what_the_player_has_walked_away_from_is_not_drawn() {
    let grid = rooms();
    let mut p = thrown(Effect::Splinter, 2.0);
    run(&mut p, &grid, 1.5);
    let drawn = |p: &Particles, eye: Vec3, forward: Vec2| {
        let mut scene = Scene::new();
        p.draw(&mut scene, &ModelSet::empty(), eye, forward, 1.0, 1.0);
        scene.len()
    };
    let lie = p.len();
    assert_eq!(drawn(&p, EYE, SOUTH), lie);
    // Behind the player's back.
    assert_eq!(drawn(&p, EYE, -Vec2::new(2.0, 1.0).normalize()), 0);
    // From the other side of a wall: still there to come back to.
    let gone = Vec3::new(4.5, 0.82, 6.5);
    for _ in 0..LOOK_AGAIN {
        p.step(&grid, gone, DT);
    }
    assert_eq!((p.len(), drawn(&p, gone, -SOUTH)), (lie, 0));
    for _ in 0..LOOK_AGAIN {
        p.step(&grid, EYE, DT);
    }
    assert_eq!(drawn(&p, EYE, SOUTH), lie);
}

#[test]
fn however_near_they_come_they_hide_next_to_nothing() {
    let grid = rooms();
    let puffs = |e: &Effect| matches!(e.def().look, Look::Puff(_));
    for effect in Effect::ALL.into_iter().filter(|e| !puffs(e)) {
        for far in [0.1, 0.35, 0.6, 2.0] {
            let mut p = Particles::default();
            p.burst(effect, EYE + Vec3::Z * far, Vec3::Z, 3.0);
            p.step(&grid, EYE, DT);
            let mut scene = Scene::new();
            p.draw(&mut scene, &ModelSet::empty(), EYE, SOUTH, 1.0, 1.0);
            for i in scene.instances() {
                assert!(i.transform.is_finite());
                let at = i.transform.transform_point3(Vec3::ZERO);
                let off = at.distance(EYE);
                assert!(off >= NEAR, "{effect:?} against the eye");
                // One that landed under their feet lies there, out of the way.
                if at.y < 0.01 {
                    continue;
                }
                let across = i.transform.x_axis.length().max(i.transform.y_axis.length());
                let most = match effect {
                    Effect::Grain => WIDEST * DRAWN_OUT,
                    _ => WIDEST,
                };
                assert!(across / off <= most + 1e-4, "{effect:?}: {across} at {off}");
                assert!(i.transform.x_axis.length() / off <= WIDEST + 1e-4);
                // Its face to the eye.
                let face = i.transform.transform_vector3(Vec3::NEG_Z).normalize();
                assert!(face.dot((EYE - at).normalize()) > 0.99, "{effect:?}");
            }
        }
    }
}

#[test]
fn light_glows_and_fades_and_things_are_lit() {
    let drawn = |effect, brightness| {
        let mut p = thrown(effect, 2.0);
        run(&mut p, &rooms(), 0.08);
        let mut scene = Scene::new();
        p.draw(&mut scene, &ModelSet::empty(), EYE, SOUTH, 0.5, brightness);
        scene
    };
    for effect in Effect::ALL {
        let glows = effect.def().look != Look::Lit;
        let scene = drawn(effect, 1.0);
        assert!(!scene.is_empty(), "{effect:?}");
        assert!(scene.instances().iter().all(|i| i.fire == glows && !i.held));
        // None throws light on anything.
        assert_eq!(scene.light_count(), 0);
        if glows {
            let dark = drawn(effect, 0.0);
            assert!(dark.instances().iter().all(|i| i.tint == Vec3::ZERO));
        }
    }
    // What lies on the floor lies face up.
    let mut p = thrown(Effect::Splinter, 1.0);
    run(&mut p, &rooms(), 1.2);
    let mut scene = Scene::new();
    p.draw(&mut scene, &ModelSet::empty(), EYE, SOUTH, 1.0, 1.0);
    assert!(!scene.is_empty());
    for i in scene.instances() {
        let face = i.transform.transform_vector3(Vec3::NEG_Z).normalize();
        assert!(face.y > 0.999);
    }
}

#[test]
fn a_puff_swells_and_thins_out_and_the_middle_of_the_view_clears_first() {
    let grid = rooms();
    // The one puff, seen from `eye`: how wide and how bright it is.
    let seen = |p: &Particles, eye: Vec3, forward: Vec2| {
        let mut one = p.clone();
        one.live.truncate(1);
        let mut scene = Scene::new();
        one.draw(&mut scene, &ModelSet::empty(), eye, forward, 1.0, 1.0);
        let i = &scene.instances()[0];
        assert!(i.transform.is_finite() && i.tint.is_finite());
        (i.transform.x_axis.length() * PUFF, i.tint)
    };
    for effect in [Effect::Powder, Effect::Pound] {
        let mut p = thrown(effect, 1.0);
        run(&mut p, &grid, 0.1);
        let life = p.live[0].life;
        let (wide, lit) = seen(&p, EYE, SOUTH);
        run(&mut p, &grid, 0.4 * life);
        let (wider, grey) = seen(&p, EYE, SOUTH);
        run(&mut p, &grid, 0.4 * life);
        let (widest, last) = seen(&p, EYE, SOUTH);
        assert!(wide < wider && wider < widest, "{effect:?}");
        assert!(widest <= SWELL * effect.def().size.1, "{effect:?}");
        assert!(lit.x > 2.0 * grey.x && grey.x > 2.0 * last.x, "{effect:?}");
        // The flash is warm, and what it leaves is next to grey.
        assert!(lit.x > 1.5 * lit.z && grey.x < 2.2 * grey.z, "{effect:?}");
        // Straight ahead a pistol's is thinner than out to the side.
        let puff = p.live[0].pos;
        let eye = Vec3::new(puff.x, EYE.y, puff.z - 1.0);
        let aside = Vec2::new(1.0, 1.0).normalize();
        let clears = seen(&p, eye, SOUTH).1.x < 0.2 * seen(&p, eye, aside).1.x;
        assert_eq!(clears, effect == Effect::Powder);
        run(&mut p, &grid, effect.def().life.1);
        assert_eq!(p.len(), 0, "{effect:?}");
    }
}

#[test]
fn a_tint_colours_what_takes_its_colour_from_elsewhere() {
    let mut p = Particles::default();
    p.burst_in(
        Effect::Glint,
        before(),
        Vec3::Y,
        3.0,
        Vec3::new(0.0, 0.0, 1.0),
    );
    p.step(&rooms(), EYE, DT);
    assert!(p.len() > 0);
    assert!(p.live.iter().all(|f| f.colour.z > 0.0 && f.colour.x == 0.0));
}

#[test]
fn what_is_asked_for_after_a_wait_is_thrown_when_its_time_comes() {
    let grid = rooms();
    let mut p = Particles::default();
    let after = |p: &mut Particles, wait| {
        p.burst_after(wait, Effect::Charm, before(), Vec3::Y, 1.0, Vec3::ONE);
    };
    after(&mut p, 0.2);
    run(&mut p, &grid, 0.15);
    assert_eq!((p.len(), p.asked.len()), (0, 1));
    run(&mut p, &grid, 0.1);
    assert!(p.len() > 0 && p.asked.is_empty());
    // No wait, or none that makes sense, is at once.
    for wait in [0.0, -1.0, f32::NAN] {
        let mut p = Particles::default();
        after(&mut p, wait);
        p.step(&grid, EYE, DT);
        assert!(p.len() > 0 && p.asked.is_empty(), "{wait}");
    }
    // Leaving the floor lets go of what was still to come.
    after(&mut p, 0.2);
    p.clear();
    run(&mut p, &grid, 0.5);
    assert_eq!(p.len(), 0);
}

#[test]
fn between_ticks_they_are_drawn_on_their_way_and_standing_still_they_are_not() {
    let mut p = thrown(Effect::Spark, 1.0);
    p.step(&rooms(), EYE, DT);
    let first = |p: &Particles, alpha| {
        let mut scene = Scene::new();
        p.draw(&mut scene, &ModelSet::empty(), EYE, SOUTH, alpha, 1.0);
        scene.instances()[0].transform.transform_point3(Vec3::ZERO)
    };
    let (a, b, c) = (first(&p, 0.0), first(&p, 0.5), first(&p, 1.0));
    assert!(a != c && b.distance(a.lerp(c, 0.5)) < 1e-4);
    // The dungeon paused: nothing shivers as the frames go by.
    p.hold();
    assert_eq!((first(&p, 0.0), first(&p, 0.5)), (c, c));
}

#[test]
fn the_same_things_asked_for_come_out_the_same() {
    let play = || {
        let grid = rooms();
        let mut p = Particles::default();
        for i in 0..240 {
            if p.due(20.0, DT) {
                p.burst(Effect::ALL[i % Effect::ALL.len()], before(), Vec3::Y, 1.0);
            }
            p.step(&grid, EYE, DT);
        }
        p
    };
    let (a, b) = (play(), play());
    assert!(a.len() > 0);
    assert_eq!(a, b);
}

#[test]
fn the_effects_waiting_for_the_classes_to_come_look_as_they_are_meant_to() {
    let grid = rooms();
    let middle = |p: &Particles| p.live.iter().map(|f| f.pos).sum::<Vec3>() / p.len().max(1) as f32;
    // Poison and the light of a raising go up; a pistol's smoke goes out
    // along the shot, slows, and hangs.
    for effect in [Effect::Poison, Effect::Raise] {
        let mut p = Particles::default();
        p.burst(effect, before(), Vec3::Y, 3.0);
        p.step(&grid, EYE, DT);
        let start = middle(&p);
        run(&mut p, &grid, 0.3);
        assert!(middle(&p).y > start.y + 0.02, "{effect:?}");
    }
    let mut p = thrown(Effect::Powder, 1.0);
    let start = middle(&p);
    run(&mut p, &grid, 0.2);
    let on = middle(&p);
    run(&mut p, &grid, 0.2);
    let further = middle(&p);
    assert!(on.x > start.x + 0.08);
    assert!(further.x - on.x < 0.7 * (on.x - start.x));
}

/// What a full pool costs, against a tick of 16.7 ms: `cargo test --release
/// -p game the_cost_at_the_cap -- --ignored --nocapture`.
#[test]
#[ignore = "a measurement, not a test"]
fn the_cost_at_the_cap() {
    let grid = rooms();
    let mut full = Particles::default();
    while full.len() < MOST {
        full.burst(Effect::Haze, before(), Vec3::Y, 3.0);
        full.step(&grid, EYE, 1e-5);
    }
    for i in 0..stains::MOST {
        let k = i as f32 / 997.0;
        let at = Vec2::new(1.2 + 6.6 * k, 1.2 + 2.6 * (k * 31.0).fract());
        full.pool(&grid, Effect::Blood, at, 0.05);
    }
    let rounds = 4000;
    let mut scene = Scene::new();
    let models = ModelSet::empty();
    let clock = std::time::Instant::now();
    for _ in 0..rounds {
        full.step(&grid, EYE, 1e-5);
    }
    let step = clock.elapsed();
    let clock = std::time::Instant::now();
    for _ in 0..rounds {
        scene.clear();
        full.draw(&mut scene, &models, EYE, SOUTH, 0.5, 1.0);
    }
    let draw = clock.elapsed();
    // The worst a tick can be asked for: everything at once, the pool full.
    let clock = std::time::Instant::now();
    for _ in 0..rounds / 10 {
        for _ in 0..MOST_ASKED {
            full.burst(Effect::Lift, before(), Vec3::Y, 3.0);
        }
        full.step(&grid, EYE, 1e-5);
    }
    let worst = clock.elapsed() * 10;
    let us = |d: std::time::Duration| d.as_secs_f64() * 1e6 / f64::from(rounds);
    println!(
        "{} flecks and {} stains: a tick {:.1} us, a frame {:.1} us ({} drawn), a tick asked for all it takes {:.1} us",
        full.len(),
        full.stains.list.len(),
        us(step),
        us(draw),
        scene.len(),
        us(worst),
    );
}
