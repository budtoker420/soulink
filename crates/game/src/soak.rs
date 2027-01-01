//! Plays every class with every trait for a while, hard and without sense:
//! what each brings (allies, poison, smoke, pistols, particles, relics,
//! bargains, saves) has tests of its own, and this is for where they meet.

use engine::{InputState, KeyCode, Ui, glam::Vec2};

use crate::{
    classes::Wearer,
    grid::TileGrid,
    items::{
        AttackKind, Attributes, Class, Consumable, Item, ItemId, ItemKind, Place, Rarity, Slot,
        WeaponKind,
    },
    relics::Relic,
    rng::Rng,
    run::Run,
    save::format::Save,
    traits::{self, Trait},
    world::World,
};

const DT: f32 = 1.0 / 60.0;
/// What the player leans on: every key that does something in a fight.
const KEYS: [KeyCode; 12] = [
    KeyCode::KeyF,
    KeyCode::KeyF,
    KeyCode::KeyF,
    KeyCode::KeyF,
    KeyCode::KeyQ,
    KeyCode::Space,
    KeyCode::KeyR,
    KeyCode::KeyZ,
    KeyCode::KeyX,
    KeyCode::KeyW,
    KeyCode::Digit1,
    KeyCode::Digit2,
];

/// What is on the belt beside the smoke bomb, each for a second and a half.
const BY_TURNS: [Consumable; 6] = [
    Consumable::VenomVial,
    Consumable::FightersTonic,
    Consumable::FrostFlask,
    Consumable::BarbedOil,
    Consumable::BlackCandle,
    Consumable::FloorChart,
];

fn on_the_belt(world: &mut World, cell: usize, what: Consumable) {
    let at = Place::Belt(cell);
    world.character.inventory.clear(at);
    let item = Item {
        id: ItemId(1_000_000 + cell as u32),
        name: what.def().name.to_string(),
        rarity: Rarity::Common,
        kind: ItemKind::Consumable(what),
        bonuses: Attributes::ZERO,
        item_level: 1,
        enchants: Vec::new(),
        modifiers: Vec::new(),
    };
    assert!(world.character.inventory.restore(at, item));
}

/// Strikes the bargain at the floor's altar, if there is one and nobody
/// about, and takes up what it gives.
fn bargain(world: &mut World) {
    let Some(altar) = world.combat.altars.first().copied() else {
        return;
    };
    let start = world.player;
    let before = Vec2::new(altar.yaw.sin(), -altar.yaw.cos());
    world.player = crate::player::Player::new(altar.pos + before, 0.0);
    world.character.currency = 1_000;
    world.approach_altar(0);
    if world.bargain.is_some() {
        let mut input = InputState::default();
        for tick in 0..40 {
            input.key(KeyCode::KeyE, tick == 30);
            world.tick(&input, DT);
            input.end_tick();
        }
        assert!(world.combat.altars[0].spent && world.bargain.is_none());
        for gift in std::mem::take(&mut world.ground).items() {
            let at = world.character.inventory.add(gift.item.clone()).unwrap();
            let _ = world.character.inventory.equip(at);
        }
        world.apply_gear();
    }
    world.player = start;
}

/// `seconds` of standing up to whatever is nearest, the player kept alive
/// and in reach of it. Returns how many fell.
fn brawl(world: &mut World, seconds: f32, rng: &mut Rng, what: &str) -> u32 {
    let mut input = InputState::default();
    let kills = world.kills;
    let far = world
        .held()
        .is_some_and(|k| k.attack() != AttackKind::Melee);
    for tick in 0..(seconds / DT) as u32 {
        if tick % 90 == 0 {
            on_the_belt(world, 0, Consumable::SmokeBomb);
            on_the_belt(world, 1, BY_TURNS[(tick / 90) as usize % BY_TURNS.len()]);
        }
        let me = world.player.pos;
        let near = |p: Vec2| p.distance_squared(me);
        let foe = world
            .combat
            .enemies
            .iter()
            .filter(|e| e.is_alive())
            .min_by(|a, b| near(a.pos).total_cmp(&near(b.pos)))
            .map(|e| (e.pos, e.stats.radius));
        let Some((foe, radius)) = foe else { break };
        // Every so often straight to it, wherever it is.
        let stand = if far { 2.0 } else { radius + 0.6 };
        if tick % 45 == 0 && me.distance(foe) > stand + 0.3 {
            for i in 0..16 {
                let at = foe + Vec2::from_angle(i as f32 * 0.4) * stand;
                if !world.floor.blocks(at.x.floor() as i32, at.y.floor() as i32) {
                    world.player.pos = at;
                    break;
                }
            }
        }
        let to = foe - world.player.pos;
        world.player.yaw = to.x.atan2(-to.y);
        let fighter = &mut world.combat.fighter;
        // More than any one blow down there takes.
        fighter.health = 10_000.0;
        fighter.mana = fighter.max_mana;
        let key = *rng.pick(&KEYS);
        input.key(key, rng.chance(0.6));
        world.tick(&input, DT);
        input.end_tick();
        // Without a sound device the world makes no cues, and each has
        // limits of its own that only show when it is made.
        let hand = crate::sound::Hand::of(world.held());
        let _ = crate::sound::cues_for(&world.events, hand);

        let p = world.player.pos;
        assert!(p.is_finite(), "{what} tick {tick}: the player at {p}");
        let wall = world.floor.blocks(p.x.floor() as i32, p.y.floor() as i32);
        assert!(!wall, "{what} tick {tick}: in a wall at {p}");
        let f = &world.combat.fighter;
        for n in [f.health, f.mana, f.stamina, world.player.yaw] {
            assert!(n.is_finite() && n >= -10.0, "{what} tick {tick}: {n}");
        }
        for e in &world.combat.enemies {
            assert!(e.pos.is_finite() && e.health.is_finite(), "{what} {e:?}");
        }
        if tick % 240 == 0 {
            world.draw_ui(&mut Ui::new(1280, 720));
        }
    }
    world.combat.fighter.health = world.combat.fighter.max_health;
    world.kills - kills
}

#[test]
fn every_class_with_every_trait_fights_down_and_is_saved_and_carried_on() {
    let all: Vec<(Class, Option<Trait>, Option<WeaponKind>)> = Class::ALL
        .into_iter()
        .flat_map(|class| {
            let own = Trait::ALL.into_iter().filter(move |t| t.class() == class);
            std::iter::once(None)
                .chain(own.map(Some))
                .flat_map(move |t| {
                    let kinds = traits::specialties(class, t);
                    let picks = kinds.iter().copied().map(Some);
                    let none = kinds.is_empty().then_some(None);
                    picks.chain(none).map(move |weapon| (class, t, weapon))
                })
        })
        .collect();
    assert!(all.len() > Class::ALL.len() + Trait::ALL.len());
    std::thread::scope(|threads| {
        for (n, &(class, run_trait, weapon)) in all.iter().enumerate() {
            threads.spawn(move || {
                let what = format!("{class:?} {run_trait:?} {weapon:?}");
                let mut rng = Rng::for_floor(91, 1, n as u64);
                let mut felled = 0;
                // Three runs of each, since one may be short of enemies.
                for go in 0..9 {
                    let depth = [1, 4, 8][go % 3];
                    let run = Run::at_depth((40 + n + 100 * (go / 3)) as u64, depth);
                    let mut world = World::with_specialty(run, class, run_trait, weapon);
                    // Every other go with all there is to learn, one side of
                    // each pick and then the other.
                    world.gain_xp(if go % 2 == 0 { 70_000 } else { 4_000 });
                    crate::training::learn_all(&mut world.character, go / 2 % 2);
                    world.apply_gear();
                    // Two of the three runs with a relic on.
                    if go >= 3 {
                        let who = Wearer::of(&world.character);
                        let mut fit = Relic::ALL.into_iter().filter(|r| r.suits(who)).cycle();
                        assert!(world.give_relic(fit.nth(n + go).unwrap()), "{what}");
                    }
                    bargain(&mut world);
                    felled += brawl(&mut world, 12.0, &mut rng, &what);

                    let save = world.to_save(0).expect("a run in play is saved");
                    let text = save.to_text();
                    let read = Save::parse(&text).unwrap_or_else(|e| panic!("{what}: {e}"));
                    let mut back = World::from_save(&read);
                    assert_eq!(back.character.class, class, "{what}");
                    assert_eq!(back.character.run_trait, run_trait, "{what}");
                    assert_eq!(back.character.specialty, weapon, "{what}");
                    let hand = Slot::MainHand;
                    let held = |w: &World| w.character.inventory.equipped(hand).cloned();
                    assert_eq!(held(&back), held(&world), "{what}");
                    felled += brawl(&mut back, 3.0, &mut rng, &what);

                    back.enter_town(depth + 1);
                    for _ in 0..30 {
                        back.tick(&InputState::default(), DT);
                    }
                }
                assert!(felled > 0, "{what}: nothing fell");
            });
        }
    });
}
