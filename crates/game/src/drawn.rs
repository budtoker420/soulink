//! Plays the game as the window plays it, with every frame drawn.
//!
//! A world in a test has no models, and [`World::draw_scene`] then does
//! nothing at all: how everything that moves is posed, placed, tinted and lit
//! is run by the real game and by nothing else. Here the world is given models
//! that draw nothing ([`World::draw_without_gpu`]) and is played through the
//! same calls the window's loop makes, by mouse and keys, for every class with
//! every trait and weapon: each kind of blow, each key, the belt, a death, the
//! screens before a run, the town, everyone in it and every screen there is.

use std::{
    collections::BTreeSet,
    sync::{
        Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};

use engine::{
    Game, Gpu, InputState, KeyCode, MouseButton, Renderer, Scene, Ui, glam::Vec2, offscreen,
};

use crate::{
    actors::FlashKind,
    allies::{Bond, Slain},
    altars::Altar,
    classes::Wearer,
    combat::{
        DEATH_TIME, Enemy, EnemyKind, Event, Feat, Mind, Outcome, RISE_TIME, ShotKind, Stance,
        Stroke, Swing,
    },
    forms::Form,
    grid::TileGrid,
    items::{Attributes, Class, Consumable, Item, ItemId, ItemKind, Place, Rarity, Slot},
    loot,
    menu::Menu,
    particles::Effect,
    poison::Lasting,
    rng::Rng,
    run::Run,
    skills::Skill,
    tabs::Tab,
    town::{NPC_REACH, PORTAL_OPEN_TIME},
    traits::{self, Trait},
    weapons::WeaponKind,
    world::{Phase, SKILL_KEYS, TRAIT_KEY, USE_KEY, World},
};

const DT: f32 = 1.0 / 60.0;
/// Ticks from one frame drawn to the next, and from one drawing of what is
/// laid over it to the next.
const FRAME_EVERY: u32 = 4;
const UI_EVERY: u32 = 20;
/// Windows of every sort a player could drag one to.
const WINDOWS: [(u32, u32); 6] = [
    (1280, 720),
    (640, 400),
    (2560, 1440),
    (300, 900),
    (3440, 1440),
    (1, 1),
];
/// One of each thing a belt can hold, a cell each, over two belts.
const BELTS: [[Consumable; 6]; 2] = [
    [
        Consumable::HealthPotion(40),
        Consumable::ManaPotion(40),
        Consumable::SmokeBomb,
        Consumable::VenomVial,
        Consumable::SightElixir,
        Consumable::Waystone,
    ],
    [
        Consumable::FightersTonic,
        Consumable::FrostFlask,
        Consumable::BarbedOil,
        Consumable::BlackCandle,
        Consumable::FloorChart,
        Consumable::HealthPotion(40),
    ],
];
const BELT_KEYS: [KeyCode; 6] = [
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
];
/// Every key that does something in play or on a screen, but for the one
/// that uses things and those that put up a screen the fight stops for.
const KEYS: [KeyCode; 17] = [
    KeyCode::KeyW,
    KeyCode::KeyA,
    KeyCode::KeyS,
    KeyCode::KeyD,
    KeyCode::ShiftLeft,
    KeyCode::Space,
    KeyCode::KeyR,
    KeyCode::KeyL,
    KeyCode::KeyZ,
    KeyCode::KeyX,
    KeyCode::ArrowUp,
    KeyCode::ArrowDown,
    KeyCode::ArrowLeft,
    KeyCode::ArrowRight,
    KeyCode::Digit2,
    KeyCode::Digit4,
    KeyCode::KeyM,
];

/// What is drawn on, for the test that has a GPU.
struct Screen {
    gpu: Gpu,
    renderer: Renderer,
}

/// Someone at the game.
struct Sitting {
    world: World,
    input: InputState,
    rng: Rng,
    /// Who they play, for a failure to say.
    what: String,
    ticks: u32,
    /// Whether they can be killed.
    mortal: bool,
    /// Whether the player goes for a floor's boss before anything else.
    boss_first: bool,
    window: (u32, u32),
    scene: Scene,
    ui: Ui,
    screen: Option<Screen>,
    /// What there has been to see in the frames drawn (see [`on_show`]).
    seen: BTreeSet<&'static str>,
}

/// Everything a run of the whole lot is to have drawn at least once.
const TO_SEE: [&str; 60] = [
    "a light blow",
    "a finisher",
    "a heavy",
    "a charge held",
    "a guard",
    "a block",
    "a parry",
    "a guard broken",
    "a dodge",
    "the player hurt",
    "the player dead",
    "Whirl",
    "War Cry",
    "Volley",
    "Piercing Shot",
    "Nova",
    "Blink",
    "Palm Strike",
    "Iron Body",
    "Master Stroke",
    "Second Nature",
    "Death Mark",
    "Unbind",
    "Lunge",
    "En Garde",
    "Shadowstep",
    "Coup de Grace",
    "an arrow",
    "a bolt",
    "a bullet",
    "the flintlock",
    "a muzzle's flash",
    "a nova's flash",
    "a slam's flash",
    "a burst's flash",
    "one of the raised bursting",
    "a mark settling",
    "a marked enemy",
    "an enemy slammed",
    "held force",
    "held force let go",
    "an answer",
    "a moment unseen",
    "a shadow stepped through",
    "a gout of poison",
    "poison drawn by a stab",
    "one of the raised",
    "one of the raised failing",
    "a deckhand",
    "an ally falling",
    "a poisoned enemy",
    "an elite",
    "an enemy charging",
    "an enemy at a feat",
    "an enemy gone in a blink",
    "an enemy out of a blink",
    "an enemy staggered",
    "an enemy swelling",
    "an enemy dying",
    "an open portal",
];

/// Which of [`TO_SEE`] are in the frame `world` is drawn as now.
fn on_show(world: &World, seen: &mut BTreeSet<&'static str>) {
    let mut see = |what: &'static str, there: bool| {
        if there {
            seen.insert(what);
        }
    };
    let f = &world.combat.fighter;
    let swinging = f.swing != Swing::Ready && f.acting.is_none();
    see(
        "a light blow",
        swinging && matches!(f.stroke, Stroke::Light { .. }),
    );
    see("a finisher", swinging && f.stroke == Stroke::Finisher);
    see(
        "a heavy",
        swinging && matches!(f.stroke, Stroke::Heavy { .. }),
    );
    see("a charge held", f.charge().is_some());
    see("a guard", f.guard_ease > 0.0);
    let met = f.recoil.map(|(outcome, _)| outcome);
    see("a block", met == Some(Outcome::Blocked));
    see("a parry", met == Some(Outcome::Parried));
    see("a guard broken", matches!(f.stance, Stance::Broken { .. }));
    see("a dodge", matches!(f.stance, Stance::Dodging { .. }));
    see("the player hurt", f.hurt > 0.0);
    see("the player dead", f.is_dead());
    for skill in Skill::ALL {
        see(skill.def().name, f.acting == Some(skill));
    }
    for shot in &world.combat.shots {
        see(
            match shot.kind {
                ShotKind::Arrow => "an arrow",
                ShotKind::Bolt => "a bolt",
                ShotKind::Bullet => "a bullet",
                ShotKind::Dart => "a dart",
            },
            true,
        );
    }
    see(
        "the flintlock",
        crate::flintlock::shown(&world.character).is_some(),
    );
    for flash in &world.flashes {
        see("a muzzle's flash", flash.kind == FlashKind::Muzzle);
        see("a nova's flash", flash.kind == FlashKind::Nova);
        see("a slam's flash", matches!(flash.kind, FlashKind::Slam(_)));
        see("a burst's flash", matches!(flash.kind, FlashKind::Burst(_)));
        see(
            "one of the raised bursting",
            flash.kind == FlashKind::Unbound,
        );
        see("a mark settling", flash.kind == FlashKind::Mark);
        see("an enemy slammed", flash.kind == FlashKind::Slammed);
        see("poison drawn by a stab", flash.kind == FlashKind::Venom);
        see(
            "an enemy gone in a blink",
            flash.kind == FlashKind::Vanished,
        );
        see("an enemy out of a blink", flash.kind == FlashKind::Appeared);
    }
    see("held force", f.pent > 0.0);
    see("an answer", f.has_answered());
    see("a moment unseen", f.unseen > 0.0);
    for (what, effect) in [
        ("held force let go", Effect::Force),
        ("a gout of poison", Effect::Gout),
    ] {
        see(what, world.particles.count(effect) > 0);
    }
    // An enemy that blinks leaves the same dark behind it.
    let shade = world.particles.count(Effect::Shade) > 0;
    see("a shadow stepped through", shade && f.unseen > 0.0);
    for ally in &world.combat.crew.allies {
        match ally.bond {
            Bond::Raised { left } => {
                see("one of the raised", true);
                see("one of the raised failing", left < 2.0);
            }
            Bond::Deckhand { .. } => see("a deckhand", true),
        }
        see("an ally falling", !ally.body.is_alive());
    }
    for e in &world.combat.enemies {
        see("a poisoned enemy", e.ails.get(Lasting::Poison).is_some());
        see("a marked enemy", e.is_alive() && e.is_marked());
        see("an elite", e.elite);
        match e.mind {
            Mind::Charging { .. } => see("an enemy charging", true),
            Mind::Performing { feat, .. } => see(
                "an enemy at a feat",
                matches!(feat, Feat::Slam | Feat::Spell | Feat::Summons),
            ),
            Mind::Staggered { .. } => see("an enemy staggered", true),
            Mind::Swelling { .. } => see("an enemy swelling", true),
            Mind::Dying { .. } => see("an enemy dying", true),
            _ => {}
        }
    }
    let open = world.portal.is_some_and(|p| p.open() >= 1.0);
    see("an open portal", open);
}

impl Sitting {
    fn new(mut world: World, what: String, seed: u64) -> Self {
        world.draw_without_gpu();
        Self {
            world,
            input: InputState::default(),
            rng: Rng::for_floor(seed, 1, 77),
            what,
            ticks: 0,
            mortal: false,
            boss_first: false,
            window: WINDOWS[0],
            scene: Scene::new(),
            ui: Ui::default(),
            screen: None,
            seen: BTreeSet::new(),
        }
    }

    /// One tick, and a frame if one is due.
    fn tick(&mut self) {
        if !self.mortal {
            // More than any one blow down there takes.
            self.world.combat.fighter.health = 10_000.0;
        }
        Game::update(&mut self.world, &self.input, DT);
        self.input.end_tick();
        self.ticks += 1;
        // Dead without a word, the rest of what they do would show nothing.
        let dead = matches!(self.world.phase, Phase::Dead { .. });
        assert!(self.mortal || !dead, "{} died of one blow", self.what);
        if self.ticks.is_multiple_of(FRAME_EVERY) {
            self.frame(self.ticks.is_multiple_of(UI_EVERY));
        }
    }

    fn ticks(&mut self, n: u32) {
        for _ in 0..n {
            self.tick();
        }
    }

    /// Draws a frame some way between two ticks, as the window's loop does,
    /// and holds what was drawn to being fit to be seen.
    fn frame(&mut self, ui: bool) {
        let alpha = self.rng.unit();
        if let Some(s) = &mut self.screen {
            Game::sync(&mut self.world, &s.gpu, &mut s.renderer);
        }
        let frame = Game::frame(&self.world, alpha);
        let what = format!("{} tick {}", self.what, self.ticks);
        let l = &frame.lighting;
        for v in [l.light_pos, l.light_color, l.ambient, l.fog_color] {
            assert!(v.is_finite(), "{what}: {l:?}");
        }
        assert!(l.fog_start < l.fog_end, "{what}: {l:?}");
        assert!(frame.camera.view_proj(1.6).is_finite(), "{what}: {frame:?}");

        self.scene.clear();
        Game::scene(&self.world, &mut self.scene, alpha);
        assert_eq!(self.scene.refused(), 0, "{what}: not a number");
        on_show(&self.world, &mut self.seen);
        assert!(self.scene.len() < 20_000, "{what}: {}", self.scene.len());
        self.ui.reset(self.window.0, self.window.1);
        if ui {
            Game::ui(&self.world, &mut self.ui, alpha);
        }
        if let Some(s) = &mut self.screen {
            s.renderer.set_screen_lines(self.world.screen_lines());
            let (w, h) = self.window;
            offscreen::render_to_image_scene(
                &s.gpu,
                &mut s.renderer,
                w,
                h,
                &frame,
                &self.scene,
                &self.ui,
            )
            .expect("the frame renders");
        }
    }

    /// `key` pressed for a tick and let go.
    fn tap(&mut self, key: KeyCode) {
        self.input.key(key, true);
        self.tick();
        self.input.key(key, false);
    }

    /// `button` down or up, from the next tick on.
    fn button(&mut self, button: MouseButton, down: bool) {
        self.input.mouse_button(button, down);
    }

    /// Everything let go.
    fn hands_off(&mut self) {
        self.input.clear();
        self.input.set_cursor_pos(None);
    }

    /// Puts one of each thing on `belt` in the belt's cells.
    fn fill_belt(&mut self, belt: [Consumable; 6]) {
        for (cell, what) in belt.into_iter().enumerate() {
            let at = Place::Belt(cell);
            self.world.character.inventory.clear(at);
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
            assert!(self.world.character.inventory.restore(at, item));
        }
    }

    /// Gives the player their breath back, and stands them up to the nearest
    /// enemy.
    fn square_up(&mut self) {
        let world = &mut self.world;
        world.combat.fighter.mana = world.combat.fighter.max_mana;
        world.combat.fighter.stamina = world.combat.fighter.max_stamina;
        let me = world.player.pos;
        let near = world
            .combat
            .enemies
            .iter()
            .filter(|e| e.is_alive())
            .min_by(|a, b| {
                let rank = |e: &Enemy| self.boss_first && !e.kind.is_boss_tier();
                let d = |e: &Enemy| e.pos.distance_squared(me);
                rank(a).cmp(&rank(b)).then(d(a).total_cmp(&d(b)))
            });
        let Some(foe) = near else { return };
        let (at, stand) = (foe.pos, foe.stats.radius + 0.6);
        if me.distance(at) > stand + 0.4 {
            let round = (0..16).map(|i| at + Vec2::from_angle(i as f32 * 0.4) * stand);
            let floor = &world.floor;
            let open = |p: &Vec2| !floor.blocks(p.x.floor() as i32, p.y.floor() as i32);
            if let Some(p) = round.into_iter().find(open) {
                world.player.pos = p;
            }
        }
        let to = at - world.player.pos;
        world.player.yaw = to.x.atan2(-to.y);
    }

    /// `n` ticks of a fight with whatever is held held, the player turned to
    /// an enemy all the while.
    fn fight(&mut self, n: u32) {
        for i in 0..n {
            if i % 30 == 0 {
                self.square_up();
            }
            self.tick();
        }
    }

    /// The time of any of the raised run out, for them to be drawn failing.
    fn lose_the_raised(&mut self) {
        for ally in &mut self.world.combat.crew.allies {
            if let Bond::Raised { left } = &mut ally.bond {
                *left = left.min(1.0);
            }
        }
        self.fight(100);
    }

    /// What the skill in `slot` needs to be seen at all, brought about: one
    /// of the raised up for an Unbind to burst.
    fn set_the_stage(&mut self, slot: usize) {
        let world = &mut self.world;
        let raised = |bond: &Bond| matches!(bond, Bond::Raised { .. });
        let none = !world.combat.crew.allies.iter().any(|a| raised(&a.bond));
        if world.combat.fighter.skills[slot] == Some(Skill::Unbind) && none {
            let body = Enemy::new(EnemyKind::Skeleton, false, 1, world.player.pos);
            world.combat.fighter.slain.push(Slain {
                certain: true,
                ..Slain::of(&body).expect("a skeleton may get up")
            });
            self.fight(((DEATH_TIME + RISE_TIME) / DT) as u32 + 5);
        }
    }

    /// Each thing hands can do in a fight, one after another, and then all of
    /// them at once.
    fn fight_every_way(&mut self) {
        // Clicked fast enough for the chain and its finisher.
        for _ in 0..12 {
            self.button(MouseButton::Left, true);
            self.fight(3);
            self.button(MouseButton::Left, false);
            self.fight(9);
        }
        // Held, for a heavy.
        self.button(MouseButton::Left, true);
        self.fight(70);
        self.button(MouseButton::Left, false);
        self.fight(35);
        self.button(MouseButton::Right, true);
        self.fight(60);
        self.button(MouseButton::Right, false);
        self.input.key(KeyCode::KeyA, true);
        self.tap(KeyCode::Space);
        self.fight(30);
        self.input.key(KeyCode::KeyA, false);
        // Whatever has been raised is run down first, to be seen failing:
        // an Unbind would burst it with its time still in hand.
        self.lose_the_raised();
        for (slot, key) in SKILL_KEYS.into_iter().enumerate() {
            self.set_the_stage(slot);
            self.square_up();
            self.tap(key);
            self.fight(50);
        }
        // The trait's key, on its own and in the middle of a blow.
        self.tap(TRAIT_KEY);
        self.fight(40);
        self.button(MouseButton::Left, true);
        self.tap(TRAIT_KEY);
        self.fight(20);
        self.button(MouseButton::Left, false);
        for belt in BELTS {
            self.fill_belt(belt);
            // Out of breath, or a tonic is refused.
            self.world.combat.fighter.stamina = 0.0;
            for key in BELT_KEYS {
                self.tap(key);
                self.fight(8);
            }
        }
        for i in 0..360 {
            if i % 45 == 0 {
                self.square_up();
            }
            self.flail(0.5);
            Game::look(&mut self.world, Vec2::new(self.rng.range(-40.0, 40.0), 9.0));
            self.tick();
        }
        self.hands_off();
    }

    /// Some key or button goes down, by `chance`, or up.
    fn flail(&mut self, chance: f32) {
        let down = self.rng.chance(chance);
        match self.rng.below(4) {
            0 => self.button(MouseButton::Left, down),
            1 => self.button(MouseButton::Right, down),
            _ => {
                let key = *self.rng.pick(&KEYS);
                self.input.key(key, down);
            }
        }
    }

    /// The player struck down by what is round them, and then what comes
    /// after a death: the race screen.
    fn die(&mut self) {
        self.struck_down();
        self.tap(KeyCode::Enter);
        assert_eq!(self.world.session.menu, Some(Menu::Races));
        self.mortal = false;
    }

    /// The player struck down, death not the end of them, and then what
    /// comes after: the town, and its portal back to the floor they fell
    /// on.
    fn fall(&mut self) {
        self.world.character.permadeath = false;
        self.struck_down();
        self.tap(KeyCode::Enter);
        assert_eq!(self.world.session.menu, None, "{}", self.what);
        assert!(self.world.town.is_some(), "{}", self.what);
        assert!(!self.world.combat.fighter.is_dead(), "{}", self.what);
        self.mortal = false;
        self.ticks(40);
        self.take_portal();
        self.ticks(60);
    }

    /// The player struck down by what is round them, and the death screen
    /// up with its pause run out.
    fn struck_down(&mut self) {
        self.mortal = true;
        let mut struck = false;
        for i in 0..240 {
            if i % 30 == 0 {
                self.square_up();
            }
            self.world.combat.fighter.health = 0.01;
            self.tick();
            struck |= self.world.events.contains(&Event::PlayerDied);
            if matches!(self.world.phase, Phase::Dead { .. }) {
                break;
            }
        }
        if !struck {
            // Nobody left to do it.
            self.world.combat.fighter.health = 0.0;
            self.world.die();
        }
        self.ticks(70);
        assert!(self.world.combat.fighter.is_dead(), "{}", self.what);
    }

    /// `n` goes at whatever screen `keep` holds up: the mouse anywhere,
    /// clicking, and keys and letters, with a frame drawn after each.
    fn paw(&mut self, n: u32, mut keep: impl FnMut(&mut World)) {
        for i in 0..n {
            if i % 8 == 0 {
                self.window = WINDOWS[(self.ticks as usize / 8 + i as usize / 8) % WINDOWS.len()];
            }
            keep(&mut self.world);
            let (w, h) = (self.window.0 as f32, self.window.1 as f32);
            let at = Vec2::new(self.rng.range(0.0, w), self.rng.range(0.0, h));
            self.input.set_cursor_pos(Some(at));
            self.flail(0.6);
            self.input
                .type_text(["Ol", " ", "\u{8}~", "\r"][i as usize % 4]);
            self.tick();
            self.frame(true);
        }
        self.window = WINDOWS[0];
        self.hands_off();
    }

    /// At the pack, the character screen, and the map.
    fn pack_and_map(&mut self) {
        self.tap(crate::inventory_ui::TOGGLE_KEY);
        assert!(self.world.inventory_open, "{}", self.what);
        self.paw(16, |w| w.inventory_open = true);
        // Straight from the one screen to the other, and over its pages.
        self.tap(crate::character_ui::TOGGLE_KEY);
        let up = self.world.character_open && !self.world.inventory_open;
        assert!(up, "{}", self.what);
        for page in Tab::ALL.into_iter().skip(1) {
            self.world.character_screen.turn_to(page);
            self.paw(8, |w| {
                w.character_open = true;
                w.inventory_open = false;
            });
        }
        self.world.character_open = false;
        self.world.inventory_open = false;
        // The side map, then the full one: neither up, whatever was pawed.
        self.world.map_up = crate::map_ui::MapUp::Off;
        for _ in 0..2 {
            self.tap(crate::map_ui::MAP_KEY);
            assert!(self.world.map_showing(), "{}", self.what);
            self.window = WINDOWS[1];
            self.frame(true);
            self.window = WINDOWS[0];
            self.frame(true);
        }
        self.world.map_up = crate::map_ui::MapUp::Off;
    }

    /// At an altar, bargain after bargain.
    fn bargain(&mut self) {
        self.world.combat.enemies.clear();
        self.world.combat.under.clear();
        self.world.combat.altars.push(Altar {
            pos: self.world.player.pos + self.world.player.forward(),
            yaw: 0.0,
            seed: self.rng.next_u64(),
            spent: false,
        });
        let last = self.world.combat.altars.len() - 1;
        self.world.phase = Phase::Playing;
        self.world.approach_altar(last);
        assert_eq!(self.world.bargain, Some(last), "{}", self.what);
        for _ in 0..3 {
            // Long enough that it may be struck, and then it is, if it can be.
            self.paw(20, |w| {
                w.combat.altars[last].spent = false;
                w.bargain = Some(last);
            });
            self.tap(USE_KEY);
        }
        self.world.bargain = None;
        self.world.combat.altars.pop();
    }

    /// At the pause screen, last of all: one of its rows leaves the run.
    fn pause(&mut self) {
        self.tap(KeyCode::Escape);
        assert!(self.world.pause.open, "{}", self.what);
        self.paw(16, World::open_pause);
    }

    /// Up to each of the townsfolk and at the screen they put up, if they do.
    fn deal_with_everyone(&mut self) {
        let folk = self.world.town.as_ref().expect("in town").npcs.clone();
        assert!(folk.len() >= 3);
        for npc in folk {
            let ahead = Vec2::new(npc.yaw.sin(), -npc.yaw.cos());
            self.world.player.pos = npc.pos + ahead * (NPC_REACH * 0.8);
            self.world.player.yaw = (-ahead.x).atan2(ahead.y);
            self.frame(true);
            self.tap(USE_KEY);
            let refused = traits::shunned(&self.world.character) && npc.role.refusal().is_some();
            let dealing = (!refused).then_some(npc.role);
            assert_eq!(self.world.dealing, dealing, "{}", self.what);
            self.ticks(4);
            if dealing.is_some() {
                self.paw(20, |w| w.dealing = dealing);
                self.world.dealing = None;
            }
        }
    }

    /// Through the portal there is, to wherever it leads.
    fn take_portal(&mut self) {
        self.ticks((PORTAL_OPEN_TIME / DT) as u32 + 2);
        let portal = self.world.portal.expect("a portal stands open");
        let ahead = Vec2::new(portal.yaw.sin(), -portal.yaw.cos());
        // Whoever crowds round it would shove the player back out of reach.
        let foes = &mut self.world.combat.enemies;
        foes.retain(|e| e.pos.distance(portal.pos) > 3.0);
        self.world.player.pos = portal.pos + ahead * 0.8;
        let was = self.world.town.is_some();
        // The use key takes up whatever lies in reach first.
        for _ in 0..60 {
            self.tap(USE_KEY);
            if matches!(self.world.phase, Phase::Leaving { .. }) {
                break;
            }
            self.ticks(1);
        }
        let leaving = matches!(self.world.phase, Phase::Leaving { .. });
        assert!(leaving, "{}: {:?}", self.what, self.world.prompt());
        self.ticks(50);
        assert_ne!(self.world.town.is_some(), was, "{}", self.what);
    }
}

/// A world with everything a character of `class` can learn learned.
fn practised(
    seed: u64,
    depth: u32,
    class: Class,
    run_trait: Option<Trait>,
    weapon: Option<WeaponKind>,
) -> World {
    let run = Run::at_depth(seed, depth);
    let mut world = World::with_specialty(run, class, run_trait, weapon);
    while world.character.level < 20 {
        world.gain_xp(1_000);
    }
    crate::training::learn_all(&mut world.character, seed as usize % 2);
    world.apply_gear();
    world
}

/// Every class with each trait it may have, or none, and each weapon it may
/// specialise in.
fn everyone() -> Vec<(Class, Option<Trait>, Option<WeaponKind>)> {
    let mut all = Vec::new();
    for class in Class::ALL {
        let own = Trait::ALL.into_iter().filter(|t| t.class() == class);
        for run_trait in std::iter::once(None).chain(own.map(Some)) {
            let kinds = traits::specialties(class, run_trait);
            if kinds.is_empty() {
                all.push((class, run_trait, None));
            }
            all.extend(kinds.iter().map(|&k| (class, run_trait, Some(k))));
        }
    }
    all
}

/// Runs `play` for each of `all` on as many threads as there are processors.
/// A failure in one names it, and fails the test.
fn each<T: Sync>(all: &[T], play: impl Fn(usize, &T) + Sync) {
    let next = AtomicUsize::new(0);
    let hands = std::thread::available_parallelism().map_or(4, |n| n.get());
    std::thread::scope(|threads| {
        for _ in 0..hands {
            threads.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(one) = all.get(i) else { break };
                    play(i, one);
                }
            });
        }
    });
}

#[test]
fn every_class_with_every_trait_is_drawn_through_a_fight_a_death_and_the_town() {
    for what in Consumable::KINDS {
        let held = |c: &Consumable| c.def().key == what.def().key;
        assert!(BELTS.iter().flatten().any(held), "{what:?} on no belt");
    }
    let everyone = everyone();
    assert!(everyone.len() > Class::ALL.len() + Trait::ALL.len());
    // Five goes for each, on another of the five depths each time.
    let all = everyone.repeat(5);
    let turn = |n: usize| (n % everyone.len() + n / everyone.len()) % 5;
    let seen = Mutex::new(BTreeSet::new());
    each(&all, |n, &(class, run_trait, weapon)| {
        let done = |at: Sitting| seen.lock().expect("none failed").extend(at.seen);
        let what = format!("{class:?} {run_trait:?} {weapon:?}");
        let seed = 300 + n as u64;

        // An ordinary floor, with the kit the class sets out with.
        let depth = [1, 3, 6, 8, 27][turn(n)];
        let world = practised(seed, depth, class, run_trait, weapon);
        let mut at = Sitting::new(world, format!("{what} floor {depth}"), seed);
        at.fill_belt(BELTS[0]);
        at.fight_every_way();
        at.lose_the_raised();
        at.pack_and_map();
        at.bargain();
        // To town by the waystone, and back to the fight.
        if at.world.portal.is_none() {
            at.world.combat.enemies.clear();
            at.fill_belt(BELTS[0]);
            at.square_up();
            at.tap(BELT_KEYS[5]);
        }
        if at.world.portal.is_some() {
            at.take_portal();
            at.take_portal();
        }
        done(at);

        // A boss's floor, in enchanted gear but with the same weapon.
        let depth = [5, 10, 15, 20, 25][turn(n)];
        let mut world = practised(seed, depth, class, run_trait, weapon);
        let who = Wearer::of(&world.character);
        for item in loot::enchanted_kit(who, depth, seed, &mut world.ids) {
            let inventory = &mut world.character.inventory;
            if !matches!(item.kind, ItemKind::Weapon { .. })
                && let Ok(at) = inventory.add(item)
            {
                let _ = inventory.equip(at);
            }
        }
        world.apply_gear();
        let mut at = Sitting::new(world, format!("{what} floor {depth}"), seed);
        at.fill_belt(BELTS[0]);
        at.boss_first = true;
        // First with a guard up, so that it lives to do all it can.
        at.button(MouseButton::Right, true);
        at.fight(600);
        at.hands_off();
        at.fight_every_way();
        at.lose_the_raised();
        // Whatever all of it left behind, lying about, and the boss's portal.
        at.world.loot_everything();
        at.ticks(20);
        done(at);

        // Fallen, and not for good: awake in town, and back through its
        // portal to the floor.
        let world = practised(seed + 2, 2, class, run_trait, weapon);
        let mut at = Sitting::new(world, format!("{what} fallen"), seed);
        at.fall();
        done(at);

        // Dead, and on the screens before a run; then in town as the same
        // again.
        let world = practised(seed + 1, 2, class, run_trait, weapon);
        let mut at = Sitting::new(world, format!("{what} after"), seed);
        at.die();
        at.paw(20, |w| w.session.menu = Some(Menu::Races));
        at.paw(20, |w| w.session.menu = Some(Menu::Classes));
        at.world.begin_with(class, run_trait, weapon);
        at.world.open_characters();
        at.paw(6, |w| w.session.menu = Some(Menu::Characters));
        at.world.session.past_runs =
            [crate::save::daily_samples(), crate::save::past_samples()].concat();
        at.paw(6, |w| w.session.menu = Some(Menu::Leaderboard));
        at.world.begin_with(class, run_trait, weapon);
        at.world.character.currency = 1_000_000;
        for item in loot::valuables_kit(class, 3, seed, &mut at.world.ids) {
            let _ = at.world.character.inventory.add(item);
        }
        at.ticks(30);
        at.deal_with_everyone();
        at.pack_and_map();
        at.take_portal();
        at.ticks(30);
        at.pause();
        done(at);
    });
    let seen = seen.into_inner().expect("none failed");
    let missed: Vec<_> = TO_SEE.iter().filter(|w| !seen.contains(*w)).collect();
    assert!(missed.is_empty(), "never drawn: {missed:?}");
}

#[test]
fn nothing_moves_in_the_picture_while_time_stands_still() {
    let drawn = |world: &World, alpha: f32| {
        let mut scene = Scene::new();
        Game::scene(world, &mut scene, alpha);
        let what = |i: &engine::Instance| (i.transform, i.tint);
        scene.instances().iter().map(what).collect::<Vec<_>>()
    };
    let hold = |world: &mut World, input: &InputState, by: &str| {
        Game::update(world, input, DT);
        let still = drawn(world, 0.0) == drawn(world, 1.0);
        assert!(still, "{by}: something is drawn between two ticks");
    };
    // A Captain on the walk with the deckhand after them.
    let mut world = practised(900, 3, Class::Swashbuckler, Some(Trait::Captain), None);
    world.draw_without_gpu();
    let mut input = InputState::default();
    let walking = |world: &mut World, input: &mut InputState| {
        input.clear();
        input.key(KeyCode::KeyW, true);
        for i in 0..600 {
            world.combat.fighter.health = 10_000.0;
            if i % 40 == 0 {
                world.player.yaw += 1.0;
            }
            Game::update(world, input, DT);
            input.end_tick();
            let mate = world.combat.crew.allies.first();
            if mate.is_some_and(|a| a.body.pos.distance(a.body.prev_pos) > 0.01) {
                input.clear();
                return;
            }
        }
        panic!("the deckhand never took a step");
    };

    walking(&mut world, &mut input);
    assert!(drawn(&world, 0.0) != drawn(&world, 1.0));
    world.pause.show();
    hold(&mut world, &input, "the pause screen");
    world.pause.hide();

    walking(&mut world, &mut input);
    world.inventory_open = true;
    hold(&mut world, &input, "the pack");
    world.inventory_open = false;

    walking(&mut world, &mut input);
    world.character_open = true;
    hold(&mut world, &input, "the character screen");
    world.character_open = false;

    walking(&mut world, &mut input);
    world.phase = Phase::Leaving { t: 0.0 };
    Game::update(&mut world, &input, DT);
    // Dust goes on settling there, but nobody walks.
    let crew = world.combat.crew.allies.iter().map(|a| &a.body);
    let mut bodies = world.combat.enemies.iter().chain(crew);
    assert!(bodies.all(|b| b.prev_pos == b.pos));
    assert_eq!(world.player.prev_pos, world.player.pos);
}

#[test]
fn every_weapon_there_is_is_drawn_in_the_hand_as_it_is_used() {
    each(Form::ALL, |n, &form| {
        let class = Class::ALL[n % Class::ALL.len()];
        let mut world = practised(500 + n as u64, 2, class, None, None);
        // Every rarity is made its own way, so each form takes its turn at one.
        let rarity = Rarity::ALL[n % Rarity::ALL.len()];
        let item = loot::held_weapon(form, rarity, class, 2, 9, &mut world.ids);
        let _ = world
            .character
            .inventory
            .take(Place::Equipped(Slot::OffHand));
        let _ = world
            .character
            .inventory
            .take(Place::Equipped(Slot::MainHand));
        let hand = Place::Equipped(Slot::MainHand);
        assert!(world.character.inventory.restore(hand, item), "{form:?}");
        world.apply_gear();
        assert_eq!(world.held_form(), Some(form));
        let mut at = Sitting::new(world, format!("{class:?} {form:?}"), n as u64);
        let mut struck = false;
        for _ in 0..8 {
            at.button(MouseButton::Left, true);
            at.fight(2);
            struck |= at.world.combat.fighter.swing != Swing::Ready;
            at.button(MouseButton::Left, false);
            at.fight(13);
        }
        assert!(struck, "{form:?} was never used");
        at.button(MouseButton::Left, true);
        at.fight(65);
        at.button(MouseButton::Left, false);
        at.button(MouseButton::Right, true);
        at.fight(40);
        at.hands_off();
        for key in SKILL_KEYS {
            at.tap(key);
            at.fight(40);
        }
    });
}

/// The same through the renderer itself, which is what the driver has to say
/// to it. `cargo test -p game drawn_by_the_gpu -- --ignored`.
#[test]
#[ignore = "needs a GPU"]
fn a_fight_and_the_town_are_drawn_by_the_gpu_for_every_class() {
    let gpu = match Gpu::new(Gpu::new_instance(), None) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("no GPU adapter, skipping: {e:#}");
            return;
        }
    };
    let renderer = Renderer::new(&gpu, offscreen::OFFSCREEN_FORMAT);
    let mut screen = Some(Screen { gpu, renderer });
    for (n, class) in Class::ALL.into_iter().enumerate() {
        let run_trait = Trait::ALL.into_iter().rfind(|t| t.class() == class);
        let depth = [5, 2, 10, 6][n % 4];
        let world = practised(700 + n as u64, depth, class, run_trait, None);
        let mut at = Sitting::new(world, format!("{class:?} {run_trait:?}"), n as u64);
        let mut own = screen.take().expect("handed back by the one before");
        Game::setup(&mut at.world, &own.gpu, &mut own.renderer).expect("it is all uploaded");
        at.screen = Some(own);
        at.fill_belt(BELTS[0]);
        at.fight_every_way();
        at.world.begin_with(class, run_trait, None);
        at.ticks(20);
        at.deal_with_everyone();
        at.take_portal();
        screen = at.screen.take();
    }
}
