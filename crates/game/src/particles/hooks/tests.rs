use engine::{InputState, KeyCode, Scene};

use super::*;
use crate::particles::stains::Stain;
use crate::{
    actors::{FlashKind, ModelSet},
    combat::{Enemy, Mind, Wound},
    grid::AsciiGrid,
    items::Class,
    player::{EYE_HEIGHT, Player},
    run::Run,
    sigils::Sigil,
};

const DT: f32 = 1.0 / 60.0;

fn room() -> AsciiGrid {
    AsciiGrid::new(&[
        "#######", "#.....#", "#.....#", "#.....#", "#.....#", "#.....#", "#######",
    ])
}

/// A swordsman in the middle of [`room`], looking north.
fn me() -> Me {
    Me {
        pos: Vec2::new(3.5, 3.5),
        eyes: EYE_HEIGHT,
        forward: Vec2::NEG_Y,
        health: 100.0,
        steel: Some(0.9),
        rings: true,
        bow: false,
    }
}

/// What `events` ask for, seen by `me`.
fn seen_by(me: &Me, events: &[Event]) -> Particles {
    let mut p = Particles::default();
    p.see(events, &room(), &Combat::new(), me);
    p
}

fn seen(events: &[Event]) -> Particles {
    seen_by(&me(), events)
}

/// How many flecks the asked-for bursts of `effect` come to.
fn flecks(p: &Particles, effect: Effect) -> f32 {
    p.asked
        .iter()
        .filter(|a| a.effect == effect)
        .map(|a| a.strength * effect.def().count)
        .sum()
}

/// What an enemy of `kind` a tile ahead of [`me`] sheds as a blow takes
/// `share` of its health, and its life too if `slain`.
fn struck(kind: EnemyKind, share: f32, slain: bool) -> Particles {
    let mut enemy = Enemy::new(kind, false, 1, Vec2::new(3.5, 2.5));
    enemy.wound = Some(Wound {
        dir: Vec2::NEG_Y,
        share,
    });
    if slain {
        enemy.mind = Mind::Dying { t: 0.0 };
    }
    let blow = Event::Struck {
        kind,
        pos: enemy.pos,
    };
    let mut combat = Combat::new();
    combat.enemies.push(enemy);
    let mut p = Particles::default();
    p.see(&[blow], &room(), &combat, &me());
    // The wound still showing in a tick no blow fell in draws nothing.
    let asked = p.asked.len();
    p.see(&[], &room(), &combat, &me());
    assert_eq!(p.asked.len(), asked);
    p
}

#[test]
fn flesh_bleeds_and_what_is_not_flesh_does_not() {
    let sheds = |kind: EnemyKind| kind.def().sheds;
    assert_eq!(sheds(EnemyKind::Rat), Effect::Blood);
    assert_eq!(sheds(EnemyKind::Ghoul), Effect::Blood);
    assert_eq!(sheds(EnemyKind::Gaoler), Effect::Blood);
    assert_eq!(sheds(EnemyKind::Imp), Effect::Char);
    assert_eq!(sheds(EnemyKind::Skeleton), Effect::Bone);
    assert_eq!(sheds(EnemyKind::Bloat), Effect::Ichor);
    assert_eq!(sheds(EnemyKind::TombGuardian), Effect::Chip);
    assert_eq!(sheds(EnemyKind::BoneAbbot), Effect::Wisp);
    for kind in EnemyKind::ALL {
        let p = struck(kind, 0.3, false);
        assert!(flecks(&p, sheds(kind)) > 0.0, "{kind:?}");
        assert!(p.asked.iter().all(|a| a.effect == sheds(kind)), "{kind:?}");
    }
}

#[test]
fn a_gob_of_fire_bursts_over_what_it_sets_alight_and_no_further() {
    let radius = EnemyKind::Imp.lob().unwrap().radius;
    let pos = Vec2::new(3.5, 2.5);
    let p = seen(&[Event::LobLanded {
        kind: EnemyKind::Imp,
        pos,
        radius,
    }]);
    let (hot, black) = (flecks(&p, Effect::Cinder), flecks(&p, Effect::Char));
    assert!((8.0..30.0).contains(&hot), "{hot}");
    assert!((20.0..60.0).contains(&black), "{black}");
    for ask in &p.asked {
        let off = Vec2::new(ask.pos.x, ask.pos.z).distance(pos);
        assert!(off < 0.8 * radius && ask.pos.y < 0.15, "{:?}", ask.pos);
    }
    // The char lies about as long as the floor burns.
    let crate::particles::Landing::Lies { seconds, .. } = Effect::Char.def().landing else {
        panic!("char lies where it falls");
    };
    assert!((seconds - EnemyKind::Imp.lob().unwrap().lasts).abs() < 1.0);
    // And whoever stands in it sees a few sparks go up, low.
    let burned = seen(&[Event::Burned { damage: 4.0 }]);
    assert!((1.0..6.0).contains(&flecks(&burned, Effect::Cinder)));
    assert!(burned.asked[0].pos.y < LOW);
}

#[test]
fn a_worse_blow_draws_more_along_it_and_a_kill_the_most() {
    let kind = EnemyKind::Ghoul;
    let of = |share, slain| flecks(&struck(kind, share, slain), Effect::Blood);
    let (light, heavy, kill) = (of(0.1, false), of(0.9, false), of(0.9, true));
    assert!(light < heavy && heavy < kill, "{light} {heavy} {kill}");
    // Plainly more, and still no cloud to hide the next one behind.
    assert!(kill > 1.8 * heavy && kill < 56.0, "{heavy} {kill}");
    // A blow that took nothing draws nothing.
    assert_eq!(of(0.0, false), 0.0);
    // Thrown the way the blow went, at the height of the body.
    let p = struck(kind, 0.9, true);
    let ask = &p.asked[0];
    assert!(ask.dir.z < -0.5 && ask.dir.y > 0.0, "{:?}", ask.dir);
    assert!((0.3..0.8).contains(&ask.pos.y), "{}", ask.pos.y);
}

#[test]
fn a_shield_sheds_a_few_chips_towards_who_struck_it_and_more_as_it_gives() {
    let kind = EnemyKind::Wight;
    // A tile north of the player, who strikes it from the south.
    let pos = Vec2::new(3.5, 2.5);
    let (turned, broken) = (
        seen(&[Event::EnemyGuarded { kind, pos }]),
        seen(&[Event::EnemyGuardBroken { kind, pos }]),
    );
    for effect in [Effect::Splinter, Effect::Spark] {
        let (few, more) = (flecks(&turned, effect), flecks(&broken, effect));
        assert!(
            (1.0..5.0).contains(&few) && more > 2.0 * few,
            "{few} {more}"
        );
        assert!(more < 14.0, "{more}");
    }
    // Off the front of it, back the way the blow came: never a drop of what
    // is behind it.
    for ask in &turned.asked {
        assert!(ask.pos.z > pos.y + 0.2 && ask.dir.z > 0.5, "{ask:?}");
        assert!((0.4..0.8).contains(&ask.pos.y));
    }
    assert_eq!(flecks(&broken, kind.def().sheds), 0.0);
}

#[test]
fn the_player_s_own_blood_is_a_little_and_low() {
    let hurt = |damage| seen(&[Event::PlayerHit { damage }]);
    let (scratch, blow) = (hurt(4.0), hurt(60.0));
    let of = |p: &Particles| flecks(p, Effect::Blood);
    assert!(of(&scratch) > 0.0 && of(&scratch) < of(&blow));
    assert!(of(&blow) < 17.0, "{}", of(&blow));
    // Well under the middle of the view, ahead of the player.
    let at = blow.asked[0].pos;
    assert!(EYE_HEIGHT - at.y >= 0.6 * BEFORE && at.z < 3.5);
    assert!(hurt(0.0).asked.is_empty());
}

#[test]
fn steel_sparks_on_a_guard_and_on_a_wall_and_bare_hands_do_not() {
    let sparks = |me: &Me, event| flecks(&seen_by(me, &[event]), Effect::Spark);
    let fists = Me {
        steel: None,
        rings: false,
        ..me()
    };
    let block = Event::Blocked { damage: 1.0 };
    assert!(sparks(&me(), block) > 0.0);
    // A parry rings out more.
    assert!(sparks(&me(), Event::Parried) > sparks(&me(), block));
    assert_eq!(sparks(&fists, block), 0.0);
    // A miss in the open strikes nothing; one with a wall in reach does.
    assert_eq!(sparks(&me(), Event::SwingMissed), 0.0);
    let at_wall = || Me {
        pos: Vec2::new(3.5, 1.5),
        ..me()
    };
    assert!(sparks(&at_wall(), Event::SwingMissed) > 0.0);
    let p = seen_by(&at_wall(), &[Event::SwingMissed]);
    // On the near side of the stone, where it can be seen.
    assert!((1.0..1.1).contains(&p.asked[0].pos.z), "{:?}", p.asked[0]);
    let fists = Me {
        pos: Vec2::new(3.5, 1.5),
        ..fists
    };
    assert_eq!(sparks(&fists, Event::SwingMissed), 0.0);
    // A whirl goes by the wall.
    let whirl = [
        Event::SkillLanded {
            skill: Skill::Whirl,
            pos: Vec2::new(3.5, 1.5),
        },
        Event::SwingMissed,
    ];
    assert!(seen_by(&at_wall(), &whirl).asked.is_empty());
}

#[test]
fn props_break_into_what_they_are_made_of() {
    for kind in PropKind::ALL {
        let pos = Vec2::new(3.5, 2.5);
        let hit = seen(&[Event::PropStruck { kind, pos }]);
        let smash = seen(&[Event::PropBroken {
            kind,
            pos,
            loot_seed: 1,
        }]);
        let made_of = off_prop(kind);
        assert!(flecks(&hit, made_of) > 0.0, "{kind:?}");
        assert!(flecks(&smash, made_of) > flecks(&hit, made_of), "{kind:?}");
    }
    assert_eq!(off_prop(PropKind::Barrel), Effect::Splinter);
    assert_eq!(off_prop(PropKind::Urn), Effect::Shard);
}

#[test]
fn an_arrow_chips_the_wall_it_strikes_and_nothing_else() {
    let spent = |x, y| {
        seen(&[Event::ShotSpent {
            kind: ShotKind::Arrow,
            pos: Vec2::new(x, y),
        }])
    };
    let chips = spent(3.5, 1.05);
    assert!(flecks(&chips, Effect::Chip) > 0.0);
    // Off the wall, back into the room.
    assert!(chips.asked[0].dir.z > 0.9);
    assert!(spent(3.5, 3.5).asked.is_empty());
    let bolt = seen(&[Event::ShotSpent {
        kind: ShotKind::Bolt,
        pos: Vec2::new(3.5, 3.5),
    }]);
    assert!(flecks(&bolt, Effect::BoltBurst) > 0.0);
}

#[test]
fn a_gunshot_smokes_and_burns_out_of_the_muzzle_where_it_is_seen() {
    let dir = Vec2::NEG_Y;
    let shot = |me: &Me| {
        let pos = me.pos + 0.35 * dir;
        seen_by(me, &[Event::Gunshot { pos, dir }])
    };
    let bow = Me { bow: true, ..me() };
    // In the left hand, and beside a bow in the right.
    for (me, side) in [(me(), -1.0), (bow, 1.0)] {
        let shot = shot(&me);
        for effect in [Effect::Powder, Effect::Grain, Effect::Ember] {
            assert!(flecks(&shot, effect) > 0.0, "{effect:?}");
        }
        for ask in &shot.asked {
            let from = ask.pos - over(me.pos, EYE_HEIGHT);
            assert!((0.1..0.25).contains(&(side * from.x)), "{from}");
            assert!((-0.25..0.0).contains(&from.y), "{from}");
            assert!((-0.7..-0.5).contains(&from.z), "{from}");
            // Along the shot, and never in across the view.
            assert!(ask.dir.z < -0.9 && side * ask.dir.x >= 0.0, "{:?}", ask.dir);
        }
    }
    // With a wall at the muzzle, and in a corner, on this side of the stone.
    for pos in [Vec2::new(3.5, 1.3), Vec2::new(1.25, 1.25)] {
        for ask in shot(&Me { pos, ..me() }).asked {
            let (x, z) = (ask.pos.x.floor() as i32, ask.pos.z.floor() as i32);
            assert!(!room().blocks(x, z), "{}", ask.pos);
        }
    }
}

#[test]
fn a_bullet_bites_deeper_than_an_arrow_and_spits_off_whoever_it_strikes() {
    let spent = |kind, pos| seen(&[Event::ShotSpent { kind, pos }]);
    let wall = Vec2::new(3.5, 1.05);
    let (bullet, arrow) = (spent(ShotKind::Bullet, wall), spent(ShotKind::Arrow, wall));
    assert!(flecks(&bullet, Effect::Chip) > 2.0 * flecks(&arrow, Effect::Chip));
    for effect in [Effect::Spark, Effect::Pound] {
        assert!(flecks(&bullet, effect) > 0.0, "{effect:?}");
        assert_eq!(flecks(&arrow, effect), 0.0, "{effect:?}");
    }
    let fell_short = Vec2::new(3.5, 3.5);
    assert!(spent(ShotKind::Bullet, fell_short).asked.is_empty());
    let hit = |kind| {
        let pos = Vec2::new(3.5, 2.5);
        seen(&[Event::ShotHit { kind, pos }])
    };
    assert!(flecks(&hit(ShotKind::Bullet), Effect::Spark) > 0.0);
    // Back towards whoever fired it.
    assert!(hit(ShotKind::Bullet).asked[0].dir.z > 0.5);
    assert!(hit(ShotKind::Arrow).asked.is_empty());
}

#[test]
fn an_ally_rises_in_light_sheds_what_its_kind_does_and_is_let_go() {
    let pos = Vec2::new(3.5, 2.5);
    let kind = EnemyKind::Ghoul;
    let rose = seen(&[Event::AllyRose { kind, pos }]);
    assert!(flecks(&rose, Effect::Raise) > 0.0 && flecks(&rose, Effect::Dust) > 0.0);
    for kind in EnemyKind::ALL {
        let hurt = seen(&[Event::AllyStruck { kind, pos }]);
        assert!(flecks(&hurt, kind.def().sheds) > 0.0, "{kind:?}");
    }
    let fell = seen(&[Event::AllyFell { kind, pos }]);
    let (up, down) = (flecks(&rose, Effect::Raise), flecks(&fell, Effect::Raise));
    assert!(down > 0.0 && down < up);
}

#[test]
fn poison_shows_as_it_takes_hold_and_works_and_a_bomb_smokes_all_round() {
    let pos = Vec2::new(3.5, 2.5);
    let kind = EnemyKind::Ghoul;
    let dosed = |share| {
        let events = [Event::Poisoned { kind, pos, share }];
        flecks(&seen(&events), Effect::Poison)
    };
    assert!(dosed(0.2) > 0.0 && dosed(1.0) > dosed(0.2));
    let bit = seen(&[Event::PoisonBit { kind, pos }]);
    assert!(flecks(&bit, Effect::Poison) > 0.0);
    let smoke = seen(&[Event::SmokeBurst { pos }]);
    assert!(flecks(&smoke, Effect::Gunsmoke) > 40.0);
}

#[test]
fn a_frost_flask_fills_its_reach_with_mist_and_ice_and_a_wall_stops_them() {
    use crate::frost::REACH;
    let off = |a: &super::super::Asked, pos| Vec2::new(a.pos.x, a.pos.z).distance(pos);
    let open = Vec2::new(3.5, 3.5);
    let burst = seen(&[Event::FrostBurst { pos: open }]);
    assert!(flecks(&burst, Effect::Gunsmoke) > 40.0);
    assert!(flecks(&burst, Effect::Wisp) > 15.0);
    let far = burst.asked.iter().map(|a| off(a, open)).fold(0.0, f32::max);
    assert!((0.6 * REACH..REACH).contains(&far), "{far}");
    // In the corner of the room nothing comes out on the far side of a wall.
    let corner = seen(&[Event::FrostBurst {
        pos: Vec2::new(1.4, 1.4),
    }]);
    for ask in &corner.asked {
        assert!(ask.pos.x > 1.0 && ask.pos.z > 1.0, "{}", ask.pos);
    }
}

#[test]
fn a_passive_works_in_its_sigil_s_colour_and_the_bleeding_drip() {
    let (pos, kind) = (Vec2::new(3.5, 2.5), EnemyKind::Ghoul);
    let perk = |sigil, pos| Event::Perk { sigil, pos };
    let (a, b) = (Sigil::Shatter, Sigil::BarbedArrows);
    // Once a tick for each of them there, however often it is told of, and
    // not at all for what it did to the player alone.
    let p = seen(&[
        perk(a, Some(pos)),
        perk(a, Some(pos)),
        perk(b, Some(pos)),
        perk(b, None),
    ]);
    let tints: Vec<_> = p.asked.iter().map(|ask| ask.tint).collect();
    assert_eq!(tints, [colour(a.light()), colour(b.light())]);
    assert!((4.0..=8.0).contains(&flecks(&p, Effect::Charm)));
    // Far less than a blow draws.
    let drops = flecks(&seen(&[Event::Bled { kind, pos }]), kind.def().sheds);
    assert!((1.0..=3.0).contains(&drops), "{drops}");
    // A blast raises the dust inside of its reach.
    let radius = 1.5;
    let blast = seen(&[Event::Blast { pos, radius }]);
    assert!(!blast.asked.is_empty());
    for ask in &blast.asked {
        let off = Vec2::new(ask.pos.x, ask.pos.z).distance(pos);
        assert!(off < radius && ask.pos.y < 0.1);
    }
}

#[test]
fn a_bloat_bursts_in_ichor_and_a_slam_in_dust() {
    let pos = Vec2::new(3.5, 2.5);
    let kind = EnemyKind::Bloat;
    let burst = seen(&[Event::EnemyBurst { kind, pos }]);
    assert!(flecks(&burst, Effect::Ichor) > flecks(&struck(kind, 0.9, true), Effect::Ichor));
    let slam = seen(&[Event::EnemyFeatDone {
        kind: EnemyKind::CaveTroll,
        feat: Feat::Slam,
        pos,
    }]);
    assert!(flecks(&slam, Effect::Dust) > 0.0);
    // Dust, and a dodge's too, keeps to the floor.
    let dodge = seen(&[Event::DodgeStarted]);
    for p in [&slam, &dodge] {
        assert!(!p.asked.is_empty() && p.asked.iter().all(|a| a.pos.y < 0.1));
    }
}

/// The tick's `events` seen with `enemies` about, and the pools they leave.
fn spilt(events: &[Event], enemies: Vec<Enemy>) -> Vec<Stain> {
    let mut combat = Combat::new();
    combat.enemies = enemies;
    let mut p = Particles::default();
    p.see(events, &room(), &combat, &me());
    p.stains.list
}

#[test]
fn a_body_with_blood_in_it_leaves_one_pool_however_it_died() {
    let pos = Vec2::new(3.5, 2.5);
    let died = |kind| Event::EnemyDied {
        kind,
        elite: false,
        pos,
        loot_seed: 0,
    };
    for kind in EnemyKind::ALL {
        let bleeds = matches!(kind.def().sheds, Effect::Blood | Effect::Ichor);
        // Struck down, and of poison, with no blow to tell of.
        let by_blow = spilt(&[Event::Struck { kind, pos }, died(kind)], Vec::new());
        let by_poison = spilt(&[Event::PoisonBit { kind, pos }, died(kind)], Vec::new());
        // One that swells first leaves its own as it bursts.
        let bursts = kind.burst().is_some();
        let pools = usize::from(bleeds && !bursts);
        assert_eq!((by_blow.len(), by_poison.len()), (pools, pools), "{kind:?}");
        if bursts {
            let burst = spilt(&[Event::EnemyBurst { kind, pos }], Vec::new());
            assert_eq!(burst.len(), usize::from(bleeds), "{kind:?}");
        }
        assert!(by_blow.iter().all(|s| s.effect == kind.def().sheds));
    }
    // One of the raised has bled already.
    let kind = EnemyKind::Ghoul;
    assert!(spilt(&[Event::AllyFell { kind, pos }], Vec::new()).is_empty());
    // Under where the blow leaves the body, and the bigger that is the wider.
    let mut body = Enemy::new(kind, false, 1, pos);
    body.mind = Mind::Dying { t: 0.0 };
    body.knock = Vec2::new(0.0, -0.6);
    let pool = spilt(&[died(kind)], vec![body])[0];
    assert!((pool.at.z - 1.9).abs() < 1e-3, "{}", pool.at);
    let of = |kind| spilt(&[died(kind)], Vec::new())[0].size.x;
    assert!(of(EnemyKind::Rat) < of(kind) && of(kind) < of(EnemyKind::CaveTroll));
}

#[test]
fn one_unbound_goes_up_in_light_and_in_what_it_is_made_of() {
    let pos = Vec2::new(3.5, 2.5);
    for kind in EnemyKind::ALL {
        let burst = seen(&[Event::AllyBurst { kind, pos }]);
        let fell = seen(&[Event::AllyFell { kind, pos }]);
        assert!(flecks(&burst, kind.def().sheds) > 0.0, "{kind:?}");
        let light = flecks(&burst, Effect::Raise);
        assert!(light > flecks(&fell, Effect::Raise), "{kind:?}");
        // A dozen of them at once are still all taken.
        assert!(burst.asked.len() * 12 <= super::super::MOST_ASKED);
    }
}

#[test]
fn a_mark_sheds_a_few_motes_off_the_head_as_it_settles_and_while_it_lasts() {
    let kind = EnemyKind::Skeleton;
    let pos = Vec2::new(3.5, 2.5);
    let settled = seen(&[Event::Marked { kind, pos }]);
    assert!((3.0..10.0).contains(&flecks(&settled, Effect::Raise)));
    assert!(settled.asked[0].pos.y > 1.2 * chest_height(kind));

    let mut world = quiet();
    let ahead = world.player.pos + world.player.forward() * 1.5;
    let mut foe = Enemy::new(kind, false, 1, ahead);
    foe.warded = true;
    world.combat.enemies.push(foe);
    assert_eq!(most(&mut world, Effect::Raise, 120), 0);
    world.combat.enemies[0].marked = crate::combat::DEATH_MARK_TIME;
    let motes = most(&mut world, Effect::Raise, 240);
    assert!((1..=6).contains(&motes), "{motes}");
}

#[test]
fn one_driven_into_a_wall_raises_dust_and_chips_and_into_another_only_dust() {
    let kind = EnemyKind::Skeleton;
    let slammed = |y| {
        let pos = Vec2::new(3.5, y);
        seen(&[Event::Slammed { kind, pos }])
    };
    let (wall, open) = (slammed(1.0 + kind.base().radius), slammed(2.5));
    for p in [&wall, &open] {
        assert!((8.0..60.0).contains(&flecks(p, Effect::Dust)));
    }
    assert!(flecks(&wall, Effect::Chip) >= 5.0);
    assert_eq!(flecks(&open, Effect::Chip), 0.0);
    // Off the near side of the stone and back into the room.
    let chips = wall.asked.iter().find(|a| a.effect == Effect::Chip);
    let chips = chips.expect("some were asked for");
    assert!((1.0..1.15).contains(&chips.pos.z) && chips.dir.z > 0.5);
}

#[test]
fn held_force_goes_out_off_whoever_the_blow_lands_on_and_more_of_it_the_more_there_was() {
    let kind = EnemyKind::Ghoul;
    let pos = Vec2::new(3.5, 2.5);
    let most = Combat::new().fighter.pent_most();
    let loosed = |damage| seen(&[Event::ForceLoosed { damage }, Event::Struck { kind, pos }]);
    let (some, all) = (loosed(0.1 * most), loosed(most));
    assert!(flecks(&some, Effect::Force) > 3.0);
    assert!(flecks(&all, Effect::Force) > 1.5 * flecks(&some, Effect::Force));
    assert!(flecks(&all, Effect::Force) < 20.0);
    // On the side of it the player sees.
    let at = all.asked[0].pos;
    assert!(at.z > pos.y && at.z < 3.0, "{at}");
}

#[test]
fn an_answered_blow_sparks_on_the_enemy_off_steel_and_not_off_bare_hands() {
    let answer = Event::Countered {
        kind: EnemyKind::Ghoul,
        pos: Vec2::new(3.5, 2.5),
    };
    let steel = seen(&[answer]);
    assert!(flecks(&steel, Effect::Spark) > 5.0);
    assert!(steel.asked[0].pos.z > 2.5 && steel.asked[0].dir.z > 0.5);
    let fists = Me {
        steel: None,
        rings: false,
        ..me()
    };
    let bare = seen_by(&fists, &[answer]);
    assert_eq!(flecks(&bare, Effect::Spark), 0.0);
    assert!(flecks(&bare, Effect::Dust) > 0.0);
}

#[test]
fn poison_taken_at_once_comes_out_in_a_gout_the_bigger_the_stronger_it_was() {
    let kind = EnemyKind::Ghoul;
    let pos = Vec2::new(3.5, 2.5);
    let gout = |share| {
        flecks(
            &seen(&[Event::PoisonSpent { kind, pos, share }]),
            Effect::Gout,
        )
    };
    assert!(gout(0.2) > 8.0 && gout(1.0) > 1.8 * gout(0.2));
    assert!(gout(1.0) < 36.0, "{}", gout(1.0));
    // More than any dose of it going in.
    let dose = seen(&[Event::Poisoned {
        kind,
        pos,
        share: 1.0,
    }]);
    assert!(gout(0.2) > flecks(&dose, Effect::Poison));
}

#[test]
fn a_shadowstep_leaves_dark_at_both_ends_and_one_that_failed_leaves_none() {
    let from = Vec2::new(5.5, 5.5);
    let landed = Event::SkillLanded {
        skill: Skill::Shadowstep,
        pos: from,
    };
    let near = |p: &Particles, at: Vec2| {
        let shade = |a: &&super::super::Asked| a.effect == Effect::Shade;
        let at_it = |a: &&super::super::Asked| Vec2::new(a.pos.x, a.pos.z).distance(at) < 0.6;
        p.asked.iter().filter(shade).filter(at_it).count()
    };
    let stepped = seen(&[landed]);
    assert!(near(&stepped, from) > 0 && near(&stepped, me().pos) > 0);
    assert_eq!(stepped.asked.len(), 4, "nothing but the dark");
    let refused = Event::SkillRefused {
        skill: Skill::Shadowstep,
        why: Refusal::Target,
    };
    assert!(seen(&[landed, refused]).asked.is_empty());
    // As dark as anything there is, and no light at all.
    let def = Effect::Shade.def();
    assert_eq!(def.look, crate::particles::Look::Lit);
    assert!(
        def.colours
            .iter()
            .all(|&c| c & 0xff < 0x30 && c >> 16 < 0x30)
    );
}

/// What a blink of an imp's from `from` to `to` is told of as.
fn blink(from: Vec2, to: Vec2) -> [Event; 2] {
    let kind = EnemyKind::Imp;
    [
        Event::EnemyFeatDone {
            kind,
            feat: Feat::Blink,
            pos: from,
        },
        Event::EnemyBlinked { kind, from, to },
    ]
}

#[test]
fn a_blink_leaves_soot_where_it_went_from_and_throws_fire_where_it_came_out() {
    let (from, to) = (Vec2::new(3.5, 2.5), Vec2::new(5.4, 5.4));
    let p = seen(&blink(from, to));
    let near = |at: Vec2| {
        let off = |a: &super::super::Asked| Vec2::new(a.pos.x, a.pos.z).distance(at);
        let mut end = Particles::default();
        end.asked = p.asked.iter().filter(|a| off(a) < 0.5).copied().collect();
        end
    };
    let (gone, out) = (near(from), near(to));
    // Neither end is anything but where it was and where it is.
    assert_eq!(gone.asked.len() + out.asked.len(), p.asked.len());
    // Soot and smoke as tall as it stood, and a few live scraps.
    let (soot, smoke) = (
        flecks(&gone, Effect::Shade),
        flecks(&gone, Effect::Gunsmoke),
    );
    assert!(soot > 15.0 && smoke > 3.0 && soot + smoke < 40.0);
    assert!((2.0..8.0).contains(&flecks(&gone, Effect::Ember)));
    let top = models::bounds(EnemyKind::Imp.def().rig.model).1.y;
    let shades = gone.asked.iter().filter(|a| a.effect == Effect::Shade);
    let (low, high) = shades.fold((f32::MAX, 0.0f32), |(lo, hi), a| {
        (lo.min(a.pos.y), hi.max(a.pos.y))
    });
    assert!(low < 0.4 * top && high > 0.7 * top && high <= top);
    // Fire off its body, outward and up, and char on the floor about it.
    assert!((12.0..30.0).contains(&flecks(&out, Effect::Cinder)));
    assert!((6.0..20.0).contains(&flecks(&out, Effect::Char)));
    for ask in &out.asked {
        let lies = ask.effect == Effect::Char;
        assert!(ask.dir.y > 0.0 && (ask.pos.y < 0.1) == lies, "{ask:?}");
        let way = Vec2::new(ask.pos.x, ask.pos.z) - to;
        assert!(way.dot(Vec2::new(ask.dir.x, ask.dir.z)) >= 0.0, "{ask:?}");
    }
    // Neither end has any of what the other is known by.
    for effect in [Effect::Shade, Effect::Gunsmoke, Effect::Ember] {
        assert_eq!(flecks(&out, effect), 0.0, "{effect:?}");
    }
    for effect in [Effect::Cinder, Effect::Char] {
        assert_eq!(flecks(&gone, effect), 0.0, "{effect:?}");
    }
    // Two in a tick are both taken whole.
    assert!(2 * p.asked.len() <= super::super::MOST_ASKED);
}

#[test]
fn a_blink_that_found_nowhere_to_go_leaves_nothing() {
    let told = blink(Vec2::new(3.5, 2.5), Vec2::new(5.4, 5.4));
    assert!(seen(&told[..1]).asked.is_empty());
}

#[test]
fn an_imp_run_down_is_seen_to_go_and_to_come_out() {
    let mut world = quiet();
    // The floor starts in a closet: into a room with somewhere to go.
    let roomy =
        |x: i32, y: i32| (-3..=3).all(|dx| (-3..=3).all(|dy| !world.floor.blocks(x + dx, y + dy)));
    let (x, y) = (3..61)
        .flat_map(|y| (3..61).map(move |x| (x, y)))
        .find(|&(x, y)| roomy(x, y))
        .expect("a floor has a room of seven tiles by seven");
    world.player = Player::new(Vec2::new(x as f32 + 0.5, y as f32 + 0.5), 0.0);
    let foe = world.player.pos + world.player.forward();
    let mut imp = Enemy::new(EnemyKind::Imp, false, 1, foe);
    imp.mind = Mind::Chasing;
    world.combat.enemies.push(imp);
    let ends = (0..60).find_map(|_| {
        ticks(&mut world, &[], 1);
        world.events.iter().find_map(|e| match *e {
            Event::EnemyBlinked { from, to, .. } => Some((from, to)),
            _ => None,
        })
    });
    let (from, to) = ends.expect("it blinks from a player a tile off");
    let lit: Vec<_> = world.flashes.iter().map(|f| (f.kind, f.pos)).collect();
    let (gone, out) = (FlashKind::Vanished, FlashKind::Appeared);
    assert_eq!(lit, [(gone, from), (out, to)]);
    // Both ends were in the player's sight, so both are thrown.
    assert!(world.particles.count(Effect::Shade) > 15);
    assert!(world.particles.count(Effect::Cinder) > 10);
    assert!(world.particles.count(Effect::Char) > 5);
}

#[test]
fn the_floor_over_a_grub_smokes_the_more_the_nearer_it_is_to_coming_up() {
    let dust = |mind: Option<Mind>| {
        let mut world = quiet();
        if let Some(mind) = mind {
            let at = world.player.pos + world.player.forward();
            let mut grub = Enemy::new(EnemyKind::Grub, false, 1, at);
            grub.mind = mind;
            world.combat.under.push(grub);
        }
        // Only the drawing of it: the fight is not let go on.
        (0..40)
            .map(|_| {
                world.stir(DT);
                let n = world.particles.asked.iter();
                let n = n.filter(|a| a.effect == Effect::Dust).count();
                world.particles.asked.clear();
                n
            })
            .sum::<usize>()
    };
    let feat = Feat::Erupt;
    let t = 0.9 * EnemyKind::Grub.feat_windup(feat).unwrap();
    let going = dust(Some(Mind::Tunnelling { t: 0.0 }));
    let coming = dust(Some(Mind::Performing { feat, t }));
    assert_eq!(dust(None), 0);
    assert!(going >= 2 && coming > 2 * going, "{going} {coming}");
}

/// A quiet floor, for what the world does by itself.
fn quiet() -> World {
    let mut world = World::with_class(Run::new(3), Class::Barbarian);
    world.combat.enemies.clear();
    world
}

fn ticks(world: &mut World, keys: &[KeyCode], n: u32) {
    let mut input = InputState::default();
    for &key in keys {
        input.key(key, true);
    }
    for _ in 0..n {
        world.tick(&input, DT);
        input.end_tick();
    }
}

/// The most of `effect` there were at once over `n` ticks.
fn most(world: &mut World, effect: Effect, n: u32) -> usize {
    (0..n)
        .map(|_| {
            ticks(world, &[], 1);
            world.particles.count(effect)
        })
        .max()
        .unwrap_or(0)
}

#[test]
fn torches_let_embers_fall_and_dust_hangs_in_their_light() {
    let mut world = quiet();
    let torch = world.torches[0];
    let at = torch.mount() + torch.facing() * 1.2;
    world.player = Player::new(at, 0.0);
    let haze = most(&mut world, Effect::Haze, 900);
    let near = world
        .torches
        .iter()
        .filter(|t| t.mount().distance(at) < NEARBY)
        .count();
    // Sparse: a handful to a torch.
    assert!(haze > 0 && haze <= 14 * near, "{haze} at {near} torches");
    let embers = most(&mut world, Effect::Ember, 1200);
    assert!(embers > 0 && embers <= 2 * near + 1, "{embers}");
}

#[test]
fn a_level_a_potion_and_a_portal_have_their_motes() {
    let mut world = quiet();
    world.gain_xp(100_000);
    ticks(&mut world, &[], 2);
    assert!(world.particles.count(Effect::Lift) > 10);

    let cell = (0..crate::items::BELT_SIZE)
        .find(|&c| {
            let place = crate::items::Place::Belt(c);
            world.character.inventory.get(place).is_some()
        })
        .expect("a run starts with a potion on the belt");
    world.combat.fighter.health = 1.0;
    assert!(matches!(
        world.drink_belt(cell),
        crate::potions::Drink::Drank(_)
    ));
    ticks(&mut world, &[], 2);
    assert!(world.particles.count(Effect::Draught) > 4);
    // Off a cell with nothing in it, nothing.
    world.particles.clear();
    while world.drink_belt(cell) != crate::potions::Drink::Nothing {
        world.particles.clear();
    }
    assert_eq!(world.particles.count(Effect::Draught), 0);

    if world.picture_waystone() {
        // Long open: a few drifting motes, not a fountain.
        let motes = most(&mut world, Effect::Rift, 240);
        assert!((1..=12).contains(&motes), "{motes}");
    }
}

#[test]
fn a_secret_door_lets_grit_fall_and_the_next_floor_starts_clean() {
    let mut world = quiet();
    ticks(&mut world, &[], 1);
    // Any tile beside the player does for where the door was.
    let ahead = world.player.pos + world.player.forward();
    let door = Used::SecretDoor(ahead.x as u32, ahead.y as u32);
    world.tick_particles(door, DT);
    assert!(world.particles.count(Effect::Grit) > 10);
    let here = world.player.pos;
    world.particles.pool(&world.floor, Effect::Blood, here, 0.5);
    let floor = world.run.generate_floor();
    world.set_floor(floor);
    assert_eq!(world.particles.len(), 0);
    assert!(world.particles.stains.list.is_empty());
}

#[test]
fn only_fine_loot_glints() {
    let mut world = quiet();
    world.torches.clear();
    let mut ids = crate::items::ItemIds::new();
    let kit = crate::loot::enchanted_kit(Class::Barbarian, 3, 5, &mut ids);
    let ahead = world.player.pos + world.player.forward() * 0.8;
    let mut lay = |fine: bool| {
        let item = kit
            .iter()
            .find(|i| (i.rarity.def().shine.light > 0.0) == fine)
            .expect("the kit has pieces of both sorts");
        world.ground.clear();
        world.particles.clear();
        // Its rarity's shine alone: what an enchant adds is its own affair.
        let mut item = item.clone();
        item.enchants.clear();
        world
            .ground
            .put(crate::ground::GroundItem { item, pos: ahead });
        most(&mut world, Effect::Glint, 600)
    };
    let fine = lay(true);
    assert!((1..=6).contains(&fine), "{fine}");
    assert_eq!(lay(false), 0);
}

#[test]
fn a_bolt_leaves_a_trail_and_an_arrow_none() {
    for (class, trails) in [(Class::Mage, true), (Class::Ranger, false)] {
        let mut world = World::with_class(Run::new(3), class);
        world.combat.enemies.clear();
        let mut input = InputState::default();
        let mut trail = 0;
        for i in 0..90 {
            input.key(crate::world::ATTACK_KEYS[0], i % 2 == 0);
            world.tick(&input, DT);
            input.end_tick();
            trail = trail.max(world.particles.count(Effect::Trail));
        }
        assert_eq!(trail > 0, trails, "{class:?}: {trail}");
    }
}

#[test]
fn the_dungeon_paused_holds_them_where_they_are() {
    let mut world = quiet();
    world.gain_xp(100_000);
    let ahead = world.player.pos + world.player.forward();
    world
        .particles
        .pool(&world.floor, Effect::Blood, ahead, 0.5);
    ticks(&mut world, &[], 10);
    let flying = world.particles.clone();
    assert!(flying.len() > 0);
    ticks(&mut world, &[crate::inventory_ui::TOGGLE_KEY], 5);
    assert!(world.inventory_open);
    let held = &world.particles;
    assert_eq!(held.live, flying.live);
    // Nor does a pool spread any further.
    assert_eq!(held.stains.list.len(), 1);
    assert_eq!(held.stains, flying.stains);
    let draw = |alpha| {
        let mut scene = Scene::new();
        let eye = over(world.player.pos, EYE_HEIGHT);
        let forward = world.player.forward();
        held.draw(&mut scene, &ModelSet::empty(), eye, forward, alpha, 1.0);
        scene.instances().to_vec()
    };
    assert_eq!(draw(0.1), draw(0.9));
}

/// The rule the whole thing rests on: a fight goes blow for blow the same,
/// drops the same and saves the same, whatever the particles do and
/// whatever their dice.
#[test]
fn the_game_never_knows_they_are_there() {
    let play = |meddle: bool| {
        let mut world = World::with_class(Run::new(11), Class::Barbarian);
        // Somebody to fight, close by and awake.
        let foe = world.player.pos + world.player.forward() * 0.8;
        let mut rat = Enemy::new(EnemyKind::Rat, false, 1, foe);
        rat.mind = Mind::Chasing;
        world.combat.enemies.push(rat);
        // Time enough to fight in.
        (world.combat.fighter.max_health, world.combat.fighter.health) = (5000.0, 5000.0);
        if meddle {
            for _ in 0..1234 {
                world.particles.due(1.0, DT);
            }
        }
        let mut input = InputState::default();
        for i in 0..900 {
            if meddle {
                let at = over(foe, 0.5);
                world.particles.burst(Effect::Blood, at, Vec3::Y, 3.0);
            }
            input.key(crate::world::ATTACK_KEYS[0], i % 2 == 0);
            input.key(KeyCode::KeyD, i % 300 > 240);
            world.tick(&input, DT);
            input.end_tick();
        }
        let save = world.to_save(0).map(|s| s.to_text());
        (world.combat, world.player.pos, world.kills, save)
    };
    let (a, b) = (play(false), play(true));
    assert!(a.3.is_some());
    assert!(a.2 > 0, "nobody was even slain");
    assert!(a.0 == b.0, "the fight went another way");
    assert_eq!((a.1, a.2), (b.1, b.2));
    assert_eq!(a.3, b.3);
}
