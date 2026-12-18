//! CPU-side RGBA8 images: procedural texture output and screenshot input.

use std::{fs::File, io::BufWriter, path::Path};

use anyhow::{Context, Result, ensure};

/// An 8-bit sRGB RGBA image, rows top to bottom.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<[u8; 4]>,
}

impl Image {
    /// A `width` x `height` image filled with `fill`.
    pub fn new(width: u32, height: u32, fill: [u8; 4]) -> Self {
        Self {
            width,
            height,
            pixels: vec![fill; (width * height) as usize],
        }
    }

    /// Builds an image by calling `f(x, y)` for every pixel.
    pub fn from_fn(width: u32, height: u32, mut f: impl FnMut(u32, u32) -> [u8; 4]) -> Self {
        let mut pixels = Vec::with_capacity((width * height) as usize);
        for y in 0..height {
            for x in 0..width {
                pixels.push(f(x, y));
            }
        }
        Self {
            width,
            height,
            pixels,
        }
    }

    pub fn get(&self, x: u32, y: u32) -> [u8; 4] {
        self.pixels[(y * self.width + x) as usize]
    }

    pub fn as_bytes(&self) -> &[u8] {
        self.pixels.as_flattened()
    }

    /// The next smaller mip level: a 2x2 box filter, averaging colour in
    /// linear light (the pixels are sRGB) so a level is as bright overall as
    /// the one above it, and alpha as it is. Odd sizes round down, minimum
    /// 1; a side that is already 1 is not halved, so a 4x1 image gives 2x1.
    pub fn half(&self) -> Image {
        let w = (self.width / 2).max(1);
        let h = (self.height / 2).max(1);
        // Source offsets along each axis: two texels, or one where that side
        // is already a single texel (so it is not counted twice).
        let xs: &[u32] = if self.width > 1 { &[0, 1] } else { &[0] };
        let ys: &[u32] = if self.height > 1 { &[0, 1] } else { &[0] };
        let to_linear = srgb_to_linear_table();
        Image::from_fn(w, h, |x, y| {
            let mut sum = [0f32; 4];
            let mut n = 0.0;
            for &dy in ys {
                for &dx in xs {
                    let sx = (x * 2 + dx).min(self.width - 1);
                    let sy = (y * 2 + dy).min(self.height - 1);
                    let p = self.get(sx, sy);
                    for c in 0..3 {
                        sum[c] += to_linear[usize::from(p[c])];
                    }
                    sum[3] += f32::from(p[3]) / 255.0;
                    n += 1.0;
                }
            }
            let rgb = |c: usize| linear_to_srgb8(sum[c] / n);
            [rgb(0), rgb(1), rgb(2), unit_to_u8(sum[3] / n)]
        })
    }

    /// This image followed by each smaller mip level down to 1x1.
    pub fn mip_chain(&self) -> Vec<Image> {
        let mut chain = vec![self.clone()];
        while let Some(last) = chain.last() {
            if last.width == 1 && last.height == 1 {
                break;
            }
            chain.push(last.half());
        }
        chain
    }

    /// Writes the image as an RGBA PNG.
    pub fn save_png(&self, path: &Path) -> Result<()> {
        ensure!(
            self.width > 0 && self.height > 0,
            "cannot save an empty image"
        );
        let file = File::create(path).with_context(|| format!("creating {}", path.display()))?;
        let mut encoder = png::Encoder::new(BufWriter::new(file), self.width, self.height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().context("writing PNG header")?;
        writer
            .write_image_data(self.as_bytes())
            .context("writing PNG data")?;
        writer.finish().context("finishing PNG")?;
        Ok(())
    }
}

/// Linear light, 0 to 1, of every 8-bit sRGB value.
fn srgb_to_linear_table() -> [f32; 256] {
    std::array::from_fn(|i| {
        let c = i as f32 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    })
}

/// The nearest 8-bit sRGB value to linear light `l` (0 to 1).
fn linear_to_srgb8(l: f32) -> u8 {
    let l = l.clamp(0.0, 1.0);
    let c = if l <= 0.003_130_8 {
        l * 12.92
    } else {
        1.055 * l.powf(1.0 / 2.4) - 0.055
    };
    unit_to_u8(c)
}

fn unit_to_u8(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn srgb_round_trips() {
        let table = srgb_to_linear_table();
        for v in 0..=255u8 {
            assert_eq!(linear_to_srgb8(table[usize::from(v)]), v);
        }
    }

    #[test]
    fn mip_chain_of_any_power_of_two() {
        for size in [1u32, 2, 32, 64, 128, 256] {
            let img = Image::from_fn(size, size, |x, y| [(x * 7) as u8, (y * 3) as u8, 90, 255]);
            let chain = img.mip_chain();
            assert_eq!(chain.len() as u32, size.ilog2() + 1, "{size}");
            for (i, level) in chain.iter().enumerate() {
                assert_eq!((level.width, level.height), (size >> i, size >> i));
                assert_eq!(level.pixels.len() as u32, level.width * level.height);
            }
        }
        // Not square: the short side stops at 1 while the long side halves.
        let wide = Image::new(8, 2, [50, 60, 70, 255]).mip_chain();
        let sizes: Vec<_> = wide.iter().map(|i| (i.width, i.height)).collect();
        assert_eq!(sizes, vec![(8, 2), (4, 1), (2, 1), (1, 1)]);
        assert!(wide.iter().all(|i| i.get(0, 0) == [50, 60, 70, 255]));
    }

    #[test]
    fn mips_keep_their_brightness() {
        // A fine black and white check averages to mid grey in linear
        // light, which is about 188 in sRGB, not the 128 a naive average
        // gives (that would darken every distant surface).
        let check = Image::from_fn(128, 128, |x, y| {
            if (x + y) % 2 == 0 {
                [0, 0, 0, 255]
            } else {
                [255, 255, 255, 255]
            }
        });
        let chain = check.mip_chain();
        for level in &chain[1..] {
            for p in &level.pixels {
                assert!((187..=189).contains(&p[0]), "{p:?}");
                assert_eq!(p[3], 255);
            }
        }
    }

    #[test]
    fn mip_chain_reaches_one_pixel() {
        let img = Image::new(32, 32, [10, 20, 30, 255]);
        let chain = img.mip_chain();
        assert_eq!(chain.len(), 6);
        assert_eq!((chain[5].width, chain[5].height), (1, 1));
        assert_eq!(chain[5].get(0, 0), [10, 20, 30, 255]);
    }

    #[test]
    fn half_averages() {
        // Colour averages in linear light; alpha averages as it is.
        let img = Image::from_fn(2, 2, |x, _| if x == 0 { [0; 4] } else { [200; 4] });
        let table = srgb_to_linear_table();
        let grey = linear_to_srgb8(table[200] / 2.0);
        assert_eq!(img.half().get(0, 0), [grey, grey, grey, 100]);
        assert!((145..=147).contains(&grey), "{grey}");
    }
}
