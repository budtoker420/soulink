//! GPU device setup.

use anyhow::{Context, Result, anyhow};

/// The most layers one texture array may hold on any card this runs on:
/// what Direct3D 12, Vulkan and Metal each promise. A game may count on
/// this many and no more ([`crate::Renderer::set_texture_layers`]).
pub const MAX_TEXTURE_LAYERS: u32 = 2048;

/// The wgpu instance, adapter, device and queue shared by everything that draws.
pub struct Gpu {
    pub instance: wgpu::Instance,
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
}

impl Gpu {
    /// Creates a wgpu instance (backends can be overridden with the
    /// `WGPU_BACKEND` environment variable).
    pub fn new_instance() -> wgpu::Instance {
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env())
    }

    /// Picks an adapter (able to present to `surface`, if given) and opens a device.
    /// Fails with a readable error when no usable GPU is found.
    pub fn new(instance: wgpu::Instance, surface: Option<&wgpu::Surface<'_>>) -> Result<Self> {
        pollster::block_on(Self::new_async(instance, surface))
    }

    async fn new_async(
        instance: wgpu::Instance,
        surface: Option<&wgpu::Surface<'_>>,
    ) -> Result<Self> {
        let adapter = match Self::preferred_dx12(&instance, surface).await {
            Some(a) => a,
            None => instance
                .request_adapter(&wgpu::RequestAdapterOptions {
                    power_preference: wgpu::PowerPreference::HighPerformance,
                    force_fallback_adapter: false,
                    compatible_surface: surface,
                    ..Default::default()
                })
                .await
                .map_err(|e| anyhow!("no suitable GPU adapter found ({e})"))?,
        };
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("device"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits {
                    // A game's textures and the pictures made of them at
                    // startup share one array, and may be more than the
                    // 256 layers the least of cards has: take what this
                    // one gives, up to what the game may count on.
                    max_texture_array_layers: adapter
                        .limits()
                        .max_texture_array_layers
                        .min(MAX_TEXTURE_LAYERS),
                    ..wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits())
                },
                ..Default::default()
            })
            .await
            .context("opening the GPU device")?;
        Ok(Self {
            instance,
            adapter,
            device,
            queue,
        })
    }

    /// On Windows the game targets Direct3D 12: pick a D3D12 hardware adapter
    /// (discrete first) unless `WGPU_BACKEND` asks for something else.
    async fn preferred_dx12(
        instance: &wgpu::Instance,
        surface: Option<&wgpu::Surface<'_>>,
    ) -> Option<wgpu::Adapter> {
        if !cfg!(windows) || std::env::var_os("WGPU_BACKEND").is_some() {
            return None;
        }
        let rank = |a: &wgpu::Adapter| match a.get_info().device_type {
            wgpu::DeviceType::DiscreteGpu => 0,
            wgpu::DeviceType::IntegratedGpu => 1,
            wgpu::DeviceType::VirtualGpu | wgpu::DeviceType::Other => 2,
            wgpu::DeviceType::Cpu => 3,
        };
        let mut adapters: Vec<_> = instance
            .enumerate_adapters(wgpu::Backends::DX12)
            .await
            .into_iter()
            .filter(|a| a.get_info().device_type != wgpu::DeviceType::Cpu)
            .filter(|a| surface.is_none_or(|s| a.is_surface_supported(s)))
            .collect();
        adapters.sort_by_key(rank);
        adapters.into_iter().next()
    }

    /// The graphics backend in use, e.g. "Dx12".
    pub fn backend_name(&self) -> String {
        format!("{:?}", self.adapter.get_info().backend)
    }
}
