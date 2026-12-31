//! The bloat's skin: one picture, cut into patches that the model lays over
//! its parts. As for the ghoul, each patch's rectangle is a constant here,
//! shared with the model, and so are the places on the model that what is
//! painted has to meet: the face, and above all the seam down the gut.
//!
//! A drowned thing's grey-green: stretched pale and thin over the gas in
//! the gut, livid where the blood has settled under it, marbled with dark
//! veins, coming off in sheets, with the dirt it was buried in still down
//! its back. Its one accent is the sick yellow of what is inside, seen
//! between the stitches and nowhere else.

use super::{
    skeleton::{HOLLOW, Vec2f, bump, jagged, old_bone, patchwork, pores, rust},
    *,
};
use std::f32::consts::PI;

// ---------------------------------------------------------------------------
// The patches.

/// The head from the front, the jaw hanging off it.
pub const FACE: Rect = Rect::new(2.0, 2.0, 44.0, 42.0);
/// The scalp and the back of the head, wrapped round behind the face.
pub const SCALP: Rect = Rect::new(2.0, 44.0, 20.0, 56.0);
/// The strip of sheet bound round its eyes, the eyes in the middle.
pub const BLIND: Rect = Rect::new(22.0, 44.0, 44.0, 56.0);
/// The front half of the trunk, wrapped round it, dead ahead in the middle.
pub const TRUNK: Rect = Rect::new(2.0, 58.0, 84.0, 126.0);
/// The back half of it, the spine in the middle.
pub const BACK: Rect = Rect::new(46.0, 2.0, 84.0, 56.0);
/// The swollen arm's upper half, wrapped round it, its outside in the
/// middle.
pub const ARM: Rect = Rect::new(86.0, 2.0, 126.0, 15.0);
/// The swollen forearm, wrapped round it, its outside in the middle.
pub const FOREARM: Rect = Rect::new(86.0, 17.0, 126.0, 30.0);
/// The wasted arm, either half of it, wrapped round it.
pub const WASTED: Rect = Rect::new(86.0, 32.0, 96.0, 62.0);
/// The back of the swollen hand, wrapped round it.
pub const HAND: Rect = Rect::new(98.0, 32.0, 112.0, 44.0);
/// The top of a foot, wrapped round it.
pub const FOOT: Rect = Rect::new(114.0, 32.0, 126.0, 46.0);
/// A thigh, wrapped round it, its outside in the middle.
pub const THIGH: Rect = Rect::new(98.0, 46.0, 111.0, 62.0);
/// A shin, wrapped round it, its front in the middle.
pub const SHIN: Rect = Rect::new(113.0, 48.0, 126.0, 70.0);
/// A finger or a toe, laid along it from its root to its nail.
pub const FINGER: Rect = Rect::new(86.0, 64.0, 111.0, 70.0);
/// The winding sheet, laid along a strip of it to its torn end.
pub const CLOTH: Rect = Rect::new(86.0, 72.0, 126.0, 84.0);
/// The elite's rusted irons, wrapped round them.
pub const IRON: Rect = Rect::new(86.0, 86.0, 126.0, 96.0);
/// Bone come through the skin, laid along it.
pub const BONE_END: Rect = Rect::new(86.0, 98.0, 104.0, 106.0);
/// The cord it is laced with, laid along it.
pub const CORD: Rect = Rect::new(106.0, 98.0, 126.0, 102.0);
/// The inside of the mouth, seen from the front.
pub const MAW: Rect = Rect::new(106.0, 104.0, 126.0, 116.0);
/// A tooth, laid along it from its root to its point.
pub const TOOTH: Rect = Rect::new(106.0, 118.0, 126.0, 122.0);
/// The throat blown out like a toad's, wrapped round it.
pub const SAC: Rect = Rect::new(86.0, 108.0, 104.0, 126.0);

// ---------------------------------------------------------------------------
// Where things are on the model.

/// The face patch, laid flat over the head from the front, in the head's
/// own space (from where it joins the neck): half its width, its top and
/// its bottom.
pub const FACE_SPAN: [f32; 3] = [0.064, 0.096, -0.1];
/// The eyes: centre (x either side, y), half width, half height.
pub const EYE: [f32; 4] = [0.023, 0.031, 0.013, 0.009];
/// The upper lip and the lower, between which the mouth hangs open.
pub const LIPS: [f32; 2] = [-0.012, -0.066];
/// The scalp is wrapped round an upright axis through the head: its foot,
/// its top and how far forward it stands (z).
pub const SCALP_AXIS: [f32; 3] = [-0.012, 0.09, -0.06];
/// How far round the scalp patch reaches, in radians: all but the face.
pub const SCALP_SPREAD: f32 = 216.0 * PI / 180.0;
/// Both halves of the trunk are wrapped round the upright through the
/// origin, between these heights.
pub const TRUNK_SPAN: [f32; 2] = [0.255, 0.93];

/// The seam it was sewn up with after it was opened: height, how far round
/// from dead ahead towards its right, and half its gape, both in radians.
/// It is pulled open wherever the cord has given.
pub const SEAM: [[f32; 3]; 8] = [
    [0.3, 0.1, 0.012],
    [0.345, 0.075, 0.07],
    [0.4, 0.03, 0.115],
    [0.46, 0.05, 0.095],
    [0.52, 0.0, 0.034],
    [0.58, 0.02, 0.066],
    [0.64, -0.05, 0.04],
    [0.7, -0.08, 0.0],
];
/// The stitches across it: how high, and whether the cord there still
/// holds.
pub const STITCHES: [(f32, bool); 9] = [
    (0.318, true),
    (0.35, true),
    (0.382, false),
    (0.416, true),
    (0.45, false),
    (0.486, true),
    (0.522, true),
    (0.56, true),
    (0.6, false),
];
/// Where the skin has come off its ribs: how far round (to its left), how
/// high, and half its breadth both ways.
pub const BARED: [f32; 4] = [-0.88, 0.625, 0.4, 0.075];

/// Where the seam is at height `y`: how far round, and half its gape.
pub fn seam_at(y: f32) -> [f32; 2] {
    let last = SEAM.len() - 1;
    if y <= SEAM[0][0] || y >= SEAM[last][0] {
        let end = SEAM[if y <= SEAM[0][0] { 0 } else { last }];
        return [end[1], 0.0];
    }
    let i = SEAM.iter().rposition(|k| k[0] <= y).unwrap_or(0);
    let (a, b) = (SEAM[i], SEAM[i + 1]);
    let f = (y - a[0]) / (b[0] - a[0]);
    [lerp(a[1], b[1], f), lerp(a[2], b[2], f)]
}

// ---------------------------------------------------------------------------
// Shared painting.

/// What is inside it.
const MATTER: [f32; 3] = [0.55, 0.53, 0.16];
/// Blood settled under the skin.
const LIVID: [f32; 3] = [0.2, 0.145, 0.175];
/// Under the skin, where it has come away.
const RAW: [f32; 3] = [0.27, 0.135, 0.1];
/// Skin stretched until it shows what is behind it.
const TIGHT: [f32; 3] = [0.64, 0.655, 0.49];
/// Grave dirt.
const DIRT: [f32; 3] = [0.17, 0.13, 0.09];

/// How far (0 to 1) a point is on one of a net of branching lines.
fn net(x: f32, y: f32, amp: f32, cells: u32, width: f32, seed: u32) -> f32 {
    let (vx, vy) = warp(x, y, amp, seed);
    let off = (fbm(vx, vy, cells, 2, seed + 1) - 0.5).abs();
    1.0 - smoothstep(width * 0.3, width, off)
}

/// Drowned dead skin at (`x`, `y`): grey-green, going to mould and to
/// bruise, marbled with dark veins, and `peel` (0 to 1) of it coming off.
fn drowned(x: f32, y: f32, peel: f32, seed: u32) -> [f32; 3] {
    let (wx, wy) = warp(x, y, 12.0, seed);
    let mut col = mix(
        [0.45, 0.5, 0.4],
        [0.5, 0.48, 0.34],
        smoothstep(0.42, 0.68, fbm(wx, wy, 5, 3, seed + 1)),
    );
    col = mix(
        col,
        [0.2, 0.25, 0.17],
        0.75 * smoothstep(0.5, 0.72, fbm(wx, wy, 6, 3, seed + 2)),
    );
    col = mix(
        col,
        LIVID,
        0.65 * smoothstep(0.55, 0.74, fbm(wx, wy, 5, 3, seed + 3)),
    );
    col = mix(
        col,
        [0.13, 0.14, 0.15],
        0.6 * net(x, y, 18.0, 5, 0.022, seed + 4),
    );
    col = mix(
        col,
        [0.2, 0.16, 0.2],
        0.35 * net(x, y, 9.0, 12, 0.026, seed + 6),
    );
    // Where it is peeling: the sheet's pale lifted edge, and what is under.
    let (px, py) = warp(x, y, 9.0, seed + 8);
    let off = fbm(px, py, 17, 3, seed + 9) - lerp(0.95, 0.585, peel);
    col = mix(col, [0.6, 0.58, 0.44], 0.75 * bump(off, -0.018, 0.03));
    let under = scale(RAW, 0.35 + 0.9 * noise(x, y, 40, seed + 12));
    col = mix(col, under, 0.8 * smoothstep(0.0, 0.025, off));
    let k = 0.94 + 0.3 * (fbm(x, y, 44, 2, seed + 10) - 0.5);
    scale(col, k * pores(x, y, seed + 11, 0.25))
}

/// Streaks run down from `top` (`along` grows downwards), up to `length`
/// long, in lanes `width` wide across.
fn weeping(across: f32, along: f32, top: f32, width: f32, length: f32, seed: u32) -> f32 {
    let lane = (across / width).floor() as i32 as u32;
    if rand(lane, 3, seed) < 0.35 {
        return 0.0;
    }
    let f = (across / width).rem_euclid(1.0);
    let reach = length * (0.3 + 0.7 * rand(lane, 1, seed));
    let thin = 0.16 + 0.26 * rand(lane, 2, seed);
    (1.0 - smoothstep(thin * 0.6, thin, (f - 0.5).abs()))
        * smoothstep(0.0, 0.02 * length, along - top)
        * (1.0 - smoothstep(reach * 0.7, reach, along - top))
}

/// An open sore at `d` (0 its middle, 1 its edge) over `col`: a sunk dark
/// pit with a crust round it, a little dull matter at the bottom.
fn sore_on(col: [f32; 3], d: f32, x: f32, y: f32) -> [f32; 3] {
    let d = d + 0.45 * (noise(x, y, 72, 1250) - 0.5);
    let col = mix(col, LIVID, 0.8 * bump(d, 1.1, 0.7));
    let col = mix(col, [0.15, 0.08, 0.065], 1.0 - smoothstep(0.75, 1.0, d));
    mix(
        col,
        scale(MATTER, 0.62),
        0.8 * (1.0 - smoothstep(0.2, 0.5, d)),
    )
}

/// Round a limb whose outside is in the middle of its patch: the outside
/// lit, the inside in shadow.
fn round(s: f32) -> f32 {
    0.55 + 0.45 * bump(s, 0.5, 0.5) + 0.12 * bump(s, 0.42, 0.12)
}

/// Skin at the elbow of the swollen arm, `at` along it, bruised and folded
/// deep, so that no step shows between the two halves of it.
fn joint(col: [f32; 3], t: f32, at: f32) -> [f32; 3] {
    let near = 1.0 - smoothstep(0.0, 0.34, (t - at).abs());
    scale(mix(col, [0.23, 0.2, 0.19], 0.9 * near), 1.0 - 0.3 * near)
}

// ---------------------------------------------------------------------------
// The painters.

/// The face: hollow under the blindfold, the nose gone, what lips are left
/// drawn back off the teeth; and below the mouth the jaw.
fn face(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let [half, top, bottom] = FACE_SPAN;
    let mx = half * (1.0 - 2.0 * s);
    let my = top + (bottom - top) * t;
    let ax = mx.abs();
    let mut col = drowned(x, y, 0.55, 1200);
    let mut k = 0.7 + 0.42 * smoothstep(0.0, 0.08, my);
    // The skull under it: cheekbones caught by the light over dark hollows.
    k *= 1.0 + 0.4 * bump(ax - 0.4 * (my - 0.01), 0.038, 0.013) * bump(my, 0.012, 0.012);
    let hollow = bump(ax, 0.034, 0.02) * bump(my, -0.008, 0.014);
    k *= 1.0 - 0.55 * hollow;
    // Sockets, for what the blindfold does not cover.
    let [ex, ey, ew, eh] = EYE;
    let d = Vec2f::new((ax - ex) / ew, (my - ey) / eh).length();
    k *= 1.0 - 0.6 * bump(d, 0.8, 1.0);
    // Furrows over the brow.
    k *= 1.0
        - 0.3
            * bump((my * 95.0 + 2.0 * noise(x, y, 8, 1221)).fract(), 0.5, 0.3)
            * smoothstep(0.05, 0.06, my);
    col = scale(col, k);
    // The nose: two ragged holes run together.
    let nose = Vec2f::new(
        ax / (0.0055 + 0.35 * (0.012 - my).clamp(0.0, 0.016)),
        (my - 0.004) / 0.0095,
    );
    let nose = nose.length() + 0.4 * (noise(x, y, 80, 1222) - 0.5);
    col = mix(col, [0.6, 0.57, 0.42], 0.5 * bump(nose, 1.25, 0.25));
    col = mix(col, HOLLOW, 1.0 - smoothstep(0.8, 1.0, nose));
    // The upper lip, black and shrunk back from the gums.
    let [lip, chin] = LIPS;
    col = mix(col, [0.12, 0.07, 0.07], 0.85 * bump(my, lip + 0.002, 0.007));
    // The jaw: raw along its top, foul with what has run out over it.
    if my < lip - 0.004 {
        let run = weeping(mx + 0.2, chin + 0.02 - my, 0.0, 0.007, 0.07, 1230);
        col = mix(col, [0.13, 0.07, 0.055], 0.8 * run);
        col = mix(col, scale(MATTER, 0.55), 0.5 * run * bump(ax, 0.0, 0.02));
        col = mix(col, RAW, 0.8 * smoothstep(chin + 0.004, chin + 0.012, my));
    }
    col
}

/// The scalp and the back of the head: rotted through to the bone in one
/// place, a few last strands of wet hair.
fn scalp(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let mut col = drowned(x, y, 0.7, 1260);
    let hole = Vec2f::new((s - 0.3) / 0.13, (t - 0.32) / 0.2).length()
        + 0.6 * (fbm(x, y, 14, 2, 1270) - 0.5);
    col = mix(col, RAW, bump(hole, 1.0, 0.25));
    col = mix(col, old_bone(x, y, 1271), 1.0 - smoothstep(0.8, 0.95, hole));
    let hair =
        noise2(x, y, 80, 4, 1275) * (1.0 - smoothstep(0.6, 0.95, t + 0.2 * noise(x, y, 16, 1276)));
    col = mix(col, [0.07, 0.06, 0.045], 0.9 * smoothstep(0.5, 0.62, hair));
    scale(col, 0.62 + 0.5 * (1.0 - smoothstep(0.1, 0.95, t)))
}

/// Winding-sheet linen at (`x`, `y`): yellowed, soaked through and dried,
/// woven coarse, `foul` (0 to 1) of it black with rot.
fn linen(x: f32, y: f32, foul: f32, seed: u32) -> [f32; 3] {
    let (wx, wy) = warp(x, y, 10.0, seed);
    let mut col = mix(
        [0.5, 0.47, 0.37],
        [0.27, 0.235, 0.17],
        smoothstep(0.36, 0.62, fbm(wx, wy, 7, 3, seed + 1)),
    );
    col = mix(
        col,
        [0.17, 0.105, 0.075],
        0.7 * smoothstep(0.54, 0.68, fbm(wx, wy, 11, 3, seed + 2)),
    );
    col = mix(col, scale(DIRT, 0.7), foul);
    let weave = (x * TAU / 1.3).cos() * (y * TAU / 1.3).cos();
    scale(col, 1.0 + 0.16 * weave)
}

/// The blindfold, round the head: creased, and soaked through black by what
/// has run from the eyes under it.
fn blind(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let mut col = linen(x, y, 0.1, 1280);
    // As far round as the eyes are: the strip goes all the way.
    let at = (s - 0.5).abs() * TAU;
    let eye = Vec2f::new((at - 0.42) / 0.23, (t - 0.45) / 0.33).length();
    let run = bump(at, 0.44 + 0.06 * (noise(x, y, 20, 1286) - 0.5), 0.13) * smoothstep(0.4, 0.6, t);
    let wet = (1.0 - smoothstep(0.6, 1.1, eye + 0.4 * (noise(x, y, 24, 1287) - 0.5))).max(run);
    col = mix(col, [0.12, 0.055, 0.04], 0.95 * wet);
    let crease = (t * 3.0 * TAU + 5.0 * fbm2(x, y, 4, 2, 2, 1288)).sin();
    scale(
        col,
        (0.9 + 0.2 * crease) * (1.0 - 0.6 * smoothstep(0.38, 0.5, (t - 0.5).abs())),
    )
}

/// The height a point `t` of the way down either half of the trunk is at.
fn height(t: f32) -> f32 {
    let [foot, top] = TRUNK_SPAN;
    top + (foot - top) * t
}

/// The front half of the trunk, from the hump (t = 0) to under the gut.
fn front(s: f32, t: f32, _: f32, _: f32) -> [f32; 3] {
    trunk((0.5 - s) * PI, height(t))
}

/// The back half.
fn back(s: f32, t: f32, _: f32, _: f32) -> [f32; 3] {
    let round = (1.5 - s) * PI;
    trunk(if round > PI { round - TAU } else { round }, height(t))
}

/// The trunk `a` radians round it from dead ahead, towards its right as the
/// model counts it, at height `h`.
fn trunk(a: f32, h: f32) -> [f32; 3] {
    // One stretch of noise round both halves, so that they meet; down the
    // spine, where its ends do, the two sides are blended to the same.
    let (x, y) = (TRUNK.width() / PI * a, 100.0 * h);
    let mirror = -x;
    let aa = a.abs();
    let seam = 0.5 * smoothstep(0.84 * PI, PI, aa);
    let on_gut = bump(h, 0.47, 0.17) * (1.0 - smoothstep(0.9, 1.5, aa));
    let peel = 0.55 - 0.55 * on_gut;
    let mut col = mix(
        drowned(x, y, peel, 1300),
        drowned(mirror, y, peel, 1300),
        seam,
    );
    // Stretched pale and shining either side of the seam, the veins
    // standing dark in it.
    let ragged = 0.3 * (fbm(x, y, 8, 2, 1318) - 0.5);
    let shine = |at: f32, up: f32, w: f32, tall: f32| {
        1.0 - Vec2f::new((a - at) / w, (h - up) / tall).length() + ragged
    };
    let tight = shine(0.5, 0.49, 0.62, 0.15).max(shine(-0.5, 0.47, 0.7, 0.15));
    let vein = net(x, y, 22.0, 6, 0.03, 1310).max(0.7 * net(x, y, 12.0, 14, 0.035, 1312));
    let blotch = smoothstep(0.38, 0.66, fbm(x, y, 11, 3, 1314));
    let pale = 0.85 * smoothstep(0.0, 0.7, tight) * (1.0 - 0.55 * blotch);
    col = mix(col, TIGHT, pale);
    col = mix(col, [0.2, 0.2, 0.22], 0.6 * vein * on_gut);
    // Drawn out in streaks where it has stretched the furthest.
    let drawn = noise2(x + 28.0 * (h - 0.45) * a, y, 40, 5, 1316);
    let mut k = 1.0 + 0.16 * smoothstep(0.45, 0.9, tight);
    k *= 1.0 + 0.45 * on_gut * (drawn - 0.55);
    // The blood settled into the bottom of it, with a tide mark.
    let low = h + 0.2 * (fbm(x, y, 9, 4, 1320) - 0.5) + 0.02 * aa;
    let settled = 1.0 - smoothstep(0.35, 0.41, low);
    col = mix(col, scale(LIVID, 1.5), 0.55 * bump(low, 0.41, 0.04));
    col = mix(col, scale(LIVID, 0.8 + 0.5 * blotch), 0.85 * settled);
    k *= 0.55 + 0.45 * smoothstep(0.27, 0.42, h);
    // Between the breasts and the gut, and under the arms, it is in shade.
    k *= 1.0 - 0.35 * bump(h, 0.66, 0.05) * (1.0 - smoothstep(0.9, 1.3, aa));
    k *= 1.0 - 0.4 * bump(aa, 1.55, 0.4) * bump(h, 0.72, 0.1);
    // The spine up the hump, knob by knob.
    let knob = bump((h * 21.0).fract(), 0.5, 0.42);
    let spine = 1.0 - smoothstep(0.05, 0.16, PI - aa);
    k *= 1.0 + spine * (0.7 * knob - 0.32);
    k *= 1.0 - 0.3 * bump(PI - aa, 0.3, 0.16);
    col = scale(col, k);

    // The skin splitting on the hump and down the flanks.
    for (at, up, tall, lean, seed) in [
        (1.3, 0.5, 0.13, 0.3, 1330),
        (1.62, 0.58, 0.1, -0.2, 1331),
        (-1.7, 0.47, 0.14, -0.3, 1332),
        (2.3, 0.78, 0.1, 0.5, 1333),
        (-2.5, 0.74, 0.12, -0.5, 1334),
    ] {
        let d = (a - at) * 0.22 - lean * (h - up);
        let there = bump(h, up, tall);
        let split = jagged(d, h, 0.0045 * there + 0.001, seed) * smoothstep(0.0, 0.3, there);
        col = mix(col, [0.63, 0.6, 0.43], 0.4 * bump(d, 0.0, 0.02) * there);
        col = mix(col, scale(RAW, 0.75), split);
    }

    // The cut from either shoulder that the long one runs up to.
    let arm = |side: f32| {
        let along = (a * side + 0.08) / 1.0;
        let d = h - 0.695 - 0.115 * along.clamp(0.0, 1.0);
        (d, along)
    };
    let (d, along) = arm(if a > -0.08 { 1.0 } else { -1.0 });
    if along < 1.1 {
        let cut = jagged(d, along * 0.25, 0.0032, 1340);
        let tick =
            bump((along * 6.5).fract(), 0.5, 0.22) * (1.0 - smoothstep(0.012, 0.018, d.abs()));
        col = mix(col, scale(LIVID, 0.9), 0.55 * bump(d, 0.0, 0.026));
        col = mix(col, [0.1, 0.055, 0.045], cut);
        col = mix(col, [0.09, 0.07, 0.05], 0.9 * tick);
    }

    // A few sores where the arm has rubbed the flank raw, and on the hump.
    for (at, up, size) in [
        (0.98, 0.43, 0.02),
        (1.13, 0.465, 0.012),
        (1.08, 0.395, 0.013),
        (1.22, 0.425, 0.009),
        (2.05, 0.83, 0.018),
        (1.85, 0.8, 0.011),
        (-1.35, 0.36, 0.015),
        (-1.2, 0.33, 0.009),
    ] {
        let (dx, dy) = ((a - at) * 0.24, h - up);
        let run = weeping(dx + 0.5, -dy, 0.0, size * 0.6, 0.09, 1345)
            * (1.0 - smoothstep(size * 0.5, size, dx.abs()));
        col = mix(col, [0.16, 0.12, 0.07], 0.7 * run);
        col = sore_on(col, Vec2f::new(dx, dy).length() / size, x, y);
    }

    col = bared(col, a, h, x, y);

    // The dirt it lay in: caked down its back and over the hump.
    let caked = smoothstep(1.7, 2.6, aa) * 0.5 + smoothstep(0.78, 0.9, h) * 0.45;
    let clod = lerp(fbm(x, y, 10, 3, 1350), fbm(mirror, y, 10, 3, 1350), seam);
    col = mix(col, DIRT, 0.9 * caked * smoothstep(0.42, 0.6, clod));

    gash(col, a, h, x, y)
}

/// Where the skin has rotted off its ribs, over `col`: three of them, the
/// dark between, and its torn edge curling back pale.
fn bared(col: [f32; 3], a: f32, h: f32, x: f32, y: f32) -> [f32; 3] {
    let [at, up, wide, tall] = BARED;
    let (dx, dy) = ((a - at) / wide, (h - up) / tall);
    let d = (dx.abs().powf(2.4) + dy.abs().powf(2.4)).powf(1.0 / 2.4)
        + 0.7 * (fbm(x, y, 12, 3, 1360) - 0.5);
    let mut col = mix(col, LIVID, 0.6 * bump(d, 1.15, 0.5));
    col = mix(col, TIGHT, 0.75 * bump(d, 1.06, 0.12));
    // The ribs run down towards the front.
    let rib = ((dy + 0.35 * dx * dx + 0.28 * dx) * 1.55 + 0.5).rem_euclid(1.0) - 0.5;
    let bar = 1.0 - smoothstep(0.2, 0.31, rib.abs());
    let bone = scale(old_bone(x, y, 1361), 0.62 + 0.5 * bump(rib, 0.07, 0.24));
    let inside = mix(
        mix([0.055, 0.03, 0.028], RAW, 0.35 * noise(x, y, 30, 1362)),
        bone,
        bar,
    );
    col = mix(col, inside, 1.0 - smoothstep(0.88, 0.98, d));
    col
}

/// The seam down the gut, over `col`: puckered at every stitch, its lips
/// turned out pale and thin, and between them the wet dark, and what is
/// pushing up through it.
fn gash(col: [f32; 3], a: f32, h: f32, x: f32, y: f32) -> [f32; 3] {
    let [foot, _, _] = SEAM[0];
    let [top, _, _] = SEAM[SEAM.len() - 1];
    let [middle, gape] = seam_at(h);
    let there = smoothstep(foot - 0.025, foot, h) * (1.0 - smoothstep(top - 0.01, top + 0.01, h));
    let ragged = 0.018 * (fbm(x, y, 24, 2, 1370) - 0.5);
    let off = (a - middle).abs();
    // How far outside the lip, in radians: inside it is negative.
    let out = off - gape.max(0.012) + ragged;
    let mut col = mix(col, scale(LIVID, 1.15), 0.7 * there * bump(out, 0.07, 0.13));
    // The skin dragged towards each stitch, and the hole the cord goes in.
    for (i, (at, holds)) in STITCHES.into_iter().enumerate() {
        let dy = h - at + 0.12 * (a - middle) * (i as f32 * 2.4).sin();
        let pull = bump(dy, 0.0, 0.007) * bump(out, 0.05, 0.12);
        col = scale(col, 1.0 - 0.5 * there * pull);
        let hole = Vec2f::new((out - 0.055) * 0.31, dy).length();
        // Where it has torn out it has left a notch down to the edge.
        let size = if holds { 0.0045 } else { 0.0075 };
        col = mix(
            col,
            [0.07, 0.035, 0.03],
            1.0 - smoothstep(size * 0.6, size, hole),
        );
    }
    col = mix(
        col,
        scale(TIGHT, 1.05),
        0.8 * there * bump(out, 0.016, 0.02),
    );
    col = mix(
        col,
        [0.36, 0.14, 0.09],
        there * (1.0 - smoothstep(-0.004, 0.006, out)),
    );
    let deep = off / gape.max(0.012);
    let wet = 1.0 - smoothstep(0.62, 0.9, deep + 0.3 * (noise(x, y, 40, 1371) - 0.5));
    col = mix(col, [0.085, 0.03, 0.026], there * wet);
    // Lobes of it, slick, and the dark in the folds between.
    let (lx, ly) = warp(x, y, 10.0, 1374);
    let lobes = fbm(lx, ly, 30, 2, 1372);
    let bulge = smoothstep(0.4, 0.54, lobes) * (1.0 - smoothstep(0.35, 0.8, deep));
    let matter = scale(MATTER, 0.4 + 0.9 * smoothstep(0.48, 0.72, lobes));
    // A skin of blood over it, in strings.
    let strings = net(x, y, 8.0, 18, 0.05, 1376);
    let matter = mix(matter, [0.2, 0.07, 0.04], 0.8 * strings);
    col = mix(col, matter, there * bulge * smoothstep(0.03, 0.06, gape));
    // And what has run down from the foot of it.
    let run = weeping((a - middle) * 0.3 + 0.5, 0.36 - h, 0.0, 0.011, 0.12, 1373)
        * (1.0 - smoothstep(0.1, 0.22, off));
    let outside = smoothstep(0.0, 0.01, out);
    mix(
        col,
        mix([0.1, 0.045, 0.035], scale(MATTER, 0.6), 0.35),
        0.8 * run * outside,
    )
}

/// The swollen upper arm, from the shoulder (t = 0) to the elbow: tight as
/// a drum on the outside, split where it could give no more.
fn arm(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let mut col = drowned(x, y, 0.35, 1380);
    let tight = bump(s, 0.45, 0.28) * bump(t, 0.4, 0.4);
    let vein = net(x, y, 18.0, 7, 0.035, 1384);
    let blotch = smoothstep(0.35, 0.6, fbm(x, y, 12, 3, 1386));
    col = mix(col, TIGHT, 0.5 * tight * (1.0 - blotch));
    col = mix(
        col,
        LIVID,
        (0.65 * vein).max(0.7 * blotch * smoothstep(0.5, 1.0, t)),
    );
    col = mix(
        col,
        DIRT,
        0.7 * (1.0 - smoothstep(0.0, 0.22, t)) * noise(x, y, 14, 1391),
    );
    col = scale(joint(col, t, 1.0), round(s));
    let d = (s - 0.62) * 0.4 - 0.1 * (t - 0.6);
    let there = bump(t, 0.62, 0.3);
    col = mix(col, [0.6, 0.57, 0.42], 0.6 * bump(d, 0.0, 0.035) * there);
    mix(
        col,
        scale(RAW, 0.8),
        jagged(d, t * 0.25, 0.008 * there + 0.001, 1392) * there.sqrt(),
    )
}

/// The swollen forearm, from the elbow (t = 0) to the wrist, where the
/// blood has settled: near black at the hand, burst open along the outside.
fn forearm(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let mut col = drowned(x, y, 0.4, 1400);
    let line = t + 0.25 * (fbm(x, y, 9, 2, 1411) - 0.5);
    let settled = smoothstep(0.35, 0.6, line + 0.5 * (fbm(x, y, 14, 3, 1414) - 0.5));
    col = mix(col, TIGHT, 0.35 * bump(s, 0.42, 0.25) * bump(t, 0.3, 0.25));
    col = mix(col, LIVID, 0.6 * net(x, y, 18.0, 7, 0.035, 1416));
    col = mix(col, scale(LIVID, 0.85), 0.85 * settled);
    col = scale(joint(col, t, 0.0), round(s));
    let d = (s - 0.5) * 0.45 + 0.09 * (t - 0.5);
    let there = bump(t, 0.5, 0.4);
    let width = 0.03 * there * (0.6 + 0.8 * noise(x, y, 18, 1412));
    col = mix(
        col,
        [0.55, 0.5, 0.37],
        0.7 * bump(d.abs(), width + 0.008, 0.014) * there,
    );
    let open = 1.0 - smoothstep(width * 0.75, width, d.abs());
    // Down to the sinew.
    let sinew = 0.6 + 0.8 * noise2(x, y, 90, 5, 1413);
    mix(col, scale(RAW, sinew), open * smoothstep(0.0, 0.15, there))
}

/// Either half of the wasted arm, from its top (t = 0) down: skin shrunk
/// onto two sticks of bone, cords standing in it, holes worn through at the
/// joints.
fn wasted(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let x = 2.0 * x;
    let mut col = mix(drowned(x, y, 0.5, 1420), [0.36, 0.33, 0.23], 0.45);
    let cord = noise2(x, y, 40, 3, 1431);
    col = scale(col, 0.6 + 0.85 * smoothstep(0.3, 0.7, cord));
    let worn = bump(t, 0.98, 0.14) + 0.7 * (noise(x, y, 26, 1432) - 0.5);
    col = mix(col, RAW, 0.8 * bump(worn, 0.55, 0.2));
    col = mix(col, old_bone(x, y, 1433), smoothstep(0.62, 0.75, worn));
    scale(col, round(s))
}

/// A thigh, from the hip (t = 0) to the knee, foul from what hangs over it.
fn thigh(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let col = mix(drowned(2.5 * x, y, 0.4, 1440), LIVID, 0.6 - 0.35 * t);
    let run = weeping(s, t, 0.0, 0.14, 0.9, 1451);
    let col = mix(col, [0.12, 0.07, 0.05], 0.6 * run);
    scale(col, 0.92 * round(s))
}

/// A shin, from the knee (t = 0) to the ankle: rotted to the bone down the
/// front, filthy at the foot.
fn shin(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let mut col = scale(mix(drowned(2.0 * x, y, 0.5, 1460), LIVID, 0.35), round(s));
    let gap = Vec2f::new((s - 0.52 - 0.15 * (t - 0.5)) / 0.15, (t - 0.45) / 0.46).length()
        + 0.8 * (fbm(x, y, 16, 2, 1471) - 0.5);
    col = mix(col, [0.12, 0.05, 0.04], 1.0 - smoothstep(0.9, 1.1, gap));
    let bone = scale(old_bone(x, y, 1472), 0.5 + 0.35 * bump(s, 0.5, 0.06));
    col = mix(col, bone, 1.0 - smoothstep(0.55, 0.7, gap));
    let dirt = smoothstep(0.55, 1.0, t + 0.4 * (noise(x, y, 24, 1473) - 0.5));
    mix(col, DIRT, 0.8 * dirt)
}

/// The back of the swollen hand, round it: black with settled blood, the
/// skin slipping off it at the knuckles.
fn hand(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let col = mix(drowned(3.0 * x, y, 0.6, 1480), LIVID, 0.6);
    let cords = bump((s * 9.0).fract(), 0.5, 0.4) * bump(s, 0.5, 0.25);
    scale(
        col,
        (0.6 + 0.4 * bump(s, 0.5, 0.45)) * (0.9 + 0.35 * cords * t),
    )
}

/// A finger or a toe from its root (s = 0) to a black split nail.
fn finger(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let col = mix(drowned(x, y, 0.4, 1490), LIVID, 0.3 + 0.35 * s);
    let k = 1.0 - 0.45 * bump(s, 0.42, 0.05) + 0.2 * bump(s, 0.34, 0.06);
    let nail = smoothstep(0.7, 0.74, s) * (1.0 - smoothstep(0.42, 0.5, t));
    let col = mix(scale(col, k), [0.075, 0.06, 0.05], nail);
    scale(col, 0.62 + 0.46 * (1.0 - (2.0 * t - 0.75).powi(2)).max(0.0))
}

/// The top of a foot from its toes (t = 0) to its heel, the cords of it
/// standing, black at the sole.
fn foot(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let top = bump(s, 0.5, 0.34);
    let col = mix(drowned(x, y, 0.6, 1500), LIVID, 0.3);
    let cords = bump((s * 13.0).fract(), 0.5, 0.45) * (1.0 - smoothstep(0.35, 0.8, t));
    let clod = smoothstep(0.4, 0.6, noise(x, y, 20, 1511));
    let col = mix(col, DIRT, (0.9 * (1.0 - top)).max(0.6 * clod));
    scale(col, (0.6 + 0.4 * top) * (0.75 + 0.5 * cords))
}

/// A strip of the winding sheet along it (s), torn at its far end and
/// frayed along both edges.
fn cloth(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let foul = 0.1 + 0.7 * smoothstep(0.45, 1.0, s + 0.3 * (noise(x, y, 18, 1521) - 0.5));
    let col = linen(x, y, foul, 1520);
    let fold = 2.0 * fbm2(x, y, 8, 26, 2, 1525) - 1.0;
    let edge = (t - 0.5).abs() + 0.12 * (noise2(x, y, 90, 4, 1526) - 0.5);
    scale(
        col,
        (0.92 + 0.7 * fold) * (1.0 - 0.65 * smoothstep(0.4, 0.5, edge)),
    )
}

/// Bone standing out through the skin, along it, fouled at its root.
fn bone_end(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let col = mix(
        old_bone(x, y, 1530),
        scale(RAW, 0.8),
        0.8 * bump(s, 0.0, 0.35),
    );
    scale(col, 0.45 + 0.4 * (1.0 - (2.0 * t - 0.7).powi(2)).max(0.0))
}

/// Waxed cord, along it: two strands laid together, stiff with old blood.
fn cord(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let lay = ((s * 9.0 + t * 1.2) * TAU).sin();
    let col = mix([0.4, 0.33, 0.21], [0.15, 0.07, 0.05], noise(x, y, 14, 1540));
    scale(col, 0.75 + 0.35 * lay)
}

/// Down the throat: black, a wet ridge or two at the edge of the light.
fn maw(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let d = Vec2f::new((s - 0.5) * 2.0, (t - 0.45) * 2.0).length();
    let wall = mix(
        [0.2, 0.075, 0.06],
        [0.1, 0.035, 0.03],
        noise(x, y, 28, 1550),
    );
    mix([0.02, 0.012, 0.011], wall, smoothstep(0.55, 1.1, d))
}

/// A tooth from its root (s = 0) to its point: brown at the gum.
fn tooth(s: f32, _: f32, x: f32, y: f32) -> [f32; 3] {
    let col = mix(
        [0.28, 0.2, 0.11],
        [0.62, 0.55, 0.37],
        smoothstep(0.1, 0.6, s),
    );
    scale(col, 0.8 + 0.35 * noise(x, y, 40, 1560))
}

/// The blown-out throat, from under the jaw (t = 0) down: skin so thin that
/// its veins are all there is to it.
fn sac(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let col = mix(
        drowned(x, y, 0.1, 1570),
        TIGHT,
        0.6 * bump(s, 0.5, 0.35) * bump(t, 0.35, 0.4),
    );
    let col = mix(
        col,
        [0.16, 0.08, 0.11],
        0.8 * net(x, y, 14.0, 9, 0.04, 1581),
    );
    scale(col, (0.55 + 0.45 * bump(s, 0.5, 0.45)) * (1.05 - 0.5 * t))
}

/// The bloat's skin.
pub fn bloat_skin() -> Image {
    patchwork(&[
        (FACE, &face),
        (SCALP, &scalp),
        (BLIND, &blind),
        (TRUNK, &front),
        (BACK, &back),
        (ARM, &arm),
        (FOREARM, &forearm),
        (WASTED, &wasted),
        (HAND, &hand),
        (FOOT, &foot),
        (THIGH, &thigh),
        (SHIN, &shin),
        (FINGER, &finger),
        (CLOTH, &cloth),
        (IRON, &rust),
        (BONE_END, &bone_end),
        (CORD, &cord),
        (MAW, &maw),
        (TOOTH, &tooth),
        (SAC, &sac),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Rect; 20] = [
        FACE, SCALP, BLIND, TRUNK, BACK, ARM, FOREARM, WASTED, HAND, FOOT, THIGH, SHIN, FINGER,
        CLOTH, IRON, BONE_END, CORD, MAW, TOOTH, SAC,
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

    #[test]
    fn the_gut_is_pale_over_settled_blood_and_split_down_to_a_sick_yellow() {
        let img = bloat_skin();
        // The mean of the trunk between two heights where `keep` says so,
        // given how far round and how high.
        let mean = |keep: &dyn Fn(f32, f32) -> bool| {
            let (mut sum, mut n) = ([0.0f32; 3], 0.0);
            for py in 0..SIZE {
                for px in 0..SIZE {
                    let Some((s, t)) = TRUNK.inside(px as f32 * UNIT, py as f32 * UNIT) else {
                        continue;
                    };
                    if keep((0.5 - s) * PI, height(t)) {
                        let p = img.get(px, py);
                        for c in 0..3 {
                            sum[c] += f32::from(p[c]) / 255.0;
                        }
                        n += 1.0;
                    }
                }
            }
            sum.map(|c| c / n)
        };
        let value = |c: [f32; 3]| (c[0] + c[1] + c[2]) / 3.0;
        // Green at least as strong as red, blue weakest, never white.
        let tight = mean(&|a, h| (0.3..0.7).contains(&a.abs()) && (0.45..0.52).contains(&h));
        assert!(
            tight[1] > tight[0] - 0.05 && tight[2] < tight[1],
            "{tight:?}"
        );
        assert!((0.35..0.65).contains(&tight[1]), "{tight:?}");
        let low = mean(&|a, h| a.abs() < 1.0 && h < 0.34);
        assert!(value(low) < 0.45 * value(tight), "{low:?} {tight:?}");
        // Down the open seam it is darker than either lip, and there is
        // yellow in it.
        let within = |a: f32, h: f32, k: f32| (a - seam_at(h)[0]).abs() < k * seam_at(h)[1];
        let open = |h: f32| (0.36..0.47).contains(&h);
        let gash = mean(&|a, h| open(h) && within(a, h, 0.9));
        assert!(value(gash) < 0.6 * value(tight), "{gash:?}");
        let deep = mean(&|a, h| open(h) && within(a, h, 0.4));
        assert!(deep[1] > 1.6 * deep[2], "{deep:?}");
    }
}
