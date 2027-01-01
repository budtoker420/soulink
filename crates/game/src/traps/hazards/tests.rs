use super::{
    super::tests::{DT, PASSAGE, PLAIN, ROOM, come, count, fight, hands, passage, play, room},
    super::tests::{springs, stood, tick, wait, world_on},
    *,
};
use crate::{
    allies::test_support::raise,
    combat::{BLAZE_BEAT, Blaze, Controls, PLAYER_MAX_HEALTH},
    poison::Ails,
    run::Run,
    world::{Phase, World},
};

/// The middle of the room's plate, and a place well off it.
const ON: Vec2 = Vec2::new(6.5, 4.5);
const AWAY: Vec2 = Vec2::new(1.5, 6.8);

/// The fight on `floor`, whose traps are all of `kind`.
fn rigged(floor: &Floor, kind: TrapKind) -> Combat {
    let mut c = fight(floor);
    for trap in &mut c.traps {
        trap.kind = kind;
    }
    c
}

/// Fire on the floor at `pos`.
fn blaze(pos: Vec2) -> Blaze {
    Blaze {
        kind: EnemyKind::Imp,
        pos,
        radius: 0.5,
        lasts: 3.0,
        left: 3.0,
        burn: 0.0,
        beat: BLAZE_BEAT,
    }
}

fn lit(events: &[Event]) -> usize {
    count(events, |e| matches!(e, Event::GasLit { .. }))
}

fn lost(c: &Combat) -> f32 {
    PLAYER_MAX_HEALTH - c.fighter.health
}

// ----- which is which ----------------------------------------------------------

#[test]
fn what_a_trap_is_goes_by_the_run_the_floor_and_its_place() {
    let mut seen = [[0u32; 4]; 4];
    for seed in 0..60 {
        for depth in 1..=20 {
            let floor = Run::at_depth(seed, depth).generate_floor();
            let traps = lay(&floor, seed);
            assert_eq!(traps, lay(&floor, seed), "always the same");
            // Nor does it matter what other traps there are.
            let mut alone = floor.clone();
            alone.traps.reverse();
            alone.traps.truncate(1);
            assert_eq!(traps.last().copied(), lay(&alone, seed).first().copied());
            for trap in traps {
                if depth == 1 {
                    let first = [TrapKind::Darts, TrapKind::Spikes];
                    assert!(first.contains(&trap.kind), "{seed} {trap:?}");
                }
                if trap.kind == TrapKind::Flame {
                    let off = trap.mouth().distance(trap.slab());
                    assert!(off <= FLAME_NEAR as f32, "{seed} {depth} {off}");
                }
                seen[Stratum::at(depth) as usize][trap.kind as usize] += 1;
            }
        }
    }
    let share = |s: Stratum, kinds: &[TrapKind]| {
        let row = seen[s as usize];
        let of: u32 = kinds.iter().map(|&k| row[k as usize]).sum();
        of as f32 / row.iter().sum::<u32>() as f32
    };
    use TrapKind::{Darts, Flame, Gas, Spikes};
    assert!(share(Stratum::Cellars, &[Darts, Spikes]) > 0.85);
    assert!(share(Stratum::Crypt, &[Darts, Spikes]) > 0.7);
    assert!(share(Stratum::Crypt, &[Gas]) > 0.1);
    assert!(share(Stratum::Caves, &[Spikes, Gas]) > 0.7);
    assert!(share(Stratum::BurningDeep, &[Flame, Gas]) > 0.65);
    for kind in [Flame, Gas] {
        for s in [Stratum::Cellars, Stratum::Crypt, Stratum::Caves] {
            let deep = share(Stratum::BurningDeep, &[kind]);
            assert!(deep > 0.9 * share(s, &[kind]), "{kind:?} {s:?}");
        }
    }
}

#[test]
fn a_run_s_fight_has_the_same_traps_each_time_it_is_made() {
    let floor = Run::at_depth(5, 17).generate_floor();
    assert!(!floor.traps.is_empty());
    let (mut a, mut b) = (Combat::new(), Combat::new());
    a.populate(&floor, 5);
    b.populate(&floor, 5);
    assert_eq!(a.traps, b.traps);
    assert_eq!(a.traps, lay(&floor, 5));
}

// ----- all of them -------------------------------------------------------------

#[test]
fn each_goes_off_once_for_a_step_and_is_armed_again_as_any_plate_is() {
    let floor = room();
    for kind in TrapKind::ALL {
        let mut c = rigged(&floor, kind);
        c.fighter.max_health = 1.0e6;
        c.fighter.health = 1.0e6;
        let went = |events: &[Event]| {
            count(events, |e| {
                matches!(
                    e,
                    Event::DartLoosed { .. }
                        | Event::SpikesUp { .. }
                        | Event::JetLit { .. }
                        | Event::GasVented { .. }
                )
            })
        };
        let once = if kind == TrapKind::Darts { 3 } else { 1 };
        // Nothing before its time.
        let events = wait(&mut c, &floor, ON, SPIKES_AFTER - DT);
        assert_eq!((springs(&events), went(&events)), (1, 0), "{kind:?}");
        assert_eq!(c.fighter.health, 1.0e6);
        let events = wait(&mut c, &floor, ON, 12.0);
        assert_eq!((springs(&events), went(&events)), (0, once), "{kind:?}");
        wait(&mut c, &floor, AWAY, REARM + DT);
        assert!(c.traps[0].is_armed(), "{kind:?}");
        // One with a body on it from before anybody came does nothing.
        let mut c = rigged(&floor, kind);
        c.traps[0].plate = Plate::Fresh;
        c.enemies.push(stood(EnemyKind::Brute, ON));
        let events = wait(&mut c, &floor, AWAY, 3.0);
        assert_eq!((springs(&events), went(&events)), (0, 0), "{kind:?}");
        assert_eq!((c.traps[0].spikes_up(), c.traps[0].jet()), (0.0, None));
        assert_eq!(c.traps[0].sunk(), 1.0);
    }
}

#[test]
fn an_enemy_after_the_player_in_a_passage_is_hurt_by_whichever_it_is() {
    let mut floor = passage();
    floor.depth = 2;
    for trap in TrapKind::ALL {
        // A Brute charges, and is through fire or gas before it comes.
        let brute = matches!(trap, TrapKind::Darts | TrapKind::Spikes);
        for kind in PLAIN.into_iter().chain(brute.then_some(EnemyKind::Brute)) {
            // From here and there, so that it comes to the edge of the slab
            // at every part of a tick.
            for from in [3.0, 3.008, 3.015, 3.023, 3.03] {
                let mut c = rigged(&floor, trap);
                let mut e = Enemy::new(kind, false, 2, Vec2::new(from, 1.5));
                e.mind = Mind::Chasing;
                let whole = e.health;
                c.enemies.push(e);
                c.fighter.health = 1.0e6;
                let events = wait(&mut c, &floor, Vec2::new(11.5, 1.5), 6.0);
                assert_eq!(springs(&events), 1, "{trap:?} {kind:?}");
                let took = whole - c.enemies.first().map_or(0.0, |e| e.health);
                assert!(took >= 0.4 * c.traps[0].damage, "{trap:?} {kind:?} {took}");
            }
        }
    }
}

#[test]
fn a_player_who_runs_is_off_the_spikes_in_time_and_one_who_walks_is_not() {
    let floor = passage();
    for (speed, hurt) in [(player::RUN_SPEED, false), (player::WALK_SPEED, true)] {
        for part in 0..8 {
            let mut c = rigged(&floor, TrapKind::Spikes);
            let mut events = Vec::new();
            let mut me = Vec2::new(5.0 + 0.005 * part as f32, 1.5);
            for _ in 0..100 {
                me.x += speed * DT;
                events.extend(tick(&mut c, &floor, me, Vec2::X));
            }
            assert_eq!((springs(&events), lost(&c) > 0.0), (1, hurt), "{part}");
        }
    }
}

#[test]
fn an_enemy_goes_round_every_kind_in_a_room() {
    // The plate says nothing of what is under it to them either.
    let (events, _) = come(
        &room(),
        EnemyKind::Skeleton,
        Vec2::new(11.5, 4.5),
        Vec2::new(2.5, 4.5),
    );
    assert_eq!(springs(&events), 0);
}

// ----- spikes ------------------------------------------------------------------

#[test]
fn spikes_hurt_everyone_on_the_slab_once() {
    let floor = room();
    let full = SPIKE_DARTS * dart_damage(1);
    let mut c = rigged(&floor, TrapKind::Spikes);
    let events = wait(&mut c, &floor, ON, 3.0);
    let hit = Event::PlayerHit { damage: full };
    assert_eq!(count(&events, |e| *e == hit), 1);
    assert!((lost(&c) - full).abs() < 3.0, "{}", lost(&c));

    // Whoever overlaps it, and nobody else.
    let mut c = rigged(&floor, TrapKind::Spikes);
    let at = |x: f32| ON + Vec2::new(x, 0.0);
    for (kind, x) in [
        (EnemyKind::Brute, 0.0),
        (EnemyKind::Skeleton, PLATE_HALF + 0.24),
        (EnemyKind::Skeleton, -PLATE_HALF - 0.28),
    ] {
        c.enemies.push(stood(kind, at(x)));
    }
    raise(&mut c, EnemyKind::Brute, ON + Vec2::Y * 0.5, 60.0);
    c.crew.allies[0].body.mind = Mind::Recovering { t: -600.0 };
    let ally = c.crew.allies[0].body.health;
    c.traps[0].spring();
    // Kept where they were put, one on another as they are.
    let mut events = Vec::new();
    c.go_off(&floor, &c.traps[0].clone(), 1, (AWAY, Vec2::X), &mut events);
    let took: Vec<f32> = (c.enemies.iter())
        .map(|e| e.stats.max_health - e.health)
        .collect();
    let near = |a: f32, b: f32| (a - b).abs() < 1e-3;
    assert!(near(took[0], full) && near(took[1], full) && took[2] == 0.0);
    assert!(near(ally - c.crew.allies[0].body.health, full));
    assert_eq!(c.fighter.health, PLAYER_MAX_HEALTH);
}

#[test]
fn no_guard_meets_spikes_and_a_dodge_slips_them() {
    let floor = room();
    for forward in [Vec2::X, Vec2::NEG_X, Vec2::Y] {
        let mut c = rigged(&floor, TrapKind::Spikes);
        let guard = Controls {
            guard: true,
            ..Controls::default()
        };
        hands(&mut c, &floor, ON, forward, guard, 1.0);
        assert!(lost(&c) > 3.0 * dart_damage(1), "{forward}");
    }
    let mut c = rigged(&floor, TrapKind::Spikes);
    wait(&mut c, &floor, ON, SPIKES_AFTER - 2.0 * DT);
    let dodge = Controls {
        dodge: true,
        move_dir: Vec2::X,
        ..Controls::default()
    };
    hands(&mut c, &floor, ON, Vec2::X, dodge, 3.0 * DT);
    assert!(lost(&c) == 0.0 && c.traps[0].spikes_up() == 1.0);
}

#[test]
fn a_brute_over_spikes_is_hurt_as_by_its_own_blow_and_reels() {
    let floor = room();
    for depth in [3, 13] {
        let mut c = rigged(&floor, TrapKind::Spikes);
        c.traps[0].damage = dart_damage(depth);
        let mut brute = Enemy::new(EnemyKind::Brute, false, depth, ON);
        brute.mind = Mind::Recovering { t: -600.0 };
        let (whole, blow) = (brute.health, brute.stats.damage);
        c.enemies.push(brute);
        let events = wait(&mut c, &floor, AWAY, LOOSE_AFTER + 2.0 * DT);
        let took = whole - c.enemies[0].health;
        assert!((0.9..1.3).contains(&(took / blow)), "{took} {blow}");
        assert!(c.enemies[0].is_staggered());
        let reels = |e: &Event| matches!(e, Event::EnemyStaggered { .. });
        assert_eq!(count(&events, reels), 1);
    }
}

#[test]
fn a_brute_s_charge_over_spikes_ends_on_them() {
    // The one way it goes over a plate with room to go round.
    let floor = room();
    let mut c = rigged(&floor, TrapKind::Spikes);
    let mut brute = Enemy::new(EnemyKind::Brute, false, 1, Vec2::new(3.0, 4.5));
    brute.mind = Mind::Chasing;
    c.enemies.push(brute);
    let events = wait(&mut c, &floor, Vec2::new(11.0, 4.5), 2.5);
    assert_eq!(springs(&events), 1);
    let brute = &c.enemies[0];
    let took = brute.stats.max_health - brute.health;
    assert!(
        (took - SPIKE_DARTS * c.traps[0].damage).abs() < 1e-3,
        "{took}"
    );
    assert!((brute.pos.x - ON.x).abs() < 1.0, "{}", brute.pos);
    assert_eq!(c.fighter.health, PLAYER_MAX_HEALTH, "it never got there");
}

#[test]
fn spikes_come_up_as_they_strike_stand_and_go_down() {
    let mut trap = Trap::new(ROOM, TrapKind::Spikes, 1);
    assert_eq!(trap.spikes_up(), 0.0);
    let mut at = |t: f32| {
        trap.plate = Plate::Sprung {
            t,
            loosed: 0,
            clear: 0.0,
        };
        trap.spikes_up()
    };
    assert_eq!((at(0.1), at(SPIKES_AFTER), at(0.8)), (0.0, 1.0, 1.0));
    let (rising, falling) = (at(SPIKES_AFTER - 0.04), at(SPIKES_AFTER + 0.9));
    assert!((0.3..0.7).contains(&rising) && (0.1..0.9).contains(&falling));
    assert_eq!(at(1.5), 0.0);
    const { assert!(1.5 < REARM) };
    // Of no other kind.
    trap.kind = TrapKind::Gas;
    assert_eq!((trap.spikes_up(), trap.jet()), (0.0, None));
}

// ----- the jet -----------------------------------------------------------------

#[test]
fn a_jet_burns_everyone_in_the_strip_and_nobody_out_of_it() {
    let floor = room();
    let beat = JET_DARTS * dart_damage(1);
    let mut c = rigged(&floor, TrapKind::Flame);
    let events = wait(&mut c, &floor, ON, 3.0);
    let burned = |e: &Event| matches!(e, Event::Burned { .. });
    assert_eq!(count(&events, burned), JET_BEATS as usize);
    let all = JET_BEATS as f32 * beat;
    assert!((lost(&c) - all).abs() < 3.0, "{} {all}", lost(&c));

    // From the wall to a tile past the plate, no further and not beside it.
    let reach = c.traps[0].jet_reach(&floor, &c);
    assert!(
        (reach - (5.5 + PLATE_HALF + JET_PAST)).abs() < 0.06,
        "{reach}"
    );
    let mut c = rigged(&floor, TrapKind::Flame);
    for (x, y) in [(1.5, 4.5), (7.6, 4.5), (8.4, 4.5), (4.5, 5.1)] {
        c.enemies.push(stood(EnemyKind::Skeleton, Vec2::new(x, y)));
    }
    c.enemies.push(stood(EnemyKind::Imp, Vec2::new(5.5, 4.5)));
    raise(&mut c, EnemyKind::Brute, Vec2::new(3.5, 4.5), 60.0);
    c.crew.allies[0].body.mind = Mind::Recovering { t: -600.0 };
    let ally = c.crew.allies[0].body.health;
    c.traps[0].spring();
    wait(&mut c, &floor, AWAY, LOOSE_AFTER + DT);
    let took: Vec<f32> = (c.enemies.iter())
        .map(|e| e.stats.max_health - e.health)
        .collect();
    let near = |a: f32, b: f32| (a - b).abs() < 1e-3;
    assert!(near(took[0], beat) && near(took[1], beat), "{took:?}");
    assert_eq!(took[2..], [0.0; 3], "past it, beside it, and made of fire");
    assert!(near(ally - c.crew.allies[0].body.health, beat));
}

#[test]
fn no_guard_meets_a_jet_and_a_dodge_slips_a_beat_of_it() {
    let floor = room();
    let mut c = rigged(&floor, TrapKind::Flame);
    let guard = Controls {
        guard: true,
        ..Controls::default()
    };
    let events = hands(&mut c, &floor, ON, Vec2::NEG_X, guard, 3.0);
    let burned = |e: &Event| matches!(e, Event::Burned { .. });
    assert_eq!(count(&events, burned), JET_BEATS as usize);
    let blocked = |e: &Event| matches!(e, Event::Blocked { .. } | Event::Parried);
    assert_eq!(count(&events, blocked), 0);
    let mut c = rigged(&floor, TrapKind::Flame);
    wait(&mut c, &floor, ON, LOOSE_AFTER - 2.0 * DT);
    let dodge = Controls {
        dodge: true,
        move_dir: Vec2::X,
        ..Controls::default()
    };
    hands(&mut c, &floor, ON, Vec2::X, dodge, 3.0 * DT);
    assert_eq!(lost(&c), 0.0);
}

#[test]
fn a_jet_stops_at_a_wall_a_shut_door_and_a_chest() {
    use dungeon::{Spawn, SpawnKind};
    let mut floor = room();
    floor.spawns.push(Spawn {
        x: 4,
        y: 4,
        kind: SpawnKind::Chest,
    });
    let c = rigged(&floor, TrapKind::Flame);
    let reach = c.traps[0].jet_reach(&floor, &c);
    assert!((2.5..3.5).contains(&reach), "{reach}");
    // A wall just past the plate, whichever way it throws.
    for (dir, slit, plate) in [
        ((1, 0), (0, 4), (12, 4)),
        ((-1, 0), (13, 4), (1, 4)),
        ((0, 1), (6, 0), (6, 7)),
        ((0, -1), (6, 8), (6, 1)),
    ] {
        let mut floor = room();
        floor.traps[0] = DartTrap {
            plate,
            slit,
            dir,
            against: (0, 0),
        };
        let c = rigged(&floor, TrapKind::Flame);
        let trap = &c.traps[0];
        let reach = trap.jet_reach(&floor, &c);
        let room = trap.mouth().distance(trap.slab()) + 0.5;
        assert!(reach < room + 0.01 && reach > room - 0.15, "{reach} {room}");
        // And everyone before it is in the fire, at the wall as well.
        let mut c = rigged(&floor, TrapKind::Flame);
        let (at, next) = (trap.slab(), trap.mouth() + trap.dir() * 0.4);
        for me in [at, next] {
            c.traps[0].spring();
            c.fighter.health = PLAYER_MAX_HEALTH;
            wait(&mut c, &floor, me, LOOSE_AFTER + DT);
            assert!(lost(&c) > 0.0, "{dir:?} {me}");
        }
    }
}

#[test]
fn a_jet_is_told_of_once_and_swells_and_dies_away() {
    let floor = room();
    let mut c = rigged(&floor, TrapKind::Flame);
    c.traps[0].spring();
    let (mut strongest, mut lasted, mut told) = (0.0f32, 0.0, 0);
    for _ in 0..180 {
        let events = tick(&mut c, &floor, AWAY, Vec2::X);
        let (pos, dir) = (Vec2::new(1.0, 4.5), Vec2::X);
        told += count(&events, |e| *e == Event::JetLit { pos, dir });
        if let Some(strength) = c.traps[0].jet() {
            strongest = strongest.max(strength);
            lasted += DT;
        }
    }
    assert_eq!((told, strongest), (1, 1.0));
    assert!((lasted - JET_LASTS).abs() < 3.0 * DT, "{lasted}");
}

// ----- gas ---------------------------------------------------------------------

#[test]
fn gas_poisons_everyone_in_it_and_goes_on_working_in_them() {
    let floor = room();
    let mut c = rigged(&floor, TrapKind::Gas);
    let near = |x: f32, y: f32| ON + Vec2::new(x, y);
    c.enemies.push(stood(EnemyKind::Brute, near(1.2, 0.0)));
    c.enemies.push(stood(EnemyKind::Brute, near(2.1, 0.0)));
    raise(&mut c, EnemyKind::Brute, near(0.0, -1.2), 60.0);
    c.crew.allies[0].body.mind = Mind::Recovering { t: -600.0 };
    let events = wait(&mut c, &floor, ON, LOOSE_AFTER + 2.0 * DT);
    let pos = ON;
    assert_eq!(count(&events, |e| *e == Event::GasVented { pos }), 1);
    let on = |ails: &Ails| ails.get(Lasting::Poison).map(|on| on.strength);
    let dose = GAS_DARTS * dart_damage(1);
    assert_eq!(on(&c.enemies[0].ails), Some(dose));
    assert_eq!(on(&c.enemies[1].ails), None, "out of it");
    assert_eq!(on(&c.crew.allies[0].body.ails), Some(dose));
    assert_eq!(on(&c.fighter.ails), Some(dose));
    // Out of it at once, a dose runs its three seconds and is over.
    let events = wait(&mut c, &floor, AWAY, 4.0);
    let choked = |e: &Event| matches!(e, Event::Choked { .. });
    assert_eq!(count(&events, choked), 6);
    assert!((1.0..3.1 * dose).contains(&lost(&c)), "{}", lost(&c));
    assert_eq!(on(&c.fighter.ails), None);
    // Those who stayed have had all it can give them, and it is gone.
    assert!(c.enemies[0].health < c.enemies[0].stats.max_health);
    assert!(on(&c.enemies[0].ails).unwrap() > 4.9 * dose);
    let body = &c.crew.allies[0].body;
    assert!(body.health < body.stats.max_health);
    wait(&mut c, &floor, AWAY, GAS_LASTS - 3.0);
    assert!(c.clouds.is_empty());
    assert_eq!(c.enemies[1].health, c.enemies[1].stats.max_health);
}

#[test]
fn gas_hangs_only_where_there_is_a_clear_line_from_the_vent() {
    let mut floor = Floor::from_ascii(&[
        "##############",
        "#@...........#",
        "##############",
        "#............#",
        "##############",
    ]);
    floor.traps.push(PASSAGE);
    let mut c = rigged(&floor, TrapKind::Gas);
    c.enemies
        .push(stood(EnemyKind::Brute, Vec2::new(6.5, 3.45)));
    c.traps[0].spring();
    wait(&mut c, &floor, Vec2::new(1.5, 1.5), 2.0);
    let vent = c.clouds[0];
    let gap = vent.pos.distance(c.enemies[0].pos) - c.enemies[0].stats.radius;
    assert!(gap > vent.radius || c.enemies[0].ails == Ails::default());
    assert!(vent.holds(&floor, Vec2::new(7.5, 1.5), 0.2));
    assert!(!vent.holds(&floor, Vec2::new(6.5, 3.1), 0.4));
}

#[test]
fn gas_does_nothing_to_a_boss_beyond_harm() {
    let floor = room();
    let mut c = rigged(&floor, TrapKind::Gas);
    let mut boss = stood(EnemyKind::Lord, ON);
    boss.warded = true;
    c.enemies.push(boss);
    let mut events = Vec::new();
    c.go_off(&floor, &c.traps[0].clone(), 1, (AWAY, Vec2::X), &mut events);
    c.tick_gas(&floor, (AWAY, Vec2::X), DT, &mut events);
    assert_eq!(c.enemies[0].ails, Ails::default());
}

#[test]
fn gas_goes_up_once_over_everyone_in_it_when_a_jet_or_burning_floor_reaches_it() {
    let mut floor = room();
    // A second plate beside the first, whose nozzle looks along the next row.
    floor.traps.push(DartTrap {
        plate: (4, 5),
        slit: (0, 5),
        ..ROOM
    });
    for by_jet in [true, false] {
        let mut c = rigged(&floor, TrapKind::Gas);
        c.traps[1].kind = TrapKind::Flame;
        let at = ON + Vec2::new(0.0, -1.2);
        c.enemies.push(stood(EnemyKind::Brute, at));
        raise(&mut c, EnemyKind::Brute, ON + Vec2::new(1.3, 0.0), 60.0);
        c.crew.allies[0].body.mind = Mind::Recovering { t: -600.0 };
        c.traps[0].spring();
        let me = ON + Vec2::new(0.9, 1.3);
        let events = wait(&mut c, &floor, me, 1.0);
        assert_eq!((c.clouds.len(), lit(&events)), (1, 0), "no fire, no blast");
        let (mine, its) = (c.fighter.health, c.enemies[0].health);
        let ally = c.crew.allies[0].body.health;
        if by_jet {
            c.traps[1].spring();
        } else {
            c.blazes.push(blaze(Vec2::new(4.6, 4.5)));
        }
        let events = wait(&mut c, &floor, me, LOOSE_AFTER + 2.0 * DT);
        let radius = GAS_RADIUS;
        assert_eq!(
            count(&events, |e| *e == Event::GasLit { pos: ON, radius }),
            1
        );
        assert!(c.clouds.is_empty());
        let blast = BLAST_DARTS * dart_damage(1);
        for took in [
            mine - c.fighter.health,
            its - c.enemies[0].health,
            ally - c.crew.allies[0].body.health,
        ] {
            assert!((blast..1.5 * blast).contains(&took), "{took} {blast}");
        }
        let events = wait(&mut c, &floor, me, 1.0);
        assert_eq!(lit(&events), 0, "gone");
    }
}

#[test]
fn a_drake_s_breath_and_a_gob_of_fire_set_gas_off() {
    let floor = room();
    let vented = || {
        let mut c = rigged(&floor, TrapKind::Gas);
        c.go_off(
            &floor,
            &c.traps[0].clone(),
            1,
            (AWAY, Vec2::X),
            &mut Vec::new(),
        );
        c
    };
    let mut c = vented();
    let mut drake = Enemy::new(EnemyKind::CinderDrake, false, 1, Vec2::new(10.0, 4.5));
    drake.face(Vec2::NEG_X);
    drake.mind = Mind::Breathing { t: 0.0 };
    c.enemies.push(drake);
    let events = wait(&mut c, &floor, AWAY, 0.5);
    assert_eq!(lit(&events), 1);

    let mut c = vented();
    c.lobs.push(crate::combat::Lobbed {
        kind: EnemyKind::Imp,
        elite: false,
        from: Vec2::new(11.0, 4.5),
        to: ON + Vec2::X * 2.0,
        flight: 0.2,
        t: 0.0,
        radius: 0.75,
        damage: 1.0,
        burn: 1.0,
        lasts: 2.0,
    });
    assert_eq!(lit(&wait(&mut c, &floor, AWAY, 0.15)), 0);
    assert_eq!(lit(&wait(&mut c, &floor, AWAY, 0.2)), 1);
}

// ----- in a running game -------------------------------------------------------

/// The room, its plate stood on by a rat of a breath of health, or by the
/// player with one.
fn sprung_by(kind: TrapKind, player: bool) -> World {
    let mut world = world_on(room(), AWAY);
    world.combat.traps[0].kind = kind;
    if player {
        world.combat.fighter.health = 1.0;
        world.player.pos = ON;
    } else {
        let mut rat = stood(EnemyKind::Rat, ON);
        rat.health = 1.0;
        world.combat.enemies.push(rat);
    }
    world
}

#[test]
fn a_kill_by_any_of_them_is_the_player_s() {
    for kind in TrapKind::ALL {
        let mut world = sprung_by(kind, false);
        let (xp, kills) = (world.character.xp, world.kills);
        play(&mut world, 2.5);
        assert_eq!(world.kills, kills + 1, "{kind:?}");
        assert!(world.character.xp > xp, "{kind:?}");
    }
}

#[test]
fn a_death_by_any_of_them_is_named() {
    for (kind, name) in [
        (TrapKind::Darts, "Dart trap"),
        (TrapKind::Spikes, "Spike trap"),
        (TrapKind::Flame, "Flame jet"),
        (TrapKind::Gas, "Gas vent"),
    ] {
        let mut world = sprung_by(kind, true);
        play(&mut world, 2.5);
        assert!(matches!(world.phase, Phase::Dead { .. }), "{kind:?}");
        let slayer = world.combat.fighter.slain_by.expect("a trap");
        assert_eq!(slayer.to_string(), name);
    }
    // And by gas going up.
    let floor = room();
    let mut c = rigged(&floor, TrapKind::Gas);
    c.fighter.health = 10.0;
    c.traps[0].spring();
    c.blazes.push(blaze(ON - Vec2::X));
    wait(&mut c, &floor, ON + Vec2::X, 0.5);
    assert!(c.fighter.is_dead());
    assert_eq!(c.fighter.slain_by, Some(Slayer::GasVent));
}

#[test]
fn no_gas_follows_anyone_off_the_floor() {
    let gassed = || {
        let mut world = world_on(room(), AWAY);
        world.combat.traps[0].kind = TrapKind::Gas;
        world.player.pos = ON;
        play(&mut world, 1.0);
        assert!(world.combat.clouds.len() == 1 && world.combat.fighter.ails != Ails::default());
        world
    };
    let clean = |world: &World| {
        world.combat.clouds.is_empty() && world.combat.fighter.ails == Ails::default()
    };
    let mut world = gassed();
    world.set_floor(room());
    assert!(clean(&world));
    let mut world = gassed();
    world.combat.stand_down();
    assert!(clean(&world));
    let mut world = gassed();
    world.visit_town();
    assert!(clean(&world));
}

#[test]
fn a_picture_can_be_of_any_kind() {
    for kind in TrapKind::ALL {
        let mut bare = room();
        bare.traps.clear();
        let mut world = world_on(bare, Vec2::new(2.5, 4.5));
        assert!(world.picture_trap(Some(kind)));
        assert_eq!(world.combat.traps[0].kind, kind);
        play(&mut world, 0.45);
        let c = &world.combat;
        let shown = match kind {
            TrapKind::Darts => !c.shots.is_empty(),
            TrapKind::Spikes => c.traps[0].spikes_up() == 1.0,
            TrapKind::Flame => c.traps[0].jet().is_some(),
            TrapKind::Gas => c.clouds.len() == 1,
        };
        assert!(shown, "{kind:?}");
    }
}
