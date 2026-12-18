//! Where a run has got to: which floor the player is on, counted from the top.

use dungeon::{Floor, GenParams};

/// Floors in one layer. The fifth is the layer's boss floor.
pub const FLOORS_PER_LAYER: u32 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Run {
    /// Seed for the whole run; every floor is derived from it and the depth.
    pub seed: u64,
    /// Floors from the start of the run, starting at 1.
    pub depth: u32,
}

impl Run {
    #[cfg(test)]
    pub fn new(seed: u64) -> Self {
        Self::at_depth(seed, 1)
    }

    /// A run already `depth` floors down. A depth of 0 counts as 1.
    pub fn at_depth(seed: u64, depth: u32) -> Self {
        Self {
            seed,
            depth: depth.max(1),
        }
    }

    /// Which layer of five floors this is, starting at 1.
    pub fn layer(&self) -> u32 {
        (self.depth - 1) / FLOORS_PER_LAYER + 1
    }

    /// The floor's position within its layer, 1 to 5.
    pub fn floor_in_layer(&self) -> u32 {
        (self.depth - 1) % FLOORS_PER_LAYER + 1
    }

    /// Generates the floor at the current depth. The generator mixes the depth
    /// into the seed, so each depth of a run gets its own layout.
    pub fn generate_floor(&self) -> Floor {
        dungeon::generate(
            self.seed,
            &GenParams {
                depth: self.depth,
                ..GenParams::default()
            },
        )
    }

    /// Moves one floor down.
    pub fn descend(&mut self) {
        self.depth = self.depth.saturating_add(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layers_are_five_floors() {
        let at = |d| Run::at_depth(1, d);
        assert_eq!((at(1).layer(), at(1).floor_in_layer()), (1, 1));
        assert_eq!((at(5).layer(), at(5).floor_in_layer()), (1, 5));
        assert_eq!((at(6).layer(), at(6).floor_in_layer()), (2, 1));
        assert_eq!((at(13).layer(), at(13).floor_in_layer()), (3, 3));
        assert_eq!(at(0).depth, 1);
    }

    #[test]
    fn each_depth_has_its_own_floor_and_repeats_exactly() {
        let mut run = Run::new(9);
        let first = run.generate_floor();
        assert_eq!(first, Run::new(9).generate_floor());
        run.descend();
        assert_eq!(run.depth, 2);
        assert_ne!(first, run.generate_floor());
    }

    #[test]
    fn descending_never_overflows() {
        let mut run = Run::at_depth(1, u32::MAX);
        run.descend();
        assert_eq!(run.depth, u32::MAX);
    }
}
