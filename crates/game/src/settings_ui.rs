//! The pause screen: Escape stops the dungeon and puts up a small panel
//! over it with the settings ([`crate::settings`]) and the way out.
//!
//! From the top: Resume, the frame rate cap, the screen lines (how many
//! lines of pixels the world is drawn in, for an older look), Fullscreen
//! (whether the game covers the whole screen or runs in a window, On or
//! Off), mouse sensitivity, volume, music (the music's own volume under
//! that), Discord (whether Discord is told what the player is doing, On or
//! Off), Check for updates (whether the game looks for a newer release when
//! it starts, On or Off), Main menu and Quit. Main menu leaves the run for
//! the list of characters (the game saves the run on the way out, as it
//! does on Quit; a small line under the rows says so). The mouse clicks a row, steps the frame rate, the screen
//! lines, Fullscreen, Discord and Check for updates with the arrows either
//! side of their values and drags the sliders; the keyboard moves up and
//! down the rows, changes the one picked with left and right (held, a slider
//! keeps going) and takes Resume, Main menu or Quit with Enter. Escape
//! resumes. Enter or a click on a stepped row goes round its choices. The
//! Discord application id the settings file may hold is never shown here.
//!
//! The same screen, headed Settings, comes up from the characters screen,
//! where there is no run: Back is there in Resume's and Main menu's place,
//! and nothing is said of saving ([`PauseMenu::show_settings`]).
//!
//! While the screen is up nothing in the dungeon moves or ticks at all: the
//! world hands each tick here instead ([`World::tick_pause`]). Every change
//! takes effect at once and is written to the settings file as it is made
//! (a slider when it is let go).
//!
//! Drawn in the inventory screen's style: aged boards in an iron frame,
//! leather plates, a brass frame round the row picked. Input handling is
//! pure ([`PauseMenu::update`] over a [`PauseInput`]) so it is tested
//! without a window.

use std::cell::Cell;

use engine::{Color, FrameCap, InputState, KeyCode, MouseButton, Ui, glam::Vec2, ui::fitted};

use crate::{
    hud::{self, Lettering},
    inventory_ui::{
        BLOOD_BRIGHT, BONE, BRONZE, BRONZE_DK, DIM_TEXT, GOLD, Rect, SELECT, SHEEN, board_panel,
        leather_plate,
    },
    menu::VERSION,
    settings::{SENSITIVITY_MAX, SENSITIVITY_MIN, Settings, VOLUME_MAX},
    sound::{Cue, Listener, SoundId},
    textures::panels,
    trim,
    world::{Phase, World},
};

/// How much the dungeon behind the screen is darkened (0 to 1), as under
/// the inventory.
const DIM: f32 = 0.62;
/// Seconds a slider key must be held before the slider starts to run, and
/// then between its steps.
const REPEAT_DELAY: f32 = 0.35;
const REPEAT_EVERY: f32 = 0.05;
/// Seconds between the volume's test sounds while it is being changed.
const PREVIEW_EVERY: f32 = 0.12;
/// The steps the keyboard moves the volume and the music by, in percent.
const VOLUME_KEY_STEP: i64 = 5;

/// One line of the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Row {
    Resume,
    FrameRate,
    /// How many lines of pixels the world is drawn in.
    ScreenLines,
    /// Whether the game covers the whole screen.
    Fullscreen,
    Sensitivity,
    Volume,
    /// The music's own volume, under the master's.
    Music,
    /// Whether Discord is told what the player is doing.
    Discord,
    /// Whether the game looks for a newer release when it starts.
    Updates,
    /// Leave the run for the list of characters.
    MainMenu,
    /// Back to the characters screen, when it was opened from there.
    Back,
    Quit,
}

impl Row {
    /// The rows over a run.
    pub const ALL: [Row; 11] = [
        Row::Resume,
        Row::FrameRate,
        Row::ScreenLines,
        Row::Fullscreen,
        Row::Sensitivity,
        Row::Volume,
        Row::Music,
        Row::Discord,
        Row::Updates,
        Row::MainMenu,
        Row::Quit,
    ];

    /// The rows over the characters screen.
    pub const FRONT: [Row; 10] = [
        Row::FrameRate,
        Row::ScreenLines,
        Row::Fullscreen,
        Row::Sensitivity,
        Row::Volume,
        Row::Music,
        Row::Discord,
        Row::Updates,
        Row::Back,
        Row::Quit,
    ];

    fn index(self, rows: &[Row]) -> usize {
        rows.iter().position(|&r| r == self).unwrap_or(0)
    }

    fn label(self) -> &'static str {
        match self {
            Row::Resume => "Resume",
            Row::FrameRate => "Frame rate",
            Row::ScreenLines => "Screen lines",
            Row::Fullscreen => "Fullscreen",
            Row::Sensitivity => "Mouse sensitivity",
            Row::Volume => "Volume",
            Row::Music => "Music",
            Row::Discord => "Discord",
            Row::Updates => "Check for updates",
            Row::MainMenu => "Main menu",
            Row::Back => "Back",
            Row::Quit => "Quit",
        }
    }

    /// Whether the row is a choice taken with Enter or a click, its label
    /// centred, rather than a setting.
    fn is_choice(self) -> bool {
        matches!(self, Row::Resume | Row::MainMenu | Row::Back | Row::Quit)
    }

    /// The step arrows on this row, if it has them: 0 the frame rate, 1 the
    /// screen lines, 2 Fullscreen, 3 Discord, 4 Check for updates.
    fn stepper(self) -> Option<usize> {
        match self {
            Row::FrameRate => Some(0),
            Row::ScreenLines => Some(1),
            Row::Fullscreen => Some(2),
            Row::Discord => Some(3),
            Row::Updates => Some(4),
            _ => None,
        }
    }

    /// The slider on this row, if it has one: 0 sensitivity, 1 volume,
    /// 2 music.
    fn slider(self) -> Option<usize> {
        match self {
            Row::Sensitivity => Some(0),
            Row::Volume => Some(1),
            Row::Music => Some(2),
            _ => None,
        }
    }
}

/// The frame cap as the screen shows it.
pub fn fps_label(cap: FrameCap) -> String {
    match cap {
        FrameCap::Vsync => "VSync".to_string(),
        FrameCap::Fps(n) => format!("{n} FPS"),
        FrameCap::Unlimited => "Unlimited".to_string(),
    }
}

/// The screen lines as the screen shows them.
pub fn screen_lines_label(lines: Option<u32>) -> String {
    lines.map_or_else(|| "Native".to_string(), |n| n.to_string())
}

/// Fullscreen, Discord and Check for updates as the screen shows them.
pub fn on_off_label(on: bool) -> &'static str {
    if on { "On" } else { "Off" }
}

/// How far along its slider (0 to 1) a setting stands.
fn slider_fill(row: Row, s: &Settings) -> f32 {
    match row {
        Row::Sensitivity => (s.sensitivity - SENSITIVITY_MIN) / (SENSITIVITY_MAX - SENSITIVITY_MIN),
        Row::Volume => s.volume as f32 / VOLUME_MAX as f32,
        Row::Music => s.music as f32 / VOLUME_MAX as f32,
        _ => 0.0,
    }
}

/// Sets `row`'s setting to the point `t` (0 to 1) along its slider. True if
/// it changed.
fn set_from_slider(row: Row, s: &mut Settings, t: f32) -> bool {
    let t = t.clamp(0.0, 1.0);
    match row {
        Row::Sensitivity => {
            s.set_sensitivity(SENSITIVITY_MIN + t * (SENSITIVITY_MAX - SENSITIVITY_MIN))
        }
        Row::Volume => s.set_volume((t * VOLUME_MAX as f32).round() as i64),
        Row::Music => s.set_music((t * VOLUME_MAX as f32).round() as i64),
        _ => false,
    }
}

/// Moves `row`'s setting one step left (`dir` -1) or right (1). True if it
/// changed.
fn step(row: Row, s: &mut Settings, dir: i32) -> bool {
    match row {
        Row::FrameRate => s.step_fps(dir, false),
        Row::ScreenLines => s.step_screen_lines(dir, false),
        Row::Sensitivity => s.step_sensitivity(dir),
        Row::Volume => s.set_volume(i64::from(s.volume) + VOLUME_KEY_STEP * i64::from(dir)),
        Row::Music => s.set_music(i64::from(s.music) + VOLUME_KEY_STEP * i64::from(dir)),
        // Off then On, as the arrows read: left is Off, right is On.
        Row::Fullscreen => dir != 0 && s.set_fullscreen(dir > 0),
        Row::Discord => dir != 0 && s.set_discord(dir > 0),
        Row::Updates => dir != 0 && s.set_updates(dir > 0),
        Row::Resume | Row::MainMenu | Row::Back | Row::Quit => false,
    }
}

/// The value shown at the right of a row.
fn value_text(row: Row, s: &Settings) -> String {
    match row {
        Row::FrameRate => fps_label(s.fps),
        Row::ScreenLines => screen_lines_label(s.screen_lines),
        Row::Fullscreen => on_off_label(s.fullscreen).to_string(),
        Row::Sensitivity => format!("{:.2}x", s.sensitivity),
        Row::Volume => format!("{}%", s.volume),
        Row::Music => format!("{}%", s.music),
        Row::Discord => on_off_label(s.discord).to_string(),
        Row::Updates => on_off_label(s.updates).to_string(),
        Row::Resume | Row::MainMenu | Row::Back | Row::Quit => String::new(),
    }
}

// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

/// The design is 1280 x 720, grown by a whole number on bigger screens
/// like the HUD and the inventory screen, and centred.
const DESIGN_W: f32 = 1280.0;
const DESIGN_H: f32 = 720.0;
/// The panel, centred on the design: its height is what the heading, the
/// rows, the hints and the line on saving take.
const PANEL_W: f32 = 560.0;
const fn panel_h(rows: usize) -> f32 {
    148.0 + rows as f32 * ROW_PITCH
}
/// The least the screen is laid out at, the panel and a little air round it:
/// in a smaller window it is all shrunk to fit.
const LEAST: (u32, u32) = (PANEL_W as u32 + 16, panel_h(Row::ALL.len()) as u32 + 16);
/// From the panel's top: the heading, the blood-red rule under it and the
/// first row.
const HEAD_Y: f32 = 26.0;
const RULE_Y: f32 = 62.0;
const ROW_Y: f32 = 80.0;
const ROW_X: f32 = 392.0;
const ROW_W: f32 = 496.0;
const ROW_H: f32 = 40.0;
const ROW_PITCH: f32 = 50.0;
/// The key hints, under the last row, and the line on saving under them.
const HINT_UNDER: f32 = 22.0;
const NOTE_UNDER_HINT: f32 = 17.0;
/// Within a row: where the controls start, and the slider track.
const CONTROL_X: f32 = 264.0;
const TRACK_W: f32 = 140.0;
const TRACK_H: f32 = 8.0;
const ARROW: f32 = 24.0;

/// Where everything goes on one screen size.
#[derive(Debug, Clone, PartialEq)]
pub struct PauseLayout {
    /// Pixels per design pixel.
    pub k: f32,
    origin: Vec2,
    pub panel: Rect,
    /// The panel's top, at the design size.
    top: f32,
    /// The rows there are, and where each goes.
    list: &'static [Row],
    pub rows: Vec<Rect>,
    /// The step arrows, left then right, of the frame rate, of the screen
    /// lines, of Fullscreen, of Discord and of Check for updates.
    pub arrows: [[Rect; 2]; 5],
    /// The sliders' tracks: sensitivity, volume, music.
    pub tracks: [Rect; 3],
}

/// What the mouse is over.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Hit {
    Row(Row),
    /// One of a row's step arrows: -1 the left, 1 the right.
    Step(Row, i32),
    /// A slider, and how far along it (0 to 1).
    Slider(Row, f32),
}

impl PauseLayout {
    /// The layout over a run.
    #[cfg(test)]
    pub fn new(w: u32, h: u32) -> Self {
        Self::of(w, h, &Row::ALL)
    }

    /// The layout of the rows of `list`.
    pub fn of(w: u32, h: u32, list: &'static [Row]) -> Self {
        let k = hud::scale_for(w, h) as f32;
        let height = panel_h(list.len());
        let top = (DESIGN_H - height) / 2.0;
        let origin = Vec2::new(
            ((w as f32 - DESIGN_W * k) / 2.0).floor(),
            ((h as f32 - DESIGN_H * k) / 2.0).floor(),
        );
        let d = |x: f32, y: f32, w: f32, h: f32| {
            Rect::new(origin.x + x * k, origin.y + y * k, w * k, h * k)
        };
        let in_row = |row: Row, x: f32, y: f32, w: f32, h: f32| {
            let row_y = top + ROW_Y + row.index(list) as f32 * ROW_PITCH;
            d(ROW_X + x, row_y + y, w, h)
        };
        let whole = |&r: &Row| in_row(r, 0.0, 0.0, ROW_W, ROW_H);
        let mid = (ROW_H - ARROW) / 2.0;
        let track_y = (ROW_H - TRACK_H) / 2.0;
        Self {
            k,
            origin,
            panel: d((DESIGN_W - PANEL_W) / 2.0, top, PANEL_W, height),
            top,
            list,
            rows: list.iter().map(whole).collect(),
            arrows: [
                Row::FrameRate,
                Row::ScreenLines,
                Row::Fullscreen,
                Row::Discord,
                Row::Updates,
            ]
            .map(|r| {
                [
                    in_row(r, CONTROL_X, mid, ARROW, ARROW),
                    in_row(r, ROW_W - 16.0 - ARROW, mid, ARROW, ARROW),
                ]
            }),
            tracks: [Row::Sensitivity, Row::Volume, Row::Music]
                .map(|r| in_row(r, CONTROL_X, track_y, TRACK_W, TRACK_H)),
        }
    }

    /// A point given at the design size, on screen.
    pub fn p(&self, x: f32, y: f32) -> Vec2 {
        self.origin + Vec2::new(x, y) * self.k
    }

    pub fn row(&self, row: Row) -> Rect {
        self.rows[row.index(self.list)]
    }

    /// The top of the key hints, at the design size.
    fn hint_y(&self) -> f32 {
        let last = (self.list.len() - 1) as f32;
        self.top + ROW_Y + last * ROW_PITCH + ROW_H + HINT_UNDER
    }

    /// The top of the line on saving, at the design size.
    fn note_y(&self) -> f32 {
        self.hint_y() + NOTE_UNDER_HINT
    }

    /// The rows' lettering: the inventory's, spaced capitals twice the font.
    fn body(&self) -> Lettering {
        Lettering::plain(2 * self.k as u32)
    }

    /// The key hints' lettering: the HUD's labels.
    fn label(&self) -> Lettering {
        Lettering::label(self.k as u32)
    }

    /// `row`'s step arrows, left then right, if it has them.
    pub fn arrows(&self, row: Row) -> Option<[Rect; 2]> {
        row.stepper().map(|i| self.arrows[i])
    }

    /// The track of `row`'s slider, if it has one.
    pub fn track(&self, row: Row) -> Option<Rect> {
        row.slider().map(|i| self.tracks[i])
    }

    /// How far along `row`'s slider the screen x `x` is, 0 to 1.
    pub fn slider_t(&self, row: Row, x: f32) -> f32 {
        self.track(row)
            .map_or(0.0, |t| ((x - t.x) / t.w).clamp(0.0, 1.0))
    }

    /// What is under `p`. A slider can be grabbed a little beyond its ends
    /// and anywhere up and down its row.
    pub fn hit(&self, p: Vec2) -> Option<Hit> {
        for &row in self.list {
            if let Some([down, up]) = self.arrows(row) {
                if down.contains(p) {
                    return Some(Hit::Step(row, -1));
                }
                if up.contains(p) {
                    return Some(Hit::Step(row, 1));
                }
            }
        }
        for &row in self.list {
            let r = self.row(row);
            if !r.contains(p) {
                continue;
            }
            if let Some(t) = self.track(row) {
                let grab = 6.0 * self.k;
                if p.x >= t.x - grab && p.x < t.right() + grab {
                    return Some(Hit::Slider(row, self.slider_t(row, p.x)));
                }
            }
            return Some(Hit::Row(row));
        }
        None
    }
}

// ---------------------------------------------------------------------------
// Input and state
// ---------------------------------------------------------------------------

/// One tick's input for the screen.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PauseInput {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    /// Left or right held down (for a slider to keep moving).
    pub left_held: bool,
    pub right_held: bool,
    /// Enter: take Resume or Quit, or step the frame rate, the screen
    /// lines, Fullscreen, Discord or Check for updates.
    pub activate: bool,
    /// Escape: resume.
    pub close: bool,
    /// Mouse position in screen pixels (the same space as the `Ui`).
    pub cursor: Option<Vec2>,
    /// The left button went down this tick.
    pub click: bool,
    /// The left button is down.
    pub mouse_down: bool,
}

const UP_KEYS: [KeyCode; 2] = [KeyCode::ArrowUp, KeyCode::KeyW];
const DOWN_KEYS: [KeyCode; 2] = [KeyCode::ArrowDown, KeyCode::KeyS];
const LEFT_KEYS: [KeyCode; 2] = [KeyCode::ArrowLeft, KeyCode::KeyA];
const RIGHT_KEYS: [KeyCode; 2] = [KeyCode::ArrowRight, KeyCode::KeyD];
const ACTIVATE_KEYS: [KeyCode; 3] = [KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::KeyE];

impl PauseInput {
    pub fn from_input(input: &InputState) -> Self {
        let pressed = |keys: &[KeyCode]| keys.iter().any(|&k| input.was_pressed(k));
        let held = |keys: &[KeyCode]| keys.iter().any(|&k| input.is_held(k));
        Self {
            up: pressed(&UP_KEYS),
            down: pressed(&DOWN_KEYS),
            left: pressed(&LEFT_KEYS),
            right: pressed(&RIGHT_KEYS),
            left_held: held(&LEFT_KEYS),
            right_held: held(&RIGHT_KEYS),
            activate: pressed(&ACTIVATE_KEYS),
            close: input.was_pressed(KeyCode::Escape),
            cursor: input.cursor_pos(),
            click: input.mouse_pressed(MouseButton::Left),
            mouse_down: input.mouse_held(MouseButton::Left),
        }
    }
}

/// What a tick of the screen asks of the game.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PauseOutcome {
    /// Close the screen and play on.
    pub resume: bool,
    /// End the game.
    pub quit: bool,
    /// Leave the run for the list of characters (the game saves it).
    pub leave: bool,
    /// A setting changed: apply it.
    pub changed: bool,
    /// Play a sound at the new volume so it can be judged.
    pub preview: bool,
}

/// The pause screen's state.
#[derive(Debug, Clone)]
pub struct PauseMenu {
    /// Whether the screen is up.
    pub open: bool,
    /// The player chose Quit.
    pub quit: bool,
    /// The player chose Main menu: the game should save the run and go
    /// back to the list of characters, then clear this.
    pub leave: bool,
    /// The rows it has: those over a run, or over the characters screen.
    rows: &'static [Row],
    /// The run is over and its save gone: nothing is saved on leaving.
    pub mourned: bool,
    /// The mouse button that closed the screen may still be down: until it
    /// is let go, the fight does not see it (see [`PauseMenu::mask_click`]).
    swallow_click: bool,
    selected: Row,
    /// The slider being dragged with the mouse.
    dragging: Option<Row>,
    /// Seconds a left or right key has been held on a slider, counting up
    /// from minus the repeat delay.
    repeat: f32,
    /// A left or right key is held down on a slider.
    holding: bool,
    /// Seconds until the next volume test sound may play.
    preview_wait: f32,
    cursor: Option<Vec2>,
    /// The screen size at the last draw, for mouse hit tests in `update`.
    screen_size: Cell<(u32, u32)>,
}

impl Default for PauseMenu {
    fn default() -> Self {
        Self {
            open: false,
            quit: false,
            leave: false,
            rows: &Row::ALL,
            mourned: false,
            swallow_click: false,
            selected: Row::Resume,
            dragging: None,
            repeat: 0.0,
            holding: false,
            preview_wait: 0.0,
            cursor: None,
            screen_size: Cell::new((DESIGN_W as u32, DESIGN_H as u32)),
        }
    }
}

impl PauseMenu {
    /// The row picked.
    pub fn selected(&self) -> Row {
        self.selected
    }

    /// Whether a slider is being dragged.
    #[cfg(test)]
    pub fn dragging(&self) -> bool {
        self.dragging.is_some()
    }

    /// Whether a slider is on the move, dragged or with a key held on it:
    /// its setting is not written until it stops.
    pub fn adjusting(&self) -> bool {
        self.dragging.is_some() || self.holding
    }

    /// Puts the screen up over a run, with Resume picked.
    pub fn show(&mut self) {
        self.open = true;
        self.rows = &Row::ALL;
        self.mourned = false;
        self.selected = Row::Resume;
        self.dragging = None;
        self.repeat = 0.0;
        self.holding = false;
        // Where the mouse is first seen, it has not moved to.
        self.cursor = None;
    }

    /// Puts the screen up over the characters screen, with no run to resume
    /// or leave.
    pub fn show_settings(&mut self) {
        self.show();
        self.rows = &Row::FRONT;
        self.selected = Row::FRONT[0];
    }

    /// Takes the screen down. The click that did it, or any button still
    /// down, is kept from the game until let go.
    pub fn hide(&mut self) {
        self.open = false;
        self.dragging = None;
        self.swallow_click = true;
    }

    /// The input the game should act on this tick: as given, or, while a
    /// button held over from the screen is still down, the same without
    /// any mouse buttons. `None` means use the input as it is.
    pub fn mask_click(&mut self, input: &InputState) -> Option<InputState> {
        if !self.swallow_click {
            return None;
        }
        let any = |f: &dyn Fn(MouseButton) -> bool| {
            [MouseButton::Left, MouseButton::Right, MouseButton::Middle]
                .into_iter()
                .any(f)
        };
        if !any(&|b| input.mouse_held(b) || input.mouse_pressed(b)) {
            self.swallow_click = false;
            return None;
        }
        let mut masked = input.clone();
        masked.release_mouse_buttons();
        Some(masked)
    }

    /// One tick. Changes `s` as the player asks.
    pub fn update(&mut self, s: &mut Settings, input: &PauseInput, dt: f32) -> PauseOutcome {
        let mut out = PauseOutcome::default();
        let volume = s.volume;
        self.preview_wait = (self.preview_wait - dt).max(0.0);
        self.holding = false;
        if input.close {
            self.dragging = None;
            out.resume = true;
            return out;
        }
        let ((w, h), shrunk) = fitted(self.screen_size.get(), LEAST);
        let layout = PauseLayout::of(w, h, self.rows);
        let mouse = input.cursor.map(|c| c / shrunk);

        // A drag in progress follows the cursor until the button is let go.
        if let Some(row) = self.dragging {
            if input.mouse_down {
                if let Some(c) = mouse {
                    out.changed |= set_from_slider(row, s, layout.slider_t(row, c.x));
                }
            } else {
                self.dragging = None;
            }
        }

        // Moving the mouse over a row picks it; a still mouse leaves the
        // keyboard's choice alone, and Resume as the screen comes up.
        let under = mouse.and_then(|c| layout.hit(c));
        if self.cursor.is_some()
            && input.cursor != self.cursor
            && self.dragging.is_none()
            && let Some(hit) = under
        {
            self.selected = match hit {
                Hit::Row(r) | Hit::Slider(r, _) | Hit::Step(r, _) => r,
            };
        }
        self.cursor = input.cursor;
        if input.click && self.dragging.is_none() {
            match under {
                Some(Hit::Row(row)) => {
                    self.selected = row;
                    self.choose(row, s, &mut out);
                }
                Some(Hit::Step(row, dir)) => {
                    self.selected = row;
                    out.changed |= step(row, s, dir);
                }
                Some(Hit::Slider(row, t)) => {
                    self.selected = row;
                    self.dragging = Some(row);
                    out.changed |= set_from_slider(row, s, t);
                }
                None => {}
            }
        }

        // The keyboard.
        let n = self.rows.len();
        let at = self.selected.index(self.rows);
        if input.up {
            self.selected = self.rows[(at + n - 1) % n];
        }
        if input.down {
            self.selected = self.rows[(at + 1) % n];
        }
        let dir = i32::from(input.right) - i32::from(input.left);
        self.holding = self.selected.slider().is_some() && input.left_held != input.right_held;
        if dir != 0 {
            out.changed |= step(self.selected, s, dir);
            self.repeat = -REPEAT_DELAY;
        } else if self.holding {
            // Held: after a moment the slider keeps going.
            self.repeat += dt;
            if self.repeat >= 0.0 {
                self.repeat -= REPEAT_EVERY;
                let dir = if input.right_held { 1 } else { -1 };
                out.changed |= step(self.selected, s, dir);
            }
        } else {
            self.repeat = -REPEAT_DELAY;
        }
        if input.activate {
            self.choose(self.selected, s, &mut out);
        }

        if s.volume != volume && self.preview_wait <= 0.0 {
            out.preview = true;
            self.preview_wait = PREVIEW_EVERY;
        }
        if out.resume || out.quit || out.leave {
            self.dragging = None;
            self.holding = false;
        }
        out
    }

    /// Enter or a click on `row`.
    fn choose(&mut self, row: Row, s: &mut Settings, out: &mut PauseOutcome) {
        match row {
            Row::Resume | Row::Back => out.resume = true,
            Row::MainMenu => out.leave = true,
            Row::Quit => out.quit = true,
            Row::FrameRate => out.changed |= s.step_fps(1, true),
            Row::ScreenLines => out.changed |= s.step_screen_lines(1, true),
            Row::Fullscreen => out.changed |= s.set_fullscreen(!s.fullscreen),
            Row::Discord => out.changed |= s.set_discord(!s.discord),
            Row::Updates => out.changed |= s.set_updates(!s.updates),
            Row::Sensitivity | Row::Volume | Row::Music => {}
        }
    }

    /// Draws the screen over whatever is already in `ui`.
    pub fn draw(&self, ui: &mut Ui, s: &Settings) {
        self.screen_size.set(ui.size());
        ui.at_least(LEAST, |ui| self.draw_whole(ui, s));
    }

    /// [`PauseMenu::draw`], where there is the room for it.
    fn draw_whole(&self, ui: &mut Ui, s: &Settings) {
        let l = PauseLayout::of(ui.width(), ui.height(), self.rows);
        let front = self.rows.contains(&Row::Back);
        let k = l.k;
        let t = |n: u32| n * k as u32;
        ui.fade_to_black(DIM);
        board_panel(ui, l.panel, k);

        // The heading, and a blood-red rule under it.
        let head = l.p(DESIGN_W / 2.0, l.top + HEAD_Y);
        let title = if front { "SETTINGS" } else { "PAUSED" };
        ui.text_centered_spaced(head.x, head.y, t(3), t(4), GOLD, title);
        let rule = l.p(ROW_X, l.top + RULE_Y);
        trim::rule(
            ui,
            rule.x + ROW_W * k / 2.0,
            rule.y,
            ROW_W * k,
            k,
            BLOOD_BRIGHT,
        );

        let body = l.body();
        let text_h = body.height();
        for &row in self.rows {
            let r = l.row(row);
            let picked = row == self.selected;
            leather_plate(ui, r, k);
            let ty = (r.y + (r.h - text_h) / 2.0).round();
            let label = if picked { BONE } else { DIM_TEXT };
            match row {
                _ if row.is_choice() => {
                    let color = if row == Row::Quit && picked {
                        hud::TEXT_BLOOD
                    } else {
                        label
                    };
                    body.draw_centered(ui, r.x + r.w / 2.0, ty, color, row.label());
                }
                _ => {
                    body.draw(ui, r.x + 16.0 * k, ty, label, row.label());
                    let right = r.right() - 16.0 * k;
                    if let Some([down, up]) = l.arrows(row) {
                        for (a, glyph) in [(down, "<"), (up, ">")] {
                            trim::button(ui, a, k, picked);
                            let gy = (a.y + (a.h - text_h) / 2.0).round();
                            let c = a.center();
                            body.draw_centered(ui, c.x, gy, SHEEN, glyph);
                        }
                        let mid = (down.right() + up.x) / 2.0;
                        body.draw_centered(ui, mid, ty, BONE, &value_text(row, s));
                    } else if let Some(track) = l.track(row) {
                        draw_slider(ui, track, slider_fill(row, s), row, k);
                        body.draw_right(ui, right, ty, BONE, &value_text(row, s));
                    }
                }
            }
            if picked {
                trim::chosen(ui, r.inset(-3.0 * k), k, SELECT);
            }
        }

        let p = l.p(DESIGN_W / 2.0, l.hint_y());
        let hint = if front { FRONT_HINT } else { HINT };
        l.label().draw_centered(ui, p.x, p.y, DIM_TEXT, hint);
        if !front && !self.mourned {
            let p = l.p(DESIGN_W / 2.0, l.note_y());
            l.label().draw_centered(ui, p.x, p.y, BRONZE, SAVED_NOTE);
        }
    }
}

/// How solid the seed's line is: there to be read off, not to be looked at.
pub(crate) const SEED_ALPHA: f32 = 0.6;

/// The run's seed and the game's version as the pause screen writes them.
pub(crate) fn seed_line(seed: u64) -> String {
    format!("Seed {seed}   {VERSION}")
}

/// Where the seed's line goes on a `w` x `h` screen: the top left corner,
/// as far in from the edge as the HUD keeps and on the floor label's line.
pub(crate) fn seed_rect(w: u32, h: u32, seed: u64) -> Rect {
    let label = hud::floor_label_rect(w, h, "");
    let lt = Lettering::label(hud::scale_for(w, h));
    let x = w as f32 - label.right();
    Rect::new(x, label.y, lt.width(&seed_line(seed)), lt.height())
}

/// The run's seed, small and a little see-through, in the top left corner
/// while the pause screen is up: what to give `--seed` to walk this
/// dungeon again, and the version it is so in. Drawn over the pause screen's dimming, so it stays
/// readable.
pub fn draw_seed(ui: &mut Ui, seed: u64) {
    let r = seed_rect(ui.width(), ui.height(), seed);
    let lt = Lettering::label(hud::scale(ui));
    let color = hud::TEXT.with_alpha(SEED_ALPHA);
    lt.draw(ui, r.x, r.y, color, &seed_line(seed));
}

/// The key hints under the rows, over a run and over the characters screen.
const HINT: &str = "Esc resume   Up/Down choose   Left/Right change   Enter select";
const FRONT_HINT: &str = "Esc back   Up/Down choose   Left/Right change   Enter select";
/// Under the hints, dimmer still: leaving keeps the run.
const SAVED_NOTE: &str = "The run is saved on leaving";

/// A slider: a sunken brass bar filled `fill` of the way, with a brass
/// knob at the end of the fill. Sensitivity marks where the default sits.
fn draw_slider(ui: &mut Ui, track: Rect, fill: f32, row: Row, k: f32) {
    hud::groove(ui, track, k, hud::GROOVE);
    hud::bar_fill(ui, track, fill, hud::STAMINA, k);
    if row == Row::Sensitivity {
        let t = (1.0 - SENSITIVITY_MIN) / (SENSITIVITY_MAX - SENSITIVITY_MIN);
        let x = (track.x + t * track.w).round();
        ui.rect(x, track.bottom() + 2.0 * k, k, 3.0 * k, BRONZE_DK);
    }
    let x = (track.x + fill.clamp(0.0, 1.0) * track.w).round();
    let y = track.y + track.h / 2.0;
    trim::at(ui, panels::KNOB, x, y, k, Color::WHITE);
}

// ---------------------------------------------------------------------------
// The world's side
// ---------------------------------------------------------------------------

impl World {
    /// Puts the pause screen up. Everything stops where it is.
    pub fn open_pause(&mut self) {
        self.pause.show();
        self.pause.mourned = self.character.permadeath && matches!(self.phase, Phase::Dead { .. });
        self.hold_still();
    }

    /// Stops drawing anything part way between two ticks, so the scene
    /// stands still while time does not move.
    pub(crate) fn hold_still(&mut self) {
        self.player.prev_pos = self.player.pos;
        let combat = &mut self.combat;
        for e in combat.enemies.iter_mut().chain(&mut combat.under) {
            e.prev_pos = e.pos;
        }
        self.combat.crew.hold_still();
        for shot in &mut self.combat.shots {
            shot.prev_pos = shot.pos;
        }
    }

    /// One tick with the pause screen up: the screen alone, the dungeon
    /// untouched.
    pub fn tick_pause(&mut self, input: &InputState, dt: f32) {
        self.hold_still();
        let out = self
            .pause
            .update(&mut self.prefs.values, &PauseInput::from_input(input), dt);
        if out.changed {
            self.prefs.touch();
            self.sfx.set_volume(self.prefs.values.volume_gain());
            self.sfx.set_music(self.prefs.values.music_gain());
            // A slider on the move would rattle; the volume has its own say,
            // and the music is heard itself.
            if self.pause.selected.slider().is_none() {
                self.touched = Some(Cue::new(SoundId::UiPress));
            }
        }
        if out.preview {
            let me = Listener::of(&self.player);
            self.sfx.play(Cue::new(SoundId::PickUp), me, false);
        }
        // Written as each change is made; a slider's when it stops.
        if !self.pause.adjusting() {
            self.prefs.save_if_changed();
        }
        if out.quit {
            self.pause.quit = true;
        }
        if out.leave {
            self.pause.leave = true;
        }
        if out.resume {
            self.pause.hide();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::Run;

    const DT: f32 = 1.0 / 60.0;
    const SIZES: [(u32, u32); 4] = [(1280, 720), (1920, 1080), (2560, 1440), (3840, 2160)];
    /// The rows with step arrows.
    const STEPPED: [Row; 5] = [
        Row::FrameRate,
        Row::ScreenLines,
        Row::Fullscreen,
        Row::Discord,
        Row::Updates,
    ];

    fn menu() -> PauseMenu {
        let mut m = PauseMenu::default();
        m.show();
        m
    }

    fn keys(f: impl FnOnce(&mut PauseInput)) -> PauseInput {
        let mut i = PauseInput::default();
        f(&mut i);
        i
    }

    /// Ticks `menu` once with `input`, from settings `s`.
    fn tick(menu: &mut PauseMenu, s: &mut Settings, input: PauseInput) -> PauseOutcome {
        menu.update(s, &input, DT)
    }

    #[test]
    fn the_layout_fits_every_screen() {
        for (w, h) in SIZES {
            let l = PauseLayout::new(w, h);
            let screen = Rect::new(0.0, 0.0, w as f32, h as f32);
            assert!(screen.encloses(&l.panel), "{w}x{h}");
            for (i, r) in l.rows.iter().enumerate() {
                assert!(l.panel.encloses(r), "row {i} at {w}x{h}");
                for other in &l.rows[i + 1..] {
                    assert!(!r.overlaps(other));
                }
            }
            for row in STEPPED {
                let [down, up] = l.arrows(row).unwrap();
                assert!(l.row(row).encloses(&down) && l.row(row).encloses(&up));
                assert!(!down.overlaps(&up));
            }
            // Fullscreen sits right after the screen lines, the music right
            // after the volume, Discord right after that and Check for
            // updates after that, with the stepped rows' arrows exactly
            // where theirs are across the row.
            let index = |row: Row| row.index(&Row::ALL);
            assert_eq!(index(Row::Fullscreen), index(Row::ScreenLines) + 1);
            assert_eq!(index(Row::Music), index(Row::Volume) + 1);
            assert_eq!(index(Row::Discord), index(Row::Music) + 1);
            assert_eq!(index(Row::Updates), index(Row::Discord) + 1);
            let [fd, fu] = l.arrows(Row::FrameRate).unwrap();
            for row in [Row::Fullscreen, Row::Discord, Row::Updates] {
                let [down, up] = l.arrows(row).unwrap();
                assert_eq!((down.x, up.x, down.w), (fd.x, fu.x, fd.w), "{w}x{h}");
                assert_eq!(down.center().y, l.row(row).center().y, "{w}x{h}");
            }
            // The panel stays centred on the design.
            let middle = l.p(DESIGN_W / 2.0, DESIGN_H / 2.0);
            assert!((l.panel.center() - middle).length() < 1.0, "{w}x{h}");
            for row in [Row::Sensitivity, Row::Volume, Row::Music] {
                assert!(l.row(row).encloses(&l.track(row).unwrap()));
            }
            // Every row and control is found where it is drawn.
            for row in Row::ALL {
                let c = l.row(row).inset(2.0).center();
                let hit = l.hit(Vec2::new(l.row(row).x + 4.0, c.y));
                assert_eq!(hit, Some(Hit::Row(row)), "{row:?} at {w}x{h}");
            }
            for row in STEPPED {
                let [down, up] = l.arrows(row).unwrap();
                assert_eq!(l.hit(down.center()), Some(Hit::Step(row, -1)));
                assert_eq!(l.hit(up.center()), Some(Hit::Step(row, 1)));
            }
            assert_eq!(l.hit(Vec2::new(1.0, 1.0)), None);
        }
    }

    #[test]
    fn the_lettering_fits_its_rows() {
        let widest = |row: Row| match row {
            Row::FrameRate => fps_label(FrameCap::Unlimited),
            Row::ScreenLines => screen_lines_label(None),
            Row::Sensitivity => format!("{SENSITIVITY_MAX:.2}x"),
            Row::Fullscreen | Row::Discord | Row::Updates => on_off_label(false).to_string(),
            _ => format!("{VOLUME_MAX}%"),
        };
        for (w, h) in SIZES {
            let l = PauseLayout::new(w, h);
            let (k, body) = (l.k, l.body());
            for row in Row::ALL {
                let r = l.row(row);
                let label = body.width(row.label());
                assert!(label <= r.w - 32.0 * k, "{row:?} at {w}x{h}");
                if row.is_choice() {
                    continue;
                }
                // The label ends before the row's controls start...
                let controls = l.track(row).or(l.arrows(row).map(|a| a[0])).unwrap().x;
                assert!(r.x + 16.0 * k + label + 8.0 * k <= controls, "{row:?}");
                // ...and the value sits clear of them.
                let value = body.width(&widest(row));
                if let Some(t) = l.track(row) {
                    let left = r.right() - 16.0 * k - value;
                    assert!(t.right() + 6.0 * k <= left, "{row:?} at {w}x{h}");
                } else {
                    let [down, up] = l.arrows(row).unwrap();
                    assert!(value <= up.x - down.right() - 8.0 * k, "{row:?}");
                }
            }
            // The hints and the line on saving fit across the rows, one
            // under the other below the last row, inside the panel's frame.
            let line = l.label().height();
            for (text, y) in [
                (HINT, l.hint_y()),
                (FRONT_HINT, l.hint_y()),
                (SAVED_NOTE, l.note_y()),
            ] {
                assert!(l.label().width(text) <= ROW_W * k, "{text:?} at {w}x{h}");
                let top = l.p(0.0, y).y;
                let last = l.row(Row::Quit);
                assert!(top >= last.bottom() + 8.0 * k, "{text:?} at {w}x{h}");
                assert!(
                    top + line <= l.panel.bottom() - 24.0 * k,
                    "{text:?} at {w}x{h}"
                );
            }
            assert!(l.p(0.0, l.note_y()).y >= l.p(0.0, l.hint_y()).y + line + 4.0 * k);
        }
    }

    #[test]
    fn the_seed_is_written_in_the_top_left_corner_clear_of_everything() {
        assert_eq!(seed_line(7), format!("Seed 7   {VERSION}"));
        assert_eq!(VERSION, format!("v{}", env!("CARGO_PKG_VERSION")));
        // See-through, but read.
        const { assert!(SEED_ALPHA > 0.3 && SEED_ALPHA < 1.0) };
        for (w, h) in SIZES {
            let l = PauseLayout::new(w, h);
            let screen = Rect::new(0.0, 0.0, w as f32, h as f32);
            // The longest seed there is, and the shortest.
            for seed in [u64::MAX, 0] {
                let r = seed_rect(w, h, seed);
                assert!(screen.encloses(&r), "{w}x{h}");
                assert!(!r.overlaps(&l.panel), "{w}x{h}");
                // As far from the left as the floor label is from the
                // right, on its line, and never reaching it.
                let label = hud::floor_label_rect(w, h, "Layer 99  Floor 5/5");
                assert_eq!(r.x, w as f32 - label.right());
                assert_eq!(r.y, label.y);
                assert!(r.right() + 16.0 * l.k <= label.x, "{w}x{h}");
            }
        }
        // It is drawn, in the run's own numbers, a little see-through.
        let mut ui = Ui::new(1280, 720);
        draw_seed(&mut ui, 18_446_744_073_709_551_615);
        let letters = |seed: &str| seed.len() + VERSION.len();
        assert_eq!(ui.quad_count(), letters("SEED18446744073709551615"));
        let mut world = World::new(Run::new(42));
        let quads = |world: &World| {
            let mut ui = Ui::new(1280, 720);
            world.draw_ui(&mut ui);
            ui.quad_count()
        };
        let playing = quads(&world);
        world.open_pause();
        let mut ui = Ui::new(1280, 720);
        world.pause.draw(&mut ui, &world.prefs.values);
        let screen_alone = ui.quad_count();
        assert_eq!(quads(&world), playing + screen_alone + letters("SEED42"));
    }

    #[test]
    fn the_keyboard_moves_and_changes() {
        let mut m = menu();
        let mut s = Settings::default();
        assert_eq!(m.selected(), Row::Resume);
        tick(&mut m, &mut s, keys(|i| i.up = true));
        assert_eq!(m.selected(), Row::Quit, "up from the top goes round");
        tick(&mut m, &mut s, keys(|i| i.down = true));
        tick(&mut m, &mut s, keys(|i| i.down = true));
        assert_eq!(m.selected(), Row::FrameRate);
        // Left and right step the frame rate, stopping at the ends.
        let out = tick(&mut m, &mut s, keys(|i| i.right = true));
        assert!(out.changed && !out.preview);
        assert_eq!(s.fps, FrameCap::Fps(30));
        let out = tick(&mut m, &mut s, keys(|i| i.left = true));
        assert!(out.changed);
        let out = tick(&mut m, &mut s, keys(|i| i.left = true));
        assert!(!out.changed);
        assert_eq!(s.fps, FrameCap::Vsync);
        // Enter on it goes round the choices.
        for _ in 0..8 {
            tick(&mut m, &mut s, keys(|i| i.activate = true));
        }
        assert_eq!(s.fps, FrameCap::Unlimited);
        tick(&mut m, &mut s, keys(|i| i.activate = true));
        assert_eq!(s.fps, FrameCap::Vsync);

        // The screen lines the same: off to start with, then fewer and
        // fewer, stopping at the ends; Enter goes round.
        tick(&mut m, &mut s, keys(|i| i.down = true));
        assert_eq!(m.selected(), Row::ScreenLines);
        assert_eq!(s.screen_lines, None);
        let out = tick(&mut m, &mut s, keys(|i| i.left = true));
        assert!(!out.changed);
        let out = tick(&mut m, &mut s, keys(|i| i.right = true));
        assert!(out.changed && !out.preview);
        assert_eq!(s.screen_lines, Some(720));
        for _ in 0..5 {
            tick(&mut m, &mut s, keys(|i| i.right = true));
        }
        assert_eq!(s.screen_lines, Some(360));
        let out = tick(&mut m, &mut s, keys(|i| i.activate = true));
        assert!(out.changed);
        assert_eq!(s.screen_lines, None);
        tick(&mut m, &mut s, keys(|i| i.activate = true));
        assert_eq!(s.screen_lines, Some(720));
        tick(&mut m, &mut s, keys(|i| i.left = true));
        assert_eq!(s.screen_lines, None);

        // Fullscreen, after the screen lines: off to start with. Right
        // turns it on and left off, stopping at the ends; Enter goes round.
        tick(&mut m, &mut s, keys(|i| i.down = true));
        assert_eq!(m.selected(), Row::Fullscreen);
        assert!(!s.fullscreen);
        let out = tick(&mut m, &mut s, keys(|i| i.left = true));
        assert!(!out.changed, "already off");
        let out = tick(&mut m, &mut s, keys(|i| i.right = true));
        assert!(out.changed && !out.preview);
        assert!(s.fullscreen);
        let out = tick(&mut m, &mut s, keys(|i| i.right = true));
        assert!(!out.changed, "already on");
        let out = tick(&mut m, &mut s, keys(|i| i.left = true));
        assert!(out.changed && !s.fullscreen);
        let out = tick(&mut m, &mut s, keys(|i| i.activate = true));
        assert!(out.changed && s.fullscreen);
        assert!(!out.resume && !out.quit && !out.leave);
        let out = tick(&mut m, &mut s, keys(|i| i.activate = true));
        assert!(out.changed && !s.fullscreen);
        // Nothing else moved.
        assert_eq!(s, Settings::default());

        tick(&mut m, &mut s, keys(|i| i.down = true));
        assert_eq!(m.selected(), Row::Sensitivity);
        tick(&mut m, &mut s, keys(|i| i.left = true));
        assert_eq!(s.sensitivity, 0.95);
        tick(&mut m, &mut s, keys(|i| i.down = true));
        let out = tick(&mut m, &mut s, keys(|i| i.left = true));
        assert_eq!(s.volume, 95);
        assert!(out.changed && out.preview, "a volume change is heard");
        // Enter does nothing on a slider.
        let out = tick(&mut m, &mut s, keys(|i| i.activate = true));
        assert_eq!(out, PauseOutcome::default());
        // The music, after it, alone, and without the volume's test sound.
        tick(&mut m, &mut s, keys(|i| i.down = true));
        assert_eq!(m.selected(), Row::Music);
        for _ in 0..10 {
            tick(&mut m, &mut s, PauseInput::default());
        }
        let out = tick(&mut m, &mut s, keys(|i| i.left = true));
        assert_eq!((s.music, s.volume), (95, 95));
        assert!(out.changed && !out.preview, "the music is heard itself");
        let out = tick(&mut m, &mut s, keys(|i| i.activate = true));
        assert_eq!(out, PauseOutcome::default());

        // Discord, after the music: on to start with. Left turns it off
        // and right on, stopping at the ends; Enter goes round.
        tick(&mut m, &mut s, keys(|i| i.down = true));
        assert_eq!(m.selected(), Row::Discord);
        assert!(s.discord);
        let out = tick(&mut m, &mut s, keys(|i| i.right = true));
        assert!(!out.changed, "already on");
        let out = tick(&mut m, &mut s, keys(|i| i.left = true));
        assert!(out.changed && !out.preview);
        assert!(!s.discord);
        let out = tick(&mut m, &mut s, keys(|i| i.left = true));
        assert!(!out.changed, "already off");
        let out = tick(&mut m, &mut s, keys(|i| i.right = true));
        assert!(out.changed && s.discord);
        let out = tick(&mut m, &mut s, keys(|i| i.activate = true));
        assert!(out.changed && !s.discord);
        assert!(!out.resume && !out.quit && !out.leave);
        let out = tick(&mut m, &mut s, keys(|i| i.activate = true));
        assert!(out.changed && s.discord);
        // Check for updates the same, on the row after it.
        tick(&mut m, &mut s, keys(|i| i.down = true));
        assert_eq!(m.selected(), Row::Updates);
        assert!(s.updates);
        let out = tick(&mut m, &mut s, keys(|i| i.right = true));
        assert!(!out.changed, "already on");
        let out = tick(&mut m, &mut s, keys(|i| i.left = true));
        assert!(out.changed && !out.preview);
        assert!(!s.updates);
        let out = tick(&mut m, &mut s, keys(|i| i.left = true));
        assert!(!out.changed, "already off");
        let out = tick(&mut m, &mut s, keys(|i| i.right = true));
        assert!(out.changed && s.updates);
        let out = tick(&mut m, &mut s, keys(|i| i.activate = true));
        assert!(out.changed && !s.updates);
        assert!(!out.resume && !out.quit && !out.leave);
        let out = tick(&mut m, &mut s, keys(|i| i.activate = true));
        assert!(out.changed && s.updates);
        // Nothing else moved, and the id is never touched.
        assert!(s.discord);
        assert_eq!(s.discord_app_id, None);
        assert_eq!(s.fps, FrameCap::Vsync);
        assert!(!s.fullscreen);

        // Enter on Main menu, Quit and Resume, and Escape anywhere.
        tick(&mut m, &mut s, keys(|i| i.down = true));
        assert_eq!(m.selected(), Row::MainMenu);
        let out = tick(&mut m, &mut s, keys(|i| i.activate = true));
        assert!(out.leave && !out.quit && !out.resume);
        tick(&mut m, &mut s, keys(|i| i.down = true));
        assert_eq!(m.selected(), Row::Quit);
        let out = tick(&mut m, &mut s, keys(|i| i.activate = true));
        assert!(out.quit && !out.resume && !out.leave);
        tick(&mut m, &mut s, keys(|i| i.down = true));
        let out = tick(&mut m, &mut s, keys(|i| i.activate = true));
        assert!(out.resume && !out.quit && !out.leave);
        tick(&mut m, &mut s, keys(|i| i.down = true));
        let out = tick(&mut m, &mut s, keys(|i| i.close = true));
        assert!(out.resume);
    }

    #[test]
    fn a_held_key_keeps_a_slider_going() {
        let mut m = menu();
        let mut s = Settings::default();
        for _ in 0..5 {
            tick(&mut m, &mut s, keys(|i| i.down = true));
        }
        assert_eq!(m.selected(), Row::Volume);
        tick(
            &mut m,
            &mut s,
            keys(|i| {
                i.left = true;
                i.left_held = true;
            }),
        );
        assert_eq!(s.volume, 95);
        // Nothing more until the delay is up, then steady steps.
        let held = keys(|i| i.left_held = true);
        let mut previews = 0;
        for _ in 0..(REPEAT_DELAY / DT) as u32 - 1 {
            tick(&mut m, &mut s, held);
        }
        assert_eq!(s.volume, 95);
        for _ in 0..60 {
            previews += u32::from(tick(&mut m, &mut s, held).preview);
        }
        assert!(s.volume <= 50, "{}", s.volume);
        // The test sound does not play every step.
        assert!((3..=10).contains(&previews), "{previews}");
        // Down to nothing, and no further.
        for _ in 0..120 {
            tick(&mut m, &mut s, held);
        }
        assert_eq!(s.volume, 0);
        assert!(m.adjusting(), "held: not written yet");
        tick(&mut m, &mut s, PauseInput::default());
        assert!(!m.adjusting(), "let go: written");
        // Let go, it stops; the rows with arrows do not run on their own.
        let v = s.sensitivity;
        tick(&mut m, &mut s, keys(|i| i.up = true));
        for _ in 0..60 {
            tick(&mut m, &mut s, keys(|i| i.right_held = true));
        }
        assert!(s.sensitivity > v);
        // Discord neither runs on nor flickers with a key held.
        for _ in 0..3 {
            tick(&mut m, &mut s, keys(|i| i.down = true));
        }
        assert_eq!(m.selected(), Row::Discord);
        for _ in 0..60 {
            let out = tick(&mut m, &mut s, keys(|i| i.left_held = true));
            assert!(!out.changed);
        }
        assert!(s.discord && !m.adjusting(), "not a slider");
        // Nor does Check for updates.
        tick(&mut m, &mut s, keys(|i| i.down = true));
        assert_eq!(m.selected(), Row::Updates);
        for _ in 0..60 {
            let out = tick(&mut m, &mut s, keys(|i| i.left_held = true));
            assert!(!out.changed);
        }
        assert!(s.updates && !m.adjusting(), "not a slider");
        tick(&mut m, &mut s, keys(|i| i.up = true));
        // Nor does Fullscreen.
        for _ in 0..4 {
            tick(&mut m, &mut s, keys(|i| i.up = true));
        }
        assert_eq!(m.selected(), Row::Fullscreen);
        for _ in 0..60 {
            let out = tick(&mut m, &mut s, keys(|i| i.right_held = true));
            assert!(!out.changed);
        }
        assert!(!s.fullscreen && !m.adjusting(), "not a slider");
        tick(&mut m, &mut s, keys(|i| i.up = true));
        assert_eq!(m.selected(), Row::ScreenLines);
        for _ in 0..60 {
            tick(&mut m, &mut s, keys(|i| i.right_held = true));
        }
        assert_eq!(s.screen_lines, None);
        tick(&mut m, &mut s, keys(|i| i.up = true));
        assert_eq!(m.selected(), Row::FrameRate);
        for _ in 0..60 {
            tick(&mut m, &mut s, keys(|i| i.right_held = true));
        }
        assert_eq!(s.fps, FrameCap::Vsync);
    }

    #[test]
    fn the_mouse_picks_clicks_and_drags() {
        for (w, h) in SIZES {
            let l = PauseLayout::new(w, h);
            let mut m = menu();
            m.screen_size.set((w, h));
            let mut s = Settings::default();
            let at = |p: Vec2| keys(|i| i.cursor = Some(p));
            let click = |p: Vec2| {
                keys(|i| {
                    i.cursor = Some(p);
                    i.click = true;
                    i.mouse_down = true;
                })
            };
            // A mouse that was there as the screen came up picks nothing;
            // moved over a row, it picks that.
            let quit = l.row(Row::Quit).center();
            tick(&mut m, &mut s, at(quit));
            tick(&mut m, &mut s, at(quit));
            assert_eq!(m.selected(), Row::Resume);
            tick(&mut m, &mut s, at(quit + Vec2::X));
            assert_eq!(m.selected(), Row::Quit);
            // The keyboard can move off it while the mouse stays still.
            tick(&mut m, &mut s, at(quit));
            tick(
                &mut m,
                &mut s,
                keys(|i| {
                    i.cursor = Some(quit);
                    i.up = true;
                }),
            );
            assert_eq!(m.selected(), Row::MainMenu);

            // The arrows step the frame rate; a click on the row goes round.
            let [fps_down, fps_up] = l.arrows(Row::FrameRate).unwrap();
            let out = tick(&mut m, &mut s, click(fps_up.center()));
            assert!(out.changed);
            assert_eq!(s.fps, FrameCap::Fps(30));
            tick(&mut m, &mut s, click(fps_up.center()));
            tick(&mut m, &mut s, click(fps_down.center()));
            assert_eq!(s.fps, FrameCap::Fps(30));
            let fps_row = l.row(Row::FrameRate);
            tick(
                &mut m,
                &mut s,
                click(Vec2::new(fps_row.x + 20.0, fps_row.center().y)),
            );
            assert_eq!(s.fps, FrameCap::Fps(60));

            // The screen lines' arrows step them, and pick their row; the
            // frame rate is left alone.
            let [lines_down, lines_up] = l.arrows(Row::ScreenLines).unwrap();
            let out = tick(&mut m, &mut s, click(lines_up.center()));
            assert!(out.changed);
            assert_eq!(m.selected(), Row::ScreenLines);
            assert_eq!(s.screen_lines, Some(720));
            tick(&mut m, &mut s, click(lines_up.center()));
            tick(&mut m, &mut s, click(lines_up.center()));
            assert_eq!(s.screen_lines, Some(480));
            tick(&mut m, &mut s, click(lines_down.center()));
            assert_eq!(s.screen_lines, Some(540));
            let lines_row = l.row(Row::ScreenLines);
            tick(
                &mut m,
                &mut s,
                click(Vec2::new(lines_row.x + 20.0, lines_row.center().y)),
            );
            assert_eq!(s.screen_lines, Some(480));
            assert_eq!(s.fps, FrameCap::Fps(60));

            // Fullscreen's arrows turn it on and off and pick its row; a
            // click on the row flips it.
            let [off, on] = l.arrows(Row::Fullscreen).unwrap();
            let out = tick(&mut m, &mut s, click(on.center()));
            assert!(out.changed && s.fullscreen, "{w}x{h}");
            assert_eq!(m.selected(), Row::Fullscreen);
            let out = tick(&mut m, &mut s, click(on.center()));
            assert!(!out.changed && s.fullscreen);
            let out = tick(&mut m, &mut s, click(off.center()));
            assert!(out.changed && !s.fullscreen);
            let full_row = l.row(Row::Fullscreen);
            let out = tick(
                &mut m,
                &mut s,
                click(Vec2::new(full_row.x + 20.0, full_row.center().y)),
            );
            assert!(out.changed && s.fullscreen);
            assert!(!out.resume && !out.quit && !out.leave);
            tick(&mut m, &mut s, click(full_row.center()));
            assert!(!s.fullscreen);
            assert_eq!((s.screen_lines, s.fps), (Some(480), FrameCap::Fps(60)));

            // Discord's arrows turn it off and on and pick its row; a
            // click on the row flips it.
            let [off, on] = l.arrows(Row::Discord).unwrap();
            let out = tick(&mut m, &mut s, click(off.center()));
            assert!(out.changed && !s.discord, "{w}x{h}");
            assert_eq!(m.selected(), Row::Discord);
            let out = tick(&mut m, &mut s, click(off.center()));
            assert!(!out.changed && !s.discord);
            let out = tick(&mut m, &mut s, click(on.center()));
            assert!(out.changed && s.discord);
            let discord_row = l.row(Row::Discord);
            let out = tick(
                &mut m,
                &mut s,
                click(Vec2::new(discord_row.x + 20.0, discord_row.center().y)),
            );
            assert!(out.changed && !s.discord);
            assert!(!out.resume && !out.quit && !out.leave);
            tick(&mut m, &mut s, click(discord_row.center()));
            assert!(s.discord && !s.fullscreen);
            assert_eq!((s.screen_lines, s.fps), (Some(480), FrameCap::Fps(60)));

            // And so do those of Check for updates.
            let [off, on] = l.arrows(Row::Updates).unwrap();
            let out = tick(&mut m, &mut s, click(off.center()));
            assert!(out.changed && !s.updates, "{w}x{h}");
            assert_eq!(m.selected(), Row::Updates);
            let out = tick(&mut m, &mut s, click(off.center()));
            assert!(!out.changed && !s.updates);
            let out = tick(&mut m, &mut s, click(on.center()));
            assert!(out.changed && s.updates);
            let updates_row = l.row(Row::Updates);
            let out = tick(
                &mut m,
                &mut s,
                click(Vec2::new(updates_row.x + 20.0, updates_row.center().y)),
            );
            assert!(out.changed && !s.updates);
            assert!(!out.resume && !out.quit && !out.leave);
            tick(&mut m, &mut s, click(updates_row.center()));
            assert!(s.updates && s.discord && !s.fullscreen);

            // Grabbing the volume slider sets it where it was clicked, and
            // dragging follows the cursor, past the ends too.
            let track = l.track(Row::Volume).unwrap();
            let y = track.center().y;
            let out = tick(
                &mut m,
                &mut s,
                click(Vec2::new(track.x + track.w * 0.25, y)),
            );
            assert!(out.changed && out.preview);
            assert_eq!(s.volume, 25, "{w}x{h}");
            assert!(m.dragging());
            let drag = |x: f32, y: f32| {
                keys(|i| {
                    i.cursor = Some(Vec2::new(x, y));
                    i.mouse_down = true;
                })
            };
            tick(&mut m, &mut s, drag(track.x + track.w * 0.6, y));
            assert_eq!(s.volume, 60);
            // Off the row, even over another row, the drag still holds.
            let other = l.row(Row::Resume).center().y;
            tick(&mut m, &mut s, drag(track.right() + 500.0, other));
            assert_eq!(s.volume, 100);
            assert_eq!(m.selected(), Row::Volume);
            tick(&mut m, &mut s, drag(track.x - 30.0, y));
            assert_eq!(s.volume, 0);
            // Let go: the drag ends where it was.
            tick(&mut m, &mut s, at(Vec2::new(track.x + track.w * 0.9, y)));
            assert!(!m.dragging());
            assert_eq!(s.volume, 0);

            // The music's slider the same, heard by itself and leaving the
            // volume where it is.
            for _ in 0..10 {
                tick(&mut m, &mut s, PauseInput::default());
            }
            let track = l.track(Row::Music).unwrap();
            let y = track.center().y;
            let out = tick(
                &mut m,
                &mut s,
                click(Vec2::new(track.x + track.w * 0.25, y)),
            );
            assert!(out.changed && !out.preview);
            assert_eq!((m.selected(), s.music), (Row::Music, 25), "{w}x{h}");
            let out = tick(&mut m, &mut s, drag(track.x - 30.0, y));
            assert!(out.changed && !out.preview);
            assert_eq!((s.music, s.volume), (0, 0));
            tick(&mut m, &mut s, drag(track.right() + 30.0, y));
            assert_eq!((s.music, s.volume), (100, 0));
            tick(&mut m, &mut s, at(Vec2::new(track.x, y)));

            // Sensitivity maps the track's ends to its range.
            let track = l.track(Row::Sensitivity).unwrap();
            let y = track.center().y;
            tick(&mut m, &mut s, click(Vec2::new(track.right() - 0.01, y)));
            assert_eq!(s.sensitivity, SENSITIVITY_MAX);
            tick(&mut m, &mut s, drag(track.x, y));
            assert_eq!(s.sensitivity, SENSITIVITY_MIN);
            let one = (1.0 - SENSITIVITY_MIN) / (SENSITIVITY_MAX - SENSITIVITY_MIN);
            tick(&mut m, &mut s, drag(track.x + track.w * one, y));
            assert_eq!(s.sensitivity, 1.0);
            tick(&mut m, &mut s, at(Vec2::new(track.x, y)));

            // Resume, Main menu and Quit by click.
            let out = tick(&mut m, &mut s, click(l.row(Row::Quit).center()));
            assert!(out.quit && !out.leave);
            let out = tick(&mut m, &mut s, click(l.row(Row::MainMenu).center()));
            assert!(out.leave && !out.quit);
            assert_eq!(m.selected(), Row::MainMenu);
            let out = tick(&mut m, &mut s, click(l.row(Row::Resume).center()));
            assert!(out.resume);
            // A click on nothing does nothing.
            let before = s;
            let out = tick(&mut m, &mut s, click(Vec2::new(2.0, 2.0)));
            assert_eq!((out, s), (PauseOutcome::default(), before));
        }
    }

    #[test]
    fn the_main_menu_row_answers_leave_and_nothing_else() {
        let leave = PauseOutcome {
            leave: true,
            ..Default::default()
        };
        // By the keyboard: nine down from Resume, then Enter.
        let mut m = menu();
        let mut s = Settings::default();
        for _ in 0..9 {
            tick(&mut m, &mut s, keys(|i| i.down = true));
        }
        assert_eq!(m.selected(), Row::MainMenu);
        assert_eq!(tick(&mut m, &mut s, keys(|i| i.activate = true)), leave);
        // Left and right do nothing on it.
        for f in [
            |i: &mut PauseInput| i.left = true,
            |i: &mut PauseInput| i.right = true,
        ] {
            assert_eq!(tick(&mut m, &mut s, keys(f)), PauseOutcome::default());
        }
        assert_eq!(s, Settings::default());
        // By a click, at every size.
        for (w, h) in SIZES {
            let mut m = menu();
            m.screen_size.set((w, h));
            let at = PauseLayout::new(w, h).row(Row::MainMenu).center();
            let out = tick(
                &mut m,
                &mut s,
                keys(|i| {
                    i.cursor = Some(at);
                    i.click = true;
                    i.mouse_down = true;
                }),
            );
            assert_eq!(out, leave, "{w}x{h}");
        }
        assert_eq!(s, Settings::default());
        // The world acts on it at once: the run is put away and the list
        // of characters is up, the game still going.
        use engine::Game;
        let mut world = calm(6);
        run_ticks(&mut world, &[KeyCode::Escape], 1);
        assert!(!world.pause.leave, "not until it is chosen");
        for _ in 0..9 {
            run_ticks(&mut world, &[KeyCode::ArrowDown], 1);
        }
        run_ticks(&mut world, &[KeyCode::Enter], 1);
        assert!(!world.pause.leave && !world.pause.open);
        assert_eq!(world.session.menu, Some(crate::menu::Menu::Characters));
        assert!(!world.pause.quit && !world.wants_quit());
    }

    #[test]
    fn drawing_works_at_every_size() {
        let mut s = Settings::default();
        for (w, h) in SIZES {
            for row in Row::ALL {
                let mut m = menu();
                m.selected = row;
                let mut ui = Ui::new(w, h);
                m.draw(&mut ui, &s);
                assert!(ui.quad_count() > 100, "{w}x{h}");
                assert_eq!(m.screen_size.get(), (w, h));
            }
            s.step_fps(-1, true);
            s.step_screen_lines(-1, true);
            s.set_volume(0);
            s.set_music(0);
            s.set_sensitivity(SENSITIVITY_MAX);
            s.set_fullscreen(!s.fullscreen);
            s.set_discord(!s.discord);
            s.set_updates(!s.updates);
        }
        assert_eq!(fps_label(FrameCap::Vsync), "VSync");
        assert_eq!(fps_label(FrameCap::Fps(144)), "144 FPS");
        assert_eq!(fps_label(FrameCap::Unlimited), "Unlimited");
        let shown: Vec<_> = crate::settings::SCREEN_LINES_CHOICES
            .into_iter()
            .map(screen_lines_label)
            .collect();
        assert_eq!(shown, ["Native", "720", "540", "480", "360"]);
        assert_eq!((on_off_label(true), on_off_label(false)), ("On", "Off"));
        assert_eq!(value_text(Row::Discord, &Settings::default()), "On");
        // Check for updates reads by its own setting, not Discord's.
        assert_eq!(value_text(Row::Updates, &Settings::default()), "On");
        let no_updates = Settings {
            updates: false,
            ..Settings::default()
        };
        assert_eq!(value_text(Row::Updates, &no_updates), "Off");
        assert_eq!(value_text(Row::Discord, &no_updates), "On");
        // The Fullscreen row reads by its own setting: one letter more is
        // drawn for Off than for On.
        assert_eq!(Row::Fullscreen.label(), "Fullscreen");
        let full = |fullscreen: bool| Settings {
            fullscreen,
            ..Settings::default()
        };
        assert_eq!(value_text(Row::Fullscreen, &full(false)), "Off");
        assert_eq!(value_text(Row::Fullscreen, &full(true)), "On");
        let quads = |s: &Settings| {
            let mut ui = Ui::new(1280, 720);
            menu().draw(&mut ui, s);
            ui.quad_count()
        };
        assert_eq!(quads(&full(false)), quads(&full(true)) + 1);
        // The application id is never shown, whatever it is.
        let mut s = Settings {
            discord_app_id: Some(987_654_321),
            ..Settings::default()
        };
        for on in [true, false] {
            s.discord = on;
            for row in Row::ALL {
                assert!(!value_text(row, &s).contains("987"), "{row:?}");
            }
        }
    }

    #[test]
    fn in_a_small_window_it_is_shrunk_to_fit_and_the_mouse_still_finds_it() {
        // Left as it is wherever the panel fits.
        for size in [(1024, 720), (1280, 720), (2560, 1440), LEAST] {
            assert_eq!(fitted(size, LEAST), (size, 1.0));
        }
        for size in [(1024, 700), (1024, 576), (800, 500), (640, 400), (300, 900)] {
            let ((w, h), k) = fitted(size, LEAST);
            let l = PauseLayout::new(w, h);
            let screen = Rect::new(0.0, 0.0, w as f32, h as f32);
            assert!(screen.encloses(&l.panel.inset(-7.0)), "{size:?}");
            let off = l.panel.center() - screen.center();
            assert!(off.abs().max_element() <= 1.0, "{size:?}: {off}");

            let (mut m, mut s) = (menu(), Settings::default());
            m.draw(&mut Ui::new(size.0, size.1), &s);
            let at = |p: Vec2| keys(|i| i.cursor = Some(p * k));
            let press = |p: Vec2| PauseInput {
                click: true,
                mouse_down: true,
                ..at(p)
            };
            tick(&mut m, &mut s, at(Vec2::ZERO));
            for row in Row::ALL {
                tick(&mut m, &mut s, at(l.row(row).center()));
                assert_eq!(m.selected(), row, "{size:?}");
            }
            let [_, up] = l.arrows(Row::FrameRate).unwrap();
            tick(&mut m, &mut s, press(up.center()));
            assert_eq!(s.fps, FrameCap::Fps(30), "{size:?}");
            // A slider follows the mouse, off its row and past its ends too.
            let track = l.track(Row::Volume).unwrap();
            let along = |t: f32| Vec2::new(track.x + track.w * t, track.center().y);
            tick(&mut m, &mut s, press(along(0.25)));
            assert_eq!(s.volume, 25, "{size:?}");
            for (t, volume) in [(0.6, 60), (1.5, 100), (-0.5, 0)] {
                let drag = PauseInput {
                    mouse_down: true,
                    ..at(along(t) - Vec2::new(0.0, 100.0))
                };
                tick(&mut m, &mut s, drag);
                assert_eq!(s.volume, volume, "{size:?}");
            }
            tick(&mut m, &mut s, at(along(0.0)));
            let out = tick(&mut m, &mut s, press(l.row(Row::Quit).center()));
            assert!(out.quit, "{size:?}");
        }
    }

    #[test]
    fn from_the_characters_screen_it_has_the_settings_back_and_quit() {
        for (w, h) in SIZES.into_iter().chain([LEAST]) {
            let l = PauseLayout::of(w, h, &Row::FRONT);
            let screen = Rect::new(0.0, 0.0, w as f32, h as f32);
            assert!(screen.encloses(&l.panel), "{w}x{h}");
            for (&row, r) in Row::FRONT.iter().zip(&l.rows) {
                assert!(l.panel.encloses(r), "{row:?} at {w}x{h}");
                let hit = l.hit(Vec2::new(r.x + 4.0, r.center().y));
                assert_eq!(hit, Some(Hit::Row(row)), "{w}x{h}");
            }
            for row in STEPPED {
                let [down, up] = l.arrows(row).unwrap();
                assert!(l.row(row).encloses(&down) && l.row(row).encloses(&up));
            }
            let hint = l.p(0.0, l.hint_y()).y + l.label().height();
            assert!(hint <= l.panel.bottom() - 24.0 * l.k, "{w}x{h}");
        }
        // Everything that is a setting is on it, and Quit.
        let missing = |r: &&Row| !Row::FRONT.contains(r);
        let missing: Vec<_> = Row::ALL.iter().filter(missing).collect();
        assert_eq!(missing, [&Row::Resume, &Row::MainMenu]);

        let (mut m, mut s) = (PauseMenu::default(), Settings::default());
        m.show_settings();
        assert_eq!(m.selected(), Row::FrameRate);
        tick(&mut m, &mut s, keys(|i| i.right = true));
        assert_eq!(s.fps, FrameCap::Fps(30));
        // Back answers as Resume does, and Escape as Back.
        tick(&mut m, &mut s, keys(|i| i.up = true));
        assert_eq!(m.selected(), Row::Quit);
        tick(&mut m, &mut s, keys(|i| i.up = true));
        assert_eq!(m.selected(), Row::Back);
        let back = PauseOutcome {
            resume: true,
            ..Default::default()
        };
        assert_eq!(tick(&mut m, &mut s, keys(|i| i.activate = true)), back);
        assert_eq!(tick(&mut m, &mut s, keys(|i| i.close = true)), back);
        // Over a run it is the pause screen again.
        m.show();
        assert_eq!(m.selected(), Row::Resume);
        tick(&mut m, &mut s, keys(|i| i.up = true));
        tick(&mut m, &mut s, keys(|i| i.up = true));
        assert_eq!(m.selected(), Row::MainMenu);
    }

    #[test]
    fn only_a_run_that_is_kept_is_said_to_be_saved_on_leaving() {
        let quads = |world: &World| {
            let mut ui = Ui::new(1280, 720);
            world.pause.draw(&mut ui, &world.prefs.values);
            ui.quad_count()
        };
        let note = SAVED_NOTE.chars().filter(|c| *c != ' ').count();
        let mut world = calm(3);
        world.open_pause();
        let kept = quads(&world);
        for (permadeath, said) in [(false, note), (true, 0)] {
            world.character.permadeath = permadeath;
            world.phase = Phase::Dead { t: 0.0 };
            world.open_pause();
            assert_eq!(quads(&world), kept - note + said, "{permadeath}");
        }
        // Alive again, it is said again.
        world.phase = Phase::Playing;
        world.open_pause();
        assert_eq!(quads(&world), kept);
    }

    // The world with the screen up.

    fn calm(seed: u64) -> World {
        let mut world = World::new(Run::new(seed));
        world.combat.enemies.clear();
        world
    }

    /// Runs `ticks` ticks with `keys` held, as the engine does: a key counts
    /// as newly pressed only on the first tick.
    fn run_ticks(world: &mut World, keys: &[KeyCode], ticks: u32) {
        let mut input = InputState::default();
        for &k in keys {
            input.key(k, true);
        }
        for _ in 0..ticks {
            world.tick(&input, DT);
            input.end_tick();
        }
    }

    #[test]
    fn escape_opens_and_closes_the_pause_screen() {
        use engine::Game;
        let mut world = calm(2);
        assert!(world.takes_escape(), "Escape is always the game's");
        assert!(!world.wants_cursor());
        // Held down, it stays open: only a fresh press closes it.
        run_ticks(&mut world, &[KeyCode::Escape], 30);
        assert!(world.pause.open);
        assert!(world.wants_cursor(), "the cursor is freed for the screen");
        run_ticks(&mut world, &[KeyCode::Escape], 1);
        assert!(!world.pause.open);
        assert!(!world.wants_cursor());
        // Enter on Resume closes it too.
        run_ticks(&mut world, &[KeyCode::Escape], 1);
        run_ticks(&mut world, &[KeyCode::Enter], 1);
        assert!(!world.pause.open);
        // Quit asks the engine to stop.
        assert!(!world.wants_quit());
        run_ticks(&mut world, &[KeyCode::Escape], 1);
        run_ticks(&mut world, &[KeyCode::ArrowUp], 1);
        run_ticks(&mut world, &[KeyCode::Enter], 1);
        assert!(world.wants_quit());
    }

    #[test]
    fn escape_closes_a_screen_or_the_map_first() {
        let mut world = calm(2);
        run_ticks(&mut world, &[crate::inventory_ui::TOGGLE_KEY], 1);
        assert!(world.inventory_open);
        run_ticks(&mut world, &[KeyCode::Escape], 1);
        assert!(!world.inventory_open && !world.pause.open);
        run_ticks(&mut world, &[crate::character_ui::TOGGLE_KEY], 1);
        assert!(world.character_open);
        run_ticks(&mut world, &[KeyCode::Escape], 1);
        assert!(!world.character_open && !world.pause.open);
        run_ticks(&mut world, &[KeyCode::Escape], 1);
        assert!(world.pause.open);
        run_ticks(&mut world, &[KeyCode::Escape], 1);
        assert!(!world.pause.open);
        run_ticks(&mut world, &[crate::map_ui::MAP_KEY], 1);
        assert!(world.map_showing());
        run_ticks(&mut world, &[KeyCode::Escape], 1);
        assert!(!world.map_showing() && !world.pause.open);
        run_ticks(&mut world, &[KeyCode::Escape], 1);
        assert!(world.pause.open);
        // The dead can pause too, map or no map.
        let mut world = calm(2);
        world.map_up = crate::map_ui::MapUp::Full;
        world.phase = Phase::Dead { t: 0.0 };
        run_ticks(&mut world, &[KeyCode::Escape], 1);
        assert!(world.pause.open);
    }

    #[test]
    fn losing_the_focus_pauses_a_run_that_is_being_played() {
        use engine::Game;
        let kind = crate::rest::Kind::Short;
        for phase in [
            Phase::Playing,
            Phase::Resting { t: 0.0, kind },
            Phase::Leaving { t: 0.0 },
            Phase::Arriving { t: 0.0 },
        ] {
            let mut world = calm(2);
            world.phase = phase;
            world.focus_lost();
            assert!(world.pause.open, "{phase:?}");
            // It stays up until the player takes it down, and play goes on
            // from where it was.
            run_ticks(&mut world, &[], 60);
            assert!(world.pause.open && world.phase == phase, "{phase:?}");
            run_ticks(&mut world, &[KeyCode::Escape], 1);
            assert!(!world.pause.open);
        }
        // Play goes on under the map, so that pauses too, the map kept.
        let mut world = calm(2);
        run_ticks(&mut world, &[crate::map_ui::MAP_KEY], 1);
        world.focus_lost();
        assert!(world.pause.open && world.map_showing());
        // Up already, it is left as it is.
        run_ticks(&mut world, &[KeyCode::ArrowDown], 1);
        let row = world.pause.selected();
        assert_ne!(row, Row::Resume);
        world.focus_lost();
        assert_eq!(world.pause.selected(), row);
    }

    #[test]
    fn losing_the_focus_leaves_what_is_not_being_played_alone() {
        use engine::Game;
        let still: [fn(&mut World); 5] = [
            |w| w.inventory_open = true,
            |w| w.character_open = true,
            |w| {
                w.enter_town(3);
                w.phase = Phase::Playing;
                w.dealing = Some(crate::town::Role::Trainer);
            },
            |w| w.session.menu = Some(crate::menu::Menu::Characters),
            |w| w.phase = Phase::Dead { t: 0.0 },
        ];
        for (i, set) in still.into_iter().enumerate() {
            let mut world = calm(2);
            set(&mut world);
            world.focus_lost();
            assert!(!world.pause.open, "{i}");
        }
    }

    #[test]
    fn nothing_moves_while_paused() {
        // A fight in progress: enemies about, the player walking.
        let mut world = World::new(Run::new(5));
        run_ticks(&mut world, &[KeyCode::KeyW], 20);
        let mut input = InputState::default();
        input.key(KeyCode::Escape, true);
        world.tick(&input, DT);
        input.end_tick();
        input.key(KeyCode::Escape, false);
        assert!(world.pause.open);
        let before = (
            world.time,
            world.on_floor_for,
            world.player.pos,
            world.player.yaw,
            world.combat.fighter.health,
            world.combat.fighter.stamina,
        );
        let enemies: Vec<_> = world
            .combat
            .enemies
            .iter()
            .map(|e| (e.pos, e.health))
            .collect();
        // Walk, attack and sprint for five seconds with the screen up.
        input.key(KeyCode::KeyW, true);
        input.key(KeyCode::ShiftLeft, true);
        for i in 0..300 {
            input.key(KeyCode::KeyF, i % 2 == 0);
            input.mouse_button(MouseButton::Left, i % 2 == 1);
            world.tick(&input, DT);
            input.end_tick();
        }
        assert!(world.pause.open);
        let after = (
            world.time,
            world.on_floor_for,
            world.player.pos,
            world.player.yaw,
            world.combat.fighter.health,
            world.combat.fighter.stamina,
        );
        assert_eq!(after, before);
        let now: Vec<_> = world
            .combat
            .enemies
            .iter()
            .map(|e| (e.pos, e.health))
            .collect();
        assert_eq!(now, enemies);
        // Nothing is drawn part way between ticks either.
        assert_eq!(world.player.prev_pos, world.player.pos);
        assert!(world.combat.enemies.iter().all(|e| e.prev_pos == e.pos));
        assert!(world.events.is_empty());
    }

    /// Whether the last tick started a swing.
    fn swung(world: &World) -> bool {
        world
            .events
            .iter()
            .any(|e| matches!(e, crate::combat::Event::SwingStarted))
    }

    #[test]
    fn the_click_that_resumes_does_not_swing() {
        let mut world = calm(3);
        world.open_pause();
        // Where Resume is on the screen the world was last drawn at.
        let mut ui = Ui::new(1280, 720);
        world.draw_ui(&mut ui);
        let resume = PauseLayout::new(1280, 720).row(Row::Resume).center();
        let mut input = InputState::default();
        input.set_cursor_pos(Some(resume));
        input.mouse_button(MouseButton::Left, true);
        world.tick(&input, DT);
        input.end_tick();
        assert!(!world.pause.open, "the click resumed");
        // The button stays down a while (the engine lets go of it at the
        // next frame, or the player does): no swing, and no heavy charged
        // up to be loosed on the release.
        for _ in 0..60 {
            world.tick(&input, DT);
            input.end_tick();
            assert!(!swung(&world));
        }
        input.mouse_button(MouseButton::Left, false);
        for _ in 0..30 {
            world.tick(&input, DT);
            input.end_tick();
            assert!(!swung(&world));
        }
        // After that a click attacks as ever.
        input.mouse_button(MouseButton::Left, true);
        input.mouse_button(MouseButton::Left, false);
        let mut any = false;
        for _ in 0..5 {
            world.tick(&input, DT);
            input.end_tick();
            any |= swung(&world);
        }
        assert!(any, "a fresh click must still attack");
    }

    #[test]
    fn changes_apply_at_once_and_are_kept() {
        use engine::Game;
        let dir = std::env::temp_dir().join(format!("soulink-pause-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("settings.cfg");
        let mut world = calm(4);
        world.prefs = crate::settings::Prefs::at(path.clone());
        assert_eq!(world.frame_cap(), FrameCap::Vsync);
        assert_eq!(world.screen_lines(), None, "off unless asked for");
        run_ticks(&mut world, &[KeyCode::Escape], 1);
        run_ticks(&mut world, &[KeyCode::ArrowDown], 1);
        run_ticks(&mut world, &[KeyCode::ArrowRight], 1);
        assert_eq!(world.frame_cap(), FrameCap::Fps(30), "applies at once");
        assert_eq!(
            crate::settings::load(&path).fps,
            FrameCap::Fps(30),
            "and is saved"
        );
        // The screen lines likewise.
        run_ticks(&mut world, &[KeyCode::ArrowDown], 1);
        run_ticks(&mut world, &[KeyCode::ArrowRight], 1);
        run_ticks(&mut world, &[KeyCode::ArrowRight], 1);
        assert_eq!(world.screen_lines(), Some(540), "applies at once");
        assert_eq!(
            crate::settings::load(&path).screen_lines,
            Some(540),
            "and is saved"
        );
        // Fullscreen likewise, on the row after them.
        run_ticks(&mut world, &[KeyCode::ArrowDown], 1);
        run_ticks(&mut world, &[KeyCode::Enter], 1);
        assert!(world.prefs.values.fullscreen && world.pause.open);
        assert!(crate::settings::load(&path).fullscreen, "and is saved");
        run_ticks(&mut world, &[KeyCode::ArrowLeft], 1);
        assert!(!world.prefs.values.fullscreen);
        assert!(!crate::settings::load(&path).fullscreen);
        run_ticks(&mut world, &[KeyCode::ArrowRight], 1);
        assert!(crate::settings::load(&path).fullscreen);
        run_ticks(&mut world, &[KeyCode::ArrowDown], 1);
        run_ticks(&mut world, &[KeyCode::ArrowRight], 1);
        assert_eq!(world.prefs.values.sensitivity, 1.05);
        // A slider held on the move is written once it stops.
        run_ticks(&mut world, &[KeyCode::ArrowDown], 1);
        run_ticks(&mut world, &[KeyCode::ArrowLeft], 40);
        let volume = world.prefs.values.volume;
        assert!(volume < 90, "{volume}");
        assert_eq!(crate::settings::load(&path).volume, 100);
        run_ticks(&mut world, &[], 1);
        assert_eq!(crate::settings::load(&path).volume, volume);
        // The music likewise, on the row after the volume.
        run_ticks(&mut world, &[KeyCode::ArrowDown], 1);
        run_ticks(&mut world, &[KeyCode::ArrowLeft], 1);
        run_ticks(&mut world, &[], 1);
        let kept = crate::settings::load(&path);
        assert_eq!((kept.volume, kept.music), (volume, 95));
        // Discord likewise, on the row after that: written at once.
        run_ticks(&mut world, &[KeyCode::ArrowDown], 1);
        run_ticks(&mut world, &[KeyCode::ArrowLeft], 1);
        assert!(!world.prefs.values.discord);
        assert!(!crate::settings::load(&path).discord, "and is saved");
        run_ticks(&mut world, &[KeyCode::Enter], 1);
        assert!(world.prefs.values.discord && world.pause.open);
        assert!(crate::settings::load(&path).discord);
        run_ticks(&mut world, &[KeyCode::Enter], 1);
        assert!(!crate::settings::load(&path).discord);
        // Check for updates likewise, on the row after that.
        run_ticks(&mut world, &[KeyCode::ArrowDown], 1);
        run_ticks(&mut world, &[KeyCode::ArrowLeft], 1);
        assert!(!world.prefs.values.updates);
        assert!(!crate::settings::load(&path).updates, "and is saved");
        // Mouse look turns by the setting.
        run_ticks(&mut world, &[KeyCode::Escape], 1);
        let yaw = world.player.yaw;
        world.look(Vec2::new(100.0, 0.0));
        let tau = std::f32::consts::TAU;
        let turned = (world.player.yaw - yaw).rem_euclid(tau);
        let plain = {
            let mut w = calm(4);
            let yaw = w.player.yaw;
            w.look(Vec2::new(100.0, 0.0));
            (w.player.yaw - yaw).rem_euclid(tau)
        };
        assert!((turned / plain - 1.05).abs() < 1e-3, "{turned} vs {plain}");
        // A new run keeps them.
        world.phase = Phase::Dead { t: 10.0 };
        run_ticks(&mut world, &[KeyCode::Enter], 1);
        assert_eq!(world.phase, Phase::Playing);
        assert_eq!(world.frame_cap(), FrameCap::Fps(30));
        assert_eq!(world.screen_lines(), Some(540));
        assert!(world.prefs.values.fullscreen);
        assert!(!world.prefs.values.discord);
        assert!(!world.prefs.values.updates);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
