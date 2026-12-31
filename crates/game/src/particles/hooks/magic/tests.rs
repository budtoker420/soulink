use engine::InputState;

use super::*;
use crate::{
    combat::{Enemy, Stroke},
    grid::AsciiGrid,
    ground::GroundItem,
    items::{BELT_SIZE, Class, Item, ItemIds, Place},
    particles::{MOST_ASKED, hooks::NEARBY},
    player::EYE_HEIGHT,
    run::Run,
};

const DT: f32 = 1.0 / 60.0;
/// The enemy a tile ahead of [`me`].
const FOE: Vec2 = Vec2::new(3.5, 2.5);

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

fn room() -> AsciiGrid {
    AsciiGrid::new(&[
        "#######", "#.....#", "#.....#", "#.....#", "#.....#", "#.....#", "#######",
    ])
}

fn seen_by(me: &Me, events: &[Event], combat: &Combat) -> Particles {
    let mut p = Particles::default();
    p.see(events, &room(), combat, me);
    p
}

fn seen(events: &[Event]) -> Particles {
    seen_by(&me(), events, &Combat::new())
}

fn proc(enchant: Enchant) -> Event {
    Event::Proc { enchant }
}

fn struck(pos: Vec2) -> Event {
    let kind = EnemyKind::Ghoul;
    Event::Struck { kind, pos }
}

fn died(pos: Vec2) -> Event {
    Event::EnemyDied {
        kind: EnemyKind::Ghoul,
        elite: false,
        pos,
        loot_seed: 1,
    }
}

/// The blow the enemy a tile ahead of [`me`] has landed.
fn dealt() -> Event {
    Event::EnemyBlow {
        kind: EnemyKind::Ghoul,
        pos: FOE,
        reached: true,
    }
}

/// A tick in which `enchant` did its work on the enemy a tile ahead of
/// [`me`], as the fight tells it.
fn at_work(enchant: Enchant) -> Vec<Event> {
    // Someone else, whom it has nothing to do with.
    let other = Vec2::new(5.5, 4.5);
    match enchant {
        Enchant::Thorns => vec![proc(enchant), struck(FOE)],
        Enchant::Slipstream => vec![Event::Evaded, proc(enchant)],
        Enchant::Contagion => {
            let (kind, share) = (EnemyKind::Ghoul, 0.4);
            let pos = FOE;
            vec![
                died(other),
                proc(enchant),
                Event::Poisoned { kind, pos, share },
            ]
        }
        Enchant::Feint => vec![died(other), dealt(), Event::Evaded, proc(enchant)],
        Enchant::Resolve => {
            let blocked = Event::Blocked { damage: 1.0 };
            vec![died(other), dealt(), blocked, proc(enchant)]
        }
        // After Thorns have bitten someone else.
        Enchant::Rimed => {
            let hurt = Event::PlayerHit { damage: 1.0 };
            vec![struck(other), dealt(), hurt, proc(enchant)]
        }
        Enchant::Reaver | Enchant::Siphoning | Enchant::Plunder => {
            vec![struck(FOE), died(FOE), proc(enchant)]
        }
        // An ally's blow in the same tick, behind the player.
        Enchant::Practised => vec![struck(Vec2::new(3.5, 5.5)), proc(enchant)],
        Enchant::Bracing => vec![proc(enchant)],
        _ => vec![struck(FOE), proc(enchant)],
    }
}

/// What is asked for the enchants alone, with `combat` as the fight, of a
/// tick in which `enchant` did its work.
fn shown_by(enchant: Enchant, combat: &Combat) -> Particles {
    let mut p = Particles::default();
    p.see_enchants(&at_work(enchant), &room(), combat, &me());
    p
}

fn shown(enchant: Enchant) -> Particles {
    shown_by(enchant, &Combat::new())
}

/// How many flecks everything `p` has been asked for comes to.
fn flecks(p: &Particles) -> f32 {
    let of = |a: &crate::particles::Asked| a.strength * a.effect.def().count;
    p.asked.iter().map(of).sum()
}

#[test]
fn every_enchant_at_its_work_shows_a_few_motes_of_its_own_light_under_the_eye() {
    for enchant in Enchant::ALL {
        let p = shown(enchant);
        if tell(enchant).is_none() {
            assert!(p.asked.is_empty(), "{enchant:?}");
            continue;
        }
        let [ask] = p.asked[..] else {
            panic!("{enchant:?}: {:?}", p.asked);
        };
        assert_eq!(ask.tint, colour(enchant.light()), "{enchant:?}");
        assert!((1.0..=5.0).contains(&flecks(&p)), "{enchant:?}");
        // Ahead of the player, no further than whom it was done to, and
        // under the middle of the view.
        let ahead = me().pos.y - ask.pos.z;
        assert!((0.4..=1.21).contains(&ahead), "{enchant:?}: {ahead}");
        assert!(ask.pos.y < EYE_HEIGHT - 0.15, "{enchant:?}");
        // All of it is added light, and soon gone.
        let def = ask.effect.def();
        assert!(matches!(def.look, crate::particles::Look::Glow(b) if b <= 1.0));
        assert!(def.life.1 <= 0.7 && ask.wait < 0.5, "{enchant:?}");
    }
    // Nothing done, nothing seen.
    assert!(seen(&[]).asked.is_empty());
    assert!(seen(&[struck(FOE)]).asked.is_empty());
}

#[test]
fn what_works_at_every_blow_shows_less_than_what_works_now_and_then() {
    let shows = |enchant| flecks(&shown(enchant));
    let often = [
        Enchant::Leeching,
        Enchant::Cruel,
        Enchant::GiantSlayer,
        Enchant::Steady,
        Enchant::Berserk,
        Enchant::Brittle,
        Enchant::Pack,
        Enchant::Defiant,
    ];
    let seldom = [
        Enchant::Riposte,
        Enchant::Ambush,
        Enchant::Flurry,
        Enchant::Thorns,
        Enchant::Slipstream,
        Enchant::Contagion,
        Enchant::Feint,
        Enchant::Rimed,
        Enchant::Resolve,
        Enchant::Practised,
        Enchant::Bracing,
        Enchant::Reaver,
        Enchant::Siphoning,
        Enchant::Plunder,
    ];
    let most = often.map(shows).into_iter().fold(0.0, f32::max);
    let least = seldom.map(shows).into_iter().fold(9.0, f32::min);
    assert!(most < 2.0 && 1.5 * most < least, "{most} {least}");
}

#[test]
fn a_blow_s_magic_comes_off_the_enemy_and_a_kill_s_comes_in_to_the_player() {
    // Off the near side of the one struck, and away with the blow.
    for enchant in [
        Enchant::Riposte,
        Enchant::Thorns,
        Enchant::Contagion,
        Enchant::Feint,
        Enchant::Rimed,
    ] {
        let ask = shown(enchant).asked[0];
        assert_eq!(ask.effect, Effect::Charm);
        assert!(ask.pos.z > FOE.y && ask.pos.z < FOE.y + 0.4, "{enchant:?}");
        assert_eq!(ask.pos.x, FOE.x, "{enchant:?}");
        assert!(ask.dir.z < -0.5 && ask.dir.y > 0.0, "{enchant:?}");
    }
    // From the one struck or slain, low and towards the player.
    for enchant in [
        Enchant::Leeching,
        Enchant::Reaver,
        Enchant::Plunder,
        Enchant::Resolve,
    ] {
        let ask = shown(enchant).asked[0];
        assert_eq!(ask.effect, Effect::Drawn);
        assert!(ask.dir.z > 0.9 && ask.dir.y.abs() < 0.3, "{enchant:?}");
    }
    // A mark handed on shows on whoever bears it now, as poison does.
    let (kind, pos) = (EnemyKind::Ghoul, FOE);
    let mark = [proc(Enchant::Contagion), Event::Marked { kind, pos }];
    let tint = colour(Enchant::Contagion.light());
    let asked = seen(&mark).asked;
    let ask = asked.iter().find(|a| a.tint == tint).expect("it shows");
    assert!(ask.pos.x == FOE.x && ask.pos.z < FOE.y + 0.4);
    // One slain far off is still seen to pay: from as far as can be told.
    let far = Vec2::new(3.5, -6.5);
    let events = [died(far), proc(Enchant::Siphoning)];
    let ask = seen(&events).asked[0];
    assert!((0.7..=1.21).contains(&(3.5 - ask.pos.z)), "{:?}", ask.pos);
    // And one behind the player's back, from in front of them.
    let events = [died(Vec2::new(3.5, 4.5)), proc(Enchant::Reaver)];
    assert!(seen(&events).asked[0].pos.z < 3.0);
    // Slipping a blow streams by against the dash.
    let mut combat = Combat::new();
    combat.fighter.dashed = Vec2::X * 0.1;
    let p = shown_by(Enchant::Slipstream, &combat);
    assert!(p.asked[0].dir.x < -0.9);
    // A shot at Steady's full share: off the bow, along the shot.
    let kind = crate::combat::ShotKind::Arrow;
    let loosed = [Event::ShotFired { kind }, proc(Enchant::Steady)];
    let ask = seen(&loosed).asked[0];
    assert!(ask.pos.y <= LOW && ask.dir.z < -0.9);
}

#[test]
fn a_slam_dodged_shows_a_feint_on_whoever_slammed() {
    let slam = Event::EnemyFeatDone {
        feat: Feat::Slam,
        kind: EnemyKind::Ghoul,
        pos: FOE,
    };
    let events = [slam, Event::Evaded, proc(Enchant::Feint)];
    let mut p = Particles::default();
    p.see_enchants(&events, &room(), &Combat::new(), &me());
    assert_eq!(p.asked[0].pos, shown(Enchant::Feint).asked[0].pos);
}

#[test]
fn a_kill_that_gives_three_things_is_seen_as_three_one_after_another() {
    let gifts = [Enchant::Reaver, Enchant::Siphoning, Enchant::Plunder];
    // In the order the fight tells of them.
    let mut events = vec![struck(FOE), died(FOE)];
    events.extend([Enchant::Plunder, Enchant::Reaver, Enchant::Siphoning].map(proc));
    let p = seen(&events);
    assert_eq!(p.asked.len(), 3);
    let of = gifts.map(|e| {
        let tint = colour(e.light());
        *p.asked.iter().find(|a| a.tint == tint).expect("it shows")
    });
    // Once the death has been seen, and apart in time and place.
    assert!(of[0].wait > 0.1);
    assert!(of[0].wait < of[1].wait && of[1].wait < of[2].wait);
    for (i, a) in of.iter().enumerate() {
        for b in &of[i + 1..] {
            assert!((a.pos.x - b.pos.x).abs() > 0.09);
        }
    }
    assert!(flecks(&p) <= 10.0, "{}", flecks(&p));
}

#[test]
fn an_enchant_is_seen_once_a_tick_on_whoever_is_most_nearly_ahead() {
    let behind = Vec2::new(3.5, 4.4);
    let mut events = Vec::new();
    for pos in [behind, FOE, Vec2::new(4.4, 3.5)] {
        events.extend([struck(pos), proc(Enchant::Cruel)]);
    }
    let p = seen(&events);
    assert_eq!(p.asked.len(), 1);
    assert!(p.asked[0].pos.z < 3.5 && p.asked[0].pos.x == 3.5);
}

/// Everything at once: a whirl through five, killing them all, with every
/// enchant at work that could be, what they had on them caught by a sixth,
/// and a blow taken and answered. A blow is neither dodged nor blocked in the
/// tick a swing lands (no dodge starts and no guard goes up through a
/// windup), and no skill begins as one lands, so what answers those is not
/// among them.
#[test]
fn the_worst_tick_there_could_be_is_well_within_the_pool() {
    let mut combat = Combat::new();
    let mut events = Vec::new();
    let at_once: Vec<Enchant> = Enchant::ALL
        .into_iter()
        .filter(|e| {
            !matches!(
                e,
                Enchant::Slipstream | Enchant::Feint | Enchant::Resolve | Enchant::Practised
            )
        })
        .collect();
    for i in 0..5 {
        let pos = me().pos + Vec2::from_angle(i as f32 * 1.2) * 0.9;
        let mut enemy = Enemy::new(EnemyKind::Ghoul, true, 1, pos);
        enemy.wound = Some(crate::combat::Wound {
            dir: Vec2::X,
            share: 1.0,
        });
        enemy.mind = Mind::Dying { t: 0.0 };
        combat.enemies.push(enemy);
        events.extend([struck(pos), died(pos)]);
        events.extend(at_once.iter().copied().map(proc));
    }
    let (kind, share) = (EnemyKind::Ghoul, 1.0);
    let pos = FOE;
    events.push(Event::Poisoned { kind, pos, share });
    let hit = Event::SwingHit {
        damage: 5.0,
        stroke: Stroke::Finisher,
    };
    events.extend([hit, struck(FOE), Event::PlayerHit { damage: 60.0 }]);
    let p = seen_by(&me(), &events, &combat);
    assert!(p.asked.len() < MOST_ASKED / 2, "{}", p.asked.len());
    let magic: f32 = p
        .asked
        .iter()
        .filter(|a| matches!(a.effect, Effect::Charm | Effect::Drawn))
        .map(|a| a.strength * a.effect.def().count)
        .sum();
    // Less than the blood that is shed the while.
    assert!((30.0..50.0).contains(&magic), "{magic}");
    assert!(flecks(&p) - magic > 2.0 * magic, "{}", flecks(&p));
}

/// A quiet floor, for what goes on by itself.
fn quiet(class: Class) -> World {
    let mut world = World::with_class(Run::new(3), class);
    world.combat.enemies.clear();
    world.torches.clear();
    world
}

/// The most flecks of `effect` there were at once in `seconds` of play, of
/// those the colour of `tint` if one is given.
fn motes(world: &mut World, effect: Effect, tint: Option<Vec3>, seconds: f32) -> usize {
    let mut most = 0;
    for _ in 0..(seconds / DT) as u32 {
        world.tick(&InputState::default(), DT);
        // By hue: each fleck's own share of white is a grey.
        let hue = |c: Vec3| c / c.max_element().max(1e-6);
        let of = |c: Vec3| tint.is_none_or(|t| hue(c).distance(hue(t)) < 0.02);
        let live = &world.particles.live;
        let n = live
            .iter()
            .filter(|p| p.effect == effect && of(p.colour))
            .count();
        most = most.max(n);
    }
    most
}

#[test]
fn an_enchanted_thing_on_the_floor_lets_go_a_mote_now_and_then() {
    let mut world = quiet(Class::Barbarian);
    let kit = crate::loot::enchanted_kit(Class::Barbarian, 3, 5, &mut ItemIds::new());
    let rare: &Item = kit
        .iter()
        .find(|i| !i.enchants.is_empty() && i.rarity.def().shine.light == 0.0)
        .expect("the kit has a rare piece");
    let mut lay = |enchanted: bool, off: f32| {
        let mut item = rare.clone();
        if !enchanted {
            item.enchants.clear();
        }
        let pos = world.player.pos + world.player.forward() * off;
        world.ground.clear();
        world.particles.clear();
        world.ground.put(GroundItem { item, pos });
        let tint = colour(rare.enchants[0].kind.light());
        motes(&mut world, Effect::Glint, Some(tint), 12.0)
    };
    let near = lay(true, 0.8);
    assert!((1..=4).contains(&near), "{near}");
    assert_eq!(lay(false, 0.8), 0);
    // Nothing is so much as asked for far off.
    assert_eq!(lay(true, NEARBY + 1.0), 0);
}

#[test]
fn vigil_shows_only_while_it_mends_a_player_nobody_has_noticed() {
    let shown = |power: f32, health: f32, noticed: bool| {
        let mut world = quiet(Class::Barbarian);
        world.combat.fighter.gear.vigil = power;
        world.combat.fighter.health = health * world.combat.fighter.max_health;
        if noticed {
            // Awake, and walled off or not, on to the player.
            let far = world.player.pos + world.player.forward() * 3.0;
            let mut rat = Enemy::new(EnemyKind::Rat, false, 1, far);
            rat.mind = Mind::Staggered {
                t: 0.0,
                length: 1e6,
            };
            world.combat.enemies.push(rat);
        }
        let tint = colour(Enchant::Vigil.light());
        motes(&mut world, Effect::Glint, Some(tint), 10.0)
    };
    let mends = shown(2.0, 0.2, false);
    assert!((1..=4).contains(&mends), "{mends}");
    assert_eq!(shown(2.0, 1.0, false), 0);
    assert_eq!(shown(2.0, 0.2, true), 0);
    assert_eq!(shown(0.0, 0.2, false), 0);
}

#[test]
fn a_door_the_sight_elixir_shows_glimmers_while_it_lasts() {
    let mut world = quiet(Class::Barbarian);
    let ahead = world.player.pos + world.player.forward();
    let door = (ahead.x as u32, ahead.y as u32);
    let tint = Some(colour(SIGHT));
    world.effects.start_sight();
    // Nothing shown, nothing to see.
    assert_eq!(motes(&mut world, Effect::Glint, tint, 2.0), 0);
    world.glimmer(door);
    let lit = motes(&mut world, Effect::Glint, tint, 6.0);
    assert!((1..=9).contains(&lit), "{lit}");
    world.effects = crate::potions::Effects::with_sight(0.0);
    motes(&mut world, Effect::Glint, tint, 1.5);
    assert_eq!(motes(&mut world, Effect::Glint, tint, 4.0), 0);
    // Another elixir shows nothing of it: it has been found.
    world.effects.start_sight();
    assert_eq!(motes(&mut world, Effect::Glint, tint, 4.0), 0);
}

#[test]
fn the_elixir_s_own_work_lights_the_door_it_finds() {
    let mut found = 0;
    for seed in 1..=12 {
        let mut world = World::with_class(Run::new(seed), Class::Barbarian);
        world.combat.enemies.clear();
        let doors = world.floor.secret_doors();
        let Some(&(x, y)) = doors.first() else {
            continue;
        };
        // Beside it, wherever there is floor to stand on.
        let steps = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        let Some((dx, dy)) = steps
            .into_iter()
            .find(|&(dx, dy)| !world.floor.blocks(x as i32 + dx, y as i32 + dy))
        else {
            continue;
        };
        let door = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
        let beside = door + Vec2::new(dx as f32, dy as f32);
        world.player = crate::player::Player::new(beside, 0.0);
        world.effects.start_sight();
        world.tick(&InputState::default(), DT);
        assert!(world.particles.shown.contains(&door), "seed {seed}");
        assert!(motes(&mut world, Effect::Glint, Some(colour(SIGHT)), 5.0) > 0);
        found += 1;
    }
    assert!(found > 2, "{found}");
}

#[test]
fn a_caster_gathers_light_and_what_it_calls_up_rises_in_it() {
    let at_a_feat = |kind: EnemyKind, feat: Feat, effect: Effect| {
        let mut world = quiet(Class::Barbarian);
        let foe = world.player.pos + world.player.forward() * 1.5;
        let mut enemy = Enemy::new(kind, false, 1, foe);
        // Only as long as it takes to gather.
        enemy.mind = Mind::Performing { feat, t: 0.0 };
        world.combat.enemies.push(enemy);
        let windup = kind.feat_windup(feat).unwrap();
        motes(&mut world, effect, None, 0.9 * windup)
    };
    let spell = at_a_feat(EnemyKind::BoneAbbot, Feat::Spell, Effect::Wisp);
    let call = at_a_feat(EnemyKind::BoneAbbot, Feat::Summons, Effect::Raise);
    for n in [spell, call] {
        assert!((2..=20).contains(&n), "{n}");
    }
    // An imp about to blink draws embers in, in the moment it has; about to
    // lob, it has the gob in its hand to show, and nothing more.
    let blink = at_a_feat(EnemyKind::Imp, Feat::Blink, Effect::Drawn);
    assert!((2..=16).contains(&blink), "{blink}");
    assert_eq!(at_a_feat(EnemyKind::Imp, Feat::Lob, Effect::Drawn), 0);
    // A mother of rats calls her own, and there is no magic in it.
    let rats = at_a_feat(EnemyKind::Broodmother, Feat::Summons, Effect::Raise);
    assert_eq!(rats, 0);

    let come = |kind: EnemyKind| {
        let mut combat = Combat::new();
        for (i, rising) in [RISE_TIME, RISE_TIME, 0.0].into_iter().enumerate() {
            let at = Vec2::new(2.5 + i as f32, 2.5);
            let mut e = Enemy::new(EnemyKind::Skeleton, false, 1, at);
            e.rising = rising;
            combat.enemies.push(e);
        }
        let feat = Feat::Summons;
        let done = Event::EnemyFeatDone {
            kind,
            feat,
            pos: FOE,
        };
        let p = seen_by(&me(), &[done], &combat);
        p.asked.iter().filter(|a| a.effect == Effect::Raise).count()
    };
    assert_eq!(come(EnemyKind::BoneAbbot), 2);
    assert_eq!(come(EnemyKind::Broodmother), 0);
}

#[test]
fn her_keening_goes_out_to_those_it_quickens_and_shows_on_them_after() {
    let keen = EnemyKind::Mourner.keen().unwrap();
    let mut combat = Combat::new();
    // Herself, one who hears her now, one who heard another, and one who
    // hears nothing.
    for (kind, at, quickened) in [
        (EnemyKind::Mourner, FOE, keen.lasts),
        (EnemyKind::Ghoul, FOE + Vec2::X, keen.lasts),
        (EnemyKind::Ghoul, FOE - Vec2::X, 0.5 * keen.lasts),
        (EnemyKind::Ghoul, FOE + Vec2::Y, 0.0),
    ] {
        let mut e = Enemy::new(kind, false, 1, at);
        e.quickened = quickened;
        combat.enemies.push(e);
    }
    let done = Event::EnemyFeatDone {
        kind: EnemyKind::Mourner,
        feat: Feat::Keen,
        pos: FOE,
    };
    let p = seen_by(&me(), &[done], &combat);
    let [ask] = p.asked[..] else {
        panic!("{:?}", p.asked);
    };
    assert!(ask.effect == Effect::Drawn && ask.dir.x > 0.8, "{ask:?}");

    let after = |quickened: f32| {
        let mut world = quiet(Class::Barbarian);
        let foe = world.player.pos + world.player.forward() * 1.5;
        let mut e = Enemy::new(EnemyKind::Ghoul, false, 1, foe);
        e.quickened = quickened;
        world.combat.enemies.push(e);
        motes(&mut world, Effect::Charm, Some(colour(KEENED_LIGHT)), 4.0)
    };
    let seen = after(keen.lasts);
    assert!((1..=14).contains(&seen), "{seen}");
    assert_eq!(after(0.0), 0);
}

#[test]
fn a_surge_is_drawn_in_from_the_slain_and_mending_shows_in_the_draught() {
    let mut world = quiet(Class::Mage);
    let foe = world.player.pos + world.player.forward();
    world.events = vec![died(foe)];
    world.surge();
    let [ask] = world.particles.asked[..] else {
        panic!("{:?}", world.particles.asked);
    };
    assert_eq!((ask.effect, ask.wait > 0.1), (Effect::Drawn, true));
    // Violet: more blue than red, and more red than green.
    assert!(ask.tint.z > ask.tint.x && ask.tint.x > ask.tint.y);

    let mut world = quiet(Class::Barbarian);
    world.combat.fighter.health = 1.0;
    let cell = (0..BELT_SIZE)
        .find(|&c| world.character.inventory.get(Place::Belt(c)).is_some())
        .expect("a run starts with a potion on the belt");
    world.drink_belt(cell);
    assert_eq!(world.particles.asked.len(), 1);
}

/// Through the world's own tick, from the belt key and from the inventory,
/// where the light waits until the dungeon moves again.
#[test]
fn bracing_shows_beside_the_draught_and_a_refused_one_shows_nothing() {
    let tint = colour(Enchant::Bracing.light());
    for (share, screen) in [(0.1, false), (0.1, true), (1.0, false)] {
        let mut world = quiet(Class::Barbarian);
        world.combat.fighter.gear.bracing = 0.1;
        world.combat.fighter.health = share * world.combat.fighter.max_health;
        let cell = (0..BELT_SIZE)
            .find(|&c| world.character.inventory.get(Place::Belt(c)).is_some())
            .expect("a run starts with a potion on the belt");
        world.inventory_open = screen;
        world.drink_belt(cell);
        assert!(world.particles.asked.iter().all(|a| a.tint != tint));
        world.inventory_open = false;
        let seen = motes(&mut world, Effect::Drawn, Some(tint), 0.5);
        assert_eq!(seen > 0, share < 1.0);
        assert_eq!(world.combat.fighter.knack.ward > 0.0, share < 1.0);
    }
}

/// Worn and fought with, through the world's own tick: what the fight tells
/// of reaches the eye.
#[test]
fn a_leeching_cruel_blade_shows_as_it_bites() {
    let mut world = quiet(Class::Barbarian);
    let foe = world.player.pos + world.player.forward() * 0.8;
    let mut ghoul = Enemy::new(EnemyKind::Ghoul, false, 1, foe);
    ghoul.mind = Mind::Staggered {
        t: 0.0,
        length: 1e6,
    };
    (ghoul.health, ghoul.stats.max_health) = (1e5, 1e5);
    world.combat.enemies.push(ghoul);
    (world.combat.fighter.gear.leech, world.combat.fighter.health) = (0.05, 20.0);
    world.combat.fighter.gear.cruel = 0.2;
    let mut input = InputState::default();
    let (mut charms, mut drawn) = (0, 0);
    for i in 0..240 {
        input.key(crate::world::ATTACK_KEYS[0], i % 2 == 0);
        world.tick(&input, DT);
        input.end_tick();
        charms = charms.max(world.particles.count(Effect::Charm));
        drawn = drawn.max(world.particles.count(Effect::Drawn));
    }
    assert!((1..=4).contains(&charms), "{charms}");
    assert!((1..=4).contains(&drawn), "{drawn}");
}

/// What the world asks for by itself, tick by tick, with the boss set by
/// hand: how it gets home and mends is the fight's.
#[test]
fn a_boss_lets_go_a_few_motes_as_it_mends_at_home_and_none_on_the_way() {
    let tint = colour(Enchant::Vigil.light());
    let asked = |mind: Mind, share: f32, moving: bool, off: f32| {
        let mut world = quiet(Class::Barbarian);
        let at = world.player.pos + world.player.forward() * off;
        let mut boss = Enemy::new(EnemyKind::Lord, false, 5, at);
        boss.mind = mind;
        boss.health = share * boss.stats.max_health;
        if moving {
            boss.prev_pos = at - Vec2::X * 0.05;
        }
        world.combat.enemies.push(boss);
        let mut motes = 0;
        for _ in 0..120 {
            world.particles.asked.clear();
            world.stir(DT);
            let asked = &world.particles.asked;
            motes += asked.iter().filter(|a| a.tint == tint).count();
        }
        motes
    };
    let home = Mind::Returning { t: 1.0 };
    let mends = asked(home, 0.3, false, 5.0);
    assert!((14..=45).contains(&mends), "{mends}");
    assert_eq!(asked(home, 0.3, true, 5.0), 0, "still on its way");
    assert_eq!(asked(home, 1.0, false, 5.0), 0, "whole");
    assert_eq!(asked(home, 0.3, false, FAR + 1.0), 0, "too far to see");
    assert_eq!(asked(Mind::Chasing, 0.3, false, 5.0), 0, "in the fight");

    // Turning for home kicks up dust, and a last few show it is whole.
    let (kind, pos) = (EnemyKind::Lord, FOE);
    let p = seen(&[Event::EnemyWithdrew { kind, pos }]);
    assert!(p.asked.iter().all(|a| a.effect == Effect::Dust) && p.asked.len() == 1);
    let p = seen(&[Event::EnemyRestored { kind, pos }]);
    assert!(p.asked.iter().all(|a| a.tint == tint));
    assert_eq!(p.asked.len(), RESTORED as usize);
}
