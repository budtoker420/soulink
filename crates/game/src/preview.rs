//! A bare stage for looking at one model in a screenshot.

use engine::{
    Camera, FrameParams, Lighting, MeshData,
    glam::{Mat3, Vec2, Vec3},
};

use crate::{
    actors,
    anim::{self, Pose},
    hook,
    items::WeaponKind,
    models::{self, Model},
    player::EYE_HEIGHT,
    textures::layer,
    torches, world,
};

/// Models only ever drawn glowing (unlit).
fn glowing(model: Model) -> bool {
    matches!(
        model,
        Model::Bolt
            | Model::Fire(_)
            | Model::Glint
            | Model::Gem
            | Model::FocusEyes
            | Model::WaystoneRune
            | Model::PortalVeil
            | Model::Embers
            | Model::LanternGlass
    )
}

/// How many times its own colour what glows on a creature is painted here,
/// where one torch lights the whole stage and nothing can be drawn unlit
/// beside what is not.
const GLOW_SHOWN: f32 = 2.5;

/// What the stage shows for `model` (its elite version if `elite` and it
/// has one). The chest is shown whole: `chest` with its lid shut,
/// `chest-lid` with the lid thrown open. A creature can be shown in a
/// `pose` rather than as it was modelled, and carrying the weapon `wield`
/// if it is a kind that uses them (then a pose is needed to put it in the
/// hand; without one it is left out).
pub fn shown(
    model: Model,
    elite: bool,
    pose: Option<&Pose>,
    wield: Option<WeaponKind>,
) -> MeshData {
    if let (Some(pose), Some(joints)) = (pose, models::joints(model))
        && let Some(parts) = models::build_parts(model, elite)
    {
        let mut mesh = MeshData::default();
        let mut add = |part: &MeshData, at: engine::glam::Mat4| {
            let base = mesh.vertices.len() as u32;
            mesh.vertices.extend(part.vertices.iter().map(|v| {
                let mut v = *v;
                v.position = at.transform_point3(Vec3::from(v.position)).to_array();
                v.normal = at
                    .transform_vector3(Vec3::from(v.normal))
                    .normalize()
                    .to_array();
                v
            }));
            mesh.indices.extend(part.indices.iter().map(|i| i + base));
        };
        let transforms = anim::part_transforms(&joints, pose);
        for (part, at) in parts.iter().zip(transforms) {
            add(part, at);
        }
        // What glows on it, bright enough on this lit stage to pass for it:
        // on a bloat, nothing until it swells.
        let glow = (model != Model::Bloat || pose.swell > 0.5).then(|| models::build_glow(model));
        for (part, at) in glow.flatten().iter().flatten().zip(transforms) {
            let mut lit = part.clone();
            for v in &mut lit.vertices {
                v.tint = v.tint.map(|c| c * GLOW_SHOWN);
            }
            add(&lit, at);
        }
        let held = wield.and_then(|weapon| {
            let (part, grip) = anim::held(anim::kind_of(model)?, weapon)?;
            Some((actors::held_model(weapon), transforms[part] * grip))
        });
        if let Some((weapon, at)) = held {
            add(&models::build(weapon), at);
        }
        if model == Model::Gaoler {
            let irons = hook::on_stage(&transforms, 1.0);
            add(&models::build(Model::GaolerHook), irons.hook);
            let run = models::build(Model::GaolerChain);
            for at in irons.runs {
                add(&run, at);
            }
        }
        return mesh;
    }
    let open = match model {
        Model::Chest => 0.0,
        Model::ChestLid => 1.0,
        _ => {
            return elite
                .then(|| models::build_elite(model))
                .flatten()
                .unwrap_or_else(|| models::build(model));
        }
    };
    let mut mesh = models::build(Model::Chest);
    let lid = models::build(Model::ChestLid);
    let pose = actors::lid_pose(open);
    let base = mesh.vertices.len() as u32;
    mesh.vertices.extend(lid.vertices.iter().map(|v| {
        let mut v = *v;
        v.position = pose.transform_point3(Vec3::from(v.position)).to_array();
        v.normal = pose
            .transform_vector3(Vec3::from(v.normal))
            .normalize()
            .to_array();
        v
    }));
    mesh.indices.extend(lid.indices.iter().map(|i| i + base));
    mesh
}

/// The model (as [`shown`]) on a patch of floor in front of a wall, turned
/// `spin_degrees` to its right, and a camera at the player's eye height
/// facing its front: looking down at it, for loot lying on the floor.
pub fn stage(
    model: Model,
    elite: bool,
    spin_degrees: f32,
    pose: Option<&Pose>,
    wield: Option<WeaponKind>,
) -> (MeshData, FrameParams) {
    let mut mesh = MeshData::default();
    // Glowing models are shown unlit (see below), so their set is darkened
    // to the dim stone they would be seen against.
    let set_tint = if glowing(model) {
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
        m if let Some(weapon) = WeaponKind::of_model(m) => (weapon.def().preview, true),
        Model::Chest | Model::ChestLid => (1.1, false),
        Model::Gem => (0.15, true),
        Model::FocusEyes | Model::WaystoneRune => (0.3, true),
        Model::Glint => (0.35, true),
        Model::Fleck | Model::Stain(_) => (1.8, true),
        Model::Arm(form, _) | Model::ArmGlow(form, _) => (form.kind().def().preview, true),
        m if m.is_ground_item() => (0.5, false),
        Model::Brute
        | Model::Lord
        | Model::TombGuardian
        | Model::BoneAbbot
        | Model::Broodmother
        | Model::CaveTroll => (2.3, false),
        Model::CinderDrake => (2.6, false),
        // A torch to carry is seen as it is held, at arm's length, unlit.
        Model::HandTorch => (0.6, true),
        Model::Arrow | Model::Flintlock => (0.6, true),
        Model::Bolt => (0.5, true),
        // A torch is seen on a wall, a little above the eyes.
        Model::Sconce | Model::SconceOut => (0.9, false),
        Model::Fire(_) => (0.5, true),
        Model::GaolerHook | Model::GaolerChain => (0.6, true),
        Model::Embers => (0.8, false),
        Model::Portal | Model::PortalVeil | Model::Stall => (2.2, false),
        Model::Coffer | Model::Reliquary | Model::Altar => (1.1, false),
        Model::Showcase => (1.5, false),
        _ => (1.8, false),
    };
    let model_mesh = shown(model, elite, pose, wield);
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
    // The game's cold ambient and murky fog, and a wall torch: in play
    // nothing else lights the dungeon, so every model stands as if a step or
    // so from one, the light it is mostly seen by. Most stand off from the
    // camera, so the torch hangs up and to the right of it. A floating model
    // (a weapon or missile) is right in front of the eyes, as a weapon in the
    // hand is, so the torch hangs as high as ever on a wall to the right of
    // the model and a little nearer the camera: about a step and a half
    // away, so the face turned to the camera is lit, the right side brighter
    // and the left falls into shadow.
    let light_pos = if floating {
        Vec3::new(1.1, EYE_HEIGHT + 0.55, -0.7)
    } else {
        eye + Vec3::new(0.9, 0.55, 0.3)
    };
    let (light_color, light_radius) = (
        torches::TORCH_LIGHT * torches::TORCH_INTENSITY,
        torches::TORCH_RADIUS,
    );
    let torch = Lighting {
        light_pos,
        light_radius,
        light_color,
        ambient: world::AMBIENT,
        fog_color: world::FOG_COLOR,
        fog_start: world::FOG_START,
        fog_end: world::FOG_END,
        actors: engine::ActorFill::NONE,
        sky: None,
    };
    // Glowing models are drawn unlit: full ambient and no torch shows them
    // as they will look.
    let lighting = if glowing(model) {
        Lighting {
            light_color: Vec3::ZERO,
            ambient: Vec3::ONE,
            ..torch
        }
    } else {
        torch
    };
    // Loot on the floor is looked down at, as the player sees it at their
    // feet.
    let pitch = if model.is_ground_item() {
        -(EYE_HEIGHT - 0.06).atan2(distance)
    } else {
        0.0
    };
    let frame = FrameParams {
        camera: Camera {
            position: eye,
            yaw: std::f32::consts::PI,
            pitch,
            ..Default::default()
        },
        lighting,
    };
    (mesh, frame)
}

/// How many vertices of a [`stage`]'s mesh are its set (16 floor quads and
/// 4 of wall); the model's follow.
const SET_VERTICES: usize = 4 * (16 + 4);

/// Moves `camera` in on the model of a [`stage`]'s `mesh`, along the way it
/// already looks: with `zoom` 1 the whole model just fills a picture of
/// this `aspect`, with 2 half of it, and so on. `aim` is the height on the
/// model that ends up in the middle, 0 its foot and 1 its top. The light
/// stays where the stage put it.
pub fn move_in(mesh: &MeshData, camera: &mut Camera, aspect: f32, zoom: f32, aim: f32) {
    let (lo, hi) = mesh.vertices[SET_VERTICES..].iter().fold(
        (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
        |(lo, hi), v| (lo.min(v.position.into()), hi.max(v.position.into())),
    );
    let size = hi - lo;
    let target = Vec3::new(
        (lo.x + hi.x) / 2.0,
        lo.y + aim.clamp(0.0, 1.0) * size.y,
        (lo.z + hi.z) / 2.0,
    );
    // Far enough to take in its height, and its width (it may be turned,
    // so the wider of X and Z) across the picture.
    let across = size.x.max(size.z);
    let extent = size.y.max(across / aspect).max(0.02);
    let fit = 1.1 * (extent / 2.0) / (camera.fov_y / 2.0).tan() + across / 2.0;
    let distance = (fit / zoom.max(0.01)).max(camera.near * 2.5);
    camera.position = target - camera.forward() * distance;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moving_in_frames_the_model() {
        let aspect = 16.0 / 9.0;
        for m in Model::ALL {
            let (mesh, mut frame) = stage(m, false, 30.0, None, None);
            let before = frame.camera;
            move_in(&mesh, &mut frame.camera, aspect, 1.0, 0.5);
            // It looks the same way, and every vertex of the model is in
            // the picture.
            assert_eq!(frame.camera.forward(), before.forward());
            let view = frame.camera.view_proj(aspect);
            let model = &mesh.vertices[SET_VERTICES..];
            assert_eq!(model.len(), shown(m, false, None, None).vertices.len());
            for v in model {
                let p = view.project_point3(Vec3::from(v.position));
                assert!(p.x.abs() <= 1.0 && p.y.abs() <= 1.0, "{}: {p}", m.name());
            }
            // Closer still with more zoom, and the aim sets what is centred.
            let whole = frame.camera.position;
            move_in(&mesh, &mut frame.camera, aspect, 3.0, 1.0);
            let top = model.iter().map(|v| v.position[1]).fold(f32::MIN, f32::max);
            let ahead = frame.camera.position + frame.camera.forward();
            assert!(frame.camera.forward().y.abs() > 0.01 || (ahead.y - top).abs() < 1e-4);
            let centre = Vec3::new(0.0, top, 0.0);
            assert!(
                (frame.camera.position - centre).length() <= (whole - centre).length() + 0.5,
                "{}",
                m.name()
            );
        }
    }

    #[test]
    fn stage_holds_the_set_and_the_model() {
        for m in Model::ALL {
            let (mesh, frame) = stage(m, false, 30.0, None, None);
            let set_quads = 16 + 4;
            assert_eq!(
                mesh.quad_count(),
                set_quads + shown(m, false, None, None).quad_count()
            );
            if let Some(elite) = models::build_elite(m) {
                let (mesh, _) = stage(m, true, 30.0, None, None);
                assert_eq!(mesh.quad_count(), set_quads + elite.quad_count());
            }
            let n = mesh.vertices.len() as u32;
            assert!(mesh.indices.iter().all(|&i| i < n));
            // The camera looks towards the model at the origin.
            assert!(frame.camera.forward().dot(-frame.camera.position) > 0.0);
        }
    }

    #[test]
    fn loot_on_the_floor_is_in_view() {
        for m in Model::GROUND_ITEMS {
            let (_, frame) = stage(m, false, 0.0, None, None);
            let p = frame
                .camera
                .view_proj(16.0 / 9.0)
                .project_point3(Vec3::ZERO);
            assert!(p.x.abs() < 0.2 && p.y.abs() < 0.5, "{}: {p}", m.name());
        }
    }

    #[test]
    fn the_chest_is_shown_whole_shut_or_open() {
        let height = |m| {
            shown(m, false, None, None)
                .vertices
                .iter()
                .map(|v| v.position[1])
                .fold(0.0, f32::max)
        };
        // Shut, as tall as the lid; open, the lid stands up over the body.
        assert!((height(Model::Chest) - 0.397).abs() < 1e-3);
        assert!(height(Model::ChestLid) > 0.55);
    }

    #[test]
    fn floating_models_are_lit_by_a_wall_torch() {
        let floating = [
            Model::Sword,
            Model::Axe,
            Model::Mace,
            Model::Greataxe,
            Model::Bow,
            Model::Staff,
            Model::Wand,
            Model::HandTorch,
            Model::Arrow,
        ];
        for m in floating {
            let (_, frame) = stage(m, false, 30.0, None, None);
            let light = frame.lighting;
            // The torch's own colour, strength and reach: no light is
            // carried by the player any more.
            assert_eq!(
                light.light_color,
                torches::TORCH_LIGHT * torches::TORCH_INTENSITY,
                "{}",
                m.name()
            );
            assert_eq!(light.light_radius, torches::TORCH_RADIUS, "{}", m.name());
            assert_eq!(light.ambient, world::AMBIENT, "{}", m.name());
            // From a wall off to one side, not from the camera, and near
            // enough to the model (centred at eye height) to reach it well.
            let model = Vec3::new(0.0, EYE_HEIGHT, 0.0);
            let from_camera = light.light_pos - frame.camera.position;
            assert!(from_camera.length() > 0.5, "{}", m.name());
            let reach = (light.light_pos - model).length();
            assert!(reach < light.light_radius / 2.0, "{}", m.name());
            assert!(light.light_pos.x.abs() > 0.5, "{}", m.name());
        }
    }
}
