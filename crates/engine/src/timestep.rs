//! Fixed-timestep accumulator: the simulation ticks at a constant rate while
//! rendering runs as fast as the display allows.

/// Turns irregular frame times into a whole number of fixed simulation steps.
#[derive(Debug, Clone)]
pub struct FixedTimestep {
    step: f64,
    accumulator: f64,
    max_steps: u32,
}

impl FixedTimestep {
    /// A timestep running at `hz` ticks per second. At most `max_steps` ticks
    /// run per frame; time beyond that is dropped so a long stall (debugger,
    /// window drag) does not turn into a burst of catch-up ticks.
    pub fn new(hz: f64, max_steps: u32) -> Self {
        assert!(hz > 0.0, "tick rate must be positive");
        Self {
            step: 1.0 / hz,
            accumulator: 0.0,
            max_steps: max_steps.max(1),
        }
    }

    /// Length of one tick in seconds.
    pub fn dt(&self) -> f32 {
        self.step as f32
    }

    /// Adds `elapsed` seconds of real time and returns how many ticks to run now.
    pub fn advance(&mut self, elapsed: f64) -> u32 {
        if elapsed.is_finite() && elapsed > 0.0 {
            self.accumulator += elapsed;
        }
        let cap = self.step * f64::from(self.max_steps);
        if self.accumulator > cap {
            self.accumulator = cap;
        }
        let mut steps = 0;
        while self.accumulator >= self.step && steps < self.max_steps {
            self.accumulator -= self.step;
            steps += 1;
        }
        steps
    }

    /// How far (0..1) real time has moved into the next tick, for interpolating
    /// between the previous and current simulation states when rendering.
    pub fn alpha(&self) -> f32 {
        (self.accumulator / self.step).clamp(0.0, 1.0) as f32
    }

    /// Drops any banked time, e.g. after the window was minimised.
    pub fn reset(&mut self) {
        self.accumulator = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_steps_from_frame_time() {
        let mut t = FixedTimestep::new(60.0, 8);
        assert_eq!(t.advance(1.0 / 120.0), 0);
        assert!((t.alpha() - 0.5).abs() < 1e-4);
        assert_eq!(t.advance(1.0 / 120.0), 1);
        assert_eq!(t.advance(3.0 / 60.0 + 1e-9), 3);
    }

    #[test]
    fn long_stall_is_capped() {
        let mut t = FixedTimestep::new(60.0, 5);
        assert_eq!(t.advance(10.0), 5);
        // Nothing large is left banked afterwards.
        assert!(t.advance(0.0) <= 1);
    }

    #[test]
    fn bad_input_is_ignored() {
        let mut t = FixedTimestep::new(60.0, 5);
        assert_eq!(t.advance(f64::NAN), 0);
        assert_eq!(t.advance(-1.0), 0);
        assert_eq!(t.alpha(), 0.0);
    }
}
