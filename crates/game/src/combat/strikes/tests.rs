use super::super::newcomers::{DT, EAST, MIDDLE, SOUTH, WEST, awake, count, hall, until, wait};
use super::*;

/// `kind` at `off` from the player in the middle of the hall, set on
/// striking in `manner`.
fn set_on(kind: EnemyKind, manner: Manner, off: Vec2) -> Combat {
    let mut c = awake(kind, MIDDLE + off);
    let e = &mut c.enemies[0];
    e.strikes = kind.def().strikes;
    e.manner = Some(manner);
    c.fighter.max_health = 1e6;
    c.fighter.health = 1e6;
    c.fighter.health_regen = 0.0;
    c
}

fn row(kind: EnemyKind, manner: Manner) -> &'static Strike {
    let found = kind.def().strikes.iter().find(|s| s.manner == manner);
    found.unwrap_or_else(|| panic!("{kind:?} has no {manner:?}"))
}

fn blow(e: &Event) -> bool {
    matches!(e, Event::EnemyBlow { .. })
}

#[test]
fn every_kind_has_ways_of_its_own_that_are_worth_about_its_plain_blow() {
    for kind in EnemyKind::ALL {
        let (stats, strikes) = (kind.base(), kind.def().strikes);
        let begun: f32 = strikes.iter().map(|s| s.share).sum();
        // Two more at the least to begin with, and the plain one yet.
        assert!(
            strikes.iter().filter(|s| s.share > 0.0).count() >= 2,
            "{kind:?}"
        );
        assert!((0.4..=0.75).contains(&begun), "{kind:?} {begun}");
        for (i, s) in strikes.iter().enumerate() {
            let who = format!("{kind:?} {:?}", s.manner);
            assert!(
                strikes[..i].iter().all(|o| o.manner != s.manner),
                "{who} twice"
            );
            assert_eq!(
                s.carry > 0.0 && s.manner != Manner::Crush,
                s.manner == Manner::Lunge
            );
            // One that only follows has something to follow, and nothing
            // goes round and round.
            let led = strikes.iter().any(|o| o.then == Some(s.manner));
            assert_eq!(s.share == 0.0, led, "{who}");
            if let Some(then) = s.then {
                assert!(row(kind, then).then.is_none(), "{who}");
            }
            // Time to see it, whatever it is.
            assert!(stats.windup * s.windup >= 0.2, "{who}");
            assert!(s.damage <= 1.4 && s.arc > 0.0, "{who}");
        }
        // What it deals in a second it spends striking, against the plain
        // blow over and over.
        let took = |w: f32, r: f32| w * stats.windup + r * stats.recover;
        let (mut damage, mut time) = (1.0 - begun, (1.0 - begun) * took(1.0, 1.0));
        for s in strikes.iter().filter(|s| s.share > 0.0) {
            let (d, t) = match s.then.map(|then| row(kind, then)) {
                // The first of two is not recovered from.
                Some(n) => (s.damage + n.damage, took(s.windup + n.windup, n.recover)),
                None => (s.damage, took(s.windup, s.recover)),
            };
            damage += s.share * d;
            time += s.share * t;
        }
        let worth = damage / time * took(1.0, 1.0);
        assert!((0.88..1.12).contains(&worth), "{kind:?} {worth}");
    }
}

#[test]
fn its_seed_settles_what_it_does_next_and_every_way_gets_its_share() {
    let mut e = Enemy::new(EnemyKind::Lord, false, 1, MIDDLE);
    e.practised();
    let mut twin = e.clone();
    let mut seen = [0u32; 5];
    let n = 4000;
    for _ in 0..n {
        assert_eq!(e.manner, twin.manner);
        if let Some(m) = e.manner {
            seen[m as usize] += 1;
        }
        for one in [&mut e, &mut twin] {
            one.mind = Mind::Recovering { t: 0.0 };
            one.manner = None;
            one.follow_up(0.0, WEST, &mut Vec::new());
        }
    }
    for s in EnemyKind::Lord.def().strikes {
        let share = seen[s.manner as usize] as f32 / n as f32;
        assert!((share - s.share).abs() < 0.03, "{:?} {share}", s.manner);
    }
}

#[test]
fn what_a_floor_puts_somewhere_has_them_and_one_that_shoots_has_none() {
    let mut c = Combat::new();
    for seed in 0..6 {
        let floor = crate::run::Run::at_depth(seed, 3).generate_floor();
        c.populate(&floor, seed);
        for e in &c.enemies {
            assert_eq!(e.strikes.is_empty(), e.volley().is_some(), "{:?}", e.kind);
        }
    }
    assert!(
        Enemy::new(EnemyKind::Rat, false, 1, MIDDLE)
            .strikes
            .is_empty()
    );
}

#[test]
fn one_blow_follows_hard_on_another_unless_they_are_clear_away() {
    let g = hall();
    let kind = EnemyKind::Brute;
    let (first, then) = (row(kind, Manner::Sweep), row(kind, Manner::Double));
    let stats = kind.base();
    let mut c = set_on(kind, Manner::Sweep, WEST);
    let mut player = MIDDLE;
    until(&mut c, &g, &mut player, EAST, 2.0, blow);
    let took = 1e6 - c.fighter.health;
    assert!((took - stats.damage * first.damage).abs() < 0.1, "{took}");
    let e = &c.enemies[0];
    assert_eq!(
        (e.manner, e.follows()),
        (Some(Manner::Double), Some(Manner::Sweep))
    );
    // The second comes with no recovery between, and then it is spent.
    let limit = stats.windup * then.windup + 2.0 * DT;
    until(&mut c, &g, &mut player, EAST, limit, blow);
    let took = 1e6 - c.fighter.health - took;
    assert!((took - stats.damage * then.damage).abs() < 0.2, "{took}");
    let (was, since) = c.enemies[0].since_blow().unwrap();
    assert_eq!(was, Some(Manner::Double));
    assert!((0.0..=DT + 1e-4).contains(&since), "{since}");
    // Clear away after the first, there is no second.
    let mut c = set_on(kind, Manner::Sweep, WEST);
    let mut player = MIDDLE;
    wait(
        &mut c,
        &g,
        &mut player,
        EAST,
        stats.windup * first.windup * 0.8,
    );
    player += EAST * 2.0;
    until(&mut c, &g, &mut player, EAST, 2.0, blow);
    assert!(matches!(c.enemies[0].mind, Mind::Recovering { .. }));
}

#[test]
fn one_pressed_up_against_the_player_loses_its_lunge_and_nothing_else() {
    for kind in EnemyKind::ALL {
        for s in kind.def().strikes.iter().filter(|s| s.share > 0.0) {
            let mut e = Enemy::new(kind, false, 1, MIDDLE);
            e.strikes = kind.def().strikes;
            e.manner = Some(s.manner);
            e.settle_on(-0.03);
            let kept = (s.carry == 0.0).then_some(s.manner);
            assert_eq!(e.manner, kept, "{kind:?}");
        }
    }
}

#[test]
fn a_lunge_comes_from_further_off_and_is_stepped_aside_from() {
    let g = hall();
    let kind = EnemyKind::Skeleton;
    let (stats, lunge) = (kind.base(), row(kind, Manner::Lunge));
    let touching = stats.radius + player::RADIUS;
    let off = touching + stats.reach + 0.9 * lunge.carry;
    let mut c = set_on(kind, Manner::Lunge, WEST * off);
    let mut player = MIDDLE;
    wait(&mut c, &g, &mut player, EAST, DT);
    assert!(c.enemies[0].windup_progress().is_some());
    // Stood still for, it lands, up against them and not inside them.
    let events = until(&mut c, &g, &mut player, EAST, 2.0, blow);
    assert_eq!(
        count(&events, |e| matches!(
            e,
            Event::EnemyBlow { reached: true, .. }
        )),
        1
    );
    assert!(c.enemies[0].pos.distance(player) >= touching - 1e-3);
    // Aside once its facing has locked, it goes by.
    let mut c = set_on(kind, Manner::Lunge, WEST * off);
    let mut player = MIDDLE;
    let mut events = Vec::new();
    while count(&events, blow) == 0 {
        if c.enemies[0].committed() {
            player += SOUTH * player::RUN_SPEED * DT;
        }
        events.extend(wait(&mut c, &g, &mut player, EAST, DT));
    }
    assert_eq!(c.fighter.health, 1e6);
    // From close in there is nowhere to lunge to.
    let mut c = set_on(kind, Manner::Lunge, WEST * touching);
    let mut player = MIDDLE;
    wait(&mut c, &g, &mut player, EAST, DT);
    assert_eq!(c.enemies[0].manner, None);
}

#[test]
fn one_stopped_between_two_blows_does_not_begin_with_the_second() {
    let g = hall();
    let mut c = set_on(EnemyKind::Brute, Manner::Double, WEST);
    let mut player = MIDDLE;
    wait(&mut c, &g, &mut player, EAST, DT);
    assert!(c.enemies[0].windup_progress().is_some());
    assert_eq!(c.enemies[0].manner, None);
}
