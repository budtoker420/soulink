//! Character growth (spec 4.6): what earns experience and how much of it,
//! and what the HUD is told about experience just gained. Pure game logic.
//!
//! The levels themselves, and the attribute points they bring, are the
//! character's: [`crate::items::Character::gain_xp`] and
//! [`crate::items::Character::spend_point`].
//!
//! Worn Scholar makes all of it worth more ([`learned`]), counted out in
//! whole points by [`grow`], which coin found shares.

use crate::{
    combat::EnemyKind,
    enchants::{Enchant, Worn},
    rng::Rng,
};

/// Something the player did that earns experience.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Deed {
    /// Slew an enemy.
    Slew { kind: EnemyKind, elite: bool },
    /// Opened a chest.
    OpenedChest,
    /// Found the hidden door of a secret room.
    FoundSecretRoom,
}

/// Experience for an ordinary skeleton on the first floor: "some".
pub const SKELETON_XP: u64 = 12;
/// One rat of a pack of three or four, which together are worth about a
/// skeleton.
pub const RAT_XP: u64 = 3;
/// A ghoul falls faster than a skeleton and is worth a little less.
pub const GHOUL_XP: u64 = 10;
/// A bloat takes longer to fell than a skeleton, and has to be stepped back
/// from after.
pub const BLOAT_XP: u64 = 14;
/// A wight: a guard to be broken before it can be hurt.
pub const WIGHT_XP: u64 = 16;
/// One spider of a nest of two or three.
pub const SPIDER_XP: u64 = 6;
/// An imp: little health, and trouble for as long as it is left alone.
pub const IMP_XP: u64 = 12;
/// A gaoler.
pub const GAOLER_XP: u64 = 16;
/// An elite is worth this many of the ordinary enemy it is a tougher kind of.
pub const ELITE_XP: u64 = 3;
/// A sub-boss: "a lot".
pub const SUB_BOSS_XP: u64 = 150;
/// A layer's boss: "a substantial amount".
pub const BOSS_XP: u64 = 450;
/// Opening a chest: "a little".
pub const CHEST_XP: u64 = 5;
/// Finding a secret room: a little, but more than a chest in plain sight.
pub const SECRET_ROOM_XP: u64 = 15;
/// How much more everything is worth for each floor further down, as a
/// share of its worth on the first floor. Deeper floors are harder and
/// levels cost more, so their rewards grow too.
pub const DEPTH_XP: f32 = 0.2;

impl Deed {
    /// What the deed is worth on the first floor.
    pub fn base_xp(self) -> u64 {
        match self {
            Deed::Slew { kind, elite } => {
                let base = kind.def().xp;
                if elite { base * ELITE_XP } else { base }
            }
            Deed::OpenedChest => CHEST_XP,
            Deed::FoundSecretRoom => SECRET_ROOM_XP,
        }
    }

    /// What the deed is worth at `depth` (1 is the first floor), rounded to
    /// a whole point and never nothing.
    pub fn xp(self, depth: u32) -> u64 {
        let deeper = 1.0 + DEPTH_XP * depth.saturating_sub(1) as f32;
        ((self.base_xp() as f32 * deeper).round() as u64).max(1)
    }
}

/// What experience earned is worth, as a multiple, with `worn` on:
/// Scholar's share more of all of it, whatever earned it.
pub fn learned(worn: &Worn) -> f64 {
    1.0 + f64::from(worn.share(Enchant::Scholar))
}

/// `amount` made `by` times as much (1 or more), in whole units: the whole
/// part always, and one more with the chance of what is left over, drawn
/// from `rng`. Rounding would turn a tenth more on a find of three coins
/// into nothing at all; this way it is worth a tenth more over many finds,
/// as the enchant says, and the same stream still grows the same. Nothing
/// is drawn when nothing is left over, so without an enchant worn the
/// stream is left as it was.
pub fn grow(amount: u64, by: f64, rng: &mut Rng) -> u64 {
    if amount == 0 || !by.is_finite() || by <= 1.0 {
        return amount;
    }
    let grown = amount as f64 * by;
    let whole = grown.floor();
    let over = grown - whole;
    // A float-to-integer cast saturates, so nothing can overflow it.
    let whole = (whole as u64).max(amount);
    if over > 0.0 && rng.chance(over as f32) {
        whole.saturating_add(1)
    } else {
        whole
    }
}

/// Seconds the HUD keeps showing experience just gained.
pub const GAIN_TIME: f32 = 2.5;
/// Seconds the HUD makes something of a new level.
pub const LEVEL_UP_TIME: f32 = 4.0;

/// Experience gained in the last few moments, for the HUD: a running total
/// that stays up while more keeps coming, and the moment of a level-up.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct XpFeed {
    /// Experience gained since the total last went off the HUD.
    pub gained: u64,
    /// Seconds the total has left on show; 0 when there is none to show.
    pub gained_left: f32,
    /// Seconds left of the level-up's moment; 0 when there is none.
    pub level_up_left: f32,
}

impl XpFeed {
    /// Notes `amount` experience gained, and whether it brought `levels`
    /// new levels.
    pub fn gain(&mut self, amount: u64, levels: u32) {
        if amount > 0 {
            self.gained = self.gained.saturating_add(amount);
            self.gained_left = GAIN_TIME;
        }
        if levels > 0 {
            self.level_up_left = LEVEL_UP_TIME;
        }
    }

    /// Runs the timers down by `dt` seconds.
    pub fn tick(&mut self, dt: f32) {
        self.gained_left = (self.gained_left - dt).max(0.0);
        if self.gained_left <= 0.0 {
            self.gained = 0;
        }
        self.level_up_left = (self.level_up_left - dt).max(0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KINDS: [EnemyKind; EnemyKind::ALL.len()] = EnemyKind::ALL;

    fn slew(kind: EnemyKind) -> Deed {
        Deed::Slew { kind, elite: false }
    }

    #[test]
    fn bigger_deeds_are_worth_more() {
        // A little for chests and secrets, some for ordinary enemies, a lot
        // for a sub-boss, a substantial amount for a boss.
        let chest = Deed::OpenedChest.xp(1);
        let secret = Deed::FoundSecretRoom.xp(1);
        let ghoul = slew(EnemyKind::Ghoul).xp(1);
        let skeleton = slew(EnemyKind::Skeleton).xp(1);
        let bloat = slew(EnemyKind::Bloat).xp(1);
        let sub_boss = slew(EnemyKind::Brute).xp(1);
        let boss = slew(EnemyKind::Lord).xp(1);
        assert!(chest > 0 && chest < ghoul);
        assert!(chest < secret && secret < 2 * skeleton);
        assert!(ghoul <= skeleton);
        assert!(bloat > skeleton && bloat < 2 * skeleton);
        assert!(sub_boss >= 10 * skeleton, "a sub-boss is worth a roomful");
        assert!(boss >= 2 * sub_boss, "a boss is worth sub-bosses");
    }

    #[test]
    fn a_pack_of_rats_teaches_no_more_than_a_skeleton() {
        for depth in 1..30 {
            let (rat, skeleton) = (slew(EnemyKind::Rat), slew(EnemyKind::Skeleton));
            assert!(3 * rat.xp(depth) >= skeleton.xp(depth) / 2, "{depth}");
            // Rounding aside.
            assert!(4 * rat.xp(depth) <= skeleton.xp(depth) + 2, "{depth}");
        }
    }

    #[test]
    fn elites_are_worth_more_than_what_they_are_made_from() {
        for kind in [
            EnemyKind::Skeleton,
            EnemyKind::Rat,
            EnemyKind::Ghoul,
            EnemyKind::Bloat,
            EnemyKind::Imp,
            EnemyKind::Gaoler,
        ] {
            let elite = Deed::Slew { kind, elite: true };
            for depth in [1, 3, 9] {
                assert_eq!(elite.base_xp(), ELITE_XP * slew(kind).base_xp());
                assert!(elite.xp(depth) > 2 * slew(kind).xp(depth));
                // But a sub-boss is still the bigger prize.
                assert!(elite.xp(depth) < slew(EnemyKind::Brute).xp(depth));
            }
        }
    }

    #[test]
    fn everything_is_worth_more_further_down() {
        let mut deeds: Vec<Deed> = KINDS.into_iter().map(slew).collect();
        deeds.extend([Deed::OpenedChest, Deed::FoundSecretRoom]);
        for deed in deeds {
            assert_eq!(deed.xp(1), deed.base_xp());
            assert_eq!(deed.xp(0), deed.xp(1), "depth 0 counts as the first");
            let mut last = 0;
            for depth in 1..40 {
                let xp = deed.xp(depth);
                assert!(xp >= last && xp > 0, "{deed:?} at {depth}");
                last = xp;
            }
            assert!(deed.xp(6) > deed.xp(1), "{deed:?}");
            // Doubled by the sixth floor: 1 + 5 x 0.2.
            assert_eq!(deed.xp(6), 2 * deed.base_xp());
        }
        assert_eq!(slew(EnemyKind::Lord).xp(u32::MAX), {
            let deeper = 1.0 + DEPTH_XP * (u32::MAX - 1) as f32;
            (BOSS_XP as f32 * deeper).round() as u64
        });
    }

    #[test]
    fn growing_pays_the_share_in_whole_points_on_average() {
        // Nothing grown is nothing, and without a share nothing is drawn.
        let mut rng = Rng::new(4);
        let before = rng.clone();
        assert_eq!(grow(0, 1.5, &mut rng), 0);
        assert_eq!(grow(12, 1.0, &mut rng), 12);
        assert_eq!(grow(12, 0.5, &mut rng), 12, "never less");
        assert_eq!(grow(12, f64::NAN, &mut rng), 12);
        assert_eq!(rng, before);
        // A whole share pays exactly, and draws nothing either.
        assert_eq!(grow(12, 1.5, &mut rng), 18);
        assert_eq!(rng, before);
        // A tenth more on three: three or four, a tenth more over many.
        let n = 20_000;
        let mut total = 0;
        for key in 0..n {
            let got = grow(3, 1.1, &mut Rng::new(key));
            assert!((3..=4).contains(&got), "{got}");
            total += got;
        }
        let mean = total as f64 / n as f64;
        assert!((mean - 3.3).abs() < 0.02, "{mean}");
        // The same stream grows the same.
        assert_eq!(
            grow(7, 1.25, &mut Rng::new(9)),
            grow(7, 1.25, &mut Rng::new(9))
        );
        assert_eq!(grow(u64::MAX, 2.0, &mut Rng::new(1)), u64::MAX);
    }

    #[test]
    fn scholar_makes_experience_worth_its_share_more() {
        use crate::{
            enchants::Enchantment,
            items::{Attributes, Item, ItemId, ItemKind, Rarity},
        };
        let ring = |id, power| Item {
            id: ItemId(id),
            name: "Ring".to_string(),
            rarity: Rarity::Rare,
            kind: ItemKind::Ring,
            bonuses: Attributes::ZERO,
            item_level: 1,
            enchants: vec![Enchantment {
                kind: Enchant::Scholar,
                power,
            }],
            modifiers: Vec::new(),
        };
        assert_eq!(learned(&Worn::NONE), 1.0);
        assert!((learned(&Worn::of(&[ring(1, 15)])) - 1.15).abs() < 1e-6);
        // Two worn rings add up, to Scholar's cap.
        let three = [ring(1, 15), ring(2, 15), ring(3, 15)];
        let cap = 1.0 + f64::from(Enchant::Scholar.cap()) / 100.0;
        assert!((learned(&Worn::of(&three)) - cap).abs() < 1e-6);
    }

    #[test]
    fn the_feed_sums_gains_and_lets_them_go() {
        let mut feed = XpFeed::default();
        feed.tick(1.0);
        assert_eq!(feed, XpFeed::default());

        feed.gain(12, 0);
        assert_eq!((feed.gained, feed.gained_left), (12, GAIN_TIME));
        assert_eq!(feed.level_up_left, 0.0);
        // More while it is still up adds on and starts the time again.
        feed.tick(1.0);
        feed.gain(30, 0);
        assert_eq!((feed.gained, feed.gained_left), (42, GAIN_TIME));
        // Left alone it goes, and the next gain starts from nothing.
        feed.tick(GAIN_TIME);
        assert_eq!((feed.gained, feed.gained_left), (0, 0.0));
        feed.gain(5, 0);
        assert_eq!(feed.gained, 5);
        // Nothing gained shows nothing.
        let before = feed;
        feed.gain(0, 0);
        assert_eq!(feed, before);
    }

    #[test]
    fn the_feed_marks_a_level_up_for_longer_than_the_gain() {
        let mut feed = XpFeed::default();
        feed.gain(100, 1);
        assert_eq!(feed.level_up_left, LEVEL_UP_TIME);
        assert!(LEVEL_UP_TIME > GAIN_TIME);
        feed.tick(GAIN_TIME);
        assert_eq!(feed.gained, 0);
        assert!(feed.level_up_left > 0.0);
        feed.tick(LEVEL_UP_TIME);
        assert_eq!(feed, XpFeed::default());
    }
}

/// How the awards add up over real floors, and how the world hands them out.
#[cfg(test)]
mod in_the_world {
    use super::*;
    use crate::{
        combat::Combat,
        items::{Character, Class, POINTS_PER_LEVEL},
        player::Player,
        run::Run,
        world::{Phase, USE_KEY, Used, World},
    };
    use dungeon::Floor;
    use engine::{InputState, KeyCode, glam::Vec2};

    const DT: f32 = 1.0 / 60.0;

    /// What a floor is worth with everything on it slain, opened and found:
    /// (its enemies, its chests and secret rooms).
    fn floor_xp(seed: u64, depth: u32) -> (u64, u64) {
        let floor = Run::at_depth(seed, depth).generate_floor();
        let mut combat = Combat::new();
        combat.populate(&floor, seed);
        let kills = combat
            .enemies
            .iter()
            .map(|e| slew(e.kind, e.elite).xp(depth))
            .sum();
        let secrets = floor.rooms.iter().filter(|r| r.secret).count() as u64;
        let finds = combat.chests.len() as u64 * Deed::OpenedChest.xp(depth)
            + secrets * Deed::FoundSecretRoom.xp(depth);
        (kills, finds)
    }

    fn slew(kind: EnemyKind, elite: bool) -> Deed {
        Deed::Slew { kind, elite }
    }

    #[test]
    fn a_cleared_layer_is_worth_about_five_levels() {
        for seed in 1..=12 {
            let mut c = Character::new("Test", Class::Barbarian);
            for depth in 1..=10 {
                let (kills, finds) = floor_xp(seed, depth);
                c.gain_xp(kills + finds);
                match depth {
                    // The first floor always brings the first level-up.
                    1 => assert!((2..=3).contains(&c.level), "seed {seed}: {}", c.level),
                    // The first boss falls at about level 6, the second at
                    // about 10: levels come slower as they cost more.
                    5 => assert!((5..=7).contains(&c.level), "seed {seed}: {}", c.level),
                    10 => assert!((9..=11).contains(&c.level), "seed {seed}: {}", c.level),
                    _ => {}
                }
            }
            assert_eq!(c.points, (c.level - 1) * POINTS_PER_LEVEL);
        }
    }

    #[test]
    fn fighting_is_the_bulk_of_it_and_bosses_the_big_prizes() {
        for seed in 1..=12 {
            for depth in 1..=10 {
                let (kills, finds) = floor_xp(seed, depth);
                // Chests and secret rooms are a little on top, never the
                // main thing.
                assert!(finds > 0 && finds < kills, "seed {seed} depth {depth}");
                let total = kills + finds;
                match Run::at_depth(seed, depth).floor_in_layer() {
                    2 | 4 => {
                        let sub_boss = slew(EnemyKind::Brute, false).xp(depth);
                        // Even on a floor thick with elites.
                        assert!(sub_boss * 8 >= total, "seed {seed} depth {depth}");
                    }
                    5 => {
                        let boss = slew(EnemyKind::Lord, false).xp(depth);
                        // About two fifths by the second, and never under
                        // three tenths however the elites fall.
                        assert!(boss * 10 >= total * 3, "seed {seed} depth {depth}");
                    }
                    _ => {}
                }
            }
        }
    }

    fn run_ticks(world: &mut World, keys: &[KeyCode], ticks: u32) {
        let mut input = InputState::default();
        for &k in keys {
            input.key(k, true);
        }
        for _ in 0..ticks {
            world.tick(&input, DT);
            input.end_tick();
        }
    }

    fn centre(tile: (u32, u32)) -> Vec2 {
        Vec2::new(tile.0 as f32 + 0.5, tile.1 as f32 + 0.5)
    }

    /// A world with no enemies on its floor.
    fn calm(run: Run) -> World {
        let mut world = World::new(run);
        // One that learns no faster than anyone.
        world.character.race = crate::races::Race::Goblin;
        world.combat.enemies.clear();
        world
    }

    /// Experience gained so far this run, counting what levels have used up.
    fn total_xp(c: &Character) -> u64 {
        let mut spent = Character::new("Scale", c.class);
        let mut total = c.xp;
        while spent.level < c.level {
            total += spent.xp_for_next_level();
            spent.level += 1;
        }
        total
    }

    /// A tile to stand on beside the first secret door of `floor`, outside
    /// its secret room, and the way from there to the door.
    fn outside_secret_door(floor: &Floor) -> ((u32, u32), (u32, u32), Vec2) {
        let door = floor.secret_doors()[0];
        for (ox, oy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
            let (x, y) = (door.0 as i32 + ox, door.1 as i32 + oy);
            let secret = floor
                .room_at(x as u32, y as u32)
                .is_some_and(|room| room.secret);
            if floor.tile(x, y).is_walkable() && !secret {
                return (
                    door,
                    (x as u32, y as u32),
                    Vec2::new(-ox as f32, -oy as f32),
                );
            }
        }
        panic!("no way up to the secret door at {door:?}");
    }

    #[test]
    fn slaying_an_enemy_pays_what_it_is_worth() {
        let mut world = World::new(Run::new(2));
        // One that learns no faster than anyone.
        world.character.race = crate::races::Race::Goblin;
        world.combat.enemies.truncate(1);
        let (kind, elite) = (world.combat.enemies[0].kind, world.combat.enemies[0].elite);
        world.player.yaw = 0.0;
        world.combat.enemies[0].pos = world.player.pos + Vec2::new(0.0, -0.8);
        world.combat.enemies[0].health = 1.0;
        assert_eq!(total_xp(&world.character), 0);
        // Click attack until it falls.
        let mut input = InputState::default();
        for i in 0..30 {
            input.key(KeyCode::KeyF, i % 2 == 0);
            world.tick(&input, DT);
            input.end_tick();
        }
        assert_eq!(world.kills, 1);
        let worth = slew(kind, elite).xp(1);
        assert_eq!(total_xp(&world.character), worth);
        // Once, however long the body lies there.
        run_ticks(&mut world, &[], 120);
        assert_eq!(total_xp(&world.character), worth);
    }

    #[test]
    fn everything_on_a_floor_pays_when_it_is_slain_and_opened() {
        // A boss floor a layer down: the boss and the depth both count.
        let run = Run::at_depth(4, 10);
        let mut world = World::new(run);
        // One that learns no faster than anyone.
        world.character.race = crate::races::Race::Goblin;
        let (kills, _) = floor_xp(4, 10);
        let chests = world.combat.chests.len() as u64;
        assert!(world.combat.boss_alive() && chests > 0);
        world.loot_everything();
        assert_eq!(
            total_xp(&world.character),
            kills + chests * Deed::OpenedChest.xp(10)
        );
        assert!(world.character.level > 1);
        assert!(world.character.points > 0);
    }

    #[test]
    fn a_chest_pays_a_little_and_only_once() {
        let mut world = calm(Run::new(3));
        assert!(!world.combat.chests.is_empty());
        assert_eq!(world.open_chest(0), Used::OpenedChest(0));
        assert_eq!(total_xp(&world.character), CHEST_XP);
        assert_eq!(world.xp_feed.gained, CHEST_XP);
        assert_eq!(world.open_chest(0), Used::Nothing);
        assert_eq!(total_xp(&world.character), CHEST_XP);

        // Worth more further down.
        let mut deep = calm(Run::at_depth(3, 6));
        assert_eq!(deep.open_chest(0), Used::OpenedChest(0));
        assert_eq!(total_xp(&deep.character), 2 * CHEST_XP);
    }

    #[test]
    fn finding_a_secret_room_pays_by_hand_or_by_elixir() {
        let mut found = 0;
        for seed in 1..=6 {
            let mut world = calm(Run::new(seed));
            if world.floor.secret_doors().is_empty() {
                continue;
            }
            found += 1;
            let (door, stand, dir) = outside_secret_door(&world.floor);
            let yaw = dir.x.atan2(-dir.y);

            // By hand: the use key on the right wall.
            world.player = Player::new(centre(stand), yaw);
            run_ticks(&mut world, &[USE_KEY], 1);
            assert_eq!(
                world.floor.tile(door.0 as i32, door.1 as i32),
                dungeon::Tile::Door
            );
            assert_eq!(total_xp(&world.character), SECRET_ROOM_XP, "seed {seed}");
            // The door is found; trying it again finds nothing new.
            assert_eq!(world.use_key(), Used::Nothing);
            assert_eq!(total_xp(&world.character), SECRET_ROOM_XP);

            // By elixir: every door it shows pays the same.
            let mut world = calm(Run::new(seed));
            let hidden = world.floor.secret_doors().len();
            world.player = Player::new(centre(stand), yaw);
            world.effects.start_sight();
            run_ticks(&mut world, &[], 2);
            let shown = hidden - world.floor.secret_doors().len();
            assert!(shown >= 1);
            assert_eq!(
                total_xp(&world.character),
                shown as u64 * SECRET_ROOM_XP,
                "seed {seed}"
            );
            run_ticks(&mut world, &[], 60);
            assert_eq!(total_xp(&world.character), shown as u64 * SECRET_ROOM_XP);
        }
        assert!(found >= 3, "only {found} floors had a secret room to find");
    }

    #[test]
    fn a_new_level_is_told_and_brings_points() {
        let mut world = calm(Run::new(5));
        let (health, max) = (world.combat.fighter.health, world.combat.fighter.max_health);
        world.gain_xp(60);
        assert_eq!((world.character.level, world.character.points), (1, 0));
        assert_eq!(world.notice(), None);
        assert_eq!(world.xp_feed.gained, 60);
        assert_eq!(world.xp_feed.level_up_left, 0.0);

        world.gain_xp(40);
        assert_eq!(world.character.level, 2);
        assert_eq!(world.character.points, POINTS_PER_LEVEL);
        assert_eq!(world.xp_feed.gained, 100);
        assert_eq!(world.xp_feed.level_up_left, LEVEL_UP_TIME);
        // The HUD shows the level and the points from the feed and the
        // character: no notice line says it twice.
        assert_eq!(world.notice(), None);
        // Unspent points pile up.
        world.gain_xp(283);
        assert_eq!(world.character.points, 2 * POINTS_PER_LEVEL);
        assert_eq!(world.level_label(), "Level 3 Goblin Barbarian");
        // The level itself changes nothing in the fight: the points do.
        assert_eq!(world.combat.fighter.max_health, max);
        assert_eq!(world.combat.fighter.health, health);

        // The HUD's feed runs down as play goes on.
        run_ticks(&mut world, &[], (LEVEL_UP_TIME / DT) as u32 + 2);
        assert_eq!(world.xp_feed, XpFeed::default());
        assert_eq!(world.character.points, 2 * POINTS_PER_LEVEL);
    }

    #[test]
    fn spent_points_reach_the_fight() {
        let mut world = calm(Run::new(5));
        world.gain_xp(100);
        let max = world.combat.fighter.max_health;
        assert!(
            world
                .character
                .spend_point(crate::items::Attribute::Vitality)
        );
        world.apply_gear();
        assert_eq!(world.combat.fighter.max_health, max + 10.0);
    }

    #[test]
    fn a_level_reaches_the_weapon_of_whoever_grows_with_it() {
        for class in [
            crate::items::Class::Apprentice,
            crate::items::Class::Swashbuckler,
        ] {
            let mut world = World::with_class(Run::new(5), class);
            let before = world.combat.fighter.weapon;
            world.gain_xp(5_000);
            let after = world.combat.fighter.weapon;
            assert_eq!(after, crate::derived::weapon(&world.character), "{class:?}");
            assert_ne!(after, before, "{class:?}");
        }
    }

    #[test]
    fn levels_die_with_the_run() {
        let mut world = calm(Run::new(6));
        world.gain_xp(500);
        assert!(world.character.level > 1 && world.character.points > 0);
        world.phase = Phase::Dead { t: 0.0 };
        run_ticks(&mut world, &[], (crate::world::DEATH_PAUSE / DT) as u32 + 2);
        run_ticks(&mut world, &[KeyCode::Enter], 1);
        assert_eq!(world.phase, Phase::Playing);
        let c = &world.character;
        assert_eq!((c.level, c.xp, c.points), (1, 0, 0));
        assert_eq!(c.base, c.class.base_attributes());
        assert_eq!(world.xp_feed, XpFeed::default());
    }
}
