//! The running game: a run, the floor it has reached, the player on it, and
//! how they are presented.

use dungeon::{Floor, Tile};
use engine::{
    Camera, Color, FrameParams, Gpu, InputState, KeyCode, Lighting, MouseButton, Renderer, Scene,
    Ui,
    glam::{Vec2, Vec3},
};

use crate::{
    actors::{self, ModelSet},
    combat::{self, Combat, Event, ShotKind},
    floor_mesh, hud, interact,
    inventory_ui::{self, InventoryScreen, ScreenInput},
    items::{self, Character, ItemIds},
    loot,
    player::{EYE_HEIGHT, MoveIntent, Player},
    rng::Rng,
    run::{FLOORS_PER_LAYER, Run},
    textures,
    torches::{self, Torch},
};

/// Radians of turn per unit of mouse motion.
const MOUSE_SENSITIVITY: f32 = 0.0025;
/// Seconds to fade to black on the stairs, and again to fade back in below.
pub const FADE_TIME: f32 = 0.35;
/// The key that uses whatever the player is standing on or facing.
pub const USE_KEY: KeyCode = KeyCode::KeyE;
/// Seconds the floor's name stays up after arriving on it.
pub const BANNER_TIME: f32 = 3.0;

/// Seconds after dying before a new run can be started.
pub const DEATH_PAUSE: f32 = 1.0;
/// The share of maximum health restored by taking the stairs. A stand-in
/// until potions exist.
pub const STAIRS_HEAL: f32 = 0.3;
/// Keys that attack, besides the left mouse button.
const ATTACK_KEYS: [KeyCode; 2] = [KeyCode::Space, KeyCode::KeyF];
/// Keys that start a new run from the death screen.
const RESTART_KEYS: [KeyCode; 3] = [KeyCode::Enter, KeyCode::NumpadEnter, USE_KEY];

/// Seconds the mana bar flashes after a cast fizzles.
const FIZZLE_TIME: f32 = 0.4;
/// Seconds a notice stays up, fading out over the last of them.
pub const NOTICE_TIME: f32 = 2.5;
const NOTICE_FADE: f32 = 0.5;

/// What the game is doing between ticks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Phase {
    /// Normal play.
    Playing,
    /// Going down the stairs: fading out, the player held still.
    Leaving { t: f32 },
    /// Just arrived on a new floor: fading in.
    Arriving { t: f32 },
    /// The run is over. `t` counts seconds since the killing blow.
    Dead { t: f32 },
}

/// What pressing the use key did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Used {
    Nothing,
    /// Started down the stairs.
    Stairs,
    /// Found the secret door at this tile.
    SecretDoor(u32, u32),
    /// Tried the way down while the floor's boss still stands.
    Sealed,
}

pub struct World {
    pub run: Run,
    pub floor: Floor,
    pub player: Player,
    /// Seconds of simulated time, drives the torch flicker.
    pub time: f32,
    pub phase: Phase,
    /// The floor changed since its mesh was last uploaded.
    mesh_dirty: bool,
    /// Seconds since the player arrived on this floor.
    pub on_floor_for: f32,
    /// Enemies, chests and the player's own fighting state.
    pub combat: Combat,
    /// What happened in combat during the last tick.
    pub events: Vec<Event>,
    /// Enemies slain this run.
    pub kills: u32,
    /// Uploaded models, once the GPU is ready.
    models: Option<ModelSet>,
    /// Who the player is: class, attributes, gear.
    pub character: Character,
    /// The inventory and character screen.
    screen: InventoryScreen,
    /// Whether that screen is up. The dungeon stands still while it is.
    pub inventory_open: bool,
    /// Where bolts have just landed, and how many seconds ago.
    flashes: Vec<(Vec2, f32)>,
    /// Seconds left of the mana bar's out-of-mana flash.
    fizzle: f32,
    /// The torches on this floor's walls, placed when it was generated.
    pub torches: Vec<Torch>,
    /// The run's source of item ids.
    pub ids: ItemIds,
    /// A line telling the player what just happened, and the seconds it has
    /// left.
    notice: Option<(String, f32)>,
    /// Potion effects that last a while, such as the sight elixir.
    pub effects: crate::potions::Effects,
}

impl World {
    /// Starts on the floor `run` has reached, at its entrance.
    #[cfg(test)]
    pub fn new(run: Run) -> Self {
        Self::with_class(run, items::Class::Barbarian)
    }

    /// As [`World::new`], playing `class`.
    pub fn with_class(run: Run, class: items::Class) -> Self {
        let floor = run.generate_floor();
        let player = Player::spawn(&floor, floor.entrance);
        let mut combat = Combat::new();
        combat.populate(&floor, run.seed);
        let mut ids = ItemIds::new();
        let character = loot::starting_character(class, run.seed, &mut ids);
        let torches = torches::place(&floor, run.seed);
        let mut world = Self {
            run,
            floor,
            player,
            time: 0.0,
            phase: Phase::Playing,
            mesh_dirty: true,
            on_floor_for: 0.0,
            combat,
            events: Vec::new(),
            kills: 0,
            models: None,
            character,
            screen: InventoryScreen::new(),
            inventory_open: false,
            flashes: Vec::new(),
            fizzle: 0.0,
            torches,
            ids,
            notice: None,
            effects: crate::potions::Effects::default(),
        };
        world.apply_gear();
        world.combat.fighter.health = world.combat.fighter.max_health;
        world.combat.fighter.mana = world.combat.fighter.max_mana;
        world
    }

    /// Tells the player something in a line on the HUD, replacing whatever
    /// was up.
    pub fn notify(&mut self, text: impl Into<String>) {
        self.notice = Some((text.into(), NOTICE_TIME));
    }

    /// The notice on show, if any.
    pub fn notice(&self) -> Option<&str> {
        self.notice.as_ref().map(|(text, _)| text.as_str())
    }

    /// Drinks from belt cell `cell` and tells the player how it went: in the
    /// inventory screen's status bar while that is open, else on the HUD.
    pub fn drink_belt(&mut self, cell: usize) -> crate::potions::Drink {
        let drink = crate::potions::drink_from(
            items::Place::Belt(cell),
            &mut self.character,
            &mut self.combat.fighter,
            &mut self.effects,
        );
        if let Some(text) = drink.message() {
            if self.inventory_open {
                self.screen.tell(text);
            } else {
                self.notify(text);
            }
        }
        drink
    }

    /// Potions in play: the belt keys in normal play, then the lasting
    /// effects' tick (not while dead).
    fn tick_potions(&mut self, input: &InputState, dt: f32) {
        if self.phase == Phase::Playing
            && let Some(cell) = crate::potions::belt_key(input)
        {
            self.drink_belt(cell);
        }
        if matches!(self.phase, Phase::Dead { .. }) {
            return;
        }
        let done = self.effects.tick(&mut self.floor, self.player.pos, dt);
        if done.revealed > 0 {
            self.mesh_dirty = true;
        }
        if done.sight_ended {
            self.notify(crate::potions::SIGHT_ENDED);
        }
    }

    /// The kind of weapon in the player's main hand, if any.
    pub fn held(&self) -> Option<items::WeaponKind> {
        match self
            .character
            .inventory
            .equipped(items::Slot::MainHand)
            .map(|item| item.kind)
        {
            Some(items::ItemKind::Weapon { kind, .. }) => Some(kind),
            _ => None,
        }
    }

    /// Brings the player's fighting numbers in line with their character and
    /// what they have equipped: maximum health and mana from attributes, and
    /// the weapon (how it attacks from its kind, its damage from the middle
    /// of the item's range, until hits roll) from the main hand.
    pub fn apply_gear(&mut self) {
        let held = self.held();
        let fighter = &mut self.combat.fighter;
        fighter.max_health = self.character.max_health().max(1) as f32;
        fighter.health = fighter.health.min(fighter.max_health);
        fighter.max_mana = self.character.max_mana() as f32;
        fighter.mana = fighter.mana.min(fighter.max_mana);
        let (low, high) = self.character.inventory.damage();
        let damage = ((low + high) as f32 / 2.0).max(1.0);
        fighter.weapon = match held {
            Some(kind) => combat::Weapon::of(kind, damage),
            None => combat::Weapon {
                damage,
                ..combat::FISTS
            },
        };
    }

    /// One tick of the inventory screen. The dungeon is paused meanwhile.
    fn tick_inventory(&mut self, input: &InputState, dt: f32) {
        self.player.prev_pos = self.player.pos;
        for e in &mut self.combat.enemies {
            e.prev_pos = e.pos;
        }
        self.character.health = self.combat.fighter.health.ceil().max(0.0) as u32;
        self.character.mana = self.combat.fighter.mana.max(0.0) as u32;
        let outcome = self
            .screen
            .update(&mut self.character, &ScreenInput::from_input(input), dt);
        if let Some(cell) = outcome.drink {
            self.drink_belt(cell);
        }
        // Dropped items are gone for good until things can lie on the floor.
        drop(outcome.dropped);
        if outcome.close {
            self.inventory_open = false;
        }
        // Gear may have changed either way.
        self.apply_gear();
    }

    /// Uploads textures and the floor mesh.
    pub fn upload(&mut self, gpu: &Gpu, renderer: &mut Renderer) {
        renderer.set_texture_layers(gpu, &textures::all());
        self.models = Some(ModelSet::upload(gpu, renderer));
        self.upload_floor(gpu, renderer);
    }

    fn upload_floor(&mut self, gpu: &Gpu, renderer: &mut Renderer) {
        renderer.clear_meshes();
        renderer.add_static_mesh(gpu, &floor_mesh::build(&self.floor));
        self.mesh_dirty = false;
    }

    /// Re-uploads the floor mesh if the floor changed since the last upload.
    pub fn sync_floor(&mut self, gpu: &Gpu, renderer: &mut Renderer) {
        if self.mesh_dirty {
            self.upload_floor(gpu, renderer);
        }
    }

    /// Whether the floor mesh on the GPU is out of date.
    #[cfg(test)]
    pub fn mesh_dirty(&self) -> bool {
        self.mesh_dirty
    }

    /// Pretends the floor mesh was just uploaded, so tests outside this
    /// module can watch it go stale.
    #[cfg(test)]
    pub fn mesh_uploaded_for_test(&mut self) {
        self.mesh_dirty = false;
    }

    /// The tile under the player's feet.
    pub fn tile_underfoot(&self) -> Tile {
        let p = self.player.pos;
        self.floor.tile(p.x.floor() as i32, p.y.floor() as i32)
    }

    pub fn on_stairs(&self) -> bool {
        self.tile_underfoot() == Tile::StairsDown
    }

    /// The use key: take the stairs if standing on them, otherwise search the
    /// wall the player is facing for a secret door.
    pub fn use_key(&mut self) -> Used {
        if self.phase != Phase::Playing {
            return Used::Nothing;
        }
        if self.on_stairs() {
            if self.combat.boss_alive() {
                return Used::Sealed;
            }
            self.phase = Phase::Leaving { t: 0.0 };
            return Used::Stairs;
        }
        let facing = interact::facing_tile(
            &self.floor,
            self.player.pos,
            self.player.forward(),
            interact::REACH,
        );
        if let Some((x, y)) = facing
            && self.floor.tile(x, y) == Tile::SecretDoor
            && self.floor.reveal_secret_door(x as u32, y as u32)
        {
            self.mesh_dirty = true;
            return Used::SecretDoor(x as u32, y as u32);
        }
        Used::Nothing
    }

    /// Replaces the floor with the next one down and puts the player at its
    /// entrance.
    fn descend(&mut self) {
        self.run.descend();
        self.floor = self.run.generate_floor();
        self.torches = torches::place(&self.floor, self.run.seed);
        let pitch = self.player.pitch;
        self.player = Player::spawn(&self.floor, self.floor.entrance);
        self.player.pitch = pitch;
        self.mesh_dirty = true;
        self.on_floor_for = 0.0;
        self.combat.populate(&self.floor, self.run.seed);
        self.combat.fighter.heal_fraction(STAIRS_HEAL);
    }

    /// How bright the scene is, 0 (black) to 1, for the stairs fade.
    pub fn brightness(&self) -> f32 {
        match self.phase {
            Phase::Playing => 1.0,
            Phase::Leaving { t } => 1.0 - (t / FADE_TIME).clamp(0.0, 1.0),
            Phase::Arriving { t } => (t / FADE_TIME).clamp(0.0, 1.0),
            // The torch gutters as the player falls.
            Phase::Dead { t } => 1.0 - 0.8 * (t / DEATH_PAUSE).clamp(0.0, 1.0),
        }
    }

    /// The player's own movement, then everything that fights.
    fn fight(&mut self, input: &InputState, dt: f32) {
        self.fizzle = (self.fizzle - dt).max(0.0);
        for flash in &mut self.flashes {
            flash.1 += dt;
        }
        self.flashes.retain(|f| f.1 < actors::FLASH_TIME);
        self.player.step(&self.floor, read_intent(input), dt);
        let attack =
            input.mouse_held(MouseButton::Left) || ATTACK_KEYS.iter().any(|&k| input.is_held(k));
        let before = self.player.pos;
        let forward = self.player.forward();
        self.combat.tick(
            &self.floor,
            &mut self.player.pos,
            forward,
            attack,
            dt,
            &mut self.events,
        );
        if self.player.pos != before {
            // Shoved out of something solid: don't smear the correction.
            self.player.prev_pos += self.player.pos - before;
        }
        for event in &self.events {
            match event {
                Event::EnemyDied { .. } => self.kills += 1,
                Event::PlayerDied => self.phase = Phase::Dead { t: 0.0 },
                Event::ShotHit {
                    kind: ShotKind::Bolt,
                    pos,
                }
                | Event::ShotSpent {
                    kind: ShotKind::Bolt,
                    pos,
                } => self.flashes.push((*pos, 0.0)),
                Event::OutOfMana => self.fizzle = FIZZLE_TIME,
                _ => {}
            }
        }
    }

    /// Ends this run and starts another from the top, with a new seed.
    fn restart(&mut self) {
        let seed = Rng::for_floor(self.run.seed, self.run.depth, 0xDEAD).next_u64();
        let time = self.time;
        let models = self.models.take();
        *self = World::with_class(Run::at_depth(seed, 1), self.character.class);
        self.time = time;
        self.models = models;
    }

    /// One simulation tick.
    pub fn tick(&mut self, input: &InputState, dt: f32) {
        self.time += dt;
        self.events.clear();
        if self.phase == Phase::Playing {
            if self.inventory_open {
                self.tick_inventory(input, dt);
                return;
            }
            if input.was_pressed(inventory_ui::TOGGLE_KEY) {
                // Opened this tick: the same key press must not close it again.
                self.inventory_open = true;
                self.player.prev_pos = self.player.pos;
                return;
            }
        }
        self.on_floor_for += dt;
        if let Some((_, left)) = &mut self.notice {
            *left -= dt;
            if *left <= 0.0 {
                self.notice = None;
            }
        }
        self.tick_potions(input, dt);
        match self.phase {
            Phase::Playing => {
                self.fight(input, dt);
                if self.phase == Phase::Playing && input.was_pressed(USE_KEY) {
                    self.use_key();
                }
            }
            Phase::Leaving { t } => {
                // Hold still, and stop interpolating towards the last step.
                self.player.prev_pos = self.player.pos;
                let t = t + dt;
                if t >= FADE_TIME {
                    self.descend();
                    self.phase = Phase::Arriving { t: 0.0 };
                } else {
                    self.phase = Phase::Leaving { t };
                }
            }
            Phase::Arriving { t } => {
                self.fight(input, dt);
                if let Phase::Arriving { .. } = self.phase {
                    let t = t + dt;
                    self.phase = if t >= FADE_TIME {
                        Phase::Playing
                    } else {
                        Phase::Arriving { t }
                    };
                }
            }
            Phase::Dead { t } => {
                self.player.prev_pos = self.player.pos;
                // Bodies settle and the torch gutters, but nothing fights.
                let mut nowhere = self.player.pos;
                self.combat.tick(
                    &self.floor,
                    &mut nowhere,
                    self.player.forward(),
                    false,
                    dt,
                    &mut self.events,
                );
                let t = t + dt;
                self.phase = Phase::Dead { t };
                if t >= DEATH_PAUSE && RESTART_KEYS.iter().any(|&k| input.was_pressed(k)) {
                    self.restart();
                }
            }
        }
    }

    /// What the use key would do right now, as a prompt for the player.
    /// Secret doors never prompt: finding them is the player's job.
    pub fn prompt(&self) -> Option<&'static str> {
        if self.phase != Phase::Playing || !self.on_stairs() {
            return None;
        }
        Some(if self.combat.boss_alive() {
            "The way down is sealed"
        } else {
            "E  Descend"
        })
    }

    /// The floor's name, e.g. "Layer 1  Floor 2/5".
    pub fn floor_label(&self) -> String {
        format!(
            "Layer {}  Floor {}/{}",
            self.run.layer(),
            self.run.floor_in_layer(),
            FLOORS_PER_LAYER
        )
    }

    /// A word for what kind of floor this is, if it is not an ordinary one.
    pub fn floor_kind_label(&self) -> Option<&'static str> {
        match self.floor.kind {
            dungeon::FloorKind::Normal => None,
            dungeon::FloorKind::SubBoss => Some("Something strong lurks here"),
            dungeon::FloorKind::Boss => Some("The layer's master waits"),
        }
    }

    /// How visible the arrival banner is, 0 to 1: full, then fading out over
    /// its last second.
    pub fn banner_alpha(&self) -> f32 {
        if !matches!(self.phase, Phase::Playing | Phase::Arriving { .. }) {
            return 0.0;
        }
        (BANNER_TIME - self.on_floor_for).clamp(0.0, 1.0)
    }

    /// Adds everything that is not the floor itself to `scene`: enemies,
    /// chests, the held weapon, and the wall torches with their light.
    pub fn draw_scene(&self, scene: &mut Scene, alpha: f32) {
        let Some(models) = &self.models else { return };
        let p = self.player.interpolated_pos(alpha);
        torches::draw(
            scene,
            models,
            &self.torches,
            Vec3::new(p.x, EYE_HEIGHT, p.y),
            self.time,
            self.brightness(),
        );
        let moving = self.player.pos.distance_squared(self.player.prev_pos) > 1e-8;
        actors::draw(
            scene,
            models,
            &self.combat,
            self.held(),
            &self.flashes,
            alpha,
            self.time,
            moving,
        );
    }

    /// Draws the heads-up display.
    pub fn draw_ui(&self, ui: &mut Ui) {
        let (w, h) = (ui.width() as f32, ui.height() as f32);
        hud::draw_floor_label(ui, &self.floor_label());

        let banner = self.banner_alpha();
        if banner > 0.0 {
            hud::draw_banner(ui, &self.floor_label(), self.floor_kind_label(), banner);
        }
        if let Some(prompt) = self.prompt() {
            hud::draw_prompt(ui, prompt);
        }
        if let Some((text, left)) = &self.notice
            && matches!(self.phase, Phase::Playing | Phase::Arriving { .. })
        {
            hud::draw_notice(ui, text, (left / NOTICE_FADE).clamp(0.0, 1.0));
        }

        // The enemy in the player's sights, top centre.
        if matches!(self.phase, Phase::Playing | Phase::Arriving { .. })
            && let Some(enemy) = hud::focused_enemy(
                &self.combat.enemies,
                &self.floor,
                self.player.pos,
                self.player.forward(),
            )
        {
            hud::draw_enemy_bar(ui, enemy);
        }

        // Health, mana and the weapon in hand, bottom left.
        let fighter = &self.combat.fighter;
        let weapon = self.character.inventory.equipped(items::Slot::MainHand);
        hud::draw_vitals(ui, fighter, self.fizzle > 0.0, weapon);
        hud::draw_belt(ui, &self.character.inventory, self.effects.sight_left());

        // A blood wash when hurt.
        let hurt = (fighter.hurt / crate::combat::HURT_TIME).clamp(0.0, 1.0);
        if hurt > 0.0 {
            ui.fill_screen(hud::BLOOD.with_alpha(0.3 * hurt));
        }

        if self.inventory_open {
            self.screen.draw(ui, &self.character);
        }

        if let Phase::Dead { t } = self.phase {
            let dark = Color::rgb8(34, 10, 8);
            ui.fill_screen(dark.with_alpha(0.6 * (t / DEATH_PAUSE).min(1.0)));
            let y = (h * 0.3).round();
            let cx = (w / 2.0).round();
            let s = hud::scale(ui);
            ui.text_centered_spaced(cx, y, 5 * s, 6 * s, hud::TEXT_BLOOD, "YOU DIED");
            let label = self.floor_label().to_uppercase();
            let k = s as f32;
            ui.text_centered_spaced(cx, y + 80.0 * k, s, 3 * s, hud::TEXT, &label);
            let slain = format!("ENEMIES SLAIN  {}", self.kills);
            ui.text_centered_spaced(cx, y + 100.0 * k, s, 3 * s, hud::TEXT_DIM, &slain);
            if t >= DEATH_PAUSE {
                let again = "ENTER  BEGIN AGAIN";
                ui.text_centered_spaced(cx, y + 150.0 * k, 2 * s, 4 * s, hud::TEXT, again);
            }
        }
    }

    /// The camera and lighting for this moment.
    pub fn frame_params(&self, alpha: f32) -> FrameParams {
        frame_params(&self.player, alpha, self.time, self.brightness())
    }
}

/// Reads movement keys: WASD or arrows, Shift to run.
pub fn read_intent(input: &InputState) -> MoveIntent {
    let axis = |pos: [KeyCode; 2], neg: [KeyCode; 2]| {
        let held = |keys: [KeyCode; 2]| keys.iter().any(|&k| input.is_held(k));
        f32::from(u8::from(held(pos))) - f32::from(u8::from(held(neg)))
    };
    MoveIntent {
        forward: axis(
            [KeyCode::KeyW, KeyCode::ArrowUp],
            [KeyCode::KeyS, KeyCode::ArrowDown],
        ),
        strafe: axis(
            [KeyCode::KeyD, KeyCode::ArrowRight],
            [KeyCode::KeyA, KeyCode::ArrowLeft],
        ),
        run: input.is_held(KeyCode::ShiftLeft) || input.is_held(KeyCode::ShiftRight),
    }
}

// The atmosphere (docs/ART.md 2.4): warm firelight in a cold, murky dark
// that is never black. Colours are linear RGB.

/// The cold blue-grey light everything gets, lit or not: dim, but enough
/// that walls and enemies outside any torch stay faintly readable.
pub const AMBIENT: Vec3 = Vec3::new(0.085, 0.1, 0.13);
/// What distance fades into, and the colour behind everything: ART.md's
/// "Night", #232b3a, in linear RGB.
pub const FOG_COLOR: Vec3 = Vec3::new(0.0168, 0.0242, 0.0423);
/// Distance at which the haze begins, and where it has swallowed everything.
/// A long, gentle ramp, so the far end of a room fades rather than cuts off.
pub const FOG_START: f32 = 1.5;
pub const FOG_END: f32 = 17.0;
/// The light the player carries: warm, but weaker and shorter than a wall
/// torch ([`crate::torches::TORCH_LIGHT`]), so torch-lit stretches of a
/// floor feel different from the rest.
pub const CARRIED_LIGHT: Vec3 = Vec3::new(1.0, 0.6, 0.3);
pub const CARRIED_INTENSITY: f32 = 1.6;
pub const CARRIED_RADIUS: f32 = 4.5;

/// The camera and lighting for the player's view at `time`. `brightness`
/// (0 to 1) scales all light and the fog, for fades: at 0 the frame is black.
pub fn frame_params(player: &Player, alpha: f32, time: f32, brightness: f32) -> FrameParams {
    let p = player.interpolated_pos(alpha);
    let camera = Camera {
        position: Vec3::new(p.x, EYE_HEIGHT, p.y),
        yaw: player.yaw,
        pitch: player.pitch,
        ..Default::default()
    };
    // The light is held a little to the right of and below the eyes.
    let fwd = Vec2::new(player.yaw.sin(), -player.yaw.cos());
    let right = Vec2::new(player.yaw.cos(), player.yaw.sin());
    let hand = p + right * 0.18 + fwd * 0.12;
    let flicker = 1.0 + 0.05 * (time * 11.0).sin() + 0.035 * (time * 23.7 + 1.3).sin();
    let brightness = brightness.clamp(0.0, 1.0);
    FrameParams {
        camera,
        lighting: Lighting {
            light_pos: Vec3::new(hand.x, EYE_HEIGHT - 0.12, hand.y),
            light_radius: CARRIED_RADIUS,
            light_color: CARRIED_LIGHT * CARRIED_INTENSITY * flicker * brightness,
            ambient: AMBIENT * brightness,
            fog_color: FOG_COLOR * brightness,
            fog_start: FOG_START,
            fog_end: FOG_END,
        },
    }
}

impl engine::Game for World {
    fn setup(&mut self, gpu: &Gpu, renderer: &mut Renderer) -> anyhow::Result<()> {
        self.upload(gpu, renderer);
        Ok(())
    }

    fn look(&mut self, mouse_delta: Vec2) {
        self.player.look(
            mouse_delta.x * MOUSE_SENSITIVITY,
            -mouse_delta.y * MOUSE_SENSITIVITY,
        );
    }

    fn update(&mut self, input: &InputState, dt: f32) {
        self.tick(input, dt);
    }

    fn sync(&mut self, gpu: &Gpu, renderer: &mut Renderer) {
        self.sync_floor(gpu, renderer);
    }

    fn frame(&self, alpha: f32) -> FrameParams {
        self.frame_params(alpha)
    }

    fn wants_cursor(&self) -> bool {
        self.inventory_open
    }

    fn scene(&self, scene: &mut Scene, alpha: f32) {
        self.draw_scene(scene, alpha);
    }

    fn ui(&self, ui: &mut Ui, _alpha: f32) {
        self.draw_ui(ui);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn centre(tile: (u32, u32)) -> Vec2 {
        Vec2::new(tile.0 as f32 + 0.5, tile.1 as f32 + 0.5)
    }

    /// Runs `ticks` ticks with `keys` held, the way the engine does: a key
    /// counts as newly pressed only on the first tick.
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

    /// A world with nothing hostile on the first floor, for tests about
    /// walking, doors and stairs. Floors reached later have their enemies.
    fn calm(seed: u64) -> World {
        calm_at(Run::new(seed))
    }

    fn calm_at(run: Run) -> World {
        let mut world = World::new(run);
        world.combat.enemies.clear();
        world
    }

    fn ticks_for(seconds: f32) -> u32 {
        (seconds / DT).ceil() as u32 + 1
    }

    #[test]
    fn keys_map_to_intent() {
        let mut input = InputState::default();
        assert_eq!(read_intent(&input), MoveIntent::default());
        input.key(KeyCode::KeyW, true);
        input.key(KeyCode::KeyA, true);
        input.key(KeyCode::ShiftLeft, true);
        assert_eq!(
            read_intent(&input),
            MoveIntent {
                forward: 1.0,
                strafe: -1.0,
                run: true
            }
        );
        input.key(KeyCode::KeyS, true);
        assert_eq!(read_intent(&input).forward, 0.0);
    }

    #[test]
    fn camera_sits_at_eye_height_over_the_player() {
        let player = Player::new(Vec2::new(3.5, 4.5), 0.0);
        let f = frame_params(&player, 1.0, 0.0, 1.0);
        assert_eq!(f.camera.position, Vec3::new(3.5, EYE_HEIGHT, 4.5));
    }

    #[test]
    fn new_world_spawns_on_a_walkable_entrance_and_meshes() {
        let world = World::new(Run::new(1));
        assert!(world.tile_underfoot().is_walkable());
        assert_eq!(world.player.pos, centre(world.floor.entrance));
        assert!(!crate::collision::overlaps_wall(
            &world.floor,
            world.player.pos,
            crate::player::RADIUS
        ));
        assert!(!floor_mesh::build(&world.floor).is_empty());
        assert!(world.mesh_dirty());
        assert_eq!(world.brightness(), 1.0);
    }

    #[test]
    fn use_key_away_from_anything_does_nothing() {
        let mut world = calm(1);
        // The entrance is the middle of a room; turn until no wall is in reach.
        let found = (0..8).any(|i| {
            world.player.yaw = i as f32 * std::f32::consts::FRAC_PI_4;
            interact::facing_tile(
                &world.floor,
                world.player.pos,
                world.player.forward(),
                interact::REACH,
            )
            .is_none()
        });
        assert!(found, "entrance has a wall in reach in every direction");
        let before = world.floor.clone();
        assert_eq!(world.use_key(), Used::Nothing);
        assert_eq!(world.floor, before);
        assert_eq!(world.phase, Phase::Playing);
    }

    #[test]
    fn stairs_take_the_player_down_a_floor() {
        for seed in [1, 2, 3, 42] {
            let mut world = calm(seed);
            let top = world.floor.clone();
            world.player = Player::new(centre(top.stairs), 0.0);
            world.player.pitch = 0.2;
            assert!(world.on_stairs());

            // Press E: the fade out starts and the player is held still.
            run_ticks(&mut world, &[USE_KEY], 1);
            run_ticks(&mut world, &[KeyCode::KeyW], 2);
            assert!(matches!(world.phase, Phase::Leaving { .. }));
            assert_eq!(world.run.depth, 1);
            assert_eq!(world.player.pos, centre(top.stairs));
            assert!(world.brightness() < 1.0);

            // Once the fade ends the next floor is in place.
            run_ticks(&mut world, &[], ticks_for(FADE_TIME));
            assert_eq!(world.run.depth, 2);
            assert_ne!(world.floor, top);
            assert_eq!(world.floor, Run::at_depth(seed, 2).generate_floor());
            assert_eq!(world.player.pos, centre(world.floor.entrance));
            assert_eq!(world.player.prev_pos, world.player.pos);
            assert_eq!(world.player.pitch, 0.2);
            assert!(world.mesh_dirty());

            // And the view fades back in to normal play.
            run_ticks(&mut world, &[], ticks_for(FADE_TIME));
            assert_eq!(world.phase, Phase::Playing);
            assert_eq!(world.brightness(), 1.0);
        }
    }

    #[test]
    fn holding_the_use_key_descends_only_once() {
        let mut world = calm(5);
        world.player = Player::new(centre(world.floor.stairs), 0.0);
        run_ticks(&mut world, &[USE_KEY], ticks_for(FADE_TIME) * 6);
        assert_eq!(world.run.depth, 2);
        assert_eq!(world.phase, Phase::Playing);
    }

    #[test]
    fn several_floors_in_a_row() {
        let mut world = calm(11);
        for depth in 2..=7 {
            world.combat.enemies.clear();
            world.player = Player::new(centre(world.floor.stairs), 0.0);
            run_ticks(&mut world, &[USE_KEY], 1);
            run_ticks(&mut world, &[], ticks_for(FADE_TIME) * 2);
            assert_eq!(world.run.depth, depth);
            assert_eq!(world.phase, Phase::Playing);
            assert!(world.tile_underfoot().is_walkable());
        }
        assert_eq!((world.run.layer(), world.run.floor_in_layer()), (2, 2));
    }

    /// A walkable tile next to the secret door at `door`, on the side that
    /// can be reached from the entrance (the secret room's side cannot).
    fn approach(floor: &Floor, door: (u32, u32)) -> ((u32, u32), Vec2) {
        let reachable = reachable_from_entrance(floor);
        let (dx, dy) = (door.0 as i32, door.1 as i32);
        for (ox, oy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (dx + ox, dy + oy);
            if nx >= 0 && ny >= 0 && reachable.contains(&(nx as u32, ny as u32)) {
                // Facing back towards the door.
                return ((nx as u32, ny as u32), Vec2::new(-ox as f32, -oy as f32));
            }
        }
        panic!("secret door at {door:?} has no reachable neighbour");
    }

    fn reachable_from_entrance(floor: &Floor) -> std::collections::HashSet<(u32, u32)> {
        let mut seen = std::collections::HashSet::from([floor.entrance]);
        let mut queue = vec![floor.entrance];
        while let Some((x, y)) = queue.pop() {
            for (ox, oy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x as i32 + ox, y as i32 + oy);
                if floor.tile(nx, ny).is_walkable() && seen.insert((nx as u32, ny as u32)) {
                    queue.push((nx as u32, ny as u32));
                }
            }
        }
        seen
    }

    fn yaw_of(dir: Vec2) -> f32 {
        // forward() is (sin yaw, -cos yaw).
        dir.x.atan2(-dir.y)
    }

    #[test]
    fn searching_the_right_wall_opens_a_secret_door() {
        let mut checked = 0;
        for seed in 1..=20 {
            let mut world = calm(seed);
            let Some(&door) = world.floor.secret_doors().first() else {
                continue;
            };
            checked += 1;
            let (stand, dir) = approach(&world.floor, door);
            let room_before = reachable_from_entrance(&world.floor).len();

            // Facing away from it finds nothing.
            world.player = Player::new(centre(stand), yaw_of(-dir));
            world.upload_done_for_test();
            let before = world.floor.clone();
            if interact::facing_tile(
                &world.floor,
                world.player.pos,
                world.player.forward(),
                interact::REACH,
            )
            .is_none_or(|t| world.floor.tile(t.0, t.1) != Tile::SecretDoor)
            {
                assert_eq!(world.use_key(), Used::Nothing);
                assert_eq!(world.floor, before);
                assert!(!world.mesh_dirty());
            }

            // Facing it, the use key reveals it.
            world.player.yaw = yaw_of(dir);
            // The wall blocks the way until then.
            run_ticks(&mut world, &[KeyCode::KeyW], 90);
            assert!(
                world.player.pos.distance(centre(door)) > 0.5,
                "walked into an unfound secret door"
            );
            world.player = Player::new(centre(stand), yaw_of(dir));
            run_ticks(&mut world, &[USE_KEY], 1);
            assert_eq!(world.floor.tile(door.0 as i32, door.1 as i32), Tile::Door);
            assert!(world.mesh_dirty());

            // Now the player can walk through into the secret room.
            run_ticks(&mut world, &[KeyCode::KeyW], 120);
            assert!(
                world.player.pos.distance(centre(stand)) > 0.9,
                "could not walk through the revealed door (seed {seed})"
            );
            assert!(reachable_from_entrance(&world.floor).len() > room_before);
        }
        assert!(checked >= 10, "only {checked} floors had a secret door");
    }

    #[test]
    fn hud_shows_the_floor_and_prompts_on_the_stairs() {
        let mut world = calm_at(Run::at_depth(3, 7));
        assert_eq!(world.floor_label(), "Layer 2  Floor 2/5");
        assert_eq!(
            world.floor_kind_label(),
            Some("Something strong lurks here")
        );
        assert_eq!(World::new(Run::new(3)).floor_kind_label(), None);
        assert!(World::new(Run::at_depth(3, 5)).floor_kind_label().is_some());

        // The banner is up on arrival and gone a few seconds later.
        assert_eq!(world.banner_alpha(), 1.0);
        let mut ui = Ui::new(1280, 720);
        world.draw_ui(&mut ui);
        let with_banner = ui.quad_count();
        run_ticks(&mut world, &[], ticks_for(BANNER_TIME));
        assert_eq!(world.banner_alpha(), 0.0);
        ui.reset(1280, 720);
        world.draw_ui(&mut ui);
        let plain = ui.quad_count();
        assert!(plain > 0 && plain < with_banner);

        // No prompt in the open; one on the stairs; none while fading out.
        assert_eq!(world.prompt(), None);
        world.player = Player::new(centre(world.floor.stairs), 0.0);
        assert_eq!(world.prompt(), Some("E  Descend"));
        ui.reset(1280, 720);
        world.draw_ui(&mut ui);
        assert!(ui.quad_count() > plain);
        run_ticks(&mut world, &[USE_KEY], 1);
        assert_eq!(world.prompt(), None);
        assert_eq!(world.banner_alpha(), 0.0);

        // The new floor announces itself again.
        run_ticks(&mut world, &[], ticks_for(FADE_TIME));
        assert_eq!(world.floor_label(), "Layer 2  Floor 3/5");
        assert!(world.banner_alpha() > 0.9);
    }

    #[test]
    fn floors_come_with_their_enemies_and_stairs_heal() {
        let mut world = World::new(Run::new(4));
        assert!(!world.combat.enemies.is_empty());
        let first_floor = world.combat.enemies.clone();
        world.combat.enemies.clear();
        world.combat.fighter.health = 40.0;
        world.player = Player::new(centre(world.floor.stairs), 0.0);
        run_ticks(&mut world, &[USE_KEY], 1);
        run_ticks(&mut world, &[], ticks_for(FADE_TIME));
        assert_eq!(world.run.depth, 2);
        // The next floor has its own enemies, and the descent restores some health.
        assert!(!world.combat.enemies.is_empty());
        assert_ne!(world.combat.enemies, first_floor);
        let max = world.combat.fighter.max_health;
        assert_eq!(
            world.combat.fighter.health,
            (40.0 + STAIRS_HEAL * max).min(max)
        );
    }

    #[test]
    fn the_boss_seals_the_way_down() {
        let mut world = World::new(Run::at_depth(6, 5));
        assert!(world.combat.boss_alive());
        // Keep the test about the seal, not the fight.
        world
            .combat
            .enemies
            .retain(|e| e.kind == crate::combat::EnemyKind::Lord);
        world.combat.enemies[0].pos = centre(world.floor.entrance);
        world.player = Player::new(centre(world.floor.stairs), 0.0);
        assert_eq!(world.prompt(), Some("The way down is sealed"));
        assert_eq!(world.use_key(), Used::Sealed);
        assert_eq!(world.phase, Phase::Playing);

        // With the boss dead the stairs work again.
        world.combat.enemies.clear();
        assert_eq!(world.prompt(), Some("E  Descend"));
        assert_eq!(world.use_key(), Used::Stairs);
    }

    #[test]
    fn dying_ends_the_run_and_a_new_one_starts_from_the_top() {
        let mut world = World::new(Run::at_depth(8, 3));
        world.kills = 4;
        // Stand everything hostile on top of a nearly dead player.
        world.combat.fighter.health = 1.0;
        let here = world.player.pos;
        for (i, e) in world.combat.enemies.iter_mut().enumerate() {
            e.pos = here + Vec2::new(0.6 + 0.01 * i as f32, 0.0);
            e.mind = crate::combat::Mind::Chasing;
        }
        let mut input = InputState::default();
        let mut ticks = 0;
        while !matches!(world.phase, Phase::Dead { .. }) {
            world.tick(&input, DT);
            input.end_tick();
            ticks += 1;
            assert!(ticks < 600, "the player never died");
        }
        assert!(world.combat.fighter.is_dead());
        assert!(world.events.contains(&Event::PlayerDied));
        assert_eq!(world.prompt(), None);
        assert_eq!(world.banner_alpha(), 0.0);
        let died_at = world.player.pos;

        // The dead do not walk, and the restart key waits out the pause.
        run_ticks(&mut world, &[KeyCode::KeyW, KeyCode::Enter], 5);
        assert_eq!(world.player.pos, died_at);
        assert!(matches!(world.phase, Phase::Dead { .. }));
        assert_eq!(world.run.depth, 3);
        assert!(world.brightness() < 1.0);
        let mut ui = Ui::new(1280, 720);
        world.draw_ui(&mut ui);
        assert!(!ui.is_empty());

        // After the pause, Enter begins a fresh run: floor 1, full health,
        // a different dungeon, nothing carried over.
        run_ticks(&mut world, &[], ticks_for(DEATH_PAUSE));
        run_ticks(&mut world, &[KeyCode::Enter], 1);
        assert_eq!(world.phase, Phase::Playing);
        assert_eq!(world.run.depth, 1);
        assert_ne!(world.run.seed, 8);
        assert_eq!(world.kills, 0);
        assert_eq!(world.combat.fighter.health, world.combat.fighter.max_health);
        assert_eq!(world.player.pos, centre(world.floor.entrance));
        assert!(world.mesh_dirty());
        assert_eq!(world.floor, Run::new(world.run.seed).generate_floor());
    }

    #[test]
    fn kills_are_counted() {
        let mut world = World::new(Run::new(2));
        world.combat.enemies.truncate(1);
        let here = world.player.pos;
        world.player.yaw = 0.0;
        world.combat.enemies[0].pos = here + Vec2::new(0.0, -0.8);
        world.combat.enemies[0].health = 1.0;
        run_ticks(&mut world, &[KeyCode::Space], 30);
        assert_eq!(world.kills, 1);
    }

    #[test]
    fn the_inventory_pauses_the_dungeon_and_gear_feeds_the_fight() {
        let mut world = World::new(Run::new(2));
        // The character's attributes and weapon set the fighting numbers.
        assert_eq!(
            world.combat.fighter.max_health,
            world.character.max_health() as f32
        );
        let (low, high) = world.character.inventory.damage();
        assert_eq!(
            world.combat.fighter.weapon.damage,
            ((low + high) as f32 / 2.0).max(1.0)
        );
        assert!(!engine::Game::wants_cursor(&world));

        // Wake the floor, then open the screen: nothing moves while it is up.
        for e in &mut world.combat.enemies {
            e.mind = crate::combat::Mind::Chasing;
        }
        run_ticks(&mut world, &[inventory_ui::TOGGLE_KEY], 1);
        assert!(world.inventory_open);
        assert!(engine::Game::wants_cursor(&world));
        let frozen = world.combat.enemies.clone();
        let stood = world.player.pos;
        let waited = world.on_floor_for;
        run_ticks(&mut world, &[KeyCode::KeyW, KeyCode::Space], 60);
        assert!(
            world.inventory_open,
            "the opening key press closed it again"
        );
        assert_eq!(world.player.pos, stood);
        assert_eq!(world.on_floor_for, waited);
        for (a, b) in world.combat.enemies.iter().zip(&frozen) {
            assert_eq!(a.pos, b.pos);
        }
        let mut ui = Ui::new(1280, 720);
        world.draw_ui(&mut ui);
        let with_screen = ui.quad_count();

        // Taking the weapon off while it is open changes the fight.
        let armed = world.combat.fighter.weapon.damage;
        if world
            .character
            .inventory
            .equipped(items::Slot::MainHand)
            .is_some()
            && world
                .character
                .inventory
                .unequip(items::Slot::MainHand)
                .is_ok()
        {
            run_ticks(&mut world, &[], 1);
            assert!(world.combat.fighter.weapon.damage < armed);
        }

        // The same key closes it and play resumes.
        run_ticks(&mut world, &[inventory_ui::TOGGLE_KEY], 1);
        assert!(!world.inventory_open);
        ui.reset(1280, 720);
        world.draw_ui(&mut ui);
        assert!(ui.quad_count() < with_screen);
        run_ticks(&mut world, &[KeyCode::KeyW], 30);
        assert_ne!(world.on_floor_for, waited);
    }

    #[test]
    fn each_class_fights_with_its_own_kind_of_weapon() {
        use crate::combat::Attack;
        for (class, attack) in [
            (items::Class::Barbarian, Attack::Melee),
            (items::Class::Ranger, Attack::Ranged),
            (items::Class::Mage, Attack::Magic),
        ] {
            let mut world = World::with_class(Run::new(3), class);
            assert_eq!(world.character.class, class);
            let fighter = &world.combat.fighter;
            assert_eq!(fighter.weapon.attack, attack, "{class:?}");
            assert_eq!(fighter.max_mana, world.character.max_mana() as f32);
            assert_eq!(fighter.mana, fighter.max_mana);
            assert!(world.held().is_some());

            // Attacking with it does what the kind says.
            world.combat.enemies.clear();
            let mut input = InputState::default();
            input.key(KeyCode::Space, true);
            let mut fired = false;
            for _ in 0..60 {
                world.tick(&input, DT);
                input.end_tick();
                fired |= world
                    .events
                    .iter()
                    .any(|e| matches!(e, Event::ShotFired { .. }));
            }
            assert_eq!(fired, attack != Attack::Melee, "{class:?}");
            if attack == Attack::Magic {
                assert!(world.combat.fighter.mana < world.combat.fighter.max_mana);
            }

            // Bare hands are a weak melee weapon, and nothing is drawn held.
            let _ = world.character.inventory.unequip(items::Slot::MainHand);
            world.apply_gear();
            if world.held().is_none() {
                assert_eq!(world.combat.fighter.weapon.attack, Attack::Melee);
                assert_eq!(world.combat.fighter.weapon.damage, 1.5);
            }

            // Dying keeps the class for the next run.
            world.restart();
            assert_eq!(world.character.class, class);
        }
    }

    #[test]
    fn a_bolt_s_landing_flashes_and_a_dry_cast_marks_the_mana_bar() {
        let mut world = World::with_class(Run::new(3), items::Class::Mage);
        world.combat.enemies.clear();
        // Cast at the nearest wall and wait for it to land.
        let mut landed = false;
        let mut input = InputState::default();
        input.key(KeyCode::Space, true);
        for _ in 0..600 {
            world.tick(&input, DT);
            input.end_tick();
            if !world.flashes.is_empty() {
                landed = true;
                break;
            }
        }
        assert!(landed, "no bolt ever landed");
        // The flash fades away by itself.
        run_ticks(&mut world, &[], ticks_for(actors::FLASH_TIME) + 60);
        assert!(world.flashes.is_empty());

        // With the pool empty, a cast fizzles and the bar shows it briefly.
        world.combat.fighter.mana = 0.0;
        world.combat.fighter.max_mana = 0.0;
        run_ticks(&mut world, &[KeyCode::Space], 2);
        assert!(world.fizzle > 0.0);
        run_ticks(&mut world, &[], ticks_for(FIZZLE_TIME) + 60);
        assert_eq!(world.fizzle, 0.0);
    }

    #[test]
    fn fade_scales_all_light() {
        let player = Player::new(Vec2::new(3.5, 4.5), 0.0);
        let dark = frame_params(&player, 1.0, 0.0, 0.0);
        assert_eq!(dark.lighting.light_color, Vec3::ZERO);
        assert_eq!(dark.lighting.ambient, Vec3::ZERO);
        assert_eq!(dark.lighting.fog_color, Vec3::ZERO);
        let half = frame_params(&player, 1.0, 0.0, 0.5);
        let full = frame_params(&player, 1.0, 0.0, 1.0);
        assert!((half.lighting.light_color * 2.0 - full.lighting.light_color).length() < 1e-5);
        assert!((half.lighting.fog_color * 2.0 - full.lighting.fog_color).length() < 1e-6);
    }

    /// 8-bit sRGB to linear light.
    fn linear(hex: u32) -> Vec3 {
        let c = |shift: u32| {
            let v = ((hex >> shift) & 0xff) as f32 / 255.0;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        Vec3::new(c(16), c(8), c(0))
    }

    #[test]
    fn the_dark_is_cold_murky_and_never_black() {
        // The fog is ART.md's "Night".
        assert!((FOG_COLOR - linear(0x232b3a)).length() < 1e-3);
        let f = frame_params(&Player::new(Vec2::new(3.5, 4.5), 0.0), 1.0, 0.0, 1.0);
        let l = f.lighting;
        // Cold: more blue than red, in the ambient and the fog alike.
        for c in [l.ambient, l.fog_color] {
            assert!(c.min_element() > 0.0, "black: {c}");
            assert!(c.z > c.y && c.y > c.x, "not cold: {c}");
        }
        // The carried light is warm and the fog is a gentle ramp.
        assert!(l.light_color.x > l.light_color.y && l.light_color.y > l.light_color.z);
        assert!(l.fog_end - l.fog_start > 10.0);
        // Weaker and shorter-ranged than a wall torch.
        const {
            assert!(CARRIED_RADIUS < crate::torches::TORCH_RADIUS);
            assert!(CARRIED_INTENSITY < crate::torches::TORCH_INTENSITY);
        }
    }

    impl World {
        /// Pretends the mesh was uploaded, so tests can watch it go stale.
        fn upload_done_for_test(&mut self) {
            self.mesh_dirty = false;
        }
    }
}
