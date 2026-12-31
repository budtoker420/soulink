//! The imp's hide: one picture, cut into patches that the model lays over
//! its parts. As for the ghoul, each patch's rectangle is a constant here,
//! shared with the model, and so is the span of the model that a patch laid
//! flat covers.
//!
//! The hide is slag that has cooled: a char-black crust broken into plates,
//! rough and pitted, ash settled grey on whatever faces up. It is split in a
//! few places, and down in the splits it is still hot. Where those run is
//! written here once, for the painter to crust their edges and for the model
//! to lay what glows in them along the same lines; the dull orange is the
//! one accent it has.

use super::{
    skeleton::{HOLLOW, Vec2f, bump, patchwork, pores, rust},
    *,
};

// ---------------------------------------------------------------------------
// The patches.

/// The head from the front: the heavy brow, the sockets, the wide mouth and
/// the lower jaw.
pub const FACE: Rect = Rect::new(2.0, 2.0, 46.0, 46.0);
/// The scalp and the back of the head, wrapped round behind the face; and
/// the neck.
pub const SCALP: Rect = Rect::new(48.0, 2.0, 86.0, 32.0);
/// The trunk, wrapped all the way round it, the seam down the spine.
pub const TORSO: Rect = Rect::new(2.0, 48.0, 66.0, 126.0);
/// An upper arm, wrapped round it, its outside in the middle.
pub const ARM: Rect = Rect::new(88.0, 2.0, 104.0, 48.0);
/// A forearm, wrapped round it, its outside in the middle.
pub const FOREARM: Rect = Rect::new(106.0, 2.0, 126.0, 48.0);
/// A thigh, wrapped round it, its outside in the middle.
pub const THIGH: Rect = Rect::new(88.0, 50.0, 104.0, 76.0);
/// A shin, wrapped round it, its front in the middle.
pub const SHIN: Rect = Rect::new(106.0, 50.0, 126.0, 76.0);
/// A finger or toe laid along it, ending in its claw.
pub const FINGER: Rect = Rect::new(48.0, 34.0, 66.0, 40.0);
/// The inside of the mouth, from the front.
pub const MOUTH: Rect = Rect::new(68.0, 34.0, 86.0, 40.0);
/// A tooth, laid along it from the gum.
pub const TOOTH: Rect = Rect::new(48.0, 42.0, 66.0, 46.0);
/// The back of a hand, wrapped round it, palm round the edges.
pub const HAND: Rect = Rect::new(68.0, 50.0, 86.0, 64.0);
/// The top of a foot, wrapped round it.
pub const FOOT: Rect = Rect::new(68.0, 66.0, 86.0, 84.0);
/// An ear, laid along it from its root to its tip, its upper edge at the
/// top.
pub const EAR: Rect = Rect::new(68.0, 86.0, 96.0, 104.0);
/// A horn, laid along it from its root.
pub const HORN: Rect = Rect::new(98.0, 78.0, 126.0, 90.0);
/// The bare tail, laid along it from its root.
pub const TAIL: Rect = Rect::new(98.0, 92.0, 126.0, 102.0);
/// A shard of slag standing out of the back, and the nose, laid along it
/// from its root.
pub const SHARD: Rect = Rect::new(98.0, 104.0, 126.0, 126.0);
/// The elite's rusted iron collar, wrapped round it.
pub const IRON: Rect = Rect::new(68.0, 106.0, 96.0, 126.0);

// ---------------------------------------------------------------------------
// Where things are on the model.

/// The face patch, laid flat over the head from the front: half its width,
/// its top and its bottom.
pub const FACE_SPAN: [f32; 3] = [0.056, 0.5, 0.355];
/// The eyes: centre (x either side, y), half width, half height, and how far
/// the outer corner stands over the inner.
pub const EYE: [f32; 5] = [0.0225, 0.437, 0.0125, 0.0066, 0.006];
/// Where the upper lip ends and the teeth hang from it.
pub const LIP: f32 = 0.405;
/// The scalp is wrapped round an upright axis through the head: its foot,
/// its top and how far forward it stands (z).
pub const SCALP_AXIS: [f32; 3] = [0.396, 0.5, -0.108];
/// How far round the scalp patch reaches, in radians: all but the face.
pub const SCALP_SPREAD: f32 = 216.0 * std::f32::consts::PI / 180.0;
/// The trunk is wrapped round its own axis, which runs from the hips (0)
/// to the base of the neck (1); the patch spans this much of it, foot to
/// top.
pub const TORSO_SPAN: [f32; 2] = [-0.07, 1.05];
/// The mouth patch, laid flat from the front: half width, top, bottom.
pub const MOUTH_SPAN: [f32; 3] = [0.04, 0.412, 0.36];

/// A split in the hide: the line it follows, corner by corner.
pub type Split = &'static [[f32; 2]];

/// The splits in the trunk: each corner as degrees round from the chest
/// towards its left, and how far up the trunk's axis.
pub const TORSO_SPLITS: [Split; 8] = [
    // Down the breastbone, and the two that branch off it.
    &[
        [-9.0, 0.93],
        [7.0, 0.81],
        [-11.0, 0.7],
        [5.0, 0.58],
        [-6.0, 0.46],
    ],
    &[[-11.0, 0.7], [-32.0, 0.75], [-52.0, 0.67]],
    &[[5.0, 0.58], [28.0, 0.55], [46.0, 0.46]],
    // Across the belly.
    &[[24.0, 0.3], [2.0, 0.25], [-20.0, 0.31], [-42.0, 0.24]],
    // Over the shoulders and down either side of the spine.
    &[[-118.0, 0.9], [-142.0, 0.78], [-132.0, 0.64], [-148.0, 0.5]],
    &[[112.0, 0.88], [134.0, 0.8], [150.0, 0.68], [138.0, 0.54]],
    // The flanks.
    &[[-88.0, 0.6], [-104.0, 0.48], [-90.0, 0.35]],
    &[[82.0, 0.5], [98.0, 0.38], [84.0, 0.27]],
];
/// The splits in the limbs, one to each: each corner as degrees round from
/// the middle of its patch, and how far down it from its top.
pub const ARM_SPLIT: Split = &[[-34.0, 0.22], [12.0, 0.42], [-22.0, 0.64]];
pub const FOREARM_SPLIT: Split = &[[24.0, 0.16], [-16.0, 0.4], [18.0, 0.62], [-6.0, 0.84]];
pub const THIGH_SPLIT: Split = &[[-36.0, 0.24], [4.0, 0.44], [-26.0, 0.66]];
pub const SHIN_SPLIT: Split = &[[22.0, 0.22], [-12.0, 0.48], [16.0, 0.74]];
/// The splits in the face, from the front: x (its right is +X) and height.
pub const FACE_SPLITS: [Split; 2] = [
    &[[0.013, 0.487], [0.003, 0.473], [0.011, 0.459]],
    &[[-0.047, 0.434], [-0.04, 0.422], [-0.044, 0.411]],
];

// ---------------------------------------------------------------------------
// Shared painting.

/// Char: the crust itself, and ash lying on it.
const CHAR: [f32; 3] = [0.17, 0.157, 0.145];
const CINDER: [f32; 3] = [0.3, 0.283, 0.262];
const DUST: [f32; 3] = [0.47, 0.455, 0.42];
/// What shows down in a split: hot, but not by much.
const EMBERS: [f32; 3] = [0.7, 0.3, 0.1];
const DULL: [f32; 3] = [0.36, 0.12, 0.05];

/// Cooled slag at (`x`, `y`): black crust in broken plates, greyer where it
/// is worn, ash caught on it, pitted all over, with a crazing of fine cracks
/// between the plates and here and there a last dull red down in one.
pub(super) fn slag(x: f32, y: f32, seed: u32) -> [f32; 3] {
    let (wx, wy) = warp(x, y, 11.0, seed);
    let mut col = mix(
        CHAR,
        CINDER,
        smoothstep(0.34, 0.66, fbm(wx, wy, 7, 3, seed + 1)),
    );
    col = mix(
        col,
        DUST,
        0.6 * smoothstep(0.56, 0.76, fbm(wx, wy, 11, 3, seed + 2)),
    );
    // Browned, as iron in it has rusted.
    col = mix(
        col,
        [0.29, 0.21, 0.15],
        0.45 * smoothstep(0.56, 0.78, fbm(wx, wy, 5, 3, seed + 3)),
    );
    // The crazing: where two broad noises agree, and finer between.
    let (cx, cy) = warp(x, y, 7.0, seed + 4);
    let line = |cells: u32, width: f32, salt: u32| {
        1.0 - smoothstep(
            width * 0.35,
            width,
            (fbm(cx, cy, cells, 2, seed + salt) - 0.5).abs(),
        )
    };
    let craze = line(11, 0.02, 5).max(0.6 * line(20, 0.026, 6));
    let hot = smoothstep(0.62, 0.74, fbm(x, y, 5, 2, seed + 7));
    col = mix(
        col,
        mix(scale(HOLLOW, 0.8), DULL, 0.8 * hot),
        0.85 * craze.min(1.0),
    );
    let k = 0.94 + 0.34 * (fbm(x, y, 44, 2, seed + 8) - 0.5);
    scale(col, k * pores(x, y, seed + 9, 0.35))
}

/// How far the point (`x`, `y`) is from the line through `split`'s corners,
/// measured `per` for a step in each of its coordinates.
fn off_split(split: Split, [x, y]: [f32; 2], per: [f32; 2]) -> f32 {
    split
        .windows(2)
        .map(|w| {
            let (ax, ay) = (w[0][0] * per[0], w[0][1] * per[1]);
            let (bx, by) = (w[1][0] * per[0], w[1][1] * per[1]);
            let (px, py) = (x * per[0] - ax, y * per[1] - ay);
            let (dx, dy) = (bx - ax, by - ay);
            let f = ((px * dx + py * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
            Vec2f::new(px - dx * f, py - dy * f).length()
        })
        .fold(f32::MAX, f32::min)
}

/// How wide a split is painted, from its middle to its lip, in tiles.
const GAPE: f32 = 0.0034;

/// `col` with a split `off` tiles away: embers down in it, its edges burnt
/// black, and a pale lip of crust curling up outside them.
fn split_on(col: [f32; 3], off: f32, x: f32, y: f32) -> [f32; 3] {
    let d = (off + 0.0016 * (noise(x, y, 48, 2090) - 0.5)) / GAPE;
    let col = scale(col, 1.0 + 0.3 * bump(d, 2.9, 0.9));
    let col = mix(
        col,
        scale(HOLLOW, 0.75),
        0.92 * (1.0 - smoothstep(1.2, 2.4, d)),
    );
    let hot = mix(EMBERS, DULL, smoothstep(0.1, 0.9, d));
    mix(col, hot, 1.0 - smoothstep(0.7, 1.15, d))
}

/// Round a limb whose outside is in the middle of its patch: the outside
/// lit and dusted with ash, the inside in shadow.
fn round(s: f32) -> f32 {
    0.58 + 0.42 * bump(s, 0.5, 0.5) + 0.1 * bump(s, 0.42, 0.08)
}

/// The crust broken open where a limb bends, `at` along it: dark, with a
/// lit rim either side.
fn joint(t: f32, at: f32) -> f32 {
    1.0 - 0.5 * bump(t, at, 0.04)
        + 0.16 * bump(t, at + 0.075, 0.04)
        + 0.16 * bump(t, at - 0.075, 0.04)
}

/// A limb round it (`s`) and down it (`t`), `girth` tiles round and `long`
/// tiles from top to foot, with its split.
#[allow(clippy::too_many_arguments)]
fn limb(
    s: f32,
    t: f32,
    x: f32,
    y: f32,
    seed: u32,
    split: Split,
    girth: f32,
    long: f32,
    bends: &[f32],
) -> [f32; 3] {
    let mut k = round(s);
    // Cords of it, twisted a little along the limb.
    k *= 1.0 + 0.1 * ((s * 5.0 + 0.6 * t) * TAU).cos();
    for &at in bends {
        k *= joint(t, at);
    }
    let col = scale(slag(x, y, seed), k);
    let deg = (s - 0.5) * 360.0;
    split_on(col, off_split(split, [deg, t], [girth / 360.0, long]), x, y)
}

// ---------------------------------------------------------------------------
// The painters.

/// The face: a heavy brow drawn down over burnt-out sockets, sharp cheeks,
/// a mouth from ear to ear with a row of needles in it, a long chin.
fn face(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let [half, top, bottom] = FACE_SPAN;
    let mx = half * (1.0 - 2.0 * s);
    let my = top + (bottom - top) * t;
    let ax = mx.abs();
    let mut col = slag(x, y, 2100);
    let mut k = 0.72 + 0.4 * smoothstep(0.39, 0.485, my);
    // The brow: a lit ridge slanting down to the nose, knotted over it.
    let [ex, ey, ew, eh, slant] = EYE;
    let tilt = slant * (ax - ex) / ew;
    let ridge = my - (ey + eh + 0.0045 + 1.6 * tilt);
    k *= 1.0 + 0.45 * bump(ridge, 0.0, 0.005) * (1.0 - smoothstep(0.04, 0.05, ax));
    k *= 1.0 - 0.3 * bump(ax, 0.0, 0.004) * bump(my, 0.452, 0.01);
    // Cheekbones lit, the cheeks sunk under them.
    k *= 1.0 + 0.3 * (1.0 - smoothstep(0.003, 0.012, Vec2f::new(ax - 0.041, my - 0.424).length()));
    k *= 1.0 - 0.4 * (1.0 - smoothstep(0.003, 0.012, Vec2f::new(ax - 0.034, my - 0.413).length()));
    col = scale(col, k);
    for split in FACE_SPLITS {
        col = split_on(col, off_split(split, [mx, my], [1.0, 1.0]), x, y);
    }
    // The sockets, burnt out, and the heat of the eyes on their rims.
    let d = Vec2f::new((ax - ex) / ew, (my - ey - tilt) / eh).length();
    col = mix(col, DULL, 0.55 * bump(d, 1.45, 0.45));
    col = mix(col, scale(HOLLOW, 0.7), 1.0 - smoothstep(1.15, 1.4, d));
    // Creases from the nose round the corners of the grin.
    let crease = ax - 0.014 - 0.55 * (0.424 - my).max(0.0) * 1.6;
    col = scale(
        col,
        1.0 - 0.45 * bump(crease, 0.0, 0.0035) * bump(my, 0.414, 0.014),
    );
    // The lips, charred through, and a red line of gum above the teeth.
    let lip = 1.0 - smoothstep(LIP + 0.001, LIP + 0.006, my);
    col = mix(
        col,
        scale(HOLLOW, 1.1),
        0.85 * lip * smoothstep(0.393, 0.398, my),
    );
    col = mix(
        col,
        [0.27, 0.09, 0.06],
        0.8 * bump(my, LIP - 0.001, 0.0022) * (1.0 - smoothstep(0.034, 0.04, ax)),
    );
    // The lower jaw: darker under it, a gum along the top of it.
    let jaw = 1.0 - smoothstep(0.388, 0.396, my);
    col = scale(col, 1.0 - 0.2 * jaw);
    col = mix(
        col,
        [0.24, 0.08, 0.055],
        0.8 * bump(my, 0.382, 0.003) * (1.0 - smoothstep(0.018, 0.026, ax)),
    );
    col
}

/// The scalp and the back of the head: thick plates of crust between the
/// horns, ash on the crown, sooty in the nape.
fn scalp(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let mut col = slag(x, y, 2130);
    col = mix(
        col,
        DUST,
        0.45 * (1.0 - smoothstep(0.05, 0.4, t)) * smoothstep(0.35, 0.6, noise(x, y, 14, 2143)),
    );
    let plates = 1.0
        - 0.3 * bump(t + 0.05 * (s * 5.0 * TAU).sin(), 0.36, 0.035)
        - 0.3 * bump(t - 0.05 * (s * 4.0 * TAU).sin(), 0.66, 0.035);
    scale(col, (1.0 - 0.4 * smoothstep(0.2, 1.0, t)) * plates)
}

/// The trunk, round it (s, the chest in the middle, the spine at both
/// edges) from the neck (t = 0) to the hips: ribs like the ripples of a
/// flow that has set, a tight little belly, ash along the hunch, and the
/// splits.
fn torso(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let [foot, top] = TORSO_SPAN;
    let u = foot + (top - foot) * (1.0 - t);
    let a = (s - 0.5) * TAU;
    let aa = a.abs();
    // The noise wraps with the picture, not with the patch: near the seam
    // down the back the two sides are blended to the same.
    let seam = 0.5 * smoothstep(0.42, 0.5, (s - 0.5).abs());
    let mirror = TORSO.x0 + TORSO.x1 - x;
    let mut col = mix(slag(x, y, 2160), slag(mirror, y, 2160), seam);
    // Ash lies along the hunch and the shoulders, which face up.
    let lies = smoothstep(1.5, 2.6, aa) * smoothstep(0.45, 0.85, u);
    col = mix(
        col,
        DUST,
        0.5 * lies * smoothstep(0.3, 0.62, noise(aa * 14.0, y, 16, 2175)),
    );
    let mut k = 0.78 + 0.3 * smoothstep(0.2, 0.9, u);
    // Ribs, sloping down to the front.
    let wobble = 0.04 * (fbm(aa * 14.0, y, 6, 2, 2176) - 0.5);
    let r = (u + wobble - 0.44 + 0.07 * (1.9 - aa).clamp(0.0, 1.6)) / 0.085;
    let f = r.rem_euclid(1.0);
    let rib = 0.74 + 0.4 * smoothstep(0.15, 0.5, f) - 0.42 * smoothstep(0.78, 1.0, f);
    let show = smoothstep(0.2, 0.45, aa)
        * (1.0 - smoothstep(2.0, 2.5, aa))
        * smoothstep(-0.2, 0.3, r)
        * (1.0 - smoothstep(4.4, 5.0, r));
    k *= lerp(1.0, rib, 0.85 * show);
    // The arch of the ribs over the belly, and the belly's own round light.
    k *= 1.0 - 0.45 * bump(u, 0.44 - 0.07 * aa, 0.045) * (1.0 - smoothstep(1.1, 1.5, aa));
    k *= 1.0 + 0.25 * (1.0 - smoothstep(0.1, 0.8, aa)) * bump(u, 0.3, 0.13)
        - 0.4 * (1.0 - smoothstep(0.0, 0.14, u));
    // The armpits, and the collarbones over them.
    k *= 1.0 - 0.5 * bump(aa, 1.6, 0.3) * bump(u, 0.74, 0.1);
    k *= 1.0 + 0.25 * bump(u, 0.9 + 0.03 * aa, 0.025) * (1.0 - smoothstep(1.0, 1.4, aa));
    // The spine, black between the shards.
    k *= 1.0 - 0.3 * bump(aa, std::f32::consts::PI, 0.22);
    col = scale(col, k);
    let deg = a.to_degrees();
    let off = TORSO_SPLITS
        .iter()
        .map(|split| off_split(split, [deg, u], [0.055f32.to_radians(), 0.2165]))
        .fold(f32::MAX, f32::min);
    split_on(col, off, x, y)
}

fn arm(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    limb(s, t, x, y, 2200, ARM_SPLIT, 0.1, 0.13, &[0.14, 0.88])
}

fn forearm(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    limb(s, t, x, y, 2220, FOREARM_SPLIT, 0.1, 0.135, &[0.1, 0.94])
}

fn thigh(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    limb(s, t, x, y, 2240, THIGH_SPLIT, 0.15, 0.12, &[0.06, 0.88])
}

/// A shin from the knee (t = 0) to the ankle: burnt blacker towards the
/// foot it goes about the fire on.
fn shin(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let col = limb(s, t, x, y, 2260, SHIN_SPLIT, 0.1, 0.11, &[0.08, 0.95]);
    scale(col, 1.0 - 0.3 * smoothstep(0.55, 1.0, t))
}

/// The back of a hand from its knuckles (t = 0) to the wrist, blackest at
/// the fingers it scoops fire with, the palm round the edges scorched red.
fn hand(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let back = bump(s, 0.5, 0.34);
    let bones = ((s - 0.5) * 6.0 * TAU).cos().max(0.0) * (1.0 - smoothstep(0.5, 0.9, t));
    let col = scale(
        slag(x, y, 2280),
        (0.6 + 0.35 * back + 0.25 * back * bones) * (0.65 + 0.35 * smoothstep(0.0, 0.7, t)),
    );
    mix(col, DULL, 0.45 * (1.0 - back))
}

/// A finger or toe from its root (s = 0) to the point of its claw (the
/// last third): soot-black, then a claw of glassy black slag.
fn finger(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let skin = scale(
        slag(x, y, 2300),
        (0.85 - 0.3 * s) * (1.0 - 0.4 * bump(s, 0.33, 0.04)),
    );
    let claw = mix(
        [0.24, 0.215, 0.19],
        [0.1, 0.085, 0.075],
        smoothstep(0.68, 1.0, s),
    );
    let claw = scale(claw, 0.9 + 0.7 * bump(t, 0.3, 0.12));
    scale(
        mix(skin, claw, smoothstep(0.62, 0.67, s)),
        0.62 + 0.38 * (1.0 - (2.0 * t - 1.0).powi(2)),
    )
}

/// The mouth from the front: red-black, going down to nothing.
fn mouth(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let edge = ((s - 0.5).abs()).max((t - 0.45).abs() * 0.8) * 2.0;
    let deep = mix(
        [0.075, 0.03, 0.022],
        [0.25, 0.075, 0.045],
        smoothstep(0.35, 0.95, edge),
    );
    scale(deep, 0.9 + 0.2 * noise(x, y, 32, 2320))
}

/// A tooth from the gum (s = 0) to its point: smoke-brown, paler at the tip.
fn tooth(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let col = mix(
        [0.2, 0.12, 0.08],
        mix(BONE, OCHRE, 0.55),
        smoothstep(0.05, 0.6, s),
    );
    scale(
        col,
        (0.66 + 0.3 * (1.0 - (2.0 * t - 1.0).powi(2))) * (0.9 + 0.2 * noise(x, y, 48, 2330)),
    )
}

/// The top of a foot from its toes (t = 0) to its heel, soot round the
/// sole.
fn foot(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let top = bump(s, 0.5, 0.32);
    let bones = ((s - 0.5) * 4.0 * TAU).cos().max(0.0) * (1.0 - t);
    let col = scale(slag(x, y, 2340), 0.5 + 0.4 * top + 0.2 * top * bones);
    mix(col, scale(HOLLOW, 0.9), 0.7 * (1.0 - top))
}

/// An ear from its root (s = 0) to its tip: thin hide between a thick upper
/// rim and ribs that fan out from the root, tattered and singed at the edge.
fn ear(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let mut col = mix(slag(x, y, 2360), [0.33, 0.2, 0.15], 0.45);
    let fan = (t - 0.5) / (0.25 + 0.75 * s);
    let ribs = bump((fan * 3.0 + 0.5).rem_euclid(1.0), 0.5, 0.2);
    let mut k = 0.72 + 0.3 * ribs * (1.0 - 0.5 * s);
    // The hollow of the ear, dark at the root.
    k *= 1.0 - 0.5 * (1.0 - smoothstep(0.05, 0.35, s)) * bump(t, 0.5, 0.3);
    k *= 1.0 + 0.4 * bump(t, 0.07, 0.07);
    let singed = smoothstep(0.72, 1.0, t + 0.3 * (noise(x, y, 40, 2371) - 0.5));
    col = mix(col, scale(HOLLOW, 0.9), 0.75 * singed);
    scale(col, k)
}

/// A horn from its root (s = 0) to its point: ringed, black at the root,
/// worn to grey bone-brown at the tip.
fn horn(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let col = mix(
        [0.15, 0.13, 0.115],
        mix(ASH, OCHRE, 0.45),
        0.75 * smoothstep(0.25, 1.0, s),
    );
    let rings = 1.0 - 0.32 * (s * 11.0 * TAU).sin().max(0.0) * (1.0 - 0.8 * s);
    let grain = 0.88 + 0.24 * noise2(x, y, 10, 60, 2380);
    scale(
        col,
        rings * grain * (0.62 + 0.45 * (1.0 - (2.0 * t - 1.0).powi(2))),
    )
}

/// The tail from its root (s = 0) to its tip: ringed like a rat's, sooty
/// underneath.
fn tail(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let rings = 1.0 - 0.3 * (s * 20.0 * TAU).sin().max(0.0);
    let k = (0.95 - 0.45 * t) * rings * (1.0 - 0.25 * s);
    scale(slag(x, y, 2400), k)
}

/// A shard of slag from its root (s = 0) to its point: glassy where it has
/// broken, ash at the root.
fn shard(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let col = mix(slag(x, y, 2420), scale(CHAR, 0.9), 0.5 * s);
    let col = mix(col, DUST, 0.4 * (1.0 - smoothstep(0.0, 0.4, s)));
    scale(
        col,
        0.7 + 0.35 * bump(t, 0.35, 0.25) + 0.2 * bump(t, 0.75, 0.1),
    )
}

/// The imp's hide.
pub fn imp_skin() -> Image {
    patchwork(&[
        (FACE, &face),
        (SCALP, &scalp),
        (TORSO, &torso),
        (ARM, &arm),
        (FOREARM, &forearm),
        (THIGH, &thigh),
        (SHIN, &shin),
        (FINGER, &finger),
        (MOUTH, &mouth),
        (TOOTH, &tooth),
        (HAND, &hand),
        (FOOT, &foot),
        (EAR, &ear),
        (HORN, &horn),
        (TAIL, &tail),
        (SHARD, &shard),
        (IRON, &rust),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Rect; 17] = [
        FACE, SCALP, TORSO, ARM, FOREARM, THIGH, SHIN, FINGER, MOUTH, TOOTH, HAND, FOOT, EAR, HORN,
        TAIL, SHARD, IRON,
    ];

    #[test]
    fn the_patches_fit_and_keep_apart() {
        for (i, a) in ALL.iter().enumerate() {
            assert!(
                a.x0 >= 0.0 && a.y0 >= 0.0 && a.x1 <= S && a.y1 <= S,
                "{a:?}"
            );
            for b in &ALL[i + 1..] {
                let apart = a.x1 + 2.0 <= b.x0
                    || b.x1 + 2.0 <= a.x0
                    || a.y1 + 2.0 <= b.y0
                    || b.y1 + 2.0 <= a.y0;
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
    fn the_hide_is_cold_slag_and_only_the_splits_are_hot() {
        let img = imp_skin();
        // Char and ash: dark, never black, hardly a colour in it. No red
        // devil.
        for r in [TORSO, SCALP, ARM, FOREARM, THIGH, SHIN] {
            let [red, _, blue] = mean(&img, r, &|_, _| true);
            assert!((0.1..0.4).contains(&red), "{r:?}: {red}");
            assert!(red - blue < 0.09, "{r:?}: {red} {blue}");
        }
        // Down in a split it is a dull orange: along the first of them, at
        // the middle of each of its stretches.
        let [foot, top] = TORSO_SPAN;
        for w in TORSO_SPLITS[0].windows(2) {
            let s = 0.5 + 0.5 * (w[0][0] + w[1][0]) / 360.0;
            let t = 1.0 - (0.5 * (w[0][1] + w[1][1]) - foot) / (top - foot);
            let near = |a: f32, b: f32| (a - s).abs() < 0.012 && (b - t).abs() < 0.01;
            let [red, green, blue] = mean(&img, TORSO, &near);
            assert!(red > 1.5 * green && green > blue, "{red} {green} {blue}");
        }
    }
}
