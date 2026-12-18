//! The running game: a run, the floor it has reached, the player on it, and
//! how they are presented.

use dungeon::{Floor, Tile};
use engine::{
    Camera, Color, FrameParams, Gpu, InputState, KeyCode, Lighting, Renderer, Ui,
    glam::{Vec2, Vec3},
};

use crate::{
    floor_mesh, interact,
    player::{EYE_HEIGHT, MoveIntent, Player},
    run::{FLOORS_PER_LAYER, Run},
    textures,
};

/// Radians of turn per unit of mouse motion.
const MOUSE_SENSITIVITY: f32 = 0.0025;
/// Seconds to fade to black on the stairs, and again to fade back in below.
pub const FADE_TIME: f32 = 0.35;
/// The key that uses whatever the player is standing on or facing.
pub const USE_KEY: KeyCode = KeyCode::KeyE;
/// Seconds the floor's name stays up after arriving on it.
pub const BANNER_TIME: f32 = 3.0;

const HUD_TEXT: Color = Color::rgb8(222, 210, 180);
const HUD_DIM: Color = Color::rgb8(150, 140, 120);
const HUD_BOSS: Color = Color::rgb8(214, 72, 52);

/// What the game is doing between ticks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Phase {
    /// Normal play.
    Playing,
    /// Going down the stairs: fading out, the player held still.
    Leaving { t: f32 },
    /// Just arrived on a new floor: fading in.
    Arriving { t: f32 },
}

/// What pressing the use key did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Used {
    Nothing,
    /// Started down the stairs.
    Stairs,
    /// Found the secret door at this tile.
    SecretDoor(u32, u32),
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
}

impl World {
    /// Starts on the floor `run` has reached, at its entrance.
    pub fn new(run: Run) -> Self {
        let floor = run.generate_floor();
        let player = Player::spawn(&floor, floor.entrance);
        Self {
            run,
            floor,
            player,
            time: 0.0,
            phase: Phase::Playing,
            mesh_dirty: true,
            on_floor_for: 0.0,
        }
    }

    /// Uploads textures and the floor mesh.
    pub fn upload(&mut self, gpu: &Gpu, renderer: &mut Renderer) {
        renderer.set_texture_layers(gpu, &textures::all());
        self.upload_floor(gpu, renderer);
    }

    fn upload_floor(&mut self, gpu: &Gpu, renderer: &mut Renderer) {
        renderer.clear_meshes();
        renderer.add_static_mesh(gpu, &floor_mesh::build(&self.floor));
        self.mesh_dirty = false;
    }

    /// Whether the floor mesh on the GPU is out of date.
    #[cfg(test)]
    pub fn mesh_dirty(&self) -> bool {
        self.mesh_dirty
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
        let pitch = self.player.pitch;
        self.player = Player::spawn(&self.floor, self.floor.entrance);
        self.player.pitch = pitch;
        self.mesh_dirty = true;
        self.on_floor_for = 0.0;
    }

    /// How bright the scene is, 0 (black) to 1, for the stairs fade.
    pub fn brightness(&self) -> f32 {
        match self.phase {
            Phase::Playing => 1.0,
            Phase::Leaving { t } => 1.0 - (t / FADE_TIME).clamp(0.0, 1.0),
            Phase::Arriving { t } => (t / FADE_TIME).clamp(0.0, 1.0),
        }
    }

    /// One simulation tick.
    pub fn tick(&mut self, input: &InputState, dt: f32) {
        self.time += dt;
        self.on_floor_for += dt;
        match self.phase {
            Phase::Playing => {
                self.player.step(&self.floor, read_intent(input), dt);
                if input.was_pressed(USE_KEY) {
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
                self.player.step(&self.floor, read_intent(input), dt);
                let t = t + dt;
                self.phase = if t >= FADE_TIME {
                    Phase::Playing
                } else {
                    Phase::Arriving { t }
                };
            }
        }
    }

    /// What the use key would do right now, as a prompt for the player.
    /// Secret doors never prompt: finding them is the player's job.
    pub fn prompt(&self) -> Option<&'static str> {
        (self.phase == Phase::Playing && self.on_stairs()).then_some("E  Descend")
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
        if self.phase != Phase::Playing && !matches!(self.phase, Phase::Arriving { .. }) {
            return 0.0;
        }
        (BANNER_TIME - self.on_floor_for).clamp(0.0, 1.0)
    }

    /// Draws the heads-up display.
    pub fn draw_ui(&self, ui: &mut Ui) {
        let (w, h) = (ui.width() as f32, ui.height() as f32);
        ui.text_right(w - 12.0, 10.0, 2, HUD_DIM, &self.floor_label());

        let banner = self.banner_alpha();
        if banner > 0.0 {
            let y = h * 0.22;
            ui.text_centered(
                w / 2.0,
                y,
                4,
                HUD_TEXT.with_alpha(banner),
                &self.floor_label(),
            );
            if let Some(kind) = self.floor_kind_label() {
                ui.text_centered(w / 2.0, y + 56.0, 2, HUD_BOSS.with_alpha(banner), kind);
            }
        }
        if let Some(prompt) = self.prompt() {
            ui.text_centered(w / 2.0, h - 120.0, 3, HUD_TEXT, prompt);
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

/// The camera and lighting for the player's view at `time`. `brightness`
/// (0 to 1) scales all light, for fades.
pub fn frame_params(player: &Player, alpha: f32, time: f32, brightness: f32) -> FrameParams {
    let p = player.interpolated_pos(alpha);
    let camera = Camera {
        position: Vec3::new(p.x, EYE_HEIGHT, p.y),
        yaw: player.yaw,
        pitch: player.pitch,
        ..Default::default()
    };
    // The torch is held a little to the right of and below the eyes.
    let fwd = Vec2::new(player.yaw.sin(), -player.yaw.cos());
    let right = Vec2::new(player.yaw.cos(), player.yaw.sin());
    let hand = p + right * 0.18 + fwd * 0.12;
    let flicker = 1.0 + 0.05 * (time * 11.0).sin() + 0.035 * (time * 23.7 + 1.3).sin();
    let brightness = brightness.clamp(0.0, 1.0);
    FrameParams {
        camera,
        lighting: Lighting {
            light_pos: Vec3::new(hand.x, EYE_HEIGHT - 0.12, hand.y),
            light_radius: 8.0,
            light_color: Vec3::new(1.0, 0.62, 0.32) * 3.4 * flicker * brightness,
            ambient: Vec3::new(0.012, 0.011, 0.014) * brightness,
            fog_color: Vec3::ZERO,
            fog_start: 1.5,
            fog_end: 9.0,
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
        if self.mesh_dirty {
            self.upload_floor(gpu, renderer);
        }
    }

    fn frame(&self, alpha: f32) -> FrameParams {
        self.frame_params(alpha)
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
        let mut world = World::new(Run::new(1));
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
            let mut world = World::new(Run::new(seed));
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
        let mut world = World::new(Run::new(5));
        world.player = Player::new(centre(world.floor.stairs), 0.0);
        run_ticks(&mut world, &[USE_KEY], ticks_for(FADE_TIME) * 6);
        assert_eq!(world.run.depth, 2);
        assert_eq!(world.phase, Phase::Playing);
    }

    #[test]
    fn several_floors_in_a_row() {
        let mut world = World::new(Run::new(11));
        for depth in 2..=7 {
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
            let mut world = World::new(Run::new(seed));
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
        let mut world = World::new(Run::at_depth(3, 7));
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
    fn fade_scales_all_light() {
        let player = Player::new(Vec2::new(3.5, 4.5), 0.0);
        let dark = frame_params(&player, 1.0, 0.0, 0.0);
        assert_eq!(dark.lighting.light_color, Vec3::ZERO);
        assert_eq!(dark.lighting.ambient, Vec3::ZERO);
        let half = frame_params(&player, 1.0, 0.0, 0.5);
        let full = frame_params(&player, 1.0, 0.0, 1.0);
        assert!((half.lighting.light_color * 2.0 - full.lighting.light_color).length() < 1e-5);
    }

    impl World {
        /// Pretends the mesh was uploaded, so tests can watch it go stale.
        fn upload_done_for_test(&mut self) {
            self.mesh_dirty = false;
        }
    }
}
