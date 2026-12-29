//! The windowed game loop: window, surface, input, fixed-timestep updates and
//! rendering decoupled from them.
//!
//! Mouse capture: clicking the window grabs and hides the cursor; Escape
//! releases it; Escape with the cursor already free (or closing the window) quits.
//! While [`Game::takes_escape`] is true Escape does neither and is an
//! ordinary key for the game.
//! Mouse buttons reach the game only while the cursor is grabbed: the click
//! that grabs it is swallowed, and releasing the grab releases every button.
//! The click that brings the window back from behind another is swallowed too,
//! menu or not.
//!
//! Menus: while [`Game::wants_cursor`] is true the cursor is free and
//! visible, there is no mouse look, clicks and the cursor position go to the
//! game, and Escape is an ordinary key. When it turns false again the cursor
//! is grabbed again (if the window has focus; otherwise the next click grabs
//! it as usual) and mouse motion and button state are dropped, so the view
//! does not jump and a held menu click does not become an attack.
//!
//! Frame rate: [`Game::frame_cap`] is read once per frame. Under a cap the
//! surface presents without vsync and the loop waits for each frame's turn
//! ([`crate::pacing`]); the fixed-rate ticks and the interpolation `alpha`
//! are worked out from real time as ever, so a cap changes only how many
//! frames are drawn. [`Game::wants_quit`] ends the loop.
//!
//! Fullscreen: [`Game::fullscreen`] is read when the window opens and once
//! per frame after. While it is true the window has no border or title bar
//! and covers the whole of the monitor it is on (borderless fullscreen: the
//! display's own mode is left alone, so switching to another program is as
//! quick as from a window); when it turns false the window goes back to
//! where and how big it was. F11 and Alt+Enter are the player's keys for
//! it: a fresh press of either calls [`Game::toggle_fullscreen`] and
//! reaches the game as nothing else, so Alt+Enter is not also Enter in a
//! menu. The loop changes nothing on the key itself; the game says what it
//! wants. A grabbed cursor is grabbed afresh, at the middle of the window,
//! whenever the window moves or changes size, so that it is never held at a
//! spot the window has moved out from under.
//!
//! Opening: the window is made hidden and is shown only once a frame has
//! been drawn to it, so the player never sees it empty while
//! [`Game::setup`] runs (on Windows an empty window is white, and one that
//! is to fill the screen is first seen at its windowed size). If no frame
//! can be drawn it is shown anyway after a moment. As it is shown it is
//! brought to the front, and the cursor is grabbed at its middle unless a
//! menu wants it free or the window did not get the focus.
//!
//! Losing the focus: every key and button is let go, the cursor is freed and
//! the game is told ([`Game::focus_lost`]), as it is if the window is shown
//! and does not get the focus.
//!
//! Losing the graphics card: a driver that crashes or is updated takes
//! everything on the card with it. The loop opens the card afresh and calls
//! [`Game::setup`] again; if that brings no frame up it ends in an error.
//!
//! Closing: however the loop ends (the window closed, Escape with the cursor
//! free, [`Game::wants_quit`], an error), [`Game::closing`] is called once
//! after it, so the game can write out what it must keep.

use std::{
    sync::{Arc, OnceLock},
    time::{Duration, Instant},
};

use anyhow::{Context, Result, anyhow, bail, ensure};
use glam::Vec2;
use winit::{
    application::ApplicationHandler,
    dpi::{LogicalSize, PhysicalPosition, PhysicalSize},
    event::{DeviceEvent, DeviceId, ElementState, MouseButton, MouseScrollDelta, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{CursorGrabMode, Fullscreen, Icon, Window, WindowId},
};

use crate::{
    gpu::Gpu,
    image::Image,
    input::{self, InputState},
    pacing::{self, FrameCap, FramePacer, Wait},
    renderer::FrameParams,
    renderer::Renderer,
    scene::Scene,
    timestep::FixedTimestep,
    ui::Ui,
};

/// How long to wait before asking an occluded surface for a frame again.
const RETRY_DELAY: Duration = Duration::from_millis(50);

/// How long a new window stays hidden for want of a first frame before it
/// is shown without one.
const OPEN_WAIT: Duration = Duration::from_secs(1);

/// Window and loop settings.
#[derive(Debug, Clone)]
pub struct AppConfig {
    pub title: String,
    /// Initial window size in logical pixels. On a monitor with no room for
    /// that it opens smaller, down to this many real pixels.
    pub size: (u32, u32),
    /// Simulation ticks per second.
    pub tick_hz: f64,
    /// The window's icon, for its title bar and the taskbar; without one
    /// the window has whatever the system gives a program that has none.
    /// Square and a whole multiple of 16 a side scales best.
    pub icon: Option<Image>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            title: "Soulink".into(),
            size: (1280, 720),
            tick_hz: 60.0,
            icon: None,
        }
    }
}

/// `image` as an icon the window system can take, if it will have it.
fn window_icon(image: &Image) -> Option<Icon> {
    Icon::from_rgba(image.as_bytes().to_vec(), image.width, image.height).ok()
}

/// What the engine calls into. All game rules live behind this trait.
pub trait Game {
    /// Called once the GPU is ready: upload textures and meshes here. Called
    /// again, with a new renderer, if the GPU was lost and opened afresh.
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

    /// The moving meshes to draw: enemies, items, the weapon in hand.
    /// Called once per rendered frame, after [`Game::frame`] and before
    /// [`Game::ui`], with an empty `scene`. `alpha` is as for
    /// [`Game::frame`]. The default draws nothing.
    fn scene(&self, _scene: &mut Scene, _alpha: f32) {}

    /// True while the game wants a free, visible mouse cursor (a menu is open)
    /// instead of mouse look. Checked once per frame.
    fn wants_cursor(&self) -> bool {
        false
    }

    /// True while Escape should reach the game as an ordinary key even
    /// though no menu has the cursor: something is up that Escape closes.
    /// Checked on each fresh Escape press.
    fn takes_escape(&self) -> bool {
        false
    }

    /// The player's keys and mouse have gone to another window, so nothing
    /// they do reaches the game until they are back, though the ticks go on.
    /// The default does nothing.
    fn focus_lost(&mut self) {}

    /// How fast to draw frames. Checked once per frame, so a change takes
    /// effect at once. The default is vsync.
    fn frame_cap(&self) -> FrameCap {
        FrameCap::Vsync
    }

    /// How many lines of pixels to draw the world in (see
    /// [`Renderer::set_screen_lines`]). Checked once per frame, so a change
    /// takes effect at once. The default, `None`, is as many as the window
    /// has.
    fn screen_lines(&self) -> Option<u32> {
        None
    }

    /// True while the game wants the whole screen: the window borderless
    /// and covering the monitor it is on. Checked as the window opens, so a
    /// game that wants it starts in it, and once per frame after, so a
    /// change takes effect at once. The default is a window.
    fn fullscreen(&self) -> bool {
        false
    }

    /// The player pressed F11 or Alt+Enter, the keys that switch between a
    /// window and the whole screen. The loop does not switch by itself: it
    /// only ever does as [`Game::fullscreen`] says, so change what that
    /// returns here (and keep it, if it is a setting). The press reaches
    /// the game no other way. The default does nothing.
    fn toggle_fullscreen(&mut self) {}

    /// True once the game wants to end (the player chose to quit). Checked
    /// after each frame.
    fn wants_quit(&self) -> bool {
        false
    }

    /// The 2D overlay drawn over the scene: HUD, prompts, menus, fades.
    /// Called once per rendered frame, after [`Game::frame`], with an empty
    /// `ui` sized to the window's current pixel size. `alpha` is as for
    /// [`Game::frame`]. The default draws nothing.
    fn ui(&self, _ui: &mut Ui, _alpha: f32) {}

    /// The game is ending: write out what must outlive it here. Called
    /// exactly once, after the last tick and frame, whichever way the loop
    /// ended (the window's close button, Escape with the cursor free,
    /// [`Game::wants_quit`], or an error, in a frame or anywhere else),
    /// before [`run`] returns. The default does nothing.
    fn closing(&mut self) {}
}

/// Opens a window and runs `game` until the player quits. Whatever ends
/// it, [`Game::closing`] is called once before this returns.
pub fn run<G: Game + 'static>(config: AppConfig, game: G) -> Result<()> {
    let mut app = App::new(config, game);
    // Every way out of the loop, an error included, comes back through
    // here, so the game is told it is closing in this one place.
    let ran = EventLoop::new()
        .context("creating the event loop")
        .and_then(|event_loop| {
            event_loop
                .run_app(&mut app)
                .context("running the event loop")
        });
    app.close();
    ran?;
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
    faults: Faults,
    renderer: Renderer,
    /// Zero-size (minimised) windows cannot have a configured surface.
    minimised: bool,
    /// After the surface refuses a frame (occluded, timed out), wait until
    /// this time before trying again instead of spinning.
    retry_at: Option<Instant>,
    /// A frame has been drawn to the window.
    presented: bool,
    /// The window has been shown: it is made hidden, and stays so until it
    /// has a frame on it or `show_by` has passed.
    shown: bool,
    /// When to show the window even with no frame on it.
    show_by: Instant,
}

struct App<G: Game> {
    config: AppConfig,
    game: G,
    state: Option<WindowState>,
    input: InputState,
    timestep: FixedTimestep,
    last_frame: Option<Instant>,
    grabbed: bool,
    /// The game asked for a free cursor ([`Game::wants_cursor`]) as of the
    /// last frame.
    menu_cursor: bool,
    /// Whether the window has keyboard focus.
    focused: bool,
    /// The focus came in this turn of the loop: a button going down in the
    /// same turn is the click that brought it.
    arriving: bool,
    error: Option<anyhow::Error>,
    /// The moving instances, refilled every frame; kept to reuse its memory.
    scene: Scene,
    /// The overlay draw list, refilled every frame; kept to reuse its memory.
    ui: Ui,
    /// The frame cap in force, as of the last frame.
    cap: FrameCap,
    /// When the next frame is due under it.
    pacer: FramePacer,
    /// Whether the window is borderless fullscreen ([`Game::fullscreen`]),
    /// as of the last frame.
    fullscreen: bool,
    /// [`Game::closing`] has been called.
    closed: bool,
}

/// What to ask the window for: borderless on the monitor it is on, or an
/// ordinary window.
fn fullscreen_mode(fullscreen: bool) -> Option<Fullscreen> {
    fullscreen.then_some(Fullscreen::Borderless(None))
}

/// What has gone wrong with a GPU, written as it happens.
#[derive(Clone, Default)]
struct Faults {
    /// Why the GPU was lost, once it has been.
    lost: Arc<OnceLock<String>>,
    /// The first error it gave (out of memory, say). Left to itself wgpu
    /// panics on one, and the game would never hear that it is closing.
    error: Arc<OnceLock<String>>,
}

impl Faults {
    fn watch(gpu: &Gpu) -> Self {
        let faults = Self::default();
        let Self { lost, error } = faults.clone();
        gpu.device.set_device_lost_callback(move |_, why| {
            let _ = lost.set(why);
        });
        gpu.device
            .on_uncaptured_error(Arc::new(move |e: wgpu::Error| {
                let _ = error.set(e.to_string());
            }));
        faults
    }
}

/// Height of the Windows taskbar, in logical pixels.
const TASKBAR: f64 = 48.0;

/// Shrinks and moves a new window, asked for at `size` logical pixels, so
/// that it is whole on its monitor. Left alone, 1280 x 720 at a scale of
/// 150% is as big as a 1080p screen, and opens with its foot off the end.
fn fit_to_monitor(window: &Window, size: (u32, u32)) {
    let (Some(monitor), Ok(at)) = (window.current_monitor(), window.outer_position()) else {
        return;
    };
    let (inner, outer) = (window.inner_size(), window.outer_size());
    let (inner, at) = placed(
        size,
        window.scale_factor(),
        PhysicalSize::new(outer.width - inner.width, outer.height - inner.height),
        at,
        (monitor.position(), monitor.size()),
    );
    let _ = window.request_inner_size(inner);
    window.set_outer_position(at);
}

/// The size inside its frame, and the place, of a window put by the system
/// at `at` on `monitor` (its corner and size), for [`fit_to_monitor`].
/// `frame` is what the window's borders and title add to its size.
fn placed(
    size: (u32, u32),
    scale: f64,
    frame: PhysicalSize<u32>,
    at: PhysicalPosition<i32>,
    (corner, monitor): (PhysicalPosition<i32>, PhysicalSize<u32>),
) -> (PhysicalSize<u32>, PhysicalPosition<i32>) {
    let room = (
        i64::from(monitor.width),
        i64::from(monitor.height) - (TASKBAR * scale) as i64,
    );
    let most = |room: i64, frame: u32, size: u32| {
        (room - i64::from(frame)) as f64 / f64::from(size.max(1))
    };
    let scale = scale
        .min(most(room.0, frame.width, size.0))
        .min(most(room.1, frame.height, size.1))
        .max(1.0);
    let inner = LogicalSize::new(size.0, size.1).to_physical::<u32>(scale);
    let along = |at: i32, corner: i32, room: i64, long: u32| {
        let last = i64::from(corner) + room - i64::from(long);
        i64::from(at).min(last).max(i64::from(corner)) as i32
    };
    let at = PhysicalPosition::new(
        along(at.x, corner.x, room.0, inner.width + frame.width),
        along(at.y, corner.y, room.1, inner.height + frame.height),
    );
    (inner, at)
}

/// The present mode for a frame cap: a numeric cap or none at all must not
/// wait for the display, or a cap above its refresh would mean nothing.
fn present_mode(cap: FrameCap) -> wgpu::PresentMode {
    if cap.vsync() {
        wgpu::PresentMode::AutoVsync
    } else {
        wgpu::PresentMode::AutoNoVsync
    }
}

impl<G: Game> App<G> {
    /// The loop's state before any window is open.
    fn new(config: AppConfig, game: G) -> Self {
        let timestep = FixedTimestep::new(config.tick_hz, 8);
        Self {
            config,
            game,
            state: None,
            input: InputState::default(),
            timestep,
            last_frame: None,
            grabbed: false,
            menu_cursor: false,
            focused: true,
            arriving: false,
            error: None,
            scene: Scene::new(),
            ui: Ui::default(),
            cap: FrameCap::Vsync,
            pacer: FramePacer::new(FrameCap::Vsync),
            fullscreen: false,
            closed: false,
        }
    }

    /// Tells the game it is closing, the first time only.
    fn close(&mut self) {
        if !self.closed {
            self.closed = true;
            self.game.closing();
        }
    }

    fn init(&mut self, event_loop: &ActiveEventLoop) -> Result<()> {
        let icon = self.config.icon.as_ref().and_then(window_icon);
        // Hidden until its first frame is on it (see `open`): shown now it
        // would stand empty, which on Windows is white, for as long as the
        // game's setup takes, and one that is to be fullscreen would be
        // seen as a window first, since that is applied after it is made.
        // The size is still given: it is what the window comes back to
        // when fullscreen is left.
        self.fullscreen = self.game.fullscreen();
        let attrs = Window::default_attributes()
            .with_title(self.config.title.clone())
            .with_visible(false)
            .with_inner_size(LogicalSize::new(self.config.size.0, self.config.size.1))
            .with_window_icon(icon.clone());
        // Windows keeps a second, larger icon for the taskbar and Alt+Tab.
        #[cfg(windows)]
        let attrs = {
            use winit::platform::windows::WindowAttributesExtWindows;
            attrs.with_taskbar_icon(icon)
        };
        let window = Arc::new(
            event_loop
                .create_window(attrs)
                .context("creating the window")?,
        );
        fit_to_monitor(&window, self.config.size);
        window.set_fullscreen(fullscreen_mode(self.fullscreen));
        self.state = Some(self.open_gpu(window)?);
        // The cursor is grabbed when the window is shown: grabbed now it
        // would be held by a window nobody can see.
        Ok(())
    }

    /// Opens the GPU for `window` and has the game set up on it.
    fn open_gpu(&mut self, window: Arc<Window>) -> Result<WindowState> {
        let instance = Gpu::new_instance();
        let surface = instance
            .create_surface(window.clone())
            .context("creating the surface")?;
        let gpu = Gpu::new(instance, Some(&surface))?;
        let faults = Faults::watch(&gpu);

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
        self.cap = self.game.frame_cap();
        self.pacer = FramePacer::new(self.cap);
        config.present_mode = present_mode(self.cap);
        let minimised = size.width == 0 || size.height == 0;
        if !minimised {
            surface.configure(&gpu.device, &config);
        }

        let mut renderer = Renderer::new(&gpu, format);
        self.game.setup(&gpu, &mut renderer)?;
        eprintln!("rendering with {}", gpu.backend_name());

        Ok(WindowState {
            window,
            surface,
            config,
            gpu,
            faults,
            renderer,
            minimised,
            retry_at: None,
            presented: false,
            shown: false,
            show_by: Instant::now() + OPEN_WAIT,
        })
    }

    /// Opens the GPU afresh if it was lost, which nothing drawn since would
    /// show for. One lost again before it has drawn a frame is given up on.
    fn regain_gpu(&mut self) -> Result<()> {
        let Some(old) = self.state.take_if(|s| s.faults.lost.get().is_some()) else {
            return Ok(());
        };
        let why = old.faults.lost.get().cloned().unwrap_or_default();
        ensure!(old.presented, "the graphics card stopped working ({why})");
        eprintln!("the graphics card was lost ({why}); opening it again");
        let (window, shown) = (old.window.clone(), old.shown);
        // Before the new one is made: a window has one swap chain at a time.
        drop(old);
        let state = self
            .open_gpu(window)
            .context("opening the graphics card again after it was lost")?;
        self.state = Some(WindowState { shown, ..state });
        // The time it took is not to be caught up on.
        self.last_frame = None;
        Ok(())
    }

    /// One turn of the loop while the window is still hidden: draws a
    /// frame to it and, once one is on it, shows it and grabs the cursor.
    /// The frame is drawn from here because a hidden window is never asked
    /// to redraw (on Windows at least), and it is drawn in the loop, not
    /// as the window is made, because by now the sizes the window went
    /// through on its way to fullscreen have all been reported.
    fn open(&mut self, event_loop: &ActiveEventLoop) {
        event_loop.set_control_flow(ControlFlow::Poll);
        if let Err(e) = self.redraw() {
            self.fail(event_loop, e);
            return;
        }
        if self.game.wants_quit() {
            event_loop.exit();
            return;
        }
        let Some(state) = &mut self.state else { return };
        if !state.presented && Instant::now() < state.show_by {
            return;
        }
        state.shown = true;
        state.window.set_visible(true);
        crate::pacing::give_way(false);
        // A window made in plain sight comes to the front with the focus.
        // This one was hidden while the game set up, a hidden window can
        // lose the foreground, and showing it does not bring it back (seen
        // on Windows: the game opened with the keyboard elsewhere), so it
        // is asked for. No event tells of a window that fails to get it.
        state.window.focus_window();
        self.focused = state.window.has_focus();
        if grabs_on_opening(self.focused, self.menu_cursor) {
            // Grabbed and then grabbed afresh at the middle: the first
            // grab holds the cursor wherever it happens to be, which may
            // be outside the window.
            self.set_grab(true);
            self.regrab();
        }
        if !self.focused {
            self.game.focus_lost();
        }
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
            // Button-up events are not passed on while released, so let go now.
            self.input.release_mouse_buttons();
        }
        // Drop any motion gathered across the transition.
        self.input.take_mouse_delta();
    }

    /// The window got the focus or lost it.
    fn focus(&mut self, focused: bool) {
        self.focused = focused;
        self.arriving = focused;
        if focused {
            return;
        }
        self.input.clear();
        self.set_grab(false);
        // Until the window is shown, [`App::open`] has yet to ask for the
        // focus, and tells the game itself if it does not get it.
        if self.state.as_ref().is_none_or(|s| s.shown) {
            self.game.focus_lost();
        }
    }

    /// A key went down or up, and typed `text` if any. `synthetic` is one
    /// made up by the window system as the focus comes or goes, for a key
    /// held at the time: it was pressed in another window (the Escape that
    /// closed that one, say) and is no press in this, nor types anything.
    /// True if it asks to quit.
    fn key(
        &mut self,
        code: KeyCode,
        down: bool,
        repeat: bool,
        synthetic: bool,
        text: Option<&str>,
    ) -> bool {
        if down && synthetic {
            self.input.key_already_down(code);
            return false;
        }
        let alt = self.input.is_held(KeyCode::AltLeft) || self.input.is_held(KeyCode::AltRight);
        if down && is_fullscreen_key(code, alt) {
            // Held down it repeats; only the first press counts.
            if !repeat {
                self.game.toggle_fullscreen();
            }
            return false;
        }
        if code == KeyCode::Escape && down && !repeat {
            let to_game = self.menu_cursor || self.game.takes_escape();
            match route_escape(self.grabbed, to_game) {
                EscapeAction::ToGame => {}
                EscapeAction::Release => {
                    self.set_grab(false);
                    return false;
                }
                EscapeAction::Quit => return true,
            }
        }
        self.input.key(code, down);
        if down {
            // Not every system makes the same text of Backspace.
            let text = if code == KeyCode::Backspace {
                Some("\u{8}")
            } else {
                text
            };
            self.input.type_text(text.unwrap_or_default());
        }
        false
    }

    /// A mouse button went down or up.
    fn button(&mut self, button: MouseButton, pressed: bool) {
        match route_button(self.grabbed, self.menu_cursor, button, pressed) {
            // The click was to get back to the game, not at whatever was
            // under it.
            ButtonRoute::Game(_) if pressed && self.arriving => {}
            ButtonRoute::Game(button) => self.input.mouse_button(button, pressed),
            // This click only grabs the cursor; the game never sees it.
            ButtonRoute::Grab => self.set_grab(true),
            ButtonRoute::Ignore => {}
        }
    }

    /// Grabs a grabbed cursor afresh at the middle of the window, after
    /// the window moved or changed size. The grab holds the cursor at one
    /// spot of the screen (or within the window's old bounds), and going
    /// into or out of fullscreen, or to another monitor by Win+Shift+Right,
    /// can leave that spot outside the window, where the next click would
    /// land on whatever is there and take the focus away.
    fn regrab(&mut self) {
        if !self.grabbed {
            return;
        }
        let Some(state) = &self.state else { return };
        let window = &state.window;
        let size = window.inner_size();
        // Minimised, which it may be a moment before it is told of.
        if size.width == 0 || size.height == 0 {
            return;
        }
        // Let go first: a held cursor cannot be moved.
        let _ = window.set_cursor_grab(CursorGrabMode::None);
        let _ = window.set_cursor_position(PhysicalPosition::new(size.width / 2, size.height / 2));
        self.set_grab(true);
    }

    /// Applies a change in [`Game::fullscreen`]. Called once per frame. The
    /// surface follows by the resize the window then reports.
    fn sync_fullscreen(&mut self) {
        let fullscreen = self.game.fullscreen();
        if fullscreen == self.fullscreen {
            return;
        }
        self.fullscreen = fullscreen;
        if let Some(state) = &self.state {
            state.window.set_fullscreen(fullscreen_mode(fullscreen));
        }
    }

    /// Applies a change in [`Game::wants_cursor`]. Called once per frame.
    fn sync_cursor_mode(&mut self) {
        let wants = self.game.wants_cursor();
        if wants == self.menu_cursor {
            return;
        }
        self.menu_cursor = wants;
        if wants {
            self.set_grab(false);
        } else {
            // Whatever the menu was clicked with must not reach the game as a
            // fresh press or a hold, and motion over the menu is not look.
            self.input.release_mouse_buttons();
            self.input.take_mouse_delta();
            if self.focused {
                self.set_grab(true);
            }
        }
    }

    fn resize(&mut self, size: PhysicalSize<u32>) {
        let Some(state) = &mut self.state else { return };
        state.minimised = size.width == 0 || size.height == 0;
        if state.minimised {
            return;
        }
        // The size it already has (as when the window is shown): leave the
        // surface be, so the frame that is on it stays on it.
        if (state.config.width, state.config.height) == (size.width, size.height) {
            return;
        }
        state.config.width = size.width;
        state.config.height = size.height;
        state.surface.configure(&state.gpu.device, &state.config);
    }

    /// Applies a change in [`Game::frame_cap`]: the new beat, and the
    /// present mode it needs. Called once per frame.
    fn sync_frame_cap(&mut self) {
        let cap = self.game.frame_cap();
        if cap == self.cap {
            return;
        }
        self.cap = cap;
        self.pacer.set_cap(cap);
        let Some(state) = &mut self.state else { return };
        let mode = present_mode(cap);
        if state.config.present_mode != mode {
            state.config.present_mode = mode;
            if !state.minimised {
                state.surface.configure(&state.gpu.device, &state.config);
            }
        }
    }

    fn redraw(&mut self) -> Result<()> {
        let now = Instant::now();
        // A redraw the system asked for before this frame's turn under a
        // cap: skip it; about_to_wait asks again when the frame is due.
        if !self.pacer.is_due(now) {
            return Ok(());
        }
        let elapsed = self.last_frame.map_or(0.0, |t| (now - t).as_secs_f64());
        self.last_frame = Some(now);

        if self.state.is_none() {
            return Ok(());
        }
        self.regain_gpu()?;
        self.sync_cursor_mode();
        self.sync_fullscreen();
        self.sync_frame_cap();
        self.pacer.frame_started(now);
        let Some(state) = &mut self.state else {
            return Ok(());
        };
        if let Some(e) = state.faults.error.get() {
            bail!("the graphics card could not go on: {e}");
        }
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
        self.scene.clear();
        self.game.scene(&mut self.scene, alpha);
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
        state.renderer.set_screen_lines(self.game.screen_lines());
        state
            .renderer
            .render_scene(&state.gpu, &view, size, &frame, &self.scene, &self.ui);
        state.window.pre_present_notify();
        state.gpu.queue.present(texture);
        state.presented = true;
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
            WindowEvent::Resized(size) => {
                self.resize(size);
                self.regrab();
            }
            WindowEvent::Moved(_) => self.regrab(),
            WindowEvent::Focused(focused) => self.focus(focused),
            WindowEvent::CursorMoved { position, .. } => {
                self.input
                    .set_cursor_pos(Some(Vec2::new(position.x as f32, position.y as f32)));
            }
            WindowEvent::CursorLeft { .. } => self.input.set_cursor_pos(None),
            WindowEvent::MouseInput { state, button, .. } => {
                self.button(button, state == ElementState::Pressed);
            }
            // As the buttons: only while the game has the cursor or a menu.
            WindowEvent::MouseWheel { delta, .. } if self.grabbed || self.menu_cursor => {
                self.input.mouse_wheel(wheel_notches(delta));
            }
            WindowEvent::KeyboardInput {
                event,
                is_synthetic,
                ..
            } => {
                let PhysicalKey::Code(code) = event.physical_key else {
                    return;
                };
                let down = event.state == ElementState::Pressed;
                let text = event.text.as_deref();
                if self.key(code, down, event.repeat, is_synthetic, text) {
                    event_loop.exit();
                }
            }
            WindowEvent::RedrawRequested => {
                if let Err(e) = self.redraw() {
                    self.fail(event_loop, e);
                } else if self.game.wants_quit() {
                    event_loop.exit();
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
        self.arriving = false;
        let Some(state) = &self.state else { return };
        if !state.shown {
            self.open(event_loop);
            return;
        }
        if state.minimised {
            // Sleep until something (e.g. a restore) wakes us.
            event_loop.set_control_flow(ControlFlow::Wait);
        } else if let Some(at) = state.retry_at.filter(|&at| Instant::now() < at) {
            event_loop.set_control_flow(ControlFlow::WaitUntil(at));
        } else {
            // Under a frame cap: sleep (still handling input) until just
            // before the frame's turn, then spin the last stretch, since
            // timed waits overshoot.
            match pacing::wait_for(Instant::now(), self.pacer.deadline()) {
                Wait::Until(at) => {
                    event_loop.set_control_flow(ControlFlow::WaitUntil(at));
                    return;
                }
                Wait::Spin(at) => pacing::spin_until(at),
                Wait::Ready => {}
            }
            event_loop.set_control_flow(ControlFlow::Poll);
            state.window.request_redraw();
        }
    }
}

/// Pixels a touchpad scrolls for what a wheel does in one notch.
const PIXELS_A_NOTCH: f64 = 40.0;

/// How many notches of the wheel `delta` is, above 0 away from the player.
fn wheel_notches(delta: MouseScrollDelta) -> f32 {
    match delta {
        MouseScrollDelta::LineDelta(_, y) => y,
        MouseScrollDelta::PixelDelta(p) => (p.y / PIXELS_A_NOTCH) as f32,
    }
}

/// Where a mouse button event goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ButtonRoute {
    /// To the game's [`InputState`].
    Game(input::MouseButton),
    /// Grab the cursor; the game does not see this click.
    Grab,
    Ignore,
}

/// Mouse buttons reach the game while the cursor is grabbed or a menu has it.
/// Otherwise (released with Escape or by losing focus) a left press only
/// grabs the cursor again. Buttons other than left, right and middle are
/// ignored.
fn route_button(grabbed: bool, menu: bool, button: MouseButton, pressed: bool) -> ButtonRoute {
    if grabbed || menu {
        match button {
            MouseButton::Left => ButtonRoute::Game(input::MouseButton::Left),
            MouseButton::Right => ButtonRoute::Game(input::MouseButton::Right),
            MouseButton::Middle => ButtonRoute::Game(input::MouseButton::Middle),
            _ => ButtonRoute::Ignore,
        }
    } else if pressed && button == MouseButton::Left {
        ButtonRoute::Grab
    } else {
        ButtonRoute::Ignore
    }
}

/// Whether the cursor is grabbed as the window is first shown: only if the
/// window has the focus, and not while a menu wants the cursor free (the
/// frame drawn before the window was shown has already asked the game).
fn grabs_on_opening(focused: bool, menu: bool) -> bool {
    focused && !menu
}

/// Whether a key going down asks to switch between a window and the whole
/// screen: F11, or Enter (either one) while Alt is held.
fn is_fullscreen_key(code: KeyCode, alt: bool) -> bool {
    match code {
        KeyCode::F11 => true,
        KeyCode::Enter | KeyCode::NumpadEnter => alt,
        _ => false,
    }
}

/// What a fresh Escape press does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EscapeAction {
    /// An ordinary key for the game (a menu is open and may close on it, or
    /// the game has asked for it).
    ToGame,
    /// Release the grabbed cursor.
    Release,
    Quit,
}

fn route_escape(grabbed: bool, to_game: bool) -> EscapeAction {
    if to_game {
        EscapeAction::ToGame
    } else if grabbed {
        EscapeAction::Release
    } else {
        EscapeAction::Quit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A game that only counts how often it is told it is closing or has
    /// lost the focus, and keeps whether it wants the whole screen.
    #[derive(Default)]
    struct Closer {
        closings: u32,
        focus_losses: u32,
        fullscreen: bool,
    }

    impl Game for Closer {
        fn setup(&mut self, _: &Gpu, _: &mut Renderer) -> Result<()> {
            Ok(())
        }
        fn look(&mut self, _: Vec2) {}
        fn update(&mut self, _: &InputState, _: f32) {}
        fn frame(&self, _: f32) -> FrameParams {
            unreachable!("no frame is drawn without a window")
        }
        fn fullscreen(&self) -> bool {
            self.fullscreen
        }
        fn toggle_fullscreen(&mut self) {
            self.fullscreen = !self.fullscreen;
        }
        fn focus_lost(&mut self) {
            self.focus_losses += 1;
        }
        fn closing(&mut self) {
            self.closings += 1;
        }
    }

    #[test]
    fn f11_and_alt_enter_are_the_fullscreen_keys() {
        for alt in [false, true] {
            assert!(is_fullscreen_key(KeyCode::F11, alt));
        }
        for enter in [KeyCode::Enter, KeyCode::NumpadEnter] {
            assert!(is_fullscreen_key(enter, true));
            assert!(!is_fullscreen_key(enter, false), "Enter alone is Enter");
        }
        for other in [
            KeyCode::F10,
            KeyCode::F12,
            KeyCode::Space,
            KeyCode::Escape,
            KeyCode::AltLeft,
            KeyCode::Tab,
        ] {
            for alt in [false, true] {
                assert!(!is_fullscreen_key(other, alt), "{other:?}");
            }
        }
    }

    /// `cargo test -p engine a_gpu_s_errors -- --ignored`.
    #[test]
    #[ignore = "needs a GPU"]
    fn a_gpu_s_errors_and_its_loss_are_noticed() {
        let gpu = match Gpu::new(Gpu::new_instance(), None) {
            Ok(g) => g,
            Err(e) => {
                eprintln!("no GPU adapter, skipping: {e:#}");
                return;
            }
        };
        let Faults { lost, error } = Faults::watch(&gpu);
        let _ = gpu.device.poll(wgpu::PollType::Poll);
        assert_eq!((lost.get(), error.get()), (None, None));
        let _ = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: u64::MAX,
            usage: wgpu::BufferUsages::VERTEX,
            mapped_at_creation: false,
        });
        assert!(error.get().is_some(), "and no panic");
        assert_eq!(lost.get(), None);
        gpu.device.destroy();
        let _ = gpu.device.poll(wgpu::PollType::Poll);
        assert!(lost.get().is_some());
    }

    #[test]
    fn fullscreen_is_borderless_on_the_window_s_own_monitor() {
        assert_eq!(fullscreen_mode(false), None);
        assert_eq!(fullscreen_mode(true), Some(Fullscreen::Borderless(None)));
    }

    #[test]
    fn a_new_window_is_whole_on_its_monitor() {
        // The frame of a Windows 11 window, by the scale of the display.
        let frame = |scale: f64| PhysicalSize::new((16.0 * scale) as u32, (39.0 * scale) as u32);
        for (w, h, scale) in [
            (1920, 1080, 1.0),
            (1920, 1080, 1.25),
            (1920, 1080, 1.5),
            (2560, 1440, 2.0),
            (3840, 2160, 3.0),
            (3440, 1440, 1.0),
        ] {
            let monitor = (
                PhysicalPosition::new(-w, 40),
                PhysicalSize::new(w as u32, h as u32),
            );
            let at = PhysicalPosition::new(-w + 234, 40 + 234);
            let (inner, at) = placed((1280, 720), scale, frame(scale), at, monitor);
            let what = format!("{w}x{h} at {scale}: {inner:?} at {at:?}");
            let foot = at.y + (inner.height + frame(scale).height) as i32;
            assert!(at.x >= -w && at.y >= 40, "{what}");
            assert!(
                at.x + (inner.width + frame(scale).width) as i32 <= 0,
                "{what}"
            );
            assert!(foot <= 40 + h - (TASKBAR * scale) as i32, "{what}");
            assert!(inner.width >= 1280 && inner.height >= 720, "{what}");
            let shape = f64::from(inner.width) / f64::from(inner.height);
            assert!((shape - 16.0 / 9.0).abs() < 0.01, "{what}");
        }
        // Where there is room it is left at the size and place it had.
        let roomy = (PhysicalPosition::new(0, 0), PhysicalSize::new(1920, 1080));
        let at = PhysicalPosition::new(130, 130);
        assert_eq!(
            placed((1280, 720), 1.0, frame(1.0), at, roomy),
            (PhysicalSize::new(1280, 720), at)
        );
        // Never under the size asked for in real pixels, though it hangs off
        // the end: its top is on the screen, to move it by.
        let small = (PhysicalPosition::new(0, 0), PhysicalSize::new(1024, 600));
        assert_eq!(
            placed((1280, 720), 1.0, frame(1.0), at, small),
            (PhysicalSize::new(1280, 720), PhysicalPosition::new(0, 0))
        );
    }

    #[test]
    fn the_loop_follows_the_game_into_and_out_of_fullscreen() {
        // No window is open here, so only what the loop keeps is seen.
        let mut app = App::new(AppConfig::default(), Closer::default());
        assert!(!app.fullscreen, "a window unless the game says otherwise");
        app.sync_fullscreen();
        assert!(!app.fullscreen);
        app.game.toggle_fullscreen();
        assert!(!app.fullscreen, "not until the frame that asks the game");
        app.sync_fullscreen();
        assert!(app.fullscreen);
        app.sync_fullscreen();
        assert!(app.fullscreen, "asking again changes nothing");
        app.game.toggle_fullscreen();
        app.sync_fullscreen();
        assert!(!app.fullscreen);
        // With no cursor grabbed, or no window, a regrab does nothing.
        app.regrab();
        app.grabbed = true;
        app.regrab();
    }

    #[test]
    fn keys_held_as_the_focus_comes_are_no_presses() {
        let mut app = App::new(AppConfig::default(), Closer::default());
        for key in [KeyCode::Escape, KeyCode::F11, KeyCode::KeyW] {
            assert!(
                !app.key(key, true, false, true, None),
                "{key:?} does not quit"
            );
            assert!(app.input.is_held(key) && !app.input.was_pressed(key));
        }
        assert!(!app.game.fullscreen);
        // Let go, which may be told either way, and pressed for real.
        for (key, synthetic) in [(KeyCode::Escape, true), (KeyCode::KeyW, false)] {
            app.key(key, false, false, synthetic, None);
            assert!(!app.input.is_held(key), "{key:?}");
        }
        app.key(KeyCode::KeyW, true, false, false, None);
        assert!(app.input.was_pressed(KeyCode::KeyW));
        app.key(KeyCode::F11, true, false, false, None);
        assert!(app.game.fullscreen);
        assert!(app.key(KeyCode::Escape, true, false, false, None));
    }

    #[test]
    fn a_key_held_types_over_and_over_and_presses_once() {
        let mut app = App::new(AppConfig::default(), Closer::default());
        // Held as the focus came: typed in another window, not this.
        app.key(KeyCode::KeyA, true, false, true, Some("a"));
        assert_eq!(app.input.typed(), "");
        for repeat in [false, true, true] {
            app.key(KeyCode::KeyO, true, repeat, false, Some("o"));
        }
        app.key(KeyCode::KeyO, false, false, false, None);
        // Whatever the system makes of it, and nothing made of the others.
        for text in [Some("\u{7f}"), None] {
            app.key(KeyCode::Backspace, true, true, false, text);
        }
        app.key(KeyCode::ShiftLeft, true, false, false, None);
        app.key(KeyCode::F11, true, false, false, None);
        assert_eq!(app.input.typed(), "ooo\u{8}\u{8}");
        app.input.end_tick();
        app.key(KeyCode::KeyO, true, false, false, Some("o"));
        app.input.end_tick();
        app.key(KeyCode::KeyO, true, true, false, Some("o"));
        assert!(
            !app.input.was_pressed(KeyCode::KeyO),
            "a repeat is no press"
        );
        assert_eq!(app.input.typed(), "o");
        app.focus(false);
        assert_eq!(app.input.typed(), "");
    }

    #[test]
    fn the_game_is_told_when_the_focus_goes_and_not_when_it_comes() {
        let mut app = App::new(AppConfig::default(), Closer::default());
        app.focus(true);
        assert_eq!(app.game.focus_losses, 0);
        app.input.key(KeyCode::KeyW, true);
        app.focus(false);
        assert_eq!(app.game.focus_losses, 1);
        assert!(!app.focused && !app.input.is_held(KeyCode::KeyW));
        app.focus(true);
        assert_eq!(app.game.focus_losses, 1);
        assert!(app.focused);
    }

    #[test]
    fn the_click_that_brings_the_window_back_is_swallowed() {
        let mut app = App::new(AppConfig::default(), Closer::default());
        app.menu_cursor = true;
        app.focus(false);
        app.focus(true);
        app.button(MouseButton::Left, true);
        let left = input::MouseButton::Left;
        assert!(!app.input.mouse_pressed(left) && !app.input.mouse_held(left));
        app.button(MouseButton::Left, false);
        // The next turn of the loop, as `about_to_wait` has it.
        app.arriving = false;
        app.button(MouseButton::Left, true);
        assert!(app.input.mouse_pressed(left), "the next is a click");
    }

    #[test]
    fn the_game_is_told_it_is_closing_exactly_once() {
        let mut app = App::new(AppConfig::default(), Closer::default());
        assert_eq!(app.game.closings, 0, "not before the loop ends");
        app.close();
        assert_eq!(app.game.closings, 1);
        app.close();
        app.close();
        assert_eq!(app.game.closings, 1, "never twice");
    }

    #[test]
    fn a_new_loop_ticks_at_the_configured_rate() {
        let config = AppConfig {
            tick_hz: 30.0,
            ..Default::default()
        };
        let app = App::new(config, Closer::default());
        assert!((app.timestep.dt() - 1.0 / 30.0).abs() < 1e-6);
        assert!(app.config.icon.is_none(), "no icon unless one is given");
    }

    #[test]
    fn an_icon_must_be_as_big_as_it_says() {
        let image = Image::new(32, 32, [200, 120, 40, 255]);
        assert!(window_icon(&image).is_some());
        let short = Image {
            width: 32,
            height: 32,
            pixels: vec![[0; 4]; 10],
        };
        assert!(window_icon(&short).is_none(), "refused, not a crash");
    }

    #[test]
    fn buttons_reach_the_game_when_grabbed_or_in_a_menu() {
        for (grabbed, menu) in [(true, false), (false, true)] {
            assert_eq!(
                route_button(grabbed, menu, MouseButton::Left, true),
                ButtonRoute::Game(input::MouseButton::Left)
            );
            assert_eq!(
                route_button(grabbed, menu, MouseButton::Right, false),
                ButtonRoute::Game(input::MouseButton::Right)
            );
            assert_eq!(
                route_button(grabbed, menu, MouseButton::Middle, true),
                ButtonRoute::Game(input::MouseButton::Middle)
            );
            for other in [
                MouseButton::Back,
                MouseButton::Forward,
                MouseButton::Other(7),
            ] {
                assert_eq!(
                    route_button(grabbed, menu, other, true),
                    ButtonRoute::Ignore
                );
            }
        }
    }

    #[test]
    fn a_wheel_and_a_touchpad_turn_the_same_way() {
        assert_eq!(wheel_notches(MouseScrollDelta::LineDelta(3.0, 1.0)), 1.0);
        assert_eq!(wheel_notches(MouseScrollDelta::LineDelta(0.0, -2.0)), -2.0);
        let pixels = |y| MouseScrollDelta::PixelDelta(PhysicalPosition::new(7.0, y));
        assert_eq!(wheel_notches(pixels(PIXELS_A_NOTCH)), 1.0);
        assert_eq!(wheel_notches(pixels(-PIXELS_A_NOTCH / 2.0)), -0.5);
    }

    #[test]
    fn the_cursor_is_grabbed_on_opening_only_into_play_with_the_focus() {
        assert!(grabs_on_opening(true, false));
        assert!(!grabs_on_opening(true, true), "a menu keeps its cursor");
        assert!(!grabs_on_opening(false, false), "not for a window behind");
        assert!(!grabs_on_opening(false, true));
    }

    #[test]
    fn regrab_click_is_swallowed() {
        assert_eq!(
            route_button(false, false, MouseButton::Left, true),
            ButtonRoute::Grab
        );
        // Its release, and other buttons, go nowhere.
        assert_eq!(
            route_button(false, false, MouseButton::Left, false),
            ButtonRoute::Ignore
        );
        assert_eq!(
            route_button(false, false, MouseButton::Right, true),
            ButtonRoute::Ignore
        );
    }

    #[test]
    fn escape_in_a_menu_is_an_ordinary_key() {
        assert_eq!(route_escape(false, true), EscapeAction::ToGame);
        assert_eq!(route_escape(true, true), EscapeAction::ToGame);
        assert_eq!(route_escape(true, false), EscapeAction::Release);
        assert_eq!(route_escape(false, false), EscapeAction::Quit);
    }
}
