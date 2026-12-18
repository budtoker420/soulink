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

    /// The next smaller mip level (2x2 box filter). Odd sizes round down, minimum 1.
    pub fn half(&self) -> Image {
        let w = (self.width / 2).max(1);
        let h = (self.height / 2).max(1);
        Image::from_fn(w, h, |x, y| {
            let mut sum = [0u32; 4];
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let sx = (x * 2 + dx).min(self.width - 1);
                let sy = (y * 2 + dy).min(self.height - 1);
                let p = self.get(sx, sy);
                for c in 0..4 {
                    sum[c] += u32::from(p[c]);
                }
            }
            sum.map(|s| ((s + 2) / 4) as u8)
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

#[cfg(test)]
mod tests {
    use super::*;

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
        let img = Image::from_fn(2, 2, |x, _| if x == 0 { [0; 4] } else { [200; 4] });
        assert_eq!(img.half().get(0, 0), [100; 4]);
    }
}
