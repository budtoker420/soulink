//! Renders moving mesh instances offscreen to two PNGs: a stone room with
//! crates at various positions, rotations, scales and tints (one partly behind
//! a wall, some far into the fog, one mirrored, one stretched), a sword held
//! in the lower right of the view, and overlay text over everything. The
//! other images move and turn the camera, to show the sword stays fixed to
//! the view and is never hidden by the world.
//!
//! `cargo run -p engine --example scene_demo -- target/shots/scene_demo.png`
//! writes that file, plus `scene_demo_turned.png` (camera moved and turned:
//! the crates move, the sword does not) and `scene_demo_wall.png` (up against
//! a wall the sword would poke through) next to it.

use std::{path::PathBuf, process::ExitCode};

use anyhow::{Context, Result, ensure};
use engine::{
    Camera, Color, FrameParams, Gpu, Image, Lighting, MeshData, MeshId, Renderer, Scene, Ui,
    glam::{EulerRot, Mat4, Quat, Vec2, Vec3},
    offscreen,
};

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 720;

const STONE: u32 = 0;
const PLANKS: u32 = 1;
const WHITE: u32 = 2;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let path = std::env::args()
        .nth(1)
        .map_or_else(|| PathBuf::from("target/scene_demo.png"), PathBuf::from);
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    }
    let stem = path
        .file_stem()
        .map_or("scene_demo".into(), |s| s.to_string_lossy());
    let shots = [
        (View::Main, path.clone()),
        (
            View::Turned,
            path.with_file_name(format!("{stem}_turned.png")),
        ),
        (View::Wall, path.with_file_name(format!("{stem}_wall.png"))),
    ];

    let gpu = Gpu::new(Gpu::new_instance(), None)?;
    let mut renderer = Renderer::new(&gpu, offscreen::OFFSCREEN_FORMAT);
    renderer.set_texture_layers(&gpu, &textures());
    renderer.add_static_mesh(&gpu, &room());

    // Ids from before a clear must be ignored, not drawn or panicked on.
    let stale = renderer.add_mesh(&gpu, &crate_mesh());
    renderer.clear_dynamic_meshes();
    let crate_id = renderer.add_mesh(&gpu, &crate_mesh());
    let sword_id = renderer.add_mesh(&gpu, &sword_mesh());
    let empty_id = renderer.add_mesh(&gpu, &MeshData::default());

    // An empty scene must give exactly the frame render_with_ui gives.
    let mut ui = Ui::new(WIDTH, HEIGHT);
    overlay(&mut ui, "empty scene");
    let plain = offscreen::render_to_image_with_ui(
        &gpu,
        &mut renderer,
        WIDTH,
        HEIGHT,
        &frame(View::Main),
        &ui,
    )?;
    let via_scene = offscreen::render_to_image_scene(
        &gpu,
        &mut renderer,
        WIDTH,
        HEIGHT,
        &frame(View::Main),
        &Scene::new(),
        &ui,
    )?;
    ensure!(
        plain.pixels == via_scene.pixels,
        "an empty scene changed the frame"
    );

    let mut scene = Scene::new();
    fill_scene(&mut scene, crate_id, sword_id);
    // None of these may panic or draw anything.
    scene.draw(stale, Mat4::IDENTITY, Vec3::ONE);
    scene.draw(empty_id, Mat4::IDENTITY, Vec3::ONE);
    scene.draw(MeshId::INVALID, Mat4::IDENTITY, Vec3::ONE);
    scene.draw(crate_id, Mat4::from_scale(Vec3::splat(f32::NAN)), Vec3::ONE);
    scene.draw_held(sword_id, Mat4::IDENTITY, Vec3::splat(f32::NAN));

    for (view, out) in &shots {
        let mut ui = Ui::new(WIDTH, HEIGHT);
        overlay(&mut ui, view.label());
        let image = offscreen::render_to_image_scene(
            &gpu,
            &mut renderer,
            WIDTH,
            HEIGHT,
            &frame(*view),
            &scene,
            &ui,
        )?;
        image
            .save_png(out)
            .with_context(|| format!("saving {}", out.display()))?;
        println!(
            "wrote {} ({WIDTH}x{HEIGHT}, {} instances, {})",
            out.display(),
            scene.len(),
            gpu.backend_name()
        );
    }
    Ok(())
}

/// Where the held sword sits, in view space: hilt low and to the right,
/// blade tilted forward and leaning left, its flat turned a little to the eye.
fn sword_transform() -> Mat4 {
    Mat4::from_translation(Vec3::new(0.32, -0.34, -0.55))
        * Mat4::from_rotation_z(18f32.to_radians())
        * Mat4::from_rotation_x(-55f32.to_radians())
        * Mat4::from_rotation_y(35f32.to_radians())
}

fn fill_scene(scene: &mut Scene, crate_id: MeshId, sword_id: MeshId) {
    let place = |pos: Vec3, yaw_deg: f32, scale: Vec3| {
        Mat4::from_scale_rotation_translation(
            scale,
            Quat::from_rotation_y(yaw_deg.to_radians()),
            pos,
        )
    };
    // Near, plain, turned 30 degrees.
    scene.draw(
        crate_id,
        place(Vec3::new(-1.6, 0.4, 1.2), 30.0, Vec3::splat(0.8)),
        Vec3::ONE,
    );
    // Small, tumbling in the air, tinted red.
    scene.draw(
        crate_id,
        Mat4::from_scale_rotation_translation(
            Vec3::splat(0.5),
            Quat::from_euler(EulerRot::YXZ, 0.6, 0.7, 0.4),
            Vec3::new(1.2, 1.1, 0.6),
        ),
        Vec3::new(1.0, 0.35, 0.3),
    );
    // Stretched into a tall pillar (non-uniform scale), tinted green.
    scene.draw(
        crate_id,
        place(Vec3::new(-2.6, 1.0, -2.0), 45.0, Vec3::new(0.5, 2.0, 0.5)),
        Vec3::new(0.5, 1.0, 0.5),
    );
    // Mirrored (negative x scale): must look like any other crate.
    scene.draw(
        crate_id,
        place(Vec3::new(2.6, 0.35, -0.5), -20.0, Vec3::new(-0.7, 0.7, 0.7)),
        Vec3::ONE,
    );
    // Half behind the partition wall (which spans x 0.5..4 at z -2).
    scene.draw(
        crate_id,
        place(Vec3::new(0.5, 0.5, -3.5), 0.0, Vec3::ONE),
        Vec3::new(0.5, 0.6, 1.0),
    );
    // Further and further into the fog.
    for (i, z) in [-7.0f32, -11.0, -15.0, -19.0].into_iter().enumerate() {
        let x = if i % 2 == 0 { -1.2 } else { 1.4 };
        scene.draw(
            crate_id,
            place(Vec3::new(x, 0.5, z), i as f32 * 25.0, Vec3::ONE),
            Vec3::ONE,
        );
    }
    // A row of small crates along the left wall, tints over 1 brighten.
    for i in 0..24 {
        let z = 3.0 - i as f32 * 0.9;
        let tint = Vec3::new(1.0 + 0.1 * (i % 4) as f32, 0.9, 0.7);
        scene.draw(
            crate_id,
            place(Vec3::new(-3.7, 0.15, z), i as f32 * 17.0, Vec3::splat(0.3)),
            tint,
        );
    }
    scene.draw_held(sword_id, sword_transform(), Vec3::ONE);
}

#[derive(Debug, Clone, Copy)]
enum View {
    Main,
    /// Moved right and turned left: the crates shift, the sword stays.
    Turned,
    /// 0.8 from the right wall, looking at it: the blade reaches past it.
    Wall,
}

impl View {
    fn label(self) -> &'static str {
        match self {
            View::Main => "scene demo",
            View::Turned => "moved and turned left",
            View::Wall => "up against the wall",
        }
    }
}

fn frame(view: View) -> FrameParams {
    let camera = match view {
        View::Main => Camera {
            position: Vec3::new(0.0, 1.2, 4.0),
            pitch: -8f32.to_radians(),
            ..Default::default()
        },
        View::Turned => Camera {
            position: Vec3::new(2.6, 1.2, 3.0),
            yaw: -22f32.to_radians(),
            pitch: -14f32.to_radians(),
            ..Default::default()
        },
        View::Wall => Camera {
            position: Vec3::new(3.2, 1.1, -0.5),
            yaw: 80f32.to_radians(),
            pitch: -5f32.to_radians(),
            ..Default::default()
        },
    };
    // The torch is in the left hand, up and to the left of the eye.
    let torch = camera.position - camera.right() * 0.45 + Vec3::Y * 0.15;
    FrameParams {
        camera,
        lighting: Lighting {
            light_pos: torch,
            light_radius: 12.0,
            light_color: Vec3::new(14.0, 10.0, 6.0),
            ambient: Vec3::splat(0.05),
            fog_color: Vec3::new(0.01, 0.01, 0.015),
            fog_start: 4.0,
            fog_end: 18.0,
        },
    }
}

fn overlay(ui: &mut Ui, label: &str) {
    ui.text(20.0, 20.0, 3, Color::WHITE, label);
    // Over the sword, to show the overlay is drawn last.
    ui.rect(820.0, 560.0, 440.0, 44.0, Color::BLACK.with_alpha(0.5));
    ui.text(836.0, 570.0, 3, Color::rgb8(230, 180, 60), "OVERLAY ON TOP");
}

/// Stone blocks, wooden planks with a dark frame, plain white.
fn textures() -> Vec<Image> {
    let stone = Image::from_fn(32, 32, |x, y| {
        let row = y / 8;
        let shift = if row % 2 == 0 { 0 } else { 8 };
        let mortar = y % 8 == 7 || (x + shift) % 16 == 15;
        let n = ((x * 7 + y * 13) ^ (x * y)) % 9;
        if mortar {
            [40, 36, 34, 255]
        } else {
            let v = 120 + n as u8 * 4;
            [v, v - 8, v - 18, 255]
        }
    });
    let planks = Image::from_fn(32, 32, |x, y| {
        let frame = !(3..29).contains(&x) || !(3..29).contains(&y);
        let diagonal = (x as i32 - y as i32).abs() <= 2;
        let seam = y % 8 == 0;
        if frame || diagonal {
            [70, 45, 25, 255]
        } else if seam {
            [90, 60, 35, 255]
        } else {
            let n = ((x * 5 + y * 3) ^ (x * 11)) % 7;
            [150 + n as u8 * 4, 105 + n as u8 * 3, 60, 255]
        }
    });
    let white = Image::new(32, 32, [255; 4]);
    vec![stone, planks, white]
}

/// Adds an axis-aligned box from `min` to `max`, faces wound
/// counter-clockwise seen from outside.
fn push_box(m: &mut MeshData, min: Vec3, max: Vec3, tint: Vec3, layer: u32) {
    let c = (min + max) * 0.5;
    let h = (max - min) * 0.5;
    // (normal, u, v) with u x v = normal.
    let faces = [
        (Vec3::X, Vec3::NEG_Z, Vec3::Y),
        (Vec3::NEG_X, Vec3::Z, Vec3::Y),
        (Vec3::Y, Vec3::X, Vec3::NEG_Z),
        (Vec3::NEG_Y, Vec3::X, Vec3::Z),
        (Vec3::Z, Vec3::X, Vec3::Y),
        (Vec3::NEG_Z, Vec3::NEG_X, Vec3::Y),
    ];
    for (n, u, v) in faces {
        let centre = c + n * h;
        let (u, v) = (u * h, v * h);
        m.push_quad(
            [
                centre - u - v,
                centre + u - v,
                centre + u + v,
                centre - u + v,
            ],
            [
                Vec2::new(0.0, 1.0),
                Vec2::new(1.0, 1.0),
                Vec2::new(1.0, 0.0),
                Vec2::new(0.0, 0.0),
            ],
            n,
            tint,
            layer,
        );
    }
}

/// A unit crate centred on the origin.
fn crate_mesh() -> MeshData {
    let mut m = MeshData::default();
    push_box(
        &mut m,
        Vec3::splat(-0.5),
        Vec3::splat(0.5),
        Vec3::ONE,
        PLANKS,
    );
    m
}

/// A sword along +Y with the hilt at the origin: grip, guard, blade.
fn sword_mesh() -> MeshData {
    let mut m = MeshData::default();
    let steel = Vec3::new(0.32, 0.34, 0.38);
    let gold = Vec3::new(0.45, 0.3, 0.08);
    let leather = Vec3::new(0.15, 0.08, 0.04);
    push_box(
        &mut m,
        Vec3::new(-0.018, -0.14, -0.018),
        Vec3::new(0.018, 0.0, 0.018),
        leather,
        WHITE,
    );
    push_box(
        &mut m,
        Vec3::new(-0.11, 0.0, -0.025),
        Vec3::new(0.11, 0.035, 0.025),
        gold,
        WHITE,
    );
    push_box(
        &mut m,
        Vec3::new(-0.035, 0.035, -0.008),
        Vec3::new(0.035, 0.62, 0.008),
        steel,
        WHITE,
    );
    m
}

/// Floor, two side walls, a far wall deep in the fog, a ceiling, and a
/// partition wall from x 0.5 to 4 at z -2 that faces the camera.
fn room() -> MeshData {
    let mut m = MeshData::default();
    let (x0, x1, z0, z1, top) = (-4.0f32, 4.0f32, -22.0f32, 6.0f32, 3.0f32);
    let uv = |w: f32, h: f32| {
        [
            Vec2::new(0.0, h),
            Vec2::new(w, h),
            Vec2::new(w, 0.0),
            Vec2::new(0.0, 0.0),
        ]
    };
    let len = z1 - z0;
    // Floor, facing up.
    m.push_quad(
        [
            Vec3::new(x0, 0.0, z1),
            Vec3::new(x1, 0.0, z1),
            Vec3::new(x1, 0.0, z0),
            Vec3::new(x0, 0.0, z0),
        ],
        uv(x1 - x0, len),
        Vec3::Y,
        Vec3::splat(0.7),
        STONE,
    );
    // Ceiling, facing down.
    m.push_quad(
        [
            Vec3::new(x0, top, z0),
            Vec3::new(x1, top, z0),
            Vec3::new(x1, top, z1),
            Vec3::new(x0, top, z1),
        ],
        uv(x1 - x0, len),
        Vec3::NEG_Y,
        Vec3::splat(0.5),
        STONE,
    );
    // Left wall, facing +X.
    m.push_quad(
        [
            Vec3::new(x0, 0.0, z1),
            Vec3::new(x0, 0.0, z0),
            Vec3::new(x0, top, z0),
            Vec3::new(x0, top, z1),
        ],
        uv(len, top),
        Vec3::X,
        Vec3::ONE,
        STONE,
    );
    // Right wall, facing -X.
    m.push_quad(
        [
            Vec3::new(x1, 0.0, z0),
            Vec3::new(x1, 0.0, z1),
            Vec3::new(x1, top, z1),
            Vec3::new(x1, top, z0),
        ],
        uv(len, top),
        Vec3::NEG_X,
        Vec3::ONE,
        STONE,
    );
    // Far wall, facing +Z.
    m.push_quad(
        [
            Vec3::new(x0, 0.0, z0),
            Vec3::new(x1, 0.0, z0),
            Vec3::new(x1, top, z0),
            Vec3::new(x0, top, z0),
        ],
        uv(x1 - x0, top),
        Vec3::Z,
        Vec3::ONE,
        STONE,
    );
    // Partition, facing +Z (towards the camera), 2 high.
    m.push_quad(
        [
            Vec3::new(0.5, 0.0, -2.0),
            Vec3::new(x1, 0.0, -2.0),
            Vec3::new(x1, 2.0, -2.0),
            Vec3::new(0.5, 2.0, -2.0),
        ],
        uv(x1 - 0.5, 2.0),
        Vec3::Z,
        Vec3::ONE,
        STONE,
    );
    m
}
