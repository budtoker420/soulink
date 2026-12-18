//! Rendering to an offscreen texture and reading the pixels back, so a frame
//! can be checked without a window or a person at the keyboard.

use std::{sync::mpsc, time::Duration};

use anyhow::{Context, Result, anyhow, ensure};

use crate::{
    gpu::Gpu, image::Image, renderer::FrameParams, renderer::Renderer, scene::Scene, ui::Ui,
};

/// Colour format used for offscreen frames. sRGB, so the bytes read back are
/// ready to write to a PNG as they are.
pub const OFFSCREEN_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

/// How long to wait for the GPU before giving up instead of hanging.
const READBACK_TIMEOUT: Duration = Duration::from_secs(20);

/// Renders one frame at `width` x `height` and returns it as an image.
/// `renderer` must have been created with [`OFFSCREEN_FORMAT`].
pub fn render_to_image(
    gpu: &Gpu,
    renderer: &mut Renderer,
    width: u32,
    height: u32,
    frame: &FrameParams,
) -> Result<Image> {
    render_image(gpu, renderer, width, height, frame, None, None)
}

/// Like [`render_to_image`], with `ui` drawn over the scene. Build `ui` with
/// [`Ui::new`]`(width, height)` so its pixels match the image's.
pub fn render_to_image_with_ui(
    gpu: &Gpu,
    renderer: &mut Renderer,
    width: u32,
    height: u32,
    frame: &FrameParams,
    ui: &Ui,
) -> Result<Image> {
    render_image(gpu, renderer, width, height, frame, None, Some(ui))
}

/// Like [`render_to_image_with_ui`], with the moving instances in `scene`
/// drawn too (see [`Renderer::render_scene`]).
pub fn render_to_image_scene(
    gpu: &Gpu,
    renderer: &mut Renderer,
    width: u32,
    height: u32,
    frame: &FrameParams,
    scene: &Scene,
    ui: &Ui,
) -> Result<Image> {
    render_image(gpu, renderer, width, height, frame, Some(scene), Some(ui))
}

fn render_image(
    gpu: &Gpu,
    renderer: &mut Renderer,
    width: u32,
    height: u32,
    frame: &FrameParams,
    scene: Option<&Scene>,
    ui: Option<&Ui>,
) -> Result<Image> {
    ensure!(width > 0 && height > 0, "image size must be non-zero");
    ensure!(
        renderer.color_format() == OFFSCREEN_FORMAT,
        "renderer must target {OFFSCREEN_FORMAT:?} for offscreen rendering"
    );
    let device = &gpu.device;
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("offscreen colour"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: OFFSCREEN_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = texture.create_view(&Default::default());
    match (scene, ui) {
        (Some(scene), Some(ui)) => {
            renderer.render_scene(gpu, &view, (width, height), frame, scene, ui)
        }
        (None, Some(ui)) => renderer.render_with_ui(gpu, &view, (width, height), frame, ui),
        _ => renderer.render(gpu, &view, (width, height), frame),
    };

    // Rows in a buffer copy must be padded to a fixed alignment.
    let unpadded = width * 4;
    let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
    let padded = unpadded.div_ceil(align) * align;
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("readback"),
        size: u64::from(padded) * u64::from(height),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("readback"),
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: Some(height),
            },
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    let submission = gpu.queue.submit([encoder.finish()]);

    let (tx, rx) = mpsc::channel();
    buffer.slice(..).map_async(wgpu::MapMode::Read, move |r| {
        let _ = tx.send(r);
    });
    device
        .poll(wgpu::PollType::Wait {
            submission_index: submission,
            timeout: Some(READBACK_TIMEOUT),
        })
        .map_err(|e| anyhow!("waiting for the GPU failed: {e}"))?;
    rx.recv_timeout(READBACK_TIMEOUT)
        .context("GPU never finished the readback")?
        .map_err(|e| anyhow!("mapping the readback buffer failed: {e}"))?;

    let mut pixels = Vec::with_capacity((width * height) as usize);
    {
        let data = buffer
            .slice(..)
            .get_mapped_range()
            .map_err(|e| anyhow!("reading the readback buffer failed: {e}"))?;
        for row in 0..height {
            let start = (row * padded) as usize;
            let bytes = &data[start..start + unpadded as usize];
            pixels.extend_from_slice(bytes.as_chunks::<4>().0);
        }
    }
    buffer.unmap();
    Ok(Image {
        width,
        height,
        pixels,
    })
}
