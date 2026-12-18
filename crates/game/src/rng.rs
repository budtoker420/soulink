//! A small seeded random number generator, so every roll can be reproduced.

/// SplitMix64. Fast, tiny, and good enough for game rolls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rng(u64);

impl Rng {
    #[cfg(test)]
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    /// A generator for one purpose within a run: mixes the run seed with a
    /// depth and a `salt` naming the purpose, so streams never line up.
    pub fn for_floor(seed: u64, depth: u32, salt: u64) -> Self {
        let mut rng = Self(seed ^ salt.wrapping_mul(0x9e37_79b9_7f4a_7c15));
        rng.0 = rng.next_u64() ^ u64::from(depth).wrapping_mul(0xd6e8_feb8_6659_fd93);
        rng.next_u64();
        rng
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// Uniform in 0..1 (never 1).
    pub fn unit(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// True with probability `p` (clamped to 0..=1).
    pub fn chance(&mut self, p: f32) -> bool {
        self.unit() < p
    }

    /// Uniform in `lo..hi`.
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.unit()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_stream() {
        let mut a = Rng::new(7);
        let mut b = Rng::new(7);
        assert!((0..100).all(|_| a.next_u64() == b.next_u64()));
        assert_ne!(Rng::new(7).next_u64(), Rng::new(8).next_u64());
    }

    #[test]
    fn floor_streams_differ_by_depth_and_salt() {
        let first = |seed, depth, salt| Rng::for_floor(seed, depth, salt).next_u64();
        assert_eq!(first(1, 1, 1), first(1, 1, 1));
        assert_ne!(first(1, 1, 1), first(1, 2, 1));
        assert_ne!(first(1, 1, 1), first(1, 1, 2));
        assert_ne!(first(1, 1, 1), first(2, 1, 1));
    }

    #[test]
    fn unit_stays_in_range_and_spreads() {
        let mut rng = Rng::new(3);
        let values: Vec<f32> = (0..10_000).map(|_| rng.unit()).collect();
        assert!(values.iter().all(|v| (0.0..1.0).contains(v)));
        let mean = values.iter().sum::<f32>() / values.len() as f32;
        assert!((mean - 0.5).abs() < 0.02, "mean {mean}");
        assert!(!rng.chance(0.0));
        assert!(rng.chance(1.0));
        let r = rng.range(2.0, 3.0);
        assert!((2.0..3.0).contains(&r));
    }
}
