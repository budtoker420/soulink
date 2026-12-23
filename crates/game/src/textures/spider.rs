//! The spider's skin: one picture, cut into patches that the model lays
//! over its parts. As for the other creatures, each patch's rectangle is a
//! constant here, shared with the model.
//!
//! Dull brown-black chitin under a nap of short bristles, never shining;
//! pale bone-coloured bars down the back of the abdomen and rings at the
//! joints of the legs; and one accent, the dried red of its jaws, which is
//! also under its thighs, where it only shows when it rears.

use super::{
    skeleton::{HOLLOW, Vec2f, bump, patchwork, pores},
    *,
};

/// The abdomen, wrapped all the way round it, the back down the middle and
/// the seam along the belly: the waist at the top, the tip at the foot.
pub const ABDOMEN: Rect = Rect::new(2.0, 2.0, 74.0, 70.0);
/// The trunk ahead of the waist, wrapped round it the same way: the nape
/// at the top, the waist at the foot.
pub const CARAPACE: Rect = Rect::new(78.0, 2.0, 126.0, 46.0);
/// The head, wrapped round it the same way: the face at the top.
pub const HEAD: Rect = Rect::new(78.0, 50.0, 126.0, 82.0);
/// A thigh, wrapped round it, its upper side in the middle: the hip at the
/// top, the knee at the foot.
pub const THIGH: Rect = Rect::new(2.0, 74.0, 26.0, 126.0);
/// A shin, wrapped round it, its outside in the middle: the knee at the
/// top, the point it stands on at the foot.
pub const SHIN: Rect = Rect::new(30.0, 74.0, 54.0, 126.0);
/// A jaw, wrapped round it, its front in the middle, its root at the top.
pub const JAW: Rect = Rect::new(58.0, 74.0, 74.0, 98.0);
/// A fang or a bristle, laid along it from its root.
pub const FANG: Rect = Rect::new(58.0, 102.0, 74.0, 110.0);
/// An eye, laid along it from its foot to its top.
pub const EYE: Rect = Rect::new(58.0, 114.0, 70.0, 126.0);
/// One of the elite's spines or horns, laid along it from its root.
pub const SPINE: Rect = Rect::new(78.0, 86.0, 126.0, 98.0);
/// A feeler, laid along it from its root, its upper side above.
pub const FEELER: Rect = Rect::new(78.0, 102.0, 126.0, 114.0);

/// Chitin in its creases, over most of it, and where it is worn.
const DARK: [f32; 3] = [0.125, 0.1, 0.082];
const SHELL: [f32; 3] = [0.265, 0.212, 0.162];
const WORN: [f32; 3] = [0.375, 0.315, 0.24];
/// Its markings.
const PALE: [f32; 3] = [0.53, 0.46, 0.34];
/// Its accent: old, dried red.
const RED: [f32; 3] = [0.31, 0.125, 0.08];

/// Bristled chitin at (`x`, `y`), the bristles lying down the picture:
/// `worn` runs from its darkest (0) to where it is rubbed pale (1).
fn chitin(x: f32, y: f32, worn: f32, seed: u32) -> [f32; 3] {
    let (wx, wy) = warp(x, y, 8.0, seed);
    let drift = worn + 0.5 * (fbm(wx, wy, 7, 3, seed + 1) - 0.5);
    let mut col = mix(DARK, SHELL, smoothstep(0.0, 0.5, drift));
    col = mix(col, WORN, smoothstep(0.55, 1.05, drift));
    // Cave dirt dried on it.
    let dirt = smoothstep(0.55, 0.8, fbm(wx, wy, 9, 3, seed + 2));
    col = mix(col, BARK, 0.45 * dirt);
    let nap = 0.55 * fbm2(wx, y, 56, 14, 2, seed + 3) + 0.45 * noise2(x, y, 128, 24, seed + 4);
    let k = (0.62 + 0.8 * nap) * pores(x, y, seed + 5, 0.3);
    scale(col, k)
}

/// The abdomen, round it (s, the back in the middle) from the waist
/// (t = 0) to its tip: a dark leaf down the back crossed by pale bars bent
/// back like chevrons, each broken and smaller than the last, pale spots
/// strewn down the flanks, creases where it would swell, the belly dull.
fn abdomen(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let round = (2.0 * (s - 0.5)).abs();
    let leaf = 1.0 - smoothstep(0.24, 0.36, round + 0.05 * (t * 30.0).sin());
    let mut col = chitin(x, y, 0.62 - 0.45 * leaf, 2000);
    let ragged = 0.12 * (fbm(x, y, 18, 3, 2010) - 0.5);
    // The bars: thick in the middle of each arm, gone at the spine.
    let along = (t - 0.14) * 6.0 - 1.9 * round + 6.0 * ragged;
    let reach = 0.44 - 0.3 * t;
    let bar = bump(along.fract(), 0.5, 0.3)
        * smoothstep(0.02, 0.07, round)
        * (1.0 - smoothstep(reach - 0.08, reach, round + ragged))
        * smoothstep(-0.05, 0.1, along)
        * (1.0 - smoothstep(0.8, 0.92, t));
    let broken = smoothstep(0.3, 0.5, fbm(x, y, 22, 3, 2020));
    col = mix(col, PALE, 0.95 * bar * broken);
    // Spots down the flanks.
    let spots = smoothstep(0.66, 0.74, fbm(x, y, 15, 2, 2030)) * bump(round, 0.55, 0.22);
    col = mix(col, PALE, 0.6 * spots);
    // A pale edge to the leaf's front, over the waist.
    let brow = bump(t, 0.1 + 0.25 * round * round, 0.05) * (1.0 - smoothstep(0.4, 0.55, round));
    col = mix(col, PALE, 0.6 * brow * broken);
    // Lit along the top, dark underneath and at the waist.
    let mut k = 1.18 - 0.55 * smoothstep(0.4, 1.0, round);
    k *= 1.0 - 0.45 * (1.0 - smoothstep(0.0, 0.12, t));
    k *=
        1.0 - 0.14 * bump((t * 9.0 + 0.4 * round).fract(), 0.5, 0.16) * smoothstep(0.3, 0.6, round);
    scale(col, k)
}

/// The trunk ahead of the waist, round it (s, the back in the middle) from
/// the nape (t = 0): grooves running out from a pit in its middle to
/// between the legs, a pale band down the back and pale rims.
fn carapace(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let round = (2.0 * (s - 0.5)).abs();
    let mut col = chitin(x, y, 0.5, 2100);
    let off = Vec2f::new(1.3 * (s - 0.5), t - 0.62);
    let far = off.length();
    let turn = off.x.abs().atan2(off.y);
    let groove = bump((turn * 5.0 / std::f32::consts::PI).fract(), 0.5, 0.17)
        * smoothstep(0.05, 0.14, far)
        * (1.0 - smoothstep(0.3, 0.42, far));
    let band = bump(round, 0.0, 0.09 + 0.06 * (1.0 - t)) * (1.0 - smoothstep(0.5, 0.6, t));
    let rim = bump(round, 0.56, 0.08);
    let broken = smoothstep(0.32, 0.5, fbm(x, y, 20, 3, 2110));
    col = mix(col, PALE, broken * (0.55 * band).max(0.75 * rim));
    let mut k = 1.12 - 0.6 * smoothstep(0.55, 0.85, round);
    k *= 1.0 - 0.55 * groove;
    k *= 1.0 - 0.6 * (1.0 - smoothstep(0.02, 0.07, far));
    scale(col, k)
}

/// The head, round it (s, its top in the middle) from the face (t = 0) to
/// the nape: a pale nap over the brow and between the eyes, dark round
/// each eye and black under the lip.
fn head(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let round = (2.0 * (s - 0.5)).abs();
    let mut col = chitin(x, y, 0.55, 2200);
    let broken = smoothstep(0.3, 0.5, fbm(x, y, 24, 3, 2210));
    let brow = bump(round, 0.0, 0.16) * smoothstep(0.25, 0.4, t);
    let cheek = bump(round, 0.62, 0.12) * smoothstep(0.1, 0.25, t);
    col = mix(col, PALE, 0.7 * broken * brow.max(cheek));
    let sockets = bump(round, 0.28, 0.25) * (1.0 - smoothstep(0.35, 0.55, t));
    let mut k = 1.1 - 0.65 * sockets;
    k *= 1.0 - 0.6 * smoothstep(0.72, 0.95, round);
    scale(col, k)
}

/// Pale rings round a leg at the places `at` along it, each `wide`.
fn ringed(col: [f32; 3], t: f32, x: f32, y: f32, at: &[(f32, f32)], seed: u32) -> [f32; 3] {
    let edge = 0.06 * (noise(x, y, 28, seed) - 0.5);
    let ring = at
        .iter()
        .map(|&(c, w)| bump(t + edge, c, w))
        .fold(0.0, f32::max);
    let worn = 0.55 + 0.35 * noise(x, y, 20, seed + 1);
    mix(col, PALE, worn * smoothstep(0.2, 0.6, ring))
}

/// A thigh, round it (s, its upper side in the middle) from the hip
/// (t = 0) to the knee: ringed before the knee, and red underneath.
fn thigh(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let under = (2.0 * (s - 0.5)).abs();
    let mut col = chitin(x, y, 0.5 + 0.15 * t, 2300);
    col = ringed(col, t, x, y, &[(0.76, 0.09)], 2310);
    let nap = 0.7 + 0.6 * fbm2(x, y, 48, 12, 2, 2320);
    let red = smoothstep(0.55, 0.75, under + 0.2 * (fbm(x, y, 14, 2, 2330) - 0.5));
    col = mix(
        col,
        scale(RED, nap),
        0.9 * red * (1.0 - smoothstep(0.8, 0.95, t)),
    );
    let k = 1.14 - 0.3 * smoothstep(0.3, 0.7, under) - 0.35 * bump(t, 0.97, 0.06);
    scale(col, k)
}

/// A shin, round it (s, its outside in the middle) from the knee (t = 0)
/// to its point: two rings, then thinner and darker to a black claw.
fn shin(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let inside = (2.0 * (s - 0.5)).abs();
    let mut col = chitin(x, y, 0.6 - 0.25 * t, 2400);
    col = ringed(col, t, x, y, &[(0.17, 0.07), (0.55, 0.075)], 2410);
    col = mix(col, scale(HOLLOW, 1.3), smoothstep(0.88, 0.95, t));
    let k = (1.12 - 0.45 * smoothstep(0.4, 1.0, inside)) * (1.0 - 0.35 * bump(t, 0.03, 0.05));
    scale(col, k)
}

/// A jaw, round it (s, its front in the middle) from its root (t = 0): the
/// dried red of it under stiff hairs, dark at the root and down the cleft
/// between the two.
fn jaw(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let behind = (2.0 * (s - 0.5)).abs();
    let hairs = 0.6 + 0.85 * fbm2(x, y, 60, 10, 2, 2500);
    let mut col = scale(RED, hairs);
    let dirty = smoothstep(0.5, 0.75, fbm(x, y, 16, 3, 2510));
    col = mix(
        col,
        DARK,
        (0.6 * dirty).max(0.8 * (1.0 - smoothstep(0.0, 0.2, t))),
    );
    col = mix(col, DARK, 0.6 * smoothstep(0.88, 1.0, t));
    scale(col, 1.15 - 0.55 * smoothstep(0.35, 0.9, behind))
}

/// A fang or a bristle from its root (s = 0): dark horn, brown where it is
/// thin, a dull edge along the top of it.
fn fang(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let col = mix([0.2, 0.085, 0.055], [0.11, 0.08, 0.065], s);
    let grain = 0.85 + 0.3 * noise(x, y, 32, 2600);
    scale(mix(col, WORN, 0.35 * bump(t, 0.3, 0.2)), grain)
}

/// An eye from its foot (s = 0) to its top: a black bead with a dim amber
/// catch of light high on its front.
fn eye(s: f32, t: f32, _x: f32, _y: f32) -> [f32; 3] {
    let col = mix([0.09, 0.055, 0.04], [0.05, 0.042, 0.038], s);
    let gleam = 1.0 - smoothstep(0.05, 0.2, Vec2f::new(s - 0.66, 0.6 * (t - 0.32)).length());
    mix(col, [0.62, 0.47, 0.28], 0.85 * gleam)
}

/// A spine from its root (s = 0) to its point: ridged horn, pale at the
/// root and going over into the red of its jaws.
fn spine(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let horn = mix(scale(PALE, 0.85), BARK, 0.6 * fbm(x, y, 14, 3, 2700));
    let edge = s + 0.16 * (fbm(x, y, 18, 2, 2710) - 0.5);
    let mut col = mix(horn, scale(RED, 1.15), smoothstep(0.36, 0.6, edge));
    col = mix(col, DARK, 0.5 * smoothstep(0.86, 1.0, s));
    let ridges = 1.0 - 0.22 * bump((s * 11.0).fract(), 0.5, 0.25) * (1.0 - s);
    scale(col, ridges * (0.72 + 0.45 * bump(t, 0.35, 0.45)))
}

/// A feeler from its root (s = 0) to its tip, its upper side above: as the
/// legs, ringed once, and pale at the tip.
fn feeler(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let col = ringed(
        chitin(y, x, 0.5, 2800),
        s,
        x,
        y,
        &[(0.36, 0.08), (0.95, 0.1)],
        2810,
    );
    scale(col, 1.15 - 0.5 * t)
}

/// The spider's skin.
pub fn spider_skin() -> Image {
    patchwork(&[
        (ABDOMEN, &abdomen),
        (CARAPACE, &carapace),
        (HEAD, &head),
        (THIGH, &thigh),
        (SHIN, &shin),
        (JAW, &jaw),
        (FANG, &fang),
        (EYE, &eye),
        (SPINE, &spine),
        (FEELER, &feeler),
    ])
}
