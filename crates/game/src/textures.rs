//! Procedural textures, generated at startup. Small and blocky on purpose:
//! sampled with nearest-neighbour filtering they give a chunky retro look.

use engine::Image;

/// Texture size in pixels (square). One texture spans one tile.
pub const SIZE: u32 = 32;

/// Texture array layers, in the order [`all`] returns them.
pub mod layer {
    pub const WALL: u32 = 0;
    pub const FLOOR: u32 = 1;
    pub const CEILING: u32 = 2;
    pub const DOOR: u32 = 3;
    pub const STAIRS: u32 = 4;
}

/// Every texture layer, indexed by the constants in [`layer`].
pub fn all() -> Vec<Image> {
    vec![
        stone_wall(),
        flagstone_floor(),
        ceiling(),
        wooden_door(),
        stairs_down(),
    ]
}

/// Integer hash: cheap, deterministic, good enough for texture noise.
fn hash(x: u32, y: u32, seed: u32) -> u32 {
    let mut h =
        x.wrapping_mul(0x8da6_b343) ^ y.wrapping_mul(0xd816_3841) ^ seed.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^ (h >> 15)
}

/// Random value in 0..1 for an integer cell.
fn rand(x: u32, y: u32, seed: u32) -> f32 {
    (hash(x, y, seed) & 0xffff) as f32 / 65535.0
}

/// Smooth value noise in 0..1 with cells of `cell` pixels, tiling every
/// [`SIZE`] pixels (`cell` must divide [`SIZE`]).
fn value_noise(x: u32, y: u32, cell: u32, seed: u32) -> f32 {
    let period = SIZE / cell;
    let (cx, cy) = (x / cell, y / cell);
    let fx = (x % cell) as f32 / cell as f32;
    let fy = (y % cell) as f32 / cell as f32;
    let corner = |dx: u32, dy: u32| rand((cx + dx) % period, (cy + dy) % period, seed);
    let sx = fx * fx * (3.0 - 2.0 * fx);
    let sy = fy * fy * (3.0 - 2.0 * fy);
    let top = corner(0, 0) + (corner(1, 0) - corner(0, 0)) * sx;
    let bottom = corner(0, 1) + (corner(1, 1) - corner(0, 1)) * sx;
    top + (bottom - top) * sy
}

/// An sRGB colour scaled by `k`, clamped, as an opaque pixel.
fn shade(rgb: [f32; 3], k: f32) -> [u8; 4] {
    let c = |v: f32| ((v * k).clamp(0.0, 1.0) * 255.0).round() as u8;
    [c(rgb[0]), c(rgb[1]), c(rgb[2]), 255]
}

/// Grey-brown stone blocks in running bond, 16x8 px, with dark mortar and bevels.
pub fn stone_wall() -> Image {
    const STONE: [f32; 3] = [0.50, 0.46, 0.41];
    const MORTAR: [f32; 3] = [0.17, 0.15, 0.13];
    Image::from_fn(SIZE, SIZE, |x, y| {
        let row = y / 8;
        let shifted = (x + if row % 2 == 1 { 8 } else { 0 }) % SIZE;
        let col = shifted / 16;
        let (bx, by) = (shifted % 16, y % 8);
        if by == 7 || bx == 15 {
            return shade(MORTAR, 0.8 + 0.4 * rand(x, y, 11));
        }
        let block = 0.72 + 0.38 * rand(col, row, 1);
        let mut k = block * (0.88 + 0.22 * value_noise(x, y, 4, 2)) * (0.94 + 0.12 * rand(x, y, 3));
        if by == 0 {
            k *= 1.18;
        } else if by == 6 || bx == 14 {
            k *= 0.78;
        } else if bx == 0 {
            k *= 1.08;
        }
        // Occasional chips and stains.
        if rand(x, y, 4) > 0.965 {
            k *= 0.6;
        }
        shade(STONE, k)
    })
}

/// Large flagstones (16x16 px, alternate rows offset) with grimy joints.
pub fn flagstone_floor() -> Image {
    const SLAB: [f32; 3] = [0.40, 0.37, 0.33];
    const JOINT: [f32; 3] = [0.12, 0.12, 0.09];
    Image::from_fn(SIZE, SIZE, |x, y| {
        let row = y / 16;
        let shifted = (x + if row % 2 == 1 { 8 } else { 0 }) % SIZE;
        let col = shifted / 16;
        let (sx, sy) = (shifted % 16, y % 16);
        if sx == 15 || sy == 15 {
            return shade(JOINT, 0.8 + 0.5 * rand(x, y, 21));
        }
        let slab = 0.75 + 0.3 * rand(col, row, 22);
        let mut k = slab * (0.8 + 0.3 * value_noise(x, y, 8, 23)) * (0.93 + 0.14 * rand(x, y, 24));
        if sy == 0 || sx == 0 {
            k *= 1.1;
        } else if sy == 14 || sx == 14 {
            k *= 0.85;
        }
        if rand(x, y, 25) > 0.95 {
            k *= 0.7;
        }
        shade(SLAB, k)
    })
}

/// Dark, rough vaulted stone, low contrast so it recedes.
pub fn ceiling() -> Image {
    const ROCK: [f32; 3] = [0.30, 0.28, 0.27];
    Image::from_fn(SIZE, SIZE, |x, y| {
        let rough =
            0.65 + 0.45 * value_noise(x, y, 8, 31) * (0.85 + 0.3 * value_noise(x, y, 2, 32));
        let mut k = rough * (0.93 + 0.14 * rand(x, y, 33));
        // Faint joints between big blocks.
        if x % 16 == 15 || y % 16 == 15 {
            k *= 0.7;
        }
        shade(ROCK, k)
    })
}

/// Vertical oak planks with two riveted iron bands: used for door frames.
pub fn wooden_door() -> Image {
    const WOOD: [f32; 3] = [0.48, 0.30, 0.16];
    const IRON: [f32; 3] = [0.24, 0.24, 0.26];
    Image::from_fn(SIZE, SIZE, |x, y| {
        let band = (5..8).contains(&y) || (24..27).contains(&y);
        if band {
            let rivet = x % 8 == 3 && (y == 6 || y == 25);
            let k = if rivet {
                1.9
            } else if y == 5 || y == 24 {
                1.25
            } else {
                0.9 + 0.2 * rand(x, y, 41)
            };
            return shade(IRON, k);
        }
        let plank = x / 8;
        if x % 8 == 7 {
            return shade(WOOD, 0.3);
        }
        // Grain runs along the plank: stretched noise.
        let grain = rand(x, plank * 7 + y / 6, 42);
        let k =
            (0.7 + 0.3 * rand(plank, 0, 43)) * (0.8 + 0.3 * grain) * (0.95 + 0.1 * rand(x, y, 44));
        shade(WOOD, k)
    })
}

/// Steps descending into darkness, edged in pale stone so the stairs read
/// clearly against the ordinary floor.
pub fn stairs_down() -> Image {
    const STEP: [f32; 3] = [0.55, 0.50, 0.44];
    Image::from_fn(SIZE, SIZE, |x, y| {
        // A pale border frames the stairwell.
        let inner = 2..SIZE - 2;
        if !inner.contains(&x) || !inner.contains(&y) {
            return shade(STEP, 1.15 * (0.9 + 0.2 * rand(x, y, 51)));
        }
        // Four steps; the further down, the darker.
        let depth = (y - 2) / 7; // 0 nearest the top edge .. 3
        let in_step = (y - 2) % 7;
        let base = [1.0, 0.62, 0.36, 0.16][depth.min(3) as usize];
        let edge = match in_step {
            0 => 1.35,
            6 => 0.35,
            _ => 1.0,
        };
        shade(STEP, base * edge * (0.9 + 0.2 * rand(x, y, 52)))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mean_luma(img: &Image) -> f32 {
        let sum: f32 = img
            .pixels
            .iter()
            .map(|p| 0.299 * f32::from(p[0]) + 0.587 * f32::from(p[1]) + 0.114 * f32::from(p[2]))
            .sum();
        sum / img.pixels.len() as f32
    }

    #[test]
    fn all_layers_same_size_and_in_layer_order() {
        let layers = all();
        assert_eq!(layers.len(), 5);
        assert!(layers.iter().all(|l| l.width == SIZE && l.height == SIZE));
        assert_eq!(layers[layer::WALL as usize], stone_wall());
        assert_eq!(layers[layer::STAIRS as usize], stairs_down());
    }

    #[test]
    fn deterministic() {
        assert_eq!(stone_wall(), stone_wall());
        assert_eq!(flagstone_floor(), flagstone_floor());
    }

    #[test]
    fn surfaces_are_distinguishable_by_brightness() {
        let wall = mean_luma(&stone_wall());
        let ceiling = mean_luma(&ceiling());
        assert!(ceiling < wall, "ceiling should be darker than walls");
        let floor = mean_luma(&flagstone_floor());
        let stairs = mean_luma(&stairs_down());
        assert!(
            (floor - stairs).abs() > 5.0,
            "stairs must not look like floor"
        );
    }
}
