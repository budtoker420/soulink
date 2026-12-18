//! A bare stage for looking at one model in a screenshot.

use engine::{
    Camera, FrameParams, Lighting, MeshData,
    glam::{Mat3, Vec2, Vec3},
};

use crate::{
    models::{self, Model},
    player::EYE_HEIGHT,
    textures::layer,
};

/// The model on a patch of floor in front of a wall, turned `spin_degrees`
/// to its right, and a camera at the player's eye height facing its front.
pub fn stage(model: Model, spin_degrees: f32) -> (MeshData, FrameParams) {
    let mut mesh = MeshData::default();

    // Floor, one quad per tile so the texture repeats as it does in play.
    for x in -2..2 {
        for z in -2..2 {
            let (x0, z0) = (x as f32, z as f32);
            mesh.push_quad(
                [
                    Vec3::new(x0, 0.0, z0 + 1.0),
                    Vec3::new(x0 + 1.0, 0.0, z0 + 1.0),
                    Vec3::new(x0 + 1.0, 0.0, z0),
                    Vec3::new(x0, 0.0, z0),
                ],
                [
                    Vec2::new(0.0, 1.0),
                    Vec2::new(1.0, 1.0),
                    Vec2::new(1.0, 0.0),
                    Vec2::new(0.0, 0.0),
                ],
                Vec3::Y,
                Vec3::ONE,
                layer::FLOOR,
            );
        }
    }
    // Back wall, one tile behind the model.
    for x in -2..2 {
        let x0 = x as f32;
        mesh.push_quad(
            [
                Vec3::new(x0 + 1.0, 0.0, 1.0),
                Vec3::new(x0, 0.0, 1.0),
                Vec3::new(x0, 1.5, 1.0),
                Vec3::new(x0 + 1.0, 1.5, 1.0),
            ],
            [
                Vec2::new(0.0, 1.0),
                Vec2::new(1.0, 1.0),
                Vec2::new(1.0, -0.5),
                Vec2::new(0.0, -0.5),
            ],
            Vec3::NEG_Z,
            Vec3::ONE,
            layer::WALL,
        );
    }

    // The model, turned on the spot.
    let turn = Mat3::from_rotation_y(-spin_degrees.to_radians());
    let model_mesh = models::build(model);
    let base = mesh.vertices.len() as u32;
    mesh.vertices.extend(model_mesh.vertices.iter().map(|v| {
        let mut v = *v;
        v.position = (turn * Vec3::from(v.position)).to_array();
        v.normal = (turn * Vec3::from(v.normal)).to_array();
        v
    }));
    mesh.indices
        .extend(model_mesh.indices.iter().map(|i| i + base));

    // Models face -Z, so stand on that side and look back along +Z. Small
    // things get a closer look.
    let distance = match model {
        Model::Sword | Model::Chest => 1.1,
        Model::Brute | Model::Lord => 2.3,
        _ => 1.8,
    };
    let eye = Vec3::new(0.0, EYE_HEIGHT, -distance);
    let frame = FrameParams {
        camera: Camera {
            position: eye,
            yaw: std::f32::consts::PI,
            pitch: 0.0,
            ..Default::default()
        },
        lighting: Lighting {
            light_pos: eye + Vec3::new(0.18, -0.12, 0.12),
            light_radius: 8.0,
            light_color: Vec3::new(1.0, 0.62, 0.32) * 3.4,
            ambient: Vec3::new(0.012, 0.011, 0.014),
            fog_color: Vec3::ZERO,
            fog_start: 1.5,
            fog_end: 9.0,
        },
    };
    (mesh, frame)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stage_holds_the_set_and_the_model() {
        for m in Model::ALL {
            let (mesh, frame) = stage(m, 30.0);
            let set_quads = 16 + 4;
            assert_eq!(mesh.quad_count(), set_quads + models::build(m).quad_count());
            let n = mesh.vertices.len() as u32;
            assert!(mesh.indices.iter().all(|&i| i < n));
            // The camera looks towards the model at the origin.
            assert!(frame.camera.forward().dot(-frame.camera.position) > 0.0);
        }
    }
}
