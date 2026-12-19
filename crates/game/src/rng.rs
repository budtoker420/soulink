//! A small seeded random number generator, so every roll can be reproduced.

use std::{
    collections::hash_map::RandomState,
    hash::{BuildHasher, Hasher},
    time::{SystemTime, UNIX_EPOCH},
};

/// A seed nobody chose, different every time the game is started: the
/// system clock's nanoseconds, the process id and the standard library's
/// randomly keyed hasher, mixed through a SplitMix step. Each call gives
/// another.
pub fn fresh_seed() -> u64 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    // Each RandomState gets keys of its own, so even two calls within one
    // tick of the clock hash apart.
    let pid = std::process::id();
    let mut hasher = RandomState::new().build_hasher();
    hasher.write_u128(nanos);
    hasher.write_u32(pid);
    let clock = (nanos as u64) ^ ((nanos >> 64) as u64);
    let mut rng = Rng(hasher.finish() ^ clock ^ u64::from(pid).wrapping_mul(0xd6e8_feb8_6659_fd93));
    rng.next_u64()
}

/// SplitMix64. Fast, tiny, and good enough for game rolls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rng(u64);

impl Rng {
    /// A generator starting from `seed`. The same seed always gives the same
    /// stream.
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

    /// The next 64 random bits.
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

    /// Uniform in `0..n`; 0 when `n` is 0.
    pub fn below(&mut self, n: usize) -> usize {
        // Multiply-shift: unbiased enough for game rolls, and free of the
        // low-bit patterns a plain modulo would show.
        ((u128::from(self.next_u64()) * n as u128) >> 64) as usize
    }

    /// Uniform in `lo..=hi`. Gives `lo` when `hi < lo`.
    pub fn int(&mut self, lo: u32, hi: u32) -> u32 {
        if hi <= lo {
            return lo;
        }
        lo + self.below((hi - lo) as usize + 1) as u32
    }

    /// One element of `xs`, uniformly. Panics if `xs` is empty.
    pub fn pick<'a, T>(&mut self, xs: &'a [T]) -> &'a T {
        assert!(!xs.is_empty(), "pick from an empty slice");
        &xs[self.below(xs.len())]
    }

    /// Shuffles `xs` in place (Fisher-Yates).
    pub fn shuffle<T>(&mut self, xs: &mut [T]) {
        for i in (1..xs.len()).rev() {
            xs.swap(i, self.below(i + 1));
        }
    }

    /// An index into `weights`, each chosen in proportion to its weight.
    /// Weights that are zero, negative or not finite are never chosen; if
    /// none is positive, gives 0.
    pub fn weighted(&mut self, weights: &[f32]) -> usize {
        let usable = |w: f32| if w.is_finite() && w > 0.0 { w } else { 0.0 };
        let total: f32 = weights.iter().map(|&w| usable(w)).sum();
        if total <= 0.0 {
            return 0;
        }
        let mut left = self.unit() * total;
        let mut last = 0;
        for (i, &w) in weights.iter().enumerate() {
            let w = usable(w);
            if w <= 0.0 {
                continue;
            }
            if left < w {
                return i;
            }
            left -= w;
            last = i;
        }
        // Rounding can leave a sliver past the end: the last usable weight
        // takes it.
        last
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
    fn fresh_seeds_all_differ() {
        let seeds: Vec<u64> = (0..64).map(|_| fresh_seed()).collect();
        let mut unique = seeds.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), seeds.len(), "{seeds:?}");
        assert!(!seeds.contains(&1), "not the old fixed seed");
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

    #[test]
    fn integers_cover_their_range_evenly() {
        let mut rng = Rng::new(11);
        let mut seen = [0u32; 6];
        for _ in 0..60_000 {
            let v = rng.int(3, 8);
            assert!((3..=8).contains(&v));
            seen[(v - 3) as usize] += 1;
        }
        assert!(
            seen.iter().all(|&n| (9_400..10_600).contains(&n)),
            "{seen:?}"
        );
        assert_eq!(rng.int(5, 5), 5);
        assert_eq!(rng.int(5, 2), 5);
        assert_eq!(rng.below(0), 0);
        assert!((0..1000).all(|_| rng.below(3) < 3));
    }

    #[test]
    fn pick_and_shuffle() {
        let mut rng = Rng::new(5);
        let xs = [1, 2, 3, 4];
        for _ in 0..100 {
            assert!(xs.contains(rng.pick(&xs)));
        }
        let mut ys: Vec<u32> = (0..50).collect();
        rng.shuffle(&mut ys);
        assert_ne!(ys, (0..50).collect::<Vec<_>>());
        ys.sort_unstable();
        assert_eq!(ys, (0..50).collect::<Vec<_>>());
    }

    #[test]
    fn weighted_follows_the_weights() {
        let mut rng = Rng::new(9);
        let mut seen = [0u32; 4];
        for _ in 0..40_000 {
            seen[rng.weighted(&[1.0, 0.0, 3.0, -2.0])] += 1;
        }
        assert_eq!(seen[1], 0);
        assert_eq!(seen[3], 0);
        let share = seen[2] as f32 / 40_000.0;
        assert!((share - 0.75).abs() < 0.02, "{share}");
        assert_eq!(rng.weighted(&[]), 0);
        assert_eq!(rng.weighted(&[0.0, f32::NAN]), 0);
        assert_eq!(rng.weighted(&[0.0, 2.0]), 1);
    }
}
