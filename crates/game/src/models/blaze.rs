//! The cards fire is drawn with: each a flat square of two triangles
//! wearing one of the pictures of [`crate::textures::fire`], standing in the
//! plane z = 0 and facing -Z. [`crate::fire`] turns them to the eye and puts
//! a flame together out of them.

use super::*;
use crate::textures::fire::{FRAMES, LICKS, SMOKE, SPARK, TONGUES};

/// One of the pictures a flame is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Blaze {
    /// A tongue of flame, one frame of it, its foot on the origin.
    Tongue(u8),
    /// A torn scrap come away from a flame, about the origin.
    Lick(u8),
    /// A puff of smoke, about the origin.
    Smoke,
    /// A spark, about the origin.
    Spark,
}

/// A tongue's card as built: how tall it is, and how far below the origin
/// its foot hangs, where the picture is still black.
pub const TONGUE_HEIGHT: f32 = 0.3;
const TONGUE_FOOT: f32 = 0.018;

impl Blaze {
    pub const ALL: [Blaze; FRAMES + 4] = {
        let mut all = [Blaze::Smoke; FRAMES + 4];
        let mut i = 0;
        while i < FRAMES {
            all[i] = Blaze::Tongue(i as u8);
            i += 1;
        }
        all[FRAMES] = Blaze::Lick(0);
        all[FRAMES + 1] = Blaze::Lick(1);
        all[FRAMES + 2] = Blaze::Spark;
        all
    };

    /// What `--model` calls it.
    pub(super) fn name(self) -> &'static str {
        match self {
            Blaze::Tongue(0) => "flame",
            Blaze::Tongue(1) => "flame-1",
            Blaze::Tongue(2) => "flame-2",
            Blaze::Tongue(3) => "flame-3",
            Blaze::Tongue(4) => "flame-4",
            Blaze::Tongue(5) => "flame-5",
            Blaze::Tongue(6) => "flame-6",
            Blaze::Tongue(_) => "flame-7",
            Blaze::Lick(0) => "lick",
            Blaze::Lick(_) => "lick-1",
            Blaze::Smoke => "smoke",
            Blaze::Spark => "spark",
        }
    }
}

/// Builds one card.
pub(super) fn blaze(art: &mut Art, which: Blaze) {
    let (patch, half, low, high) = match which {
        Blaze::Tongue(i) => {
            let half = TONGUE_HEIGHT * TONGUES[0].width() / TONGUES[0].height() / 2.0;
            let patch = TONGUES[usize::from(i) % FRAMES];
            (patch, half, -TONGUE_FOOT, TONGUE_HEIGHT - TONGUE_FOOT)
        }
        Blaze::Lick(i) => (LICKS[usize::from(i) % LICKS.len()], 0.05, -0.05, 0.05),
        Blaze::Smoke => (SMOKE, 0.05, -0.05, 0.05),
        Blaze::Spark => (SPARK, 0.01, -0.01, 0.01),
    };
    let first = art.mesh.vertices.len();
    // Seen from the front its left is at +X.
    art.quad(
        [
            Vec3::new(half, low, 0.0),
            Vec3::new(-half, low, 0.0),
            Vec3::new(-half, high, 0.0),
            Vec3::new(half, high, 0.0),
        ],
        Mat::new(layer::FIRE, 1.0, 1.0, 1.0),
    );
    for v in &mut art.mesh.vertices[first..] {
        let [x, y, _] = v.position;
        v.uv = patch.uv((half - x) / (2.0 * half), (high - y) / (high - low));
    }
}
