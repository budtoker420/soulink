//! The windowed game loop: window, surface, input, fixed-timestep updates and
//! rendering decoupled from them.
//!
//! Mouse capture: clicking the window grabs and hides the cursor; Escape
//! releases it; Escape with the cursor already free (or closing the window) quits.

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, anyhow};
use glam::Vec2;
use winit::{
    application::ApplicationHandler,
    dpi::{LogicalSize, PhysicalSize},
    event::{DeviceEvent, DeviceId, ElementState, MouseButton, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{CursorGrabMode, Window, WindowId},
};

use crate::{
    gpu::Gpu, input::InputState, renderer::FrameParams, renderer::Renderer,
    timestep::FixedTimestep, ui::Ui,
};

/// How long to wait before asking an occluded surface for a frame again.
const RETRY_DELAY: Duration = Duration::from_millis(50);

/// Window and loop settings.
#[derive(Debug, Clone)]
pub struct AppConfig {
    pub title: String,
    /// Initial window size in logical pixels.
    pub size: (u32, u32),
    /// Simulation ticks per second.
    pub tick_hz: f64,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            title: "Dungeon Engine".into(),
            size: (1280, 720),
            tick_hz: 60.0,
        }
    }
}

/// What the engine calls into. All game rules live behind this trait.
pub trait Game {
    /// Called once the GPU is ready: upload textures and meshes here.
    fn setup(&mut self, gpu: &Gpu, renderer: &mut Renderer) -> Result<()>;

    /// Mouse motion since the last rendered frame, only while the cursor is
    /// captured. Called once per rendered frame, before any ticks.
    fn look(&mut self, mouse_delta: Vec2);

    /// One fixed simulation tick of `dt` seconds.
    fn update(&mut self, input: &InputState, dt: f32);

    /// Called once per rendered frame, after the ticks and before drawing:
    /// re-upload meshes here when the world changed. The default does nothing.
    fn sync(&mut self, _gpu: &Gpu, _renderer: &mut Renderer) {}

    /// What to draw. `alpha` (0..1) is how far real time is into the next tick,
    /// for interpolating between the last two simulation states.
    fn frame(&self, alpha: f32) -> FrameParams;

    /// The 2D overlay drawn over the scene: HUD, prompts, menus, fades.
    /// Called once per rendered frame, after [`Game::frame`], with an empty
    /// `ui` sized to the window's current pixel size. `alpha` is as for
    /// [`Game::frame`]. The default draws nothing.
    fn ui(&self, _ui: &mut Ui, _alpha: f32) {}
}

/// Opens a window and runs `game` until the player quits.
pub fn run<G: Game + 'static>(config: AppConfig, game: G) -> Result<()> {
    let event_loop = EventLoop::new().context("creating the event loop")?;
    let mut app = App {
        config,
        game,
        state: None,
        input: InputState::default(),
        timestep: FixedTimestep::new(60.0, 8),
        last_frame: None,
        grabbed: false,
        error: None,
        ui: Ui::default(),
    };
    app.timestep = FixedTimestep::new(app.config.tick_hz, 8);
    event_loop
        .run_app(&mut app)
        .context("running the event loop")?;
    match app.error.take() {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

struct WindowState {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    gpu: Gpu,
    renderer: Renderer,
    /// Zero-size (minimised) windows cannot have a configured surface.
    minimised: bool,
    /// After the surface refuses a frame (occluded, timed out), wait until
    /// this time before trying again instead of spinning.
    retry_at: Option<Instant>,
}

struct App<G: Game> {
    config: AppConfig,
    game: G,
    state: Option<WindowState>,
    input: InputState,
    timestep: FixedTimestep,
    last_frame: Option<Instant>,
    grabbed: bool,
    error: Option<anyhow::Error>,
    /// The overlay draw list, refilled every frame; kept to reuse its memory.
    ui: Ui,
}

impl<G: Game> App<G> {
    fn init(&mut self, event_loop: &ActiveEventLoop) -> Result<()> {
        let attrs = Window::default_attributes()
            .with_title(self.config.title.clone())
            .with_inner_size(LogicalSize::new(self.config.size.0, self.config.size.1));
        let window = Arc::new(
            event_loop
                .create_window(attrs)
                .context("creating the window")?,
        );
        let instance = Gpu::new_instance();
        let surface = instance
            .create_surface(window.clone())
            .context("creating the surface")?;
        let gpu = Gpu::new(instance, Some(&surface))?;

        let size = window.inner_size();
        let caps = surface.get_capabilities(&gpu.adapter);
        // Prefer an sRGB format so lighting maths stays linear.
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| f.has_srgb_suffix())
            .or_else(|| caps.formats.first().copied())
            .ok_or_else(|| anyhow!("the GPU cannot present to this window"))?;
        let mut config = surface
            .get_default_config(&gpu.adapter, size.width.max(1), size.height.max(1))
            .ok_or_else(|| anyhow!("the GPU cannot present to this window"))?;
        config.format = format;
        config.present_mode = wgpu::PresentMode::AutoVsync;
        let minimised = size.width == 0 || size.height == 0;
        if !minimised {
            surface.configure(&gpu.device, &config);
        }

        let mut renderer = Renderer::new(&gpu, format);
        self.game.setup(&gpu, &mut renderer)?;
        eprintln!("rendering with {}", gpu.backend_name());

        self.state = Some(WindowState {
            window,
            surface,
            config,
            gpu,
            renderer,
            minimised,
            retry_at: None,
        });
        self.set_grab(true);
        Ok(())
    }

    fn fail(&mut self, event_loop: &ActiveEventLoop, e: anyhow::Error) {
        self.error = Some(e);
        event_loop.exit();
    }

    fn set_grab(&mut self, grab: bool) {
        let Some(state) = &self.state else { return };
        let window = &state.window;
        if grab {
            // Locked is ideal for mouse look; Windows only supports Confined.
            let ok = window
                .set_cursor_grab(CursorGrabMode::Locked)
                .or_else(|_| window.set_cursor_grab(CursorGrabMode::Confined))
                .is_ok();
            window.set_cursor_visible(!ok);
            self.grabbed = ok;
        } else {
            let _ = window.set_cursor_grab(CursorGrabMode::None);
            window.set_cursor_visible(true);
            self.grabbed = false;
        }
        // Drop any motion gathered across the transition.
        self.input.take_mouse_delta();
    }

    fn resize(&mut self, size: PhysicalSize<u32>) {
        let Some(state) = &mut self.state else { return };
        state.minimised = size.width == 0 || size.height == 0;
        if state.minimised {
            return;
        }
        state.config.width = size.width;
        state.config.height = size.height;
        state.surface.configure(&state.gpu.device, &state.config);
    }

    fn redraw(&mut self) -> Result<()> {
        let now = Instant::now();
        let elapsed = self.last_frame.map_or(0.0, |t| (now - t).as_secs_f64());
        self.last_frame = Some(now);

        let Some(state) = &mut self.state else {
            return Ok(());
        };
        if state.minimised {
            // Don't simulate while minimised; resume without a catch-up burst.
            self.timestep.reset();
            return Ok(());
        }

        let delta = self.input.take_mouse_delta();
        if self.grabbed {
            self.game.look(delta);
        }
        let steps = self.timestep.advance(elapsed);
        for _ in 0..steps {
            self.game.update(&self.input, self.timestep.dt());
            self.input.end_tick();
        }
        self.game.sync(&state.gpu, &mut state.renderer);
        let alpha = self.timestep.alpha();
        let frame = self.game.frame(alpha);
        // Sized from the configured surface, so pixels match after a resize.
        let size = (state.config.width, state.config.height);
        self.ui.reset(size.0, size.1);
        self.game.ui(&mut self.ui, alpha);

        let (texture, reconfigure) = match state.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t) => (t, false),
            // Draw this one, then reconfigure for the next.
            wgpu::CurrentSurfaceTexture::Suboptimal(t) => (t, true),
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                state.retry_at = Some(now + RETRY_DELAY);
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Outdated => {
                state.surface.configure(&state.gpu.device, &state.config);
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Lost => {
                state.surface = state
                    .gpu
                    .instance
                    .create_surface(state.window.clone())
                    .context("recreating the lost surface")?;
                state.surface.configure(&state.gpu.device, &state.config);
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Validation => {
                eprintln!("warning: surface validation error; skipping frame");
                state.retry_at = Some(now + RETRY_DELAY);
                return Ok(());
            }
        };
        state.retry_at = None;
        let view = texture.texture.create_view(&Default::default());
        state
            .renderer
            .render_with_ui(&state.gpu, &view, size, &frame, &self.ui);
        state.window.pre_present_notify();
        state.gpu.queue.present(texture);
        if reconfigure {
            state.surface.configure(&state.gpu.device, &state.config);
        }
        Ok(())
    }
}

impl<G: Game> ApplicationHandler for App<G> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.state.is_some() {
            return;
        }
        if let Err(e) = self.init(event_loop) {
            self.fail(event_loop, e);
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => self.resize(size),
            WindowEvent::Focused(false) => {
                self.input.clear();
                self.set_grab(false);
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } if !self.grabbed => {
                self.set_grab(true);
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let PhysicalKey::Code(code) = event.physical_key else {
                    return;
                };
                let down = event.state == ElementState::Pressed;
                if code == KeyCode::Escape && down && !event.repeat {
                    if self.grabbed {
                        self.set_grab(false);
                    } else {
                        event_loop.exit();
                    }
                    return;
                }
                self.input.key(code, down);
            }
            WindowEvent::RedrawRequested => {
                if let Err(e) = self.redraw() {
                    self.fail(event_loop, e);
                }
            }
            _ => {}
        }
    }

    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
        if let DeviceEvent::MouseMotion { delta } = event
            && self.grabbed
        {
            self.input.mouse_motion(delta.0, delta.1);
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let Some(state) = &self.state else { return };
        if state.minimised {
            // Sleep until something (e.g. a restore) wakes us.
            event_loop.set_control_flow(ControlFlow::Wait);
        } else if let Some(at) = state.retry_at.filter(|&at| Instant::now() < at) {
            event_loop.set_control_flow(ControlFlow::WaitUntil(at));
        } else {
            event_loop.set_control_flow(ControlFlow::Poll);
            state.window.request_redraw();
        }
    }
}
