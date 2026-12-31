//! The mimic's skin: one picture, cut into patches that the model lays over
//! its parts. As for the brute, each patch's rectangle is a constant here,
//! shared with the model. What it is a chest by, its boards and its iron, is
//! not here: that is the chest's own picture ([`super::gear`]).
//!
//! It is what has lived shut up in a box for a very long time: skin with no
//! daylight in it, grey and sweating; gums the brown-red of old liver, wet
//! enough to shine; teeth stained like the wood they came up through.

use super::{
    brute::{At, Patch, band, blob, grit, metal, nearest, patched, worn},
    *,
};

// ---------------------------------------------------------------------------
// Where each part's picture is (texture units, 128 across).

/// The inside of the box from above, its front at the foot, the hole that
/// everything goes down in the middle.
pub const GULLET: Rect = Rect::new(0.0, 0.0, 60.0, 36.0);
/// The inside of the lid the same way.
pub const PALATE: Rect = Rect::new(0.0, 38.0, 60.0, 74.0);
/// A stretch of the tongue, its root to the left, its flat top across the
/// middle.
pub const TONGUE: Rect = Rect::new(62.0, 0.0, 106.0, 26.0);
/// A tooth from its root at the left to its tip.
pub const TOOTH: Rect = Rect::new(108.0, 0.0, 128.0, 14.0);
/// A nail and the finger it is on, from the knuckle at the left.
pub const CLAW: Rect = Rect::new(108.0, 16.0, 128.0, 26.0);
/// Broken board: pale raw wood to its splintered end at the right.
pub const BOARD: Rect = Rect::new(62.0, 28.0, 100.0, 44.0);
/// A limb's skin, wrapped all the way round.
pub const HIDE: Rect = Rect::new(0.0, 76.0, 44.0, 126.0);
/// The back of a hand.
pub const HAND: Rect = Rect::new(46.0, 76.0, 76.0, 104.0);
/// Skin stretched over what pushes out between the boards, its middle at the
/// foot.
pub const BULGE: Rect = Rect::new(78.0, 46.0, 128.0, 76.0);
/// The elite's iron and its gold.
pub const IRON: Rect = Rect::new(78.0, 78.0, 128.0, 90.0);
pub const COIN: Rect = Rect::new(78.0, 92.0, 94.0, 108.0);

// ---------------------------------------------------------------------------
// Shared painting.

/// Skin that never sees light, and what shows blue through it.
const PALLID: [f32; 3] = [0.375, 0.325, 0.27];
const BRUISE: [f32; 3] = [0.2, 0.145, 0.155];
const GUM: [f32; 3] = [0.33, 0.125, 0.105];
/// The gum pale where it is drawn tight, and the wet light on it.
const TIGHT: [f32; 3] = [0.47, 0.25, 0.2];
const WET: [f32; 3] = [0.66, 0.52, 0.44];
const HOLE: [f32; 3] = [0.028, 0.014, 0.014];
const LIVER: [f32; 3] = [0.3, 0.15, 0.13];
const RAW_WOOD: [f32; 3] = [0.5, 0.375, 0.225];
const OLD_TOOTH: [f32; 3] = [0.6, 0.48, 0.3];
const STAIN: [f32; 3] = [0.17, 0.1, 0.055];
const GOLD: [f32; 3] = [0.55, 0.4, 0.15];

/// Thin crooked lines, 1 along the middle of each: veins, creases.
fn threads(x: f32, y: f32, scale: u32, thick: f32, seed: u32) -> f32 {
    let (wx, wy) = warp(x, y, 7.0, seed);
    let n = (fbm(wx, wy, scale, 2, seed + 1) - 0.5).abs();
    1.0 - smoothstep(0.0, thick, n)
}

/// Wet flesh of colour `base`: lumpy, veined, small hard lights where the
/// torch finds it.
fn wet(a: &At, base: [f32; 3], seed: u32) -> [f32; 3] {
    let lumps = fbm(a.nx, a.ny, 14, 3, seed);
    let mut col = scale(base, 0.62 + 0.76 * lumps);
    col = mix(
        col,
        scale(base, 0.45),
        0.6 * threads(a.nx, a.ny, 9, 0.03, seed + 2),
    );
    let shine = smoothstep(0.66, 0.74, fbm2(a.nx, a.ny, 30, 22, 2, seed + 5));
    mix(col, WET, 0.42 * shine * (0.5 + grit(a, seed + 6)))
}

// ---------------------------------------------------------------------------
// The painters.

/// How far a place on a picture of the mouth is from its middle towards the
/// rim, 0 to 1, and how far round it it is, in radians.
fn mouth(a: &At) -> (f32, f32) {
    let (x, y) = (2.0 * a.s() - 1.0, 2.0 * a.t() - 1.0);
    (x.abs().max(y.abs()), y.atan2(x))
}

/// The gum round the edge of a mouth: drawn up tight and pale over each
/// root, dark and sore between them, brown where it meets the wood.
fn gum(a: &At, out: f32, seed: u32) -> [f32; 3] {
    let col = wet(a, GUM, seed);
    let along = if (a.s() - 0.5).abs() * a.w > (a.t() - 0.5).abs() * a.h * 1.6 {
        a.v
    } else {
        a.u
    };
    let root = (along * 0.95 + 1.4 * noise(a.nx, a.ny, 10, seed + 11)).sin();
    let col = mix(
        col,
        TIGHT,
        0.55 * smoothstep(0.35, 0.95, root) * band(out, 0.88, 0.05, 0.06),
    );
    let col = scale(
        col,
        1.0 - 0.45 * smoothstep(0.2, 0.95, -root) * band(out, 0.86, 0.06, 0.08),
    );
    mix(col, STAIN, 0.85 * smoothstep(0.93, 1.0, out))
}

/// Down the box: gum round the rim, then folds going down to the dark.
fn gullet(a: &At) -> [f32; 3] {
    let (out, round) = mouth(a);
    let col = gum(a, out, 4100);
    let fold = (out * 21.0 + 1.6 * noise(a.nx, a.ny, 9, 4120) + 0.6 * (3.0 * round).sin()).sin();
    let deep = 1.0 - smoothstep(0.36, 0.8, out);
    let folded = scale(wet(a, LIVER, 4130), 0.72 + 0.4 * fold);
    let col = mix(col, folded, smoothstep(0.84, 0.7, out));
    mix(
        col,
        HOLE,
        0.35 * deep + 0.65 * (1.0 - smoothstep(0.24, 0.52, out)),
    )
}

/// The roof: gum round the edge, ridges across it broken down the middle.
fn palate(a: &At) -> [f32; 3] {
    let (out, _) = mouth(a);
    let col = gum(a, out, 4200);
    let from = (a.s() - 0.5).abs() * a.w;
    let ridge = (a.v * 1.5 + 0.09 * from + 1.5 * (noise(a.nx, a.ny, 8, 4220) - 0.5)).sin();
    let roof = scale(
        wet(a, scale(GUM, 0.8), 4230),
        0.66 + 0.5 * smoothstep(-0.4, 0.9, ridge),
    );
    let roof = scale(roof, 1.0 - 0.6 * band(from, 0.0, 0.3, 0.9));
    let col = mix(col, roof, smoothstep(0.82, 0.72, out));
    // Dark towards the hinge.
    scale(col, 1.0 - 0.45 * (1.0 - smoothstep(0.1, 0.6, a.t())))
}

/// The tongue: furred grey down the middle of its top, split along it, raw
/// at the edges and smooth and dark underneath.
fn tongue(a: &At) -> [f32; 3] {
    let from = (a.t() - 0.5).abs() * 2.0;
    let bump = noise(a.nx, a.ny, 64, 4300);
    let mut col = scale(wet(a, scale(GUM, 1.06), 4310), 0.86 + 0.34 * bump);
    let fur =
        (1.0 - smoothstep(0.15, 0.6, from)) * smoothstep(0.3, 0.6, fbm(a.nx, a.ny, 12, 3, 4320));
    col = mix(col, scale([0.42, 0.34, 0.26], 0.7 + 0.6 * bump), 0.7 * fur);
    let split = (a.t() - 0.5) * a.h + 1.1 * (noise(a.nx, a.ny, 12, 4330) - 0.5);
    col = scale(col, 1.0 - 0.65 * band(split, 0.0, 0.15, 0.5));
    // Cracks across it.
    col = scale(col, 1.0 - 0.4 * threads(a.nx * 0.6, a.ny, 13, 0.035, 4340));
    scale(col, 1.0 - 0.35 * smoothstep(0.7, 1.0, from))
}

/// A tooth: brown out of the gum, yellowing to a worn end, ringed and
/// cracked along.
fn tooth(a: &At) -> [f32; 3] {
    let s = a.s();
    let col = mix(
        STAIN,
        OLD_TOOTH,
        smoothstep(0.0, 0.62, s + 0.3 * (noise(a.nx, a.ny, 30, 4400) - 0.5)),
    );
    let rings = 0.85 + 0.2 * (s * 34.0 + 2.0 * noise(a.nx, a.ny, 20, 4401)).sin();
    let crack = 1.0 - smoothstep(0.0, 0.05, (noise2(a.nx, a.ny, 6, 44, 4402) - 0.5).abs());
    let col = scale(col, rings * (0.85 + 0.3 * grit(a, 4403)));
    let col = mix(col, STAIN, 0.7 * crack);
    scale(col, 0.72 + 0.5 * (std::f32::consts::PI * a.t()).sin())
}

/// A finger, its joint, and the nail it ends in, thick and split.
fn claw(a: &At) -> [f32; 3] {
    let s = a.s();
    let skin = scale(
        hide(&At {
            nx: a.nx + 31.0,
            ..*a
        }),
        0.8 + 0.4 * blob(s - 0.42, 0.0, 0.14, 1.0),
    );
    let nail = mix(
        [0.24, 0.17, 0.1],
        [0.1, 0.075, 0.05],
        smoothstep(0.55, 1.0, s),
    );
    let nail = scale(nail, 0.8 + 0.5 * noise2(a.nx, a.ny, 8, 60, 4501));
    mix(skin, nail, smoothstep(0.54, 0.6, s))
}

/// Split board: raw and pale where it has just broken, the old dark face
/// left on in strips, grain running along it.
fn board(a: &At) -> [f32; 3] {
    let grain = fbm2(a.nx, a.ny, 5, 70, 3, 4600);
    let raw = scale(RAW_WOOD, 0.55 + 0.75 * grain);
    let old = scale([0.2, 0.135, 0.08], 0.7 + 0.6 * grain);
    let left = smoothstep(0.48, 0.56, noise2(a.nx, a.ny, 7, 26, 4601));
    let col = mix(raw, old, left * (1.0 - 0.5 * smoothstep(0.5, 1.0, a.s())));
    // Wet where it came out of the flesh.
    mix(
        col,
        scale(LIVER, 0.8),
        0.7 * (1.0 - smoothstep(0.0, 0.35, a.s() + 0.2 * grain)),
    )
}

/// Its skin: hairless, blotched, sweating, creased across where it bends,
/// veins under it.
fn hide(a: &At) -> [f32; 3] {
    let blotch = fbm(a.nx, a.ny, 8, 3, 4700);
    let mut col = mix(BRUISE, PALLID, smoothstep(0.3, 0.62, blotch));
    col = scale(col, 0.72 + 0.56 * fbm(a.nx, a.ny, 30, 2, 4701));
    col = mix(col, BRUISE, 0.55 * threads(a.nx, a.ny, 7, 0.028, 4702));
    let crease = (a.v * 1.7 + 2.4 * noise(a.nx, a.ny, 9, 4705)).sin();
    col = scale(col, 1.0 - 0.36 * smoothstep(0.72, 1.0, crease));
    let sores = smoothstep(0.7, 0.76, fbm(a.nx, a.ny, 18, 2, 4706));
    col = mix(col, scale(GUM, 0.9), 0.75 * sores);
    let sweat = smoothstep(0.72, 0.8, noise(a.nx, a.ny, 70, 4707));
    mix(col, WET, 0.3 * sweat)
}

/// A limb from its elbow, or its root, to where it ends: sinew along it,
/// raw at both ends.
fn limb(a: &At) -> [f32; 3] {
    let sinew = (a.s() * 6.0 * std::f32::consts::TAU + 2.0 * noise(a.nx, a.ny, 6, 4720)).sin();
    let col = scale(hide(a), 0.88 + 0.2 * sinew);
    let end = smoothstep(0.74, 1.0, a.t()).max(1.0 - smoothstep(0.0, 0.12, a.t()));
    mix(col, wet(a, LIVER, 4721), 0.62 * end)
}

/// The back of a hand: the bones of it fanned out from the wrist.
fn hand(a: &At) -> [f32; 3] {
    let fan = (a.s() - 0.5) * a.w * (0.7 + 0.5 * a.t());
    let bone = band(nearest(fan, -8.0, 5.3, 4), 0.0, 0.5, 1.1) * smoothstep(0.95, 0.5, a.t());
    scale(hide(a), 0.7 + 0.55 * bone)
}

/// Skin with something behind it, stretched till it shines, its veins stood
/// out and spread from the middle of the push.
fn bulge(a: &At) -> [f32; 3] {
    let tight = smoothstep(0.35, 0.95, a.t());
    let col = mix(
        wet(a, LIVER, 4800),
        scale(mix(PALLID, TIGHT, 0.45), 1.1),
        0.7 * tight,
    );
    let ray = (a.s() * 9.0 * std::f32::consts::TAU + 3.4 * noise(a.nx, a.ny, 9, 4810)).sin();
    let col = mix(
        col,
        BRUISE,
        0.75 * smoothstep(0.86, 1.0, ray) * (0.4 + 0.6 * tight),
    );
    let col = scale(col, 0.8 + 0.4 * fbm(a.nx, a.ny, 26, 2, 4811));
    let shine = smoothstep(0.62, 0.72, fbm(a.nx, a.ny, 16, 2, 4812)) * tight;
    mix(col, WET, 0.4 * shine)
}

fn iron(a: &At) -> [f32; 3] {
    let edge = a.v.min(a.h - a.v);
    let col = metal(a, [0.34, 0.325, 0.3], 0.5, 4900);
    worn(col, a, edge, [1.7, 1.6, 1.45], 4901)
}

/// Old gold: rubbed bright on the rim and the head on it, dirty round them.
fn coin(a: &At) -> [f32; 3] {
    let from = (a.s() - 0.5).hypot(a.t() - 0.5) * a.w;
    let col = metal(a, GOLD, 0.0, 4950);
    let k =
        0.62 + 0.75 * band(from, 6.4, 0.5, 0.6) + 0.6 * blob(a.s() - 0.47, a.t() - 0.45, 0.2, 0.27);
    scale(col, k)
}

/// Every patch of the mimic's skin.
#[cfg(test)]
const PATCHES: [Rect; 11] = [
    GULLET, PALATE, TONGUE, TOOTH, CLAW, BOARD, HIDE, HAND, BULGE, IRON, COIN,
];

/// The mimic's skin.
pub fn mimic_skin() -> Image {
    patched(&[
        Patch::new(GULLET, false, gullet),
        Patch::new(PALATE, false, palate),
        Patch::new(TONGUE, false, tongue),
        Patch::new(TOOTH, false, tooth),
        Patch::new(CLAW, false, claw),
        Patch::new(BOARD, false, board),
        Patch::new(HIDE, true, limb),
        Patch::new(HAND, false, hand),
        Patch::new(BULGE, true, bulge),
        Patch::new(IRON, false, iron),
        Patch::new(COIN, false, coin),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_patches_fit_and_keep_apart() {
        for (i, a) in PATCHES.iter().enumerate() {
            let fits = a.x0 >= 0.0 && a.y0 >= 0.0 && a.x1 <= S && a.y1 <= S;
            assert!(fits, "{a:?}");
            for b in &PATCHES[i + 1..] {
                let apart = a.x1 + 1.9 <= b.x0
                    || b.x1 + 1.9 <= a.x0
                    || a.y1 + 1.9 <= b.y0
                    || b.y1 + 1.9 <= a.y0;
                assert!(apart, "{a:?} and {b:?} touch");
            }
        }
    }

    /// The mean colour of what `keep` keeps of the patch `r`.
    fn mean(img: &Image, r: Rect, keep: &dyn Fn(f32, f32) -> bool) -> [f32; 3] {
        let (mut sum, mut n) = ([0.0f32; 3], 0.0);
        for py in 0..SIZE {
            for px in 0..SIZE {
                if let Some((s, t)) = r.inside(px as f32 * UNIT, py as f32 * UNIT)
                    && keep(s, t)
                {
                    let p = img.get(px, py);
                    for c in 0..3 {
                        sum[c] += f32::from(p[c]) / 255.0;
                    }
                    n += 1.0;
                }
            }
        }
        assert!(n > 0.0);
        sum.map(|c| c / n)
    }

    #[test]
    fn its_mouth_goes_down_into_the_dark_and_its_teeth_are_old() {
        let img = mimic_skin();
        let middle = |s: f32, t: f32| (s - 0.5).abs() < 0.1 && (t - 0.5).abs() < 0.1;
        let rim = |s: f32, t: f32| (s - 0.5).abs() > 0.4 || (t - 0.5).abs() > 0.4;
        let (hole, gum) = (mean(&img, GULLET, &middle), mean(&img, GULLET, &rim));
        assert!(gum[0] > 3.0 * hole[0] && hole[0] < 0.08, "{gum:?} {hole:?}");
        // Red enough to be flesh and dark enough not to be paint.
        assert!(gum[0] > 1.5 * gum[2] && gum[0] < 0.5, "{gum:?}");
        // Brown at the root, yellowed at the tip, white nowhere.
        let root = mean(&img, TOOTH, &|s, _| s < 0.2);
        let tip = mean(&img, TOOTH, &|s, _| s > 0.7);
        assert!(tip[0] > 1.8 * root[0], "{tip:?} {root:?}");
        assert!(tip[0] < 0.7 && tip[0] > 1.4 * tip[2], "{tip:?}");
    }
}
