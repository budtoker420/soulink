//! The grub's skin: one picture, cut into patches that the model lays over
//! its parts. As for the skeleton, each patch's rectangle is a constant
//! here, shared with the model.
//!
//! It has never been in the light: a sallow, half clear hide with what is
//! under it showing dark through it, scarred by the rock and stained by it,
//! under horn the colour of old teeth. The one strong colour on it is the
//! wet red-brown of its mouth, and that is seen when it opens.

use super::{
    brute::{At, Patch, band, blob, flesh, grit, patched},
    *,
};

// ---------------------------------------------------------------------------
// The patches.

/// One ring of its body, wrapped round: its back in the middle, its belly at
/// the edges, the groove before it along the top. Four of them.
pub const RINGS: [Rect; 4] = [
    Rect::new(0.0, 0.0, 84.0, 16.0),
    Rect::new(0.0, 18.0, 84.0, 34.0),
    Rect::new(0.0, 36.0, 84.0, 52.0),
    Rect::new(0.0, 54.0, 84.0, 70.0),
];
/// The collar behind its mouth, the same way, the lip along the top.
pub const COLLAR: Rect = Rect::new(0.0, 72.0, 84.0, 90.0);
/// A plate of its mouth from outside, laid along it from the hinge.
pub const PETAL: Rect = Rect::new(86.0, 0.0, 128.0, 22.0);
/// And from inside.
pub const PETAL_IN: Rect = Rect::new(86.0, 24.0, 128.0, 46.0);
/// The throat, wrapped round: the lip along the top.
pub const MAW: Rect = Rect::new(86.0, 48.0, 128.0, 66.0);
/// The horn on its back, seen from above, the way it points down the
/// picture. Three of them.
pub const SCUTES: [Rect; 3] = [
    Rect::new(0.0, 92.0, 26.0, 110.0),
    Rect::new(28.0, 92.0, 54.0, 110.0),
    Rect::new(56.0, 92.0, 82.0, 110.0),
];
/// An arm, wrapped round it, its shoulder at the top.
pub const LIMB: Rect = Rect::new(86.0, 68.0, 128.0, 90.0);
/// A claw or a hook of horn, laid along it from its root.
pub const CLAW: Rect = Rect::new(84.0, 92.0, 128.0, 100.0);
/// A tooth, the same way.
pub const TOOTH: Rect = Rect::new(84.0, 102.0, 128.0, 110.0);
/// A clod of soil.
pub const CLOD: Rect = Rect::new(0.0, 112.0, 26.0, 128.0);
/// A root, laid along it from where it hangs.
pub const ROOT: Rect = Rect::new(28.0, 112.0, 64.0, 128.0);
/// An elite's horn, laid along it from its root.
pub const HORN: Rect = Rect::new(66.0, 112.0, 106.0, 128.0);
/// Ore, broken.
pub const ORE: Rect = Rect::new(108.0, 112.0, 128.0, 128.0);

/// Every patch of its skin.
#[cfg(test)]
const PATCHES: [Rect; 17] = [
    RINGS[0], RINGS[1], RINGS[2], RINGS[3], COLLAR, PETAL, PETAL_IN, MAW, SCUTES[0], SCUTES[1],
    SCUTES[2], LIMB, CLAW, TOOTH, CLOD, ROOT, HORN,
];

/// The grub's skin.
pub fn grub_skin() -> Image {
    patched(&[
        Patch::new(RINGS[0], true, |a| ring(a, 1500)),
        Patch::new(RINGS[1], true, |a| ring(a, 1520)),
        Patch::new(RINGS[2], true, |a| ring(a, 1540)),
        Patch::new(RINGS[3], true, |a| ring(a, 1560)),
        Patch::new(COLLAR, true, collar),
        Patch::new(PETAL, false, petal),
        Patch::new(PETAL_IN, false, petal_in),
        Patch::new(MAW, true, maw),
        Patch::new(SCUTES[0], false, |a| scute(a, 1600)),
        Patch::new(SCUTES[1], false, |a| scute(a, 1610)),
        Patch::new(SCUTES[2], false, |a| scute(a, 1620)),
        Patch::new(LIMB, true, limb),
        Patch::new(CLAW, false, claw),
        Patch::new(TOOTH, false, tooth),
        Patch::new(CLOD, true, |a| earth(a, 1650)),
        Patch::new(ROOT, false, root),
        Patch::new(HORN, false, |a| {
            let col = horn(a, a.s(), 1660);
            // Split along the grain, and dug out of the rock with it on.
            let split = smoothstep(0.7, 0.78, noise2(a.nx, a.ny, 5, 44, 1661));
            mix(col, scale(SOOT, 1.3), 0.7 * split * (1.0 - 0.5 * a.s()))
        }),
        Patch::new(ORE, false, ore),
    ])
}

// ---------------------------------------------------------------------------
// Its stuffs.

/// Hide that has never seen light: sallow, more yellow than pink.
const HIDE: [f32; 3] = [0.5, 0.46, 0.355];
/// Where it is thinnest, over the gut, what is in it showing grey through.
const GUT: [f32; 3] = [0.25, 0.215, 0.21];
/// The bruised red it goes in its folds, and old scars paler than the rest.
const RAW: [f32; 3] = [0.42, 0.24, 0.17];
const SCAR: [f32; 3] = [0.62, 0.56, 0.44];
/// The rock's own stain, worn into it.
const STAIN: [f32; 3] = [0.29, 0.215, 0.135];
/// Horn, from its root to its point.
const HORN_ROOT: [f32; 3] = [0.21, 0.145, 0.09];
const HORN_TIP: [f32; 3] = [0.56, 0.46, 0.29];
/// The inside of its mouth.
const WET: [f32; 3] = [0.37, 0.105, 0.075];
const SOIL: [f32; 3] = [0.2, 0.145, 0.095];

/// Its hide at `a`: blotched, and clear enough that the gut and the veins
/// on it show.
fn sallow(a: &At, seed: u32) -> [f32; 3] {
    let col = flesh(a, HIDE, seed);
    let deep = smoothstep(0.42, 0.66, fbm(a.nx, a.ny, 7, 3, seed + 1));
    let col = mix(col, GUT, 0.62 * deep);
    let (vx, vy) = warp(a.nx, a.ny, 7.0, seed + 2);
    let vein = 1.0 - smoothstep(0.0, 0.045, (noise(vx, vy, 13, seed + 2) - 0.5).abs());
    mix(col, scale(GUT, 0.75), 0.55 * vein)
}

/// Horn, `s` of the way (0 to 1) from its root to its point: grown in
/// layers, dirty in the lines between them, worn pale at the end.
fn horn(a: &At, s: f32, seed: u32) -> [f32; 3] {
    let edge = s + 0.12 * (fbm(a.nx, a.ny, 12, 3, seed) - 0.5);
    let col = mix(HORN_ROOT, HORN_TIP, smoothstep(0.05, 0.95, edge));
    let layer = (edge * 9.0).rem_euclid(1.0);
    let line = 1.0 - smoothstep(0.0, 0.22, layer.min(1.0 - layer));
    let fibre = 0.82 + 0.36 * noise2(a.nx, a.ny, 9, 60, seed + 1);
    scale(
        col,
        fibre * (1.0 - 0.38 * line) * (0.9 + 0.2 * grit(a, seed + 2)),
    )
}

/// Damp earth, with grit in it.
fn earth(a: &At, seed: u32) -> [f32; 3] {
    let lump = fbm(a.nx, a.ny, 16, 4, seed);
    let stone = smoothstep(0.76, 0.8, noise(a.nx, a.ny, 34, seed + 1));
    let col = scale(SOIL, 0.55 + 0.95 * lump);
    mix(col, scale(ASH, 0.85), 0.7 * stone)
}

// ---------------------------------------------------------------------------
// The painters.

/// One ring: dark and raw in the groove, swelling out pale to the lip, dirt
/// ground into its back, creased across, the belly rubbed clean and wet.
fn ring(a: &At, seed: u32) -> [f32; 3] {
    let t = a.t();
    // 0 along its back and 1 along its belly.
    let under = (a.s() - 0.5).abs() * 2.0;
    let mut col = sallow(a, seed);
    // Wrinkles run round it, broken, thickest behind the groove.
    let bent = t + 0.34 * (fbm(a.nx, a.ny, 9, 2, seed + 3) - 0.5);
    let wrinkle = (0.5 + 0.5 * (bent * TAU * 4.0).cos()).powi(5);
    let deep = fbm(a.nx, a.ny, 12, 2, seed + 4);
    let mut k = 1.0 - 0.42 * wrinkle * smoothstep(0.4, 0.6, deep) * (1.0 - 0.6 * t);
    // Swelling out of the groove; its hind lip lit, and dark under that.
    k *= 0.42 + 0.68 * smoothstep(0.0, 0.32, t);
    k *= 1.0 - 0.68 * smoothstep(0.72, 1.0, t);
    // Wet: it shines in broken streaks along the swell of it.
    let wet = smoothstep(0.55, 0.7, noise2(a.nx, a.ny, 40, 18, seed + 7));
    k *= 1.0 + 0.45 * wet * band(t, 0.5, 0.04, 0.12) * band(under, 0.52, 0.12, 0.25);
    let fold = 1.0 - smoothstep(0.02, 0.24, t);
    col = mix(col, RAW, 0.6 * fold);
    // Dirt, over the back and down the flanks in runs.
    let runs = noise2(a.nx, a.ny, 30, 4, seed + 5);
    let dirt = smoothstep(0.75, 0.0, under + 0.75 * (runs - 0.5));
    let ground = smoothstep(0.3, 0.62, fbm(a.nx, a.ny, 13, 3, seed + 6));
    col = mix(col, STAIN, dirt * (0.5 + 0.45 * ground));
    k *= 1.0 - 0.3 * dirt;
    // A breathing hole on either flank, black, in a dark swollen ring.
    for (side, high) in [(0.27, 0.52), (0.73, 0.46)] {
        let d = ((a.s() - side) * a.w).hypot((t - high) * a.h * 1.3);
        col = mix(col, scale(RAW, 0.75), 0.6 * (1.0 - smoothstep(1.2, 2.6, d)));
        k *= 1.0 + 0.12 * band(d, 1.9, 0.2, 0.5);
        col = mix(col, scale(SOOT, 0.8), 1.0 - smoothstep(0.7, 1.15, d));
    }
    // Old gouges, dragged along it, healed paler with dark edges.
    for n in 0..3 {
        let r = |j: u32| hash(n * 5 + j, 77, seed) as f32 / u32::MAX as f32;
        let (cu, cv) = (a.w * (0.12 + 0.76 * r(0)), a.h * (0.25 + 0.5 * r(1)));
        let slant = 0.7 * (r(2) - 0.5);
        let (x, y) = (a.u - cu, a.v - cv);
        let (along, off) = (y + slant * x, x - slant * y);
        let wide = 0.36 * (1.0 - (along / (3.5 + 3.0 * r(3))).powi(2)).max(0.0);
        let d = off.abs();
        if wide > 0.0 {
            col = mix(col, STAIN, 0.45 * band(d, wide + 0.35, 0.1, 0.35));
            col = mix(col, SCAR, 0.25 * (1.0 - smoothstep(0.6 * wide, wide, d)));
        }
    }
    scale(col, k)
}

/// The collar: drawn tight in folds that run in to the mouth, raw and wet
/// at the lip.
fn collar(a: &At) -> [f32; 3] {
    let t = a.t();
    let col = sallow(a, 1580);
    let pucker = 0.5 + 0.5 * (a.s() * TAU * 17.0 + 3.0 * noise(a.nx, a.ny, 8, 1581)).cos();
    let near = 1.0 - smoothstep(0.1, 0.75, t);
    let mut k = 1.0 - 0.5 * near * (1.0 - pucker);
    k *= 1.0 - 0.45 * band(t, 0.62, 0.03, 0.1);
    k *= 1.0 - 0.5 * smoothstep(0.88, 1.0, t);
    let under = (a.s() - 0.5).abs() * 2.0;
    let dirt = smoothstep(0.7, 0.1, under) * smoothstep(0.35, 0.65, fbm(a.nx, a.ny, 14, 3, 1582));
    let col = mix(col, STAIN, 0.65 * dirt);
    let raw = 1.0 - smoothstep(0.03, 0.3, t + 0.16 * (noise(a.nx, a.ny, 20, 1583) - 0.5));
    let col = mix(col, scale(WET, 1.05), 0.85 * raw);
    scale(col, k)
}

/// A mouth plate from outside: horn, scored by rock down its length and
/// chipped pale along its end and edges.
fn petal(a: &At) -> [f32; 3] {
    let s = a.s();
    let mut col = horn(a, 0.15 + 0.7 * s, 1590);
    let score = smoothstep(0.62, 0.7, noise2(a.nx, a.ny, 7, 52, 1591));
    col = mix(col, scale(HORN_ROOT, 0.6), 0.6 * score);
    let edge = ((a.t() - 0.5).abs() * 2.0).max(s * 1.02);
    let chips = smoothstep(
        0.84,
        0.94,
        edge + 0.22 * (noise(a.nx, a.ny, 26, 1592) - 0.5),
    );
    col = mix(col, scale(SCAR, 0.9), 0.55 * chips);
    // Quick at its root, where it grows out of the lip.
    mix(
        col,
        scale(WET, 0.8),
        0.7 * (1.0 - smoothstep(0.02, 0.16, s)),
    )
}

/// Flesh of its mouth: dark in the ridges, wet along them.
fn gullet(a: &At, ridge: f32, seed: u32) -> [f32; 3] {
    let vein = noise2(a.nx, a.ny, 18, 9, seed);
    let col = scale(mix(scale(WET, 0.42), WET, ridge), 0.75 + 0.5 * vein);
    let wet = smoothstep(0.7, 0.78, noise(a.nx, a.ny, 40, seed + 1)) * ridge;
    mix(col, [0.6, 0.36, 0.28], 0.45 * wet)
}

/// The inside of one: wet, ribbed across.
fn petal_in(a: &At) -> [f32; 3] {
    let bow = 0.1 * ((a.t() - 0.5) * 2.0).powi(2);
    let ridge = 0.5 + 0.5 * ((a.s() + bow) * TAU * 6.0).cos();
    let col = gullet(a, ridge, 1595);
    // The horn's own edge round it.
    let rim = smoothstep(0.72, 0.92, ((a.t() - 0.5).abs() * 2.0).max(a.s()));
    mix(col, scale(HORN_TIP, 0.75), 0.85 * rim)
}

/// The throat: ringed, blacker the further in.
fn maw(a: &At) -> [f32; 3] {
    let ridge = 0.5 + 0.5 * (a.t() * TAU * 5.0).cos();
    let col = gullet(a, ridge, 1597);
    mix(col, scale(SOOT, 0.6), 0.92 * smoothstep(0.25, 0.85, a.t()))
}

/// The horn of its back: thick, ridged as it has grown, moss-dark at the
/// root and broken pale along its hind edge.
fn scute(a: &At, seed: u32) -> [f32; 3] {
    let t = a.t();
    let side = (a.s() - 0.5) * 2.0;
    // Grown out from the front in bows.
    let grown = t + 0.16 * side * side;
    let mut col = horn(a, 0.1 + 0.62 * grown, seed);
    let keel = 1.0 - smoothstep(0.0, 0.3, side.abs());
    col = scale(col, 0.38 + 0.3 * keel);
    let pale = smoothstep(0.8, 0.95, t + 0.2 * (noise(a.nx, a.ny, 24, seed + 5) - 0.5));
    col = mix(col, scale(SCAR, 0.85), 0.6 * pale);
    let caked = smoothstep(0.52, 0.66, fbm(a.nx, a.ny, 10, 3, seed + 6)) * (1.0 - 0.7 * pale);
    mix(col, earth(a, seed + 7), 0.75 * caked)
}

/// An arm: hide in deep creases across, hardening to horn at the end.
fn limb(a: &At) -> [f32; 3] {
    let col = sallow(a, 1630);
    let bent = a.t() + 0.05 * (noise(a.nx, a.ny, 10, 1631) - 0.5);
    let crease = (0.5 + 0.5 * (bent * TAU * 6.0).cos()).powi(2);
    let col = scale(col, 1.05 - 0.5 * crease);
    let col = mix(col, RAW, 0.3 * crease);
    let hard = smoothstep(
        0.6,
        0.95,
        a.t() + 0.3 * (fbm(a.nx, a.ny, 12, 3, 1632) - 0.5),
    );
    let col = mix(col, horn(a, 0.3, 1633), 0.85 * hard);
    let dirt = smoothstep(0.45, 0.7, fbm(a.nx, a.ny, 15, 3, 1634));
    mix(col, STAIN, 0.5 * dirt)
}

/// A claw: horn, clotted with earth at the root, ground pale and scratched
/// at the point.
fn claw(a: &At) -> [f32; 3] {
    let col = horn(a, a.s(), 1640);
    let scratch = smoothstep(0.66, 0.74, noise2(a.nx, a.ny, 60, 12, 1641)) * a.s();
    let col = mix(col, scale(HORN_ROOT, 0.7), 0.5 * scratch);
    let clot = 1.0 - smoothstep(0.1, 0.42, a.s() + 0.3 * (noise(a.nx, a.ny, 22, 1642) - 0.5));
    mix(col, earth(a, 1643), 0.7 * clot)
}

/// A tooth: brown at the gum, the yellow of a rat's to the point.
fn tooth(a: &At) -> [f32; 3] {
    let col = mix(
        scale(HORN_ROOT, 0.8),
        [0.66, 0.56, 0.38],
        smoothstep(0.08, 0.55, a.s()),
    );
    scale(col, 0.85 + 0.3 * grit(a, 1645))
}

/// A root: pale bark, dark where it is split, gone to threads at the end.
fn root(a: &At) -> [f32; 3] {
    let col = scale(
        [0.4, 0.31, 0.2],
        0.6 + 0.7 * noise2(a.nx, a.ny, 5, 40, 1655),
    );
    let thread = smoothstep(0.45, 0.6, noise2(a.nx, a.ny, 5, 80, 1656));
    mix(
        col,
        scale(SOOT, 1.4),
        0.7 * thread * smoothstep(0.4, 1.0, a.s()),
    )
}

/// Ore: dark rock with dull copper in its breaks.
fn ore(a: &At) -> [f32; 3] {
    let col = scale(ASH, 0.45 + 0.4 * fbm(a.nx, a.ny, 14, 3, 1670));
    let facet = noise(a.nx, a.ny, 10, 1671);
    let seam = 1.0 - smoothstep(0.0, 0.09, (facet - 0.5).abs());
    let glint = smoothstep(0.72, 0.8, noise(a.nx, a.ny, 26, 1672));
    let col = mix(col, [0.62, 0.36, 0.15], 0.85 * seam);
    mix(
        col,
        [0.36, 0.5, 0.37],
        0.5 * blob(a.u - 6.0, a.v - 10.0, 5.0, 4.0) + 0.3 * glint,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_patches_lie_apart_inside_the_picture() {
        let all: Vec<Rect> = PATCHES.iter().copied().chain([ORE]).collect();
        for (i, a) in all.iter().enumerate() {
            assert!(a.x0 >= 0.0 && a.y0 >= 0.0 && a.x1 <= 128.0 && a.y1 <= 128.0);
            for b in &all[i + 1..] {
                let apart = a.x1 < b.x0 || b.x1 < a.x0 || a.y1 < b.y0 || b.y1 < a.y0;
                assert!(apart, "{a:?} {b:?}");
            }
        }
    }

    /// The mean colour of the part of patch `r` between these shares of it
    /// across and down.
    fn mean(img: &Image, r: Rect, [s0, s1]: [f32; 2], [t0, t1]: [f32; 2]) -> [f32; 3] {
        let mut sum = [0.0; 3];
        for i in 0..400 {
            let s = s0 + (s1 - s0) * ((i % 20) as f32 + 0.5) / 20.0;
            let t = t0 + (t1 - t0) * ((i / 20) as f32 + 0.5) / 20.0;
            let [u, v] = r.uv(s, t);
            let size = img.width as f32;
            let at = (v * size) as u32 * img.width + (u * size) as u32;
            for (sum, c) in sum.iter_mut().zip(img.pixels[at as usize]) {
                *sum += f32::from(c) / 400.0;
            }
        }
        sum
    }

    #[test]
    fn its_rings_are_dark_in_their_grooves_and_dirty_along_its_back() {
        let img = grub_skin();
        let luma = |c: [f32; 3]| (c[0] + c[1] + c[2]) / 3.0;
        for r in RINGS {
            let groove = luma(mean(&img, r, [0.1, 0.9], [0.0, 0.1]));
            let swell = luma(mean(&img, r, [0.1, 0.9], [0.4, 0.8]));
            assert!(swell > 1.5 * groove, "{groove} {swell}");
            let back = luma(mean(&img, r, [0.42, 0.58], [0.3, 0.8]));
            let flank = luma(mean(&img, r, [0.08, 0.22], [0.3, 0.8]));
            assert!(flank > 1.15 * back, "{flank} {back}");
        }
        // Nothing else on it is as red as its mouth.
        let redness = |r: Rect| {
            let [red, green, _] = mean(&img, r, [0.3, 0.7], [0.05, 0.6]);
            red / green
        };
        assert!(redness(PETAL_IN) > 1.6 && redness(MAW) > 1.5);
        assert!(redness(RINGS[0]) < 1.5 && redness(SCUTES[0]) < 1.6);
    }
}
