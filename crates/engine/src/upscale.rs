//! Drawing the world in fewer lines of pixels than the target has: a small
//! colour target the world is drawn into, and the pass that stretches it
//! over the real one in crisp square pixels (see `upscale.wgsl`).

use crate::gpu::Gpu;

/// The size to draw the world at when it is asked for in `lines` lines of
/// pixels and the target is `target` pixels: that many lines tall, and as
/// wide as the target's shape makes it, so its pixels are square once
/// stretched. `None` when the world should be drawn straight into the
/// target: no number of lines was asked for, the target has no more lines
/// than that, or it has no size.
pub(crate) fn world_size(lines: Option<u32>, target: (u32, u32)) -> Option<(u32, u32)> {
    let lines = lines?.max(1);
    let (width, height) = target;
    if width == 0 || height == 0 || lines >= height {
        return None;
    }
    let across = (u64::from(lines) * u64::from(width) + u64::from(height) / 2) / u64::from(height);
    Some((across.clamp(1, u64::from(width)) as u32, lines))
}

/// The small target the world is drawn into, and what the stretching pass
/// needs to read it.
struct WorldTarget {
    view: wgpu::TextureView,
    group: wgpu::BindGroup,
    size: (u32, u32),
}

/// Stretches a small picture of the world over a target of `color_format`.
pub(crate) struct Upscale {
    color_format: wgpu::TextureFormat,
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    target: Option<WorldTarget>,
}

impl Upscale {
    pub fn new(gpu: &Gpu, color_format: wgpu::TextureFormat) -> Self {
        let device = &gpu.device;
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("upscale shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("upscale.wgsl").into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("upscale layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        // Linear, so the shader can blend two of the world's pixels across a
        // seam; it asks for the middle of one everywhere else, which comes
        // back untouched. Clamped, so the edge of the picture is not blended
        // with the far side.
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("upscale sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("upscale pipeline layout"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("upscale pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: color_format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        Self {
            color_format,
            pipeline,
            layout,
            sampler,
            target: None,
        }
    }

    /// The target to draw the world into at `size` pixels, made anew when
    /// the size has changed. It is of the renderer's colour format, so the
    /// world's pipelines draw into it as they would into the real target.
    pub fn target(&mut self, gpu: &Gpu, size: (u32, u32)) -> &wgpu::TextureView {
        if self.target.as_ref().is_none_or(|t| t.size != size) {
            let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("world colour"),
                size: wgpu::Extent3d {
                    width: size.0,
                    height: size.1,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: self.color_format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
                texture_binding_view_dimension: None,
            });
            let view = texture.create_view(&Default::default());
            let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("upscale group"),
                layout: &self.layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&self.sampler),
                    },
                ],
            });
            self.target = Some(WorldTarget { view, group, size });
        }
        &self
            .target
            .as_ref()
            .expect("world target just created")
            .view
    }

    /// Lets the small target go, once the world is drawn straight into the
    /// real one again.
    pub fn release(&mut self) {
        self.target = None;
    }

    /// Records the world, as last drawn into [`Upscale::target`], stretched
    /// over the whole of `pass`'s target. Draws nothing if there is none.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        let Some(target) = &self.target else { return };
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &target.group, &[]);
        pass.draw(0..3, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use wgpu::naga;

    use super::*;

    #[test]
    fn the_shader_is_sound() {
        let module =
            naga::front::wgsl::parse_str(include_str!("upscale.wgsl")).expect("shader parses");
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::empty(),
        )
        .validate(&module)
        .expect("shader is valid");
        for entry in ["vs_main", "fs_main"] {
            assert!(
                module.entry_points.iter().any(|e| e.name == entry),
                "no {entry} in the shader"
            );
        }
    }

    #[test]
    fn the_world_keeps_the_targets_shape_in_fewer_lines() {
        // Nothing asked for, or no fewer lines than the target has: the
        // world is drawn straight into the target.
        assert_eq!(world_size(None, (1280, 720)), None);
        assert_eq!(world_size(Some(720), (1280, 720)), None);
        assert_eq!(world_size(Some(1080), (1280, 720)), None);
        // A target with no size draws nothing either way.
        assert_eq!(world_size(Some(360), (0, 720)), None);
        assert_eq!(world_size(Some(360), (1280, 0)), None);

        assert_eq!(world_size(Some(360), (1280, 720)), Some((640, 360)));
        assert_eq!(world_size(Some(540), (1920, 1080)), Some((960, 540)));
        assert_eq!(world_size(Some(720), (3840, 2160)), Some((1280, 720)));
        // Where the width does not come out whole it goes to the nearest.
        assert_eq!(world_size(Some(480), (1920, 1080)), Some((853, 480)));
        assert_eq!(world_size(Some(480), (1280, 720)), Some((853, 480)));
        assert_eq!(world_size(Some(360), (2560, 1080)), Some((853, 360)));
        // Never a picture with no pixels, however odd the request or the
        // window, and never wider than the target.
        assert_eq!(world_size(Some(0), (1280, 720)), Some((2, 1)));
        assert_eq!(world_size(Some(2), (1, 4000)), Some((1, 2)));
    }
}
