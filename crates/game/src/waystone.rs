//! The waystone (spec 4.1c): a stone that, set down on a floor of the
//! dungeon, calls up a portal to [Town] where the player stands. Through it
//! is a visit: the town as ever, and its portal leading back to the floor
//! exactly as it was left, the player where they stepped from. The portal
//! shuts behind them.
//!
//! The floor is kept twice over. While the game runs it is simply put
//! aside whole ([`Live`]), every body where it fell and every arrow where it
//! hung in the air. For a save made in town it is kept as any saved floor
//! is, by what has changed on it since it was made, and a game carried on
//! from that save comes back to it as it would to any floor it was saved
//! on.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use dungeon::{Floor, Tile};
use engine::glam::Vec2;

use crate::{
    collision,
    combat::{self, Combat},
    decor::Litter,
    explored::Explored,
    ground::Ground,
    items::{Attributes, Consumable, Item, ItemId, ItemKind, Place, Rarity},
    player,
    potions::Drink,
    save::{
        format::FloorState,
        world::{AsMade, FLOOR_SHIFTED},
    },
    sound::{self, Listener, ambience::Places},
    torches::Torch,
    town::{PORTAL_RADIUS, PORTAL_REACH, Portal},
    world::{Phase, World},
};

/// Why a waystone will not work in [Town].
pub const IN_TOWN: &str = "The stone has nowhere to lead from here";
/// Why a second portal will not open beside the first.
pub const ALREADY_OPEN: &str = "A portal already stands here";
/// Why a waystone will not work while a layer's boss stands: what seals
/// the way down seals every way out.
pub const SEALED: &str = "Something here holds every way shut";
/// Why a waystone will not work where there is nowhere near to open it.
pub const NO_ROOM: &str = "There is no room here for a portal";

/// How far from the player a called portal may open, the best first: far
/// enough to be seen whole, clear of the player in any case, and near
/// enough to step straight through.
const DISTANCES: [f32; 3] = [1.2, 1.0, 0.85];
/// The ways round from straight ahead it may open, best first: ahead, then
/// to either hand, and behind only when there is nowhere else.
const TURNS: [f32; 8] = [
    0.0,
    FRAC_PI_4,
    -FRAC_PI_4,
    FRAC_PI_2,
    -FRAC_PI_2,
    3.0 * FRAC_PI_4,
    -3.0 * FRAC_PI_4,
    PI,
];
/// The open ground a called portal is given all round where it can be had:
/// room for the player to walk past it, so it does not stop up a passage
/// it need not.
const WALK_ROUND: f32 = 2.0 * player::RADIUS;
/// The least gap between a called portal and anything else that is solid.
const GAP: f32 = 0.05;
/// How far from the middle of the way down a called portal keeps, so the
/// use key on the stairs still means the stairs.
const OFF_THE_STAIRS: f32 = PORTAL_REACH + 0.75;

/// A waystone with this `id`, found on the floor at depth `level`.
pub fn stone(id: ItemId, level: u32) -> Item {
    Item {
        id,
        name: "Waystone".to_string(),
        rarity: Rarity::Common,
        kind: ItemKind::Consumable(Consumable::Waystone),
        bonuses: Attributes::ZERO,
        item_level: level.max(1),
        enchants: Vec::new(),
        modifiers: Vec::new(),
    }
}

/// Where a waystone set down by the player at `pos`, looking along
/// `forward`, opens its portal on `floor`: open ground in plain sight,
/// about a pace away, as near straight ahead as there is room. `solids`
/// (each a centre and a radius) are what else stands there, and it keeps off
/// every trap's plate. A spot with room to walk round it is taken before one without. `None` if there is
/// nowhere.
pub fn call_spot(floor: &Floor, solids: &[(Vec2, f32)], pos: Vec2, forward: Vec2) -> Option<Vec2> {
    let forward = forward.try_normalize()?;
    let (sx, sy) = floor.stairs;
    let stairs = Vec2::new(sx as f32 + 0.5, sy as f32 + 0.5);
    let clear = |at: Vec2, room: f32| {
        floor.tile(at.x.floor() as i32, at.y.floor() as i32) == Tile::Floor
            && !collision::overlaps_wall(floor, at, PORTAL_RADIUS + room)
            && !crate::traps::on_a_plate(floor, at, PORTAL_RADIUS)
            && at.distance(stairs) >= OFF_THE_STAIRS
            && combat::line_of_sight(floor, pos, at)
            && solids
                .iter()
                .all(|&(c, r)| c.distance(at) >= r + PORTAL_RADIUS + GAP)
    };
    for room in [WALK_ROUND, 0.0] {
        for turn in TURNS {
            let way = Vec2::from_angle(turn).rotate(forward);
            for dist in DISTANCES {
                let at = pos + way * dist;
                if clear(at, room) {
                    return Some(at);
                }
            }
        }
    }
    None
}

/// A floor of the dungeon put aside whole while the player is in [Town]:
/// everything [`World::set_floor`] would make afresh, as it stood.
#[derive(Debug, Clone)]
pub struct Live {
    floor: Floor,
    made: AsMade,
    /// The floor's side of the fight, its traps and what is known of them
    /// among it: see [`Combat::take_floor`].
    combat: Combat,
    torches: Vec<Torch>,
    places: Places,
    litter: Vec<Litter>,
    ground: Ground,
    explored: Explored,
    portal: Option<Portal>,
    deeds: u64,
    doors: crate::doors::Doors,
}

/// The floor a visit to [Town] by waystone was made from: the one at the
/// run's depth, which stays where it is all the while.
#[derive(Debug, Clone)]
pub struct Parked {
    /// Where the player stood as they stepped through, and the way they
    /// faced: where they come back to.
    pub pos: Vec2,
    pub yaw: f32,
    /// The floor as a save tells of it, for a save made in town.
    pub state: FloorState,
    /// The floor itself. `None` in a game carried on from a save made in
    /// town: the floor is then made again and brought to `state`.
    pub live: Option<Box<Live>>,
}

impl World {
    /// Sets down the waystone at `place` in the inventory: it is used up,
    /// and a portal to [Town] tears open a pace from the player, facing
    /// them. Refused, the stone kept, in [Town], where a portal already
    /// stands, while a boss holds the floor, and where there is no room.
    pub(crate) fn set_waystone(&mut self, place: Place) -> Drink {
        if self.combat.fighter.is_dead() {
            return Drink::Refused("You are dead");
        }
        if self.phase != Phase::Playing {
            return Drink::Nothing;
        }
        let Some(name) = self.character.inventory.get(place).map(|i| i.name.clone()) else {
            return Drink::Nothing;
        };
        if self.town.is_some() {
            return Drink::Refused(IN_TOWN);
        }
        if self.portal.is_some() {
            return Drink::Refused(ALREADY_OPEN);
        }
        if self.combat.boss_alive() {
            return Drink::Refused(SEALED);
        }
        // Nor on top of anyone who is up and about.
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
        let me = self.player.pos;
        let Some(at) = call_spot(&self.floor, &solids, me, self.player.forward()) else {
            return Drink::Refused(NO_ROOM);
        };
        // It was there a moment ago, so this cannot fail.
        let _ = self.character.inventory.take(place);
        let toward = me - at;
        self.portal = Some(Portal {
            age: 0.0,
            called: true,
            ..Portal::standing(at, toward.x.atan2(-toward.y))
        });
        self.combat.fixed.push((at, PORTAL_RADIUS));
        // Whoever is on their way round here has something new in it.
        self.combat.ground_changed();
        // It opens in front of them: nothing is in the way of seeing it.
        self.inventory_open = false;
        if let Some(cue) = sound::portal_open_cue(at) {
            self.sfx.play(cue, Listener::of(&self.player), false);
        }
        Drink::Drank(format!("{name}  a portal to town opens"))
    }

    /// Gives the character a waystone: on the belt if a cell is free, else
    /// in the pack. For trying one out (`--waystone`), not part of play.
    /// `None` if there is no room for it; else where it went.
    pub fn give_waystone(&mut self) -> Option<Place> {
        let stone = stone(self.ids.next(), self.run.depth);
        let inventory = &mut self.character.inventory;
        crate::ground::stow(inventory, stone).ok()
    }

    /// Sets a waystone down where the player stands and has its portal
    /// long open, for picturing it. False if it would not open here.
    pub fn picture_waystone(&mut self) -> bool {
        let Some(place) = self.give_waystone() else {
            return false;
        };
        let opened = matches!(self.set_waystone(place), Drink::Drank(_));
        if !opened {
            let _ = self.character.inventory.take(place);
        }
        if let Some(portal) = &mut self.portal {
            portal.age = portal.age.max(crate::town::PORTAL_OPEN_TIME);
        }
        opened
    }

    /// The portal has shut and is gone, and its stones with it.
    pub(crate) fn portal_gone(&mut self) {
        let Some(portal) = self.portal.take() else {
            return;
        };
        if let Some(i) = self
            .combat
            .fixed
            .iter()
            .position(|&solid| solid == (portal.pos, PORTAL_RADIUS))
        {
            self.combat.fixed.remove(i);
        }
        self.combat.ground_changed();
    }

    /// Takes the player through a called portal to [Town], for a visit:
    /// the floor they stand on is put aside as it is, and the town's portal
    /// leads back to it.
    pub(crate) fn visit_town(&mut self) {
        if self.town.is_some() {
            return;
        }
        let parked = Parked {
            pos: self.player.pos,
            yaw: self.player.yaw,
            state: self.floor_state(),
            live: Some(Box::new(self.take_live())),
        };
        self.arrive_in_town(self.run.depth, true);
        self.parked = Some(parked);
    }

    /// Puts the player back on the floor `parked` keeps, where they stepped
    /// from and facing as they faced, everything on it as it was; and the
    /// portal they came by shuts. For the town's portal on a visit: see
    /// [`World::leave_town`].
    ///
    /// In a game carried on from a save, the floor is made again and
    /// brought to how it was left. If it no longer comes out as it did (the
    /// save is from a game that laid floors out differently), the player
    /// stands at its entrance as it comes out now, and is told so.
    pub(crate) fn come_back(&mut self, parked: Parked) {
        let pitch = self.player.pitch;
        let as_left = match parked.live {
            Some(live) => {
                self.put_live(*live);
                true
            }
            None => {
                self.set_floor(self.run.generate_floor());
                self.restore_floor(&parked.state)
            }
        };
        if !as_left {
            self.notify(FLOOR_SHIFTED);
        } else if parked.pos.is_finite()
            && !collision::overlaps_wall(&self.floor, parked.pos, player::RADIUS)
        {
            self.player = self.player.moved_to(parked.pos, parked.yaw);
            self.player.pitch = pitch;
        }
        // It has done what it was called for.
        if let Some(portal) = &mut self.portal
            && portal.called
        {
            portal.shut();
        }
        self.look_around();
    }

    /// Takes the floor the player stands on out of the game, whole.
    pub(crate) fn take_live(&mut self) -> Live {
        Live {
            floor: self.floor.clone(),
            made: self.made.clone(),
            combat: self.combat.take_floor(),
            torches: std::mem::take(&mut self.torches),
            places: std::mem::take(&mut self.places),
            litter: std::mem::take(&mut self.litter),
            ground: std::mem::take(&mut self.ground),
            explored: self.explored.clone(),
            portal: self.portal.take(),
            deeds: self.deeds,
            doors: std::mem::take(&mut self.doors),
        }
    }

    /// Puts `live` back as the floor the player stands on, in place of
    /// whatever is there.
    fn put_live(&mut self, live: Live) {
        self.floor = live.floor;
        self.made = live.made;
        self.combat.put_floor(live.combat);
        // Nobody moved while the player was away.
        let combat = &mut self.combat;
        for enemy in combat.enemies.iter_mut().chain(&mut combat.under) {
            enemy.prev_pos = enemy.pos;
        }
        self.torches = live.torches;
        self.places = live.places;
        self.litter = live.litter;
        self.ground = live.ground;
        self.explored = live.explored;
        self.portal = live.portal;
        self.deeds = live.deeds;
        self.doors = live.doors;
        self.particles.clear();
        self.flashes.clear();
        // An arrival like any other: the floor's name goes up again.
        self.on_floor_for = 0.0;
        self.town = None;
        self.dealing = None;
        self.bargain = None;
        self.floor_changed();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        combat::{EnemyKind, Mind},
        grid::TileGrid,
        items::BELT_SIZE,
        player::Player,
        potions::BELT_KEYS,
        run::Run,
        save::format::{Save, Spot},
        town::{PORTAL_OPEN_TIME, Role},
        world::{FADE_TIME, Travel, Used},
    };
    use engine::{InputState, KeyCode};

    const DT: f32 = 1.0 / 60.0;
    /// The belt cell the tests keep their waystone in.
    const CELL: usize = 4;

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

    /// Puts a waystone on the belt, in [`CELL`].
    fn give_stone(world: &mut World) -> Item {
        let stone = stone(world.ids.next(), world.run.depth);
        let _ = world.character.inventory.take(Place::Belt(CELL));
        assert!(
            world
                .character
                .inventory
                .restore(Place::Belt(CELL), stone.clone())
        );
        stone
    }

    fn has_stone(world: &World) -> bool {
        world.character.inventory.get(Place::Belt(CELL)).is_some()
    }

    /// A run on an ordinary floor with a few enemies and a chest on it, the
    /// player in the middle of a room with nobody near.
    fn on_a_floor(depth: u32) -> World {
        let mut world = (1..200)
            .map(|seed| World::new(Run::at_depth(seed, depth)))
            .find(|w| w.combat.enemies.len() >= 4 && !w.combat.chests.is_empty())
            .expect("some floor has a few enemies and a chest");
        let (ex, ey) = world.floor.entrance;
        let room = *world
            .floor
            .rooms
            .iter()
            .find(|r| r.contains(ex, ey))
            .expect("the entrance is in a room");
        let (x, y) = room.center();
        world.player = Player::new(Vec2::new(x as f32 + 0.5, y as f32 + 0.5), 0.0);
        world
    }

    /// Sets the stone down with its belt key and waits for the portal to
    /// stand open.
    fn call_a_portal(world: &mut World) -> Portal {
        give_stone(world);
        ticks(world, &[BELT_KEYS[CELL]], 1);
        let portal = world.portal.expect("the stone calls up a portal");
        ticks(world, &[], (PORTAL_OPEN_TIME / DT).ceil() as u32 + 1);
        portal
    }

    /// Ticks until the fade out is over and the player is somewhere else:
    /// stops on the very tick they arrive, before anything there has moved.
    fn until_arrived(world: &mut World) {
        assert!(matches!(world.phase, Phase::Leaving { .. }));
        for _ in 0..(FADE_TIME / DT).ceil() as u32 + 2 {
            ticks(world, &[], 1);
            if matches!(world.phase, Phase::Arriving { .. }) {
                return;
            }
        }
        panic!("never arrived");
    }

    /// The rest of the fade in.
    fn settle(world: &mut World) {
        ticks(world, &[], (FADE_TIME / DT).ceil() as u32 + 2);
        assert_eq!(world.phase, Phase::Playing);
    }

    /// Stands the player in front of the portal, in reach, and steps
    /// through it.
    fn step_through(world: &mut World) {
        let portal = world.portal.expect("a portal is open");
        let (s, c) = portal.yaw.sin_cos();
        world.player = Player::new(portal.pos + Vec2::new(s, -c) * 0.9, portal.yaw + PI);
        // (Not by the use key, which would sooner pick up what lies near.)
        assert_eq!(world.use_in_town(), Some(Used::Portal));
    }

    /// Everything about the floor that must come back as it was.
    #[derive(Debug, Clone, PartialEq)]
    struct Stood {
        floor: Floor,
        made: AsMade,
        enemies: Vec<combat::Enemy>,
        chests: Vec<combat::Chest>,
        altars: Vec<crate::altars::Altar>,
        props: Vec<crate::decor::Prop>,
        shots: Vec<combat::Shot>,
        fixed: Vec<(Vec2, f32)>,
        torches: Vec<Torch>,
        places: Places,
        litter: Vec<Litter>,
        ground: Ground,
        explored: Explored,
        deeds: u64,
        run: Run,
        kills: u32,
        pos: Vec2,
        yaw: f32,
    }

    fn stood(world: &World) -> Stood {
        // Where each was a tick before is only for drawing them between
        // ticks, and nobody is drawn between here and there.
        let mut enemies = world.combat.enemies.clone();
        for enemy in &mut enemies {
            enemy.prev_pos = enemy.pos;
        }
        Stood {
            floor: world.floor.clone(),
            made: world.made.clone(),
            enemies,
            chests: world.combat.chests.clone(),
            altars: world.combat.altars.clone(),
            props: world.combat.props.clone(),
            shots: world.combat.shots.clone(),
            fixed: world.combat.fixed.clone(),
            torches: world.torches.clone(),
            places: world.places.clone(),
            litter: world.litter.clone(),
            ground: world.ground.clone(),
            explored: world.explored.clone(),
            deeds: world.deeds,
            run: world.run,
            kills: world.kills,
            pos: world.player.pos,
            yaw: world.player.yaw,
        }
    }

    /// Leaves its mark on the floor: one enemy dying where it stands, one
    /// hurt and after the player, one in the middle of a blow; a chest
    /// open and its loot lying about; a prop smashed; a secret door found
    /// if there is one; something thrown down.
    fn make_a_mess(world: &mut World) {
        world.combat.enemies[0].mind = Mind::Dying { t: 0.1 };
        let hurt = &mut world.combat.enemies[1];
        hurt.health = (hurt.stats.max_health / 3.0).max(1.0);
        hurt.mind = Mind::Chasing;
        world.combat.enemies[2].mind = Mind::WindingUp { t: 0.05 };
        world.kills = 1;
        world.open_chest(0);
        if let Some(prop) = world.combat.props.first_mut() {
            prop.blows_left = 0;
        }
        if let Some(&(x, y)) = world.floor.secret_doors().first() {
            assert!(world.floor.reveal_secret_door(x, y));
        }
        world.deeds = 1;
        let thrown = world
            .character
            .inventory
            .take(Place::Belt(0))
            .expect("a new character has a potion on the belt");
        world.drop_at_feet(vec![thrown]);
        world.look_around();
    }

    #[test]
    fn a_stone_set_down_calls_up_a_portal_a_pace_away_and_is_used_up() {
        let mut world = on_a_floor(2);
        give_stone(&mut world);
        let me = world.player.pos;
        ticks(&mut world, &[BELT_KEYS[CELL]], 1);
        assert!(!has_stone(&world), "used up");
        let portal = world.portal.expect("a portal");
        assert!(portal.called && !portal.shutting);
        assert!(portal.open() < 0.1, "it has only begun to open");
        assert!(world.notice().unwrap().ends_with("a portal to town opens"));
        assert!(world.combat.fixed.contains(&(portal.pos, PORTAL_RADIUS)));
        // In front of them, clear of them, in reach, and facing them.
        let to = portal.pos - me;
        assert!(to.normalize().dot(world.player.forward()) > 0.99, "{to:?}");
        assert!(to.length() >= player::RADIUS + PORTAL_RADIUS);
        assert!(to.length() <= PORTAL_REACH);
        let (s, c) = portal.yaw.sin_cos();
        assert!((Vec2::new(s, -c) + to.normalize()).length() < 1e-4);
        // It cannot be taken until it has opened; then it leads to town.
        assert_eq!(world.prompt(), None);
        assert_eq!(world.use_key(), Used::Nothing);
        ticks(&mut world, &[], (PORTAL_OPEN_TIME / DT).ceil() as u32 + 1);
        assert_eq!(world.prompt().as_deref(), Some("E  Portal to town"));
        assert_eq!(world.use_key(), Used::Portal);
        assert_eq!(world.travel, Travel::Visit);
    }

    #[test]
    fn a_stone_is_kept_where_it_cannot_work() {
        // In town.
        let mut world = on_a_floor(2);
        world.enter_town(3);
        give_stone(&mut world);
        ticks(&mut world, &[BELT_KEYS[CELL]], 1);
        assert_eq!(world.notice(), Some(IN_TOWN));
        assert!(has_stone(&world));
        assert!(!world.portal.unwrap().called, "the town's own, untouched");

        // Where a portal stands already: its own, or a fallen boss's.
        let mut world = on_a_floor(2);
        let first = call_a_portal(&mut world);
        give_stone(&mut world);
        ticks(&mut world, &[BELT_KEYS[CELL]], 1);
        assert_eq!(world.notice(), Some(ALREADY_OPEN));
        assert!(has_stone(&world));
        assert_eq!(world.portal.unwrap().pos, first.pos);
        assert_eq!(world.combat.fixed.len(), 1);

        // While a boss holds the floor; once it falls its own portal opens.
        let mut world = World::new(Run::at_depth(4, 5));
        assert!(world.combat.boss_alive());
        give_stone(&mut world);
        assert_eq!(world.drink_belt(CELL), Drink::Refused(SEALED));
        assert!(has_stone(&world) && world.portal.is_none());
        world.loot_everything();
        assert_eq!(world.drink_belt(CELL), Drink::Refused(ALREADY_OPEN));
        assert!(has_stone(&world));
        assert!(!world.portal.unwrap().called);

        // Where there is no room: hemmed in on every side.
        let mut world = on_a_floor(2);
        world.combat.fixed.push((world.player.pos, 6.0));
        give_stone(&mut world);
        assert_eq!(world.drink_belt(CELL), Drink::Refused(NO_ROOM));
        assert!(has_stone(&world) && world.portal.is_none());

        // And the dead set nothing down.
        let mut world = on_a_floor(2);
        give_stone(&mut world);
        world.combat.fighter.health = 0.0;
        assert_eq!(world.drink_belt(CELL), Drink::Refused("You are dead"));
        assert!(has_stone(&world) && world.portal.is_none());
    }

    #[test]
    fn a_called_portal_opens_on_open_ground_in_sight_wherever_the_player_stands() {
        let mut opened = 0;
        let mut tried = 0;
        for seed in 1..=12u64 {
            for depth in [1, 3, 7] {
                let floor = Run::at_depth(seed, depth).generate_floor();
                let mut combat = Combat::new();
                combat.populate(&floor, seed);
                let torches = crate::torches::place(&floor, seed);
                let decor = crate::decor::place(&floor, &torches, seed);
                (combat.props, combat.altars) = (decor.props, decor.altars);
                let solids: Vec<_> = combat.solids().collect();
                let stairs = Vec2::new(floor.stairs.0 as f32 + 0.5, floor.stairs.1 as f32 + 0.5);
                // From the middle of every walkable tile, looking each way.
                for y in 0..floor.height {
                    for x in 0..floor.width {
                        let pos = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                        if floor.blocks(x as i32, y as i32)
                            || solids
                                .iter()
                                .any(|&(c, r)| c.distance(pos) < r + player::RADIUS)
                        {
                            continue;
                        }
                        for forward in [Vec2::X, Vec2::NEG_Y, Vec2::new(-0.6, 0.8)] {
                            tried += 1;
                            let Some(at) = call_spot(&floor, &solids, pos, forward) else {
                                continue;
                            };
                            opened += 1;
                            let c = format!("seed {seed} depth {depth} from {pos:?}: {at:?}");
                            assert_eq!(call_spot(&floor, &solids, pos, forward), Some(at));
                            assert_eq!(
                                floor.tile(at.x.floor() as i32, at.y.floor() as i32),
                                Tile::Floor,
                                "{c}"
                            );
                            assert!(!collision::overlaps_wall(&floor, at, PORTAL_RADIUS), "{c}");
                            assert!(combat::line_of_sight(&floor, pos, at), "{c}");
                            let gap = at.distance(pos);
                            assert!(gap >= player::RADIUS + PORTAL_RADIUS, "{c}");
                            assert!(gap <= PORTAL_REACH, "{c}: out of reach");
                            assert!(at.distance(stairs) > PORTAL_REACH + 0.5, "{c}");
                            for &(solid, r) in &solids {
                                assert!(at.distance(solid) >= r + PORTAL_RADIUS, "{c}");
                            }
                        }
                    }
                }
            }
        }
        // Nearly everywhere there is room for one.
        assert!(tried > 1000);
        assert!(opened * 10 >= tried * 8, "{opened} of {tried}");
        // With no way to look, there is no ahead.
        let floor = Run::at_depth(1, 1).generate_floor();
        let (ex, ey) = floor.entrance;
        let pos = Vec2::new(ex as f32 + 0.5, ey as f32 + 0.5);
        assert_eq!(call_spot(&floor, &[], pos, Vec2::ZERO), None);
    }

    #[test]
    fn the_floor_is_left_and_come_back_to_exactly_as_it_was() {
        let mut world = on_a_floor(3);
        make_a_mess(&mut world);
        let called = call_a_portal(&mut world);
        // The enemies were ticking while it opened: leave them how they are
        // now, with something of each sort among them.
        world.combat.enemies[0].mind = Mind::Dying { t: 0.1 };
        world.combat.enemies[2].mind = Mind::WindingUp { t: 0.05 };
        let (level, coin) = (world.character.level, world.character.currency);
        let fighter = &mut world.combat.fighter;
        (fighter.health, fighter.mana, fighter.stamina) = (3.0, 0.0, 1.0);

        step_through(&mut world);
        let left = stood(&world);
        assert!(!left.ground.items().is_empty() && left.enemies.len() >= 4);
        until_arrived(&mut world);

        // In town, rested, with a way back and the run where it was.
        let town = world.town.as_ref().expect("in town");
        assert_eq!(town.leads_to, 3);
        assert_eq!(world.run, left.run);
        assert!(world.combat.enemies.is_empty() && world.ground.items().is_empty());
        let fighter = &world.combat.fighter;
        assert_eq!(fighter.health, fighter.max_health);
        assert_eq!(fighter.stamina, fighter.max_stamina);
        assert!(world.parked.is_some());
        settle(&mut world);
        // They can trade and train as on any visit.
        assert!(!town_stock(&world).is_empty());
        let before_layer =
            crate::shop::Stock::for_visit(left.run.seed, 1, world.character.class, &mut {
                crate::items::ItemIds::new()
            });
        let names =
            |items: &[Item]| -> Vec<String> { items.iter().map(|i| i.name.clone()).collect() };
        assert_ne!(
            names(&town_stock(&world)),
            names(&before_layer.items),
            "the visit has goods of its own"
        );
        world.character.currency += 50;
        ticks(&mut world, &[], 300);
        assert!(
            world.parked.is_some(),
            "the floor waits as long as they like"
        );

        // Back through the town's portal.
        let portal = world.portal.expect("the town's portal");
        world.player = Player::new(portal.pos + Vec2::Y * 0.9, 0.0);
        assert_eq!(world.prompt().as_deref(), Some("E  Portal back to floor 3"));
        assert_eq!(world.use_key(), Used::Portal);
        assert_eq!(world.travel, Travel::FromTown);
        until_arrived(&mut world);

        assert!(world.town.is_none() && world.parked.is_none());
        assert_eq!(stood(&world), left, "everything where it was");
        assert!(world.mesh_dirty(), "and the floor is drawn again");
        assert!(world.banner_alpha() > 0.0, "under its name, as on arriving");
        assert_eq!(world.character.level, level);
        assert_eq!(
            world.character.currency,
            coin + 50,
            "what was done in town stays done"
        );
        // The portal they came by shuts behind them and is gone.
        let portal = world.portal.expect("still closing");
        assert_eq!((portal.pos, portal.yaw), (called.pos, called.yaw));
        assert!(portal.called && portal.shutting);
        assert_eq!(world.prompt(), None);
        // The fight goes on from where it stopped.
        ticks(&mut world, &[], (PORTAL_OPEN_TIME / DT).ceil() as u32 + 2);
        assert!(world.portal.is_none());
        assert!(world.combat.fixed.is_empty(), "its stones with it");
        assert_ne!(world.combat.enemies, left.enemies, "the enemies move again");
        // And another stone works as the first did.
        world.combat.enemies.clear();
        let again = call_a_portal(&mut world);
        assert!(again.called);
    }

    /// What the merchant has out.
    fn town_stock(world: &World) -> Vec<Item> {
        world.town.as_ref().unwrap().stock.items.clone()
    }

    /// The game `world` is, written to the text of a save and read back.
    fn through_a_file(world: &World) -> World {
        let save = world.to_save(1_800_000_000).expect("the living are saved");
        let text = save.to_text();
        let read = Save::parse(&text).unwrap_or_else(|e| panic!("{e}\n{text}"));
        World::from_save(&read)
    }

    #[test]
    fn a_game_saved_on_the_visit_comes_back_to_the_floor_as_any_save_would() {
        let mut world = on_a_floor(3);
        make_a_mess(&mut world);
        call_a_portal(&mut world);
        // The one that was dying is dead and gone.
        world.combat.enemies.remove(0);
        step_through(&mut world);
        let left = stood(&world);
        let state = world.floor_state();
        assert!(state.called && state.portal.is_some());
        until_arrived(&mut world);
        settle(&mut world);
        // Something bought, and a walk across the square.
        world.town.as_mut().unwrap().stock.items.pop();
        let trainer = world.town.as_ref().unwrap().npcs.iter();
        let trainer = trainer.clone().find(|n| n.role == Role::Trainer).unwrap();
        world.player = Player::new(world.player.pos.lerp(trainer.pos, 0.3), 1.0);

        let saved = world.to_save(7).unwrap();
        let Spot::Town { leads_to, back, .. } = &saved.spot else {
            panic!("saved in town");
        };
        assert_eq!((*leads_to, saved.depth), (3, 3));
        let back = back.as_ref().expect("with the floor to go back to");
        assert_eq!((back.pos, back.yaw), (left.pos, left.yaw));
        assert_eq!(back.floor, state);

        let mut carried = through_a_file(&world);
        assert_eq!(carried.to_save(7), Some(saved), "it says the same again");
        assert!(carried.town.is_some());
        assert_eq!(carried.player.pos, world.player.pos);
        assert_eq!(town_stock(&carried), town_stock(&world));
        assert_eq!(carried.ids, world.ids);
        let parked = carried.parked.as_ref().expect("the floor is kept");
        assert!(parked.live.is_none(), "as the save tells of it");
        assert_eq!(parked.state, state);
        assert_eq!(
            carried.prompt_at_the_portal().as_deref(),
            Some("E  Portal back to floor 3")
        );

        // Both go back: the one that never stopped and the one carried on.
        for (name, world) in [("played on", &mut world), ("carried on", &mut carried)] {
            // A game carried on fades in first.
            settle(world);
            let portal = world.portal.expect("the town's portal");
            world.player = Player::new(portal.pos + Vec2::Y * 0.9, 0.0);
            assert_eq!(world.use_key(), Used::Portal, "{name}");
            until_arrived(world);
            assert!(world.town.is_none() && world.parked.is_none(), "{name}");
            assert_ne!(world.notice(), Some(FLOOR_SHIFTED), "{name}");
        }
        assert_eq!(stood(&world), left);
        // Carried on, it is the same floor in every way a save keeps.
        let (a, b) = (stood(&carried), left);
        assert_eq!(a.floor, b.floor);
        assert_eq!(a.made, b.made);
        // Who is left, where and how they are, and whether they are after
        // the player; not the blow one of them was in the middle of.
        let roll = |enemies: &[combat::Enemy]| -> Vec<_> {
            let told = |e: &combat::Enemy| {
                let awake = e.mind != Mind::Idle;
                (e.loot_seed, e.kind, e.elite, e.pos, e.yaw, e.health, awake)
            };
            enemies.iter().map(told).collect()
        };
        assert_eq!(roll(&a.enemies), roll(&b.enemies));
        assert!(a.enemies.iter().any(|e| e.mind == Mind::Chasing));
        assert_eq!(a.fixed, b.fixed);
        assert_eq!((a.altars, a.props), (b.altars, b.props));
        assert_eq!(a.ground, b.ground);
        assert_eq!(a.explored, b.explored);
        assert_eq!(
            (a.torches, a.litter, a.places),
            (b.torches, b.litter, b.places)
        );
        assert_eq!((a.deeds, a.run, a.kills), (b.deeds, b.run, b.kills));
        assert_eq!((a.pos, a.yaw), (b.pos, b.yaw));
        let lids = |chests: &[combat::Chest]| -> Vec<bool> {
            chests.iter().map(|c| c.is_open()).collect()
        };
        assert_eq!(lids(&a.chests), lids(&b.chests));
        assert!(carried.portal.unwrap().shutting);
        ticks(&mut carried, &[], (PORTAL_OPEN_TIME / DT).ceil() as u32 + 2);
        assert!(carried.portal.is_none() && carried.combat.fixed.is_empty());
        // Saved again once back, nothing of the visit is left in it.
        let after = carried.to_save(9).unwrap();
        let Spot::Floor(floor) = &after.spot else {
            panic!("back on the floor");
        };
        assert!(floor.portal.is_none() && !floor.called);
    }

    #[test]
    fn a_called_portal_stands_open_in_a_save_made_beside_it() {
        let mut world = on_a_floor(2);
        let called = call_a_portal(&mut world);
        let back = through_a_file(&world);
        let portal = back.portal.expect("still there");
        assert_eq!((portal.pos, portal.yaw), (called.pos, called.yaw));
        assert!(portal.called && !portal.shutting && portal.open() >= 1.0);
        assert!(back.combat.fixed.contains(&(called.pos, PORTAL_RADIUS)));
        assert!(back.parked.is_none());
        // And still leads to town and back.
        let mut back = back;
        back.combat.enemies.clear();
        settle(&mut back);
        step_through(&mut back);
        assert_eq!(back.travel, Travel::Visit);
        until_arrived(&mut back);
        assert!(back.town.is_some() && back.parked.is_some());
    }

    #[test]
    fn a_floor_that_no_longer_comes_out_the_same_is_come_back_to_afresh() {
        let mut world = on_a_floor(3);
        call_a_portal(&mut world);
        step_through(&mut world);
        until_arrived(&mut world);
        let mut save = world.to_save(1).unwrap();
        let Spot::Town {
            back: Some(back), ..
        } = &mut save.spot
        else {
            panic!("on a visit");
        };
        // As if the game that wrote it laid this floor out otherwise.
        back.floor.fingerprint ^= 1;
        let mut carried = World::from_save(&save);
        assert_eq!(carried.notice(), None, "nothing is wrong in town");
        carried.leave_town();
        let fresh = World::new(world.run);
        assert_eq!(carried.floor, fresh.floor);
        assert_eq!(carried.combat.enemies.len(), fresh.combat.enemies.len());
        assert_eq!(carried.player.pos, fresh.player.pos, "at the entrance");
        assert_eq!(carried.notice(), Some(FLOOR_SHIFTED));
        assert!(carried.portal.is_none() && carried.parked.is_none());
    }

    #[test]
    fn a_stone_is_given_to_the_belt_or_the_pack_and_pictured_set_down() {
        let mut world = on_a_floor(2);
        let before = world.character.inventory.items().count();
        let free = (0..BELT_SIZE)
            .filter(|&i| world.character.inventory.get(Place::Belt(i)).is_none())
            .count();
        assert!(free > 0);
        let at = world.give_waystone().expect("room for one");
        assert!(matches!(at, Place::Belt(_)), "a free cell on the belt");
        let given = world.character.inventory.get(at).unwrap();
        assert_eq!(given.kind, ItemKind::Consumable(Consumable::Waystone));
        assert_eq!(world.character.inventory.items().count(), before + 1);
        // With the belt full the next goes in the pack.
        while let Some(Place::Belt(_)) = world.give_waystone() {}
        let stones = world.character.inventory.items().count() - before;
        let on_the_belt = free * crate::items::STACK;
        assert_eq!(
            stones,
            on_the_belt + 1,
            "a stack to a free cell, and one over"
        );
        // Pictured: one more, set down and open at once.
        assert!(world.picture_waystone());
        assert_eq!(world.character.inventory.items().count() - before, stones);
        let portal = world.portal.expect("open");
        assert!(portal.called && portal.open() >= 1.0);
        // Where one will not open, nothing is left behind.
        assert!(!world.picture_waystone());
        assert_eq!(world.character.inventory.items().count() - before, stones);
    }

    #[test]
    fn the_stairs_leave_a_called_portal_behind() {
        let mut world = on_a_floor(2);
        call_a_portal(&mut world);
        world.set_floor(Run::at_depth(world.run.seed, 3).generate_floor());
        assert!(world.portal.is_none() && world.parked.is_none());
        assert!(world.combat.fixed.is_empty());
    }

    #[test]
    fn set_down_from_the_inventory_the_screen_gets_out_of_the_way() {
        let mut world = on_a_floor(2);
        give_stone(&mut world);
        world.inventory_open = true;
        assert!(matches!(world.drink_belt(CELL), Drink::Drank(_)));
        assert!(!world.inventory_open);
        assert!(world.portal.is_some_and(|p| p.called));
    }

    #[test]
    fn enemies_cannot_follow_and_are_met_again_where_they_were() {
        let mut world = on_a_floor(2);
        call_a_portal(&mut world);
        // One of them is right on the player's heels as they step through.
        let (s, c) = world.portal.unwrap().yaw.sin_cos();
        let front = world.portal.unwrap().pos + Vec2::new(s, -c) * 0.9;
        let chaser = &mut world.combat.enemies[0];
        chaser.pos = front + Vec2::new(c, s) * 1.5;
        chaser.prev_pos = chaser.pos;
        chaser.mind = Mind::Chasing;
        let kind = chaser.kind;
        assert_ne!(kind, EnemyKind::Lord);
        step_through(&mut world);
        let at = world.combat.enemies[0].pos;
        // Nothing moves and nothing is hurt while the view goes black.
        let health = world.combat.fighter.health;
        until_arrived(&mut world);
        assert!(world.combat.enemies.is_empty(), "nobody came along");
        settle(&mut world);
        assert!(world.combat.fighter.health >= health);
        world.leave_town();
        assert_eq!(world.combat.enemies[0].pos, at);
        assert_eq!(world.combat.enemies[0].mind, Mind::Chasing);
    }

    impl World {
        /// The prompt with the player stood in front of the open portal.
        fn prompt_at_the_portal(&mut self) -> Option<String> {
            let was = self.player;
            let portal = self.portal.expect("a portal is open");
            self.player = Player::new(portal.pos + Vec2::Y * 0.9, 0.0);
            let (prompt, phase) = (self.phase, Phase::Playing);
            self.phase = phase;
            let out = self.prompt();
            self.phase = prompt;
            self.player = was;
            out
        }
    }
}
