//! The bloat's skin: one picture, cut into patches that the model lays over
//! its parts. As for the ghoul, each patch's rectangle is a constant here,
//! shared with the model, and so is the span of the model that a patch laid
//! flat covers.
//!
//! The ghoul's dead grey-green, gone further: drawn shiny and tight over the
//! gas inside, marbled with dark veins, livid where the blood has settled
//! low in the belly and the legs, weeping from sores. Its one accent is the
//! dull yellow of those sores and of what is about to come out.

use super::{
    skeleton::{HOLLOW, Vec2f, bump, jagged, patchwork, pores, rust},
    *,
};

// ---------------------------------------------------------------------------
// The patches.

/// The head from the front: eyes swollen to slits, jowls, slack lips.
pub const FACE: Rect = Rect::new(2.0, 2.0, 44.0, 44.0);
/// The scalp and the back of the head, wrapped round behind the face.
pub const SCALP: Rect = Rect::new(46.0, 2.0, 84.0, 34.0);
/// The trunk, wrapped all the way round it, the seam down the spine.
pub const TRUNK: Rect = Rect::new(2.0, 46.0, 84.0, 126.0);
/// An upper arm, wrapped round it, its outside in the middle.
pub const ARM: Rect = Rect::new(86.0, 2.0, 104.0, 44.0);
/// A forearm, wrapped round it, its outside in the middle.
pub const FOREARM: Rect = Rect::new(106.0, 2.0, 126.0, 44.0);
/// A thigh, wrapped round it, its outside in the middle.
pub const THIGH: Rect = Rect::new(86.0, 46.0, 104.0, 74.0);
/// A shin, wrapped round it, its front in the middle.
pub const SHIN: Rect = Rect::new(106.0, 46.0, 126.0, 74.0);
/// The winding sheet at its hips: each strip takes its own slice, top to
/// hem.
pub const CLOTH: Rect = Rect::new(86.0, 76.0, 126.0, 98.0);
/// The elite's rusted irons, wrapped round them.
pub const IRON: Rect = Rect::new(86.0, 100.0, 108.0, 126.0);
/// The back of a hand, wrapped round it.
pub const HAND: Rect = Rect::new(110.0, 100.0, 126.0, 112.0);
/// The top of a foot, wrapped round it.
pub const FOOT: Rect = Rect::new(110.0, 114.0, 126.0, 126.0);
/// The tongue, laid along it from its root.
pub const TONGUE: Rect = Rect::new(46.0, 36.0, 64.0, 44.0);
/// A sore from above, its head in the middle.
pub const SORE: Rect = Rect::new(66.0, 36.0, 74.0, 44.0);
/// A finger, laid along it from its root to its nail.
pub const FINGER: Rect = Rect::new(76.0, 36.0, 84.0, 44.0);

// ---------------------------------------------------------------------------
// Where things are on the model.

/// The face patch, laid flat over the head from the front: half its width,
/// its top and its bottom.
pub const FACE_SPAN: [f32; 3] = [0.078, 0.952, 0.768];
/// The eyes: centre (x either side, y), half width, half height.
pub const EYE: [f32; 4] = [0.028, 0.872, 0.0145, 0.0075];
/// The mouth: its middle's height, half its width, half its height.
pub const MOUTH: [f32; 3] = [0.815, 0.03, 0.011];
/// The scalp is wrapped round an upright axis through the head: its foot,
/// its top and how far forward it stands (z).
pub const SCALP_AXIS: [f32; 3] = [0.775, 0.948, -0.055];
/// How far round the scalp patch reaches, in radians: all but the face.
pub const SCALP_SPREAD: f32 = 216.0 * std::f32::consts::PI / 180.0;
/// The trunk is wrapped round its own axis, which runs from the hips (0) to
/// the base of the neck (1); the patch spans this much of it.
pub const TRUNK_SPAN: [f32; 2] = [-0.04, 1.03];

// ---------------------------------------------------------------------------
// Shared painting.

/// What weeps from the sores and stains what is under them.
const MATTER: [f32; 3] = [0.5, 0.49, 0.25];
/// Blood settled under the skin.
const LIVID: [f32; 3] = [0.33, 0.24, 0.29];

/// Swollen dead skin at (`x`, `y`): pale grey-green, sallow and mouldy in
/// places, marbled with a net of dark veins.
fn swollen_skin(x: f32, y: f32, seed: u32) -> [f32; 3] {
    let (wx, wy) = warp(x, y, 12.0, seed);
    let mut col = mix(
        [0.47, 0.53, 0.44],
        [0.45, 0.46, 0.35],
        smoothstep(0.42, 0.7, fbm(wx, wy, 4, 3, seed + 1)),
    );
    col = mix(
        col,
        LIVID,
        0.55 * smoothstep(0.55, 0.78, fbm(wx, wy, 6, 3, seed + 2)),
    );
    col = mix(
        col,
        [0.27, 0.35, 0.24],
        0.7 * smoothstep(0.5, 0.74, fbm(wx, wy, 5, 3, seed + 3)),
    );
    // The marbling: broad veins branching, and finer ones between.
    let net = |amp: f32, cells: u32, width: f32, seed: u32| {
        let (vx, vy) = warp(x, y, amp, seed);
        1.0 - smoothstep(
            width * 0.3,
            width,
            (fbm(vx, vy, cells, 2, seed + 1) - 0.5).abs(),
        )
    };
    col = mix(col, [0.2, 0.22, 0.2], 0.55 * net(16.0, 5, 0.026, seed + 4));
    col = mix(col, [0.25, 0.22, 0.27], 0.3 * net(9.0, 11, 0.03, seed + 6));
    // Old dirt.
    col = mix(
        col,
        [0.3, 0.23, 0.16],
        0.65 * smoothstep(0.52, 0.76, fbm(wx, wy, 12, 3, seed + 8)),
    );
    let k = 0.94 + 0.2 * (fbm(x, y, 48, 2, seed + 9) - 0.5);
    scale(col, k * pores(x, y, seed + 10, 0.18))
}

/// Streaks run down from `top` (`along` grows downwards), up to `length`
/// long, in lanes `width` wide across.
fn weeping(across: f32, along: f32, top: f32, width: f32, length: f32, seed: u32) -> f32 {
    let lane = (across / width).floor() as i32 as u32;
    if rand(lane, 3, seed) < 0.4 {
        return 0.0;
    }
    let f = (across / width).fract().abs();
    let reach = length * (0.3 + 0.7 * rand(lane, 1, seed));
    let thin = 0.14 + 0.24 * rand(lane, 2, seed);
    (1.0 - smoothstep(thin * 0.6, thin, (f - 0.5).abs()))
        * smoothstep(0.0, 0.02 * length, along - top)
        * (1.0 - smoothstep(reach * 0.7, reach, along - top))
}

/// An open sore at `d` (0 its middle, 1 its edge): dull yellow in a raw,
/// livid rim, over `col`.
fn sore_on(col: [f32; 3], d: f32, x: f32, y: f32) -> [f32; 3] {
    let d = d + 0.3 * (noise(x, y, 64, 1250) - 0.5);
    let col = mix(col, LIVID, 0.8 * bump(d, 1.1, 0.6));
    let col = mix(col, [0.34, 0.18, 0.15], 1.0 - smoothstep(0.85, 1.0, d));
    mix(col, MATTER, 1.0 - smoothstep(0.45, 0.65, d))
}

/// Round a limb whose outside is in the middle of its patch: the outside
/// lit and shiny, the inside in shadow.
fn round(s: f32) -> f32 {
    0.62 + 0.38 * bump(s, 0.5, 0.5) + 0.1 * bump(s, 0.42, 0.1)
}

/// The deep crease where a swollen limb is pinched at a joint, `at` along
/// it.
fn pinch(t: f32, at: f32) -> f32 {
    1.0 - 0.5 * bump(t, at, 0.045) + 0.1 * bump(t, at + 0.09, 0.05) + 0.1 * bump(t, at - 0.09, 0.05)
}

// ---------------------------------------------------------------------------
// The painters.

/// The face, blown up until there is hardly one left: the eyes slits
/// between swollen lids, the nose a pinch, slack dark lips hanging open,
/// heavy jowls.
fn face(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let [half, top, bottom] = FACE_SPAN;
    let mx = half * (1.0 - 2.0 * s);
    let my = top + (bottom - top) * t;
    let ax = mx.abs();
    let mut col = swollen_skin(x, y, 1200);
    let mut k = 0.78 + 0.3 * smoothstep(0.79, 0.92, my);
    // Lids: a fat lit fold above each eye and a bag below, creased round.
    let [ex, ey, ew, eh] = EYE;
    let lid = |cy: f32| 1.0 - Vec2f::new((ax - ex) / (ew * 1.35), (my - cy) / (eh * 1.6)).length();
    k *= 1.0 + 0.32 * lid(ey + eh * 2.0).max(0.0) + 0.26 * lid(ey - eh * 2.0).max(0.0);
    let d = Vec2f::new((ax - ex) / ew, (my - ey) / eh).length();
    col = mix(col, LIVID, 0.75 * bump(d, 1.3, 1.1));
    k *= 1.0 - 0.25 * bump(d, 2.9, 0.6);
    let slit = 1.0 - smoothstep(0.7, 1.0, d);
    let eye = mix(HOLLOW, [0.5, 0.48, 0.36], 1.0 - smoothstep(0.1, 0.4, d));
    // The nose: two dark holes pressed flat, a lit bridge.
    k *= 1.0 + 0.14 * bump(ax, 0.0, 0.01) * bump(my, 0.853, 0.02);
    let nostril = Vec2f::new((ax - 0.007) / 0.0042, (my - 0.841) / 0.0035).length();
    // Jowls: lit where they bulge, folded under.
    k *= 1.0 + 0.16 * bump(ax, 0.05, 0.02) * bump(my, 0.812, 0.02);
    k *= 1.0 - 0.4 * bump(ax - 0.4 * (0.84 - my), 0.031, 0.006) * bump(my, 0.822, 0.025);
    // The mouth, hanging open and dark, its lips blue-black.
    let [my0, mw, mh] = MOUTH;
    let sag = my - my0 + 0.006 * (ax / mw).powi(2);
    let m = Vec2f::new(ax / mw, sag / mh).length();
    col = mix(col, [0.2, 0.15, 0.17], bump(m, 1.1, 0.35));
    col = scale(col, k);
    col = mix(col, eye, slit);
    col = mix(col, HOLLOW, 1.0 - smoothstep(0.7, 1.0, nostril));
    col = mix(
        col,
        mix([0.2, 0.06, 0.06], HOLLOW, 1.0 - smoothstep(0.3, 0.9, m)),
        1.0 - smoothstep(0.88, 1.0, m),
    );
    // What has run out of it, down the chin.
    let run =
        weeping(mx + 0.2, my0 - my, 0.004, 0.009, 0.05, 1230) * (1.0 - smoothstep(0.02, 0.03, ax));
    col = mix(col, scale(MATTER, 0.6), 0.75 * run);
    col
}

/// The scalp and the back of the head: a few last strands of wet hair over
/// marbled skin, rolls of the neck below.
fn scalp(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let mut col = swollen_skin(x, y, 1260);
    let k = 0.72 + 0.4 * (1.0 - smoothstep(0.1, 0.9, t));
    let hair =
        noise2(x, y, 90, 5, 1275) * (1.0 - smoothstep(0.35, 0.75, t + 0.2 * noise(x, y, 16, 1276)));
    col = mix(col, [0.12, 0.1, 0.08], 0.85 * smoothstep(0.45, 0.62, hair));
    let rolls = 1.0 - 0.45 * bump(t, 0.72, 0.05) - 0.45 * bump(t, 0.88, 0.04);
    scale(col, k * rolls * (0.9 + 0.1 * bump(s, 0.5, 0.4)))
}

/// The trunk, round it (s, the belly in the middle, the spine at both
/// edges) from the neck (t = 0) to the hips: slack breasts over a belly
/// blown tight and shining, a dark line down it to a navel turned out,
/// stretched splits and sores weeping down it, livid and grimed below.
fn trunk(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let [foot, top] = TRUNK_SPAN;
    let u = foot + (top - foot) * (1.0 - t);
    let a = (s - 0.5) * TAU;
    let aa = a.abs();
    // The noise wraps with the picture, not with the patch: near the seam
    // down the back the two sides are blended to the same.
    let seam = 0.5 * smoothstep(0.42, 0.5, (s - 0.5).abs());
    let mirror = TRUNK.x0 + TRUNK.x1 - x;
    let mut col = mix(
        swollen_skin(x, y, 1300),
        swollen_skin(mirror, y, 1300),
        seam,
    );
    // The blood settled low.
    let low = 1.0 - smoothstep(0.08, 0.42, u + 0.1 * (noise(x, y, 8, 1320) - 0.5));
    col = mix(col, LIVID, 0.6 * low);
    // Drawn tight: a broad shine high on the belly, dark underneath.
    let mut k = 0.74 + 0.28 * smoothstep(0.1, 0.55, u);
    let shine = 1.0 - Vec2f::new(a / 0.95, (u - 0.54) / 0.2).length();
    k *= 1.0 + 0.2 * smoothstep(0.0, 1.0, shine.max(0.0));
    // Slack breasts folded over the top of the belly, the armpits.
    let breast = Vec2f::new((aa - 0.48) / 0.42, (u - 0.8) / 0.085).length();
    k *= 1.0 + 0.14 * (1.0 - smoothstep(0.2, 0.9, breast));
    k *= 1.0 - 0.45 * bump(breast, 1.05, 0.2) * (1.0 - smoothstep(0.79, 0.83, u));
    let teat = Vec2f::new((aa - 0.5) * 0.17, (u - 0.775) * 0.44).length();
    col = mix(
        col,
        [0.27, 0.19, 0.19],
        1.0 - smoothstep(0.008, 0.013, teat),
    );
    k *= 1.0 - 0.4 * bump(aa, 1.6, 0.35) * bump(u, 0.86, 0.1);
    // The dark line down the belly, the navel turned out.
    let on_belly = smoothstep(0.1, 0.2, u) * (1.0 - smoothstep(0.64, 0.7, u));
    k *= 1.0 - 0.18 * bump(aa, 0.0, 0.05) * on_belly;
    let navel = Vec2f::new(a * 0.24, (u - 0.36) * 0.44).length();
    k *= 1.0 - 0.45 * bump(navel, 0.017, 0.007) + 0.2 * (1.0 - smoothstep(0.0, 0.012, navel));
    // Folds of fat at the back, and the spine sunk between them.
    let back = smoothstep(1.9, 2.5, aa);
    for fold in [0.34, 0.52, 0.7] {
        k *= 1.0 - 0.32 * back * bump(u + 0.05 * (aa - 2.4), fold, 0.035);
    }
    k *= 1.0 - 0.25 * bump(aa, std::f32::consts::PI, 0.25);
    col = scale(col, k);
    // Skin split by the stretching: red-brown tears running up the flanks.
    for (at, seed) in [(-1.05, 1330), (-0.72, 1331), (0.9, 1332), (1.22, 1333)] {
        let split =
            jagged((a - at) * 0.24 - 0.1 * (u - 0.4), u * 0.44, 0.0035, seed) * bump(u, 0.4, 0.17);
        col = mix(col, [0.32, 0.12, 0.11], 0.85 * split);
    }
    // Sores, and what has wept from them.
    for (i, (at, up, size)) in [
        (0.62, 0.56, 0.028),
        (-0.42, 0.42, 0.022),
        (-1.3, 0.63, 0.024),
        (1.7, 0.42, 0.026),
        (-2.3, 0.58, 0.026),
        (2.6, 0.72, 0.022),
    ]
    .into_iter()
    .enumerate()
    {
        let (dx, dy) = ((a - at) * 0.23, (u - up) * 0.44);
        let run = weeping(dx + 0.5, -dy, 0.0, size * 0.55, 0.17, 1340 + i as u32)
            * (1.0 - smoothstep(size * 0.6, size, dx.abs()));
        col = mix(col, scale(MATTER, 0.62), 0.65 * run);
        col = sore_on(col, Vec2f::new(dx, dy).length() / size, x, y);
    }
    // Grime round the hips.
    mix(col, UMBER, 0.45 * (1.0 - smoothstep(0.0, 0.15, u)))
}

/// An upper arm, from the shoulder (t = 0) to the elbow.
fn arm(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let col = swollen_skin(x, y, 1360);
    let col = sore_on(
        col,
        Vec2f::new((s - 0.6) / 0.16, (t - 0.42) / 0.08).length(),
        x,
        y,
    );
    scale(col, round(s) * pinch(t, 0.9))
}

/// A forearm, from the elbow (t = 0) to the wrist, pinched there: livid
/// towards the hand.
fn forearm(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let col = swollen_skin(x, y, 1380);
    let col = mix(col, LIVID, 0.6 * smoothstep(0.45, 1.0, t));
    scale(col, round(s) * pinch(t, 0.08) * pinch(t, 0.94))
}

/// A thigh, from the hip (t = 0) to the knee.
fn thigh(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let col = swollen_skin(x, y, 1400);
    let col = mix(col, LIVID, 0.35 + 0.25 * t);
    scale(col, 0.92 * round(s) * pinch(t, 0.9))
}

/// A shin, from the knee (t = 0) to the ankle: dark with settled blood, the
/// dirt of the floor on it.
fn shin(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let col = swollen_skin(x, y, 1420);
    let col = mix(col, LIVID, 0.5 + 0.25 * t);
    let dirt = smoothstep(0.4, 1.0, t) * smoothstep(0.35, 0.65, noise(x, y, 24, 1431));
    let col = mix(col, scale(UMBER, 0.9), 0.75 * dirt);
    scale(col, round(s) * pinch(t, 0.08))
}

/// The back of a hand, round it: puffed, knuckles only dimples.
fn hand(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let col = mix(swollen_skin(x, y, 1440), LIVID, 0.55);
    let dimple = bump((s * 12.0).fract(), 0.5, 0.35) * bump(t, 0.16, 0.12) * bump(s, 0.5, 0.25);
    scale(
        col,
        (0.55 + 0.4 * bump(s, 0.5, 0.4)) * (1.0 - 0.35 * dimple),
    )
}

/// A finger from its root (s = 0) to a black nail.
fn finger(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let col = mix(swollen_skin(x, y, 1450), LIVID, 0.55 + 0.2 * s);
    let col = mix(col, [0.12, 0.1, 0.08], smoothstep(0.78, 0.84, s));
    scale(col, 0.62 + 0.36 * (1.0 - (2.0 * t - 1.0).powi(2)))
}

/// The top of a foot from its toes (t = 0) to its heel, filthy at the sole.
fn foot(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let top = bump(s, 0.5, 0.32);
    let col = mix(swollen_skin(x, y, 1460), LIVID, 0.6);
    let col = mix(col, scale(UMBER, 0.75), 0.85 * (1.0 - top));
    let toes = bump((s * 14.0).fract(), 0.0, 0.2) * (1.0 - smoothstep(0.12, 0.25, t));
    scale(col, (0.6 + 0.35 * top) * (1.0 - 0.5 * toes))
}

/// The tongue from its root (s = 0) to its tip: swollen, blue-black.
fn tongue(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let col = mix([0.2, 0.1, 0.12], [0.3, 0.2, 0.25], s);
    let furrow = 1.0 - 0.35 * bump(t, 0.5, 0.08);
    scale(col, furrow * (0.85 + 0.3 * noise(x, y, 48, 1470)))
}

/// A sore from above: a yellow head stretched thin on a raw, livid base.
fn sore(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let d = Vec2f::new(s - 0.5, t - 0.5).length() * 2.0;
    let head = mix(
        scale(MATTER, 1.25),
        [0.42, 0.24, 0.16],
        smoothstep(0.2, 0.65, d),
    );
    let col = mix(head, scale(LIVID, 1.15), smoothstep(0.6, 0.95, d));
    scale(col, 0.9 + 0.2 * noise(x, y, 64, 1480))
}

/// A strip of the winding sheet it was buried in, top (t = 0) to hem:
/// yellowed linen, soaked through and rotted at the edge.
fn cloth(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let (wx, wy) = warp(x, y, 10.0, 1490);
    let mut col = mix(
        [0.38, 0.34, 0.25],
        [0.22, 0.19, 0.13],
        smoothstep(0.38, 0.68, fbm(wx, wy, 6, 3, 1491)),
    );
    col = mix(
        col,
        scale(MATTER, 0.55),
        0.6 * smoothstep(0.5, 0.75, fbm(wx, wy, 5, 3, 1492)),
    );
    col = mix(col, scale(UMBER, 0.8), 0.7 * smoothstep(0.35, 1.0, t));
    let fold = (s * 5.0 * TAU + 3.0 * fbm2(x, y, 3, 1, 2, 1493)).sin();
    let weave = (x * TAU / 1.2).cos() * (y * TAU / 1.2).cos();
    let threads = noise2(x, y, 96, 2, 1494);
    let hem = 1.0 - 0.6 * smoothstep(0.75, 1.0, t) * smoothstep(0.35, 0.65, threads);
    scale(col, (0.85 + 0.22 * fold) * (1.0 + 0.1 * weave) * hem)
}

/// The bloat's skin.
pub fn bloat_skin() -> Image {
    patchwork(&[
        (FACE, &face),
        (SCALP, &scalp),
        (TRUNK, &trunk),
        (ARM, &arm),
        (FOREARM, &forearm),
        (THIGH, &thigh),
        (SHIN, &shin),
        (CLOTH, &cloth),
        (IRON, &rust),
        (HAND, &hand),
        (FOOT, &foot),
        (TONGUE, &tongue),
        (SORE, &sore),
        (FINGER, &finger),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Rect; 14] = [
        FACE, SCALP, TRUNK, ARM, FOREARM, THIGH, SHIN, CLOTH, IRON, HAND, FOOT, TONGUE, SORE,
        FINGER,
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
    fn swollen_skin_is_grey_green_and_a_sore_is_yellow() {
        let img = bloat_skin();
        let mean = |r: Rect, keep: &dyn Fn(f32, f32) -> bool| {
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
            sum.map(|c| c / n)
        };
        // High on the belly: green at least as strong as red, blue weakest,
        // mid-dark and never white.
        let skin = mean(TRUNK, &|s, t| (s - 0.5).abs() < 0.2 && t > 0.3 && t < 0.6);
        assert!(skin[1] >= skin[0] - 0.02 && skin[2] < skin[1], "{skin:?}");
        assert!(skin[1] > 0.25 && skin[1] < 0.65, "{skin:?}");
        // The blood has settled: the shins are darker and less green.
        let shin = mean(SHIN, &|_, _| true);
        assert!(shin[1] < skin[1] && shin[1] - shin[0] < skin[1] - skin[0]);
        // The head of a sore is yellow.
        let sore = mean(SORE, &|s, t| (s - 0.5).hypot(t - 0.5) < 0.15);
        assert!(
            sore[0] > 1.5 * sore[2] && sore[1] > 1.5 * sore[2],
            "{sore:?}"
        );
    }
}
