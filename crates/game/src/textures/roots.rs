//! Dead roots come down through the roof of a cave: one picture of a clump
//! of them hanging, cut out against nothing as the cobwebs are, for cards
//! crossed through one another ([`crate::rock`]). The roof is at the top of
//! the picture.

use super::clutter::paint_alpha;
use super::world::grit;
use super::*;

/// One length of root: from, to, and how thick it is at either end.
struct Length {
    a: [f32; 2],
    b: [f32; 2],
    ra: f32,
    rb: f32,
}

/// Grows a root from `at` for `n` lengths, wandering and thinning as it
/// goes and putting out thinner ones to either side.
fn grow(out: &mut Vec<Length>, mut at: [f32; 2], mut heading: f32, mut r: f32, n: u32, seed: u32) {
    for i in 0..n {
        let step = 5.0 + 5.0 * rand(i, 0, seed);
        // It swings about and always comes back to hanging down.
        heading = 0.72 * heading + 1.5 * (rand(i, 1, seed) - 0.5);
        let next = [at[0] + step * heading.sin(), at[1] + step * heading.cos()];
        let thin = r * (1.0 - 0.75 / n as f32).max(0.5);
        out.push(Length {
            a: at,
            b: next,
            ra: r,
            rb: thin,
        });
        if r > 0.55 && rand(i, 2, seed) < 0.55 {
            let side = if rand(i, 3, seed) < 0.5 { 1.0 } else { -1.0 };
            let turn = heading + side * (0.6 + 0.5 * rand(i, 4, seed));
            grow(out, next, turn, thin * 0.55, 3 + n / 3, hash(i, 5, seed));
        }
        (at, r) = (next, thin);
    }
}

pub fn roots() -> Image {
    let mut lengths = Vec::new();
    for i in 0..9 {
        let x = 22.0 + 84.0 * (i as f32 + rand(i, 0, 0x7007)) / 9.0;
        // The thickest and longest in the middle of the clump.
        let middle = 1.0 - ((x - 64.0) / 46.0).abs().min(1.0);
        let r = 0.8 + 2.1 * middle * (0.4 + 0.6 * rand(i, 1, 0x7007));
        let n = 5 + (8.0 * middle * (0.5 + 0.5 * rand(i, 2, 0x7007))) as u32;
        let out = (x - 64.0) / 110.0;
        grow(&mut lengths, [x, -2.0], out, r, n, hash(i, 3, 0x7007));
    }
    paint_alpha(move |x, y| {
        // The nearest root's middle: how far off it is, as a share of its
        // thickness there, and which side of it this is.
        let (mut best, mut side, mut gap) = (f32::MAX, 0.0, f32::MAX);
        for l in &lengths {
            let (dx, dy) = (l.b[0] - l.a[0], l.b[1] - l.a[1]);
            let t = ((x - l.a[0]) * dx + (y - l.a[1]) * dy) / (dx * dx + dy * dy).max(1e-4);
            let t = t.clamp(0.0, 1.0);
            let r = lerp(l.ra, l.rb, t);
            let off = [x - l.a[0] - dx * t, y - l.a[1] - dy * t];
            let d = off[0].hypot(off[1]);
            if d / r < best {
                best = d / r;
                gap = d - r;
                side = (off[0] * LIGHT_FROM[0] + off[1] * LIGHT_FROM[1]) / r;
            }
        }
        let fine = grit(x, y, 0x7008);
        let bark = fbm2(x, y, 40, 8, 2, 0x7009);
        let shade = 0.72 + 0.4 * side.clamp(-1.0, 1.0) + 0.35 * (bark - 0.5) + 0.2 * fine;
        let col = scale(mix(UMBER, SLATE, 0.25), shade.max(0.25));
        // Nothing within a unit of the picture's sides or its foot, so that
        // what wraps round never shows.
        let inside = x > 1.0 && x < S - 1.5 && y < S - 1.5;
        let alpha = if inside {
            smoothstep(0.35, -0.35, gap)
        } else {
            0.0
        };
        (col, alpha)
    })
}

/// The painted light, from the upper left.
const LIGHT_FROM: [f32; 2] = [-0.6, -0.5];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roots_hang_from_the_roof_and_are_mostly_air() {
        let img = roots();
        let solid = |y0: u32, y1: u32| {
            let n = (y0..y1)
                .flat_map(|y| (0..SIZE).map(move |x| (x, y)))
                .filter(|&(x, y)| img.get(x, y)[3] >= 128)
                .count();
            n as f32 / ((y1 - y0) * SIZE) as f32
        };
        let all = solid(0, SIZE);
        assert!((0.05..0.35).contains(&all), "{all}");
        // Thick at the roof, a few long ones reaching far down.
        assert!(solid(0, SIZE / 4) > 1.5 * solid(SIZE / 2, SIZE * 3 / 4));
        assert!(solid(SIZE / 2, SIZE) > 0.005);
    }
}
