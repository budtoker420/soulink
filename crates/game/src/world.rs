//! The running game: a floor, the player in it, and how both are presented.

use dungeon::Floor;
use engine::{
    Camera, FrameParams, Gpu, InputState, KeyCode, Lighting, Renderer,
    glam::{Vec2, Vec3},
};

use crate::{
    floor_mesh,
    player::{EYE_HEIGHT, MoveIntent, Player},
    textures,
};

/// Radians of turn per unit of mouse motion.
const MOUSE_SENSITIVITY: f32 = 0.0025;

pub struct World {
    pub floor: Floor,
    pub player: Player,
    /// Seconds of simulated time, drives the torch flicker.
    pub time: f32,
}

impl World {
    pub fn new(floor: Floor, player: Player) -> Self {
        Self {
            floor,
            player,
            time: 0.0,
        }
    }

    /// Uploads textures and the floor mesh.
    pub fn upload(&self, gpu: &Gpu, renderer: &mut Renderer) {
        renderer.set_texture_layers(gpu, &textures::all());
        renderer.clear_meshes();
        renderer.add_static_mesh(gpu, &floor_mesh::build(&self.floor));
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

/// The camera and lighting for the player's view at `time`.
pub fn frame_params(player: &Player, alpha: f32, time: f32) -> FrameParams {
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
    FrameParams {
        camera,
        lighting: Lighting {
            light_pos: Vec3::new(hand.x, EYE_HEIGHT - 0.12, hand.y),
            light_radius: 8.0,
            light_color: Vec3::new(1.0, 0.62, 0.32) * 3.4 * flicker,
            ambient: Vec3::new(0.012, 0.011, 0.014),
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
        self.player.step(&self.floor, read_intent(input), dt);
        self.time += dt;
    }

    fn frame(&self, alpha: f32) -> FrameParams {
        frame_params(&self.player, alpha, self.time)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let f = frame_params(&player, 1.0, 0.0);
        assert_eq!(f.camera.position, Vec3::new(3.5, EYE_HEIGHT, 4.5));
    }

    #[test]
    fn generated_floor_spawn_is_walkable_and_meshes() {
        let floor = dungeon::generate(1, &dungeon::GenParams::default());
        let player = Player::spawn(&floor, floor.entrance);
        let tile = floor.tile(player.pos.x.floor() as i32, player.pos.y.floor() as i32);
        assert!(tile.is_walkable());
        assert!(!crate::collision::overlaps_wall(
            &floor,
            player.pos,
            crate::player::RADIUS
        ));
        assert!(!floor_mesh::build(&floor).is_empty());
    }
}
