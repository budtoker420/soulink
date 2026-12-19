//! Renders the 2D overlay over a simple lit wall, offscreen, to a PNG.
//!
//! `cargo run -p engine --example ui_demo -- target/shots/ui_demo.png`
//!
//! Shows the whole font at scales 1 to 3, easily confused glyphs side by side,
//! a sample HUD, translucent rects over colour bars and texture-array images.

use std::{path::PathBuf, process::ExitCode};

use anyhow::{Context, Result};
use engine::{
    Camera, Color, FrameParams, Gpu, Image, Lighting, MeshData, Renderer, Ui,
    glam::{Vec2, Vec3},
    offscreen,
};

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 720;

const BONE: Color = Color::rgb8(222, 210, 180);
const BLOOD: Color = Color::rgb8(150, 20, 20);
const GOLD: Color = Color::rgb8(230, 180, 60);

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
        .map_or_else(|| PathBuf::from("target/ui_demo.png"), PathBuf::from);
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    }

    let gpu = Gpu::new(Gpu::new_instance(), None)?;
    let mut renderer = Renderer::new(&gpu, offscreen::OFFSCREEN_FORMAT);
    renderer.set_texture_layers(&gpu, &textures());
    renderer.add_static_mesh(&gpu, &wall());

    let mut ui = Ui::new(WIDTH, HEIGHT);
    draw_overlay(&mut ui);

    let image =
        offscreen::render_to_image_with_ui(&gpu, &mut renderer, WIDTH, HEIGHT, &frame(), &ui)?;
    image
        .save_png(&path)
        .with_context(|| format!("saving {}", path.display()))?;
    println!(
        "wrote {} ({WIDTH}x{HEIGHT}, {} quads, {})",
        path.display(),
        ui.quad_count(),
        gpu.backend_name()
    );
    Ok(())
}

/// Layer 0: stone blocks for the wall. Layers 1 and 2: icons with transparent
/// backgrounds (a potion and a sword) to show images in the overlay.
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
    let potion = Image::from_fn(32, 32, |x, y| {
        let (dx, dy) = (x as f32 - 15.5, y as f32 - 19.5);
        let body = dx * dx + dy * dy < 81.0;
        let neck = (13..19).contains(&x) && (4..12).contains(&y);
        let cork = (12..20).contains(&x) && (2..5).contains(&y);
        if cork {
            [140, 90, 50, 255]
        } else if body && y > 15 {
            [200, 30, 40, 255]
        } else if body || neck {
            [170, 200, 220, 140]
        } else {
            [0, 0, 0, 0]
        }
    });
    let sword = Image::from_fn(32, 32, |x, y| {
        let (x, y) = (x as i32, y as i32);
        let on_blade = (x - (31 - y)).abs() <= 1 && y < 22;
        // Across the blade where it meets the grip, at (9, 22).
        let guard = (x - y + 13).abs() <= 1 && (5..=13).contains(&x);
        let grip = (x - (31 - y)).abs() <= 1 && y >= 24;
        if guard {
            [200, 170, 60, 255]
        } else if grip {
            [90, 60, 40, 255]
        } else if on_blade {
            [210, 215, 225, 255]
        } else {
            [0, 0, 0, 0]
        }
    });
    vec![stone, potion, sword]
}

/// A wide stone wall three metres ahead and a floor in front of it.
fn wall() -> MeshData {
    let mut m = MeshData::default();
    m.push_quad(
        [
            Vec3::new(-6.0, -1.0, -3.0),
            Vec3::new(6.0, -1.0, -3.0),
            Vec3::new(6.0, 3.0, -3.0),
            Vec3::new(-6.0, 3.0, -3.0),
        ],
        [
            Vec2::new(0.0, 4.0),
            Vec2::new(12.0, 4.0),
            Vec2::new(12.0, 0.0),
            Vec2::new(0.0, 0.0),
        ],
        Vec3::Z,
        Vec3::ONE,
        0,
    );
    m.push_quad(
        [
            Vec3::new(-6.0, -1.0, 1.0),
            Vec3::new(6.0, -1.0, 1.0),
            Vec3::new(6.0, -1.0, -3.0),
            Vec3::new(-6.0, -1.0, -3.0),
        ],
        [
            Vec2::new(0.0, 4.0),
            Vec2::new(12.0, 4.0),
            Vec2::new(12.0, 0.0),
            Vec2::new(0.0, 0.0),
        ],
        Vec3::Y,
        Vec3::splat(0.7),
        0,
    );
    m
}

fn frame() -> FrameParams {
    FrameParams {
        camera: Camera {
            position: Vec3::new(0.0, 0.6, 0.0),
            ..Default::default()
        },
        lighting: Lighting {
            light_pos: Vec3::new(0.0, 0.8, -0.5),
            light_radius: 12.0,
            light_color: Vec3::new(14.0, 10.0, 6.0),
            ambient: Vec3::splat(0.06),
            fog_color: Vec3::new(0.01, 0.01, 0.015),
            fog_start: 6.0,
            fog_end: 18.0,
            actors: engine::ActorFill::NONE,
            sky: None,
        },
    }
}

fn draw_overlay(ui: &mut Ui) {
    // A faint red wash over everything, like the tail of a damage flash.
    ui.fill_screen(BLOOD.with_alpha(0.12));

    // Font sheet on a half-transparent black panel.
    ui.rect(10.0, 10.0, 640.0, 300.0, Color::BLACK.with_alpha(0.6));
    ui.rect_outline(10.0, 10.0, 640.0, 300.0, 2.0, BONE.with_alpha(0.5));
    let charset = (32u8..=126).map(char::from).collect::<String>();
    let charset = format!(
        "{}\n{}\n{}",
        &charset[..32],
        &charset[32..64],
        &charset[64..]
    );
    ui.text(20.0, 20.0, 1, Color::WHITE, &charset);
    ui.text(20.0, 60.0, 2, Color::WHITE, &charset);
    ui.text(20.0, 134.0, 3, Color::WHITE, &charset);
    ui.text(20.0, 240.0, 3, GOLD, "0O 1lI| 5S 8B 2Z 6b 9g");
    ui.text(
        20.0,
        276.0,
        2,
        BONE,
        "Unknown: \u{e9}\u{20ac}\tend.  Done; ok? \"x\" 'y'",
    );

    // Opaque colour bars, the lower half under 50% black, the right third
    // under a translucent white outline.
    let bars = [
        Color::WHITE,
        Color::rgb8(255, 0, 0),
        Color::rgb8(0, 255, 0),
        Color::rgb8(0, 0, 255),
        Color::rgb8(255, 255, 0),
        Color::rgb8(128, 128, 128),
    ];
    for (i, c) in bars.into_iter().enumerate() {
        ui.rect(700.0 + i as f32 * 50.0, 80.0, 50.0, 200.0, c);
    }
    ui.rect(700.0, 180.0, 300.0, 100.0, Color::BLACK.with_alpha(0.5));
    ui.rect_outline(690.0, 70.0, 320.0, 220.0, 6.0, Color::WHITE.with_alpha(0.5));
    ui.text_centered(850.0, 296.0, 2, BONE, "50% black over bars");

    // Icons from the texture array, framed.
    for (i, layer) in [1u32, 2, 0].into_iter().enumerate() {
        let x = 1060.0 + i as f32 * 72.0;
        ui.rect(x, 80.0, 64.0, 64.0, Color::rgb8(30, 26, 24));
        ui.image(x, 80.0, 64.0, 64.0, layer, Color::WHITE);
        ui.rect_outline(x - 2.0, 78.0, 68.0, 68.0, 2.0, BONE);
    }
    ui.text_centered(1162.0, 156.0, 2, BONE, "Icons");

    // HUD: floor label top-right.
    ui.text_right(1270.0, 14.0, 2, BONE, "Layer 1  Floor 2");

    // HUD: health bar bottom-left.
    let (hp, max_hp) = (72.0_f32, 100.0_f32);
    let (bx, by, bw, bh) = (20.0, 660.0, 300.0, 36.0);
    ui.text(bx, by - 26.0, 2, BONE, "Health");
    ui.rect(bx, by, bw, bh, Color::rgb8(30, 8, 8));
    ui.rect(
        bx + 3.0,
        by + 3.0,
        (bw - 6.0) * hp / max_hp,
        bh - 6.0,
        BLOOD,
    );
    ui.rect_outline(bx, by, bw, bh, 3.0, BONE);
    let label = format!("{hp}/{max_hp}");
    let (_, th) = Ui::text_size(2, &label);
    ui.text_centered(
        bx + bw / 2.0,
        by + (bh - th as f32) / 2.0,
        2,
        Color::WHITE,
        &label,
    );

    // Prompt, centred near the bottom.
    ui.text_centered(640.0, 600.0, 3, Color::WHITE, "Press E to descend");
    ui.text_right(
        1270.0,
        690.0,
        1,
        BONE.with_alpha(0.7),
        "ui_demo - scale 1, right-aligned",
    );
}
