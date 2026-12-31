//! Death that is not the end (spec 4.7): a character made with permadeath
//! off ([`crate::items::Character::permadeath`]) who falls in the dungeon
//! wakes in [Town], whole and with all they carried but their coin, and the
//! town's portal leads back to somewhere safe near where they fell.
//!
//! The floor they fell on is kept as a visit by waystone keeps one (see
//! [`crate::waystone`]), with the fight on it over: whoever was after them
//! waits where it stood, as hurt as it was, and a floor's boss is back where
//! it waits and whole. They come back to it at a place they had seen, as
//! near to where they fell as nothing still up could notice them from (see
//! [`safe_spot`]), out of a portal that shuts behind them.
//!
//! The coin is gone at the moment of death, not at the waking: the save
//! written then is of one who has fallen ([`crate::save::format::Save::fallen`]),
//! so closing the game on the death screen takes nothing back.

use std::collections::VecDeque;

use dungeon::{Floor, Tile};
use engine::glam::Vec2;

use crate::{
    combat::{self, Combat},
    explored::Explored,
    grid::TileGrid,
    player::{self, Player},
    town::{PORTAL_RADIUS, Portal},
    waystone::{self, Parked},
    world::{Phase, Travel, World},
};

/// No enemy still up is nearer than this, in tiles, to where a fallen
/// character comes back to the floor, whatever stands between: well past
/// where any of them hears a footfall.
pub const CLEAR: f32 = 5.0;
/// One that could see that place is this many tiles further from it than
/// it notices anyone from.
pub const OUT_OF_SIGHT: f32 = 2.0;
/// The least gap between where they come back and anything solid.
const GAP: f32 = 0.05;

/// What the player is told as they wake with nothing lost.
pub const WOKE: &str = "You wake in town";
/// What the player is told as they wake with their coin gone.
pub const WOKE_POORER: &str = "You wake in town, your coin gone";

/// What the death screen says over a character death is not the end of.
pub const FELL: &str = "YOU FELL";
/// What it says leads on from there.
pub const WAKE_PROMPT: &str = "ENTER  WAKE IN TOWN";

/// The line of the death screen that tells of `coin` lost, if any was.
pub fn loss_line(coin: u64) -> Option<String> {
    (coin > 0).then(|| format!("COIN LOST  {coin}"))
}

/// The yaw of one who looks along `way` (see [`Player::forward`]).
fn yaw_along(way: Vec2) -> f32 {
    way.x.atan2(-way.y)
}

/// Where on `floor` a character who fell at `fell`, facing `yaw`, comes
/// back to, and the way they face there: the middle of a tile of open
/// ground they had seen (`explored`), the nearest on foot over ground they
/// had seen to where they fell, from which nothing still up could notice
/// them. That is no nearer than [`CLEAR`] to any of them, and out of sight
/// of any within [`OUT_OF_SIGHT`] of how far it notices from; nor is it in
/// the room of a boss that still stands, nor on top of a chest, a prop or a
/// trap's plate.
/// They face back the way that leads to where they fell.
///
/// `combat` is the fight as it stands with the floor's enemies stood down
/// ([`Combat::stand_down`]). Where there is no such place, the one that is
/// furthest from all of them is taken; and with nowhere to stand at all,
/// the floor's entrance.
pub fn safe_spot(
    floor: &Floor,
    explored: &Explored,
    combat: &Combat,
    fell: Vec2,
    yaw: f32,
) -> (Vec2, f32) {
    let (w, h) = (floor.width as i32, floor.height as i32);
    let index =
        |(x, y): (i32, i32)| (x >= 0 && y >= 0 && x < w && y < h).then(|| (y * w + x) as usize);
    let centre = |(x, y): (i32, i32)| Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
    let living: Vec<&combat::Enemy> = combat.enemies.iter().filter(|e| e.is_alive()).collect();
    let solids: Vec<(Vec2, f32)> = combat.solids().collect();
    let lair = combat.lair.filter(|_| combat.boss_alive());
    let stands = |tile: (i32, i32)| {
        let at = centre(tile);
        floor.tile(tile.0, tile.1) == Tile::Floor
            && !lair.is_some_and(|lair| lair.has(tile))
            && !crate::traps::on_a_plate(floor, at, player::RADIUS)
            && solids
                .iter()
                .all(|&(c, r)| c.distance(at) >= r + player::RADIUS + GAP)
    };
    let nearest = |at: Vec2| {
        living
            .iter()
            .map(|e| e.pos.distance(at))
            .fold(f32::INFINITY, f32::min)
    };
    let loud = combat.fighter.race.def().noticed.max(1.0);
    let safe = |at: Vec2| {
        living.iter().all(|e| {
            let dist = e.pos.distance(at);
            dist >= CLEAR
                && (dist > e.stats.notice * loud + OUT_OF_SIGHT
                    || !combat::line_of_sight(floor, e.pos, at))
        })
    };

    let start = combat::tile_of(fell);
    // Each tile reached, and the one it was reached from: a step nearer to
    // where they fell.
    let mut from: Vec<Option<(i32, i32)>> = vec![None; (w * h).max(0) as usize];
    let mut queue = VecDeque::new();
    if let Some(i) = index(start)
        && !floor.blocks(start.0, start.1)
    {
        from[i] = Some(start);
        queue.push_back(start);
    }
    let facing = |tile: (i32, i32), came: (i32, i32)| {
        if came == tile {
            yaw
        } else {
            yaw_along(centre(came) - centre(tile))
        }
    };
    // The best of the places that are not safe: the furthest from them all.
    let mut fallback: Option<(f32, Vec2, f32)> = None;
    while let Some(tile) = queue.pop_front() {
        let came = index(tile).and_then(|i| from[i]).unwrap_or(tile);
        if stands(tile) {
            let at = centre(tile);
            if safe(at) {
                return (at, facing(tile, came));
            }
            let clear = nearest(at);
            if fallback.is_none_or(|(best, _, _)| clear > best) {
                fallback = Some((clear, at, facing(tile, came)));
            }
        }
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let next = (tile.0 + dx, tile.1 + dy);
            if let Some(i) = index(next)
                && from[i].is_none()
                && !floor.blocks(next.0, next.1)
                && explored.is_seen(next.0, next.1)
            {
                from[i] = Some(tile);
                queue.push_back(next);
            }
        }
    }
    match fallback {
        Some((_, at, yaw)) => (at, yaw),
        None => {
            let entrance = Player::spawn(floor, floor.entrance);
            (entrance.pos, entrance.yaw)
        }
    }
}

impl World {
    /// The character has fallen, and it is not the end of them: they are
    /// kept at once as one who has fallen, their coin gone (see
    /// [`World::to_save`]), so that nothing done on the death screen, nor
    /// closing the game on it, takes the death back.
    pub(crate) fn fall(&mut self) {
        self.save_now();
    }

    /// What leads on from the death screen of a character death is not the
    /// end of: they wake in [Town] where anyone arrives in it, whole, with
    /// all they carried but their coin, and the town's portal leads back to
    /// the floor they fell on, to somewhere safe near where they fell (see
    /// [`safe_spot`]). The floor is as they left it but for the fight: see
    /// [`Combat::stand_down`]. They come back to it out of a portal that
    /// shuts behind them, if there is room for one.
    ///
    /// One who fell in [Town] itself gets up where they lie.
    pub(crate) fn wake_in_town(&mut self) {
        let lost = std::mem::take(&mut self.character.currency);
        self.inventory_open = false;
        self.character_open = false;
        self.map_up = crate::map_ui::MapUp::Off;
        self.dealing = None;
        self.bargain = None;
        self.rest_hold = None;
        self.travel = Travel::default();
        self.flashes.clear();
        self.combat.fighter.rise();
        if self.town.is_none() {
            let fell = self.player.pos;
            self.combat.stand_down();
            let (pos, yaw) = safe_spot(
                &self.floor,
                &self.explored,
                &self.combat,
                fell,
                self.player.yaw,
            );
            self.open_way_back(pos, yaw);
            let parked = Parked {
                pos,
                yaw,
                state: self.floor_state(),
                live: Some(Box::new(self.take_live())),
            };
            self.arrive_in_town(self.run.depth, true);
            self.parked = Some(parked);
        }
        self.coin_feed
            .note(-i64::try_from(lost).unwrap_or(i64::MAX));
        self.notify(if lost > 0 { WOKE_POORER } else { WOKE });
        self.phase = Phase::Arriving { t: 0.0 };
    }

    /// Stands a portal on this floor at the back of one who is to come back
    /// to it at `pos`, looking along `yaw`: the one they step out of, which
    /// shuts behind them as a waystone's does. A portal a waystone had
    /// called up here is gone, this one in its place; where a boss's portal
    /// stands, or there is no room, there is none.
    fn open_way_back(&mut self, pos: Vec2, yaw: f32) {
        match self.portal {
            Some(portal) if !portal.called => return,
            Some(_) => self.portal_gone(),
            None => {}
        }
        let solids: Vec<(Vec2, f32)> = self
            .combat
            .solids()
            .chain(
                self.combat
                    .enemies
                    .iter()
                    .filter(|e| e.is_alive())
                    .map(|e| (e.pos, e.stats.radius)),
            )
            .collect();
        let forward = Vec2::new(yaw.sin(), -yaw.cos());
        let Some(at) = waystone::call_spot(&self.floor, &solids, pos, -forward) else {
            return;
        };
        self.portal = Some(Portal {
            called: true,
            ..Portal::standing(at, yaw_along(pos - at))
        });
        self.combat.fixed.push((at, PORTAL_RADIUS));
        self.combat.ground_changed();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        combat::Mind,
        items::Place,
        menu::Menu,
        run::Run,
        save::format::Spot,
        town::PORTAL_OPEN_TIME,
        world::{DEATH_PAUSE, FADE_TIME, Used},
    };
    use engine::{InputState, KeyCode, Ui};
    use std::f32::consts::PI;

    const DT: f32 = 1.0 / 60.0;

    /// Ticks `world` `n` times with `keys` pressed on the first and held.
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

    /// A kept run of a character death is not the end of, on a floor at
    /// `depth` with a few enemies on it, all of it seen, the player in the
    /// room furthest from its entrance that has somebody in it, with 500
    /// coin.
    fn deep_in_a_floor(depth: u32) -> World {
        let mut world = (1..200)
            .map(|seed| World::new(Run::at_depth(seed, depth)))
            .find(|w| w.combat.enemies.len() >= 4 && w.floor.rooms.len() >= 4)
            .expect("some floor has a few enemies and a few rooms");
        world.character.permadeath = false;
        world.character.currency = 500;
        world.adopt();
        world.character.currency = 500;
        world.explore_everything();
        let entrance = world.player.pos;
        let far = world
            .combat
            .enemies
            .iter()
            .map(|e| e.pos)
            .max_by(|a, b| a.distance(entrance).total_cmp(&b.distance(entrance)))
            .expect("somebody is on the floor");
        world.player = Player::new(far + Vec2::new(0.0, 0.7), 0.0);
        world
    }

    /// Whoever is within eight tiles sets on the player, who has next to
    /// no health, until they fall. Where they fell.
    fn fall_fighting(world: &mut World) -> Vec2 {
        world.combat.fighter.health = 1.0;
        let here = world.player.pos;
        let mut near = 0;
        for e in &mut world.combat.enemies {
            if e.pos.distance(here) <= 8.0 {
                e.pos = here + Vec2::new(0.6 + 0.01 * near as f32, 0.0);
                e.mind = Mind::Chasing;
                near += 1;
            }
        }
        assert!(near > 0, "somebody is near enough to do it");
        for _ in 0..600 {
            ticks(world, &[], 1);
            world.combat.fighter.health = world.combat.fighter.health.min(1.0);
            if matches!(world.phase, Phase::Dead { .. }) {
                return world.player.pos;
            }
        }
        panic!("the player never fell");
    }

    /// Waits out the death screen's pause and presses on from it.
    fn press_on(world: &mut World) {
        ticks(world, &[], (DEATH_PAUSE / DT).ceil() as u32 + 1);
        ticks(world, &[KeyCode::Enter], 1);
    }

    /// Steps through the portal in reach and out the other side, the fade
    /// in over.
    fn through_the_portal(world: &mut World) {
        let portal = world.portal.expect("a portal is open");
        let (s, c) = portal.yaw.sin_cos();
        world.player = Player::new(portal.pos + Vec2::new(s, -c) * 0.9, portal.yaw + PI);
        assert_eq!(world.use_in_town(), Some(Used::Portal));
        ticks(world, &[], (2.0 * FADE_TIME / DT).ceil() as u32 + 4);
        assert_eq!(world.phase, Phase::Playing);
    }

    #[test]
    fn one_who_falls_wakes_in_town_whole_with_all_they_carried_and_no_coin() {
        let mut world = deep_in_a_floor(3);
        world.kills = 7;
        let carried: Vec<(Place, crate::items::Item)> = world
            .character
            .inventory
            .items()
            .map(|(place, item)| (place, item.clone()))
            .collect();
        assert!(!carried.is_empty());
        let (level, slot) = (world.character.level, world.session.slot.clone());
        fall_fighting(&mut world);
        assert!(world.combat.fighter.is_dead());

        // The death screen is theirs: it says they fell, what it cost and
        // what comes next, and nothing of a new character.
        assert_eq!(world.session.slot, slot, "the save is not gone");
        assert_eq!(world.session.saves.carried(), 0, "nothing is passed on");
        ticks(&mut world, &[KeyCode::Enter], 5);
        assert!(matches!(world.phase, Phase::Dead { .. }), "the pause holds");
        let mut ui = Ui::new(1280, 720);
        world.draw_ui(&mut ui);
        assert!(!ui.is_empty());

        press_on(&mut world);
        assert_eq!(world.session.menu, None, "no race screen");
        assert!(world.town.is_some(), "in town");
        assert_eq!(world.phase, Phase::Arriving { t: 0.0 });
        let fighter = &world.combat.fighter;
        assert!(!fighter.is_dead());
        assert_eq!(fighter.health, fighter.max_health);
        assert_eq!(fighter.mana, fighter.max_mana);
        assert_eq!(fighter.stamina, fighter.max_stamina);
        assert_eq!(world.character.currency, 0);
        assert_eq!(world.coin_feed.change, -500);
        assert_eq!(world.notice(), Some(WOKE_POORER));
        let now: Vec<(Place, crate::items::Item)> = world
            .character
            .inventory
            .items()
            .map(|(place, item)| (place, item.clone()))
            .collect();
        assert_eq!(now, carried, "every item where it was");
        assert_eq!((world.character.level, world.kills), (level, 7));
        assert_eq!(world.run.depth, 3);
        assert_eq!(world.session.slot, slot);

        // And they can walk about as anyone in town, up to its portal.
        ticks(&mut world, &[], (FADE_TIME / DT).ceil() as u32 + 2);
        assert_eq!(world.phase, Phase::Playing);
        let before = world.player.pos;
        ticks(&mut world, &[KeyCode::KeyW], 20);
        assert_ne!(world.player.pos, before);
        let portal = world.portal.expect("the town's portal");
        let (s, c) = portal.yaw.sin_cos();
        world.player = Player::new(portal.pos + Vec2::new(s, -c) * 0.9, portal.yaw + PI);
        assert_eq!(world.prompt().as_deref(), Some("E  Portal back to floor 3"));
    }

    #[test]
    fn a_fall_that_is_not_the_end_is_no_past_run_however_often() {
        let mut world = deep_in_a_floor(3);
        for fall in 1..=3 {
            fall_fighting(&mut world);
            assert_eq!(world.session.saves.past_runs(), [], "fall {fall}");
            press_on(&mut world);
            ticks(&mut world, &[], (FADE_TIME / DT).ceil() as u32 + 2);
            through_the_portal(&mut world);
        }
        assert_eq!(world.session.saves.past_runs(), []);
    }

    #[test]
    fn the_towns_portal_leads_back_to_somewhere_safe_near_where_they_fell() {
        for depth in [1, 3, 7] {
            let mut world = deep_in_a_floor(depth);
            let floor = world.floor.clone();
            let fell = fall_fighting(&mut world);
            let up: Vec<u64> = world
                .combat
                .enemies
                .iter()
                .filter(|e| e.is_alive())
                .map(|e| e.loot_seed)
                .collect();
            let hurt: Vec<f32> = world
                .combat
                .enemies
                .iter()
                .filter(|e| e.is_alive())
                .map(|e| e.health)
                .collect();
            press_on(&mut world);
            through_the_portal(&mut world);

            assert!(world.town.is_none() && world.parked.is_none());
            assert_eq!(world.floor, floor, "the floor they fell on");
            assert_eq!(world.run.depth, depth);
            let me = world.player.pos;
            let tile = combat::tile_of(me);
            assert_eq!(world.floor.tile(tile.0, tile.1), Tile::Floor);
            assert!(world.explored.is_seen(tile.0, tile.1));
            // Whoever was up still is, as hurt as it was, and none the
            // wiser.
            let living: Vec<&combat::Enemy> = world
                .combat
                .enemies
                .iter()
                .filter(|e| e.is_alive())
                .collect();
            assert_eq!(
                living.iter().map(|e| e.loot_seed).collect::<Vec<_>>(),
                up,
                "depth {depth}"
            );
            assert_eq!(living.iter().map(|e| e.health).collect::<Vec<_>>(), hurt);
            for e in &living {
                assert_eq!(e.mind, Mind::Idle, "depth {depth}: {:?}", e.kind);
                let dist = e.pos.distance(me);
                assert!(dist >= CLEAR, "depth {depth}: {:?} at {dist}", e.kind);
                assert!(
                    dist > e.stats.notice + OUT_OF_SIGHT
                        || !combat::line_of_sight(&world.floor, e.pos, me),
                    "depth {depth}: {:?} sees them from {dist}",
                    e.kind
                );
            }
            // Near: no other place they could have been put is nearer on
            // foot, which the straight line can only fall short of.
            assert!(me.distance(fell) > 0.0);
            // Nobody comes for them while they get their bearings.
            ticks(&mut world, &[], 180);
            assert!(world.combat.unnoticed(), "depth {depth}");
            assert_eq!(world.player.pos, me, "nothing shoved them");
            assert!(!world.combat.fighter.is_dead());
        }
    }

    #[test]
    fn they_step_out_of_a_portal_that_shuts_behind_them() {
        let mut world = deep_in_a_floor(3);
        fall_fighting(&mut world);
        press_on(&mut world);
        let parked = world.parked.clone().expect("the floor is kept");
        assert!(parked.live.is_some(), "whole");
        let (stood, _) = parked.state.portal.expect("a portal stands there");
        assert!(parked.state.called, "one that shuts behind them");
        // Behind them or beside them, a pace off: not in their way.
        let forward = Vec2::new(parked.yaw.sin(), -parked.yaw.cos());
        let to_portal = stood - parked.pos;
        assert!((0.8..=1.3).contains(&to_portal.length()));
        assert!(
            to_portal.normalize().dot(forward) <= 1e-3,
            "not in their way"
        );

        let mut input = InputState::default();
        let portal = world.portal.expect("the town's portal");
        let (s, c) = portal.yaw.sin_cos();
        world.player = Player::new(portal.pos + Vec2::new(s, -c) * 0.9, portal.yaw + PI);
        assert_eq!(world.use_in_town(), Some(Used::Portal));
        while !matches!(world.phase, Phase::Arriving { .. }) {
            world.tick(&input, DT);
            input.end_tick();
        }
        assert_eq!(world.player.pos, parked.pos);
        assert!((world.player.yaw - parked.yaw).abs() < 1e-5);
        assert!(world.portal.is_some_and(|p| p.shutting));
        ticks(&mut world, &[], (PORTAL_OPEN_TIME / DT).ceil() as u32 + 2);
        assert_eq!(world.portal, None, "shut and gone");
        assert!(
            !world.combat.fixed.contains(&(stood, PORTAL_RADIUS)),
            "and nothing left to walk into"
        );
    }

    #[test]
    fn a_boss_they_fell_to_is_back_where_it_waits_and_whole() {
        let mut world = (1..200)
            .map(|seed| World::new(Run::at_depth(seed, 5)))
            .find(|w| w.combat.lair.is_some())
            .expect("the last floor of a layer has a boss");
        world.character.permadeath = false;
        world.explore_everything();
        let lair = world.combat.lair.unwrap();
        // In its room with it, the boss half dead and after them.
        world.player = Player::new(lair.home + Vec2::new(0.0, 1.5), 0.0);
        let whole = {
            let boss = world
                .combat
                .enemies
                .iter_mut()
                .find(|e| e.kind.is_boss())
                .unwrap();
            boss.health = boss.stats.max_health * 0.5;
            boss.mind = Mind::Chasing;
            boss.pos = lair.home + Vec2::new(0.7, 1.5);
            boss.stats.max_health
        };
        world.combat.fighter.health = 0.0;
        world.die();
        press_on(&mut world);
        through_the_portal(&mut world);

        let boss = world
            .combat
            .enemies
            .iter()
            .find(|e| e.kind.is_boss())
            .unwrap();
        assert_eq!(boss.pos, lair.home);
        assert_eq!(boss.health, whole);
        assert_eq!(boss.mind, Mind::Idle);
        assert!(!lair.holds(world.player.pos), "outside its room");
        assert!(world.combat.boss_alive());
        ticks(&mut world, &[], 120);
        assert!(world.combat.unnoticed());
    }

    #[test]
    fn where_nothing_is_near_they_come_back_where_they_fell() {
        let mut world = World::new(Run::at_depth(3, 2));
        world.combat.enemies.clear();
        let fell = world.player.pos;
        let (at, yaw) = safe_spot(&world.floor, &world.explored, &world.combat, fell, 1.25);
        assert_eq!(combat::tile_of(at), combat::tile_of(fell));
        assert_eq!(yaw, 1.25, "facing as they faced");
    }

    #[test]
    fn they_come_back_only_to_ground_they_had_seen_and_face_the_way_they_came() {
        let mut world = deep_in_a_floor(2);
        // All they have seen is from the entrance.
        let entrance = Player::spawn(&world.floor, world.floor.entrance);
        world.explored = Explored::for_grid(&world.floor);
        world.player = entrance;
        world.look_around();
        // An ogre of a thing on top of them, that sees a long way.
        let fell = world.player.pos;
        world.combat.enemies.truncate(1);
        world.combat.enemies[0].pos = fell + Vec2::new(0.6, 0.0);
        let (at, _) = safe_spot(&world.floor, &world.explored, &world.combat, fell, 0.0);
        let tile = combat::tile_of(at);
        assert!(world.explored.is_seen(tile.0, tile.1));
        assert_eq!(world.floor.tile(tile.0, tile.1), Tile::Floor);
        // With nowhere seen that is safe, it is as far off as they had seen.
        let e = &world.combat.enemies[0];
        let best = (0..world.floor.width as i32)
            .flat_map(|x| (0..world.floor.height as i32).map(move |y| (x, y)))
            .filter(|&(x, y)| world.explored.is_seen(x, y) && world.floor.tile(x, y) == Tile::Floor)
            .map(|(x, y)| e.pos.distance(Vec2::new(x as f32 + 0.5, y as f32 + 0.5)))
            .fold(0.0, f32::max);
        let safe = at.distance(e.pos) >= CLEAR
            && (at.distance(e.pos) > e.stats.notice + OUT_OF_SIGHT
                || !combat::line_of_sight(&world.floor, e.pos, at));
        assert!(safe || at.distance(e.pos) >= best - 1.5, "{at} of {best}");

        // Two tiles along a passage from where they fell, they look back
        // along it.
        let mut bare = World::new(Run::at_depth(3, 2));
        bare.explore_everything();
        let watcher = bare.combat.enemies[0].clone();
        bare.combat.enemies.clear();
        let fell = bare.player.pos;
        let (at, yaw) = safe_spot(&bare.floor, &bare.explored, &bare.combat, fell, 0.0);
        assert_eq!(at.distance(fell), 0.0);
        assert_eq!(yaw, 0.0);
        bare.combat.enemies.push(combat::Enemy {
            pos: fell,
            ..watcher
        });
        let (at, yaw) = safe_spot(&bare.floor, &bare.explored, &bare.combat, fell, 0.0);
        assert!(at.distance(fell) >= CLEAR);
        // The way they face is a step towards where they fell.
        let step = at + Vec2::new(yaw.sin(), -yaw.cos());
        let tile = combat::tile_of(step);
        assert!(!bare.floor.blocks(tile.0, tile.1), "they face open ground");
    }

    #[test]
    fn a_save_made_on_the_death_screen_is_of_one_who_wakes_in_town_with_no_coin() {
        let mut world = deep_in_a_floor(3);
        fall_fighting(&mut world);
        let save = world.to_save(77).expect("death is not the end of them");
        assert!(save.fallen);
        assert_eq!(save.character.currency, 0);
        assert!(matches!(save.spot, Spot::Floor(_)));
        assert_eq!(world.character.currency, 500, "theirs until they wake");

        // Carried on from, it is the town they are in, the way back open.
        let woken = World::from_save(&save);
        assert!(woken.town.is_some());
        assert!(woken.parked.is_some());
        assert!(!woken.combat.fighter.is_dead());
        assert_eq!(woken.combat.fighter.health, woken.combat.fighter.max_health);
        assert_eq!(woken.character.currency, 0);
        assert_eq!(woken.run.depth, 3);
        assert_eq!(woken.phase, Phase::Arriving { t: 0.0 });
        let kept = |w: &World| -> Vec<u32> {
            let mut ids: Vec<u32> = w.character.inventory.items().map(|(_, i)| i.id.0).collect();
            ids.sort_unstable();
            ids
        };
        assert_eq!(kept(&woken), kept(&world));

        // Told so if the floor they fell on is no longer as it was.
        let mut shifted = save.clone();
        let Spot::Floor(state) = &mut shifted.spot else {
            panic!("on a floor");
        };
        state.fingerprint ^= 1;
        let woken = World::from_save(&shifted);
        assert!(woken.town.is_some());
        assert_eq!(woken.notice(), Some(crate::save::world::FLOOR_SHIFTED));

        // And one made in town after waking goes back to the same place.
        press_on(&mut world);
        let parked = world.parked.clone().unwrap();
        let in_town = world.to_save(78).expect("alive and well");
        assert!(!in_town.fallen);
        let Spot::Town {
            back: Some(back), ..
        } = &in_town.spot
        else {
            panic!("not a visit: {:?}", in_town.spot);
        };
        assert_eq!((back.pos, back.yaw), (parked.pos, parked.yaw));
        assert_eq!(back.floor.portal.is_some(), back.floor.called);
        let mut again = World::from_save(&in_town);
        assert!(again.town.is_some());
        again.leave_town();
        assert_eq!(again.player.pos, parked.pos);
        assert!(again.combat.unnoticed());
    }

    #[test]
    fn permadeath_is_as_it_was() {
        let mut world = deep_in_a_floor(3);
        world.character.permadeath = true;
        (world.kills, world.played) = (7, 90.0);
        fall_fighting(&mut world);
        assert_eq!(world.session.slot, None, "the save went with them");
        assert_eq!(world.to_save(1), None);
        assert_eq!(world.session.saves.carried(), 25, "a share is passed on");

        // The run is remembered as it ended, purse and pack and all.
        let ch = &world.character;
        let carried: u64 = ch
            .inventory
            .items()
            .map(|(_, item)| crate::shop::value(item))
            .sum();
        assert!(carried > 0);
        let runs = world.session.saves.past_runs();
        let [run] = &runs[..] else {
            panic!("one run, not {runs:?}");
        };
        assert_eq!(
            (&run.name, run.race, run.class),
            (&ch.name, ch.race, ch.class)
        );
        assert_eq!((run.level, run.depth, run.kills), (ch.level, 3, 7));
        assert_eq!(run.worth, 500 + carried);
        assert!((90..100).contains(&run.played), "{}", run.played);
        assert!(run.ended_at > 0);
        let names = world.combat.enemies.iter().map(combat::Enemy::name);
        let slayer = run.slain_by.trim_start_matches("Elite ");
        assert!(names.into_iter().any(|name| name == slayer), "{run:?}");

        press_on(&mut world);
        assert_eq!(world.session.menu, Some(Menu::Races));
        assert_eq!(world.session.saves.past_runs(), runs, "and only once");
    }

    #[test]
    fn the_death_screen_tells_of_the_coin_lost() {
        assert_eq!(loss_line(0), None);
        assert_eq!(loss_line(500).as_deref(), Some("COIN LOST  500"));
    }

    #[test]
    fn the_fallen_stand_down_and_nothing_is_left_in_the_air() {
        let mut world = deep_in_a_floor(3);
        fall_fighting(&mut world);
        world.combat.stand_down();
        assert!(world.combat.shots.is_empty());
        assert!(world.combat.lobs.is_empty() && world.combat.blazes.is_empty());
        assert!(world.combat.unnoticed());
        assert!(
            world
                .combat
                .enemies
                .iter()
                .all(|e| !e.is_alive() || (e.mind == Mind::Idle && e.chain.is_none()))
        );
    }
}
