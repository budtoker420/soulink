//! GPU side of the 2D overlay: the pipeline, font atlas and the vertex and
//! index buffers a [`Ui`] draw list is uploaded into each frame.

use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

use crate::{
    font,
    gpu::Gpu,
    ui::{self, Ui, UiVertex},
};

/// Smallest buffer allocation, in quads, so a small HUD never reallocates.
const MIN_QUADS: usize = 1024;

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct UiGlobals {
    screen: [f32; 4],
}

/// Vertex and index buffers sized for `quads` quads.
struct QuadBuffers {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    quads: usize,
}

/// Draws a [`Ui`] into a render pass that is already open on the target.
pub(crate) struct UiPass {
    /// For the 3D pass, which has a depth attachment.
    pipeline: wgpu::RenderPipeline,
    /// For a pass with none (see [`UiPass::draw`]).
    flat_pipeline: wgpu::RenderPipeline,
    globals_buffer: wgpu::Buffer,
    globals_group: wgpu::BindGroup,
    buffers: Option<QuadBuffers>,
    /// Quads uploaded by the last [`UiPass::prepare`], drawn by [`UiPass::draw`].
    pending_quads: u32,
}

impl UiPass {
    /// `material_layout` is the renderer's texture-array layout (bind group 1),
    /// so images can sample the same textures as the 3D scene.
    pub fn new(
        gpu: &Gpu,
        color_format: wgpu::TextureFormat,
        depth_format: wgpu::TextureFormat,
        material_layout: &wgpu::BindGroupLayout,
    ) -> Self {
        let device = &gpu.device;
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ui shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("ui.wgsl").into()),
        });

        let globals_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ui globals layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
            ],
        });

        let globals_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("ui globals"),
            size: std::mem::size_of::<UiGlobals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let font_view = Self::upload_font(gpu);
        let globals_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ui globals group"),
            layout: &globals_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: globals_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&font_view),
                },
            ],
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ui pipeline layout"),
            bind_group_layouts: &[Some(&globals_layout), Some(material_layout)],
            immediate_size: 0,
        });
        let make_pipeline = |label, depth_stencil| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_main"),
                    compilation_options: Default::default(),
                    buffers: &[Some(UiVertex::layout())],
                },
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    cull_mode: None,
                    ..Default::default()
                },
                depth_stencil,
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs_main"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: color_format,
                        blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        // Drawn inside the 3D pass, so it must match its depth attachment,
        // but it neither tests nor writes depth.
        let pipeline = make_pipeline(
            "ui pipeline",
            Some(wgpu::DepthStencilState {
                format: depth_format,
                depth_write_enabled: Some(false),
                depth_compare: Some(wgpu::CompareFunction::Always),
                stencil: Default::default(),
                bias: Default::default(),
            }),
        );
        // The same, for when the world is drawn elsewhere and the overlay
        // goes over it in a pass of its own that has no depth attachment.
        let flat_pipeline = make_pipeline("flat ui pipeline", None);

        Self {
            pipeline,
            flat_pipeline,
            globals_buffer,
            globals_group,
            buffers: None,
            pending_quads: 0,
        }
    }

    fn upload_font(gpu: &Gpu) -> wgpu::TextureView {
        let size = wgpu::Extent3d {
            width: font::ATLAS_WIDTH,
            height: font::ATLAS_HEIGHT,
            depth_or_array_layers: 1,
        };
        let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("font atlas"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        gpu.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &font::atlas(),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(font::ATLAS_WIDTH),
                rows_per_image: Some(font::ATLAS_HEIGHT),
            },
            size,
        );
        texture.create_view(&Default::default())
    }

    /// Uploads `ui` for drawing into a `size` pixel target. Must be called
    /// before the render pass opens; an empty list uploads nothing.
    pub fn prepare(&mut self, gpu: &Gpu, ui: &Ui, size: (u32, u32)) {
        let quads = ui.quad_count();
        self.pending_quads = 0;
        if quads == 0 {
            return;
        }
        if self.buffers.as_ref().is_none_or(|b| b.quads < quads) {
            let capacity = quads.next_power_of_two().max(MIN_QUADS);
            self.buffers = Some(Self::make_buffers(gpu, capacity));
        }
        let buffers = self.buffers.as_ref().expect("buffers just ensured");
        gpu.queue.write_buffer(
            &buffers.vertices,
            0,
            bytemuck::cast_slice(&ui.vertices()[..quads * 4]),
        );
        let globals = UiGlobals {
            screen: [size.0.max(1) as f32, size.1.max(1) as f32, 0.0, 0.0],
        };
        gpu.queue
            .write_buffer(&self.globals_buffer, 0, bytemuck::bytes_of(&globals));
        self.pending_quads = quads as u32;
    }

    fn make_buffers(gpu: &Gpu, quads: usize) -> QuadBuffers {
        let vertices = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("ui vertices"),
            size: (quads * 4 * std::mem::size_of::<UiVertex>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        // The index pattern never changes, so it is written once per size.
        let indices = gpu
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("ui indices"),
                contents: bytemuck::cast_slice(&ui::quad_indices(quads)),
                usage: wgpu::BufferUsages::INDEX,
            });
        QuadBuffers {
            vertices,
            indices,
            quads,
        }
    }

    /// Records the quads uploaded by the last [`UiPass::prepare`] into `pass`.
    /// `material_group` is the renderer's current texture array. `depth`
    /// says whether `pass` has the 3D pass's depth attachment or none.
    pub fn draw(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        material_group: &wgpu::BindGroup,
        depth: bool,
    ) {
        let Some(buffers) = &self.buffers else { return };
        if self.pending_quads == 0 {
            return;
        }
        let quads = u64::from(self.pending_quads);
        let vertex_bytes = quads * 4 * std::mem::size_of::<UiVertex>() as u64;
        pass.set_pipeline(if depth {
            &self.pipeline
        } else {
            &self.flat_pipeline
        });
        pass.set_bind_group(0, &self.globals_group, &[]);
        pass.set_bind_group(1, material_group, &[]);
        pass.set_vertex_buffer(0, buffers.vertices.slice(..vertex_bytes));
        pass.set_index_buffer(buffers.indices.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..self.pending_quads * 6, 0, 0..1);
    }
}
