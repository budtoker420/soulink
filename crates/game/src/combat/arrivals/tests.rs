use super::super::newcomers::{
    DT, EAST, MIDDLE, NORTH, SOUTH, WEST, a_blow, awake, began, burned, count, drive, hall, until,
    wait,
};
use super::*;
use crate::grid::AsciiGrid;

const EVERY: [EnemyKind; 5] = [
    EnemyKind::Mimic,
    EnemyKind::Mourner,
    EnemyKind::Grub,
    EnemyKind::SlagGolem,
    EnemyKind::CinderDrake,
];

fn done(e: &Event, what: Feat) -> bool {
    matches!(e, Event::EnemyFeatDone { feat, .. } if *feat == what)
}

fn noticed(e: &Event) -> bool {
    matches!(e, Event::EnemyNoticed { .. })
}

/// `kind` in the hall `off` from the middle, where the player stands,
/// waiting unaware.
fn unaware(kind: EnemyKind, off: Vec2) -> Combat {
    let mut c = awake(kind, MIDDLE + off);
    c.enemies[0].mind = Mind::Idle;
    c
}

#[test]
fn every_row_s_numbers_hold_together() {
    let pace = player::WALK_SPEED;
    for kind in EVERY {
        let stats = kind.base();
        let touching = stats.radius + player::RADIUS;
        if let Some(a) = kind.ambush() {
            // Whoever could touch it is seen; and its first blow is not
            // the death of anyone fresh.
            assert!(stats.notice > touching && stats.notice < interact::REACH);
            assert!(a.damage > 1.0 && stats.damage * a.damage < 0.5 * PLAYER_MAX_HEALTH);
        }
        if let Some(k) = kind.keen() {
            assert!(k.windup >= 1.0 && k.wait > k.lasts && k.haste > 1.0);
            assert!((0.0..=0.5).contains(&k.mend));
            assert!(KEENS_FROM.0 < KEENS_FROM.1 && KEENS_FROM.1 <= k.radius);
        }
        if let Some(b) = kind.burrow() {
            // Faster than a walk, or it never gets there; and time to walk
            // off what it is about to break before it does.
            assert!(b.speed > pace, "{kind:?}");
            let off = b.radius + player::RADIUS;
            assert!(b.warning * pace > off, "{} {off}", b.warning * pace);
            assert!(b.nearest > touching + stats.reach && b.speed * b.longest >= b.furthest);
        }
        if let Some(b) = kind.breath() {
            // At the fire's middle, walking round outruns its turning, and
            // it breathes only at what it all but reaches.
            assert!(b.turn * touching < pace);
            assert!(b.furthest <= b.reach + player::RADIUS + 0.5, "{kind:?}");
            // Stood in from start to end it is grave, and short of death
            // for one who has kept up with the depth it is met at.
            let beats = b.lasts / BREATH_BEAT;
            assert!((1.0..3.0).contains(&(beats * b.burn)), "{}", beats * b.burn);
        }
        if let Some(e) = kind.slam().and_then(|s| s.embers) {
            assert!(e.radius < kind.slam().unwrap().radius);
        }
    }
}

// ----- the mimic -------------------------------------------------------------

#[test]
fn a_mimic_lies_still_through_noise_and_alarm_until_someone_is_within_its_reach() {
    let g = hall();
    let notice = EnemyKind::Mimic.base().notice;
    let mut c = unaware(EnemyKind::Mimic, WEST * 3.0);
    let mut skeleton = Enemy::new(EnemyKind::Skeleton, false, 1, MIDDLE + WEST * 4.5);
    skeleton.face(WEST);
    c.enemies.push(skeleton);
    c.fighter.max_health = 1e6;
    c.fighter.health = 1e6;
    let mut player = MIDDLE;
    // A fight wakes everything in the room but this.
    wait(&mut c, &g, &mut player, WEST, 0.5);
    assert_ne!(c.enemies[1].mind, Mind::Idle);
    assert!(c.enemies[0].disguised());
    // Nor does it budge for whoever is against it.
    c.enemies[1].pos = c.enemies[0].pos + EAST * 0.3;
    let at = c.enemies[0].pos;
    wait(&mut c, &g, &mut player, WEST, 0.5);
    assert_eq!(c.enemies[0].pos, at);
    c.enemies.truncate(1);
    // Heard but not come near enough: nothing. A step nearer, and it is up.
    player = at + EAST * (notice + 0.05);
    assert_eq!(count(&wait(&mut c, &g, &mut player, WEST, 1.0), noticed), 0);
    player = at + EAST * (notice - 0.05);
    assert_eq!(count(&wait(&mut c, &g, &mut player, WEST, DT), noticed), 1);
    assert!(!c.enemies[0].disguised());
}

#[test]
fn the_blow_it_lay_in_wait_for_is_its_worst_and_there_is_one_of_it() {
    let g = hall();
    let ambush = EnemyKind::Mimic.ambush().unwrap();
    let damage = EnemyKind::Mimic.base().damage;
    let mut c = unaware(EnemyKind::Mimic, WEST);
    c.fighter.max_health = 1e6;
    c.fighter.health = 1e6;
    c.fighter.health_regen = 0.0;
    let mut player = MIDDLE;
    let mut took = || {
        let was = c.fighter.health;
        until(&mut c, &g, &mut player, WEST, 5.0, |e| {
            matches!(e, Event::EnemyBlow { reached: true, .. })
        });
        was - c.fighter.health
    };
    let first = took();
    let then = took();
    assert!((first - damage * ambush.damage).abs() < 0.1, "{first}");
    assert!((then - damage).abs() < 0.1, "{then}");
    // One found out by a blow has no such blow left.
    let mut c = unaware(EnemyKind::Mimic, WEST);
    c.enemies[0].pos = MIDDLE + WEST * 2.0;
    strike(
        &g,
        &mut c.enemies[0],
        a_blow(1.0, WEST, 0.0),
        &mut Vec::new(),
    );
    assert!(!c.enemies[0].disguised() && !c.enemies[0].sprung);
}

#[test]
fn reaching_into_a_mimic_springs_it_and_nothing_else_springs() {
    let mut c = unaware(EnemyKind::Mimic, WEST * 1.4);
    c.enemies
        .push(Enemy::new(EnemyKind::Rat, false, 1, MIDDLE + NORTH * 3.0));
    let mut events = Vec::new();
    c.spring(1, MIDDLE, &mut events);
    c.spring(9, MIDDLE, &mut events);
    assert!(events.is_empty());
    c.spring(0, MIDDLE, &mut events);
    assert_eq!(count(&events, noticed), 1);
    assert!(c.enemies[0].windup_progress().is_some() && c.enemies[0].sprung);
    assert!(c.enemies[0].facing().dot(EAST) > 0.99);
    // Awake, there is nothing to reach into.
    let told = events.len();
    c.spring(0, MIDDLE, &mut events);
    assert_eq!(events.len(), told);
}

#[test]
fn no_skill_finds_a_mimic_out() {
    let g = hall();
    let mut c = unaware(EnemyKind::Mimic, WEST * 3.0);
    assert_eq!(c.aimed_at(&g, MIDDLE, WEST, 9.0), None);
    c.enemies[0].mind = Mind::Chasing;
    assert_eq!(c.aimed_at(&g, MIDDLE, WEST, 9.0), Some(0));
}

#[test]
fn a_mimic_stands_where_a_chest_would() {
    let mut stood = 0;
    for seed in 0..12 {
        for depth in [2, 4] {
            let floor = crate::run::Run::at_depth(seed, depth).generate_floor();
            let mut taken = Vec::new();
            for spawn in floor.spawns_of(SpawnKind::Enemy) {
                let at = lurk(&floor, (spawn.x, spawn.y), &taken);
                let room = floor.room_at(spawn.x, spawn.y);
                assert!(room.is_none_or(|r| r.contains(at.0, at.1)));
                assert!(!taken.contains(&at));
                assert!(floor.traps.iter().all(|t| t.plate != at));
                if at != (spawn.x, spawn.y) {
                    assert!(floor.spawns.iter().all(|s| (s.x, s.y) != at));
                }
                let (x, y) = (at.0 as i32, at.1 as i32);
                let backed = [(0, -1), (1, 0), (0, 1), (-1, 0)]
                    .iter()
                    .any(|(dx, dy)| floor.tile(x + dx, y + dy) == dungeon::Tile::Wall);
                assert!(backed, "seed {seed} depth {depth} {at:?}");
                taken.push(at);
                stood += 1;
            }
        }
    }
    assert!(stood > 100, "{stood}");
}

// ----- the mourner -----------------------------------------------------------

/// A mourner west of the player, and a hurt skeleton beside her that never
/// gets to them.
fn mourning(off: f32) -> Combat {
    let mut c = awake(EnemyKind::Mourner, MIDDLE + WEST * off);
    let mut e = Enemy::new(
        EnemyKind::Skeleton,
        false,
        1,
        MIDDLE + WEST * off + NORTH * 2.0,
    );
    e.mind = Mind::Staggered {
        t: 0.0,
        length: 1e6,
    };
    e.health = 1.0;
    c.enemies.push(e);
    c
}

#[test]
fn a_mourner_s_keening_mends_and_quickens_the_pack_and_not_herself() {
    let g = hall();
    let keen = EnemyKind::Mourner.keen().unwrap();
    let mut c = mourning(4.0);
    c.enemies[0].health = 10.0;
    // One that has not noticed anyone, and one of the great, get nothing.
    for (kind, mind) in [
        (EnemyKind::Rat, Mind::Idle),
        (
            EnemyKind::Brute,
            Mind::Staggered {
                t: 0.0,
                length: 1e6,
            },
        ),
    ] {
        let mut e = Enemy::new(kind, false, 1, MIDDLE + WEST * 6.0 + SOUTH * 2.0);
        e.stats.notice = 0.0;
        e.health = 1.0;
        e.mind = mind;
        c.enemies.push(e);
    }
    let mut player = MIDDLE;
    let events = until(&mut c, &g, &mut player, EAST, keen.windup + 0.1, |e| {
        done(e, Feat::Keen)
    });
    assert_eq!(count(&events, |e| began(e, Feat::Keen)), 1);
    let heard = &c.enemies[1];
    let back = keen.mend * heard.stats.max_health;
    assert!((heard.health - 1.0 - back).abs() < 0.01);
    assert_eq!(heard.quickened, keen.lasts);
    for i in [0, 2, 3] {
        assert_eq!(c.enemies[i].quickened, 0.0, "{:?}", c.enemies[i].kind);
    }
    assert_eq!((c.enemies[0].health, c.enemies[2].health), (10.0, 1.0));
    // It wears off, and she does not start again until it is time to.
    let events = wait(&mut c, &g, &mut player, EAST, keen.lasts + 0.1);
    assert_eq!(c.enemies[1].quickened, 0.0);
    assert_eq!(count(&events, |e| began(e, Feat::Keen)), 0);
}

#[test]
fn staggering_a_mourner_stops_her_keening() {
    let g = hall();
    let mut c = mourning(4.0);
    let mut player = MIDDLE;
    wait(&mut c, &g, &mut player, EAST, 0.5);
    assert!(matches!(
        c.enemies[0].feat_progress(),
        Some((Feat::Keen, _))
    ));
    let mut events = Vec::new();
    strike(
        &g,
        &mut c.enemies[0],
        a_blow(1.0, WEST, 1000.0),
        &mut events,
    );
    assert!(c.enemies[0].is_staggered());
    let events = wait(&mut c, &g, &mut player, EAST, 0.3);
    assert_eq!(count(&events, |e| done(e, Feat::Keen)), 0);
    assert_eq!(c.enemies[1].quickened, 0.0);
}

#[test]
fn the_quickened_come_on_and_strike_that_much_faster() {
    let g = hall();
    let haste = EnemyKind::Mourner.keen().unwrap().haste;
    let gone = |quickened: f32| {
        let mut c = awake(EnemyKind::Skeleton, MIDDLE + WEST * 6.0);
        c.enemies[0].quickened = quickened;
        let mut player = MIDDLE;
        let from = c.enemies[0].pos;
        wait(&mut c, &g, &mut player, EAST, 1.0);
        c.enemies[0].pos.distance(from)
    };
    let (plain, quick) = (gone(0.0), gone(10.0));
    assert!((quick / plain - haste).abs() < 0.03, "{plain} {quick}");
}

#[test]
fn a_mourner_hangs_back_with_company_and_comes_on_alone() {
    let g = hall();
    let mut player = MIDDLE;
    // With one to fight for her she backs off from a player who closes.
    let mut c = mourning(2.0);
    c.enemies[0].keen_wait = 100.0;
    wait(&mut c, &g, &mut player, EAST, 2.0);
    let dist = c.enemies[0].pos.distance(player);
    assert!((dist - KEENS_FROM.0).abs() < 0.1, "{dist}");
    // Alone she has nobody to keen for, and comes with her nails.
    let mut c = mourning(4.0);
    c.enemies.truncate(1);
    let events = until(&mut c, &g, &mut player, EAST, 4.0, |e| {
        matches!(e, Event::EnemyWindup { .. })
    });
    assert_eq!(count(&events, |e| began(e, Feat::Keen)), 0);
    // Two of them alone have nobody either.
    let mut c = mourning(4.0);
    c.enemies[1] = Enemy {
        mind: Mind::Chasing,
        ..Enemy::new(EnemyKind::Mourner, false, 1, MIDDLE + WEST * 5.0)
    };
    let events = wait(&mut c, &g, &mut player, EAST, 1.0);
    assert_eq!(count(&events, |e| began(e, Feat::Keen)), 0);
}

// ----- the grub --------------------------------------------------------------

/// A grub gone under the floor `off` from the middle of the hall, where the
/// player stands.
fn under(g: &AsciiGrid, off: Vec2) -> Combat {
    let mut c = awake(EnemyKind::Grub, MIDDLE + off);
    let mut player = MIDDLE;
    until(&mut c, g, &mut player, EAST, 2.0, |e| done(e, Feat::Dive));
    c.fighter.health_regen = 0.0;
    c
}

#[test]
fn a_grub_goes_under_out_of_the_fight_and_comes_up_at_the_player_s_feet() {
    let g = hall();
    let burrow = EnemyKind::Grub.burrow().unwrap();
    let mut c = under(&g, WEST * 5.0);
    assert!(c.enemies.is_empty() && c.under.len() == 1);
    // Out of reach, but not out of mind.
    assert!(!c.unnoticed() && c.alive() == 1);
    let mut player = MIDDLE;
    let whole = c.fighter.health;
    let events = until(&mut c, &g, &mut player, EAST, burrow.longest, |e| {
        began(e, Feat::Erupt)
    });
    // Close enough to hit them, and not so close that they are inside it.
    let touching = c.under[0].stats.radius + player::RADIUS;
    let off = c.under[0].pos.distance(player);
    assert!(
        off >= touching && off - player::RADIUS < burrow.radius,
        "{off}"
    );
    assert_eq!(count(&events, |e| done(e, Feat::Erupt)), 0);
    // The floor works for as long as it says, over the one spot, and then
    // it is up, and spent.
    let at = c.under[0].pos;
    wait(&mut c, &g, &mut player, EAST, burrow.warning - 2.0 * DT);
    assert_eq!((c.under[0].pos, c.fighter.health), (at, whole));
    assert!(c.under[0].erupting().unwrap() > 0.9);
    until(&mut c, &g, &mut player, EAST, 4.0 * DT, |e| {
        done(e, Feat::Erupt)
    });
    assert!(c.under.is_empty() && c.enemies.len() == 1);
    let took = whole - c.fighter.health;
    let damage = EnemyKind::Grub.base().damage * burrow.damage;
    assert!((took - damage).abs() < 0.01, "{took}");
    let events = wait(&mut c, &g, &mut player, EAST, burrow.recover - 0.1);
    assert!(matches!(c.enemies[0].since_feat(), Some((Feat::Erupt, _))));
    assert!(
        events
            .iter()
            .all(|e| !matches!(e, Event::EnemyWindup { .. }))
    );
}

#[test]
fn walking_off_the_working_floor_costs_nothing() {
    let g = hall();
    let burrow = EnemyKind::Grub.burrow().unwrap();
    let mut c = under(&g, WEST * 5.0);
    let mut player = MIDDLE;
    until(&mut c, &g, &mut player, EAST, burrow.longest, |e| {
        began(e, Feat::Erupt)
    });
    let whole = c.fighter.health;
    for _ in 0..(1.2 * burrow.warning / DT) as u32 {
        player += EAST * player::WALK_SPEED * DT;
        wait(&mut c, &g, &mut player, EAST, DT);
    }
    assert_eq!(c.fighter.health, whole);
    assert_eq!(c.enemies.len(), 1);
}

#[test]
fn a_grub_that_cannot_get_there_comes_up_where_it_has_got_to() {
    let g = AsciiGrid::new(&[
        "################",
        "#......#.......#",
        "#......#.......#",
        "#......#.......#",
        "################",
    ]);
    let burrow = EnemyKind::Grub.burrow().unwrap();
    let mut grub = Enemy::new(EnemyKind::Grub, false, 1, Vec2::new(3.5, 2.5));
    grub.mind = Mind::Tunnelling { t: 0.0 };
    let mut c = Combat::new();
    c.under.push(grub);
    let mut player = Vec2::new(12.5, 2.5);
    let whole = c.fighter.health;
    let limit = burrow.longest + burrow.warning + 0.1;
    until(&mut c, &g, &mut player, EAST, limit, |e| {
        done(e, Feat::Erupt)
    });
    assert!(c.enemies[0].pos.x < 7.0);
    assert_eq!(c.fighter.health, whole);
}

#[test]
fn a_blow_that_staggers_it_keeps_a_grub_above_the_floor() {
    let g = hall();
    let mut c = awake(EnemyKind::Grub, MIDDLE + WEST * 5.0);
    let mut player = MIDDLE;
    wait(&mut c, &g, &mut player, EAST, 0.2);
    assert!(matches!(
        c.enemies[0].feat_progress(),
        Some((Feat::Dive, _))
    ));
    let e = &mut c.enemies[0];
    strike(&g, e, a_blow(1.0, WEST, 1000.0), &mut Vec::new());
    wait(&mut c, &g, &mut player, EAST, 0.4);
    assert!(c.under.is_empty() && c.enemies[0].is_staggered());
}

#[test]
fn a_fight_stood_down_leaves_nothing_under_the_floor() {
    let g = hall();
    let mut c = under(&g, WEST * 5.0);
    c.stand_down();
    assert!(c.under.is_empty());
    assert_eq!(c.enemies[0].mind, Mind::Idle);
}

// ----- the slag golem --------------------------------------------------------

#[test]
fn a_golem_s_slam_leaves_the_floor_round_it_burning() {
    let g = hall();
    let slam = EnemyKind::SlagGolem.slam().unwrap();
    let embers = slam.embers.unwrap();
    let mut c = awake(EnemyKind::SlagGolem, MIDDLE + WEST);
    let mut player = MIDDLE;
    c.fighter.max_health = 1e6;
    c.fighter.health = 1e6;
    until(&mut c, &g, &mut player, WEST, 3.0, |e| done(e, Feat::Slam));
    assert_eq!(c.blazes.len(), 1);
    let blaze = c.blazes[0];
    assert_eq!((blaze.radius, blaze.lasts), (embers.radius, embers.lasts));
    assert_eq!(blaze.pos, c.enemies[0].pos);
    let whole = c.enemies[0].health;
    // It stands in it unharmed; the player does not.
    let events = wait(&mut c, &g, &mut player, WEST, 1.0);
    assert!(burned(&events) > 0);
    assert_eq!(c.enemies[0].health, whole);
}

#[test]
fn a_golem_comes_on_between_throws_and_does_not_back_off() {
    let g = hall();
    let mut c = awake(EnemyKind::SlagGolem, MIDDLE + WEST * 5.0);
    c.enemies[0].lob_wait = 100.0;
    let mut player = MIDDLE;
    wait(&mut c, &g, &mut player, EAST, 2.0);
    assert!(c.enemies[0].pos.distance(player) < 3.5);
}

// ----- the cinder drake ------------------------------------------------------

/// A drake west of the player, about to breathe and with nothing else ready.
fn drake(off: f32) -> Combat {
    let mut c = awake(EnemyKind::CinderDrake, MIDDLE + WEST * off);
    c.enemies[0].charge_wait = 1e6;
    c.fighter.max_health = 1e6;
    c.fighter.health = 1e6;
    c.fighter.health_regen = 0.0;
    c
}

#[test]
fn a_drake_s_breath_burns_whoever_stands_in_it_beat_by_beat_and_is_warned_of() {
    let g = hall();
    let breath = EnemyKind::CinderDrake.breath().unwrap();
    let mut c = drake(3.0);
    let mut player = MIDDLE;
    let events = until(&mut c, &g, &mut player, EAST, 2.0, |e| {
        done(e, Feat::Breath)
    });
    assert_eq!(count(&events, |e| began(e, Feat::Breath)), 1);
    assert_eq!(burned(&events), 0);
    let events = wait(&mut c, &g, &mut player, EAST, breath.lasts + 0.05);
    let beats = (breath.lasts / BREATH_BEAT).round() as usize;
    assert!(burned(&events).abs_diff(beats) <= 1, "{}", burned(&events));
    let took = 1e6 - c.fighter.health;
    let each = EnemyKind::CinderDrake.base().damage * breath.burn;
    let of = burned(&events) as f32 * each;
    assert!((took - of).abs() < 1.0, "{took} {of}");
    // Spent, and not breathing again yet.
    assert!(matches!(c.enemies[0].since_feat(), Some((Feat::Breath, _))));
    assert!(c.enemies[0].breath_wait > breath.wait - 0.5);
}

#[test]
fn a_breath_is_outrun_round_it_out_of_reach_and_behind_a_wall() {
    let g = hall();
    let breath = EnemyKind::CinderDrake.breath().unwrap();
    // Walked round close in, it catches them at the start if at all.
    let mut c = drake(1.1);
    c.enemies[0].face(EAST);
    c.enemies[0].mind = Mind::Breathing { t: 0.0 };
    let mut player = MIDDLE;
    let mut events = Vec::new();
    for _ in 0..(breath.lasts / DT) as u32 {
        let off = player - c.enemies[0].pos;
        player += off.perp().normalize() * player::WALK_SPEED * DT;
        events.extend(wait(&mut c, &g, &mut player, EAST, DT));
    }
    let beats = (breath.lasts / BREATH_BEAT) as usize;
    assert!(
        burned(&events) < beats / 2,
        "{} of {beats}",
        burned(&events)
    );
    // Out of its reach nothing burns.
    let gout = Gout::of(&c.enemies[0], breath);
    let (from, way) = (gout.pos, gout.facing);
    assert!(gout.catches(&g, from + way * (breath.reach - 0.1), 0.0));
    assert!(!gout.catches(&g, from + way * (breath.reach + 0.1), 0.0));
    assert!(!gout.catches(&g, from - way, 0.2));
    let edge = |a: f32| from + Vec2::from_angle(a).rotate(way) * 1.5;
    assert!(gout.catches(&g, edge(breath.half_arc - 0.02), 0.0));
    assert!(!gout.catches(&g, edge(breath.half_arc + 0.02), 0.0));
    let walled = AsciiGrid::new(&["#######", "#..#..#", "#######"]);
    let gout = Gout {
        pos: Vec2::new(1.5, 1.5),
        facing: EAST,
        ..gout
    };
    assert!(!gout.catches(&walled, Vec2::new(4.5, 1.5), 0.25));
}

#[test]
fn a_breath_burns_the_pack_but_no_imp_and_a_stagger_ends_it() {
    let g = hall();
    let mut c = drake(4.0);
    c.enemies[0].face(EAST);
    c.enemies[0].mind = Mind::Breathing { t: 0.0 };
    for (kind, off) in [(EnemyKind::Skeleton, 0.4), (EnemyKind::Imp, -0.4)] {
        let mut e = Enemy::new(kind, false, 1, MIDDLE + WEST * 2.0 + SOUTH * off);
        e.mind = Mind::Staggered {
            t: 0.0,
            length: 1e6,
        };
        c.enemies.push(e);
    }
    let whole: Vec<f32> = c.enemies.iter().map(|e| e.health).collect();
    let mut player = MIDDLE;
    wait(&mut c, &g, &mut player, EAST, 0.5);
    assert!(c.enemies[1].health < whole[1]);
    assert_eq!(c.enemies[2].health, whole[2]);
    assert_eq!(c.enemies[0].health, whole[0]);
    let e = &mut c.enemies[0];
    e.stagger(1.0, &mut Vec::new());
    let events = wait(&mut c, &g, &mut player, EAST, 0.6);
    assert_eq!(burned(&events), 0);
}

#[test]
fn a_dodge_passes_through_the_fire_and_a_guard_does_not_keep_it_off() {
    let g = hall();
    let guard = Controls {
        guard: true,
        ..Controls::default()
    };
    let mut c = drake(3.0);
    c.enemies[0].face(EAST);
    c.enemies[0].mind = Mind::Breathing { t: 0.0 };
    let mut player = MIDDLE;
    let events = drive(&mut c, &g, &mut player, WEST, guard, 0.5);
    assert!(burned(&events) > 0);
    let mut fighter = Fighter::default();
    let mut events = Vec::new();
    let whole = fighter.health;
    fighter.stance = Stance::Dodging { t: 0.0, dir: EAST };
    fighter.burn(10.0, Slayer::BurningGround, &mut events);
    assert_eq!((fighter.health, events.len()), (whole, 0));
}
