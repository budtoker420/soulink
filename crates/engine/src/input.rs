//! Keyboard and mouse state, gathered from window events.

use std::collections::HashSet;

use glam::Vec2;
use winit::keyboard::KeyCode;

/// A mouse button the game can read. Other buttons (back, forward, extra
/// buttons) are not reported.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

impl MouseButton {
    fn bit(self) -> u8 {
        match self {
            Self::Left => 1,
            Self::Right => 2,
            Self::Middle => 4,
        }
    }
}

/// What the player is pressing right now.
#[derive(Debug, Default, Clone)]
pub struct InputState {
    held: HashSet<KeyCode>,
    pressed: HashSet<KeyCode>,
    mouse_delta: Vec2,
    /// Mouse buttons held down, one bit per [`MouseButton`].
    buttons_held: u8,
    /// Mouse buttons that went down since the last tick.
    buttons_pressed: u8,
    /// Cursor position in window pixels, if inside the window.
    cursor: Option<Vec2>,
    /// Notches the mouse wheel was turned since the last tick.
    wheel: f32,
    /// What was typed since the last tick.
    typed: String,
}

impl InputState {
    /// Whether `key` is currently held down.
    pub fn is_held(&self, key: KeyCode) -> bool {
        self.held.contains(&key)
    }

    /// Whether `key` went down since the last simulation tick.
    pub fn was_pressed(&self, key: KeyCode) -> bool {
        self.pressed.contains(&key)
    }

    /// Records a key going down or up. Auto-repeat presses are ignored.
    pub fn key(&mut self, key: KeyCode, down: bool) {
        if down {
            if self.held.insert(key) {
                self.pressed.insert(key);
            }
        } else {
            self.held.remove(&key);
        }
    }

    /// What was typed since the last simulation tick, in order and with the
    /// repeats of a key held down: the characters the keyboard's own layout
    /// gives, a Backspace as `'\u{8}'`, and whatever other control characters
    /// keys such as Enter make.
    pub fn typed(&self) -> &str {
        &self.typed
    }

    /// Records `text` being typed.
    pub fn type_text(&mut self, text: &str) {
        self.typed.push_str(text);
    }

    /// Records a key found to be down already, as when the window gets the
    /// focus: held from here on, but no fresh press.
    pub fn key_already_down(&mut self, key: KeyCode) {
        self.held.insert(key);
    }

    /// Whether `button` is currently held down.
    pub fn mouse_held(&self, button: MouseButton) -> bool {
        self.buttons_held & button.bit() != 0
    }

    /// Whether `button` went down since the last simulation tick: true only
    /// on the tick the button went down, like [`InputState::was_pressed`].
    pub fn mouse_pressed(&self, button: MouseButton) -> bool {
        self.buttons_pressed & button.bit() != 0
    }

    /// Records a mouse button going down or up. A second "down" without an
    /// "up" in between is not a fresh press.
    pub fn mouse_button(&mut self, button: MouseButton, down: bool) {
        let bit = button.bit();
        if down {
            if self.buttons_held & bit == 0 {
                self.buttons_pressed |= bit;
            }
            self.buttons_held |= bit;
        } else {
            self.buttons_held &= !bit;
        }
    }

    /// Releases every mouse button and forgets presses not yet seen by a
    /// tick, e.g. when the cursor is released and button-up events would be
    /// missed.
    pub fn release_mouse_buttons(&mut self) {
        self.buttons_held = 0;
        self.buttons_pressed = 0;
    }

    /// Cursor position in window pixels (origin top-left, same space as Ui
    /// coordinates), or None when it is outside the window or unknown.
    pub fn cursor_pos(&self) -> Option<Vec2> {
        self.cursor
    }

    /// Records the cursor moving (what app.rs calls; tests call it too). None = left the window.
    /// Non-finite positions count as unknown.
    pub fn set_cursor_pos(&mut self, pos: Option<Vec2>) {
        self.cursor = pos.filter(|p| p.is_finite());
    }

    /// How far the mouse wheel was turned since the last simulation tick, in
    /// notches: above 0 away from the player (towards the top of a list),
    /// below 0 towards them. A touchpad gives parts of a notch.
    pub fn wheel(&self) -> f32 {
        self.wheel
    }

    /// Records the mouse wheel turning by `notches`. A turn that is not a
    /// finite number is none.
    pub fn mouse_wheel(&mut self, notches: f32) {
        if notches.is_finite() {
            self.wheel += notches;
        }
    }

    /// Adds raw mouse motion, in device units (roughly pixels).
    pub fn mouse_motion(&mut self, dx: f64, dy: f64) {
        self.mouse_delta += Vec2::new(dx as f32, dy as f32);
    }

    /// Returns and clears the mouse motion gathered since the last call.
    pub fn take_mouse_delta(&mut self) -> Vec2 {
        std::mem::take(&mut self.mouse_delta)
    }

    /// Clears the per-tick "pressed" set, what was typed and the wheel's
    /// turn. Called after each simulation tick.
    pub fn end_tick(&mut self) {
        self.pressed.clear();
        self.typed.clear();
        self.buttons_pressed = 0;
        self.wheel = 0.0;
    }

    /// Forgets everything, e.g. when the window loses focus and would miss
    /// the key-up events. The cursor position is kept: it is still where it
    /// was, and moving or leaving the window updates it.
    pub fn clear(&mut self) {
        self.held.clear();
        self.pressed.clear();
        self.typed.clear();
        self.mouse_delta = Vec2::ZERO;
        self.wheel = 0.0;
        self.release_mouse_buttons();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn held_and_pressed() {
        let mut i = InputState::default();
        i.key(KeyCode::KeyW, true);
        assert!(i.is_held(KeyCode::KeyW));
        assert!(i.was_pressed(KeyCode::KeyW));
        i.end_tick();
        assert!(i.is_held(KeyCode::KeyW));
        assert!(!i.was_pressed(KeyCode::KeyW));
        // Auto-repeat does not count as a fresh press.
        i.key(KeyCode::KeyW, true);
        assert!(!i.was_pressed(KeyCode::KeyW));
        i.key(KeyCode::KeyW, false);
        assert!(!i.is_held(KeyCode::KeyW));
    }

    #[test]
    fn a_key_already_down_is_held_and_was_not_pressed() {
        let mut i = InputState::default();
        i.key_already_down(KeyCode::KeyW);
        assert!(i.is_held(KeyCode::KeyW));
        assert!(!i.was_pressed(KeyCode::KeyW));
        // Nor do its repeats make a press of it.
        i.key(KeyCode::KeyW, true);
        assert!(!i.was_pressed(KeyCode::KeyW));
        i.key(KeyCode::KeyW, false);
        i.key(KeyCode::KeyW, true);
        assert!(i.was_pressed(KeyCode::KeyW));
    }

    #[test]
    fn mouse_buttons_held_and_pressed() {
        let mut i = InputState::default();
        i.mouse_button(MouseButton::Left, true);
        assert!(i.mouse_held(MouseButton::Left));
        assert!(i.mouse_pressed(MouseButton::Left));
        assert!(!i.mouse_held(MouseButton::Right));
        assert!(!i.mouse_pressed(MouseButton::Middle));
        i.end_tick();
        assert!(i.mouse_held(MouseButton::Left));
        assert!(!i.mouse_pressed(MouseButton::Left));
        // A repeated "down" is not a fresh press.
        i.mouse_button(MouseButton::Left, true);
        assert!(!i.mouse_pressed(MouseButton::Left));
        i.mouse_button(MouseButton::Left, false);
        assert!(!i.mouse_held(MouseButton::Left));
    }

    #[test]
    fn quick_click_still_counts_as_a_press_for_one_tick() {
        let mut i = InputState::default();
        i.mouse_button(MouseButton::Right, true);
        i.mouse_button(MouseButton::Right, false);
        assert!(i.mouse_pressed(MouseButton::Right));
        assert!(!i.mouse_held(MouseButton::Right));
        i.end_tick();
        assert!(!i.mouse_pressed(MouseButton::Right));
    }

    #[test]
    fn buttons_are_independent_and_clear_releases_them() {
        let mut i = InputState::default();
        i.mouse_button(MouseButton::Left, true);
        i.mouse_button(MouseButton::Middle, true);
        i.mouse_button(MouseButton::Left, false);
        assert!(!i.mouse_held(MouseButton::Left));
        assert!(i.mouse_held(MouseButton::Middle));
        i.key(KeyCode::KeyW, true);
        i.clear();
        for b in [MouseButton::Left, MouseButton::Right, MouseButton::Middle] {
            assert!(!i.mouse_held(b) && !i.mouse_pressed(b));
        }
        assert!(!i.is_held(KeyCode::KeyW));
        i.mouse_button(MouseButton::Middle, true);
        i.release_mouse_buttons();
        assert!(!i.mouse_held(MouseButton::Middle));
        assert!(!i.mouse_pressed(MouseButton::Middle));
    }

    #[test]
    fn cursor_position() {
        let mut i = InputState::default();
        assert_eq!(i.cursor_pos(), None);
        i.set_cursor_pos(Some(Vec2::new(10.0, 20.5)));
        assert_eq!(i.cursor_pos(), Some(Vec2::new(10.0, 20.5)));
        i.end_tick();
        i.clear();
        assert_eq!(i.cursor_pos(), Some(Vec2::new(10.0, 20.5)));
        i.set_cursor_pos(Some(Vec2::new(f32::NAN, 1.0)));
        assert_eq!(i.cursor_pos(), None);
        i.set_cursor_pos(Some(Vec2::ONE));
        i.set_cursor_pos(None);
        assert_eq!(i.cursor_pos(), None);
    }

    #[test]
    fn the_wheel_adds_up_until_the_tick_has_seen_it() {
        let mut i = InputState::default();
        assert_eq!(i.wheel(), 0.0);
        i.mouse_wheel(1.0);
        i.mouse_wheel(-2.5);
        i.mouse_wheel(f32::NAN);
        i.mouse_wheel(f32::INFINITY);
        assert_eq!(i.wheel(), -1.5);
        assert_eq!(i.wheel(), -1.5, "asking does not take it");
        i.end_tick();
        assert_eq!(i.wheel(), 0.0);
        i.mouse_wheel(3.0);
        i.clear();
        assert_eq!(i.wheel(), 0.0);
    }

    #[test]
    fn what_is_typed_waits_for_one_tick_and_is_lost_with_the_focus() {
        let mut i = InputState::default();
        i.type_text("Or");
        i.type_text("\u{8}");
        assert_eq!(i.typed(), "Or\u{8}");
        i.end_tick();
        assert_eq!(i.typed(), "");
        i.type_text("c");
        i.clear();
        assert_eq!(i.typed(), "");
    }

    #[test]
    fn mouse_delta_accumulates_and_drains() {
        let mut i = InputState::default();
        i.mouse_motion(2.0, -1.0);
        i.mouse_motion(3.0, 0.5);
        assert_eq!(i.take_mouse_delta(), Vec2::new(5.0, -0.5));
        assert_eq!(i.take_mouse_delta(), Vec2::ZERO);
    }
}
