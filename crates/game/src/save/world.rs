//! Putting the running game into a save, and a save back into a running
//! game.
//!
//! Everything that lasts is kept: who the character is and what they carry,
//! where they stand, and what has become of the floor they are on. What is
//! over in a moment is not: a swing half made, an arrow in the air, an
//! enemy's raised arm. (A slain enemy still swelling is kept, for it has yet
//! to burst.) Carried on, the character stands where they stood
//! with their weapon at rest; whoever had noticed them is still after them,
//! and everybody has their footing back.

use dungeon::Floor;

use super::PastRun;
use super::format::{Back, EnemyState, FloorState, Save, Spot, fingerprint, word};
use crate::{
    collision,
    combat::{self, Mind},
    explored::Explored,
    grid::TileGrid,
    ground::GroundItem,
    items::ItemIds,
    player, poison,
    potions::Effects,
    run::Run,
    shop,
    town::{PORTAL_RADIUS, Portal},
    waystone::Parked,
    world::{Phase, World},
};

/// What a floor was like when it was made, before anything on it was
/// found: what a save measures the floor's changes from.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AsMade {
    /// Its [`fingerprint`].
    pub fingerprint: u64,
    /// Where its secret doors were.
    pub secret_doors: Vec<(u32, u32)>,
}

impl AsMade {
    /// Of `floor`, which must be fresh from the generator.
    pub fn of(floor: &Floor) -> Self {
        Self {
            fingerprint: fingerprint(floor),
            secret_doors: floor.secret_doors(),
        }
    }
}

/// What the player is told when the floor they were saved on can no longer
/// be made as it was.
pub const FLOOR_SHIFTED: &str = "The floor has shifted since you were here";

impl World {
    /// The game as it stands, as a save written at `saved_at`. `None` for
    /// the dead whom permadeath leaves nothing to carry on (spec 4.7).
    ///
    /// One death is not the end of is saved dead as one who has fallen
    /// ([`Save::fallen`]): where they lie, but whole and with their coin
    /// gone, as they will wake (see [`crate::revive`]).
    pub fn to_save(&self, saved_at: u64) -> Option<Save> {
        let fighter = &self.combat.fighter;
        let fallen = matches!(self.phase, Phase::Dead { .. }) || fighter.is_dead();
        if fallen && self.character.permadeath {
            return None;
        }
        let (health, mana, stamina) = if fallen {
            (fighter.max_health, fighter.max_mana, fighter.max_stamina)
        } else {
            (fighter.health, fighter.mana, fighter.stamina)
        };
        let mut character = self.character.clone();
        crate::training::refresh(&mut character);
        character.health = health.ceil().max(0.0) as u32;
        character.mana = mana.max(0.0) as u32;
        if fallen {
            character.currency = 0;
        }
        let spot = match &self.town {
            Some(town) => Spot::Town {
                leads_to: town.leads_to,
                stock: town.stock.clone(),
                jewels: Some(town.jewels.clone()),
                contraband: crate::traits::shunned(&self.character)
                    .then(|| town.contraband.clone()),
                // On a visit by waystone, the floor it goes back to.
                back: self.parked.as_ref().map(|parked| Back {
                    pos: parked.pos,
                    yaw: parked.yaw,
                    floor: parked.state.clone(),
                }),
            },
            None => Spot::Floor(self.floor_state()),
        };
        Some(Save {
            saved_at,
            seed: self.run.seed,
            depth: self.run.depth,
            kills: self.kills,
            played: self.played as u64,
            daily: self.daily,
            next_item_id: self.ids.peek(),
            character,
            health,
            mana,
            stamina,
            pos: self.player.pos,
            yaw: self.player.yaw,
            pitch: self.player.pitch,
            sight: self.effects.sight_left(),
            coats: [self.combat.fighter.coated, self.combat.fighter.oiled],
            spot,
            fallen,
        })
    }

    /// What is remembered of this run, which death ended at `ended_at`.
    pub fn past_run(&self, ended_at: u64) -> PastRun {
        let ch = &self.character;
        let slain_by = self.combat.fighter.slain_by;
        PastRun {
            ended_at,
            name: ch.name.clone(),
            race: ch.race,
            class: ch.class,
            run_trait: ch.run_trait,
            level: ch.level,
            depth: self.run.depth.max(1),
            kills: self.kills,
            worth: ch
                .inventory
                .items()
                .map(|(_, item)| shop::value(item))
                .fold(ch.currency, u64::saturating_add),
            played: self.played as u64,
            daily: self.daily,
            slain_by: slain_by.map_or_else(String::new, |by| by.to_string()),
        }
    }

    /// What has changed on this floor of the dungeon since it was made.
    pub(crate) fn floor_state(&self) -> FloorState {
        let hidden = self.floor.secret_doors();
        // A portal that is shutting is as good as gone.
        let portal = self.portal.filter(|p| !p.shutting);
        let standing = || {
            // One under the floor comes back up where it had got to.
            let enemies = self.combat.enemies.iter().chain(&self.combat.under);
            enemies.filter(|e| e.is_alive() || e.swell_progress().is_some())
        };
        FloorState {
            fingerprint: self.made.fingerprint,
            kinds: standing()
                .map(|e| (e.loot_seed, word(e.kind.def().name)))
                .collect(),
            enemies: standing()
                .map(|e| EnemyState {
                    loot_seed: e.loot_seed,
                    pos: e.pos,
                    yaw: e.yaw,
                    health: e.health,
                    awake: e.mind != Mind::Idle,
                    swelling: match e.mind {
                        Mind::Swelling { t } => Some(t),
                        _ => None,
                    },
                })
                .collect(),
            calls: self
                .combat
                .enemies
                .iter()
                .filter(|e| e.is_alive() && e.called > e.calls_by_health())
                .map(|e| (e.loot_seed, e.called as u32))
                .collect(),
            returning: self
                .combat
                .enemies
                .iter()
                .filter(|e| e.is_returning())
                .map(|e| e.loot_seed)
                .collect(),
            chests_open: self.combat.chests.iter().map(|c| c.is_open()).collect(),
            props: self.combat.props.iter().map(|p| p.blows_left).collect(),
            ground: self
                .ground
                .items()
                .iter()
                .map(|lying| (lying.item.clone(), lying.pos))
                .collect(),
            explored: {
                let (w, h) = self.explored.size();
                (w, h, self.explored.bits().to_vec())
            },
            doors_found: self
                .made
                .secret_doors
                .iter()
                .copied()
                .filter(|door| !hidden.contains(door))
                .collect(),
            // One on its way open is open by the time the floor is made
            // again.
            doors_opened: {
                let floor = &self.floor;
                let gates = floor.gates.iter().map(|g| g.door);
                gates
                    .chain(floor.barred.iter().map(|b| b.door))
                    .filter(|&(x, y)| {
                        !floor.tile(x as i32, y as i32).is_shut_door()
                            || self.doors.is_opening((x, y))
                    })
                    .collect()
            },
            traps_known: self
                .combat
                .traps
                .iter()
                .filter(|t| t.known)
                .map(|t| t.at.plate)
                .collect(),
            torches_out: if self.torches.iter().any(|t| t.out) {
                self.torches.iter().map(|t| t.out).collect()
            } else {
                Vec::new()
            },
            altars_spent: Some(self.combat.altars.iter().map(|a| a.spent).collect()),
            grave_spent: self.combat.fighter.grave_spent,
            portal: portal.map(|p| (p.pos, p.yaw)),
            called: portal.is_some_and(|p| p.called),
            deeds: self.deeds,
        }
    }

    /// The game `save` was made from, ready to be played on: the run's
    /// floor made again from its seed and brought to how it was left, the
    /// character on it where they stood. It fades in as an arrival does.
    ///
    /// If the floor no longer comes out as it did when the save was made
    /// (the save is from a game that laid floors out differently), the
    /// character is kept whole and stands at the entrance of the floor as
    /// it comes out now, and is told so.
    pub fn from_save(save: &Save) -> World {
        let class = save.character.class;
        // The trait has a say in who is on the floor.
        let run = Run::at_depth(save.seed, save.depth);
        let mut world = World::with_trait(run, class, save.character.run_trait);
        world.character = save.character.clone();
        world.player.eyes = world.character.race.def().eyes;
        crate::training::refresh(&mut world.character);
        world.kills = save.kills;
        world.played = save.played as f64;
        world.daily = save.daily;
        let as_left = match &save.spot {
            Spot::Town {
                leads_to,
                stock,
                jewels,
                contraband,
                back,
            } => {
                // A visit by waystone goes back to the floor the run is on.
                let leads_to = if back.is_some() {
                    save.depth
                } else {
                    *leads_to
                };
                world.arrive_in_town(leads_to, back.is_some());
                if let Some(town) = &mut world.town {
                    town.stock = stock.clone();
                    // A file from before the jeweller keeps the goods just
                    // laid out.
                    if let Some(jewels) = jewels {
                        town.jewels = jewels.clone();
                    }
                    if let Some(contraband) = contraband {
                        town.contraband = contraband.clone();
                    }
                }
                world.parked = back.as_ref().map(|back| Parked {
                    pos: back.pos,
                    yaw: back.yaw,
                    state: back.floor.clone(),
                    live: None,
                });
                true
            }
            Spot::Floor(state) => world.restore_floor(state),
        };

        // No new item may take an id something already has.
        let highest = world
            .character
            .inventory
            .items()
            .map(|(_, item)| item.id.0)
            .chain(world.ground.items().iter().map(|lying| lying.item.id.0))
            .chain(
                world
                    .town
                    .iter()
                    .flat_map(|town| [&town.stock, &town.jewels, &town.contraband])
                    .flat_map(|stock| stock.items.iter().chain(&stock.sold))
                    .map(|item| item.id.0),
            )
            .chain(
                world
                    .parked
                    .iter()
                    .flat_map(|parked| parked.state.ground.iter().map(|(item, _)| item.id.0)),
            )
            .max()
            .unwrap_or(0);
        world.ids = ItemIds::starting_at(save.next_item_id.max(highest.saturating_add(1)));
        world.effects = Effects::with_sight(save.sight);

        // Where they stood, if that is still somewhere to stand.
        if as_left
            && save.pos.is_finite()
            && !collision::overlaps_wall(&world.floor, save.pos, player::RADIUS)
        {
            world.player = world.player.moved_to(save.pos, save.yaw);
            world.player.look(0.0, save.pitch);
        }

        world.apply_gear();
        let fighter = &mut world.combat.fighter;
        fighter.health = save.health.clamp(1.0, fighter.max_health.max(1.0));
        fighter.mana = save.mana.clamp(0.0, fighter.max_mana.max(0.0));
        fighter.stamina = save.stamina.clamp(0.0, fighter.max_stamina.max(0.0));
        // On the weapon that is in hand by now, and no more than one flask's.
        let [coated, oiled] = save.coats;
        if fighter.venom > 0.0 {
            fighter.coated = coated.min(poison::COATED_HITS);
        }
        fighter.oiled = oiled.min(poison::OILED_HITS);
        world.character.health = fighter.health.ceil() as u32;
        world.character.mana = fighter.mana as u32;

        world.phase = Phase::Arriving { t: 0.0 };
        world.look_around();
        // Saved where they fell: it is in town that they wake. (Nobody
        // death is the end of is ever saved so.)
        if save.fallen && !save.character.permadeath {
            world.wake_in_town();
        }
        if !as_left {
            world.notify(FLOOR_SHIFTED);
        }
        world
    }

    /// Brings this floor, fresh from the generator, to how `state` says it
    /// was left. False, and nothing is changed, if `state` is not of this
    /// floor as it is made now.
    pub(crate) fn restore_floor(&mut self, state: &FloorState) -> bool {
        // What a boss had called up is no part of the floor as made; it is
        // told by its seed, and stands whether its caller still does or not.
        let callable: Vec<combat::Enemy> = self
            .combat
            .enemies
            .iter()
            .flat_map(combat::Enemy::could_call)
            .collect();
        let kind_of = |loot_seed: u64| {
            let mut made = self.combat.enemies.iter().chain(&callable);
            made.find(|x| x.loot_seed == loot_seed).map(|x| x.kind)
        };
        let same = state.fingerprint == self.made.fingerprint
            && state.chests_open.len() == self.combat.chests.len()
            && state.props.len() == self.combat.props.len()
            // A floor from before there were altars goes on without one.
            && (state.altars_spent.as_ref())
                .is_none_or(|a| a.is_empty() || a.len() == self.combat.altars.len())
            && state.enemies.iter().all(|e| kind_of(e.loot_seed).is_some())
            && state.kinds.iter().all(|(loot_seed, kind)| {
                kind_of(*loot_seed).is_some_and(|k| word(k.def().name) == *kind)
            })
            && state
                .doors_found
                .iter()
                .all(|door| self.made.secret_doors.contains(door))
            && state.doors_opened.iter().all(|&(x, y)| {
                self.floor.gate_at(x, y).is_some() || self.floor.barred_at(x, y).is_some()
            })
            && state
                .traps_known
                .iter()
                .all(|plate| self.combat.traps.iter().any(|t| t.at.plate == *plate));
        if !same {
            return false;
        }

        for &(x, y) in &state.doors_found {
            self.floor.reveal_secret_door(x, y);
        }
        for &(x, y) in &state.doors_opened {
            self.floor.open_door(x, y);
        }
        for trap in &mut self.combat.traps {
            trap.known = state.traps_known.contains(&trap.at.plate);
        }
        for (torch, &out) in self.torches.iter_mut().zip(&state.torches_out) {
            torch.out = out;
        }
        self.places.burn(&self.torches);
        let floor = &self.floor;
        self.combat.enemies.extend(callable);
        self.combat.enemies.retain_mut(|enemy| {
            let Some(left) = state
                .enemies
                .iter()
                .find(|e| e.loot_seed == enemy.loot_seed)
            else {
                // Slain before the save was made.
                return false;
            };
            let tile = (left.pos.x.floor() as i32, left.pos.y.floor() as i32);
            if !floor.blocks(tile.0, tile.1) {
                enemy.pos = left.pos;
                enemy.prev_pos = left.pos;
            }
            enemy.yaw = left.yaw;
            if let Some(t) = left.swelling {
                // Slain, and yet to burst; one of a kind that does not is
                // only slain.
                enemy.health = 0.0;
                enemy.mind = Mind::Swelling { t: t.max(0.0) };
                return enemy.kind.burst().is_some();
            }
            enemy.health = left.health.clamp(f32::MIN_POSITIVE, enemy.stats.max_health);
            enemy.count_calls();
            // One made whole again had called more than its health says,
            // though never more than it has calls to make.
            let most = enemy.kind.summons().map_or(0, |s| s.at.len());
            let made = state.calls.iter().find(|c| c.0 == enemy.loot_seed);
            if let Some(&(_, times)) = made {
                enemy.called = enemy.called.max((times as usize).min(most));
            }
            // Only a floor's boss is ever on its way home; it sets off
            // again from where it had got to.
            let homing = enemy.kind.is_boss() && state.returning.contains(&enemy.loot_seed);
            enemy.mind = if homing {
                Mind::Returning { t: 0.0 }
            } else if left.awake {
                Mind::Chasing
            } else {
                Mind::Idle
            };
            true
        });
        for (chest, &open) in self.combat.chests.iter_mut().zip(&state.chests_open) {
            if open {
                // Long open: its lid is right back.
                chest.opened = Some(combat::CHEST_OPEN_TIME);
            }
        }
        match &state.altars_spent {
            Some(spent) if !spent.is_empty() => {
                for (altar, &spent) in self.combat.altars.iter_mut().zip(spent) {
                    altar.spent = spent;
                }
            }
            _ => self.combat.altars.clear(),
        }
        self.combat.fighter.grave_spent = state.grave_spent;
        for (prop, &blows) in self.combat.props.iter_mut().zip(&state.props) {
            prop.blows_left = prop.blows_left.min(blows);
        }
        for (item, pos) in &state.ground {
            self.ground.put(GroundItem {
                item: item.clone(),
                pos: *pos,
            });
        }
        let (w, h, bits) = &state.explored;
        if (*w, *h) == self.explored.size()
            && let Some(map) = Explored::from_bits(*w, *h, bits.clone())
        {
            self.explored = map;
        }
        if let Some((pos, yaw)) = state.portal {
            // Long open, as it was by the time anyone could leave by it.
            self.portal = Some(Portal {
                called: state.called,
                ..Portal::standing(pos, yaw)
            });
            self.combat.fixed.push((pos, PORTAL_RADIUS));
        }
        self.deeds = state.deeds;
        // The ways through the floor may have changed.
        self.combat.ground_changed();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        combat::{EnemyKind, Event},
        items::{Class, Slot},
        player::Player,
        races::Race,
        rest::{self, Rests},
        town::Role,
    };
    use engine::{InputState, glam::Vec2};

    const DT: f32 = 1.0 / 60.0;

    /// The game `world` is, written to the text of a save and read back.
    fn through_a_file(world: &World) -> World {
        let save = world.to_save(1_800_000_000).expect("the living are saved");
        let text = save.to_text();
        let read = Save::parse(&text).unwrap_or_else(|e| panic!("{e}\n{text}"));
        World::from_save(&read)
    }

    #[test]
    fn a_floor_saved_before_there_were_altars_has_none() {
        let mut world = World::new(Run::at_depth(3, 2));
        let altar = |spent| crate::altars::Altar {
            pos: Vec2::ONE,
            yaw: 0.0,
            seed: 1,
            spent,
        };
        world.combat.altars = vec![altar(true)];
        let mut state = world.floor_state();
        world.combat.altars = vec![altar(false)];
        assert!(world.restore_floor(&state));
        assert_eq!(world.combat.altars, [altar(true)]);
        state.altars_spent = None;
        assert!(world.restore_floor(&state));
        assert!(world.combat.altars.is_empty());
        // Nor when it has been saved again, and is made with one again.
        let state = world.floor_state();
        world.combat.altars = vec![altar(false)];
        assert!(world.restore_floor(&state), "the floor is as it was");
        assert!(world.combat.altars.is_empty());
    }

    #[test]
    fn a_spent_altar_is_spent_in_the_game_read_back_and_a_whole_one_whole() {
        let mut world = (1..100)
            .map(|seed| World::new(Run::at_depth(seed, 3)))
            .find(|w| !w.combat.altars.is_empty())
            .expect("some floor has an altar");
        let whole = world.combat.altars.clone();
        assert!(!whole[0].spent);
        assert_eq!(through_a_file(&world).combat.altars, whole);
        world.combat.altars[0].spent = true;
        let back = through_a_file(&world);
        assert_eq!(back.combat.altars, world.combat.altars);
        assert_eq!(back.litter, world.litter);
    }

    /// A run on a floor of the dungeon with a secret door on it.
    fn on_a_floor_with_a_secret(depth: u32) -> World {
        (1..200)
            .map(|seed| World::new(Run::at_depth(seed, depth)))
            .find(|w| !w.floor.secret_doors().is_empty() && w.combat.enemies.len() >= 4)
            .expect("some floor has a secret door and a few enemies")
    }

    #[test]
    fn each_race_sees_from_its_own_height_wherever_it_goes() {
        let at_height = |world: &World, race: Race, when: &str| {
            let f = world.frame_params(1.0);
            let eyes = race.def().eyes;
            assert_eq!(f.camera.position.y, eyes, "{race:?} {when}");
            assert!(f.lighting.light_pos.y < eyes, "{race:?} {when}");
        };
        for race in Race::ALL {
            let mut world = World::new(Run::new(7));
            at_height(&world, Race::Human, "before being anyone");
            world.be("", race);
            at_height(&world, race, "at the start");
            at_height(&through_a_file(&world), race, "in a save of a floor");
            world.visit_town();
            at_height(&world, race, "in town");
            at_height(&through_a_file(&world), race, "in a save of the town");
            world.leave_town();
            at_height(&world, race, "back from a visit");
            world.wake_in_town();
            at_height(&world, race, "after a death");
            world.leave_town();
            world.enter_town(6);
            world.leave_town();
            assert_eq!(world.run.depth, 6);
            at_height(&world, race, "on a new floor");
        }
    }

    /// The middle of the floor of the first room that is not the one the
    /// player starts in.
    fn another_room(world: &World) -> Vec2 {
        let (ex, ey) = world.floor.entrance;
        let room = world
            .floor
            .rooms
            .iter()
            .find(|r| !r.secret && !r.contains(ex, ey))
            .expect("a floor has more than one room");
        let (x, y) = room.center();
        Vec2::new(x as f32 + 0.5, y as f32 + 0.5)
    }

    /// Plays `n` ticks with nothing pressed.
    fn idle(world: &mut World, n: u32) {
        let input = InputState::default();
        for _ in 0..n {
            world.tick(&input, DT);
        }
    }

    #[test]
    fn a_floor_comes_back_as_it_was_left() {
        let mut world = on_a_floor_with_a_secret(3);
        let fresh = World::new(world.run);

        // Two enemies are dead and gone, one is hurt and after the player.
        world.combat.enemies.remove(0);
        world.combat.enemies.remove(1);
        world.kills = 2;
        world.played = 61.75;
        world.daily = Some(20_819);
        let hurt = &mut world.combat.enemies[0];
        hurt.health = (hurt.stats.max_health / 3.0).max(1.0);
        hurt.mind = Mind::Chasing;
        hurt.pos += Vec2::new(0.125, -0.25);
        // A chest is open, its loot on the floor; a prop is smashed and
        // another dented; a secret door is found.
        assert!(!world.combat.chests.is_empty() || world.combat.props.len() > 1);
        if !world.combat.chests.is_empty() {
            world.open_chest(0);
        }
        if let Some(prop) = world.combat.props.first_mut() {
            prop.blows_left = 0;
        }
        let (dx, dy) = world.floor.secret_doors()[0];
        assert!(world.floor.reveal_secret_door(dx, dy));
        world.deeds = 1;
        // The player has gone somewhere, looked about, thrown something
        // down, been hurt and got on in the world.
        world.player = Player::new(another_room(&world), 2.5);
        world.player.look(0.0, -0.3);
        world.look_around();
        let thrown = world
            .character
            .inventory
            .take(crate::items::Place::Belt(0))
            .expect("a new character has a potion on the belt");
        world.drop_at_feet(vec![thrown]);
        world.gain_xp(450);
        world.character.currency = 321;
        world.combat.fighter.health -= 17.25;
        world.combat.fighter.stamina = 33.5;
        world.effects.start_sight();

        let back = through_a_file(&world);

        assert_eq!(back.run, world.run);
        assert_eq!(back.floor, world.floor, "tiles, found door and all");
        assert_ne!(back.floor, fresh.floor);
        assert_eq!(back.kills, 2);
        assert_eq!(back.played, 61.0, "whole seconds");
        assert_eq!(back.daily, world.daily);
        assert_eq!(back.deeds, 1);
        assert_eq!(back.made, world.made);
        // Who is left, where, and how they are.
        let roll = |w: &World| -> Vec<_> {
            w.combat
                .enemies
                .iter()
                .map(|e| (e.loot_seed, e.kind, e.elite, e.pos, e.health, e.weapon))
                .collect()
        };
        assert_eq!(roll(&back), roll(&world));
        assert_eq!(back.combat.enemies.len(), fresh.combat.enemies.len() - 2);
        assert_eq!(back.combat.enemies[0].mind, Mind::Chasing);
        assert!(
            back.combat.enemies[1..]
                .iter()
                .all(|e| e.mind == Mind::Idle)
        );
        // Chests, props, and what lies about.
        let lids = |w: &World| -> Vec<_> { w.combat.chests.iter().map(|c| c.is_open()).collect() };
        assert_eq!(lids(&back), lids(&world));
        let blows = |w: &World| -> Vec<_> { w.combat.props.iter().map(|p| p.blows_left).collect() };
        assert_eq!(blows(&back), blows(&world));
        assert_eq!(back.ground, world.ground);
        assert!(!back.ground.items().is_empty());
        // The map, the player and the character.
        assert_eq!(back.explored, world.explored);
        assert_eq!(back.player.pos, world.player.pos);
        assert_eq!(back.player.yaw, world.player.yaw);
        assert_eq!(back.player.pitch, world.player.pitch);
        assert_eq!(back.character.inventory, world.character.inventory);
        assert_eq!(back.character.level, world.character.level);
        assert_eq!(back.character.xp, world.character.xp);
        assert_eq!(back.character.points, world.character.points);
        assert_eq!(back.character.base, world.character.base);
        assert_eq!(back.character.perks, world.character.perks);
        assert_eq!(back.character.name, world.character.name);
        assert_eq!(back.character.currency, 321);
        assert_eq!(back.ids, world.ids);
        let (a, b) = (&back.combat.fighter, &world.combat.fighter);
        assert_eq!(
            (a.health, a.mana, a.stamina, a.max_health, a.max_mana),
            (b.health, b.mana, b.stamina, b.max_health, b.max_mana)
        );
        assert_eq!(a.weapon, b.weapon);
        assert_eq!(back.effects.sight_left(), world.effects.sight_left());
        // It fades in, and saving it again says the same thing.
        assert_eq!(back.phase, Phase::Arriving { t: 0.0 });
        assert_eq!(back.to_save(5), world.to_save(5));
    }

    #[test]
    fn what_is_left_on_the_weapon_comes_back() {
        for (class, venom) in [(Class::Rogue, 5), (Class::Barbarian, 0)] {
            let mut world = World::with_class(Run::at_depth(6, 7), class);
            (world.combat.fighter.coated, world.combat.fighter.oiled) = (venom, 9);
            let back = through_a_file(&world);
            let fighter = &back.combat.fighter;
            assert_eq!((fighter.coated, fighter.oiled), (venom, 9), "{class:?}");
            // No more than a flask gives, and venom on no other class's.
            let mut save = world.to_save(5).unwrap();
            save.coats = [200, 200];
            let fighter = World::from_save(&save).combat.fighter;
            let coat = if venom > 0 { poison::COATED_HITS } else { 0 };
            assert_eq!((fighter.coated, fighter.oiled), (coat, poison::OILED_HITS));
        }
    }

    #[test]
    fn rests_taken_and_the_buffs_they_left_come_back() {
        // The second floor of the second layer, both rests taken on it and
        // some of each buff run.
        let mut world = World::with_class(Run::at_depth(6, 7), Class::Mage);
        world.combat.enemies.clear();
        let plain = world.character.attributes();
        world.take_rest(rest::Kind::Short);
        world.take_rest(rest::Kind::Long);
        idle(&mut world, 200);
        let rests = world.character.rests;
        assert!((590.0..600.0).contains(&rests.left(rest::Kind::Long)));
        assert!((290.0..300.0).contains(&rests.left(rest::Kind::Short)));
        // More health than there would be room for without the buff.
        let full = world.combat.fighter.max_health;
        world.combat.fighter.health = full;

        let check = |back: &World, when: &str| {
            assert_eq!(back.character.rests, rests, "{when}");
            assert_eq!(back.character.attributes(), rests.boosted(plain), "{when}");
            assert_ne!(back.character.attributes(), plain, "{when}");
            let fighter = &back.combat.fighter;
            assert_eq!((fighter.health, fighter.max_health), (full, full), "{when}");
            for kind in rest::Kind::ALL {
                assert!(!back.character.rests.available(kind, 7), "{when}");
            }
        };
        let mut back = through_a_file(&world);
        check(&back, "on the floor");
        assert_eq!(back.to_save(5), world.to_save(5));
        assert_eq!(
            back.rest_refused(rest::Kind::Short),
            Some(rest::SHORT_TAKEN)
        );
        assert_eq!(back.rest_refused(rest::Kind::Long), Some(rest::LONG_TAKEN));
        // What was left runs on from there once the floor has faded in.
        idle(&mut back, 240);
        let left = back.character.rests.left(rest::Kind::Long);
        assert!(left < rests.left(rest::Kind::Long) && left > 580.0);

        // On a visit to Town by waystone the clocks stand still, and a save
        // made there has them and the floor's rests as they were.
        world.visit_town();
        assert!(world.town.is_some());
        idle(&mut world, 60);
        let back = through_a_file(&world);
        assert!(back.town.is_some() && back.parked.is_some());
        check(&back, "on a visit to Town");

        // Between layers, the next has rests of its own to give.
        world.enter_town(11);
        let back = through_a_file(&world);
        check(&back, "between layers");
        for kind in rest::Kind::ALL {
            assert!(back.character.rests.available(kind, 11));
        }
    }

    #[test]
    fn a_pack_comes_back_as_it_was_left() {
        let rats = |w: &World| {
            let rat = |e: &&crate::combat::Enemy| e.kind == EnemyKind::Rat;
            w.combat
                .enemies
                .iter()
                .filter(rat)
                .cloned()
                .collect::<Vec<_>>()
        };
        let mut world = (0..200)
            .map(|seed| World::new(Run::new(seed)))
            .find(|w| rats(w).len() >= 3)
            .expect("some floor has a pack");
        // One is slain, one hurt and after the player, one has wandered.
        let is_rat = |e: &crate::combat::Enemy| e.kind == EnemyKind::Rat;
        let slain = world.combat.enemies.iter().rposition(is_rat).unwrap();
        world.combat.enemies.remove(slain);
        let hurt = world
            .combat
            .enemies
            .iter_mut()
            .rfind(|e| is_rat(e))
            .unwrap();
        hurt.health = 5.0;
        hurt.mind = Mind::Chasing;
        hurt.pos += Vec2::new(0.2, -0.1);
        let left = rats(&world);
        let back = rats(&through_a_file(&world));
        assert_eq!(back.len(), left.len());
        for (was, is) in left.iter().zip(&back) {
            assert_eq!((was.loot_seed, was.elite), (is.loot_seed, is.elite));
            assert!((was.pos - is.pos).length() < 1e-3, "{} {}", was.pos, is.pos);
            assert_eq!((was.health, was.mind), (is.health, is.mind));
        }
    }

    #[test]
    fn play_goes_on_after_carrying_on() {
        let mut world = on_a_floor_with_a_secret(2);
        world.combat.enemies[0].mind = Mind::Chasing;
        let mut back = through_a_file(&world);
        idle(&mut back, 240);
        assert_eq!(back.phase, Phase::Playing);
        assert!(!back.mesh_dirty() || back.town.is_none());
        // And what happens next is what would have happened anyway: the
        // same chest gives the same things, with the same ids.
        if !world.combat.chests.is_empty() {
            let mut straight = on_a_floor_with_a_secret(2);
            let mut resumed = through_a_file(&straight);
            straight.open_chest(0);
            resumed.open_chest(0);
            let items =
                |w: &World| -> Vec<_> { w.ground.items().iter().map(|g| g.item.clone()).collect() };
            assert_eq!(items(&resumed), items(&straight));
            assert_eq!(resumed.character.currency, straight.character.currency);
            assert_eq!(resumed.character.xp, straight.character.xp);
        }
    }

    #[test]
    fn a_light_in_hand_or_at_the_belt_comes_back_lit() {
        use crate::items::{LightSource, Place};
        let mut world = World::with_class(Run::at_depth(6, 2), Class::Barbarian);
        // The kit's torch, taken in hand.
        let torch = world
            .character
            .inventory
            .items()
            .find(|(_, it)| it.light() == Some(LightSource::Torch))
            .map(|(at, _)| at)
            .expect("a new character carries a torch");
        assert!(matches!(torch, Place::Backpack(_)));
        assert_eq!(world.character.inventory.light(), None);
        world.character.inventory.equip(torch).unwrap();
        let back = through_a_file(&world);
        assert_eq!(back.character.inventory, world.character.inventory);
        assert_eq!(back.character.inventory.light(), Some(LightSource::Torch));
        // A lantern hung at the belt besides, and another lying about.
        let lantern = crate::loot::lantern(world.ids.next());
        let at = world.character.inventory.add(lantern).unwrap();
        assert_eq!(world.character.inventory.equip(at), Ok(Slot::Lantern));
        let spare = crate::loot::lantern(world.ids.next());
        world.drop_at_feet(vec![spare.clone()]);
        let back = through_a_file(&world);
        assert_eq!(back.character.inventory, world.character.inventory);
        assert_eq!(back.character.inventory.light(), Some(LightSource::Lantern));
        assert!(back.ground.items().iter().any(|g| g.item == spare));
        assert_eq!(back.ids, world.ids);
    }

    #[test]
    fn what_a_boss_called_up_is_kept_and_not_called_again() {
        // The Crypt's boss floor, with half of what it calls already up and
        // one of those slain.
        let mut world = World::new(Run::at_depth(7, 10));
        let at = |world: &World| {
            let bosses = &world.combat.enemies;
            bosses.iter().position(|e| e.kind.is_boss()).unwrap()
        };
        let i = at(&world);
        let boss = &mut world.combat.enemies[i];
        assert_eq!(boss.kind, EnemyKind::BoneAbbot);
        boss.health = 0.6 * boss.stats.max_health;
        boss.count_calls();
        boss.mind = Mind::Chasing;
        assert_eq!(boss.called, 1);
        let up: Vec<_> = boss.could_call().drain(..2).collect();
        let seeds: Vec<u64> = up.iter().map(|e| e.loot_seed).collect();
        world.combat.enemies.extend(up);
        for slain in [false, true] {
            if slain {
                let i = at(&world);
                world.combat.enemies.remove(i);
            }
            let state = world.floor_state();
            let mut back = World::new(Run::at_depth(7, 10));
            assert!(back.restore_floor(&state), "slain: {slain}");
            assert_eq!(back.combat.enemies.len(), world.combat.enemies.len());
            for seed in &seeds {
                let e = back.combat.enemies.iter().find(|e| e.loot_seed == *seed);
                assert_eq!(e.map(|e| e.kind), Some(EnemyKind::Skeleton));
            }
            if !slain {
                assert_eq!(back.combat.enemies[at(&back)].called, 1);
            }
        }
    }

    #[test]
    fn a_boss_made_whole_again_does_not_call_twice_for_being_saved() {
        // It called at 0.6 of its health, let the player go and mended.
        let mut world = World::new(Run::at_depth(7, 10));
        let at = |world: &World| {
            let all = &world.combat.enemies;
            all.iter().position(|e| e.kind.is_boss()).unwrap()
        };
        let i = at(&world);
        let boss = &mut world.combat.enemies[i];
        boss.health = 0.6 * boss.stats.max_health;
        boss.count_calls();
        assert_eq!((boss.called, boss.calls_by_health()), (1, 1));
        assert!(world.floor_state().calls.is_empty(), "its health says it");
        let boss = &mut world.combat.enemies[i];
        boss.health = boss.stats.max_health;
        assert_eq!((boss.called, boss.calls_by_health()), (1, 0));
        let seed = boss.loot_seed;
        let state = world.floor_state();
        assert_eq!(state.calls, [(seed, 1)]);

        let mut back = World::new(Run::at_depth(7, 10));
        assert!(back.restore_floor(&state));
        let boss = &back.combat.enemies[at(&back)];
        assert_eq!(boss.called, 1);
        assert_eq!(boss.health, boss.stats.max_health);
        assert_eq!(back.floor_state(), state, "saved again it is the same");

        // A file that says more than it has calls to make is not believed,
        // and one from before there was such a line reads as it did.
        let most = boss.kind.summons().unwrap().at.len();
        let mut wild = state.clone();
        wild.calls = vec![(seed, 1000)];
        let mut back = World::new(Run::at_depth(7, 10));
        assert!(back.restore_floor(&wild));
        assert_eq!(back.combat.enemies[at(&back)].called, most);
        let mut old = state.clone();
        old.calls.clear();
        let mut back = World::new(Run::at_depth(7, 10));
        assert!(back.restore_floor(&old));
        assert_eq!(back.combat.enemies[at(&back)].called, 0);
    }

    #[test]
    fn a_bloat_slain_and_swelling_still_bursts_once_after_carrying_on() {
        // One with nobody near enough to be caught when it goes: what
        // its burst slew would be the player's kill, and this is about
        // its own.
        let bloat = |w: &World| {
            w.combat.enemies.iter().position(|e| {
                e.kind == EnemyKind::Bloat
                    && w.combat
                        .enemies
                        .iter()
                        .all(|o| o.loot_seed == e.loot_seed || o.pos.distance(e.pos) > 5.0)
            })
        };
        let mut world = (1..200)
            .map(|seed| World::new(Run::at_depth(seed, 2)))
            .find(|w| bloat(w).is_some())
            .expect("some floor has a bloat on it");
        let i = bloat(&world).unwrap();
        let slain = &mut world.combat.enemies[i];
        let (pos, seed) = (slain.pos, slain.loot_seed);
        slain.health = 0.0;
        slain.mind = Mind::Swelling { t: 0.4 };
        let (xp, others) = (world.character.xp, world.combat.enemies.len() - 1);
        let mut back = through_a_file(&world);
        assert_eq!(back.combat.enemies.len(), others + 1);
        let e = back
            .combat
            .enemies
            .iter()
            .find(|e| e.loot_seed == seed)
            .expect("it is still there");
        assert_eq!((e.kind, e.pos, e.health), (EnemyKind::Bloat, pos, 0.0));
        assert_eq!(e.mind, Mind::Swelling { t: 0.4 });
        assert!(!e.is_alive());
        // It goes once, where it stood, when what was left of its fuse is
        // out, and pays nothing a second time.
        let mut went = Vec::new();
        for tick in 0..120 {
            idle(&mut back, 1);
            went.extend(back.events.iter().filter_map(|e| match *e {
                Event::EnemyBurst { pos, .. } => Some((tick, pos)),
                _ => None,
            }));
        }
        assert_eq!(went.len(), 1, "{went:?}");
        assert_eq!(went[0].1, pos);
        assert!((15..=20).contains(&went[0].0), "{went:?}");
        assert_eq!((back.kills, back.character.xp), (world.kills, xp));
        assert!(back.combat.enemies.iter().all(|e| e.loot_seed != seed));
        // And one that has burst is not there to burst again.
        assert_eq!(through_a_file(&back).combat.enemies.len(), others);
    }

    #[test]
    fn one_under_the_floor_is_saved_with_the_rest() {
        let mut world = World::new(Run::new(7));
        let mut gone = world.combat.enemies.pop().unwrap();
        gone.mind = Mind::Tunnelling { t: 0.5 };
        let seed = gone.loot_seed;
        world.combat.under.push(gone);
        let back = through_a_file(&world);
        assert!(back.combat.under.is_empty());
        let up = back.combat.enemies.iter().find(|e| e.loot_seed == seed);
        assert_eq!(up.unwrap().mind, Mind::Chasing);
    }

    #[test]
    fn the_dead_are_not_saved() {
        let mut world = World::new(Run::at_depth(4, 1));
        assert!(world.to_save(1).is_some());
        world.combat.fighter.health = 0.0;
        assert!(world.to_save(1).is_none());
        let mut world = World::new(Run::at_depth(4, 1));
        world.phase = Phase::Dead { t: 0.5 };
        assert!(world.to_save(1).is_none());
    }

    #[test]
    fn a_fallen_boss_stays_fallen_and_its_portal_open() {
        let mut world = World::new(Run::at_depth(9, 5));
        assert!(world.combat.boss_alive());
        world.loot_everything();
        let portal = world.portal.expect("the boss leaves a portal");
        let back = through_a_file(&world);
        assert!(!back.combat.boss_alive(), "the way down stays open");
        assert!(back.combat.enemies.is_empty());
        let there = back.portal.expect("the portal is still there");
        assert_eq!((there.pos, there.yaw), (portal.pos, portal.yaw));
        assert!(there.open() >= 1.0, "and can be stepped through");
        assert!(
            back.combat.fixed.contains(&(portal.pos, PORTAL_RADIUS)),
            "and is solid"
        );
        assert_eq!(back.ground, world.ground, "with all that fell from them");
        assert!(back.combat.chests.iter().all(|c| c.is_open()));
        assert!(
            !back
                .combat
                .enemies
                .iter()
                .any(|e| e.kind == EnemyKind::Lord)
        );
    }

    #[test]
    fn a_run_in_town_comes_back_in_town() {
        for class in Class::ALL {
            let mut world = World::with_class(Run::at_depth(21, 5), class);
            world.enter_town(6);
            world.character.currency = 900;
            world.gain_xp(1500);
            crate::training::train(&mut world.character, 0).expect("the first perk is in reach");
            world.apply_gear();
            // Something sold off the stall, and a walk across the square.
            let sold = world.town.as_mut().unwrap().stock.items.pop().unwrap();
            let stock = world.town.as_ref().unwrap().stock.clone();
            let trainer = world
                .town
                .as_ref()
                .unwrap()
                .npcs
                .iter()
                .find(|n| n.role == Role::Trainer)
                .unwrap()
                .pos;
            let arrival = world.player.pos;
            world.player = Player::new(arrival.lerp(trainer, 0.3), 1.0);

            let back = through_a_file(&world);
            let town = back.town.as_ref().expect("in town");
            assert_eq!(town.leads_to, 6);
            assert_eq!(town.stock, stock);
            assert!(town.stock.items.iter().all(|item| item.id != sold.id));
            assert_eq!(back.run, world.run);
            assert_eq!(back.player.pos, world.player.pos);
            assert_eq!(back.character.perks, world.character.perks);
            assert_eq!(
                back.character.perks[0].state,
                crate::items::PerkState::Trained
            );
            assert_eq!(back.character.currency, world.character.currency);
            assert_eq!(
                back.combat.fighter.max_health,
                world.combat.fighter.max_health
            );
            assert_eq!(
                back.combat.fighter.max_stamina,
                world.combat.fighter.max_stamina
            );
            assert!(back.portal.is_some() && back.combat.enemies.is_empty());
            assert_eq!(back.combat.fixed, world.combat.fixed);
            assert_eq!(back.explored, world.explored);
            // New goods take ids nothing has.
            assert!(back.ids.peek() > sold.id.0);
            assert_eq!(back.ids, world.ids);
        }
    }

    #[test]
    fn what_was_sold_comes_back_from_a_file_to_be_bought_back() {
        use crate::{shop::Keeper, shop::Stock, town::Town, traits::Trait};
        fn at(keeper: Keeper, town: &mut Option<Town>) -> &mut Stock {
            let town = town.as_mut().expect("in town");
            match keeper {
                Keeper::Merchant => &mut town.stock,
                Keeper::Jeweller => &mut town.jewels,
                Keeper::Smuggler => &mut town.contraband,
            }
        }
        for keeper in Keeper::ALL {
            let thief = (keeper == Keeper::Smuggler).then_some(Trait::Thief);
            let mut world = World::with_trait(Run::at_depth(21, 5), Class::Rogue, thief);
            world.enter_town(6);
            // Made last, so theirs are the highest ids there are.
            let wares = crate::loot::valuables_kit(Class::Rogue, 5, 11, &mut world.ids);
            let mut paid = Vec::new();
            for item in &wares[..3] {
                let place = world.character.inventory.add(item.clone()).unwrap();
                let stock = at(keeper, &mut world.town);
                paid.push(keeper.sell(&mut world.character, stock, place).unwrap());
            }
            let stock = at(keeper, &mut world.town).clone();
            assert!(stock.sold.iter().eq(wares[..3].iter().rev()), "{keeper:?}");

            let mut back = through_a_file(&world);
            assert_eq!(*at(keeper, &mut back.town), stock, "{keeper:?}");
            for (item, coin) in wares[..3].iter().zip(paid).rev() {
                let had = back.character.currency;
                let stock = at(keeper, &mut back.town);
                let place = keeper.buy_back(&mut back.character, stock, 0).unwrap();
                assert_eq!(back.character.inventory.get(place), Some(item));
                assert_eq!(back.character.currency, had - coin, "{keeper:?}");
            }

            // No new item takes an id that only something sold has.
            let mut save = world.to_save(1).unwrap();
            save.next_item_id = 1;
            let highest = stock.sold[0].id.0;
            assert_eq!(World::from_save(&save).ids.peek(), highest + 1);

            // A file from before has none of the lines, and nothing sold.
            let text = save.to_text();
            let before: String = text
                .lines()
                .filter(|l| !l.split(' ').next().unwrap().ends_with("sold"))
                .map(|l| format!("{l}\n"))
                .collect();
            assert_eq!(text.lines().count(), before.lines().count() + 3);
            let mut back = World::from_save(&Save::parse(&before).unwrap());
            let unsold = Stock {
                sold: Vec::new(),
                ..stock
            };
            assert_eq!(*at(keeper, &mut back.town), unsold, "{keeper:?}");
        }
    }

    #[test]
    fn a_floor_that_no_longer_comes_out_the_same_is_started_afresh_with_the_character_whole() {
        let mut world = on_a_floor_with_a_secret(3);
        world.combat.enemies.remove(0);
        world.player = Player::new(another_room(&world), 1.0);
        world.gain_xp(900);
        world.character.currency = 55;
        let level = world.character.level;
        let mut save = world.to_save(1).unwrap();
        let Spot::Floor(state) = &mut save.spot else {
            panic!("on a floor");
        };
        // As if the game that wrote it laid this floor out otherwise.
        state.fingerprint ^= 1;
        let back = World::from_save(&save);
        let fresh = World::new(world.run);
        assert_eq!(back.floor, fresh.floor);
        assert_eq!(back.combat.enemies.len(), fresh.combat.enemies.len());
        assert_eq!(back.player.pos, fresh.player.pos, "at the entrance");
        assert_eq!(back.notice(), Some(FLOOR_SHIFTED));
        assert_eq!(back.character.level, level);
        assert_eq!(back.character.currency, 55);
        assert_eq!(back.character.inventory, world.character.inventory);
        assert_eq!(back.run, world.run);

        // The same for a save whose counts do not match the floor.
        let mut save = world.to_save(1).unwrap();
        let Spot::Floor(state) = &mut save.spot else {
            panic!("on a floor");
        };
        state.props.push(1);
        assert_eq!(World::from_save(&save).notice(), Some(FLOOR_SHIFTED));
        let mut save = world.to_save(1).unwrap();
        let Spot::Floor(state) = &mut save.spot else {
            panic!("on a floor");
        };
        state.enemies[0].loot_seed ^= 0xFFFF;
        assert_eq!(World::from_save(&save).notice(), Some(FLOOR_SHIFTED));
    }

    #[test]
    fn an_enemy_never_comes_back_as_one_of_another_kind() {
        let world = on_a_floor_with_a_secret(3);
        let save = Save::parse(&world.to_save(1).unwrap().to_text()).unwrap();
        assert_eq!(World::from_save(&save).notice(), None);
        let with = |change: fn(&mut FloorState)| {
            let mut save = save.clone();
            let Spot::Floor(state) = &mut save.spot else {
                panic!("on a floor");
            };
            assert_eq!(state.kinds.len(), state.enemies.len());
            change(state);
            World::from_save(&save).notice().map(str::to_string)
        };
        // As if the game that wrote it stood another there, or one there no
        // longer is.
        let shifted = Some(FLOOR_SHIFTED.to_string());
        assert_eq!(with(|s| s.kinds[0].1 = "lord".to_string()), shifted);
        assert_eq!(with(|s| s.kinds[0].1 = "gone".to_string()), shifted);
        // A file from before kinds were written is taken as it always was.
        assert_eq!(with(|s| s.kinds.clear()), None);
    }

    #[test]
    fn a_save_that_has_been_meddled_with_does_no_harm() {
        let world = on_a_floor_with_a_secret(2);
        let mut save = world.to_save(1).unwrap();
        // Inside a wall, and with more of everything than there can be.
        save.pos = Vec2::new(0.5, 0.5);
        save.health = 1.0e9;
        save.mana = -5.0;
        save.stamina = 1.0e9;
        save.sight = 1.0e9;
        save.next_item_id = 1;
        save.character.rests = Rests::restored(2, 1, [1.0e9, f32::NAN]);
        if let Spot::Floor(state) = &mut save.spot {
            state.enemies[0].pos = Vec2::new(-40.0, 1.0e6);
            state.enemies[0].health = 1.0e9;
            for blows in &mut state.props {
                *blows = 200;
            }
        }
        let mut back = World::from_save(&save);
        let fresh = World::new(world.run);
        assert_eq!(back.player.pos, fresh.player.pos, "left at the entrance");
        let fighter = &back.combat.fighter;
        assert_eq!(fighter.health, fighter.max_health);
        assert_eq!(fighter.mana, 0.0);
        assert_eq!(fighter.stamina, fighter.max_stamina);
        assert!(back.effects.sight_left() <= crate::potions::SIGHT_TIME);
        assert!(back.character.rests.left(rest::Kind::Short) <= rest::SHORT.lasts);
        assert_eq!(back.character.rests.left(rest::Kind::Long), 0.0);
        let enemy = &back.combat.enemies[0];
        assert_eq!(enemy.pos, fresh.combat.enemies[0].pos);
        assert_eq!(enemy.health, enemy.stats.max_health);
        let blows = |w: &World| -> Vec<_> { w.combat.props.iter().map(|p| p.blows_left).collect() };
        assert_eq!(blows(&back), blows(&fresh), "no prop is made tougher");
        // No new item shares an id with one already carried.
        let carried: Vec<_> = back
            .character
            .inventory
            .items()
            .map(|(_, item)| item.id.0)
            .collect();
        assert!(carried.iter().all(|&id| id < back.ids.peek()));
        assert!(back.character.inventory.equipped(Slot::MainHand).is_some());
        idle(&mut back, 120);
    }

    /// The boss floor of `seed` at `depth` with nobody but its boss on it,
    /// and the player, who takes some killing, at the way in.
    fn with_its_boss(seed: u64, depth: u32) -> World {
        let mut world = World::new(Run::at_depth(seed, depth));
        world.combat.enemies.retain(|e| e.kind.is_boss());
        assert_eq!(world.combat.enemies.len(), 1);
        world.combat.fighter.max_health = 1.0e6;
        world.combat.fighter.health = 1.0e6;
        world
    }

    /// Runs `world` for `seconds`, its player unkillable at `at`: the boss,
    /// the first of the enemies, never leaves its room.
    fn hold(world: &mut World, at: Vec2, seconds: f32) {
        let lair = world.combat.lair.expect("a boss floor");
        for _ in 0..(seconds / DT) as u32 {
            world.player.pos = at;
            world.combat.fighter.health = world.combat.fighter.max_health;
            idle(world, 1);
            let boss = &world.combat.enemies[0];
            assert!(boss.kind.is_boss() && lair.holds(boss.pos), "{}", boss.pos);
            assert!(!collision::overlaps_wall(
                &world.floor,
                boss.pos,
                boss.stats.radius
            ));
        }
    }

    /// Seconds a game carried on takes to fade in, over which nothing stirs.
    const FADE: f32 = crate::world::FADE_TIME + 0.05;
    /// Seconds in which a boss let go of is home and whole, whatever is in
    /// its way.
    const HOME_AND_WHOLE: f32 = combat::LAIR_RETURN_LIMIT + 1.0 / combat::LAIR_MEND + 0.1;

    #[test]
    fn a_boss_saved_in_the_fight_or_on_its_way_home_keeps_to_its_room_after() {
        for depth in [5, 10, 15] {
            for seed in 1..=4 {
                let mut world = with_its_boss(seed, depth);
                let lair = world.combat.lair.unwrap();
                let outside = world.player.pos;
                assert!(!lair.holds(outside));
                // A few tiles off, in its room, for long enough to draw it
                // away from where it waits.
                let corner = [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y]
                    .map(|d| lair.home + d * 4.0)
                    .into_iter()
                    .find(|&p| {
                        let clear = world.combat.solids().all(|(c, r)| c.distance(p) > r + 0.4);
                        lair.holds(p) && clear
                    })
                    .expect("somewhere to stand");
                hold(&mut world, corner, 6.0);
                let boss = &mut world.combat.enemies[0];
                boss.health = 0.4 * boss.stats.max_health;
                assert!(boss.is_after_the_player());
                let settled = |w: &World, when: &str| {
                    let boss = &w.combat.enemies[0];
                    assert_eq!(boss.mind, Mind::Idle, "seed {seed} depth {depth} {when}");
                    assert_eq!(boss.health, boss.stats.max_health);
                    assert_eq!(boss.pos, lair.home);
                };

                // In the fight: it fights on, as hurt as it was.
                let mut back = through_a_file(&world);
                assert_eq!(back.combat.lair, Some(lair));
                assert_eq!(back.combat.enemies[0].pos, world.combat.enemies[0].pos);
                hold(&mut back, corner, 3.0);
                assert!(
                    back.combat.enemies[0].health
                        <= 0.4 * back.combat.enemies[0].stats.max_health + 0.1
                );
                hold(&mut back, outside, HOME_AND_WHOLE);
                settled(&back, "in the fight");

                // On its way home, and there and mending.
                for (seconds, when) in [(0.05, "on its way"), (2.5, "mending")] {
                    let mut gone = through_a_file(&world);
                    hold(&mut gone, outside, FADE + seconds);
                    let mut back = through_a_file(&gone);
                    assert_eq!(back.combat.enemies[0].pos, gone.combat.enemies[0].pos);
                    hold(&mut back, outside, FADE + HOME_AND_WHOLE);
                    settled(&back, when);
                    // And it is there to be fought.
                    hold(&mut back, corner, 6.0);
                    assert!(back.combat.enemies[0].is_after_the_player());
                }
            }
        }
    }

    #[test]
    fn a_boss_saved_on_its_way_home_is_still_on_its_way_with_the_player_back_in() {
        let mut world = with_its_boss(1, 5);
        let home = world.combat.lair.unwrap().home;
        let outside = world.player.pos;
        hold(&mut world, home + Vec2::Y * 2.0, 1.0);
        world.combat.enemies[0].health *= 0.1;
        hold(&mut world, outside, crate::combat::LAIR_GRACE + 0.1);
        hold(&mut world, home + Vec2::Y * 2.0, 0.1);
        assert!(world.combat.enemies[0].is_returning());
        let back = through_a_file(&world);
        assert!(back.combat.enemies[0].is_returning());
    }

    #[test]

    fn a_boss_that_has_mended_is_not_loaded_to_call_the_same_ones_again() {
        let mut world = with_its_boss(7, 10);
        let lair = world.combat.lair.unwrap();
        let outside = world.player.pos;
        let beside = lair.home + Vec2::Y * 2.0;
        hold(&mut world, beside, 0.5);
        world.combat.enemies[0].health *= 0.6;
        hold(&mut world, beside, 6.0);
        assert_eq!(world.combat.enemies.len(), 4, "it called three");
        hold(&mut world, outside, HOME_AND_WHOLE + 6.0);
        assert_eq!(world.combat.enemies[0].called, 1);

        let mut back = through_a_file(&world);
        assert_eq!(back.combat.enemies.len(), 4);
        // Fought down again, with the three it called still about.
        hold(&mut back, beside, 1.0);
        back.combat.enemies[0].health *= 0.6;
        hold(&mut back, beside, 6.0);
        let mut seeds: Vec<u64> = back.combat.enemies.iter().map(|e| e.loot_seed).collect();
        let up = seeds.len();
        seeds.sort_unstable();
        seeds.dedup();
        assert_eq!(seeds.len(), up, "two of the same enemy stand on the floor");
        assert_eq!(back.combat.enemies[0].called, 1);
    }
}
