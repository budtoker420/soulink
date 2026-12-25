//! The character screen: a full-screen modal over the dimmed 3D view, opened
//! with [`TOGGLE_KEY`]. It says what the character's numbers are, what each
//! is made up of, what bonuses the character has and from where, and what
//! each works on in the kit as it stands ([`crate::sheet`]).
//!
//! Input handling is pure ([`CharacterScreen::update`] over a
//! [`SheetInput`]) so it is tested without a window.

// Until the game puts the screen up: the seam is laid first.
#![allow(dead_code)]

use engine::{InputState, KeyCode, MouseButton, Ui, glam::Vec2};

use crate::{
    inventory_ui::{self, BONE, DIM, GOLD, Layout, board_panel},
    items::Character,
    sheet::Sheet,
};

/// Opens and closes the screen. Escape closes it too.
pub const TOGGLE_KEY: KeyCode = KeyCode::KeyC;

/// One tick's input for the screen.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SheetInput {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    /// [`TOGGLE_KEY`] or Escape.
    pub close: bool,
    /// The inventory's key: the game puts that screen up in this one's
    /// place.
    pub inventory: bool,
    /// Mouse position in screen pixels (the same space as the `Ui`).
    pub cursor: Option<Vec2>,
    pub left_click: bool,
}

impl SheetInput {
    pub fn from_input(input: &InputState) -> Self {
        let any = |keys: &[KeyCode]| keys.iter().any(|&k| input.was_pressed(k));
        Self {
            up: any(&[KeyCode::ArrowUp, KeyCode::KeyW]),
            down: any(&[KeyCode::ArrowDown, KeyCode::KeyS]),
            left: any(&[KeyCode::ArrowLeft, KeyCode::KeyA]),
            right: any(&[KeyCode::ArrowRight, KeyCode::KeyD]),
            close: any(&[TOGGLE_KEY, KeyCode::Escape]),
            inventory: any(&[inventory_ui::TOGGLE_KEY]),
            cursor: input.cursor_pos(),
            left_click: input.mouse_pressed(MouseButton::Left),
        }
    }
}

/// What a tick of the screen produced for the game.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SheetOutcome {
    /// The player closed the screen.
    pub close: bool,
    /// The player asked for the inventory in its place.
    pub inventory: bool,
}

/// The screen's state between ticks.
#[derive(Debug, Clone, Default)]
pub struct CharacterScreen {}

impl CharacterScreen {
    pub fn new() -> Self {
        Self::default()
    }

    /// The screen has just been put up: it starts as it would the first
    /// time, whatever the mouse was on when it was last closed.
    pub fn opened(&mut self) {}

    /// One tick of the screen over `sheet`, the character's as they stand.
    pub fn update(&mut self, sheet: &Sheet, input: &SheetInput, dt: f32) -> SheetOutcome {
        let _ = (sheet, dt);
        SheetOutcome {
            close: input.close,
            inventory: input.inventory,
        }
    }

    /// Draws the whole screen over whatever is already in `ui`.
    pub fn draw(&self, ui: &mut Ui, ch: &Character, sheet: &Sheet) {
        // STAND-IN: the numbers down the panel, plainly.
        let l = Layout::new(ui.width(), ui.height());
        ui.fade_to_black(DIM);
        board_panel(ui, l.panel, l.k());
        let at = l.p(40.0, 36.0);
        l.title().draw(ui, at.x, at.y, BONE, &ch.name);
        for (i, line) in sheet.lines.iter().enumerate() {
            let y = l.p(0.0, 80.0 + 22.0 * i as f32).y;
            l.body().draw(ui, at.x, y, GOLD, &line.label);
            l.body()
                .draw(ui, l.p(260.0, 0.0).x, y, BONE, &line.value);
        }
    }
}
