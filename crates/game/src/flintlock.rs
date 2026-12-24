//! The Swashbuckler's flintlock (spec 4.6, Parrrley): one fast, hard,
//! straight shot on the trait's key, whatever is in the other hand, and
//! then some seconds to reload it.
//!
//! It is no weapon of [`crate::weapons`]: nothing in the pack, nothing
//! held between shots, and no stamina or mana spent. The clock and the
//! press waiting on the hands are the trait's ([`TraitState`]), the bullet
//! is a shot like any other ([`ShotKind::Bullet`]), and an enemy the bullet
//! itself fells pays more coin ([`bounty`]). A shot says so with one
//! [`Event::Gunshot`], which carries where the muzzle was and which way it
//! pointed; [`crate::actors::SHOT_HEIGHT`] is how high.
//!
//! The reload and the coin are the class ideas document's; the rest is
//! chosen so that a shot is worth two or three blows of the weapon in hand,
//! and never fells an ordinary enemy that has not been touched (see the
//! tests in [`crate::shop`]).

use engine::{
    InputState, Scene,
    glam::{Mat4, Vec2, Vec3},
};

use crate::{
    actors::{Flash, FlashKind, ModelSet},
    anim::Hold,
    combat::{
        self, Combat, Event, Fighter, MUZZLE, PRESS_BUFFER, Shot, ShotKind, Side, Stance, Swing,
    },
    derived::{self, Derived},
    grid::TileGrid,
    items::{Character, Rarity, WeaponKind},
    models::{FLINTLOCK_MUZZLE, Model},
    moves::{Grip, sway},
    traits::{Gauge, Trait, TraitState},
    world::{TRAIT_KEY, World},
};

/// Seconds from a shot until the next can be fired.
pub const RELOAD: f32 = 5.5;
/// Coin from an enemy the bullet itself fells, as a share more.
pub const BOUNTY: f32 = 0.4;
/// What a shot deals: as much as this many seconds of light blows with the
/// weapon in hand.
pub const SECONDS: f32 = 1.0;
/// Tiles a second the bullet flies, and how far.
pub const SPEED: f32 = 40.0;
pub const RANGE: f32 = 18.0;
/// How hard it lands: a two-hander's blow, near enough.
const IMPACT: f32 = 20.0;
const KNOCKBACK: f32 = 0.5;

/// Seconds the flintlock is seen in the hand after a shot, kicking up and
/// then going back under the coat.
pub const SHOWN: f32 = 0.55;
/// Seconds the fire at its muzzle is seen in the hand.
const FLARE: f32 = 0.07;
/// The colour of that fire, far brighter than anything lit.
const FLARE_GLOW: Vec3 = Vec3::new(3.2, 2.1, 0.9);

/// Whether the character carries one.
pub fn carries(ch: &Character) -> bool {
    ch.run_trait == Some(Trait::Parrrley) && ch.class == Trait::Parrrley.class()
}

/// What a shot by `ch` deals on the floor at `depth`: [`SECONDS`] of what
/// they deal with the weapon in hand, or of a common sword of the floor's
/// own if that is more, so bare hands are no worse a shot.
pub fn damage(ch: &Character, depth: u32) -> f32 {
    let held = derived::weapon(ch);
    let sword = WeaponKind::Sword.def().handling;
    let common = crate::loot::weapon_mid(WeaponKind::Sword, Rarity::Common, depth)
        / (sword.windup + sword.recover);
    let common = common * Derived::of(&ch.attributes()).damage;
    SECONDS * common.max(held.damage / (held.windup + held.recover))
}

/// Whether a hand is free to fire it: not in the draw of a blow, a shot or
/// a cast, in a skill, behind a guard or in a dodge. The recovery from a
/// blow leaves the other hand free.
pub fn hand_free(fighter: &Fighter) -> bool {
    !fighter.is_dead()
        && fighter.acting.is_none()
        && fighter.stance == Stance::Open
        && !matches!(fighter.swing, Swing::WindingUp { .. })
}

/// The reload runs on by `dt` seconds. True as it comes to its end.
pub fn reload(state: &mut TraitState, dt: f32) -> bool {
    let loading = state.reload > 0.0;
    state.reload = (state.reload - dt).max(0.0);
    loading && state.reload <= 0.0
}

/// Fires it from `pos` along `forward`: the bullet is on its way and the
/// shot is told of. Returns where the muzzle was.
pub fn fire(
    combat: &mut Combat,
    grid: &impl TileGrid,
    pos: Vec2,
    forward: Vec2,
    damage: f32,
    events: &mut Vec<Event>,
) -> Vec2 {
    let dir = forward.try_normalize().unwrap_or(Vec2::NEG_Y);
    // Ahead of the body, unless a wall is that close.
    let ahead = pos + dir * MUZZLE;
    let start = if combat::line_of_sight(grid, pos, ahead) {
        ahead
    } else {
        pos
    };
    combat.shots.push(Shot {
        kind: ShotKind::Bullet,
        side: Side::Player,
        passed: false,
        pos: start,
        prev_pos: start,
        dir,
        speed: SPEED,
        damage,
        knockback: KNOCKBACK,
        impact: IMPACT,
        splash: 0.0,
        left: RANGE,
        pierce: 0,
        practised: false,
    });
    events.push(Event::Gunshot { pos: start, dir });
    start
}

/// What the coin of the kill reported at `index` of `events` is multiplied
/// by: more if the bullet dealt the last blow, else 1.
pub fn bounty(events: &[Event], index: usize) -> f64 {
    if crate::world::slain_by(events, index) == Some(ShotKind::Bullet) {
        1.0 + f64::from(BOUNTY)
    } else {
        1.0
    }
}

/// The reload on the trait's gauge: filling, with the whole seconds left,
/// and lit with the key beside it once it is loaded.
pub fn gauge(state: &TraitState) -> Gauge {
    let loaded = state.reload <= 0.0;
    Gauge {
        label: "SHOT",
        fill: (1.0 - state.reload / RELOAD).clamp(0.0, 1.0),
        value: state.reload.max(0.0).ceil() as u32,
        lit: loaded,
        ready: loaded,
    }
}

/// Seconds since the last shot, while the flintlock is still to be seen in
/// the hand.
pub fn shown(ch: &Character) -> Option<f32> {
    let since = RELOAD - ch.trait_state.reload;
    (carries(ch) && ch.trait_state.reload > 0.0 && since < SHOWN).then_some(since.max(0.0))
}

impl World {
    /// The flintlock's part in the tick, for one who carries it: the reload
    /// runs on and clicks home, and the trait's key fires it, on the spot
    /// or as soon as a hand is free.
    pub(crate) fn tick_flintlock(&mut self, input: &InputState, dt: f32) {
        let me = crate::sound::Listener::of(&self.player);
        let state = &mut self.character.trait_state;
        state.trigger = (state.trigger - dt).max(0.0);
        if reload(state, dt) {
            self.sfx
                .play(crate::sound::flintlock_ready_cue(), me, false);
        }
        let playing = self.phase == crate::world::Phase::Playing;
        if playing && input.was_pressed(TRAIT_KEY) {
            // A press a moment before it is loaded waits, too.
            if state.reload > PRESS_BUFFER {
                self.notify("Still reloading");
                self.sfx.play(crate::sound::flintlock_dry_cue(), me, false);
                return;
            }
            // The tick it is pressed on counts in full.
            state.trigger = PRESS_BUFFER + dt;
        }
        let ready = state.trigger > 0.0 && state.reload <= 0.0;
        if !(playing && ready && hand_free(&self.combat.fighter)) {
            return;
        }
        state.trigger = 0.0;
        state.reload = RELOAD;
        let damage = damage(&self.character, self.run.depth);
        let (pos, forward) = (self.player.pos, self.player.forward());
        let muzzle = fire(
            &mut self.combat,
            &self.floor,
            pos,
            forward,
            damage,
            &mut self.events,
        );
        self.flashes.push(Flash::new(FlashKind::Muzzle, muzzle));
    }
}

/// How it is held out as it fires, in view space: in the left hand, across
/// from the weapon, level and pointing a hair in towards the middle, where
/// the bullet goes. Beside a bow or a crossbow, which the left hand holds,
/// it is all mirrored into the right.
const LEVELLED: Grip = Grip::new(-0.17, -0.2, -0.36, 0.0, 0.0, -0.1);
/// Where it is kicked to, and where it goes out of sight below the view.
const KICKED: Grip = Grip::new(-0.18, -0.16, -0.29, 0.5, 0.08, -0.1);
const STOWED: Grip = Grip::new(-0.26, -0.62, -0.3, -0.7, 0.2, -0.1);

/// The flintlock's transform in view space `age` seconds after its shot, at
/// `time`: levelled, kicked up at once, back down, and away. In the left
/// hand, or the `right`.
pub fn pose(age: f32, time: f32, moving: bool, right: bool) -> Mat4 {
    const KICK: f32 = 0.05;
    const SETTLED: f32 = 0.28;
    let ease = |x: f32| {
        let x = x.clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    let mut grip = if age < KICK {
        LEVELLED.lerp(KICKED, (age / KICK).clamp(0.0, 1.0))
    } else if age < SETTLED {
        KICKED.lerp(LEVELLED, ease((age - KICK) / (SETTLED - KICK)))
    } else {
        LEVELLED.lerp(STOWED, ease((age - SETTLED) / (SHOWN - SETTLED)))
    };
    // Against the weapon hand's sway, as a torch is.
    let sway = sway(time, moving);
    grip.pos += Vec3::new(-sway.x, sway.y, sway.z);
    if right {
        grip.pos.x = -grip.pos.x;
        grip.roll = -grip.roll;
        grip.yaw = -grip.yaw;
    }
    grip.matrix()
}

/// Whether it is the right hand that fires it: with a bow or a crossbow in
/// the left.
fn in_the_right(held: Option<WeaponKind>) -> bool {
    held.is_some_and(|k| matches!(k.def().hold, Hold::Bow | Hold::Crossbow))
}

/// Adds the flintlock in the player's free hand beside the weapon `held`,
/// `age` seconds after its shot, and for the first moment the fire at its
/// muzzle.
pub fn draw(
    scene: &mut Scene,
    models: &ModelSet,
    fighter: &Fighter,
    held: Option<WeaponKind>,
    age: f32,
    time: f32,
    moving: bool,
) {
    if fighter.is_dead() {
        return;
    }
    let pose = pose(age, time, moving, in_the_right(held));
    let tint = crate::actors::held_tint(fighter);
    scene.draw_held(models.id(Model::Flintlock), pose, tint);
    if age < FLARE {
        let left = 1.0 - age / FLARE;
        // A bolt's own shape, stood on the muzzle and drawn out along it.
        let flare = pose
            * Mat4::from_translation(FLINTLOCK_MUZZLE + Vec3::NEG_Z * 0.07)
            * Mat4::from_scale(Vec3::new(0.7, 0.7, 0.6) * (0.5 + 0.5 * left));
        scene.draw_held_glow(models.id(Model::Bolt), flare, FLARE_GLOW * left);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        classes::Class,
        combat::{Controls, Enemy, EnemyKind},
        grid::AsciiGrid,
        items::{ItemIds, Place, Slot},
        loot::Smith,
        rng::Rng,
        run::Run,
    };
    use engine::KeyCode;

    const DT: f32 = 1.0 / 60.0;

    /// A Swashbuckler with the flintlock, facing north, and one of the
    /// floor's enemies to stand more of in front of them.
    fn world() -> (World, Enemy) {
        let mut world = World::with_trait(Run::new(2), Class::Swashbuckler, Some(Trait::Parrrley));
        let template = world.combat.enemies[0].clone();
        world.combat.enemies.clear();
        world.player.yaw = 0.0;
        (world, template)
    }

    /// One tick with `key` pressed on it. What it told of is returned.
    fn press(world: &mut World, key: KeyCode) -> Vec<Event> {
        let mut input = InputState::default();
        input.key(key, true);
        world.tick(&input, DT);
        world.events.clone()
    }

    fn wait(world: &mut World, seconds: f32) -> Vec<Event> {
        let input = InputState::default();
        let mut events = Vec::new();
        for _ in 0..(seconds / DT).round() as u32 {
            world.tick(&input, DT);
            events.extend(world.events.iter().copied());
        }
        events
    }

    fn shots(events: &[Event]) -> usize {
        let gun = |e: &&Event| matches!(e, Event::Gunshot { .. });
        events.iter().filter(gun).count()
    }

    #[test]
    fn the_key_fires_it_and_then_it_is_five_and_a_half_seconds_loading() {
        let (mut world, _) = world();
        let stamina = world.combat.fighter.stamina;
        assert!(gauge(&world.character.trait_state).ready);
        let events = press(&mut world, TRAIT_KEY);
        assert_eq!(shots(&events), 1);
        assert_eq!(world.combat.fighter.stamina, stamina, "it costs none");
        assert_eq!(world.flashes.len(), 1);
        assert_eq!(world.flashes[0].kind, FlashKind::Muzzle);
        // The bullet, straight ahead, for what a shot deals.
        let [bullet] = world.combat.shots[..] else {
            panic!("one bullet: {:?}", world.combat.shots);
        };
        assert_eq!((bullet.kind, bullet.side), (ShotKind::Bullet, Side::Player));
        assert!(bullet.dir.distance(Vec2::NEG_Y) < 1e-5);
        assert_eq!(bullet.damage, damage(&world.character, 1));
        // Loading, it will not fire, and says so.
        let state = gauge(&world.character.trait_state);
        assert_eq!((state.value, state.lit, state.ready), (6, false, false));
        wait(&mut world, 1.0);
        assert_eq!(shots(&press(&mut world, TRAIT_KEY)), 0);
        assert_eq!(world.notice(), Some("Still reloading"));
        assert_eq!(shots(&wait(&mut world, RELOAD - 1.0)), 0);
        assert!(gauge(&world.character.trait_state).ready);
        assert_eq!(shots(&press(&mut world, TRAIT_KEY)), 1);
    }

    #[test]
    fn a_press_waits_a_moment_for_a_hand_and_for_the_last_of_the_reload() {
        // In the draw of a blow both hands are at it; the shot goes as it
        // lands, and the recovery does not hold it up.
        let (mut world, _) = world();
        press(&mut world, KeyCode::KeyF);
        let mut input = InputState::default();
        input.key(KeyCode::KeyF, false);
        world.tick(&input, DT);
        assert!(!hand_free(&world.combat.fighter), "not in the draw");
        let (windup, _) = world.combat.fighter.swing_times();
        assert!(windup < PRESS_BUFFER);
        assert_eq!(shots(&press(&mut world, TRAIT_KEY)), 0);
        assert_eq!(shots(&wait(&mut world, PRESS_BUFFER)), 1);
        // Pressed a hair early, it fires the moment it is loaded.
        wait(&mut world, 1.0);
        world.character.trait_state.reload = 0.2;
        assert_eq!(shots(&press(&mut world, TRAIT_KEY)), 0);
        assert_eq!(shots(&wait(&mut world, 0.3)), 1);
    }

    #[test]
    fn it_fires_beside_anything_in_hand_and_for_no_one_else() {
        for weapon in [None, Some(WeaponKind::Bow), Some(WeaponKind::Greataxe)] {
            let (mut world, _) = world();
            let hand = Place::Equipped(Slot::MainHand);
            world.character.inventory.take(hand).expect("a sword");
            if let Some(kind) = weapon {
                let (mut rng, mut ids) = (Rng::new(1), ItemIds::new());
                let mut smith = Smith::new(&mut rng, &mut ids, Class::Swashbuckler, 1);
                let made = smith.weapon(kind, Rarity::Common);
                assert!(world.character.inventory.restore(hand, made));
            }
            world.apply_gear();
            assert_eq!(shots(&press(&mut world, TRAIT_KEY)), 1, "{weapon:?}");
            assert!(world.combat.shots[0].damage > 0.0);
        }
        for t in [None, Some(Trait::Captain)] {
            let mut world = World::with_trait(Run::new(2), Class::Swashbuckler, t);
            assert_eq!(shots(&press(&mut world, TRAIT_KEY)), 0, "{t:?}");
        }
        // Nor for one of another class whose save says so.
        let mut world = World::with_class(Run::new(2), Class::Mage);
        world.character.run_trait = Some(Trait::Parrrley);
        assert_eq!(shots(&press(&mut world, TRAIT_KEY)), 0);
    }

    #[test]
    fn walls_stop_the_bullet_even_against_the_muzzle() {
        let grid = AsciiGrid::new(&["#####", "#...#", "#...#", "#####"]);
        // One across the room, one with their back to nothing at all.
        for y in [2.5, 1.2] {
            let mut combat = Combat::new();
            let mut events = Vec::new();
            let from = Vec2::new(2.5, y);
            let muzzle = fire(&mut combat, &grid, from, Vec2::NEG_Y, 9.0, &mut events);
            assert!(muzzle.y > 1.0, "never through the wall: {muzzle}");
            assert_eq!(events.len(), 1);
            events.clear();
            for _ in 0..30 {
                let (mut pos, still) = (from, Controls::default());
                combat.tick(&grid, &mut pos, Vec2::NEG_Y, still, DT, &mut events);
            }
            assert!(combat.shots.is_empty());
            let spent = events.iter().find_map(|e| match e {
                Event::ShotSpent {
                    kind: ShotKind::Bullet,
                    pos,
                } => Some(*pos),
                _ => None,
            });
            assert!(spent.is_some_and(|p| p.y >= 1.0 && p.y < 1.4), "{spent:?}");
        }
    }

    #[test]
    fn the_bullet_passes_an_ally_by_and_strikes_the_enemy_behind() {
        let grid = AsciiGrid::new(&["#####", "#...#", "#...#", "#...#", "#...#", "#####"]);
        let (mut me, mut combat) = (Vec2::new(2.5, 4.5), Combat::new());
        let mut events = Vec::new();
        let mut run = |combat: &mut Combat, ticks: u32, events: &mut Vec<Event>| {
            for _ in 0..ticks {
                let still = Controls::default();
                combat.tick(&grid, &mut me, Vec2::NEG_Y, still, DT, events);
            }
        };
        combat.fighter.captain = Some(1);
        run(&mut combat, 120, &mut events);
        let [deckhand] = &mut combat.crew.allies[..] else {
            panic!("a deckhand is there");
        };
        // Right in the way, and an enemy a blow from death beyond.
        deckhand.body.pos = Vec2::new(2.5, 3.0);
        deckhand.body.prev_pos = deckhand.body.pos;
        let whole = deckhand.body.health;
        let mut foe = Enemy::new(EnemyKind::Skeleton, false, 1, Vec2::new(2.5, 1.6));
        foe.health = 1.0;
        combat.enemies.push(foe);
        events.clear();
        let from = Vec2::new(2.5, 4.5);
        fire(&mut combat, &grid, from, Vec2::NEG_Y, 9.0, &mut events);
        run(&mut combat, 8, &mut events);
        assert_eq!(combat.crew.allies[0].body.health, whole);
        let died = events
            .iter()
            .position(|e| matches!(e, Event::EnemyDied { .. }))
            .expect("the enemy behind falls");
        // By the player's own shot, and paid for as one.
        assert!(bounty(&events, died) > 1.0);
    }

    #[test]
    fn a_kill_by_the_bullet_itself_pays_two_fifths_more_coin() {
        // The same enemies slain by each, told of as the fight tells it.
        let paid = |by: Event| {
            let (mut world, enemy) = world();
            for loot_seed in 0..400 {
                let pos = Vec2::ZERO;
                world.events = vec![
                    Event::Struck {
                        kind: enemy.kind,
                        pos,
                    },
                    Event::EnemyDied {
                        kind: enemy.kind,
                        elite: false,
                        loot_seed,
                        pos,
                    },
                    by,
                ];
                world.award_kills();
            }
            world.character.currency as f64
        };
        let shot = |kind| Event::ShotHit {
            kind,
            pos: Vec2::ZERO,
        };
        let blade = paid(Event::SwingHit {
            damage: 5.0,
            stroke: crate::combat::Stroke::Light { step: 1 },
        });
        assert_eq!(paid(shot(ShotKind::Arrow)), blade);
        let ratio = paid(shot(ShotKind::Bullet)) / blade;
        assert!((ratio - 1.4).abs() < 0.04, "{ratio}");
    }

    #[test]
    fn it_fells_an_enemy_down_the_hall_and_is_paid_for_it() {
        let (mut world, enemy) = world();
        let mut enemy = enemy;
        enemy.pos = world.player.pos + Vec2::new(0.0, -1.2);
        enemy.prev_pos = enemy.pos;
        enemy.health = 1.0;
        world.combat.enemies.push(enemy);
        let mut events = press(&mut world, TRAIT_KEY);
        for _ in 0..10 {
            world.tick(&InputState::default(), DT);
            events.extend(world.events.iter().copied());
        }
        let died = events
            .iter()
            .position(|e| matches!(e, Event::EnemyDied { .. }))
            .expect("the bullet kills it");
        assert_eq!(bounty(&events, died), 1.0 + f64::from(BOUNTY));
        assert_eq!(world.kills, 1);
        // The weapon in hand never moved.
        assert_eq!(world.combat.fighter.swing, Swing::Ready);
    }

    #[test]
    fn it_is_seen_in_the_hand_for_a_moment_and_put_away() {
        let (mut world, _) = world();
        assert_eq!(shown(&world.character), None);
        press(&mut world, TRAIT_KEY);
        assert!(shown(&world.character).is_some_and(|age| age < 0.05));
        wait(&mut world, SHOWN + 0.05);
        assert_eq!(shown(&world.character), None);

        // Its muzzle points ahead, on the left and in view, then kicks up
        // and is gone below the view by the end; in the other hand, all of
        // it mirrored.
        let muzzle = |age, right| pose(age, 0.0, false, right).transform_point3(FLINTLOCK_MUZZLE);
        let fired = muzzle(0.0, false);
        assert!(fired.x < 0.0 && fired.z < -0.4, "{fired}");
        assert!(fired.x.abs() < -fired.z * 0.8 && fired.y.abs() < -fired.z * 0.5);
        assert!(muzzle(0.05, false).y > fired.y + 0.05);
        let gone = muzzle(SHOWN, false);
        assert!(gone.y < gone.z * 0.8, "out of sight below: {gone}");
        let other = muzzle(0.0, true);
        assert!((other - fired * Vec3::new(-1.0, 1.0, 1.0)).length() < 0.02);
    }
}
