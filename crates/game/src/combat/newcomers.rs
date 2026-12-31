use super::*;
use crate::grid::AsciiGrid;

pub(super) const DT: f32 = 1.0 / 60.0;
pub(super) const NORTH: Vec2 = Vec2::NEG_Y;
pub(super) const SOUTH: Vec2 = Vec2::Y;
pub(super) const EAST: Vec2 = Vec2::X;
pub(super) const WEST: Vec2 = Vec2::NEG_X;

/// An open hall, fourteen tiles by ten inside its walls.
pub(super) fn hall() -> AsciiGrid {
    let wall = "################";
    let open = "#..............#";
    let mut rows = vec![wall];
    rows.extend([open; 10]);
    rows.push(wall);
    AsciiGrid::new(&rows)
}

/// A fight with one enemy of `kind` at `pos`, awake and after the player,
/// with nothing held back.
pub(super) fn awake(kind: EnemyKind, pos: Vec2) -> Combat {
    let mut c = Combat::new();
    let mut e = Enemy::new(kind, false, 1, pos);
    e.mind = Mind::Chasing;
    c.enemies.push(e);
    c
}

/// Runs `seconds` with `controls` held, the player facing `forward`.
pub(super) fn drive(
    c: &mut Combat,
    grid: &AsciiGrid,
    player: &mut Vec2,
    forward: Vec2,
    controls: Controls,
    seconds: f32,
) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..(seconds / DT).round() as u32 {
        c.tick(grid, player, forward, controls, DT, &mut events);
    }
    events
}

/// Runs `seconds` with nothing pressed.
pub(super) fn wait(
    c: &mut Combat,
    grid: &AsciiGrid,
    player: &mut Vec2,
    forward: Vec2,
    seconds: f32,
) -> Vec<Event> {
    drive(c, grid, player, forward, Controls::default(), seconds)
}

/// Runs until `done` says so of the events of one tick, for `limit` seconds
/// at most, and returns every event up to and with that tick's.
pub(super) fn until(
    c: &mut Combat,
    grid: &AsciiGrid,
    player: &mut Vec2,
    forward: Vec2,
    limit: f32,
    done: impl Fn(&Event) -> bool,
) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..(limit / DT).round() as u32 {
        let told = events.len();
        c.tick(grid, player, forward, Controls::default(), DT, &mut events);
        if events[told..].iter().any(&done) {
            return events;
        }
    }
    panic!("it never came: {events:?}");
}

pub(super) fn count(events: &[Event], f: impl Fn(&Event) -> bool) -> usize {
    events.iter().filter(|e| f(e)).count()
}

pub(super) fn a_blow(damage: f32, dir: Vec2, impact: f32) -> Blow {
    Blow {
        damage,
        dir,
        knockback: 0.0,
        impact,
    }
}

// ----- the wight's guard -----------------------------------------------------

/// A wight at the middle of the hall, awake and facing south.
fn wight() -> Combat {
    let mut c = awake(EnemyKind::Wight, Vec2::new(7.5, 5.5));
    c.enemies[0].face(SOUTH);
    c
}

fn guarded(events: &[Event]) -> usize {
    count(events, |e| matches!(e, Event::EnemyGuarded { .. }))
}

#[test]
fn a_shield_turns_what_comes_at_its_front_and_nothing_else() {
    let g = hall();
    let guard = EnemyKind::Wight.guard().unwrap();
    let full = EnemyKind::Wight.base().max_health;
    // From the front, a blow drives it north; so does one a little to
    // either side, inside the shield's arc.
    for turn in [0.0, 0.9 * guard.half_arc, -0.9 * guard.half_arc] {
        let mut c = wight();
        assert!(c.enemies[0].guarding());
        let dir = Vec2::from_angle(turn).rotate(NORTH);
        let mut events = Vec::new();
        let dealt = strike(&g, &mut c.enemies[0], a_blow(20.0, dir, 0.0), &mut events);
        assert!(
            (dealt - 20.0 * guard.through).abs() < 1e-4,
            "{turn}: {dealt}"
        );
        assert!((c.enemies[0].health - (full - dealt)).abs() < 1e-4);
        assert_eq!(guarded(&events), 1, "{turn}");
        assert_eq!(c.enemies[0].blocked, BLOCKED_TIME);
        // Told in place of a blow on the body, and no blood is drawn.
        assert!(matches!(events[..], [Event::EnemyGuarded { .. }]));
        assert_eq!(c.enemies[0].wound, None);
    }
    // From behind, from square on its flank and from just outside the arc
    // it lands in full.
    for turn in [std::f32::consts::PI, 1.6, -1.6, 1.1 * guard.half_arc] {
        let mut c = wight();
        let dir = Vec2::from_angle(turn).rotate(NORTH);
        let mut events = Vec::new();
        let dealt = strike(&g, &mut c.enemies[0], a_blow(20.0, dir, 0.0), &mut events);
        assert_eq!(dealt, 20.0, "{turn}");
        assert_eq!(guarded(&events), 0, "{turn}");
        assert_eq!(c.enemies[0].blocked, 0.0);
    }
    // Only a kind with a shield has one.
    for kind in EnemyKind::ALL {
        if kind.guard().is_some() {
            continue;
        }
        let mut c = awake(kind, Vec2::new(7.5, 5.5));
        c.enemies[0].face(SOUTH);
        assert!(!c.enemies[0].guarding(), "{kind:?}");
        let mut events = Vec::new();
        let dealt = strike(&g, &mut c.enemies[0], a_blow(5.0, NORTH, 0.0), &mut events);
        assert_eq!((dealt, guarded(&events)), (5.0, 0), "{kind:?}");
    }
}

#[test]
fn the_shield_is_down_while_it_is_unaware_striking_spent_or_reeling() {
    let g = hall();
    let windup = EnemyKind::Wight.base().windup;
    let up = [
        Mind::Chasing,
        Mind::WindingUp { t: 0.0 },
        Mind::WindingUp {
            t: 0.9 * TRACKING * windup,
        },
    ];
    let down = [
        Mind::Idle,
        Mind::WindingUp {
            t: 1.05 * TRACKING * windup,
        },
        Mind::Recovering { t: 0.0 },
        Mind::Staggered {
            t: 0.0,
            length: 1.0,
        },
    ];
    for (mind, is_up) in up
        .map(|m| (m, true))
        .into_iter()
        .chain(down.map(|m| (m, false)))
    {
        let mut c = wight();
        c.enemies[0].mind = mind;
        assert_eq!(c.enemies[0].guarding(), is_up, "{mind:?}");
        let mut events = Vec::new();
        let dealt = strike(&g, &mut c.enemies[0], a_blow(10.0, NORTH, 0.0), &mut events);
        assert_eq!(guarded(&events) == 1, is_up, "{mind:?}");
        assert_eq!(dealt < 10.0, is_up, "{mind:?}: {dealt}");
    }
    // One still climbing out of the floor has not got it up yet.
    let mut c = wight();
    c.enemies[0].rising = 0.3;
    assert!(!c.enemies[0].guarding());
}

#[test]
fn blows_on_the_shield_wear_its_footing_until_the_guard_breaks() {
    let g = hall();
    let guard = EnemyKind::Wight.guard().unwrap();
    let poise = EnemyKind::Wight.base().poise;
    let mut c = wight();
    // Just short of its poise in two blows: both turned, and it stands.
    let mut events = Vec::new();
    for _ in 0..2 {
        strike(
            &g,
            &mut c.enemies[0],
            a_blow(10.0, NORTH, 0.49 * poise / guard.impact),
            &mut events,
        );
    }
    assert_eq!(guarded(&events), 2);
    assert!(c.enemies[0].guarding() && c.enemies[0].poise > 0.0);
    assert_eq!(
        count(&events, |e| matches!(e, Event::EnemyGuardBroken { .. })),
        0
    );
    // The third breaks it: turned still, since the shield was up to meet
    // it, and then it reels for as long as a broken guard does.
    let mut events = Vec::new();
    strike(
        &g,
        &mut c.enemies[0],
        a_blow(10.0, NORTH, 0.1 * poise),
        &mut events,
    );
    assert_eq!(guarded(&events), 1);
    assert!(
        matches!(
            events[..],
            [
                Event::EnemyStaggered { .. },
                Event::EnemyGuardBroken { .. },
                Event::EnemyGuarded { .. }
            ]
        ),
        "{events:?}"
    );
    // What gets through a shield can still be the death of it, and then
    // it is struck and slain as by any blow.
    let mut dying = wight();
    dying.enemies[0].health = 1.0;
    let mut events = Vec::new();
    strike(
        &g,
        &mut dying.enemies[0],
        a_blow(20.0, NORTH, 0.0),
        &mut events,
    );
    assert!(
        matches!(events[..], [Event::Struck { .. }, Event::EnemyDied { .. }]),
        "{events:?}"
    );
    assert!(dying.enemies[0].wound.is_some());
    assert_eq!(
        c.enemies[0].mind,
        Mind::Staggered {
            t: 0.0,
            length: guard.broken
        }
    );
    assert!(guard.broken > c.enemies[0].stagger_time());
    // Open, it takes what a reeling enemy takes.
    let before = c.enemies[0].health;
    let mut events = Vec::new();
    let dealt = strike(&g, &mut c.enemies[0], a_blow(10.0, NORTH, 5.0), &mut events);
    assert_eq!(dealt, 10.0 * STAGGERED_DAMAGE);
    assert_eq!(c.enemies[0].health, before - dealt);
    assert_eq!(guarded(&events), 0);
    // And when it has found its feet the shield is up again.
    let mut player = Vec2::new(7.5, 9.5);
    wait(&mut c, &g, &mut player, NORTH, guard.broken + 0.05);
    assert!(c.enemies[0].guarding());
    assert_eq!(c.enemies[0].poise, poise);
    // A blow from behind that breaks its footing is an ordinary stagger.
    let mut c = wight();
    let mut events = Vec::new();
    strike(
        &g,
        &mut c.enemies[0],
        a_blow(1.0, SOUTH, 2.0 * poise),
        &mut events,
    );
    assert_eq!(
        count(&events, |e| matches!(e, Event::EnemyGuardBroken { .. })),
        0
    );
    assert_eq!(
        c.enemies[0].mind,
        Mind::Staggered {
            t: 0.0,
            length: STAGGER
        }
    );
}

#[test]
fn an_arrow_from_the_front_is_turned_and_one_from_behind_is_not() {
    let g = hall();
    let guard = EnemyKind::Wight.guard().unwrap();
    for (from, turned) in [(SOUTH, true), (NORTH, false)] {
        let mut c = wight();
        // Held where it is, shield up.
        c.enemies[0].stats.speed = 0.0;
        c.enemies[0].stats.run = 0.0;
        let at = c.enemies[0].pos;
        let start = at + from * 2.0;
        c.shots.push(Shot {
            kind: ShotKind::Arrow,
            side: Side::Player,
            passed: false,
            pos: start,
            prev_pos: start,
            dir: -from,
            speed: 20.0,
            damage: 10.0,
            knockback: 0.0,
            impact: 0.0,
            splash: 0.0,
            left: 6.0,
            pierce: 0,
            practised: false,
            skill: None,
            unbidden: false,
            homeward: false,
            by: None,
        });
        // The player stands off to the south-east, in its sight, so it
        // faces about south.
        let mut player = at + Vec2::new(0.4, 4.0);
        let full = c.enemies[0].health;
        let events = wait(&mut c, &g, &mut player, NORTH, 0.3);
        assert_eq!(count(&events, |e| matches!(e, Event::ShotHit { .. })), 1);
        assert_eq!(guarded(&events) == 1, turned, "{from}");
        let dealt = full - c.enemies[0].health;
        let due = if turned { 10.0 * guard.through } else { 10.0 };
        assert!((dealt - due).abs() < 1e-3, "{from}: {dealt}");
    }
}

#[test]
fn a_sword_at_its_front_breaks_the_guard_before_it_does_much_harm() {
    let g = hall();
    let mut c = Combat::new();
    let at = Vec2::new(7.5, 4.9);
    let mut e = Enemy::new(EnemyKind::Wight, false, 1, at);
    e.mind = Mind::Chasing;
    e.face(SOUTH);
    // It only stands there behind its shield.
    e.stats.damage = 0.0;
    e.stats.windup = 1000.0;
    c.enemies.push(e);
    let mut player = Vec2::new(7.5, 5.5);
    let full = c.enemies[0].health;
    let mut events = Vec::new();
    let mut broke = None;
    for i in 0..(6.0 / DT) as usize {
        let ready = c.fighter.swing == Swing::Ready;
        if ready {
            c.fighter.combo_window = 0.0;
            c.fighter.combo = 1;
        }
        let told = events.len();
        c.tick(
            &g,
            &mut player,
            NORTH,
            Controls::tap(ready),
            DT,
            &mut events,
        );
        if events[told..]
            .iter()
            .any(|e| matches!(e, Event::EnemyGuardBroken { .. }))
        {
            broke = Some(i as f32 * DT);
            break;
        }
    }
    let broke = broke.expect("the guard never broke");
    let landed = count(&events, |e| matches!(e, Event::SwingHit { .. }));
    assert!((2..=6).contains(&landed), "{landed} blows in {broke} s");
    assert_eq!(guarded(&events), landed);
    // What got through the shield is a small part of what those blows
    // were worth.
    let lost = full - c.enemies[0].health;
    assert!(lost > 0.0 && lost < 0.3 * full, "{lost} of {full}");
    assert!(c.enemies[0].is_staggered());
}

// ----- the spider's skirmish -------------------------------------------------

pub(super) const MIDDLE: Vec2 = Vec2::new(8.0, 6.0);

/// A spider `off` from the middle of the hall, where the player stands,
/// with `wait` seconds to its next dart.
fn spider(off: Vec2, wait: f32) -> Combat {
    let mut c = awake(EnemyKind::Spider, MIDDLE + off);
    c.enemies[0].dart_wait = wait;
    c
}

#[test]
fn a_spider_circles_the_player_at_its_ring_and_faces_them() {
    let g = hall();
    let skirmish = EnemyKind::Spider.skirmish().unwrap();
    for (seed, way) in [(0u64, 1.0), (1, -1.0)] {
        let mut c = spider(EAST * 3.0, 100.0);
        c.enemies[0].loot_seed = seed;
        let mut player = MIDDLE;
        let mut turned = 0.0;
        // It closes to its ring first, and then goes round.
        wait(&mut c, &g, &mut player, NORTH, 1.0);
        let mut last = (c.enemies[0].pos - player).to_angle();
        for _ in 0..(2.0 / DT) as usize {
            wait(&mut c, &g, &mut player, NORTH, DT);
            let e = &c.enemies[0];
            let off = e.pos - player;
            assert!(
                (off.length() - skirmish.ring).abs() < 0.35,
                "{}",
                off.length()
            );
            assert_eq!(e.circling(), Some(way));
            assert_eq!(e.mind, Mind::Chasing);
            assert!(!e.running);
            // Its face to the player all the way round.
            assert!(e.facing().dot(-off.normalize()) > 0.98);
            let now = off.to_angle();
            let step = (now - last + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
                - std::f32::consts::PI;
            turned += step;
            last = now;
        }
        // About its walking pace along the ring, the way its seed sends it.
        let along = turned * skirmish.ring;
        let due = 2.0 * EnemyKind::Spider.base().speed;
        assert!(
            -along * way > 0.8 * due && -along * way < 1.1 * due,
            "{along} of {due}"
        );
    }
}

#[test]
fn a_spider_darts_in_bites_and_springs_back_out_whether_or_not_it_lands() {
    let g = hall();
    let skirmish = EnemyKind::Spider.skirmish().unwrap();
    let stats = EnemyKind::Spider.base();
    for dodged in [false, true] {
        let mut c = spider(EAST * skirmish.ring, 0.2);
        let mut player = MIDDLE;
        let events = until(&mut c, &g, &mut player, EAST, 3.0, |e| {
            matches!(e, Event::EnemyWindup { .. })
        });
        // It set off at its run, told once as a charge setting off is.
        assert!(
            matches!(
                events[..],
                [
                    Event::EnemyCharged {
                        kind: EnemyKind::Spider,
                        ..
                    },
                    Event::EnemyWindup { .. }
                ]
            ),
            "{events:?}"
        );
        assert!(c.enemies[0].running);
        assert_eq!(c.enemies[0].circling(), None);
        if dodged {
            // Out of its reach before the bite comes.
            player = MIDDLE + WEST * 2.0;
        }
        let events = until(&mut c, &g, &mut player, EAST, 1.0, |e| {
            matches!(e, Event::EnemyBlow { .. })
        });
        let reached = events
            .iter()
            .any(|e| matches!(e, Event::EnemyBlow { reached: true, .. }));
        assert_eq!(reached, !dodged);
        // The spring back is told as a spring aside is, in the same tick.
        assert!(matches!(
            events.last(),
            Some(Event::EnemySidestepped {
                kind: EnemyKind::Spider,
                ..
            })
        ));
        let was = c.enemies[0].pos;
        assert!(matches!(c.enemies[0].mind, Mind::Recovering { .. }));
        wait(&mut c, &g, &mut player, EAST, KNOCK_TIME + 2.0 * DT);
        let sprang = c.enemies[0].pos.distance(was);
        assert!((sprang - skirmish.back).abs() < 0.1, "{sprang}");
        // Straight back from whoever it bit at, and out of a sword's reach
        // of where it bit.
        let away = (c.enemies[0].pos - was).normalize();
        assert!(away.dot((was - player).normalize()) > 0.95);
        assert!(c.enemies[0].pos.distance(was) > stats.reach + 0.75);
        // Then it is spent a moment, and circles again until the next is
        // due.
        let due = c.enemies[0].dart_wait;
        assert!(
            due > 0.6 * skirmish.wait && due < 1.3 * skirmish.wait,
            "{due}"
        );
        player = MIDDLE;
        wait(&mut c, &g, &mut player, EAST, stats.recover + 0.3);
        assert!(c.enemies[0].circling().is_some());
    }
}

#[test]
fn whoever_walks_up_to_a_circling_spider_is_bitten_there_and_then() {
    let g = hall();
    let stats = EnemyKind::Spider.base();
    let mut c = spider(EAST * 2.2, 100.0);
    let mut player = MIDDLE;
    wait(&mut c, &g, &mut player, EAST, 0.5);
    assert!(c.enemies[0].circling().is_some());
    // It does not back off from them: they are beside it in a step.
    let before = c.enemies[0].pos.distance(player);
    player = c.enemies[0].pos + (player - c.enemies[0].pos).normalize() * 1.2;
    wait(&mut c, &g, &mut player, EAST, 0.3);
    assert!(c.enemies[0].pos.distance(player) < before);
    assert!(c.enemies[0].circling().is_some());
    player = c.enemies[0].pos
        + (player - c.enemies[0].pos).normalize() * (stats.radius + player::RADIUS + 0.2);
    let events = wait(&mut c, &g, &mut player, EAST, 2.0 * DT);
    assert_eq!(
        count(&events, |e| matches!(e, Event::EnemyWindup { .. })),
        1
    );
    assert!(c.enemies[0].dart_wait > 50.0);
}

#[test]
fn a_wall_turns_a_circling_spider_back_and_a_narrow_passage_holds_it_still() {
    // The player with their back to the west wall: its ring ends at the
    // wall both ways round, and it goes to and fro between.
    let g = hall();
    let mut c = awake(EnemyKind::Spider, Vec2::new(3.6, 6.0));
    c.enemies[0].dart_wait = 100.0;
    let mut player = Vec2::new(1.0 + player::RADIUS, 6.0);
    let mut ways = Vec::new();
    for _ in 0..(9.0 / DT) as usize {
        wait(&mut c, &g, &mut player, EAST, DT);
        let e = &c.enemies[0];
        assert!(!collision::overlaps_wall(&g, e.pos, e.stats.radius));
        assert!(e.pos.distance(player) > 1.7, "{}", e.pos);
        if let Some(way) = e.circling()
            && ways.last() != Some(&way)
        {
            ways.push(way);
        }
    }
    assert!((3..=5).contains(&ways.len()), "{ways:?}");
    // A passage one tile wide: there is no going round either way, so it
    // closes to its ring and stands its ground there, turned one way and
    // not flickering between the two, until its dart is due.
    let passage = AsciiGrid::new(&["##############", "#............#", "##############"]);
    let skirmish = EnemyKind::Spider.skirmish().unwrap();
    let mut c = awake(EnemyKind::Spider, Vec2::new(8.5, 1.5));
    c.enemies[0].dart_wait = 1.5;
    let mut player = Vec2::new(5.5, 1.5);
    wait(&mut c, &passage, &mut player, EAST, 0.6);
    let way = c.enemies[0].circling();
    assert!(way.is_some());
    for _ in 0..(0.8 / DT) as usize {
        wait(&mut c, &passage, &mut player, EAST, DT);
        assert_eq!(c.enemies[0].circling(), way);
    }
    let dist = c.enemies[0].pos.distance(player);
    assert!((dist - skirmish.ring).abs() < 0.3, "{dist}");
    let events = wait(&mut c, &passage, &mut player, EAST, 1.5);
    assert_eq!(count(&events, |e| matches!(e, Event::EnemyBlow { .. })), 1);
}

#[test]
fn a_nest_does_not_dart_in_as_one_and_one_roused_does_not_dart_at_once() {
    let skirmish = EnemyKind::Spider.skirmish().unwrap();
    let mut waits = Vec::new();
    for seed in [3u64, 400, 801] {
        let mut e = Enemy::new(EnemyKind::Spider, false, 1, MIDDLE);
        e.loot_seed = seed;
        e.rouse();
        assert!(e.dart_wait > 0.2 * skirmish.wait && e.dart_wait <= 1.25 * skirmish.wait);
        let after = e.dart_after(skirmish);
        assert!(after >= 0.75 * skirmish.wait && after <= 1.25 * skirmish.wait);
        waits.push((e.dart_wait, after));
    }
    for pair in waits.windows(2) {
        assert!(pair[1].0 > pair[0].0 + 0.2, "{waits:?}");
        assert!(pair[1].1 > pair[0].1 + 0.2, "{waits:?}");
    }
    // No other kind waits on a dart.
    let mut rat = Enemy::new(EnemyKind::Rat, false, 1, MIDDLE);
    rat.loot_seed = 500;
    rat.rouse();
    assert_eq!((rat.dart_wait, rat.circling()), (0.0, None));
}

// ----- the imp's fire --------------------------------------------------------

/// An imp `off` to the west of the middle of the hall, where the player
/// stands, ready to lob.
fn imp(off: f32) -> Combat {
    awake(EnemyKind::Imp, MIDDLE + WEST * off)
}

fn landed(e: &Event) -> bool {
    matches!(e, Event::LobLanded { .. })
}

pub(super) fn burned(events: &[Event]) -> usize {
    count(events, |e| matches!(e, Event::Burned { .. }))
}

#[test]
fn an_imp_lobs_fire_at_where_the_player_stands_and_it_lands_and_burns_there() {
    let g = hall();
    let lob = EnemyKind::Imp.lob().unwrap();
    let blow = EnemyKind::Imp.base().damage;
    let mut c = imp(4.0);
    let mut player = MIDDLE;
    let events = until(&mut c, &g, &mut player, WEST, 2.0, |e| {
        matches!(
            e,
            Event::EnemyFeatDone {
                feat: Feat::Lob,
                ..
            }
        )
    });
    // Warned of at once, and let go a windup later.
    assert!(matches!(
        events[0],
        Event::EnemyFeat {
            feat: Feat::Lob,
            kind: EnemyKind::Imp,
            ..
        }
    ));
    assert!((events.len(), c.lobs.len()) == (2, 1), "{events:?}");
    let gob = c.lobs[0];
    assert!(gob.to.distance(player) < 0.05, "{}", gob.to);
    assert_eq!(
        (gob.flight, gob.radius, gob.kind),
        (lob.flight, lob.radius, EnemyKind::Imp)
    );
    assert!(c.blazes.is_empty());
    assert_eq!(c.enemies[0].after, Some(Feat::Lob));
    // It is in the air for its flight, and comes down on a player who has
    // not moved, as a blast does.
    let mut ticks = 0;
    let events = loop {
        ticks += 1;
        let events = wait(&mut c, &g, &mut player, WEST, DT);
        if events.iter().any(landed) {
            break events;
        }
        assert!(c.lobs.len() == 1 && c.blazes.is_empty());
        assert!(ticks < 200);
    };
    assert!((ticks as f32 * DT - lob.flight).abs() <= 1.5 * DT);
    assert!(matches!(
        events[0],
        Event::LobLanded { kind: EnemyKind::Imp, pos, radius } if pos == gob.to && radius == lob.radius
    ));
    assert!(
        matches!(events[1], Event::PlayerHit { damage } if (damage - blow * lob.damage).abs() < 1e-3),
        "{events:?}"
    );
    assert!(c.lobs.is_empty());
    assert_eq!(c.blazes.len(), 1);
    let blaze = c.blazes[0];
    assert_eq!(
        (blaze.pos, blaze.radius, blaze.lasts),
        (gob.to, lob.radius, lob.lasts)
    );
    // The floor burns for as long as the row says, taking its toll of
    // whoever stays on it at every beat but the one it goes out on.
    c.enemies.clear();
    let health = c.fighter.health;
    let events = wait(&mut c, &g, &mut player, WEST, lob.lasts + 0.2);
    let beats = (lob.lasts / BLAZE_BEAT).round() as usize - 1;
    assert_eq!(burned(&events), beats);
    assert_eq!(count(&events, |e| matches!(e, Event::PlayerHit { .. })), 0);
    let lost = health - c.fighter.health;
    assert!(
        (lost - beats as f32 * blow * lob.burn).abs() < 0.5,
        "{lost}"
    );
    assert!(c.blazes.is_empty());
}

#[test]
fn stepping_out_from_under_it_and_off_the_fire_costs_nothing() {
    let g = hall();
    let lob = EnemyKind::Imp.lob().unwrap();
    let mut c = imp(4.0);
    let mut player = MIDDLE;
    until(&mut c, &g, &mut player, WEST, 2.0, |e| {
        matches!(e, Event::EnemyFeatDone { .. })
    });
    // A walk to one side for as long as it is in the air.
    let walk = 1.6 * DT;
    let mut events = Vec::new();
    for _ in 0..((lob.flight + 0.1) / DT) as usize {
        player += SOUTH * walk;
        c.tick(&g, &mut player, WEST, Controls::default(), DT, &mut events);
    }
    c.enemies.clear();
    events.extend(wait(&mut c, &g, &mut player, WEST, lob.lasts));
    assert_eq!(count(&events, landed), 1);
    assert_eq!(count(&events, |e| matches!(e, Event::PlayerHit { .. })), 0);
    assert_eq!(burned(&events), 0);
    assert_eq!(c.fighter.health, c.fighter.max_health);
    // Walking back onto it while it burns is another matter, and early in
    // a dodge it is passed through.
    let mut c = Combat::new();
    c.blazes.push(Blaze {
        kind: EnemyKind::Imp,
        pos: MIDDLE,
        radius: lob.radius,
        lasts: lob.lasts,
        left: lob.lasts,
        burn: 5.0,
        beat: BLAZE_BEAT,
    });
    let mut player = MIDDLE + EAST * (lob.radius + player::RADIUS + 0.05);
    assert_eq!(burned(&wait(&mut c, &g, &mut player, WEST, 1.1)), 0);
    player = MIDDLE + EAST * (lob.radius + player::RADIUS - 0.05);
    assert_eq!(burned(&wait(&mut c, &g, &mut player, WEST, 1.0)), 2);
    c.fighter.stance = Stance::Dodging { t: 0.0, dir: EAST };
    c.blazes[0].beat = DT;
    let mut player = MIDDLE;
    assert_eq!(burned(&wait(&mut c, &g, &mut player, WEST, 2.0 * DT)), 0);
}

#[test]
fn the_fire_burns_the_pack_as_it_does_the_player_but_never_an_imp() {
    let g = hall();
    let lob = EnemyKind::Imp.lob().unwrap();
    let mut c = Combat::new();
    let on_it = MIDDLE + EAST * 0.3;
    for kind in [EnemyKind::Skeleton, EnemyKind::Imp, EnemyKind::Ghoul] {
        let mut e = Enemy::new(kind, false, 1, on_it);
        // Held where they are, spent.
        e.mind = Mind::Recovering { t: -1000.0 };
        c.enemies.push(e);
    }
    // The ghoul stands clear of it.
    c.enemies[2].pos = MIDDLE + EAST * (lob.radius + c.enemies[2].stats.radius + 0.4);
    c.enemies[1].pos = MIDDLE + WEST * 0.3;
    c.lobs.push(Lobbed {
        kind: EnemyKind::Imp,
        elite: false,
        from: MIDDLE + NORTH * 3.0,
        to: MIDDLE,
        flight: lob.flight,
        t: lob.flight - DT,
        radius: lob.radius,
        damage: 9.0,
        burn: 4.0,
        lasts: lob.lasts,
    });
    let full: Vec<f32> = c.enemies.iter().map(|e| e.health).collect();
    let mut player = MIDDLE + SOUTH * 4.0;
    let events = wait(&mut c, &g, &mut player, NORTH, 2.0 * DT);
    assert_eq!(count(&events, landed), 1);
    assert_eq!(count(&events, |e| matches!(e, Event::Struck { .. })), 1);
    let lost = |c: &Combat, i: usize| full[i] - c.enemies[i].health;
    assert_eq!((lost(&c, 0), lost(&c, 1), lost(&c, 2)), (9.0, 0.0, 0.0));
    // And at every beat after.
    let events = wait(&mut c, &g, &mut player, NORTH, 1.1);
    assert_eq!(count(&events, |e| matches!(e, Event::Struck { .. })), 2);
    assert_eq!((lost(&c, 0), lost(&c, 1), lost(&c, 2)), (17.0, 0.0, 0.0));
    assert_eq!(c.fighter.health, c.fighter.max_health);
    // It can be the death of one, which falls as to any blow.
    c.enemies[0].health = 1.0;
    let events = wait(&mut c, &g, &mut player, NORTH, 0.6);
    assert_eq!(
        count(&events, |e| matches!(
            e,
            Event::EnemyDied {
                kind: EnemyKind::Skeleton,
                ..
            }
        )),
        1
    );
    // A wall between stops it.
    let walled = AsciiGrid::new(&["#######", "#..#..#", "#..#..#", "#######"]);
    let mut c = Combat::new();
    c.blazes.push(Blaze {
        kind: EnemyKind::Imp,
        pos: Vec2::new(2.6, 1.5),
        radius: 1.5,
        lasts: 4.0,
        left: 4.0,
        burn: 5.0,
        beat: DT,
    });
    let mut player = Vec2::new(4.4, 1.5);
    assert_eq!(
        burned(&wait(&mut c, &walled, &mut player, WEST, 3.0 * DT)),
        0
    );
}

#[test]
fn an_imp_keeps_its_distance_and_claws_only_when_it_is_cornered() {
    let g = hall();
    let lob = EnemyKind::Imp.lob().unwrap();
    let stats = EnemyKind::Imp.base();
    // With them in sight and in range it comes no nearer.
    let mut c = imp(4.0);
    c.enemies[0].lob_wait = 100.0;
    let mut player = MIDDLE;
    wait(&mut c, &g, &mut player, WEST, 1.0);
    assert_eq!(c.enemies[0].pos, MIDDLE + WEST * 4.0);
    assert!(c.enemies[0].facing().dot(EAST) > 0.99);
    // From further off than it likes it closes, at a walk.
    let mut c = imp(6.6);
    c.enemies[0].lob_wait = 100.0;
    wait(&mut c, &g, &mut player, WEST, 2.0);
    let dist = c.enemies[0].pos.distance(player);
    assert!((dist - lob.furthest * LOB_NEAR).abs() < 0.1, "{dist}");
    // It backs away from a player who closes, facing them, until there is
    // room enough: one that has only just blinked, and cannot again yet.
    let mut c = imp(lob.nearest - 0.3);
    c.enemies[0].lob_wait = 100.0;
    c.enemies[0].blink_wait = 100.0;
    wait(&mut c, &g, &mut player, WEST, 0.5);
    let dist = c.enemies[0].pos.distance(player);
    assert!(
        (dist - (lob.nearest - 0.3 + 0.5 * stats.speed)).abs() < 0.1,
        "{dist}"
    );
    assert!(c.enemies[0].facing().dot(EAST) > 0.99);
    wait(&mut c, &g, &mut player, WEST, 2.0);
    let dist = c.enemies[0].pos.distance(player);
    assert!((dist - (lob.nearest + LOB_SHY)).abs() < 0.1, "{dist}");
    // Too near to lob at, it does not; with its back to a wall and the
    // player in reach, it claws.
    let mut c = awake(EnemyKind::Imp, Vec2::new(1.0 + stats.radius, 6.0));
    c.enemies[0].blink_wait = 100.0;
    let mut player = Vec2::new(1.0 + stats.radius + 1.2, 6.0);
    let events = wait(&mut c, &g, &mut player, WEST, 1.0);
    assert_eq!(count(&events, |e| matches!(e, Event::EnemyFeat { .. })), 0);
    assert_eq!(
        count(&events, |e| matches!(e, Event::EnemyWindup { .. })),
        0
    );
    player = c.enemies[0].pos + EAST * (stats.radius + player::RADIUS + 0.2);
    let events = wait(&mut c, &g, &mut player, WEST, stats.windup + 0.1);
    assert_eq!(
        count(&events, |e| matches!(e, Event::EnemyWindup { .. })),
        1
    );
    assert_eq!(
        count(&events, |e| matches!(
            e,
            Event::EnemyBlow { reached: true, .. }
        )),
        1
    );
}

#[test]
fn a_gob_comes_down_short_of_a_wall_and_one_just_roused_holds_its_fire() {
    let g = hall();
    let lob = EnemyKind::Imp.lob().unwrap();
    // The player against the hall's east wall, at the far end of its
    // throw, as it lets go along the way it faced.
    let mut player = Vec2::new(14.7, 6.0);
    let mut c = awake(EnemyKind::Imp, Vec2::new(14.5 - lob.furthest + 0.1, 6.0));
    c.enemies[0].face(EAST);
    c.enemies[0].mind = Mind::Performing {
        feat: Feat::Lob,
        t: lob.windup - DT,
    };
    wait(&mut c, &g, &mut player, WEST, DT);
    // It falls on open floor, no further off than it can throw.
    let gob = c.lobs[0];
    assert!(
        gob.to.x < 15.0 && !collision::overlaps_wall(&g, gob.to, 0.05),
        "{}",
        gob.to
    );
    assert!(gob.to.distance(c.enemies[0].pos) <= lob.furthest + 1e-3);
    // With them gone from before it, it falls the least way it throws.
    let mut c = awake(EnemyKind::Imp, Vec2::new(13.0, 6.0));
    c.enemies[0].face(EAST);
    c.enemies[0].mind = Mind::Performing {
        feat: Feat::Lob,
        t: lob.windup - DT,
    };
    let mut player = Vec2::new(13.0, 9.0);
    c.enemies[0].lob_wait = 0.0;
    // Its facing is locked by now, so it does not turn to them.
    wait(&mut c, &g, &mut player, WEST, DT);
    let gob = c.lobs[0];
    let least = 0.5 * lob.nearest;
    assert!(
        gob.to.distance(Vec2::new(13.0 + least, 6.0)) < 0.01,
        "{}",
        gob.to
    );
    // One that has only just noticed them does not lob that instant.
    let mut e = Enemy::new(EnemyKind::Imp, false, 1, MIDDLE);
    e.rouse();
    assert!(e.lob_wait >= FIRST_THROW);
}

// ----- the imp's blink -------------------------------------------------------

/// An imp `off` to the west of the middle of the hall, where the player
/// stands, with no fire to throw: only its blink to watch.
fn pest(off: f32) -> Combat {
    let mut c = imp(off);
    c.enemies[0].lob_wait = 100.0;
    c
}

fn blinked(e: &Event) -> bool {
    matches!(e, Event::EnemyBlinked { .. })
}

pub(super) fn began(e: &Event, what: Feat) -> bool {
    matches!(e, Event::EnemyFeat { feat, .. } if *feat == what)
}

/// Where the one enemy of `c` went from and came out, running until it
/// blinks.
fn blink_of(c: &mut Combat, g: &AsciiGrid, player: &mut Vec2, forward: Vec2) -> (Vec2, Vec2) {
    let events = until(c, g, player, forward, 1.0, blinked);
    match events[events.len() - 1] {
        Event::EnemyBlinked { from, to, .. } => (from, to),
        other => panic!("{other:?}"),
    }
}

/// An arrow of the player's loosed from `from` along `dir`.
fn arrow(from: Vec2, dir: Vec2, speed: f32) -> Shot {
    Shot {
        kind: ShotKind::Arrow,
        side: Side::Player,
        passed: false,
        pos: from,
        prev_pos: from,
        dir,
        speed,
        damage: 1.0,
        knockback: 0.0,
        impact: 0.0,
        splash: 0.0,
        left: 20.0,
        pierce: 0,
        practised: false,
        skill: None,
        unbidden: false,
        homeward: false,
        by: None,
    }
}

#[test]
fn only_the_imp_blinks_and_its_row_holds_together() {
    for kind in EnemyKind::ALL {
        assert_eq!(kind.blink().is_some(), kind == EnemyKind::Imp, "{kind:?}");
    }
    let kind = EnemyKind::Imp;
    let (blink, lob) = (kind.blink().unwrap(), kind.lob().unwrap());
    assert_eq!(kind.feat_windup(Feat::Blink), Some(blink.windup));
    assert_eq!(kind.feat_recover(Feat::Blink), Some(blink.recover));
    // It backs away before it blinks, so it has to be run at.
    assert!(blink.within < lob.nearest + LOB_SHY);
    // Gone before a shot it was warned of arrives, with a tick or two over,
    // and sooner than that if it must be, though never at once.
    assert!(blink.windup + 2.0 * DT <= BLINK_WARNING);
    assert!(2.0 * DT <= BLINK_CLOSE && BLINK_CLOSE < blink.least);
    assert!(blink.least < blink.windup);
    // Out where it can lob from, sooner than it otherwise would, and then
    // it has to be caught before it can go again.
    assert!(lob.nearest <= blink.nearest && blink.nearest < blink.furthest);
    assert!(blink.furthest <= lob.furthest);
    assert!(blink.lob_after < lob.wait);
    assert!(blink.recover + blink.lob_after + lob.windup < blink.wait);
}

#[test]
fn an_imp_run_down_is_gone_and_out_again_behind_the_player_with_fire_nearly_ready() {
    let g = hall();
    let kind = EnemyKind::Imp;
    let (blink, stats) = (kind.blink().unwrap(), kind.base());
    let mut player = MIDDLE;
    // One the player has not closed with only backs away.
    let mut c = pest(blink.within + 0.3);
    let events = wait(&mut c, &g, &mut player, WEST, 1.0);
    assert_eq!(count(&events, |e| began(e, Feat::Blink)), 0);
    assert_eq!(c.enemies[0].blinked, 0);
    // Closed with, it gathers itself where it stands, warned of at once...
    let mut c = pest(blink.within - 0.1);
    let from = c.enemies[0].pos;
    let events = wait(&mut c, &g, &mut player, WEST, DT);
    assert!(
        matches!(events[..], [Event::EnemyFeat { kind: EnemyKind::Imp, feat: Feat::Blink, pos }] if pos == from),
        "{events:?}"
    );
    let mut ticks = 1;
    let events = loop {
        ticks += 1;
        let events = wait(&mut c, &g, &mut player, WEST, DT);
        if events.iter().any(blinked) {
            break events;
        }
        assert!(events.is_empty(), "{events:?}");
        assert_eq!(c.enemies[0].pos, from);
        assert!(c.enemies[0].facing().dot(EAST) > 0.99);
        assert!(ticks < 60);
    };
    // ...and a windup later is gone, and out again that instant.
    assert!(
        (ticks as f32 * DT - blink.windup).abs() <= 1.5 * DT,
        "{ticks}"
    );
    assert!(
        matches!(events[0], Event::EnemyFeatDone { feat: Feat::Blink, pos, .. } if pos == from),
        "{events:?}"
    );
    let Event::EnemyBlinked {
        kind: EnemyKind::Imp,
        from: was,
        to,
    } = events[1]
    else {
        panic!("{events:?}");
    };
    assert_eq!((events.len(), was), (2, from));
    let e = &c.enemies[0];
    // Not carried there: nothing of it is drawn on the way.
    assert_eq!((e.pos, e.prev_pos), (to, to));
    // Off at its lobbing distance, behind the back of a player who faces
    // west, in their sight, on open floor, and looking at them.
    let off = to - player;
    assert!(
        (blink.nearest - 1e-3..=blink.furthest + 1e-3).contains(&off.length()),
        "{off}"
    );
    assert!(off.normalize().dot(WEST) <= BLINK_BEHIND + 1e-4, "{off}");
    assert!(line_of_sight(&g, player, to));
    assert!(!collision::overlaps_wall(&g, to, stats.radius));
    assert!(e.facing().dot(-off.normalize()) > 0.99);
    assert_eq!(e.after, Some(Feat::Blink));
    assert_eq!((e.blink_wait, e.blinked), (blink.wait, 1));
    assert!(e.lob_wait <= blink.lob_after);
    // Spent a moment where it came out, it lobs from there before its fire
    // would otherwise have been ready.
    let events = wait(&mut c, &g, &mut player, WEST, blink.recover - 2.0 * DT);
    assert!(events.is_empty(), "{events:?}");
    assert!(matches!(c.enemies[0].mind, Mind::Recovering { .. }));
    let events = until(&mut c, &g, &mut player, WEST, blink.lob_after + 0.2, |e| {
        began(e, Feat::Lob)
    });
    assert_eq!(count(&events, |e| began(e, Feat::Blink)), 0);
    assert_eq!(c.enemies[0].pos, to);
}

#[test]
fn it_cannot_blink_twice_running_and_a_stagger_stops_one() {
    let g = hall();
    let blink = EnemyKind::Imp.blink().unwrap();
    let mut player = MIDDLE;
    // Run down again before its wait is out, it can only back away...
    let mut c = pest(blink.within - 0.1);
    c.enemies[0].blink_wait = 1.0;
    let from = c.enemies[0].pos;
    let events = wait(&mut c, &g, &mut player, WEST, 1.0 - 2.0 * DT);
    assert_eq!(count(&events, |e| began(e, Feat::Blink)), 0);
    assert!(c.enemies[0].pos.x < from.x - 0.5);
    // ...and once it is out, with them on top of it still, it goes.
    player = c.enemies[0].pos + EAST * (blink.within - 0.1);
    let events = wait(&mut c, &g, &mut player, WEST, 4.0 * DT);
    assert_eq!(count(&events, |e| began(e, Feat::Blink)), 1);
    // A blow that breaks its footing while it gathers itself keeps it
    // where it is, for as long as it reels.
    let mut player = MIDDLE;
    let mut c = pest(blink.within - 0.1);
    let from = c.enemies[0].pos;
    wait(&mut c, &g, &mut player, WEST, 0.5 * blink.windup);
    assert_eq!(
        c.enemies[0].feat_progress().map(|(feat, _)| feat),
        Some(Feat::Blink)
    );
    let mut told = Vec::new();
    c.enemies[0].stagger(STAGGER, &mut told);
    let events = wait(&mut c, &g, &mut player, WEST, STAGGER - 2.0 * DT);
    assert_eq!(count(&events, blinked), 0);
    assert!(c.enemies[0].is_staggered());
    assert_eq!((c.enemies[0].pos, c.enemies[0].blinked), (from, 0));
    // On its feet again it has not used its blink up.
    assert_eq!(blink_of(&mut c, &g, &mut player, WEST).0, from);
}

#[test]
fn where_it_comes_out_is_open_floor_in_sight_and_clear_of_whatever_stands_there() {
    // A hall with two pillars in it, a chest's worth of something solid on
    // one of the places it might pick, and a body on another.
    let g = AsciiGrid::new(&[
        "################",
        "#..............#",
        "#..............#",
        "#....##........#",
        "#....##........#",
        "#..............#",
        "#..............#",
        "#..............#",
        "#.........##...#",
        "#.........##...#",
        "#..............#",
        "################",
    ]);
    let kind = EnemyKind::Imp;
    let (blink, stats) = (kind.blink().unwrap(), kind.base());
    let solid = (MIDDLE + EAST * blink.nearest, 0.4);
    let body = MIDDLE + WEST * blink.nearest;
    let fight = |seed: u64, forward: Vec2| {
        let mut c = awake(kind, MIDDLE + forward * (blink.within - 0.1));
        c.enemies[0].lob_wait = 100.0;
        c.enemies[0].loot_seed = seed;
        c.fixed.push(solid);
        // Lost in smoke: it stands where it is, and is in the way.
        let mut other = Enemy::new(EnemyKind::Skeleton, false, 1, body);
        other.lost = 100.0;
        c.enemies.push(other);
        c
    };
    let mut places: Vec<Vec2> = Vec::new();
    for forward in [NORTH, EAST, SOUTH, WEST] {
        for seed in 0..24 {
            let mut player = MIDDLE;
            let mut c = fight(seed, forward);
            let (from, to) = blink_of(&mut c, &g, &mut player, forward);
            let at = format!("{forward} {seed}: {to}");
            let off = to - player;
            assert!(
                (blink.nearest - 1e-3..=blink.furthest + 1e-3).contains(&off.length()),
                "{at}"
            );
            assert!(to.distance(from) >= BLINK_HOP, "{at}");
            assert!(line_of_sight(&g, player, to), "{at}");
            assert!(!collision::overlaps_wall(&g, to, stats.radius), "{at}");
            assert!(to.distance(solid.0) >= solid.1 + stats.radius, "{at}");
            let room = stats.radius + EnemyKind::Skeleton.base().radius;
            assert!(to.distance(body) >= room, "{at}");
            // There is room behind them whichever way they face here.
            assert!(off.normalize().dot(forward) <= BLINK_BEHIND + 1e-4, "{at}");
            // The same fight goes the same way twice.
            let mut again = fight(seed, forward);
            let mut player = MIDDLE;
            assert_eq!(blink_of(&mut again, &g, &mut player, forward).1, to, "{at}");
            if !places.contains(&to) {
                places.push(to);
            }
        }
    }
    // One imp is not another, and it does not always come out in one place.
    assert!(places.len() >= 12, "{}", places.len());
    // With a wall at the player's back it comes out before them or beside
    // them instead.
    let hall = hall();
    let mut player = Vec2::new(1.0 + player::RADIUS, 6.0);
    let mut c = awake(kind, player + EAST * (blink.within - 0.1));
    c.enemies[0].lob_wait = 100.0;
    let (from, to) = blink_of(&mut c, &hall, &mut player, EAST);
    assert!((to - player).normalize().dot(EAST) > BLINK_BEHIND, "{to}");
    assert!(to.distance(from) >= BLINK_HOP && line_of_sight(&hall, player, to));
}

#[test]
fn one_with_nowhere_to_come_out_stays_where_it_is() {
    // A closet with no floor in it as far from the player as it comes out.
    let g = AsciiGrid::new(&["#######", "#.....#", "#.....#", "#.....#", "#######"]);
    let kind = EnemyKind::Imp;
    let (blink, stats) = (kind.blink().unwrap(), kind.base());
    let mut player = Vec2::new(3.5, 2.5);
    let mut c = awake(kind, player + WEST * 1.5);
    c.enemies[0].lob_wait = 100.0;
    let events = wait(&mut c, &g, &mut player, WEST, 0.4);
    assert_eq!(count(&events, |e| began(e, Feat::Blink)), 0);
    assert!(c.enemies[0].blink_wait > 0.0);
    // Backed into the wall with them in reach, it claws as it always did.
    player = c.enemies[0].pos + EAST * (stats.radius + player::RADIUS + 0.2);
    let events = wait(&mut c, &g, &mut player, WEST, stats.windup + 0.1);
    assert_eq!(count(&events, |e| matches!(e, Event::EnemyBlow { .. })), 1);
    assert_eq!(c.enemies[0].blinked, 0);
    // And one that was gathering itself when the room ran out comes to
    // nothing, and looks again in a moment.
    let mut c = awake(kind, Vec2::new(2.0, 2.5));
    let mut player = Vec2::new(3.5, 2.5);
    c.enemies[0].mind = Mind::Performing {
        feat: Feat::Blink,
        t: blink.windup - 0.5 * DT,
    };
    let events = wait(&mut c, &g, &mut player, WEST, DT);
    assert_eq!(count(&events, blinked), 0);
    let e = &c.enemies[0];
    assert_eq!(
        (e.pos, e.mind, e.blinked),
        (Vec2::new(2.0, 2.5), Mind::Chasing, 0)
    );
    assert_eq!(e.blink_wait, BLINK_RETRY);
}

#[test]
fn a_shot_on_its_way_sends_it_off_unless_it_was_loosed_from_close_by() {
    let g = hall();
    let kind = EnemyKind::Imp;
    let blink = kind.blink().unwrap();
    let struck = |events: &[Event]| count(events, |e| matches!(e, Event::Struck { .. }));
    // Slow shots and quick ones, from across the hall: gone before either
    // arrives, and the shot flies on through where it stood.
    for speed in [6.5, 12.0, 24.0] {
        // From far enough off that it has its warning.
        let off = speed * BLINK_WARNING + 1.5;
        let mut player = Vec2::new(14.0, 6.0);
        let mut c = awake(kind, player + WEST * off);
        c.enemies[0].lob_wait = 100.0;
        c.shots.push(arrow(player, WEST, speed));
        let events = wait(&mut c, &g, &mut player, WEST, off / speed + 0.1);
        assert_eq!(count(&events, |e| began(e, Feat::Blink)), 1, "{speed}");
        assert_eq!(
            (count(&events, blinked), struck(&events)),
            (1, 0),
            "{speed}"
        );
        let gone = events.iter().find_map(|e| match *e {
            Event::EnemyBlinked { from, to, .. } => Some((from, to)),
            _ => None,
        });
        let (from, to) = gone.unwrap();
        let e = &c.enemies[0];
        assert_eq!(e.health, e.stats.max_health, "{speed}");
        assert!(to.distance(from) >= BLINK_HOP, "{speed}");
        assert!(to.distance(player) >= blink.nearest - 1e-3, "{speed}");
    }
    // An arrow from four tiles gives it no time to gather itself in full:
    // it makes do with less, and is gone all the same.
    let mut player = MIDDLE;
    let mut c = pest(4.0);
    c.shots.push(arrow(player, WEST, 16.0));
    let mut ticks = 0;
    let events = loop {
        ticks += 1;
        let events = wait(&mut c, &g, &mut player, WEST, DT);
        if events.iter().any(blinked) {
            break events;
        }
        assert!(ticks < 30);
    };
    assert_eq!(struck(&events), 0);
    let gathered = ticks as f32 * DT;
    assert!(
        blink.least <= gathered && gathered < blink.windup - DT,
        "{gathered}"
    );
    assert_eq!(c.enemies[0].health, c.enemies[0].stats.max_health);
    // With no room behind the archer it comes out before them or beside
    // them, and never further down the line of the arrow it went from,
    // open as the floor is there.
    let mut player = Vec2::new(15.0 - player::RADIUS, 6.0);
    for seed in 0..32 {
        let mut c = awake(kind, player + WEST * 3.9);
        c.enemies[0].lob_wait = 100.0;
        c.enemies[0].loot_seed = seed;
        c.shots.push(arrow(player, WEST, 12.0));
        let events = wait(&mut c, &g, &mut player, WEST, 1.0);
        assert_eq!((count(&events, blinked), struck(&events)), (1, 0), "{seed}");
        let to = events.iter().find_map(|e| match *e {
            Event::EnemyBlinked { to, .. } => Some(to),
            _ => None,
        });
        let aside = (to.unwrap().y - player.y).abs();
        assert!(
            aside > c.enemies[0].stats.radius + SHOT_RADIUS,
            "{seed}: {aside}"
        );
    }
    // Loosed from nearer than the least it takes to go, it lands first.
    for off in [1.5, 2.4] {
        let mut c = pest(off);
        let mut player = MIDDLE;
        c.shots.push(arrow(player, WEST, 16.0));
        let events = wait(&mut c, &g, &mut player, WEST, 0.2);
        assert_eq!(struck(&events), 1, "{off}");
        assert!(c.enemies[0].health < c.enemies[0].stats.max_health);
    }
    // One that has just blinked takes it, as does one in the middle of
    // something else; and a shot that will pass it by does not move it.
    let mut player = MIDDLE;
    let mut c = pest(5.0);
    c.enemies[0].blink_wait = 100.0;
    c.shots.push(arrow(player, WEST, 12.0));
    let events = wait(&mut c, &g, &mut player, WEST, 0.6);
    assert_eq!(
        (count(&events, |e| began(e, Feat::Blink)), struck(&events)),
        (0, 1)
    );
    let mut c = pest(5.0);
    c.shots.push(arrow(player + SOUTH * 1.0, WEST, 12.0));
    let events = wait(&mut c, &g, &mut player, WEST, 0.6);
    assert_eq!(
        (count(&events, |e| began(e, Feat::Blink)), struck(&events)),
        (0, 0)
    );
    // An enemy's shot is nothing to it.
    let mut c = pest(5.0);
    let mut theirs = arrow(MIDDLE + WEST * 9.0, EAST, 12.0);
    theirs.side = Side::Enemy;
    c.shots.push(theirs);
    let events = wait(&mut c, &g, &mut player, WEST, 0.3);
    assert_eq!(count(&events, |e| began(e, Feat::Blink)), 0);
}

// ----- the gaoler's hook -----------------------------------------------------

/// A gaoler in the west of the hall and a player five tiles east of him,
/// with his hook ready.
fn gaoler() -> (Combat, Vec2) {
    let c = awake(EnemyKind::Gaoler, Vec2::new(3.0, 6.0));
    (c, Vec2::new(8.0, 6.0))
}

fn hooked(e: &Event) -> bool {
    matches!(e, Event::Hooked { .. })
}

fn fell(e: &Event) -> bool {
    matches!(e, Event::HookFell { .. })
}

fn freed(e: &Event) -> bool {
    matches!(e, Event::HookFreed { .. })
}

fn thrown(e: &Event) -> bool {
    matches!(
        e,
        Event::EnemyFeatDone {
            feat: Feat::Hook,
            ..
        }
    )
}

#[test]
fn a_hook_that_bites_hauls_the_player_to_his_feet_and_into_his_cut() {
    let g = hall();
    let hook = EnemyKind::Gaoler.hook().unwrap();
    let stats = EnemyKind::Gaoler.base();
    let (mut c, mut player) = gaoler();
    let at = c.enemies[0].pos;
    // He whirls it for its windup, and throws.
    let events = until(&mut c, &g, &mut player, WEST, 2.0, thrown);
    assert!(matches!(
        events[0],
        Event::EnemyFeat {
            feat: Feat::Hook,
            kind: EnemyKind::Gaoler,
            ..
        }
    ));
    assert!(
        ((events.len(), c.enemies[0].chain.is_some())) == (2, true),
        "{events:?}"
    );
    assert!(matches!(c.enemies[0].mind, Mind::Hauling { .. }));
    assert_eq!(c.enemies[0].pos, at);
    // It flies the way he faced, and bites: a blow, for a share of his.
    let mut ticks = 0;
    let events = loop {
        ticks += 1;
        let before = c.enemies[0].chain.unwrap().tip;
        let events = wait(&mut c, &g, &mut player, WEST, DT);
        if events.iter().any(hooked) {
            break events;
        }
        let chain = c.enemies[0].chain.unwrap();
        assert!(!chain.caught && chain.tip.x > before.x && chain.prev_tip == before);
        assert!((chain.tip.y - 6.0).abs() < 1e-3);
        assert!(ticks < 100);
    };
    let flew = 5.0 - stats.radius - player::RADIUS;
    assert!(
        (ticks as f32 * DT - flew / hook.speed).abs() <= 2.5 * DT,
        "{ticks}"
    );
    assert!(
        matches!(events[0], Event::PlayerHit { damage } if (damage - stats.damage * hook.damage).abs() < 1e-3),
        "{events:?}"
    );
    assert!(matches!(
        events[1],
        Event::Hooked {
            kind: EnemyKind::Gaoler,
            ..
        }
    ));
    assert!(c.enemies[0].chain.unwrap().caught);
    // Then they are hauled in, whatever they do, at the pace the row
    // says, with the hook in them all the way.
    let mut ticks = 0;
    let events = loop {
        ticks += 1;
        let before = player;
        let pull = Controls {
            move_dir: EAST,
            ..Controls::default()
        };
        let events = drive(&mut c, &g, &mut player, WEST, pull, DT);
        if events.iter().any(freed) {
            break events;
        }
        assert_eq!(c.enemies[0].chain.unwrap().tip, before);
        assert!(
            (before.x - player.x - hook.drag * DT).abs() < 1e-3 || ticks < 2,
            "{ticks}"
        );
        assert_eq!(c.enemies[0].pos, at);
        assert!(ticks < 200);
    };
    let touching = stats.radius + player::RADIUS;
    assert!(
        player.distance(at) <= touching + HAUL_TO + 1e-3,
        "{}",
        player.distance(at)
    );
    assert!(player.distance(at) >= touching - 1e-3);
    assert!(
        (ticks as f32 * DT - (flew - HAUL_TO) / hook.drag).abs() <= 3.0 * DT,
        "{ticks}"
    );
    // At his feet he lets the chain go and draws back to strike.
    assert!(matches!(events[0], Event::HookFreed { .. }));
    assert!(matches!(events[1], Event::EnemyWindup { .. }));
    assert_eq!(c.enemies[0].chain, None);
    assert_eq!(c.enemies[0].mind, Mind::WindingUp { t: 0.0 });
    let events = wait(&mut c, &g, &mut player, WEST, stats.windup + 0.05);
    assert_eq!(
        count(&events, |e| matches!(
            e,
            Event::EnemyBlow { reached: true, .. }
        )),
        1
    );
    // He cannot throw again for a while.
    assert!(c.enemies[0].hook_wait > hook.wait - 3.0);
}

#[test]
fn a_hook_that_misses_falls_and_leaves_him_dragging_the_chain_back_in() {
    let g = hall();
    let hook = EnemyKind::Gaoler.hook().unwrap();
    let (mut c, mut player) = gaoler();
    until(&mut c, &g, &mut player, WEST, 2.0, thrown);
    // A step out of its path once his facing has locked lets it go by.
    player += SOUTH * 1.0;
    let mut ticks = 0;
    let events = loop {
        ticks += 1;
        let events = wait(&mut c, &g, &mut player, WEST, DT);
        if events.iter().any(fell) {
            break events;
        }
        assert!(events.is_empty(), "{events:?}");
        assert!(ticks < 200);
    };
    // It flew to the end of its chain.
    let out = ticks as f32 * DT * hook.speed;
    assert!(
        (out - (hook.furthest + HOOK_OVERSHOOT)).abs() < 0.4,
        "{out}"
    );
    assert_eq!(events.len(), 1);
    // It lies where it fell, for him to drag back in.
    let lying = c.enemies[0].chain.unwrap();
    assert!(lying.down && !lying.caught);
    assert!(matches!(events[0], Event::HookFell { pos, .. } if pos == lying.tip));
    assert_eq!(c.enemies[0].after, Some(Feat::Hook));
    assert_eq!(c.enemies[0].since_feat(), Some((Feat::Hook, 0.0)));
    assert_eq!(c.fighter.health, c.fighter.max_health);
    // And he is spent for as long as the row says: the opening. All that
    // while it stays where it lies, and nothing more is told of it.
    let mut spent = 0;
    while matches!(c.enemies[0].mind, Mind::Recovering { .. }) {
        spent += 1;
        assert_eq!(c.enemies[0].chain, Some(lying));
        let events = wait(&mut c, &g, &mut player, WEST, DT);
        assert!(events.is_empty(), "{events:?}");
        assert!(spent < 400);
    }
    // Then it is in his hand again.
    let events = wait(&mut c, &g, &mut player, WEST, DT);
    assert_eq!((count(&events, fell), count(&events, freed)), (0, 0));
    assert_eq!(c.enemies[0].chain, None);
    assert!(
        (spent as f32 * DT - hook.recover).abs() <= 2.0 * DT,
        "{spent}"
    );
    // A wall stops it too.
    let short = AsciiGrid::new(&["##########", "#........#", "##########"]);
    let mut c = awake(EnemyKind::Gaoler, Vec2::new(1.5, 1.5));
    let mut player = Vec2::new(6.5, 1.5);
    until(&mut c, &short, &mut player, WEST, 2.0, thrown);
    player = Vec2::new(8.4, 1.5);
    c.enemies[0].chain.as_mut().unwrap().spent = true;
    let events = until(&mut c, &short, &mut player, WEST, 2.0, fell);
    assert!(
        matches!(events.last(), Some(Event::HookFell { pos, .. }) if pos.x < 9.0 && pos.x > 8.0)
    );
}

#[test]
fn a_hook_is_blocked_and_dodged_as_a_blow_is() {
    let g = hall();
    let hook = EnemyKind::Gaoler.hook().unwrap();
    // On a raised guard it falls there, and nobody is hauled anywhere.
    let (mut c, mut player) = gaoler();
    let stood = player;
    let guard = Controls {
        guard: true,
        ..Controls::default()
    };
    let events = drive(&mut c, &g, &mut player, WEST, guard, hook.windup + 1.0);
    assert_eq!(count(&events, |e| matches!(e, Event::Blocked { .. })), 1);
    assert_eq!((count(&events, hooked), count(&events, fell)), (0, 1));
    assert_eq!(player, stood);
    assert_eq!(c.enemies[0].after, Some(Feat::Hook));
    // Parried, it throws him off balance as any parried blow does.
    let (mut c, mut player) = gaoler();
    until(&mut c, &g, &mut player, WEST, 2.0, thrown);
    let mut events = Vec::new();
    for _ in 0..100 {
        let tip = c.enemies[0].chain.map(|chain| chain.tip);
        let near = tip.is_some_and(|tip| tip.distance(player) < player::RADIUS + 0.45);
        let controls = if near { guard } else { Controls::default() };
        c.tick(&g, &mut player, WEST, controls, DT, &mut events);
    }
    assert_eq!(
        count(&events, |e| matches!(e, Event::Parried)),
        1,
        "{events:?}"
    );
    assert_eq!((count(&events, hooked), count(&events, fell)), (0, 1));
    assert_eq!(
        count(&events, |e| matches!(e, Event::EnemyStaggered { .. })),
        1
    );
    assert_eq!(player, stood);
    // Dodged through, it flies on with no second chance at them.
    let (mut c, mut player) = gaoler();
    until(&mut c, &g, &mut player, WEST, 2.0, thrown);
    let mut events = Vec::new();
    let mut rolled = false;
    for _ in 0..120 {
        let tip = c.enemies[0].chain.map(|chain| chain.tip);
        let near = tip.is_some_and(|tip| tip.distance(player) < player::RADIUS + 0.6);
        let controls = Controls {
            dodge: near && !rolled,
            move_dir: WEST,
            ..Controls::default()
        };
        rolled |= near;
        c.tick(&g, &mut player, WEST, controls, DT, &mut events);
    }
    assert_eq!(
        count(&events, |e| matches!(e, Event::Evaded)),
        1,
        "{events:?}"
    );
    assert_eq!((count(&events, hooked), count(&events, fell)), (0, 1));
    assert_eq!(c.fighter.health, c.fighter.max_health);
}

#[test]
fn a_stagger_a_dodge_or_a_wall_between_frees_the_hooked() {
    let g = hall();
    let hook = EnemyKind::Gaoler.hook().unwrap();
    let caught = || {
        let (mut c, mut player) = gaoler();
        until(&mut c, &g, &mut player, WEST, 3.0, hooked);
        wait(&mut c, &g, &mut player, WEST, 0.1);
        (c, player)
    };
    // His footing broken, he lets go: they stop where they are.
    let (mut c, mut player) = caught();
    let poise = c.enemies[0].stats.poise;
    let mut events = Vec::new();
    strike(
        &g,
        &mut c.enemies[0],
        a_blow(1.0, WEST, 2.0 * poise),
        &mut events,
    );
    assert!(c.enemies[0].is_staggered());
    let events = wait(&mut c, &g, &mut player, WEST, DT);
    assert_eq!(count(&events, freed), 1);
    assert_eq!(c.enemies[0].chain, None);
    let stopped = player;
    wait(&mut c, &g, &mut player, WEST, 0.3);
    assert_eq!(player, stopped);
    assert!(stopped.distance(c.enemies[0].pos) > 2.0);
    // So does his death.
    let (mut c, mut player) = caught();
    let mut events = Vec::new();
    strike(&g, &mut c.enemies[0], a_blow(1e6, WEST, 0.0), &mut events);
    let events = wait(&mut c, &g, &mut player, WEST, DT);
    assert_eq!(count(&events, freed), 1);
    let stopped = player;
    wait(&mut c, &g, &mut player, WEST, 0.3);
    assert_eq!(player, stopped);
    // A dodge tears them free, and leaves him with the chain to drag in.
    let (mut c, mut player) = caught();
    let roll = Controls {
        dodge: true,
        move_dir: SOUTH,
        ..Controls::default()
    };
    let events = drive(&mut c, &g, &mut player, WEST, roll, 2.0 * DT);
    assert_eq!(count(&events, |e| matches!(e, Event::DodgeStarted)), 1);
    assert_eq!(count(&events, freed), 1, "{events:?}");
    assert!(c.enemies[0].chain.is_some_and(|c| c.down && !c.caught));
    assert_eq!(c.enemies[0].after, Some(Feat::Hook));
    assert!(matches!(c.enemies[0].mind, Mind::Recovering { t } if t < 0.0));
    // Struck off his feet while he drags it in, he drops it without another
    // word of it.
    let poise = c.enemies[0].stats.poise;
    let mut events = Vec::new();
    strike(
        &g,
        &mut c.enemies[0],
        a_blow(1.0, WEST, 2.0 * poise),
        &mut events,
    );
    let events = wait(&mut c, &g, &mut player, WEST, 2.0 * DT);
    assert_eq!((count(&events, fell), count(&events, freed)), (0, 0));
    assert_eq!(c.enemies[0].chain, None);
    // A haul never lasts longer than it may, whatever holds them back.
    let (mut c, mut player) = caught();
    let mut events = Vec::new();
    let held = player;
    for _ in 0..((HAUL_MAX + 0.2) / DT) as usize {
        player = held;
        c.tick(&g, &mut player, WEST, Controls::default(), DT, &mut events);
    }
    assert_eq!(count(&events, freed), 1);
    assert!(hook.furthest / hook.drag < HAUL_MAX);
}

#[test]
fn he_throws_only_at_a_player_who_stands_off_in_plain_sight_and_not_too_often() {
    let g = hall();
    let hook = EnemyKind::Gaoler.hook().unwrap();
    let threw = |c: &mut Combat, player: &mut Vec2, seconds: f32| {
        let events = wait(c, &g, player, WEST, seconds);
        count(&events, |e| {
            matches!(
                e,
                Event::EnemyFeat {
                    feat: Feat::Hook,
                    ..
                }
            )
        })
    };
    // Too near: he comes on with his cleaver.
    let mut c = awake(EnemyKind::Gaoler, Vec2::new(3.0, 6.0));
    let mut player = Vec2::new(3.0 + hook.nearest - 0.3, 6.0);
    assert_eq!(threw(&mut c, &mut player, 0.5), 0);
    assert!(c.enemies[0].pos.x > 3.0);
    // Too far: he closes first, and throws once he is near enough.
    let mut c = awake(EnemyKind::Gaoler, Vec2::new(1.5, 6.0));
    let mut player = Vec2::new(1.5 + hook.furthest + 2.0, 6.0);
    assert_eq!(threw(&mut c, &mut player, 0.5), 0);
    assert_eq!(threw(&mut c, &mut player, 3.0), 1);
    // Having thrown, not again until his wait is up.
    let (mut c, mut player) = gaoler();
    assert_eq!(threw(&mut c, &mut player, 0.2), 1);
    c.enemies[0].mind = Mind::Chasing;
    c.enemies[0].chain = None;
    c.enemies[0].hook_wait = hook.wait;
    c.enemies[0].stats.speed = 0.0;
    c.enemies[0].stats.run = 0.0;
    assert_eq!(threw(&mut c, &mut player, hook.wait - 0.2), 0);
    assert_eq!(threw(&mut c, &mut player, 0.4), 1);
    // One just roused holds it a moment.
    let mut e = Enemy::new(EnemyKind::Gaoler, false, 1, MIDDLE);
    e.rouse();
    assert!(e.hook_wait >= FIRST_THROW);
    // No other kind throws one, lobs, or is left holding a chain.
    for kind in EnemyKind::ALL {
        let (mut c, mut player) = (awake(kind, Vec2::new(3.0, 6.0)), Vec2::new(8.0, 6.0));
        let events = wait(&mut c, &g, &mut player, WEST, 1.5);
        let lobs = count(&events, |e| {
            matches!(
                e,
                Event::EnemyFeat {
                    feat: Feat::Lob,
                    ..
                }
            )
        });
        let hooks = count(&events, |e| {
            matches!(
                e,
                Event::EnemyFeat {
                    feat: Feat::Hook,
                    ..
                }
            )
        });
        assert_eq!(lobs > 0, kind.lob().is_some(), "{kind:?}");
        assert_eq!(hooks > 0, kind == EnemyKind::Gaoler, "{kind:?}");
    }
}
