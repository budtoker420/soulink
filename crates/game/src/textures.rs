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
    /// Old bone, ivory with stains: skeletons, skulls, teeth.
    pub const BONE: u32 = 5;
    /// Pale mottled skin with veins, near grey so a tint sets the colour.
    pub const FLESH: u32 = 6;
    /// Dark hammered iron with rust: armour, bands, spikes.
    pub const IRON: u32 = 7;
    /// Coarse woven cloth with folds and wear, near grey for tinting.
    pub const CLOTH: u32 = 8;
    /// Horizontal oak planks: chests, clubs, hafts.
    pub const WOOD: u32 = 9;
    /// Brushed bright steel: blades, crowns (tinted gold), locks.
    pub const STEEL: u32 = 10;
    /// Dark scuffed leather: grips, straps, boots.
    pub const LEATHER: u32 = 11;
    /// Near-white and almost flat: eyes, mouths, anything that is all tint.
    pub const PLAIN: u32 = 12;
    /// How many layers there are.
    pub const COUNT: u32 = 13;
}

/// Every texture layer, indexed by the constants in [`layer`].
pub fn all() -> Vec<Image> {
    let layers = vec![
        stone_wall(),
        flagstone_floor(),
        ceiling(),
        wooden_door(),
        stairs_down(),
        bone(),
        flesh(),
        iron(),
        cloth(),
        wood(),
        steel(),
        leather(),
        plain(),
    ];
    debug_assert_eq!(layers.len(), layer::COUNT as usize);
    layers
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

/// Linear blend of two colours.
fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// Old bone: ivory with yellowed stains, pores and the odd hairline crack.
pub fn bone() -> Image {
    const IVORY: [f32; 3] = [0.9, 0.88, 0.8];
    const STAIN: [f32; 3] = [0.66, 0.56, 0.40];
    Image::from_fn(SIZE, SIZE, |x, y| {
        let stain = value_noise(x, y, 16, 61) * 0.7 + value_noise(x, y, 4, 62) * 0.3;
        let c = mix(IVORY, STAIN, (stain - 0.5) * 1.5);
        let mut k = 0.92 + 0.12 * value_noise(x, y, 2, 63) + 0.06 * rand(x, y, 64);
        // Pores.
        if rand(x, y, 65) > 0.975 {
            k *= 0.78;
        }
        // Hairline cracks: thin wandering contour lines of a coarse noise.
        if (value_noise(x, y, 8, 66) - 0.5).abs() < 0.018 {
            k *= 0.62;
        }
        shade(c, k)
    })
}

/// Pale grey skin, finely mottled, with veins and sores. Near neutral so
/// each creature's tint decides its colour. The mottling is fine-grained so
/// thin limbs come out speckled rather than banded.
pub fn flesh() -> Image {
    const SKIN: [f32; 3] = [0.66, 0.66, 0.62];
    const BRUISE: [f32; 3] = [0.46, 0.42, 0.44];
    Image::from_fn(SIZE, SIZE, |x, y| {
        let blotch = value_noise(x, y, 4, 71) * 0.6 + value_noise(x, y, 16, 76) * 0.4;
        let c = mix(SKIN, BRUISE, (blotch - 0.55) * 1.6);
        let mut k = 0.88 + 0.14 * value_noise(x, y, 2, 72) + 0.08 * rand(x, y, 73);
        // Veins: thin contour lines of a second noise.
        if (value_noise(x, y, 8, 74) - 0.5).abs() < 0.02 {
            k *= 0.74;
        }
        // Sores.
        if rand(x, y, 75) > 0.98 {
            k *= 0.6;
        }
        shade(c, k)
    })
}

/// Dark hammered iron, pitted, with patches of rust and bright scratches.
pub fn iron() -> Image {
    const METAL: [f32; 3] = [0.38, 0.37, 0.38];
    const RUST: [f32; 3] = [0.46, 0.24, 0.11];
    Image::from_fn(SIZE, SIZE, |x, y| {
        let rust = value_noise(x, y, 8, 81) * 0.75 + value_noise(x, y, 2, 82) * 0.25;
        let c = mix(METAL, RUST, (rust - 0.52) * 3.5);
        // Hammer dents: soft light and dark patches.
        let mut k = 0.78 + 0.34 * value_noise(x, y, 4, 83) + 0.08 * rand(x, y, 84);
        if rand(x, y, 85) > 0.96 {
            k *= 0.6;
        }
        // Short bright scratches running along the plate.
        if rand(x / 4, y, 86) > 0.95 && rand(x, y, 87) > 0.3 {
            k *= 1.25;
        }
        shade(c, k)
    })
}

/// Coarse woven cloth with soft vertical folds, wear and moth holes. Near
/// grey so a tint sets its colour.
pub fn cloth() -> Image {
    const WEAVE: [f32; 3] = [0.62, 0.60, 0.58];
    Image::from_fn(SIZE, SIZE, |x, y| {
        // Folds hang down: noise that changes slowly along y.
        let fold = value_noise(x, y / 8, 8, 91);
        let mut k = 0.6 + 0.55 * fold;
        // Weave.
        k *= if (x + y) % 2 == 0 { 1.06 } else { 0.94 };
        k *= 0.92 + 0.16 * rand(x, y, 92);
        // Worn patches and holes.
        if value_noise(x, y, 4, 93) > 0.78 {
            k *= 0.75;
        }
        if rand(x, y, 94) > 0.985 {
            k *= 0.25;
        }
        shade(WEAVE, k)
    })
}

/// Horizontal oak planks, 8 px wide, with grain, dark seams and knots.
pub fn wood() -> Image {
    const OAK: [f32; 3] = [0.50, 0.32, 0.17];
    Image::from_fn(SIZE, SIZE, |x, y| {
        let plank = y / 8;
        if y % 8 == 7 {
            return shade(OAK, 0.3 + 0.1 * rand(x, y, 101));
        }
        // Grain runs along the plank: stretched noise.
        let grain = rand(plank * 7 + x / 6, y, 102);
        let mut k = (0.72 + 0.3 * rand(plank, 0, 103))
            * (0.8 + 0.3 * grain)
            * (0.94 + 0.1 * rand(x, y, 104));
        if y % 8 == 0 {
            k *= 1.12;
        } else if y % 8 == 6 {
            k *= 0.82;
        }
        // One knot per plank.
        let kx = (hash(plank, 1, 105) % SIZE) as i32;
        let ky = (plank * 8 + 3) as i32;
        let (dx, dy) = (
            (x as i32 - kx)
                .abs()
                .min(SIZE as i32 - (x as i32 - kx).abs()),
            y as i32 - ky,
        );
        if dx * dx + 2 * dy * dy <= 3 {
            k *= if dx == 0 && dy == 0 { 0.45 } else { 0.7 };
        }
        shade(OAK, k)
    })
}

/// Brushed steel: light, cool grey with long streaks along the U direction.
pub fn steel() -> Image {
    const STEEL: [f32; 3] = [0.74, 0.76, 0.80];
    Image::from_fn(SIZE, SIZE, |x, y| {
        let streak = rand(x / 8, y, 111);
        let mut k = 0.82 + 0.14 * streak + 0.05 * rand(x, y, 112);
        // A gentle sheen across the face.
        k *= 0.92 + 0.16 * value_noise(x, y, 16, 113);
        if rand(x, y, 114) > 0.98 {
            k *= 0.65;
        }
        shade(STEEL, k)
    })
}

/// Dark, scuffed leather with a faint diagonal wrap: reads as binding on a
/// grip and as worn hide on anything bigger.
pub fn leather() -> Image {
    const HIDE: [f32; 3] = [0.36, 0.24, 0.15];
    Image::from_fn(SIZE, SIZE, |x, y| {
        let mut k = 0.78 + 0.3 * value_noise(x, y, 8, 121) + 0.08 * rand(x, y, 122);
        match (x + y) % 8 {
            0 => k *= 0.72,
            1 => k *= 1.08,
            _ => {}
        }
        // Scuffs.
        if value_noise(x, y, 4, 123) > 0.8 {
            k *= 1.15;
        }
        shade(HIDE, k)
    })
}

/// Near-white with the faintest grain: for parts that are all tint.
pub fn plain() -> Image {
    Image::from_fn(SIZE, SIZE, |x, y| {
        shade([1.0, 1.0, 1.0], 0.94 + 0.06 * rand(x, y, 131))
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

    /// Every layer constant with the generator that must sit at its index.
    fn generators() -> Vec<(u32, fn() -> Image)> {
        vec![
            (layer::WALL, stone_wall),
            (layer::FLOOR, flagstone_floor),
            (layer::CEILING, ceiling),
            (layer::DOOR, wooden_door),
            (layer::STAIRS, stairs_down),
            (layer::BONE, bone),
            (layer::FLESH, flesh),
            (layer::IRON, iron),
            (layer::CLOTH, cloth),
            (layer::WOOD, wood),
            (layer::STEEL, steel),
            (layer::LEATHER, leather),
            (layer::PLAIN, plain),
        ]
    }

    #[test]
    fn all_layers_same_size_and_in_layer_order() {
        let layers = all();
        let gens = generators();
        assert_eq!(layers.len(), layer::COUNT as usize);
        assert_eq!(gens.len(), layer::COUNT as usize);
        assert!(layers.iter().all(|l| l.width == SIZE && l.height == SIZE));
        assert!(
            layers
                .iter()
                .all(|l| l.pixels.len() == (SIZE * SIZE) as usize)
        );
        for (i, (index, generate)) in gens.into_iter().enumerate() {
            // The constants count up from 0 with no gaps, and each layer is
            // the image its constant names.
            assert_eq!(index, i as u32);
            assert_eq!(layers[index as usize], generate());
        }
        // The original five layers never move.
        assert_eq!(
            [
                layer::WALL,
                layer::FLOOR,
                layer::CEILING,
                layer::DOOR,
                layer::STAIRS
            ],
            [0, 1, 2, 3, 4]
        );
    }

    #[test]
    fn deterministic() {
        assert_eq!(all(), all());
    }

    #[test]
    fn model_materials_are_distinguishable() {
        // Bone is the brightest material, steel is bright, iron is dark.
        let bone = mean_luma(&bone());
        let iron = mean_luma(&iron());
        let steel = mean_luma(&steel());
        assert!(bone > iron + 40.0, "bone {bone} vs iron {iron}");
        assert!(steel > iron + 30.0, "steel {steel} vs iron {iron}");
        // Every layer has some texture to it: not one flat colour.
        for img in all() {
            let first = img.pixels[0];
            assert!(img.pixels.iter().any(|p| *p != first));
        }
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
