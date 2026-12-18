//! Keyboard and mouse state, gathered from window events.

use std::collections::HashSet;

use glam::Vec2;
use winit::keyboard::KeyCode;

/// What the player is pressing right now.
#[derive(Debug, Default, Clone)]
pub struct InputState {
    held: HashSet<KeyCode>,
    pressed: HashSet<KeyCode>,
    mouse_delta: Vec2,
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

    /// Adds raw mouse motion, in device units (roughly pixels).
    pub fn mouse_motion(&mut self, dx: f64, dy: f64) {
        self.mouse_delta += Vec2::new(dx as f32, dy as f32);
    }

    /// Returns and clears the mouse motion gathered since the last call.
    pub fn take_mouse_delta(&mut self) -> Vec2 {
        std::mem::take(&mut self.mouse_delta)
    }

    /// Clears the per-tick "pressed" set. Called after each simulation tick.
    pub fn end_tick(&mut self) {
        self.pressed.clear();
    }

    /// Forgets everything, e.g. when the window loses focus and would miss
    /// the key-up events.
    pub fn clear(&mut self) {
        self.held.clear();
        self.pressed.clear();
        self.mouse_delta = Vec2::ZERO;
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
    fn mouse_delta_accumulates_and_drains() {
        let mut i = InputState::default();
        i.mouse_motion(2.0, -1.0);
        i.mouse_motion(3.0, 0.5);
        assert_eq!(i.take_mouse_delta(), Vec2::new(5.0, -0.5));
        assert_eq!(i.take_mouse_delta(), Vec2::ZERO);
    }
}
