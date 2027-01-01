//! Stealth (spec 4.3a): how much light is on the player, what that does to
//! how far off they are seen, and putting lights out.
//!
//! Light comes from the wall torches, a burning floor and an altar's fire,
//! each as far as it is in plain sight of the player, and from the torch or
//! the lantern they carry, which gives them away wherever they are. In full
//! light an enemy sees them from as far as it ever could; in the dark from
//! [`DARK`] of that. It hears them as well as before, and what it makes of
//! quiet gear, their race and their Dexterity is
//! [`crate::combat::Fighter::noticed_by`]'s.
//!
//! A wall torch is put out with the use key and stays out. The light the
//! player carries is put out, and lit again, with [`LIGHT_KEY`].

use engine::{KeyCode, glam::Vec2};

use crate::{
    combat::{EnemyKind, line_of_sight},
    interact,
    items::LightSource,
    torches::{TORCH_RADIUS, Torch},
    world::World,
};

/// The key that puts out the light the player carries, and lights it again.
pub const LIGHT_KEY: KeyCode = KeyCode::KeyL;
/// How far off an enemy sees somebody with no light on them, as a share of
/// how far it sees them in full light.
pub const DARK: f32 = 0.4;
/// How far the light of a burning floor and of an altar's fire goes on past
/// its edge, in tiles.
const FIRE_RADIUS: f32 = 4.0;

/// From how many times as far off a `kind` sees somebody `lit` from 0 to 1.
/// A sub-boss or a boss knows its own room in the dark.
pub fn seen_from(lit: f32, kind: EnemyKind) -> f32 {
    if kind.is_boss_tier() {
        1.0
    } else {
        DARK + (1.0 - DARK) * lit.clamp(0.0, 1.0)
    }
}

/// How much of a light that fades to nothing at `radius` is on somebody
/// `dist` from it: all of it over the nearer half.
fn shine(dist: f32, radius: f32) -> f32 {
    (2.0 * (1.0 - dist / radius)).clamp(0.0, 1.0)
}

impl World {
    /// How much light is on the player, from 0 (none) to 1.
    pub fn lit(&self) -> f32 {
        if self.light().is_some() {
            return 1.0;
        }
        let me = self.player.pos;
        let torches = self.torches.iter().filter(|t| !t.out).map(|t| {
            let at = t.light_pos();
            (Vec2::new(at.x, at.z), 0.0, TORCH_RADIUS)
        });
        let blazes = self.combat.blazes.iter();
        let altars = self.combat.altars.iter().filter(|a| !a.spent);
        let light: f32 = torches
            .chain(blazes.map(|b| (b.pos, b.radius, FIRE_RADIUS)))
            .chain(altars.map(|a| (a.pos, 0.0, FIRE_RADIUS)))
            .map(|(at, edge, radius)| (at, shine((at.distance(me) - edge).max(0.0), radius)))
            .filter(|&(at, shine)| shine > 0.0 && line_of_sight(&self.floor, at, me))
            .map(|(_, shine)| shine)
            .sum();
        light.min(1.0)
    }

    /// Where there is a flame that gas would catch from, while there is gas: a
    /// torch burning on a wall, or in the player's hand. A lantern is shut.
    pub(crate) fn flames(&self) -> Vec<Vec2> {
        if self.combat.clouds.is_empty() {
            return Vec::new();
        }
        let hand = (self.light() == Some(LightSource::Torch)).then_some(self.player.pos);
        let walls = self.torches.iter().filter(|t| !t.out).map(Torch::light_pos);
        walls.map(|at| Vec2::new(at.x, at.z)).chain(hand).collect()
    }

    /// The torch on the wall the player is facing, if it is in reach and
    /// burns. ([Town] has none.)
    pub(crate) fn torch_in_reach(&self) -> Option<usize> {
        let (me, forward) = (self.player.pos, self.player.forward());
        let wall = interact::facing_tile(&self.floor, me, forward, interact::REACH)?;
        self.torches
            .iter()
            .position(|t| !t.out && t.wall_tile() == wall && (me - t.mount()).dot(t.facing()) > 0.0)
    }

    /// Puts out the wall torch at index `i`, for good.
    pub(crate) fn snuff(&mut self, i: usize) {
        self.torches[i].out = true;
        self.places.burn(&self.torches);
    }

    /// Puts out the light the player carries, or lights it again.
    pub(crate) fn douse(&mut self) {
        if self.character.inventory.light().is_none() {
            self.notify("You carry no light");
            return;
        }
        self.doused = !self.doused;
        self.notify(if self.doused {
            "You put out your light"
        } else {
            "You light your way again"
        });
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::FRAC_PI_2;

    use engine::InputState;

    use super::*;
    use crate::{
        combat::{Enemy, Event, Mind},
        items::{Attribute, Class},
        player::Player,
        run::Run,
        save::format::Save,
        torches::{self, TORCH_LIGHT},
        traps::{GAS_FUSE, Trap, TrapKind},
        world::{USE_KEY, Used},
    };

    const DT: f32 = 1.0 / 60.0;
    /// Facing east.
    const EAST: f32 = FRAC_PI_2;

    /// A long hall with one torch, at its west end, and a wall across the
    /// middle with a way round it at the north. The player is at `at`,
    /// facing west, and nobody else is there.
    fn hall(class: Class, at: Vec2) -> World {
        let mut world = World::with_class(Run::new(3), class);
        world.set_floor(dungeon::Floor::from_ascii(&[
            "######################",
            "#....................#",
            "#.........#..........#",
            "#.........#..........#",
            "######################",
        ]));
        world.combat.enemies.clear();
        world.torches = vec![Torch {
            tile: (1, 3),
            wall: (-1, 0),
            phase: 0.0,
            out: false,
        }];
        world.places.burn(&world.torches);
        world.player = Player::new(at, -EAST);
        world
    }

    fn press(world: &mut World, key: Option<KeyCode>) {
        let mut input = InputState::default();
        if let Some(key) = key {
            input.key(key, true);
        }
        world.tick(&input, DT);
    }

    /// Whether a fresh `kind` standing `off` tiles east of the player notices
    /// them in a tick.
    fn notices(world: &mut World, kind: EnemyKind, off: f32) -> bool {
        let at = world.player.pos + Vec2::X * off;
        world.combat.enemies = vec![Enemy::new(kind, false, 1, at)];
        press(world, None);
        world.combat.enemies[0].mind != Mind::Idle
    }

    #[test]
    fn light_is_on_the_player_near_a_torch_in_plain_sight_and_not_far_or_behind_a_wall() {
        let lit = |x: f32, y: f32| hall(Class::Rogue, Vec2::new(x, y)).lit();
        assert_eq!(lit(2.5, 3.5), 1.0);
        let dim = lit(5.5, 3.5);
        assert!(dim > 0.05 && dim < 0.95, "{dim}");
        assert_eq!(lit(8.5, 3.5), 0.0);
        // Two together are more than one, and never more than all.
        let mut world = hall(Class::Rogue, Vec2::new(5.5, 3.5));
        let torch = world.torches[0];
        world.torches.push(torch);
        assert!(world.lit() > dim && world.lit() <= 1.0);
        // Near, with a wall between.
        let mut world = hall(Class::Rogue, Vec2::new(11.5, 3.5));
        world.torches[0].tile = (9, 3);
        world.torches[0].wall = (1, 0);
        assert_eq!(world.lit(), 0.0);
    }

    #[test]
    fn an_enemy_sees_somebody_in_the_dark_from_two_fifths_as_far_and_a_boss_does_not_care() {
        for (kind, share) in [
            (EnemyKind::Rat, DARK),
            (EnemyKind::Skeleton, DARK),
            (EnemyKind::Brute, 1.0),
            (EnemyKind::Lord, 1.0),
        ] {
            let mut world = hall(Class::Barbarian, Vec2::new(8.5, 1.5));
            assert_eq!(world.lit(), 0.0);
            let far = kind.base().notice * world.combat.fighter.noticed_by(kind);
            assert!(notices(&mut world, kind, far * share - 0.1), "{kind:?}");
            if share < 1.0 {
                assert!(!notices(&mut world, kind, far * share + 0.1), "{kind:?}");
            }
            // With a light in hand, from as far as ever.
            assert!(world.give_light(LightSource::Torch));
            assert!(notices(&mut world, kind, far - 0.1), "{kind:?}");
        }
    }

    #[test]
    fn the_dark_hides_nobody_from_an_enemy_s_ears() {
        let mut world = hall(Class::Barbarian, Vec2::new(8.5, 1.5));
        // One that sees next to nothing, close by.
        let at = world.player.pos + Vec2::X * 1.4;
        let mut e = Enemy::new(EnemyKind::Rat, false, 1, at);
        e.stats.notice = 0.1;
        world.combat.enemies = vec![e];
        press(&mut world, None);
        assert_ne!(world.combat.enemies[0].mind, Mind::Idle);
    }

    #[test]
    fn the_use_key_puts_a_torch_out_and_all_that_came_of_it_goes() {
        let mut world = hall(Class::Rogue, Vec2::new(1.8, 3.5));
        let eye = engine::glam::Vec3::new(1.8, 0.7, 3.5);
        let shining = |w: &World| torches::lights(&w.torches, TORCH_LIGHT, eye, 0.0, 1.0).len();
        assert_eq!((world.lit(), shining(&world)), (1.0, 1));
        assert!(world.prompt().unwrap().contains("Put out the torch"));
        // Not with their back to it.
        world.player.yaw = EAST;
        assert_eq!(world.prompt(), None);
        world.player.yaw = -EAST;
        press(&mut world, Some(USE_KEY));
        assert!(world.torches[0].out && world.places.torches.is_empty());
        assert_eq!((world.lit(), shining(&world)), (0.0, 0));
        // Once out there is nothing left to do to it.
        assert_eq!((world.prompt(), world.use_key()), (None, Used::Nothing));
    }

    #[test]
    fn a_torch_put_out_stays_out_through_a_save_and_a_new_floor_s_all_burn() {
        let mut world = World::new(Run::new(5));
        let n = world.torches.len();
        assert!(n > 1);
        world.snuff(1);
        let text = world.to_save(1).unwrap().to_text();
        let back = World::from_save(&Save::parse(&text).unwrap());
        assert_eq!(back.torches, world.torches);
        assert_eq!(back.places, world.places);
        assert_eq!(back.places.torches.len(), n - 1);
        // One from before torches could be put out.
        let old = text
            .lines()
            .filter(|l| !l.starts_with("snuffed"))
            .collect::<Vec<_>>()
            .join("\n");
        let back = World::from_save(&Save::parse(&old).unwrap());
        assert!(back.torches.iter().all(|t| !t.out));
        world.set_floor(Run::at_depth(5, 2).generate_floor());
        assert!(world.torches.iter().all(|t| !t.out));
    }

    #[test]
    fn the_light_in_hand_goes_out_on_its_key_and_comes_back() {
        let mut world = hall(Class::Rogue, Vec2::new(8.5, 1.5));
        press(&mut world, Some(LIGHT_KEY));
        assert_eq!(world.notice(), Some("You carry no light"));
        assert!(world.give_light(LightSource::Lantern));
        assert_eq!(world.lit(), 1.0);
        press(&mut world, Some(LIGHT_KEY));
        assert_eq!((world.light(), world.lit()), (None, 0.0));
        press(&mut world, Some(LIGHT_KEY));
        assert_eq!(world.light(), Some(LightSource::Lantern));
        // Put out and taken off, the next one put on burns.
        press(&mut world, Some(LIGHT_KEY));
        let slot = crate::items::Slot::Lantern;
        world.character.inventory.unequip(slot).unwrap();
        press(&mut world, None);
        assert!(world.give_light(LightSource::Torch));
        assert_eq!(world.light(), Some(LightSource::Torch));
    }

    #[test]
    fn gas_goes_up_at_a_torch_on_the_wall_or_in_the_hand_and_not_at_one_put_out() {
        // Whether gas let out at `plate` goes up, and after how long.
        let goes_up = |plate: (u32, u32), change: &dyn Fn(&mut World)| {
            let mut world = hall(Class::Rogue, Vec2::new(plate.0 as f32 + 0.5, 1.5));
            world.combat.fighter.max_health = 1.0e6;
            world.combat.fighter.health = 1.0e6;
            let at = dungeon::DartTrap {
                plate,
                slit: (0, plate.1),
                dir: (1, 0),
                against: (0, 0),
            };
            let mut trap = Trap::new(at, TrapKind::Gas, 1);
            trap.spring();
            world.combat.traps = vec![trap];
            change(&mut world);
            let mut let_out = None;
            (0..480).find_map(|tick| {
                press(&mut world, None);
                let has = |f: fn(&Event) -> bool| world.events.iter().any(f);
                if has(|e| matches!(e, Event::GasVented { .. })) {
                    let_out = Some(tick);
                }
                has(|e| matches!(e, Event::GasLit { .. }))
                    .then(|| (tick - let_out.expect("let out first")) as f32 * DT)
            })
        };
        let soon = |after: Option<f32>| after.is_some_and(|t| (t - GAS_FUSE).abs() < 0.05);
        let (by_torch, far) = ((2, 3), (7, 1));
        assert!(soon(goes_up(by_torch, &|_| {})));
        assert_eq!(goes_up(by_torch, &|w| w.snuff(0)), None);
        assert_eq!(goes_up(far, &|_| {}), None);
        let hold = |w: &mut World, light| assert!(w.give_light(light));
        assert!(soon(goes_up(far, &|w| hold(w, LightSource::Torch))));
        assert_eq!(goes_up(far, &|w| hold(w, LightSource::Lantern)), None);
        let doused = |w: &mut World| {
            hold(w, LightSource::Torch);
            w.douse();
        };
        assert_eq!(goes_up(far, &doused), None);
    }

    #[test]
    fn a_deft_rogue_gets_to_a_skeleton_s_side_in_the_dark_and_not_in_the_light() {
        // How near they come, walking up to it, before it notices.
        let nearest = |dex: i32, light: bool| {
            let mut world = hall(Class::Rogue, Vec2::new(12.5, 1.5));
            world.character.base.set(Attribute::Dexterity, dex);
            world.apply_gear();
            if light {
                assert!(world.give_light(LightSource::Torch));
            }
            let mut off = 8.5;
            while !notices(&mut world, EnemyKind::Skeleton, off) {
                off -= 0.05;
            }
            off
        };
        let (green, deft) = (nearest(14, false), nearest(25, false));
        assert!(nearest(14, true) > 7.0);
        // A Shadowstep (3.5 tiles) reaches from there.
        assert!(green < 3.5, "{green}");
        // And the deft come nearer still.
        assert!(deft < 2.5, "{deft}");
    }
}
