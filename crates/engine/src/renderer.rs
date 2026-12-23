//! Forward renderer for static, textured, lit meshes, moving mesh instances
//! and a 2D overlay.
//!
//! The 3D pipeline: a texture array (one layer per material), one point light
//! (the torch) plus up to [`MAX_LIGHTS`] extra ones from the [`Scene`],
//! linear distance fog, a depth buffer. A frame draws, in order: the static
//! world, world instances from the [`Scene`] (lit ones, then glowing ones,
//! then shimmers, which are light laid over a thing already drawn,
//! then fire, which is added to what is behind it and hides nothing), held
//! instances (after clearing depth, so they are never hidden by the
//! world), then the overlay ([`Ui`]) without depth testing.
//!
//! The world can be drawn in fewer lines of pixels than the target has
//! ([`Renderer::set_screen_lines`]): it goes into a small target of its own,
//! which a last pass stretches over the real one in square pixels before
//! the overlay is drawn at the real target's size.

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};
use wgpu::util::DeviceExt;

use crate::{
    camera::Camera,
    gpu::Gpu,
    image::Image,
    mesh::{MeshData, Vertex},
    scene::{
        self, BatchScratch, HELD_FAR, HELD_NEAR, InstanceRaw, LightRaw, MAX_LIGHTS, MeshId, Scene,
    },
    ui::Ui,
    ui_pass::UiPass,
    upscale::{self, Upscale},
};

const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

/// Smallest instance buffer, in instances, so a few hundred never reallocate.
const MIN_INSTANCES: usize = 512;

/// Most texels the sampler blends along a surface seen at a grazing angle.
const ANISOTROPY: u16 = 8;

/// The alpha below which a texel is a hole (as a byte: 128 / 255 is just
/// over one half). Must match `CUTOUT` in shader.wgsl.
const CUTOUT: u8 = 128;

/// Keeps a see-through layer's coverage, the share of its texels the
/// shader draws, the same down its mip levels. Averaging thin opaque
/// strands with the holes between them leaves every texel of a small mip
/// under the cutout, so a cobweb would vanish at the first level or two;
/// scaling each level's alpha so that as many of its texels pass as did at
/// full size keeps the web, thinning with distance as its strands merge.
/// Each level was made from the unscaled one above it, so the scaling does
/// not compound. Layers with no hole in them are left alone: those opaque
/// throughout, and those whose alpha says something else than coverage
/// (how much a texel shines, see [`Renderer::set_sheen_layers`]), which
/// must come down the levels as it was painted.
fn keep_coverage(chain: &mut [Image]) {
    let Some((base, levels)) = chain.split_first_mut() else {
        return;
    };
    if base.pixels.iter().all(|p| p[3] >= CUTOUT) {
        return;
    }
    let share = |img: &Image, scale: f32| {
        let pass = img
            .pixels
            .iter()
            .filter(|p| f32::from(p[3]) * scale >= f32::from(CUTOUT))
            .count();
        pass as f32 / img.pixels.len() as f32
    };
    let want = share(base, 1.0);
    for level in levels {
        // More scale never passes fewer texels, so search it by halves.
        // Above about one half, an opaque texel always stays opaque.
        let (mut lo, mut hi) = (0.51f32, 64.0f32);
        for _ in 0..24 {
            let mid = (lo * hi).sqrt();
            if share(level, mid) < want {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        // Whichever bound comes closer to the full-size share.
        let scale = if (share(level, lo) - want).abs() < (share(level, hi) - want).abs() {
            lo
        } else {
            hi
        };
        for p in &mut level.pixels {
            // Rounded down, so a texel passes after exactly when it was
            // counted as passing.
            p[3] = (f32::from(p[3]) * scale).floor().min(255.0) as u8;
        }
    }
}

/// Light and fog for one frame. Colours are linear RGB.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lighting {
    pub light_pos: Vec3,
    /// Distance at which the light fades to nothing.
    pub light_radius: f32,
    /// Colour times intensity.
    pub light_color: Vec3,
    pub ambient: Vec3,
    pub fog_color: Vec3,
    pub fog_start: f32,
    pub fog_end: f32,
    /// How moving instances (creatures, loot) are lit apart from the
    /// static world, so a figure stands out from the wall behind it.
    pub actors: ActorFill,
    /// The sky over the place, if it is under one. `None` indoors: nothing
    /// is drawn behind the world but the fog's colour.
    pub sky: Option<Sky>,
}

/// A night sky, drawn behind everything, and the light it throws down.
/// Colours are linear RGB. Give `fog_color` the horizon's colour, and what
/// is far off fades into the sky.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sky {
    /// The colour straight up.
    pub zenith: Vec3,
    /// The colour at the horizon.
    pub horizon: Vec3,
    /// How bright the stars are; 0 for none.
    pub stars: f32,
    /// The way to the moon. Need not be a unit vector; zero is treated as
    /// straight up.
    pub moon_dir: Vec3,
    /// The colour of the moon's disc; black for no moon.
    pub moon_color: Vec3,
    /// The radius of the moon's disc as seen, in radians.
    pub moon_radius: f32,
    /// How bright the moon's ring is where it meets the disc, as a share
    /// of the moon's colour; 0 for none. It fades out a little over a
    /// radius from the disc's edge and takes the sky's hue.
    pub moon_ring: f32,
    /// How much of the sky thin cloud takes, 0 (clear) to 1. It hides the
    /// stars behind it and shows pale near the moon.
    pub cloud: f32,
    /// How far the cloud has drifted along its own length. Feed it time
    /// times a small speed and the cloud moves; leave it and it stands.
    pub cloud_drift: f32,
    /// The light the sky throws on a surface that faces the moon, colour
    /// times intensity. It reaches round to surfaces turned from it, less
    /// and less, and casts no shadows.
    pub light: Vec3,
}

impl Sky {
    /// This sky with everything it shows and sheds scaled by `k` (0 to 1),
    /// for fades.
    pub fn dimmed(self, k: f32) -> Sky {
        let k = k.clamp(0.0, 1.0);
        Sky {
            zenith: self.zenith * k,
            horizon: self.horizon * k,
            stars: self.stars * k,
            moon_color: self.moon_color * k,
            light: self.light * k,
            ..self
        }
    }
}

/// Extra light for moving instances: a higher ambient floor, and the
/// carried light reaching them further than it reaches the walls. Each is
/// only ever more light than the static world gets.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActorFill {
    /// The ambient light on an instance, as a multiple of the world's.
    pub ambient: f32,
    /// The carried light on an instance, as a multiple of its colour; it
    /// falls off by `1 / (1 + falloff * d * d)` instead of the world's
    /// steeper curve. An instance takes whichever of the two is brighter.
    pub light: f32,
    pub falloff: f32,
    /// The ambient light on what is held ([`Scene::draw_held`]), as a
    /// multiple of the world's: it is an arm's length from the eye, which
    /// has had time to make it out.
    pub held: f32,
}

impl ActorFill {
    /// Instances lit exactly as the world is.
    pub const NONE: ActorFill = ActorFill {
        ambient: 1.0,
        light: 0.0,
        falloff: 1.0,
        held: 1.0,
    };
}

/// Everything the renderer needs to draw one frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameParams {
    pub camera: Camera,
    pub lighting: Lighting,
}

/// The shader's uniform block (`Globals` in `shader.wgsl`). Every field is a
/// 16-byte vector, a 16-aligned matrix or an array of 32-byte structs, so
/// `repr(C)` gives the same offsets as WGSL's uniform layout with no hidden
/// padding; `globals_layout_matches_shader` checks it against the parsed shader.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct Globals {
    view_proj: [[f32; 4]; 4],
    camera_pos: [f32; 4],
    light_pos: [f32; 4],
    light_color: [f32; 4],
    ambient: [f32; 4],
    fog_color: [f32; 4],
    fog: [f32; 4],
    inv_view_proj: [[f32; 4]; 4],
    /// rgb, and in w the stars' brightness.
    sky_zenith: [f32; 4],
    /// rgb, and in w how much of the sky cloud takes.
    sky_horizon: [f32; 4],
    /// xyz, and in w the cosine of the disc's radius.
    moon_dir: [f32; 4],
    /// rgb, and in w the brightness of the moon's ring.
    moon_color: [f32; 4],
    /// rgb, and in w how far the cloud has drifted.
    sky_light: [f32; 4],
    /// x: how many of `lights` are in use.
    light_count: [u32; 4],
    lights: [LightRaw; MAX_LIGHTS],
}

impl Globals {
    fn new(frame: &FrameParams, aspect: f32, lights: &[LightRaw]) -> Self {
        Self::with_view_proj(frame, frame.camera.view_proj(aspect), lights)
    }

    /// Globals for held instances: the same camera, lights and fog, but a
    /// projection with a near plane close enough for a weapon in hand, and
    /// the ambient that things in the hand get.
    fn held(frame: &FrameParams, aspect: f32, lights: &[LightRaw]) -> Self {
        let projection = glam::camera::rh::proj::directx::perspective(
            frame.camera.fov_y,
            aspect.max(1e-3),
            HELD_NEAR,
            HELD_FAR,
        );
        let mut globals = Self::with_view_proj(frame, projection * frame.camera.view(), lights);
        globals.ambient[3] = frame.lighting.actors.held;
        globals
    }

    /// `lights` beyond [`MAX_LIGHTS`] are ignored (callers pick them with
    /// [`scene::select_lights`] first).
    fn with_view_proj(frame: &FrameParams, view_proj: Mat4, lights: &[LightRaw]) -> Self {
        let l = &frame.lighting;
        let used = lights.len().min(MAX_LIGHTS);
        let mut packed = [LightRaw::zeroed(); MAX_LIGHTS];
        packed[..used].copy_from_slice(&lights[..used]);
        // No sky is a black one that sheds nothing, and is never drawn.
        let sky = l.sky.unwrap_or(Sky {
            zenith: Vec3::ZERO,
            horizon: Vec3::ZERO,
            stars: 0.0,
            moon_dir: Vec3::Y,
            moon_color: Vec3::ZERO,
            moon_radius: 0.0,
            moon_ring: 0.0,
            cloud: 0.0,
            cloud_drift: 0.0,
            light: Vec3::ZERO,
        });
        let moon = sky.moon_dir.try_normalize().unwrap_or(Vec3::Y);
        let inverse = view_proj.inverse();
        let inverse = if inverse.is_finite() {
            inverse
        } else {
            Mat4::IDENTITY
        };
        Self {
            view_proj: view_proj.to_cols_array_2d(),
            camera_pos: frame.camera.position.extend(1.0).to_array(),
            light_pos: l.light_pos.extend(l.light_radius.max(1e-3)).to_array(),
            light_color: l.light_color.extend(l.actors.light).to_array(),
            ambient: l.ambient.extend(l.actors.ambient).to_array(),
            fog_color: l.fog_color.extend(1.0).to_array(),
            fog: [l.fog_start, l.fog_end, l.actors.falloff, 0.0],
            inv_view_proj: inverse.to_cols_array_2d(),
            sky_zenith: sky.zenith.extend(sky.stars.max(0.0)).to_array(),
            sky_horizon: sky.horizon.extend(sky.cloud.clamp(0.0, 1.0)).to_array(),
            moon_dir: moon
                .extend(sky.moon_radius.clamp(0.0, 1.5).cos())
                .to_array(),
            moon_color: sky.moon_color.extend(sky.moon_ring.max(0.0)).to_array(),
            sky_light: sky.light.extend(sky.cloud_drift).to_array(),
            light_count: [used as u32, 0, 0, 0],
            lights: packed,
        }
    }

    /// The same, with the layers from `first` on, `count` of them, taken
    /// to shine by their alpha (see [`Renderer::set_sheen_layers`]).
    fn shining(mut self, (first, count): (u32, u32)) -> Self {
        self.light_count[1] = first;
        self.light_count[2] = count;
        self
    }
}

struct GpuMesh {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    index_count: u32,
}

/// GPU storage for per-instance data, grown as needed and reused across frames.
struct InstanceBuffer {
    buffer: wgpu::Buffer,
    capacity: usize,
}

struct DepthTarget {
    view: wgpu::TextureView,
    size: (u32, u32),
}

/// Draws static meshes into a colour target of one fixed format.
pub struct Renderer {
    color_format: wgpu::TextureFormat,
    pipeline: wgpu::RenderPipeline,
    /// Draws the sky behind everything, in frames that have one.
    sky_pipeline: wgpu::RenderPipeline,
    /// Instanced pipelines, indexed by [`instance_pipeline_index`]: lit or
    /// glowing, for ordinary or mirrored (negative determinant) transforms;
    /// the mirrored ones treat clockwise triangles as front faces.
    instance_pipelines: [wgpu::RenderPipeline; 4],
    /// Draws fire: instanced and unlit, added to what is already there,
    /// testing depth and not writing it, both sides alike.
    fire_pipeline: wgpu::RenderPipeline,
    /// Draw shimmers: instanced and unlit, laid over the same mesh drawn
    /// solid, at its depth and writing none; for ordinary and for mirrored
    /// transforms.
    shimmer_pipelines: [wgpu::RenderPipeline; 2],
    globals_buffer: wgpu::Buffer,
    globals_group: wgpu::BindGroup,
    held_globals_buffer: wgpu::Buffer,
    held_globals_group: wgpu::BindGroup,
    material_layout: wgpu::BindGroupLayout,
    material_group: wgpu::BindGroup,
    sampler: wgpu::Sampler,
    meshes: Vec<GpuMesh>,
    /// Meshes added with [`Renderer::add_mesh`], indexed by [`MeshId`] slot.
    /// `None` for meshes that were empty or invalid and draw nothing.
    dynamic_meshes: Vec<Option<GpuMesh>>,
    /// Generation stamped into ids from [`Renderer::add_mesh`]; changes on
    /// [`Renderer::clear_dynamic_meshes`] so old ids stop resolving.
    mesh_generation: u32,
    instances: Option<InstanceBuffer>,
    batch_scratch: BatchScratch,
    /// This frame's extra lights as uploaded, and scratch for choosing them.
    lights: Vec<LightRaw>,
    light_order: Vec<(f32, u32)>,
    depth: Option<DepthTarget>,
    /// See [`Renderer::set_screen_lines`].
    screen_lines: Option<u32>,
    /// The texture layers that shine by their alpha: the first, and how
    /// many (see [`Renderer::set_sheen_layers`]).
    sheen_layers: (u32, u32),
    upscale: Upscale,
    ui: UiPass,
}

/// Which of [`Renderer::instance_pipelines`] draws a batch.
fn instance_pipeline_index(glow: bool, mirrored: bool) -> usize {
    usize::from(glow) * 2 + usize::from(mirrored)
}

impl Renderer {
    /// A renderer drawing into targets of `color_format`. Starts with a single
    /// plain white texture layer until [`Renderer::set_texture_layers`] is called.
    pub fn new(gpu: &Gpu, color_format: wgpu::TextureFormat) -> Self {
        let device = &gpu.device;
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("mesh shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });

        let globals_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("globals layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let material_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("material layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2Array,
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

        let globals_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("globals"),
            size: std::mem::size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let globals_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("globals group"),
            layout: &globals_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: globals_buffer.as_entire_binding(),
            }],
        });
        let held_globals_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("held globals"),
            size: std::mem::size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let held_globals_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("held globals group"),
            layout: &globals_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: held_globals_buffer.as_entire_binding(),
            }],
        });

        // Smoothed, never blocky (docs/ART.md 2.1): bilinear up close, so a
        // small texture stretched over a wall goes soft rather than into
        // square pixels, and blended mip levels (trilinear) at a distance so
        // the far floor neither shimmers nor shows seams between levels.
        // Modest anisotropy keeps floors and walls seen at a grazing angle
        // from smearing into mush; it needs all three filters linear, and
        // where the adapter lacks it wgpu quietly falls back to plain
        // trilinear.
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("material sampler"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            anisotropy_clamp: ANISOTROPY,
            ..Default::default()
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("mesh pipeline layout"),
            bind_group_layouts: &[Some(&globals_layout), Some(&material_layout)],
            immediate_size: 0,
        });
        let mesh_pipeline = |label,
                             entry_point,
                             buffers: &[Option<wgpu::VertexBufferLayout>],
                             front_face,
                             fragment_entry| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some(entry_point),
                    compilation_options: Default::default(),
                    buffers,
                },
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    front_face,
                    cull_mode: Some(wgpu::Face::Back),
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(wgpu::CompareFunction::Less),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(fragment_entry),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: color_format,
                        blend: None,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        // The sky: one triangle with no vertices of its own, which neither
        // reads nor writes depth, drawn before anything else.
        let sky_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("sky pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_sky"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(false),
                depth_compare: Some(wgpu::CompareFunction::Always),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_sky"),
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
        let pipeline = mesh_pipeline(
            "mesh pipeline",
            "vs_main",
            &[Some(Vertex::layout())],
            wgpu::FrontFace::Ccw,
            "fs_main",
        );
        let instanced_buffers = [Some(Vertex::layout()), Some(InstanceRaw::layout())];
        let instance_pipelines = [
            ("instance pipeline", wgpu::FrontFace::Ccw, "fs_main"),
            ("mirrored instance pipeline", wgpu::FrontFace::Cw, "fs_main"),
            ("glow instance pipeline", wgpu::FrontFace::Ccw, "fs_glow"),
            (
                "mirrored glow instance pipeline",
                wgpu::FrontFace::Cw,
                "fs_glow",
            ),
        ]
        .map(|(label, front_face, fragment)| {
            mesh_pipeline(
                label,
                "vs_instanced",
                &instanced_buffers,
                front_face,
                fragment,
            )
        });

        let fire_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("fire pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_instanced"),
                compilation_options: Default::default(),
                buffers: &instanced_buffers,
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(false),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_fire"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: color_format,
                    // Its light added whole, over as much of what is behind
                    // as it does not hide. The target stays opaque.
                    blend: Some(wgpu::BlendState {
                        color: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::One,
                            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                            operation: wgpu::BlendOperation::Add,
                        },
                        alpha: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::Zero,
                            dst_factor: wgpu::BlendFactor::One,
                            operation: wgpu::BlendOperation::Add,
                        },
                    }),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });

        let shimmer_pipelines = [
            ("shimmer pipeline", wgpu::FrontFace::Ccw),
            ("mirrored shimmer pipeline", wgpu::FrontFace::Cw),
        ]
        .map(|(label, front_face)| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_instanced"),
                    compilation_options: Default::default(),
                    buffers: &instanced_buffers,
                },
                // The faces the solid thing showed, and no others.
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    front_face,
                    cull_mode: Some(wgpu::Face::Back),
                    ..Default::default()
                },
                // Only where the thing itself is what is seen: at the depth
                // it was drawn at, which the shader keeps exact.
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: Some(false),
                    depth_compare: Some(wgpu::CompareFunction::LessEqual),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs_shimmer"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: color_format,
                        // Its light added whole, over as much of the thing
                        // as it does not hide. The target stays opaque.
                        blend: Some(wgpu::BlendState {
                            color: wgpu::BlendComponent {
                                src_factor: wgpu::BlendFactor::One,
                                dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                                operation: wgpu::BlendOperation::Add,
                            },
                            alpha: wgpu::BlendComponent {
                                src_factor: wgpu::BlendFactor::Zero,
                                dst_factor: wgpu::BlendFactor::One,
                                operation: wgpu::BlendOperation::Add,
                            },
                        }),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        });

        let white = Image::new(1, 1, [255; 4]);
        let material_group = Self::make_material_group(gpu, &material_layout, &sampler, &[white]);
        let ui = UiPass::new(gpu, color_format, DEPTH_FORMAT, &material_layout);
        let upscale = Upscale::new(gpu, color_format);

        Self {
            color_format,
            sky_pipeline,
            pipeline,
            instance_pipelines,
            fire_pipeline,
            shimmer_pipelines,
            globals_buffer,
            globals_group,
            held_globals_buffer,
            held_globals_group,
            material_layout,
            material_group,
            sampler,
            meshes: Vec::new(),
            dynamic_meshes: Vec::new(),
            mesh_generation: scene::next_generation(),
            instances: None,
            batch_scratch: BatchScratch::default(),
            lights: Vec::with_capacity(MAX_LIGHTS),
            light_order: Vec::new(),
            depth: None,
            screen_lines: None,
            sheen_layers: (0, 0),
            upscale,
            ui,
        }
    }

    pub fn color_format(&self) -> wgpu::TextureFormat {
        self.color_format
    }

    /// How many lines of pixels the world is drawn in, top to bottom, as a
    /// screen of an older kind had them: the world is drawn that many lines
    /// tall and as wide as the target's shape asks, then stretched over the
    /// target in square pixels. The overlay ([`Ui`]) is not part of it and
    /// stays as sharp as the target. `None`, or as many lines as the target
    /// has or more, draws the world at the target's own size, as a renderer
    /// does until told otherwise. Takes effect from the next frame.
    pub fn set_screen_lines(&mut self, lines: Option<u32>) {
        self.screen_lines = lines;
    }

    /// What [`Renderer::set_screen_lines`] was last given.
    pub fn screen_lines(&self) -> Option<u32> {
        self.screen_lines
    }

    /// Says which texture layers shine: in these, a texel's alpha is not
    /// only whether it is there but how much it shines. Opaque (1) is not
    /// at all, as in every other layer, and the cutout level (one half),
    /// below which a texel is a hole, is the most. An instance wearing one
    /// takes a soft sheen from the lights near it by that much, as worn
    /// steel does: broad and dull, never a mirror. Nothing else is touched,
    /// and until this is called nothing shines. Takes effect from the next
    /// frame.
    pub fn set_sheen_layers(&mut self, layers: std::ops::Range<u32>) {
        self.sheen_layers = (layers.start, layers.end.saturating_sub(layers.start));
    }

    /// Replaces the texture array. Every layer must be the same size; layer
    /// `i` is what a vertex with `layer == i` samples. Mip levels are built here.
    pub fn set_texture_layers(&mut self, gpu: &Gpu, layers: &[Image]) {
        assert!(!layers.is_empty(), "need at least one texture layer");
        let most = gpu.device.limits().max_texture_array_layers as usize;
        assert!(
            layers.len() <= most,
            "{} texture layers, and this graphics card holds {most} in one array",
            layers.len()
        );
        let (w, h) = (layers[0].width, layers[0].height);
        assert!(
            layers.iter().all(|l| l.width == w && l.height == h),
            "texture layers must all be the same size"
        );
        self.material_group =
            Self::make_material_group(gpu, &self.material_layout, &self.sampler, layers);
    }

    fn make_material_group(
        gpu: &Gpu,
        layout: &wgpu::BindGroupLayout,
        sampler: &wgpu::Sampler,
        layers: &[Image],
    ) -> wgpu::BindGroup {
        let (w, h) = (layers[0].width, layers[0].height);
        // A game may have hundreds of layers, and each is brought down its
        // levels on its own: they are shared out among the cores, a run of
        // layers to each.
        let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
        let run = layers.len().div_ceil(workers).max(1);
        let chains: Vec<Vec<Image>> = std::thread::scope(|scope| {
            let hands: Vec<_> = layers
                .chunks(run)
                .map(|some| {
                    scope.spawn(move || {
                        let chain = |layer: &Image| {
                            let mut chain = layer.mip_chain();
                            keep_coverage(&mut chain);
                            chain
                        };
                        some.iter().map(chain).collect::<Vec<_>>()
                    })
                })
                .collect();
            hands
                .into_iter()
                .flat_map(|hand| hand.join().expect("every layer has its mips made"))
                .collect()
        });
        let mip_count = chains[0].len() as u32;
        let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("material array"),
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: layers.len() as u32,
            },
            mip_level_count: mip_count,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: Some(wgpu::TextureViewDimension::D2Array),
        });
        for (layer, chain) in chains.iter().enumerate() {
            for (mip, img) in chain.iter().enumerate() {
                gpu.queue.write_texture(
                    wgpu::TexelCopyTextureInfo {
                        texture: &texture,
                        mip_level: mip as u32,
                        origin: wgpu::Origin3d {
                            x: 0,
                            y: 0,
                            z: layer as u32,
                        },
                        aspect: wgpu::TextureAspect::All,
                    },
                    img.as_bytes(),
                    wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(img.width * 4),
                        rows_per_image: Some(img.height),
                    },
                    wgpu::Extent3d {
                        width: img.width,
                        height: img.height,
                        depth_or_array_layers: 1,
                    },
                );
            }
        }
        let view = texture.create_view(&wgpu::TextureViewDescriptor {
            label: Some("material array view"),
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        });
        gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("material group"),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        })
    }

    /// Uploads a static mesh; it is drawn every frame from now on.
    pub fn add_static_mesh(&mut self, gpu: &Gpu, mesh: &MeshData) {
        if mesh.is_empty() {
            return;
        }
        let vertices = gpu
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("static vertices"),
                contents: bytemuck::cast_slice(&mesh.vertices),
                usage: wgpu::BufferUsages::VERTEX,
            });
        let indices = gpu
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("static indices"),
                contents: bytemuck::cast_slice(&mesh.indices),
                usage: wgpu::BufferUsages::INDEX,
            });
        self.meshes.push(GpuMesh {
            vertices,
            indices,
            index_count: mesh.indices.len() as u32,
        });
    }

    /// Removes every static mesh.
    pub fn clear_meshes(&mut self) {
        self.meshes.clear();
    }

    /// Uploads a mesh that can be drawn any number of times per frame at any transform.
    ///
    /// Vertices are in model space, in the same format as static meshes.
    /// An empty mesh, or one with an index past the end of its vertices,
    /// still gets an id, but drawing it draws nothing. A trailing partial
    /// triangle is ignored.
    pub fn add_mesh(&mut self, gpu: &Gpu, mesh: &MeshData) -> MeshId {
        let slot = self.dynamic_meshes.len() as u32;
        let index_count = mesh.indices.len() / 3 * 3;
        let indices = &mesh.indices[..index_count];
        let vertex_count = mesh.vertices.len();
        let valid = index_count > 0 && indices.iter().all(|&i| (i as usize) < vertex_count);
        let gpu_mesh = valid.then(|| {
            let vertices = gpu
                .device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("dynamic vertices"),
                    contents: bytemuck::cast_slice(&mesh.vertices),
                    usage: wgpu::BufferUsages::VERTEX,
                });
            let indices = gpu
                .device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("dynamic indices"),
                    contents: bytemuck::cast_slice(indices),
                    usage: wgpu::BufferUsages::INDEX,
                });
            GpuMesh {
                vertices,
                indices,
                index_count: index_count as u32,
            }
        });
        self.dynamic_meshes.push(gpu_mesh);
        MeshId::new(slot, self.mesh_generation)
    }

    /// Forgets every mesh added with add_mesh; old MeshIds become invalid and drawing one is ignored, not a panic.
    pub fn clear_dynamic_meshes(&mut self) {
        self.dynamic_meshes.clear();
        self.mesh_generation = scene::next_generation();
    }

    /// The drawable mesh slot `id` refers to, if it is current and not empty.
    fn resolve_mesh(&self, id: MeshId) -> Option<u32> {
        if id.generation() != self.mesh_generation {
            return None;
        }
        self.dynamic_meshes
            .get(id.slot() as usize)
            .and_then(Option::as_ref)
            .map(|_| id.slot())
    }

    /// Builds this frame's instance batches from `scene` and uploads them.
    /// Returns false if there is nothing to draw.
    fn prepare_instances(&mut self, gpu: &Gpu, scene: &Scene, frame: &FrameParams) -> bool {
        let mut scratch = std::mem::take(&mut self.batch_scratch);
        let view_to_world = frame.camera.view().inverse();
        scene::build_batches(
            scene,
            |id| self.resolve_mesh(id),
            view_to_world,
            &mut scratch,
        );
        let count = scratch.instances.len();
        if count > 0 {
            if self.instances.as_ref().is_none_or(|b| b.capacity < count) {
                let capacity = count.next_power_of_two().max(MIN_INSTANCES);
                let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("instances"),
                    size: (capacity * std::mem::size_of::<InstanceRaw>()) as u64,
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                self.instances = Some(InstanceBuffer { buffer, capacity });
            }
            let buffer = &self.instances.as_ref().expect("buffer just ensured").buffer;
            gpu.queue
                .write_buffer(buffer, 0, bytemuck::cast_slice(&scratch.instances));
        }
        self.batch_scratch = scratch;
        count > 0
    }

    /// Records the prepared batches with `held` set as given.
    fn draw_instances(&self, pass: &mut wgpu::RenderPass<'_>, held: bool) {
        let Some(instances) = &self.instances else {
            return;
        };
        let globals = if held {
            &self.held_globals_group
        } else {
            &self.globals_group
        };
        let mut bound: Option<usize> = None;
        for batch in self.batch_scratch.batches.iter().filter(|b| b.held == held) {
            let Some(Some(mesh)) = self.dynamic_meshes.get(batch.mesh_slot as usize) else {
                continue;
            };
            // Fire is seen from both sides, so mirrored or not is all one.
            let (index, pipeline) = if batch.fire {
                (self.instance_pipelines.len(), &self.fire_pipeline)
            } else if batch.shimmer {
                let which = usize::from(batch.mirrored);
                (
                    self.instance_pipelines.len() + 1 + which,
                    &self.shimmer_pipelines[which],
                )
            } else {
                let index = instance_pipeline_index(batch.glow, batch.mirrored);
                (index, &self.instance_pipelines[index])
            };
            if bound != Some(index) {
                pass.set_pipeline(pipeline);
                if bound.is_none() {
                    pass.set_bind_group(0, globals, &[]);
                    pass.set_bind_group(1, &self.material_group, &[]);
                    pass.set_vertex_buffer(1, instances.buffer.slice(..));
                }
                bound = Some(index);
            }
            pass.set_vertex_buffer(0, mesh.vertices.slice(..));
            pass.set_index_buffer(mesh.indices.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..mesh.index_count, 0, batch.instances.clone());
        }
    }

    fn depth_view(&mut self, gpu: &Gpu, size: (u32, u32)) -> &wgpu::TextureView {
        if self.depth.as_ref().is_none_or(|d| d.size != size) {
            let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("depth"),
                size: wgpu::Extent3d {
                    width: size.0,
                    height: size.1,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: DEPTH_FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
                texture_binding_view_dimension: None,
            });
            let view = texture.create_view(&Default::default());
            self.depth = Some(DepthTarget { view, size });
        }
        &self.depth.as_ref().expect("depth target just created").view
    }

    /// Records and submits one frame into `target`, which is `size` pixels and
    /// of this renderer's colour format.
    pub fn render(
        &mut self,
        gpu: &Gpu,
        target: &wgpu::TextureView,
        size: (u32, u32),
        frame: &FrameParams,
    ) -> Option<wgpu::SubmissionIndex> {
        self.render_frame(gpu, target, size, frame, None, None)
    }

    /// Like [`Renderer::render`], then draws `ui` over the scene in the same
    /// pass. `ui` should be built for `size` (see [`Ui::new`]); its pixel
    /// coordinates are mapped onto the target as they are. An empty `ui` costs
    /// nothing and leaves the frame unchanged.
    pub fn render_with_ui(
        &mut self,
        gpu: &Gpu,
        target: &wgpu::TextureView,
        size: (u32, u32),
        frame: &FrameParams,
        ui: &Ui,
    ) -> Option<wgpu::SubmissionIndex> {
        self.render_frame(gpu, target, size, frame, None, Some(ui))
    }

    /// As render_with_ui, plus the scene.
    ///
    /// Order: static world, world instances (lit, glowing, shimmers, then fire), held
    /// instances (over the world, sorted only against each other), then `ui`.
    /// The scene's extra lights (see [`Scene::light`]) light the static world
    /// and every lit instance. An empty `scene` costs nothing and gives
    /// exactly the frame [`Renderer::render_with_ui`] would.
    pub fn render_scene(
        &mut self,
        gpu: &Gpu,
        target: &wgpu::TextureView,
        size: (u32, u32),
        frame: &FrameParams,
        scene: &Scene,
        ui: &Ui,
    ) -> Option<wgpu::SubmissionIndex> {
        self.render_frame(gpu, target, size, frame, Some(scene), Some(ui))
    }

    fn render_frame(
        &mut self,
        gpu: &Gpu,
        target: &wgpu::TextureView,
        size: (u32, u32),
        frame: &FrameParams,
        scene: Option<&Scene>,
        ui: Option<&Ui>,
    ) -> Option<wgpu::SubmissionIndex> {
        let ui = ui.filter(|ui| !ui.is_empty());
        let scene = scene.filter(|s| !s.is_empty());
        let has_instances = scene.is_some_and(|s| self.prepare_instances(gpu, s, frame));
        let has_held = has_instances && self.batch_scratch.batches.iter().any(|b| b.held);
        if let Some(ui) = ui {
            self.ui.prepare(gpu, ui, size);
        }
        match scene {
            Some(s) => scene::select_lights(
                s.lights(),
                frame.camera.position,
                &mut self.light_order,
                &mut self.lights,
            ),
            None => self.lights.clear(),
        }
        // The shape of the picture is the target's, however few lines the
        // world is drawn in, so the view takes in exactly as much.
        let aspect = size.0 as f32 / size.1.max(1) as f32;
        gpu.queue.write_buffer(
            &self.globals_buffer,
            0,
            bytemuck::bytes_of(
                &Globals::new(frame, aspect, &self.lights).shining(self.sheen_layers),
            ),
        );
        if has_held {
            gpu.queue.write_buffer(
                &self.held_globals_buffer,
                0,
                bytemuck::bytes_of(
                    &Globals::held(frame, aspect, &self.lights).shining(self.sheen_layers),
                ),
            );
        }

        let fog = frame.lighting.fog_color;
        let clear = wgpu::Color {
            r: f64::from(fog.x),
            g: f64::from(fog.y),
            b: f64::from(fog.z),
            a: 1.0,
        };
        let mut encoder = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("frame"),
            });
        // In fewer lines than the target has, the world goes into a small
        // target of its own and the overlay waits for the last pass.
        let small = upscale::world_size(self.screen_lines, size);
        let small_view = match small {
            Some(world_size) => Some(self.upscale.target(gpu, world_size).clone()),
            None => {
                self.upscale.release();
                None
            }
        };
        let world_target = small_view.as_ref().unwrap_or(target);
        let world_size = small.unwrap_or(size);
        let ui_over_world = ui.filter(|_| small.is_none());
        {
            let depth_view = self.depth_view(gpu, world_size).clone();
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("main pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: world_target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(clear),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_bind_group(0, &self.globals_group, &[]);
            pass.set_bind_group(1, &self.material_group, &[]);
            if frame.lighting.sky.is_some() {
                pass.set_pipeline(&self.sky_pipeline);
                pass.draw(0..3, 0..1);
            }
            pass.set_pipeline(&self.pipeline);
            for mesh in &self.meshes {
                pass.set_vertex_buffer(0, mesh.vertices.slice(..));
                pass.set_index_buffer(mesh.indices.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..mesh.index_count, 0, 0..1);
            }
            if has_instances {
                self.draw_instances(&mut pass, false);
            }
            if ui_over_world.is_some() && !has_held {
                self.ui.draw(&mut pass, &self.material_group, true);
            }
        }
        if has_held {
            // A second pass over the same target with depth cleared: held
            // meshes depth-test only against each other, never the world.
            let depth_view = self.depth_view(gpu, world_size).clone();
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("held pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: world_target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            self.draw_instances(&mut pass, true);
            if ui_over_world.is_some() {
                self.ui.draw(&mut pass, &self.material_group, true);
            }
        }
        if small.is_some() {
            // The last pass, on the real target: the world stretched over
            // all of it, then the overlay at the target's own size, as sharp
            // as it ever is. It has no depth attachment, as nothing in it
            // tests depth.
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("upscale pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(clear),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                ..Default::default()
            });
            self.upscale.draw(&mut pass);
            if ui.is_some() {
                self.ui.draw(&mut pass, &self.material_group, false);
            }
        }
        gpu.queue.submit([encoder.finish()])
    }
}

#[cfg(test)]
mod tests {
    use std::mem::{offset_of, size_of};

    use wgpu::naga;

    use super::*;
    use crate::camera::Camera;

    fn shader() -> naga::Module {
        naga::front::wgsl::parse_str(include_str!("shader.wgsl")).expect("shader parses")
    }

    /// Members (name, offset) and size of the struct called `name` in the shader.
    fn shader_struct(module: &naga::Module, name: &str) -> (Vec<(String, u32)>, u32) {
        let ty = module
            .types
            .iter()
            .find(|(_, t)| t.name.as_deref() == Some(name))
            .unwrap_or_else(|| panic!("no struct {name} in the shader"))
            .1;
        let naga::TypeInner::Struct { members, span } = &ty.inner else {
            panic!("{name} is not a struct");
        };
        let members = members
            .iter()
            .map(|m| (m.name.clone().unwrap_or_default(), m.offset))
            .collect();
        (members, *span)
    }

    #[test]
    fn globals_layout_matches_shader() {
        let module = shader();
        let (members, span) = shader_struct(&module, "Globals");
        let rust = [
            ("view_proj", offset_of!(Globals, view_proj)),
            ("camera_pos", offset_of!(Globals, camera_pos)),
            ("light_pos", offset_of!(Globals, light_pos)),
            ("light_color", offset_of!(Globals, light_color)),
            ("ambient", offset_of!(Globals, ambient)),
            ("fog_color", offset_of!(Globals, fog_color)),
            ("fog", offset_of!(Globals, fog)),
            ("inv_view_proj", offset_of!(Globals, inv_view_proj)),
            ("sky_zenith", offset_of!(Globals, sky_zenith)),
            ("sky_horizon", offset_of!(Globals, sky_horizon)),
            ("moon_dir", offset_of!(Globals, moon_dir)),
            ("moon_color", offset_of!(Globals, moon_color)),
            ("sky_light", offset_of!(Globals, sky_light)),
            ("light_count", offset_of!(Globals, light_count)),
            ("lights", offset_of!(Globals, lights)),
        ];
        let rust: Vec<(String, u32)> = rust
            .iter()
            .map(|&(n, o)| (n.to_string(), o as u32))
            .collect();
        assert_eq!(members, rust);
        assert_eq!(span as usize, size_of::<Globals>());
        assert_eq!(size_of::<Globals>(), 320 + 32 * MAX_LIGHTS);

        let (light_members, light_span) = shader_struct(&module, "PointLight");
        assert_eq!(
            light_members,
            vec![
                (
                    "pos_radius".to_string(),
                    offset_of!(LightRaw, pos_radius) as u32
                ),
                ("color".to_string(), offset_of!(LightRaw, color) as u32),
            ]
        );
        assert_eq!(light_span as usize, size_of::<LightRaw>());

        // The lights array: MAX_LIGHTS long, one LightRaw per element.
        let globals = module
            .types
            .iter()
            .find(|(_, t)| t.name.as_deref() == Some("Globals"))
            .unwrap()
            .1;
        let naga::TypeInner::Struct { members, .. } = &globals.inner else {
            unreachable!()
        };
        let lights_ty = &module.types[members.last().unwrap().ty].inner;
        let naga::TypeInner::Array { size, stride, .. } = lights_ty else {
            panic!("lights is not an array");
        };
        assert_eq!(*stride as usize, size_of::<LightRaw>());
        assert!(
            matches!(size, naga::ArraySize::Constant(n) if n.get() as usize == MAX_LIGHTS),
            "lights array length must be MAX_LIGHTS, got {size:?}"
        );
    }

    #[test]
    fn shader_constants_match() {
        let module = shader();
        let constant = |name: &str| {
            let (_, c) = module
                .constants
                .iter()
                .find(|(_, c)| c.name.as_deref() == Some(name))
                .unwrap_or_else(|| panic!("no constant {name} in the shader"));
            module.global_expressions[c.init].clone()
        };
        assert!(matches!(
            constant("WALL_LIGHT_BEHIND"),
            naga::Expression::Literal(naga::Literal::F32(v)) if v == scene::WALL_LIGHT_BEHIND
        ));
        assert!(matches!(
            constant("MAX_LIGHTS"),
            naga::Expression::Literal(naga::Literal::U32(v)) if v as usize == MAX_LIGHTS
        ));
    }

    #[test]
    fn shader_validates() {
        let module = shader();
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::empty(),
        )
        .validate(&module)
        .expect("shader is valid");
    }

    /// Whether `block`, or any function it calls, can throw the fragment
    /// away.
    fn discards(module: &naga::Module, block: &naga::Block) -> bool {
        block.iter().any(|s| match s {
            naga::Statement::Kill => true,
            naga::Statement::Block(b) => discards(module, b),
            naga::Statement::If { accept, reject, .. } => {
                discards(module, accept) || discards(module, reject)
            }
            naga::Statement::Loop {
                body, continuing, ..
            } => discards(module, body) || discards(module, continuing),
            naga::Statement::Switch { cases, .. } => {
                cases.iter().any(|c| discards(module, &c.body))
            }
            naga::Statement::Call { function, .. } => {
                discards(module, &module.functions[*function].body)
            }
            _ => false,
        })
    }

    #[test]
    fn fragment_stages_cut_out_see_through_texels() {
        let module = shader();
        for name in ["fs_main", "fs_glow", "fs_shimmer"] {
            let entry = module
                .entry_points
                .iter()
                .find(|e| e.name == name)
                .unwrap_or_else(|| panic!("no entry point {name}"));
            assert!(discards(&module, &entry.function.body), "{name}");
        }
        let (_, c) = module
            .constants
            .iter()
            .find(|(_, c)| c.name.as_deref() == Some("CUTOUT"))
            .expect("no constant CUTOUT in the shader");
        let naga::Expression::Literal(naga::Literal::F32(cutout)) =
            module.global_expressions[c.init]
        else {
            panic!("CUTOUT is not a float");
        };
        // The byte the mips keep coverage at is the first the shader keeps.
        assert!(f32::from(CUTOUT) / 255.0 >= cutout);
        assert!(f32::from(CUTOUT - 1) / 255.0 < cutout);
    }

    /// The share of `img`'s texels the shader draws.
    fn coverage(img: &Image) -> f32 {
        let pass = img.pixels.iter().filter(|p| p[3] >= CUTOUT).count();
        pass as f32 / img.pixels.len() as f32
    }

    #[test]
    fn see_through_layers_keep_their_coverage_down_the_mips() {
        // A web of soft-edged strands about four texels wide, unevenly
        // spaced, a little over a third of it drawn. Plain averaging
        // leaves nearly every texel under the cutout a few levels down,
        // and the web would vanish there.
        let mut lines = vec![3.0f32];
        for gap in [13.0, 21.0, 10.0, 17.0, 26.0, 12.0, 19.0, 15.0].repeat(3) {
            lines.push(lines.last().unwrap() + gap);
        }
        let strand = |v: u32| {
            let d = lines
                .iter()
                .map(|l| (v as f32 + 0.5 - l).abs())
                .fold(f32::MAX, f32::min);
            (1.0 - (d / 2.5).powi(2)).max(0.0)
        };
        let web = Image::from_fn(256, 256, |x, y| {
            let a = strand(x).max(strand(y));
            [120, 116, 104, (a * 255.0).round() as u8]
        });
        let want = coverage(&web);
        assert!((0.3..0.45).contains(&want), "{want}");
        let plain = web.mip_chain();
        assert!(coverage(&plain[4]) < 0.05, "{}", coverage(&plain[4]));
        let mut kept = plain.clone();
        keep_coverage(&mut kept);
        assert_eq!(kept[0], web);
        // Down to four texels across (a strand is a texel there), as near
        // as each level's coarse texels allow.
        for (i, level) in kept.iter().enumerate().take(7) {
            let got = coverage(level);
            assert!((got - want).abs() < 0.13, "level {i}: {got} vs {want}");
            // Colour is untouched.
            for (a, b) in level.pixels.iter().zip(&plain[i].pixels) {
                assert_eq!(a[..3], b[..3]);
            }
        }
        // An opaque layer is left exactly as it was.
        let opaque = Image::from_fn(64, 64, |x, y| [(x * 3) as u8, (y * 2) as u8, 40, 255]);
        let mut chain = opaque.mip_chain();
        keep_coverage(&mut chain);
        assert_eq!(chain, opaque.mip_chain());
    }

    #[test]
    fn a_layer_that_says_how_it_shines_comes_down_the_mips_as_painted() {
        // No hole in it, and every texel's alpha somewhere between the
        // cutout and opaque: how much it shines, not whether it is there.
        let made = Image::from_fn(64, 64, |x, y| {
            [90, 96, 110, CUTOUT + ((x * 5 + y * 3) % 128) as u8]
        });
        let mut chain = made.mip_chain();
        keep_coverage(&mut chain);
        assert_eq!(chain, made.mip_chain());
        // One hole, and it is coverage again.
        let mut holed = made.clone();
        holed.pixels[7][3] = 0;
        let mut chain = holed.mip_chain();
        keep_coverage(&mut chain);
        assert_eq!(chain[0], holed);
    }

    #[test]
    fn globals_say_which_layers_shine() {
        let none = Globals::new(&frame(), 1.5, &[]);
        assert_eq!(none.light_count, [0; 4]);
        let light = LightRaw {
            pos_radius: [1.0, 0.0, 0.0, 5.0],
            color: [1.0, 2.0, 3.0, 0.0],
        };
        let some = Globals::held(&frame(), 1.5, &[light]).shining((79, 50));
        assert_eq!(some.light_count, [1, 79, 50, 0]);
    }

    /// Draws a plate by a light through the GPU, in a layer that shines and
    /// in one that does not, and checks what the sheen is and is not.
    /// `cargo test -p engine takes_a_sheen -- --ignored`.
    #[test]
    #[ignore = "needs a GPU"]
    fn what_shines_takes_a_sheen_from_a_light_and_nothing_else_changes() {
        use crate::offscreen;
        use glam::Vec2;

        let gpu = match Gpu::new(Gpu::new_instance(), None) {
            Ok(g) => g,
            Err(e) => {
                eprintln!("no GPU adapter, skipping: {e:#}");
                return;
            }
        };
        let mut renderer = Renderer::new(&gpu, offscreen::OFFSCREEN_FORMAT);
        // The same grey twice: opaque, and saying it shines all it can.
        let grey = |alpha: u8| Image::new(8, 8, [110, 110, 110, alpha]);
        renderer.set_texture_layers(&gpu, &[grey(255), grey(CUTOUT)]);
        let plate = |layer: u32| {
            let mut quad = MeshData::default();
            quad.push_quad(
                [
                    Vec3::new(-0.5, -0.5, 0.0),
                    Vec3::new(0.5, -0.5, 0.0),
                    Vec3::new(0.5, 0.5, 0.0),
                    Vec3::new(-0.5, 0.5, 0.0),
                ],
                [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y],
                Vec3::Z,
                Vec3::ONE,
                layer,
            );
            quad
        };
        let dull = renderer.add_mesh(&gpu, &plate(0));
        let bright = renderer.add_mesh(&gpu, &plate(1));
        // Lit by a small light a little to one side of the eye, with next
        // to no ambient, so that what is seen is the light's doing.
        let frame = FrameParams {
            camera: Camera::default(),
            lighting: Lighting {
                light_pos: Vec3::new(0.3, 0.2, 0.0),
                light_radius: 8.0,
                light_color: Vec3::splat(1.2),
                ambient: Vec3::splat(0.01),
                fog_color: Vec3::ZERO,
                fog_start: 30.0,
                fog_end: 60.0,
                actors: ActorFill::NONE,
                sky: None,
            },
        };
        let (w, h) = (96, 96);
        let ui = Ui::new(w, h);
        let mut shoot = |mesh: MeshId, turn: f32, shines: bool| {
            renderer.set_sheen_layers(if shines { 1..2 } else { 0..0 });
            let mut scene = Scene::new();
            let at =
                Mat4::from_translation(Vec3::new(0.0, 0.0, -1.6)) * Mat4::from_rotation_y(turn);
            scene.draw(mesh, at, Vec3::ONE);
            let image =
                offscreen::render_to_image_scene(&gpu, &mut renderer, w, h, &frame, &scene, &ui)
                    .expect("the frame renders");
            let p = image.get(w / 2, h / 2);
            (image, f32::from(p[0]) + f32::from(p[1]) + f32::from(p[2]))
        };

        // Until a layer is said to shine, its alpha is only whether it is
        // there: the two plates are one picture.
        let (plain, lit) = shoot(dull, 0.0, false);
        assert!(lit > 60.0, "the plate is lit: {lit}");
        assert_eq!(shoot(bright, 0.0, false).0, plain);
        // Saying so changes nothing for the layer that does not.
        assert_eq!(shoot(dull, 0.0, true).0, plain);
        // The one that does is brighter where it faces the light and the
        // eye, and no mirror: brighter by a part, not many times over.
        let (_, shone) = shoot(bright, 0.0, true);
        assert!(
            shone > lit * 1.15 && shone < lit * 2.5,
            "{lit} then {shone}"
        );
        // Turned well aside it has lost its sheen, and is lit as the dull
        // plate is: the sheen goes sooner than the light does.
        let (_, dull_aside) = shoot(dull, 1.0, true);
        let (_, bright_aside) = shoot(bright, 1.0, true);
        assert!(dull_aside > 12.0, "still lit: {dull_aside}");
        assert!(
            bright_aside < dull_aside * 1.08,
            "{dull_aside} then {bright_aside}"
        );
    }

    /// Draws a night sky, a thing in the hand and an overlay through the
    /// GPU, and checks what fewer lines do to the picture.
    /// `cargo test -p engine fewer_lines -- --ignored`.
    #[test]
    #[ignore = "needs a GPU"]
    fn fewer_lines_coarsen_the_world_and_leave_the_overlay_sharp() {
        use crate::{offscreen, ui::Color};
        use glam::Vec2;

        let gpu = match Gpu::new(Gpu::new_instance(), None) {
            Ok(g) => g,
            Err(e) => {
                eprintln!("no GPU adapter, skipping: {e:#}");
                return;
            }
        };
        let mut renderer = Renderer::new(&gpu, offscreen::OFFSCREEN_FORMAT);
        let mut quad = MeshData::default();
        quad.push_quad(
            [
                Vec3::new(-0.2, -0.2, 0.0),
                Vec3::new(0.2, -0.2, 0.0),
                Vec3::new(0.2, 0.2, 0.0),
                Vec3::new(-0.2, 0.2, 0.0),
            ],
            [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y],
            Vec3::Z,
            Vec3::new(0.9, 0.5, 0.2),
            0,
        );
        let mesh = renderer.add_mesh(&gpu, &quad);
        let mut scene = Scene::new();
        scene.draw_held(
            mesh,
            Mat4::from_translation(Vec3::new(0.35, -0.25, -1.0)),
            Vec3::ONE,
        );
        let frame = FrameParams {
            camera: Camera {
                pitch: 0.5,
                ..Camera::default()
            },
            lighting: Lighting {
                ambient: Vec3::splat(0.6),
                fog_color: Vec3::new(0.02, 0.03, 0.05),
                sky: Some(Sky {
                    zenith: Vec3::new(0.004, 0.006, 0.014),
                    horizon: Vec3::new(0.02, 0.03, 0.05),
                    stars: 1.0,
                    moon_dir: Vec3::new(0.1, 0.6, -1.0),
                    moon_color: Vec3::new(0.8, 0.78, 0.7),
                    moon_radius: 0.06,
                    moon_ring: 0.3,
                    cloud: 0.4,
                    cloud_drift: 0.0,
                    light: Vec3::splat(0.1),
                }),
                ..frame().lighting
            },
        };
        let mut shoot = |lines: Option<u32>, w: u32, h: u32, scene: &Scene, ui: &Ui| {
            renderer.set_screen_lines(lines);
            offscreen::render_to_image_scene(&gpu, &mut renderer, w, h, &frame, scene, ui)
                .expect("the frame renders")
        };
        let (w, h) = (256, 128);
        let bare = Ui::new(w, h);

        // There is a sky with something in it, and the thing in the hand is
        // drawn over it.
        let native = shoot(None, w, h, &scene, &bare);
        let colours: std::collections::HashSet<_> = native.pixels.iter().collect();
        assert!(colours.len() > 200, "{} colours", colours.len());
        assert_ne!(native, shoot(None, w, h, &Scene::new(), &bare));

        // As many lines as the picture has, or more, change nothing.
        assert_eq!(shoot(Some(h), w, h, &scene, &bare), native);
        assert_eq!(shoot(Some(500), w, h, &scene, &bare), native);

        // In half the lines, every pixel of the picture drawn at half the
        // size is a square of four, flat and unblended.
        let half = shoot(None, w / 2, h / 2, &scene, &Ui::new(w / 2, h / 2));
        let coarse = shoot(Some(h / 2), w, h, &scene, &bare);
        assert_ne!(coarse, native);
        for y in 0..h {
            for x in 0..w {
                assert_eq!(coarse.get(x, y), half.get(x / 2, y / 2), "at {x}, {y}");
            }
        }

        // The overlay is no coarser for it: one pixel of it is one pixel of
        // the picture, and the world round it is as it was.
        let mut ui = Ui::new(w, h);
        let mark = Color::rgb(1.0, 0.0, 1.0);
        ui.rect(5.0, 7.0, 1.0, 1.0, mark);
        ui.rect(201.0, 100.0, 1.0, 1.0, mark);
        let over = shoot(Some(h / 2), w, h, &scene, &ui);
        for y in 0..h {
            for x in 0..w {
                let want = if (x, y) == (5, 7) || (x, y) == (201, 100) {
                    [255, 0, 255, 255]
                } else {
                    coarse.get(x, y)
                };
                assert_eq!(over.get(x, y), want, "at {x}, {y}");
            }
        }

        // Where the picture is not a whole number of times the size (here
        // two and two thirds), the middle of every pixel of the world still
        // shows it untouched, and what lies between is a blend of its
        // neighbours and nothing else.
        let (sw, sh) = (96, 48);
        let small = shoot(None, sw, sh, &scene, &Ui::new(sw, sh));
        let odd = shoot(Some(sh), w, h, &scene, &bare);
        for sy in 0..sh {
            for sx in 0..sw {
                let x = (2 * sx + 1) * w / (2 * sw);
                let y = (2 * sy + 1) * h / (2 * sh);
                assert_eq!(odd.get(x, y), small.get(sx, sy), "at {x}, {y}");
            }
        }
        for y in 0..h {
            for x in 0..w {
                // The pixels of the world on either side of the nearest seam.
                let near = |at: u32, size: u32, small: u32| {
                    let seam = ((2 * at + 1) * small + size) / (2 * size);
                    (seam.saturating_sub(1), seam.min(small - 1))
                };
                let (x0, x1) = near(x, w, sw);
                let (y0, y1) = near(y, h, sh);
                let around = [(x0, y0), (x1, y0), (x0, y1), (x1, y1)].map(|(x, y)| small.get(x, y));
                let got = odd.get(x, y);
                for c in 0..4 {
                    let lo = around.iter().map(|p| p[c]).min().expect("four");
                    let hi = around.iter().map(|p| p[c]).max().expect("four");
                    assert!(
                        (lo.saturating_sub(1)..=hi.saturating_add(1)).contains(&got[c]),
                        "at {x}, {y}: {got:?} is not among {around:?}"
                    );
                }
            }
        }
    }

    fn frame() -> FrameParams {
        FrameParams {
            camera: Camera::default(),
            lighting: Lighting {
                light_pos: Vec3::new(1.0, 2.0, 3.0),
                light_radius: 12.0,
                light_color: Vec3::new(14.0, 10.0, 6.0),
                ambient: Vec3::splat(0.05),
                fog_color: Vec3::ZERO,
                fog_start: 4.0,
                fog_end: 18.0,
                actors: ActorFill::NONE,
                sky: None,
            },
        }
    }

    #[test]
    fn globals_carry_the_sky_or_a_black_one() {
        // Indoors: nothing to draw and no light from above, whatever the
        // shader adds up.
        let none = Globals::new(&frame(), 1.5, &[]);
        assert_eq!(none.sky_light, [0.0; 4]);
        assert_eq!(none.sky_zenith, [0.0; 4]);
        assert_eq!(none.moon_color, [0.0; 4]);
        let inverse = Mat4::from_cols_array_2d(&none.inv_view_proj);
        let round_trip = inverse * Mat4::from_cols_array_2d(&none.view_proj);
        assert!(round_trip.abs_diff_eq(Mat4::IDENTITY, 1e-3));

        let sky = Sky {
            zenith: Vec3::new(0.01, 0.02, 0.04),
            horizon: Vec3::new(0.03, 0.04, 0.06),
            stars: 0.8,
            moon_dir: Vec3::new(0.0, 3.0, -4.0),
            moon_color: Vec3::new(0.7, 0.7, 0.6),
            moon_radius: 0.03,
            moon_ring: 0.2,
            cloud: 0.3,
            cloud_drift: 4.5,
            light: Vec3::new(0.1, 0.12, 0.16),
        };
        let mut under = frame();
        under.lighting.sky = Some(sky);
        let g = Globals::new(&under, 1.5, &[]);
        assert_eq!(g.sky_zenith, [0.01, 0.02, 0.04, 0.8]);
        // The cloud, its drift and the moon's ring ride beside the colours.
        assert_eq!(g.sky_horizon, [0.03, 0.04, 0.06, 0.3]);
        assert_eq!(g.sky_light, [0.1, 0.12, 0.16, 4.5]);
        assert_eq!(g.moon_color, [0.7, 0.7, 0.6, 0.2]);
        // The way to the moon is made a unit vector, with its size beside.
        let moon = Vec3::from_slice(&g.moon_dir[..3]);
        assert!((moon - Vec3::new(0.0, 0.6, -0.8)).length() < 1e-6);
        assert!((g.moon_dir[3] - 0.03f32.cos()).abs() < 1e-6);
        // A moon nowhere is straight up, not a division by nothing.
        under.lighting.sky = Some(Sky {
            moon_dir: Vec3::ZERO,
            ..sky
        });
        let lost = Globals::new(&under, 1.5, &[]);
        assert_eq!(lost.moon_dir[..3], [0.0, 1.0, 0.0]);

        // Dimmed for a fade, everything it shows and sheds goes down
        // together and at nothing it is black.
        let half = sky.dimmed(0.5);
        assert_eq!(half.zenith, sky.zenith * 0.5);
        assert_eq!(half.light, sky.light * 0.5);
        assert_eq!(
            (half.moon_dir, half.moon_radius),
            (sky.moon_dir, sky.moon_radius)
        );
        let out = sky.dimmed(0.0);
        assert_eq!(
            (out.horizon, out.moon_color, out.stars),
            (Vec3::ZERO, Vec3::ZERO, 0.0)
        );
    }

    #[test]
    fn globals_pack_lights() {
        let light = |x: f32| LightRaw {
            pos_radius: [x, 0.0, 0.0, 5.0],
            color: [1.0, 2.0, 3.0, 0.0],
        };
        let none = Globals::new(&frame(), 1.5, &[]);
        assert_eq!(none.light_count, [0; 4]);
        assert!(none.lights.iter().all(|l| *l == LightRaw::zeroed()));

        let two = Globals::held(&frame(), 1.5, &[light(1.0), light(2.0)]);
        assert_eq!(two.light_count, [2, 0, 0, 0]);
        assert_eq!(two.lights[0], light(1.0));
        assert_eq!(two.lights[1], light(2.0));
        assert_eq!(two.lights[2], LightRaw::zeroed());

        // More than fit are cut, not a panic.
        let many: Vec<LightRaw> = (0..40).map(|i| light(i as f32)).collect();
        let full = Globals::new(&frame(), 1.5, &many);
        assert_eq!(full.light_count[0] as usize, MAX_LIGHTS);
        assert_eq!(full.lights[MAX_LIGHTS - 1], light((MAX_LIGHTS - 1) as f32));
    }

    #[test]
    fn pipeline_indices_are_distinct() {
        let mut seen: Vec<usize> = [false, true]
            .iter()
            .flat_map(|&g| [false, true].map(|m| instance_pipeline_index(g, m)))
            .collect();
        seen.sort_unstable();
        assert_eq!(seen, vec![0, 1, 2, 3]);
    }
}
