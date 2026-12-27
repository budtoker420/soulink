//! The machinery of the rules, by perks that have nothing else in them.
//! What is one class's own is tested beside its skills.

use super::*;
use crate::{grid::AsciiGrid, training};

pub(crate) const DT: f32 = 1.0 / 60.0;
pub(crate) const NORTH: Vec2 = Vec2::NEG_Y;
/// The middle of the [`hall`].
pub(crate) const HERE: Vec2 = Vec2::new(6.5, 6.5);

/// An open hall, eleven tiles each way inside its walls.
pub(crate) fn hall() -> AsciiGrid {
    let wall = "#############";
    let mut rows = vec![wall];
    rows.extend(["#...........#"; 11]);
    rows.push(wall);
    AsciiGrid::new(&rows)
}

/// A fight in which the player has the rules of the perks `keys` and a
/// weapon of 10 damage, with nobody there yet.
pub(crate) fn fight(keys: &[&str], weapon: WeaponKind) -> Combat {
    let mut c = Combat::new();
    let f = &mut c.fighter;
    f.weapon = Weapon::of(weapon, 10.0);
    (f.max_health, f.health) = (200.0, 200.0);
    (f.max_mana, f.mana) = (100.0, 100.0);
    (f.knack.bleed, f.knack.toxin) = (20.0, 20.0);
    f.take_rules(keys.iter().flat_map(|key| training::rules_of(key)));
    c
}

/// An enemy at `pos` that stands and does nothing for the whole of a test,
/// facing the player's way (south), with 1000 health and all its poise.
pub(crate) fn foe(kind: EnemyKind, pos: Vec2) -> Enemy {
    let mut e = Enemy::new(kind, false, 1, pos);
    e.stats.recover = 1.0e6;
    e.mind = Mind::Recovering { t: 0.0 };
    (e.stats.max_health, e.health) = (1000.0, 1000.0);
    (e.stats.poise, e.poise) = (1000.0, 1000.0);
    e.face(-NORTH);
    e
}

/// Runs `seconds` with `controls` on the first tick and none after, the
/// player at [`HERE`] looking north.
pub(crate) fn go(c: &mut Combat, controls: Controls, seconds: f32) -> Vec<Event> {
    let (g, mut pos, mut events) = (hall(), HERE, Vec::new());
    c.tick(&g, &mut pos, NORTH, controls, DT, &mut events);
    for _ in 1..(seconds / DT).round() as u32 {
        c.tick(&g, &mut pos, NORTH, Controls::default(), DT, &mut events);
    }
    events
}

/// The weapon comes down this instant as `stroke`, the player at [`HERE`]
/// looking north.
pub(crate) fn swing(c: &mut Combat, stroke: Stroke) -> Vec<Event> {
    let mut events = Vec::new();
    c.fighter.stroke = stroke;
    c.land_swing(&hall(), HERE, NORTH, &mut events);
    events
}

/// The skill in `slot`, used and seen through to the end of its windup.
pub(crate) fn skill(c: &mut Combat, slot: usize) -> Vec<Event> {
    let press = Controls {
        skill: Some(slot),
        ..Controls::default()
    };
    let mut events = go(c, press, DT);
    let winding = |c: &Combat| matches!(c.fighter.swing, Swing::WindingUp { .. });
    while winding(c) {
        events.extend(go(c, Controls::default(), DT));
    }
    events
}

/// A blow of `damage` from the enemy at `index` reaches the player, at
/// [`HERE`] looking north, their guard up for `guard` seconds if at all.
pub(crate) fn struck(
    c: &mut Combat,
    index: usize,
    damage: f32,
    guard: Option<f32>,
) -> (Outcome, Vec<Event>) {
    let mut events = Vec::new();
    c.fighter.stance = guard.map_or(Stance::Open, |t| Stance::Guarding { t });
    let e = &mut c.enemies[index];
    let offset = HERE - e.pos;
    let f = &mut c.fighter;
    let outcome = land_on_player(&hall(), e, f, damage, offset, NORTH, &mut events);
    (outcome, events)
}

/// How often the perk a save calls `key` was told of.
pub(crate) fn told(events: &[Event], key: &str) -> usize {
    let (whose, _) = training::rules_of(key).next().unwrap();
    let of = |e: &&Event| matches!(e, Event::Perk { sigil, .. } if *sigil == whose);
    events.iter().filter(of).count()
}

pub(crate) fn nearly(a: f32, b: f32) {
    assert!((a - b).abs() < 1e-3 * b.abs().max(1.0), "{a}, not {b}");
}

/// Tiles north of the player, in reach of any blade.
pub(crate) fn before(tiles: f32) -> Vec2 {
    HERE + NORTH * tiles
}

#[test]
fn edge_goes_into_the_next_swing_whole_and_is_gone() {
    let mut c = fight(&["bulwark"], WeaponKind::Sword);
    let mut events = Vec::new();
    // Four blocks' worth, and a fifth and sixth past the cap.
    for _ in 0..6 {
        c.fighter.moment(When::Blocked, Told::ALONE, &mut events);
    }
    nearly(c.fighter.knack.edge, EDGE_CAP);
    // Both of those one swing strikes feel it.
    for x in [-0.3, 0.3] {
        c.enemies
            .push(foe(EnemyKind::Skeleton, before(0.9) + Vec2::X * x));
    }
    go(&mut c, Controls::tap(true), 0.4);
    for e in &c.enemies {
        nearly(1000.0 - e.health, 16.0);
    }
    assert_eq!(c.fighter.knack.edge, 0.0);
    // And left alone it wears off.
    c.fighter.moment(When::Blocked, Told::ALONE, &mut events);
    c.fighter.tick_knack(EDGE_TIME + DT);
    assert_eq!(c.fighter.knack.edge, 0.0);
}

#[test]
fn a_ward_takes_what_a_blow_would_and_wears_off() {
    let mut f = fight(&[], WeaponKind::Sword).fighter;
    let mut events = Vec::new();
    f.ward(0.1);
    nearly(f.suffer(15.0, &mut events), 0.0);
    nearly(f.suffer(15.0, &mut events), 10.0);
    nearly(f.health, 190.0);
    for _ in 0..9 {
        f.ward(0.1);
    }
    nearly(f.knack.ward, WARD_CAP * f.max_health);
    f.tick_knack(WARD_TIME + DT);
    assert_eq!(f.knack.ward, 0.0);
}

#[test]
fn being_quickened_shortens_a_swing_and_does_not_pile_up() {
    let mut f = fight(&[], WeaponKind::Sword).fighter;
    let (windup, _) = f.swing_times();
    f.quicken(0.2, 2.0);
    f.quicken(0.1, 3.0);
    nearly(f.swing_times().0, windup / 1.2);
    f.quicken(0.9, 1.0);
    nearly(f.haste(), 1.0 + QUICK_CAP);
    f.tick_knack(3.0 + DT);
    nearly(f.haste(), 1.0);
}

#[test]
fn a_bleeding_enemy_loses_a_share_of_the_weapon_s_damage_and_no_more_than_three_doses() {
    let c = fight(&[], WeaponKind::Sword);
    let mut e = foe(EnemyKind::Skeleton, before(3.0));
    let mut events = Vec::new();
    assert!(c.fighter.lace(&mut e, Lasting::Bleed, 5, 1.0, &mut events));
    let on = e.ails.get(Lasting::Bleed).unwrap();
    nearly(on.strength, 3.0 * BLEED_DOSE * 20.0);
    let mut c = c;
    c.enemies.push(e);
    let events = go(&mut c, Controls::default(), 6.0);
    nearly(1000.0 - c.enemies[0].health, 5.0 * on.strength);
    assert!(events.iter().any(|e| matches!(e, Event::Bled { .. })));
    assert!(!events.iter().any(|e| matches!(e, Event::PoisonBit { .. })));
}

#[test]
fn a_chilled_enemy_is_longer_about_its_blow_and_a_boss_a_little() {
    let time = |kind: EnemyKind, chilled: f32| {
        let mut c = fight(&[], WeaponKind::Sword);
        let mut e = foe(kind, before(0.9));
        e.mind = Mind::WindingUp { t: 0.0 };
        e.stats.windup = 1.0;
        e.chilled = chilled;
        c.enemies.push(e);
        let mut t = 0.0;
        while matches!(c.enemies[0].mind, Mind::WindingUp { .. }) {
            go(&mut c, Controls::default(), DT);
            t += DT;
        }
        t
    };
    for (kind, slow) in [
        (EnemyKind::Skeleton, CHILL),
        (EnemyKind::TombGuardian, CHILL_BOSS),
    ] {
        let (warm, cold) = (time(kind, 0.0), time(kind, 10.0));
        assert!((cold * (1.0 - slow) - warm).abs() < 3.0 * DT, "{kind:?}");
    }
}

#[test]
fn what_would_kill_is_survived_once_and_then_not_for_a_while() {
    let mut f = fight(&["last-stand"], WeaponKind::Sword).fighter;
    let mut events = Vec::new();
    f.receive(1.0e4, NORTH, NORTH, &mut events);
    assert_eq!(f.health, 1.0);
    nearly(f.knack.ward, 0.2 * f.max_health);
    assert_eq!(told(&events, "last-stand"), 1);
    f.receive(1.0e4, NORTH, NORTH, &mut events);
    assert!(f.is_dead());
    // Its wait outlasts a fall and a change of gear.
    f.rise();
    f.take_rules(training::rules_of("last-stand"));
    assert!(f.knack.rules[0].wait > 80.0);
}

#[test]
fn nothing_a_rule_does_sets_off_another() {
    // Three in a row, chilled and all but dead: the first is slain, and
    // the burst of it slays the second, which does not burst in its turn.
    let mut c = fight(&["shatter", "butcher"], WeaponKind::Sword);
    c.fighter.health = 100.0;
    for tiles in [0.9, 2.3, 3.7] {
        let mut e = foe(EnemyKind::Skeleton, before(tiles));
        (e.health, e.chilled) = (1.0, 100.0);
        let bled = c
            .fighter
            .lace(&mut e, Lasting::Bleed, 1, 1.0e-3, &mut Vec::new());
        assert!(bled);
        c.enemies.push(e);
    }
    let events = go(&mut c, Controls::tap(true), 0.6);
    let alive = c.enemies.iter().filter(|e| e.is_alive()).count();
    assert_eq!(alive, 1);
    assert_eq!(told(&events, "shatter"), 1);
    // One kill by the player's own hand, so one mending.
    assert_eq!(told(&events, "butcher"), 1);
}

#[test]
fn a_mark_left_by_a_rule_is_the_only_one() {
    let mut c = fight(&["quarry"], WeaponKind::Bow);
    let mut marked = foe(EnemyKind::Skeleton, HERE + Vec2::X * 4.0);
    marked.marked = 8.0;
    c.enemies.push(marked);
    let mut big = foe(EnemyKind::Skeleton, before(3.0));
    big.elite = true;
    c.enemies.push(big);
    let events = go(&mut c, Controls::tap(true), 1.5);
    assert_eq!(told(&events, "quarry"), 1);
    assert!(!c.enemies[0].is_marked() && c.enemies[1].is_marked());
}

#[test]
fn a_rule_waits_as_long_as_it_says() {
    let mut f = fight(&["hard-knocks"], WeaponKind::Sword).fighter;
    f.learn([Some(Skill::Whirl), None]);
    (f.cooldowns[0], f.cooldown_lengths[0]) = (8.0, 8.0);
    let mut events = Vec::new();
    f.receive(1.0, NORTH, NORTH, &mut events);
    f.receive(1.0, NORTH, NORTH, &mut events);
    nearly(f.cooldowns[0], 7.0);
    f.tick_knack(1.0 + DT);
    f.receive(1.0, NORTH, NORTH, &mut events);
    nearly(f.cooldowns[0], 6.0);
    assert_eq!(told(&events, "hard-knocks"), 2);
}
