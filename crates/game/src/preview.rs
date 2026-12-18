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
    // The bolt is shown unlit (see below), so its set is darkened to the
    // dim stone it would be seen against.
    let set_tint = if model == Model::Bolt {
        Vec3::splat(0.06)
    } else {
        Vec3::ONE
    };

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
                set_tint,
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
            set_tint,
            layer::WALL,
        );
    }

    // Models face -Z, so stand on that side and look back along +Z. Small
    // things get a closer look; weapons and missiles, which are never on
    // the floor, float at eye height with their middle in the centre of
    // the view.
    let (distance, floating) = match model {
        Model::Chest => (1.1, false),
        Model::Brute | Model::Lord => (2.3, false),
        Model::Sword | Model::Axe | Model::Mace => (0.75, true),
        Model::Greataxe | Model::Bow => (1.0, true),
        Model::Staff => (1.15, true),
        Model::Wand => (0.55, true),
        Model::Arrow => (0.6, true),
        Model::Bolt => (0.5, true),
        _ => (1.8, false),
    };
    let model_mesh = models::build(model);
    let lift = if floating {
        let (low, high) = model_mesh
            .vertices
            .iter()
            .map(|v| v.position[1])
            .fold((f32::MAX, f32::MIN), |(lo, hi), y| (lo.min(y), hi.max(y)));
        EYE_HEIGHT - (low + high) / 2.0
    } else {
        0.0
    };

    // The model, turned on the spot.
    let turn = Mat3::from_rotation_y(-spin_degrees.to_radians());
    let base = mesh.vertices.len() as u32;
    mesh.vertices.extend(model_mesh.vertices.iter().map(|v| {
        let mut v = *v;
        v.position = (turn * Vec3::from(v.position) + Vec3::Y * lift).to_array();
        v.normal = (turn * Vec3::from(v.normal)).to_array();
        v
    }));
    mesh.indices
        .extend(model_mesh.indices.iter().map(|i| i + base));

    let eye = Vec3::new(0.0, EYE_HEIGHT, -distance);
    // The torch is carried at the right hand. A held weapon sits about 0.45
    // in front of it and a little below, so floating models are lit from
    // there, as brightly as they will be in play.
    let light_pos = if floating {
        Vec3::new(-0.08, EYE_HEIGHT + 0.15, -0.42)
    } else {
        eye + Vec3::new(0.18, -0.12, 0.12)
    };
    let torch = Lighting {
        light_pos,
        light_radius: 8.0,
        light_color: Vec3::new(1.0, 0.62, 0.32) * 3.4,
        ambient: Vec3::new(0.012, 0.011, 0.014),
        fog_color: Vec3::ZERO,
        fog_start: 1.5,
        fog_end: 9.0,
    };
    // The bolt is drawn glowing, unlit: full ambient and no torch shows it
    // as it will look.
    let lighting = if model == Model::Bolt {
        Lighting {
            light_color: Vec3::ZERO,
            ambient: Vec3::ONE,
            ..torch
        }
    } else {
        torch
    };
    let frame = FrameParams {
        camera: Camera {
            position: eye,
            yaw: std::f32::consts::PI,
            pitch: 0.0,
            ..Default::default()
        },
        lighting,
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
