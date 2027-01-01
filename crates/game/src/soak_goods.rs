//! Handles goods hard and without sense, through the real keys, clicks and
//! screens: worn, moved, dropped, taken up, bought, sold, bought back, drunk,
//! bargained away at altars and carried between floors. After every tick each item is in one place
//! and as it was, every coin is accounted for, and the fight's numbers are
//! those the character's gear makes.

use std::collections::BTreeMap;

use engine::{InputState, KeyCode, MouseButton, glam::Vec2};

use crate::{
    altars::{Altar, Bargain},
    grid::TileGrid,
    inventory_ui::Layout,
    items::{BACKPACK_SIZE, BELT_SIZE, Class, Item, Place, Slot},
    loot::{self, Source},
    relics::Relic,
    rest::Kind,
    rng::Rng,
    run::Run,
    shop::{Keeper, Stock, value},
    shop_ui::ShopLayout,
    town::Role,
    traits::{self, Trait},
    world::{Phase, World},
};

const DT: f32 = 1.0 / 60.0;
const SCREEN: (u32, u32) = (1280, 720);

/// Where an item is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum At {
    Carried(Place),
    Ground,
    /// On a keeper's stall.
    Stall(Keeper),
    /// Sold to a keeper this visit, to be bought back.
    Sold(Keeper),
}

fn stocks(world: &World) -> Vec<(Keeper, &Stock)> {
    world.town.as_ref().map_or(Vec::new(), |t| {
        vec![
            (Keeper::Merchant, &t.stock),
            (Keeper::Jeweller, &t.jewels),
            (Keeper::Smuggler, &t.contraband),
        ]
    })
}

/// Every item there is and where, by id.
fn holdings(world: &World, what: &str) -> BTreeMap<u32, (At, Item)> {
    let mut all = BTreeMap::new();
    let mut put = |at: At, item: &Item| {
        let was = all.insert(item.id.0, (at, item.clone()));
        assert!(was.is_none(), "{what}: two of {item:?}: {at:?}, {was:?}");
    };
    for (place, item) in world.character.inventory.items() {
        put(At::Carried(place), item);
    }
    for lying in world.ground.items() {
        put(At::Ground, &lying.item);
    }
    for (keeper, stock) in stocks(world) {
        for item in &stock.items {
            put(At::Stall(keeper), item);
        }
        for item in &stock.sold {
            put(At::Sold(keeper), item);
        }
    }
    all
}

/// The rules every inventory and fight keeps.
fn check(world: &mut World, what: &str) {
    let ch = &world.character;
    let inv = &ch.inventory;
    for (place, item) in inv.items() {
        match place {
            Place::Equipped(slot) => {
                assert!(item.slots().contains(&slot), "{what}: {item:?} in {slot:?}");
                assert_eq!(traits::refuses(ch, item), None, "{what}: {item:?}");
            }
            Place::Belt(_) => assert!(item.is_consumable(), "{what}: {item:?} on the belt"),
            Place::Backpack(_) => {}
        }
    }
    let both = inv.equipped(Slot::MainHand).is_some_and(Item::two_handed);
    assert!(
        !both || inv.equipped(Slot::OffHand).is_none(),
        "{what}: three hands"
    );
    let relics = inv.worn().filter_map(Relic::of_item).count();
    assert!(relics <= 1, "{what}: {relics} relics on");

    for lying in world.ground.items() {
        let (x, y) = crate::combat::tile_of(lying.pos);
        assert!(!world.floor.blocks(x, y), "{what}: {lying:?} in a wall");
    }

    let f = &world.combat.fighter;
    for (now, most, name) in [
        (f.health, f.max_health, "health"),
        (f.mana, f.max_mana, "mana"),
        (f.stamina, f.max_stamina, "stamina"),
    ] {
        assert!(
            now.is_finite() && most.is_finite(),
            "{what}: {name} {now}/{most}"
        );
        assert!((0.0..=most).contains(&now), "{what}: {name} {now}/{most}");
    }
    if matches!(world.phase, Phase::Dead { .. }) {
        return;
    }
    // What the fight goes by is what the character's gear, level and perks
    // make it.
    let fought_with = f.clone();
    world.apply_gear();
    assert_eq!(fought_with, world.combat.fighter, "{what}: stale");
    let ch = &world.character;
    let spent: i32 =
        ch.base.0.iter().sum::<i32>() - ch.class.base_attributes().0.iter().sum::<i32>();
    assert_eq!(
        spent + ch.points as i32,
        3 * (ch.level as i32 - 1),
        "{what}: points"
    );
}

/// What may be gone, and what the coin must come to, from one tick to the
/// next.
fn account(before: &Before, after: &BTreeMap<u32, (At, Item)>, world: &World, what: &str) {
    let struck = before
        .bargain
        .filter(|&(altar, _)| world.combat.altars[altar].spent)
        .map(|(_, bargain)| bargain);
    if before.bargain.is_some() {
        // One thing is given, laid on the floor, by three of the bargains.
        let gives = [Bargain::Relic, Bargain::Exchange, Bargain::Purse];
        let new = after
            .iter()
            .filter(|(id, _)| !before.items.contains_key(id));
        let given: Vec<_> = new.map(|(_, (at, _))| *at).collect();
        let due = usize::from(struck.is_some_and(|b| gives.contains(&b)));
        assert_eq!(given, vec![At::Ground; due], "{what}: {struck:?}");
    }
    let moved_floor = before.floor != (world.run.depth, world.town.is_some());
    let mut coin = i128::from(before.coin);
    let mut handed = 0i128;
    let bartering = traits::barters(&world.character);
    let mut bought = 0i128;
    for (id, (at, item)) in &before.items {
        let now = after.get(id);
        if let Some((_, same)) = now {
            assert_eq!(same, item, "{what}: changed");
        }
        match (at, now.map(|n| n.0)) {
            (At::Carried(place), None) if struck == Some(Bargain::Exchange) => {
                assert_eq!(*place, Place::Equipped(Slot::MainHand), "{what}: {item:?}");
            }
            (At::Carried(place), None) => {
                assert!(
                    item.is_consumable() && before.dealing.is_none(),
                    "{what}: lost {item:?} from {place:?}"
                );
                // One dragged from the pack may land on the belt and be used
                // there in one tick.
                assert!(
                    matches!(place, Place::Belt(_)) || before.held == Some(*place),
                    "{what}: used {item:?} at {place:?}"
                );
            }
            (At::Ground | At::Stall(_) | At::Sold(_), None) => {
                assert!(moved_floor, "{what}: lost {item:?} from {at:?}");
            }
            (At::Carried(_), Some(At::Sold(keeper))) => {
                assert_eq!(before.dealing, Some(keeper), "{what}");
                coin += i128::from(keeper.sell_price(item).unwrap());
            }
            // Only treasure handed over as payment joins a keeper's goods.
            (At::Carried(_), Some(At::Stall(keeper))) => {
                assert_eq!(before.dealing, Some(keeper), "{what}");
                assert!(bartering && item.is_valuable(), "{what}: {item:?}");
                handed += i128::from(value(item));
            }
            (At::Stall(keeper), Some(At::Carried(_))) => {
                assert_eq!(before.dealing.as_ref(), Some(keeper), "{what}");
                bought += i128::from(before.asks[id]);
            }
            // Bought back for coin alone, by one who barters too.
            (At::Sold(keeper), Some(At::Carried(_))) => {
                assert_eq!(before.dealing.as_ref(), Some(keeper), "{what}");
                coin -= i128::from(before.asks[id]);
            }
            (At::Carried(_) | At::Ground, Some(At::Carried(_) | At::Ground)) => {}
            (_, Some(now)) => assert_eq!(*at, now, "{what}: {item:?}"),
        }
    }
    assert!(handed == 0 || bought > 0, "{what}: handed over for nothing");
    let now = i128::from(world.character.currency);
    if before.dealing.is_some() && bartering && bought > 0 {
        assert!(
            i128::from(before.coin) - now + handed >= bought,
            "{what}: for nothing"
        );
    } else if before.dealing.is_some() {
        assert_eq!(
            now,
            coin - bought,
            "{what}: coin from {} buying {bought}",
            before.coin
        );
    } else if struck == Some(Bargain::Purse) {
        assert!(
            before.coin > 0 && now == 0,
            "{what}: {now} left of the purse"
        );
    } else if struck == Some(Bargain::Bell) {
        // Each secret room it shows is found, and pays as one is.
        assert!(now >= i128::from(before.coin), "{what}: coin");
    } else if before.paused {
        assert_eq!(now, i128::from(before.coin), "{what}: coin");
    }
}

/// How things stood before a tick.
struct Before {
    items: BTreeMap<u32, (At, Item)>,
    asks: BTreeMap<u32, u64>,
    coin: u64,
    floor: (u32, bool),
    dealing: Option<Keeper>,
    /// The altar being bargained at, and what it offers.
    bargain: Option<(usize, Bargain)>,
    paused: bool,
    /// What the inventory screen has in hand.
    held: Option<Place>,
}

impl Before {
    fn of(world: &World, what: &str) -> Self {
        Before {
            items: holdings(world, what),
            asks: stocks(world)
                .into_iter()
                .flat_map(|(k, s)| {
                    let ch = &world.character;
                    let goods = s.items.iter().map(move |i| (i.id.0, k.asks(ch, s, i)));
                    let sold = s.sold.iter();
                    goods.chain(sold.map(move |i| (i.id.0, k.sell_price(i).unwrap())))
                })
                .collect(),
            coin: world.character.currency,
            floor: (world.run.depth, world.town.is_some()),
            dealing: world.dealing.and_then(Role::keeper),
            bargain: world
                .bargain
                .and_then(|i| Some((i, world.terms(i)?.bargain))),
            paused: world.inventory_open || world.character_open || world.bargain.is_some(),
            held: world.screen.held(),
        }
    }
}

fn anywhere(rng: &mut Rng) -> Place {
    match rng.below(10) {
        0..=3 => Place::Backpack(rng.below(BACKPACK_SIZE)),
        4 => Place::Backpack(rng.below(6)),
        5 | 6 => Place::Belt(rng.below(BELT_SIZE)),
        _ => Place::Equipped(*rng.pick(&Slot::ALL)),
    }
}

/// Stands the player a little short of `at`, looking at it.
fn stand_before(world: &mut World, at: Vec2, back: f32) {
    for i in 0..16 {
        let from = at + Vec2::from_angle(i as f32 * 0.4) * back;
        let (x, y) = (from.x.floor() as i32, from.y.floor() as i32);
        if !world.floor.blocks(x, y) {
            world.player = crate::player::Player::new(from, 0.0);
            let to = at - from;
            world.player.yaw = to.x.atan2(-to.y);
            return;
        }
    }
}

/// The keys and clicks of one tick, and what else befalls the player first.
fn act(world: &mut World, rng: &mut Rng, input: &mut InputState) -> String {
    let mut done = Vec::new();
    let mut keys = Vec::new();
    let click = |input: &mut InputState, rng: &mut Rng, at: Vec2, done: &mut Vec<String>| {
        input.set_cursor_pos(Some(at));
        let which = rng.below(5);
        if which < 2 {
            input.mouse_button(MouseButton::Left, true);
        } else if which < 4 {
            input.mouse_button(MouseButton::Right, true);
        }
        done.push(format!("mouse {which} at {at}"));
    };
    let screen_keys = [
        KeyCode::ArrowUp,
        KeyCode::ArrowDown,
        KeyCode::ArrowLeft,
        KeyCode::ArrowRight,
        KeyCode::Enter,
        KeyCode::Space,
        KeyCode::KeyX,
    ];
    if let Some(role) = world.dealing {
        let l = ShopLayout::new(SCREEN.0, SCREEN.1);
        if rng.chance(0.7) {
            let at = if role.keeper().is_none() || rng.chance(0.5) {
                // As often as not near the top, where the little there is
                // to buy back lies.
                let rows = if rng.chance(0.5) {
                    3
                } else {
                    l.list.rows.len()
                };
                l.list.rows[rng.below(rows)].center()
            } else {
                // And as often as not at something there is to sell.
                let carried: Vec<_> = world.character.inventory.items().map(|i| i.0).collect();
                let place = if carried.is_empty() || rng.chance(0.5) {
                    anywhere(rng)
                } else {
                    *rng.pick(&carried)
                };
                l.cell(place).unwrap().center()
            };
            click(input, rng, at, &mut done);
        }
        if rng.chance(0.05) {
            input.set_cursor_pos(Some(rng.pick(&[l.list.up, l.list.down]).center()));
            input.mouse_button(MouseButton::Left, true);
        }
        // Never with a click: the two would be two dealings in one tick.
        if done.is_empty() {
            // Tab turns between what is for sale and what was sold.
            keys.push(if rng.chance(0.3) {
                KeyCode::Tab
            } else {
                *rng.pick(&screen_keys)
            });
        }
        if rng.chance(0.02) {
            keys.push(KeyCode::Escape);
        }
    } else if world.bargain.is_some() {
        keys.push(*rng.pick(&[
            KeyCode::KeyE,
            KeyCode::Enter,
            KeyCode::KeyI,
            KeyCode::KeyM,
            KeyCode::Escape,
        ]));
    } else if world.inventory_open {
        let l = Layout::new(SCREEN.0, SCREEN.1);
        if rng.chance(0.8) {
            let at = match rng.below(20) {
                0 => rng.pick(&l.plus).center(),
                1 => Vec2::new(rng.range(0.0, 1280.0), rng.range(0.0, 720.0)),
                _ => l.cell(anywhere(rng)).unwrap().center(),
            };
            click(input, rng, at, &mut done);
        }
        if rng.chance(0.15) {
            keys.push(KeyCode::ShiftLeft);
        }
        if done.is_empty() {
            keys.push(*rng.pick(&screen_keys));
        }
        if rng.chance(0.03) {
            keys.push(*rng.pick(&[KeyCode::KeyI, KeyCode::Escape, KeyCode::KeyC]));
        }
    } else if world.character_open {
        keys.push(*rng.pick(&[
            KeyCode::KeyI,
            KeyCode::Escape,
            KeyCode::KeyC,
            KeyCode::Tab,
            KeyCode::ArrowDown,
        ]));
    } else if world.phase == Phase::Playing {
        let depth = world.run.depth;
        match rng.below(20) {
            0..=3 => keys.push(KeyCode::KeyI),
            4 => keys.push(KeyCode::KeyC),
            5..=7 => keys.push(crate::potions::BELT_KEYS[rng.below(BELT_SIZE)]),
            8 | 9 if !world.ground.items().is_empty() => {
                let i = rng.below(world.ground.items().len());
                let at = world.ground.items()[i].pos;
                stand_before(world, at, 0.4);
                keys.push(KeyCode::KeyE);
                done.push("takes".to_string());
            }
            10 if world.town.is_none() => {
                let from = *rng.pick(&[
                    Source::Chest { secret: true },
                    Source::Trove(loot::Trove::Reliquary),
                    Source::Enemy {
                        kind: crate::combat::EnemyKind::Lord,
                        elite: false,
                    },
                ]);
                let who = crate::classes::Wearer::of(&world.character);
                let mut items = loot::roll(from, depth, who, rng, &mut world.ids);
                if rng.chance(0.4) {
                    let id = world.ids.next();
                    items.push(crate::waystone::stone(id, depth));
                }
                if rng.chance(0.4) {
                    let make = *rng.pick(&loot::FOR_ANYONE);
                    items.push(make(&mut loot::Smith::new(rng, &mut world.ids, who, depth)));
                }
                if rng.chance(0.3) {
                    let relic = *rng.pick(&Relic::ALL);
                    items.push(loot::relic(relic, who, depth, rng, &mut world.ids));
                }
                world.drop_at_feet(items);
                done.push("finds".to_string());
            }
            11 => {
                let by = [30, 300, 5_000][rng.below(3)];
                world.gain_xp(by * u64::from(depth));
                done.push(format!("learns {by}"));
            }
            12 => {
                let f = &mut world.combat.fighter;
                f.health = rng.range(1.0, f.max_health.max(1.01));
                f.mana = rng.range(0.0, f.max_mana);
                f.stamina = rng.range(0.0, f.max_stamina);
            }
            13 => {
                let kind = *rng.pick(&Kind::ALL);
                world.begin_rest(kind);
                done.push(format!("rests {kind:?}"));
            }
            14 => {
                keys.push(*rng.pick(&[KeyCode::KeyR, KeyCode::KeyF, KeyCode::KeyZ, KeyCode::KeyX]))
            }
            15 if world.town.is_none() => {
                world.character.trait_state.rage = 120.0;
                for _ in 0..rng.below(30) {
                    let kill = traits::Kill {
                        kind: crate::combat::EnemyKind::Skeleton,
                        elite: false,
                        magic: true,
                        counts: true,
                    };
                    traits::on_kill(&mut world.character, kill);
                }
                world.apply_gear();
                done.push("kills".to_string());
            }
            16 if rng.chance(0.3) => {
                if world.town.is_none() {
                    let (x, y) = world.floor.stairs;
                    world.player =
                        crate::player::Player::new(Vec2::new(x as f32 + 0.5, y as f32 + 0.5), 0.0);
                    keys.push(KeyCode::KeyE);
                    done.push("stairs".to_string());
                } else {
                    let at = world.portal.unwrap().pos;
                    stand_before(world, at, 0.9);
                    keys.push(KeyCode::KeyE);
                }
            }
            17 if world.portal.is_some_and(|p| p.open() >= 1.0) && world.town.is_none() => {
                let at = world.portal.unwrap().pos;
                stand_before(world, at, 0.9);
                keys.push(KeyCode::KeyE);
                done.push("portal".to_string());
            }
            17..=19 if world.town.is_some() => {
                let npc = *rng.pick(&world.town.as_ref().unwrap().npcs);
                let (s, c) = npc.yaw.sin_cos();
                let facing = Vec2::new(s, -c);
                let back = if npc.role.keeper().is_some() {
                    1.75
                } else {
                    1.0
                };
                world.player = crate::player::Player::new(
                    npc.pos + facing * back,
                    (-facing).x.atan2(facing.y),
                );
                keys.push(KeyCode::KeyE);
                done.push(format!("{:?}", npc.role));
            }
            18 if rng.chance(0.1) => {
                world.combat.fighter.health = 0.0;
                world.die();
                done.push("dies".to_string());
            }
            19 => {
                world.combat.altars.push(Altar {
                    pos: world.player.pos + world.player.forward(),
                    yaw: 0.0,
                    seed: rng.next_u64(),
                    spent: false,
                });
                world.character.currency += [0, 500][rng.below(2)];
                world.approach_altar(world.combat.altars.len() - 1);
                return "turns to an altar".to_string();
            }
            _ => keys.push(KeyCode::KeyW),
        }
        if rng.chance(0.2) {
            keys.push(crate::potions::BELT_KEYS[rng.below(BELT_SIZE)]);
        }
        if world.town.is_some() && rng.chance(0.1) {
            world.character.currency += [50, 1_000, 100_000][rng.below(3)];
        }
    } else if matches!(world.phase, Phase::Dead { .. }) {
        keys.push(KeyCode::Enter);
    }
    for &key in &keys {
        input.key(key, true);
    }
    format!("{} {keys:?}", done.join(", "))
}

fn handle(seed: u64, steps: u32) {
    let mut rng = Rng::for_floor(seed, 1, 0x600D5);
    let all: Vec<_> = Class::ALL
        .into_iter()
        .map(|c| (c, None))
        .chain(Trait::ALL.into_iter().map(|t| (t.class(), Some(t))))
        .collect();
    let (class, run_trait) = all[seed as usize % all.len()];
    let depth = *rng.pick(&[1, 2, 4, 9, 14, 40]);
    let mut world = World::with_trait(Run::at_depth(seed, depth), class, run_trait);
    world.character.permadeath = false;
    if rng.chance(0.5) {
        world.enter_town(depth);
    }
    let mut trail: Vec<String> = Vec::new();
    for step in 0..steps {
        // The fight has tests of its own: nobody is home here.
        world.combat.enemies.clear();
        let mut input = InputState::default();
        let doing = act(&mut world, &mut rng, &mut input);
        let name = format!("seed {seed} {class:?} {run_trait:?} step {step}: {doing}");
        trail.push(doing);
        let before = Before::of(&world, &name);
        // Screens change on the press; a rest, a fade and a fall take a while.
        // An altar's card is up a moment before it can be struck.
        let playing = world.phase == Phase::Playing && world.bargain.is_none();
        for _ in 0..if playing { 1 } else { 12 } {
            world.tick(&input, DT);
            input.end_tick();
            if before.bargain.is_some() && world.bargain.is_none() {
                break;
            }
        }
        let from = trail.len().saturating_sub(6);
        let name = format!("{name}\n  after {:#?}", &trail[from..]);
        let after = holdings(&world, &name);
        account(&before, &after, &world, &name);
        check(&mut world, &name);
        if rng.chance(0.03) {
            world.draw_ui(&mut engine::Ui::new(SCREEN.0, SCREEN.1));
        }
    }
}

#[test]
fn nothing_is_made_or_lost_however_goods_are_handled() {
    std::thread::scope(|threads| {
        for from in 0..4 {
            threads.spawn(move || (from..352).step_by(4).for_each(|seed| handle(seed, 400)));
        }
    });
}
