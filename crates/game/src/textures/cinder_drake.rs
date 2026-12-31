//! The cinder drake's skin: one picture, cut into patches that the model
//! lays over its parts. As for the imp, each patch's rectangle is a constant
//! here, shared with the model, and so are the lines the cracks in its hide
//! follow: the painter burns their edges and the model lays what glows in
//! them along the same lines.
//!
//! The hide is scale burnt to cinder: black plates with ash grey on their
//! edges, cracked apart as a lava flow is when its crust has set. One side of
//! the skull has gone down to the bone. The wings are old hide scraped thin,
//! dark red-brown with the light behind it, veined, scorched black towards
//! their edges and holed right through: where a hole is the picture's alpha
//! is nothing, and nothing is drawn.

use super::{
    skeleton::{HOLLOW, Vec2f, bump, jagged, old_bone, patchwork, pores, rust},
    *,
};

// ---------------------------------------------------------------------------
// The patches. Along a body the top of its patch is its first ring.

/// The skull, wrapped round it with its crown in the middle: the nape at the
/// top, the nose at the bottom, its right side on the left.
pub const SKULL: Rect = Rect::new(2.0, 2.0, 46.0, 60.0);
/// The jaw, wrapped round it with its underside in the middle, hinge at the
/// top.
pub const JAW: Rect = Rect::new(48.0, 2.0, 68.0, 40.0);
/// The back of the throat, seen down the mouth.
pub const MOUTH: Rect = Rect::new(48.0, 42.0, 68.0, 60.0);
/// The trunk, wrapped round it with its belly in the middle and its spine at
/// both edges, the hips at the top.
pub const TORSO: Rect = Rect::new(2.0, 62.0, 54.0, 126.0);
/// A length of the neck, the throat in the middle.
pub const NECK: Rect = Rect::new(56.0, 62.0, 82.0, 94.0);
/// A length of the tail, the top of it in the middle.
pub const TAIL: Rect = Rect::new(56.0, 96.0, 82.0, 126.0);
/// Two sheets of wing skin between one finger and the next: laid along them,
/// the wrist at the left, a finger along the top and another along the foot.
pub const WEBS: [Rect; 2] = [
    Rect::new(70.0, 2.0, 126.0, 30.0),
    Rect::new(70.0, 32.0, 126.0, 60.0),
];
/// The sheet under the arm, the same way: the shoulder along its top and the
/// flank along its foot.
pub const FLANK_WEB: Rect = Rect::new(84.0, 62.0, 126.0, 90.0);
/// The hide of a limb, wrapped round it, its outside in the middle.
pub const HIDE: Rect = Rect::new(84.0, 92.0, 102.0, 126.0);
/// A wing finger's bone, laid along it from the wrist.
pub const FINGER: Rect = Rect::new(104.0, 92.0, 126.0, 97.0);
/// A horn or a shard of crust, laid along it from its root.
pub const HORN: Rect = Rect::new(104.0, 99.0, 126.0, 106.0);
/// A tooth or a claw, laid along it from its root.
pub const CLAW: Rect = Rect::new(104.0, 108.0, 126.0, 112.0);
/// A toe, laid along it from its root.
pub const TOE: Rect = Rect::new(104.0, 114.0, 126.0, 118.0);
/// Rusted iron.
pub const IRON: Rect = Rect::new(104.0, 120.0, 114.0, 126.0);
/// The harpoon's shaft, along it.
pub const WOOD: Rect = Rect::new(116.0, 120.0, 126.0, 126.0);

// ---------------------------------------------------------------------------
// Where the cracks are.

/// A crack in the hide: the line it follows, corner by corner, as degrees
/// round from the middle of its patch and how far down it.
pub type Split = &'static [[f32; 2]];

/// The cracks in the trunk: down its keel, and up between its ribs on either
/// side, no two alike. Its right is over 0.
pub const TORSO_SPLITS: [Split; 8] = [
    &[
        [-7.0, 0.95],
        [11.0, 0.89],
        [-3.0, 0.84],
        [13.0, 0.76],
        [-11.0, 0.7],
        [-2.0, 0.6],
    ],
    // Its right side: two that run on into one another, and a short one.
    &[[11.0, 0.89], [34.0, 0.875], [52.0, 0.9], [70.0, 0.87]],
    &[
        [13.0, 0.76],
        [38.0, 0.79],
        [55.0, 0.765],
        [83.0, 0.81],
        [106.0, 0.785],
    ],
    &[[48.0, 0.655], [66.0, 0.69], [94.0, 0.7]],
    // Its left.
    &[[-3.0, 0.84], [-28.0, 0.81], [-47.0, 0.84], [-88.0, 0.835]],
    &[
        [-11.0, 0.7],
        [-30.0, 0.73],
        [-52.0, 0.705],
        [-70.0, 0.74],
        [-101.0, 0.73],
    ],
    &[[-58.0, 0.61], [-82.0, 0.635]],
    // Over the belly.
    &[[-26.0, 0.47], [-6.0, 0.51], [16.0, 0.465], [30.0, 0.5]],
];

/// The cracks in the two lengths of the neck: across the throat between its
/// plates, and one torn right down it.
pub const NECK_SPLITS: [&[Split]; 2] = [
    &[
        &[
            [8.0, 0.3],
            [-10.0, 0.42],
            [7.0, 0.55],
            [-8.0, 0.67],
            [4.0, 0.8],
        ],
        &[[-58.0, 0.44], [-34.0, 0.4], [-10.0, 0.42]],
        &[[7.0, 0.55], [32.0, 0.52], [60.0, 0.57]],
        &[[-52.0, 0.7], [-28.0, 0.66], [-8.0, 0.67]],
    ],
    &[
        &[
            [-6.0, 0.26],
            [9.0, 0.38],
            [-9.0, 0.5],
            [6.0, 0.62],
            [-3.0, 0.76],
        ],
        &[[9.0, 0.38], [36.0, 0.35], [62.0, 0.4]],
        &[[-9.0, 0.5], [-34.0, 0.47], [-60.0, 0.52]],
        &[[6.0, 0.62], [30.0, 0.6], [54.0, 0.65]],
    ],
];

/// The eye: degrees round from the crown, how far down the skull, half its
/// length and half its height in tiles.
pub const EYE: [f32; 4] = [62.0, 0.36, 0.0185, 0.0095];

// ---------------------------------------------------------------------------
// Shared painting.

const CHAR: [f32; 3] = [0.135, 0.122, 0.112];
const CINDER: [f32; 3] = [0.245, 0.225, 0.205];
const DUST: [f32; 3] = [0.47, 0.45, 0.415];
const SEARED: [f32; 3] = [0.27, 0.165, 0.115];
/// What shows down in a crack: hot, but not by much.
const EMBERS: [f32; 3] = [0.7, 0.27, 0.08];
const DULL: [f32; 3] = [0.33, 0.1, 0.04];

/// Burnt scale at (`x`, `y`), in small plates about `S / cells` across:
/// each its own black, crusted and pitted, ash caught along its edges. The
/// crust over them has split here and there into big flakes as it cooled.
fn scales(x: f32, y: f32, cells: u32, seed: u32) -> [f32; 3] {
    let (wx, wy) = warp(x, y, 2.2, seed);
    let plate = world::worley(wx, wy, cells, seed + 1);
    let gap = (plate.f2 - plate.f1) * cells as f32 / S;
    let own = (plate.id % 97) as f32 / 96.0;
    // Where the crust is thick the plates are lost under it.
    let crust = smoothstep(0.44, 0.62, fbm(x, y, 7, 3, seed + 7));
    let mut col = mix(
        CHAR,
        CINDER,
        0.45 * own + 0.8 * smoothstep(0.36, 0.7, fbm(wx, wy, 9, 3, seed + 2)),
    );
    // Seared brown, where it is hide still.
    col = mix(
        col,
        SEARED,
        0.6 * smoothstep(0.5, 0.74, fbm(wx, wy, 5, 3, seed + 3)),
    );
    // Ash lies along the edges, thick in places and in others none.
    let ash = smoothstep(0.36, 0.64, fbm(x, y, 8, 3, seed + 4));
    let lip = smoothstep(0.08, 0.22, gap) * (1.0 - smoothstep(0.28, 0.7, gap));
    col = mix(col, DUST, lip * (0.12 + 0.5 * ash) * (1.0 - 0.7 * crust));
    let domed = 0.78 + 0.34 * smoothstep(0.05, 0.7, gap) * (0.6 + 0.6 * own);
    let lumps = 0.62 + 0.8 * fbm(x, y, 26, 3, seed + 8);
    let grit = 0.92 + 0.42 * (fbm(x, y, 46, 2, seed + 5) - 0.5);
    let col = scale(
        col,
        lerp(domed, lumps, crust) * grit * pores(x, y, seed + 6, 0.35),
    );
    let col = mix(
        col,
        scale(HOLLOW, 0.62),
        (1.0 - 0.8 * crust) * (1.0 - smoothstep(0.02, 0.13, gap)),
    );
    let (fx, fy) = warp(x, y, 6.0, seed + 9);
    let flake = world::worley(fx, fy, (cells / 4).max(5), seed + 10);
    let torn = flake.f2 - flake.f1;
    let open = smoothstep(0.42, 0.58, fbm(x, y, 6, 2, seed + 11));
    let col = mix(col, DUST, 0.45 * open * bump(torn, 0.75, 0.4));
    mix(
        col,
        scale(HOLLOW, 0.5),
        open * (1.0 - smoothstep(0.2, 0.5, torn)),
    )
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

/// `col` with a crack `off` tiles away: embers down in it, black burnt lips,
/// and ash blown up round them.
fn split_on(col: [f32; 3], off: f32, x: f32, y: f32) -> [f32; 3] {
    let d = (off + 0.004 * (noise(x, y, 48, 5090) - 0.5)) / 0.0105;
    let col = mix(col, scale(DUST, 0.8), 0.35 * bump(d, 2.7, 0.9));
    let col = mix(
        col,
        scale(HOLLOW, 0.6),
        0.95 * (1.0 - smoothstep(1.1, 2.3, d)),
    );
    let hot = mix(EMBERS, DULL, smoothstep(0.1, 0.9, d));
    mix(col, hot, 1.0 - smoothstep(0.6, 1.1, d))
}

/// The noise wraps with the picture, not with the patch: `paint` with the
/// two sides of a patch wrapped right round (`s` across `rect`) blended to
/// the same along its seam.
fn seamless(rect: Rect, s: f32, x: f32, paint: impl Fn(f32) -> [f32; 3]) -> [f32; 3] {
    let seam = 0.5 * smoothstep(0.4, 0.5, (s - 0.5).abs());
    mix(paint(x), paint(rect.x0 + rect.x1 - x), seam)
}

// ---------------------------------------------------------------------------
// The painters.

/// The skull, round it (`s`, the crown in the middle, its right side under
/// 0.5) from the nape (`t` = 0) to the nose: burnt hide on the right, stuck
/// down over the bone; on the left bone, with the hide gone back from it in a
/// ragged edge along the crown.
fn skull(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let deg = (s - 0.5) * 360.0;
    let round = deg.abs();
    let hide = {
        let mut col = scales(x, y, 46, 5100);
        // Drawn tight over the snout: ridges and long creases.
        let crease = fbm2(x, y, 22, 5, 2, 5111) - 0.5;
        col = scale(col, 1.0 + 0.7 * crease * smoothstep(0.45, 0.6, t));
        col
    };
    let bone = {
        let mut col = scale(old_bone(x, y, 5120), 0.74);
        // Smoked brown and black from below and behind.
        let smoke =
            smoothstep(0.35, 0.7, fbm(x, y, 7, 3, 5131)).max(0.8 * smoothstep(0.35, 0.0, t));
        col = mix(col, [0.16, 0.12, 0.09], 0.72 * smoke);
        // Sutures, and a crack through the cheek.
        col = mix(
            col,
            HOLLOW,
            0.8 * jagged(t - 0.42 - 0.0011 * (deg - 60.0), s, 0.006, 5132),
        );
        col = mix(
            col,
            HOLLOW,
            0.85 * jagged((deg - 78.0) * 0.004 - 0.25 * (t - 0.55), t, 0.0055, 5133),
        );
        // The hole in the bone before the eye, and the rows of little ones
        // the nerves came out of along the snout.
        let pit = Vec2f::new((deg - 74.0) / 20.0, (t - 0.545) / 0.055).length();
        col = scale(col, 1.0 + 0.4 * bump(pit, 1.35, 0.35));
        col = mix(col, scale(HOLLOW, 0.7), 1.0 - smoothstep(0.75, 1.05, pit));
        let row = ((t - 0.62) / 0.045).rem_euclid(1.0) - 0.5;
        let foramen = Vec2f::new(row, (deg - 98.0) / 9.0).length();
        let along = smoothstep(0.6, 0.64, t) * (1.0 - smoothstep(0.9, 0.93, t));
        mix(
            col,
            HOLLOW,
            0.8 * along * (1.0 - smoothstep(0.16, 0.34, foramen)),
        )
    };
    let torn = deg - 14.0 + 34.0 * (fbm(x, y, 12, 3, 5140) - 0.5) - 26.0 * bump(t, 0.16, 0.14);
    let bare = smoothstep(-2.0, 2.0, torn) * (1.0 - smoothstep(128.0, 134.0, deg));
    let mut col = mix(hide, bone, bare);
    // The edge of what is left of the hide, curled and burnt.
    col = mix(
        col,
        scale(HOLLOW, 0.8),
        0.8 * bump(torn, -3.0, 6.0) * smoothstep(-90.0, -20.0, deg),
    );
    let mut k = 1.12 - 0.34 * smoothstep(60.0, 125.0, round);
    // The ridge of the crown, and the hollows of the temples behind the eye.
    k *= 1.0 + 0.2 * bump(round, 0.0, 14.0);
    let temple = Vec2f::new((round - 64.0) / 34.0, (t - 0.2) / 0.09).length();
    k *= 1.0 - 0.55 * (1.0 - smoothstep(0.4, 1.1, temple));
    // Cheekbone lit under the socket.
    k *= 1.0 + 0.35 * bump(round, 94.0, 14.0) * bump(t, 0.34, 0.14);
    col = scale(col, k);
    // The sockets: deep and burnt out, a dull heat on their rims.
    let [eye, at, ..] = EYE;
    let socket = Vec2f::new((round - eye) / 25.0, (t - at) / 0.058).length();
    col = mix(col, DULL, 0.4 * bump(socket, 1.1, 0.35));
    col = mix(
        col,
        scale(HOLLOW, 0.55),
        1.0 - smoothstep(0.75, 1.08, socket),
    );
    // The nostrils, slits running back from the end of the nose.
    let nostril = Vec2f::new((round - 38.0 - 60.0 * (t - 0.9)) / 11.0, (t - 0.89) / 0.034).length();
    col = mix(col, scale(HOLLOW, 0.5), 1.0 - smoothstep(0.7, 1.1, nostril));
    // The gums, black and red where the teeth come out, and the palate.
    let gum = bump(round, 126.0, 11.0) * smoothstep(0.3, 0.42, t);
    col = mix(col, [0.2, 0.075, 0.05], 0.75 * gum);
    let palate = smoothstep(131.0, 140.0, round);
    mix(col, inside(x, y, t), palate)
}

/// The inside of the mouth: raw, sooted over, darker the further back.
fn inside(x: f32, y: f32, t: f32) -> [f32; 3] {
    let ridges = 0.8 + 0.4 * noise2(x, y, 6, 44, 5160);
    scale(
        mix(
            [0.11, 0.045, 0.034],
            [0.25, 0.085, 0.055],
            smoothstep(0.2, 0.9, t),
        ),
        ridges,
    )
}

/// The jaw, round it (`s`, the underside in the middle) from the hinge
/// (`t` = 0) to the chin.
fn jaw(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let round = ((s - 0.5) * 360.0).abs();
    let mut col = scales(x, y, 46, 5180);
    // Bone where the lip is burnt back, on its left.
    let worn = smoothstep(0.42, 0.6, fbm(x, y, 9, 3, 5190)) * smoothstep(0.5, 0.3, s);
    col = mix(col, scale(old_bone(x, y, 5191), 0.55), 0.85 * worn);
    let mut k = 0.72 + 0.36 * bump(round, 74.0, 40.0);
    k *= 1.0 - 0.25 * bump(round, 0.0, 12.0);
    col = scale(col, k);
    col = mix(col, [0.2, 0.075, 0.05], 0.7 * bump(round, 118.0, 13.0));
    mix(col, inside(x, y, t), smoothstep(124.0, 134.0, round))
}

/// Down its throat: raw at the edge and black in the middle, where the fire
/// is when there is any.
fn mouth(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let edge = (2.0 * s - 1.0).hypot(2.0 * t - 1.0);
    scale(
        mix(
            [0.055, 0.022, 0.016],
            [0.26, 0.085, 0.05],
            smoothstep(0.35, 1.0, edge),
        ),
        0.85 + 0.3 * noise(x, y, 32, 5200),
    )
}

/// The trunk, round it (`s`, the belly in the middle) from the hips
/// (`t` = 0) to the root of the neck.
fn torso(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let deg = (s - 0.5) * 360.0;
    let round = deg.abs();
    let back = smoothstep(95.0, 125.0, round);
    let mut col = seamless(TORSO, s, x, |x| {
        mix(scales(x, y, 40, 5220), scales(x, y, 26, 5230), back)
    });
    // Under it the hide is thinner, and browner.
    col = mix(col, scale(SEARED, 0.8), 0.35 * (1.0 - back));
    let mut k = 1.0;
    // The ribs, standing right out of it, slanting back as they come down.
    let r = (t - 0.045 * (round / 90.0) - 0.505) / 0.0985;
    let f = r.rem_euclid(1.0);
    let rib = 0.55 + 0.72 * bump(f, 0.55, 0.42);
    let show = smoothstep(12.0, 26.0, round)
        * (1.0 - smoothstep(98.0, 124.0, round))
        * smoothstep(-0.2, 0.3, r)
        * (1.0 - smoothstep(4.0, 4.6, r));
    k *= lerp(1.0, rib, 0.9 * show);
    // The keel, a ridge of broken plates; the hollow loins; the belly.
    k *= 1.0 + 0.28 * bump(round, 0.0, 13.0) * smoothstep(0.5, 0.6, t);
    k *= 1.0 - 0.45 * bump(t, 0.45, 0.09) * bump(round, 62.0, 55.0);
    // Ash lies along the back, and it is dark under the arms.
    col = mix(
        col,
        DUST,
        0.34 * smoothstep(120.0, 165.0, round) * smoothstep(0.35, 0.62, fbm(x, y, 9, 2, 5241)),
    );
    k *= 1.0 - 0.3 * bump(round, 108.0, 26.0) * smoothstep(0.55, 0.75, t);
    // Old wounds round the harpoon, gone black.
    let hurt = Vec2f::new((deg + 148.0) / 26.0, (t - 0.6) / 0.05).length();
    k *= 1.0 - 0.45 * (1.0 - smoothstep(0.4, 1.2, hurt));
    col = scale(col, k);
    let off = TORSO_SPLITS
        .iter()
        .map(|split| off_split(split, [deg, t], [0.17f32.to_radians(), 0.83]))
        .fold(f32::MAX, f32::min);
    split_on(col, off, x, y)
}

/// A length of the neck, round it (`s`, the throat in the middle): broad
/// plates across the throat like a crocodile's, small rough scale up the
/// sides. The cracks of both lengths are burnt into the one patch, so each
/// shows the other's gone cold.
fn neck(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let deg = (s - 0.5) * 360.0;
    let round = deg.abs();
    let mut col = seamless(NECK, s, x, |x| scales(x, y, 48, 5260));
    let band = (t * 7.5 + 0.25 * (fbm(x, y, 6, 2, 5271) - 0.5) + 0.0012 * round).rem_euclid(1.0);
    let throat = 1.0 - smoothstep(48.0, 66.0, round);
    let plate = 0.68 + 0.55 * smoothstep(0.05, 0.4, band) - 0.55 * smoothstep(0.86, 1.0, band);
    let mut k = lerp(1.0, plate, 0.9 * throat);
    // Cords of it down the sides.
    k *= 1.0 + 0.24 * bump(round, 84.0, 16.0) - 0.26 * bump(round, 112.0, 14.0);
    col = mix(col, scale(SEARED, 0.9), 0.4 * throat);
    col = scale(col, k);
    let off = NECK_SPLITS
        .iter()
        .copied()
        .flatten()
        .map(|split| off_split(split, [deg, t], [0.08f32.to_radians(), 0.33]))
        .fold(f32::MAX, f32::min);
    split_on(col, off, x, y)
}

/// A length of the tail, round it (`s`, the top in the middle): scale in
/// rings, sooty underneath.
fn tail(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let round = ((s - 0.5) * 360.0).abs();
    let col = seamless(TAIL, s, x, |x| scales(x, y, 44, 5290));
    let ring = (t * 9.0 + 0.12 * (round / 60.0).cos()).rem_euclid(1.0);
    let k = 0.8 + 0.34 * smoothstep(0.1, 0.5, ring) - 0.34 * smoothstep(0.85, 1.0, ring);
    let under = smoothstep(95.0, 150.0, round);
    let col = mix(col, DUST, 0.25 * bump(round, 0.0, 40.0));
    scale(col, k * (1.05 - 0.45 * under))
}

/// The hide of a limb, round it (`s`, the outside in the middle) and down
/// it: scale over cords of muscle.
fn hide(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let col = seamless(HIDE, s, x, |x| scales(x, y, 38, 5310));
    let cords = 1.0 + 0.1 * ((s * 4.0 + 0.7 * t) * TAU).cos();
    let k = 0.62 + 0.46 * bump(s, 0.5, 0.5);
    // Blacker towards the foot.
    scale(col, k * cords * (1.06 - 0.22 * smoothstep(0.6, 1.0, t)))
}

/// A wing finger, from the wrist (`s` = 0) to its tip: hide shrunk on to
/// bone, bare at the knuckles.
fn finger(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let col = scale(scales(x, y, 60, 5330), 1.1);
    let knuckle = bump(s, 0.36, 0.05)
        .max(bump(s, 0.7, 0.05))
        .max(smoothstep(0.86, 1.0, s));
    let col = mix(col, scale(old_bone(x, y, 5340), 0.62), 0.7 * knuckle);
    scale(col, 0.62 + 0.5 * bump(t, 0.45, 0.5))
}

/// Horn, from its root (`s` = 0) to its point: black and ringed at the root,
/// split along its length, worn to a dirty grey-brown at the tip.
fn horn(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let col = mix(
        [0.13, 0.115, 0.1],
        mix(ASH, OCHRE, 0.5),
        0.68 * smoothstep(0.2, 1.0, s),
    );
    let rings = 1.0 - 0.36 * (s * 13.0 * TAU).sin().max(0.0) * (1.0 - 0.75 * s);
    let grain = 0.82 + 0.4 * noise2(x, y, 8, 64, 5350);
    let col = mix(col, DUST, 0.3 * (1.0 - smoothstep(0.0, 0.25, s)));
    scale(
        col,
        rings * grain * (0.58 + 0.5 * (1.0 - (2.0 * t - 1.0).powi(2))),
    )
}

/// A tooth or a claw from its root (`s` = 0): brown and stained, then old
/// yellowed horn, chipped dark along one edge.
fn claw(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let col = mix(
        [0.2, 0.135, 0.085],
        scale(mix(BONE, OCHRE, 0.55), 0.92),
        smoothstep(0.05, 0.65, s),
    );
    scale(
        col,
        (0.6 + 0.42 * (1.0 - (2.0 * t - 1.0).powi(2))) * (0.82 + 0.36 * noise(x, y, 50, 5360)),
    )
}

fn toe(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let col = scales(x, y, 60, 5370);
    let k = 1.0 - 0.35 * bump((s * 4.0).rem_euclid(1.0), 0.0, 0.2);
    scale(col, k * (0.7 + 0.4 * bump(t, 0.3, 0.5)))
}

/// The harpoon's shaft: grey ash wood, charred.
fn shaft(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let grain = noise2(x, y, 6, 90, 5380);
    let col = mix([0.3, 0.235, 0.17], CHAR, smoothstep(0.35, 0.75, grain));
    scale(col, (0.75 + 0.4 * bump(t, 0.4, 0.5)) * (1.05 - 0.4 * s))
}

/// A sheet of wing skin, out along it (`s`) from the wrist and across it
/// (`t`) from one bone to the next: thin old hide with the light behind it,
/// thick and dark by the bones and at the root, veins running out through
/// it, slack folds the same way, scorched black round the edge and every
/// hole.
fn web(seed: u32, s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let thin = [0.33, 0.135, 0.08];
    let thick = [0.135, 0.078, 0.06];
    let blotch = fbm(x, y, 9, 3, seed);
    let mut col = mix(thick, thin, smoothstep(0.3, 0.68, blotch));
    let bones = bump(t, 0.0, 0.16).max(bump(t, 1.0, 0.16));
    col = mix(
        col,
        scale(thick, 0.72),
        (0.85 * bones).max(1.0 - smoothstep(0.0, 0.3, s)),
    );
    // Veins fan out from the wrist and fork.
    let fan = t + 0.09 * (fbm(x, y, 5, 2, seed + 1) - 0.5) * 2.0;
    let line = |n: f32, width: f32| bump((fan * n).rem_euclid(1.0), 0.5, width);
    let veins = line(3.0, 0.11).max(0.7 * line(7.0, 0.12) * smoothstep(0.35, 0.6, s));
    col = mix(col, [0.085, 0.04, 0.032], 0.7 * veins);
    // Folds of slack.
    let mut k = 0.88 + 0.3 * ((fan * 5.0 + 0.15) * TAU).sin() * (0.4 + 0.6 * s);
    k *= 0.86 + 0.5 * (fbm(x, y, 40, 2, seed + 2) - 0.25);
    k *= pores(x, y, seed + 3, 0.3);
    col = scale(col, k);
    // Ash and scorch, worst at the edges of what is gone.
    let left = whole(seed, s, t, x, y);
    col = mix(
        col,
        scale(DUST, 0.62),
        0.4 * smoothstep(0.56, 0.74, fbm(x, y, 7, 3, seed + 4)),
    );
    mix(scale(CHAR, 0.6), col, smoothstep(0.0, 0.2, left))
}

/// How far inside what is left of a sheet the point is: less than nothing
/// where it has gone. There are holes burnt in it, more towards the edge,
/// and the edge itself is in tatters between the bones.
fn whole(seed: u32, s: f32, t: f32, x: f32, y: f32) -> f32 {
    let between = (4.0 * t * (1.0 - t)).clamp(0.0, 1.0);
    // Long tears come in from the edge along the veins.
    let tatter = fbm2(x, y, 4, 26, 2, seed + 10);
    let edge = 1.0 - between.powf(0.6) * (0.04 + 0.62 * smoothstep(0.42, 0.72, tatter));
    let frayed = edge - s + 0.05 * (noise(x, y, 60, seed + 11) - 0.5);
    let burnt = fbm(x, y, 11, 3, seed + 12);
    // Thick where it leaves the wrist, and thinner the further out.
    let stout = 0.67 + 0.2 * (1.0 - smoothstep(0.16, 0.34, s)) - 0.1 * smoothstep(0.3, 1.0, s);
    let holes = stout + 0.3 * (1.0 - between.powf(0.5)) - burnt;
    (2.2 * frayed).min(3.0 * holes)
}

/// The seeds the three sheets are torn by.
const TORN: [(Rect, u32); 3] = [(WEBS[0], 5400), (WEBS[1], 5430), (FLANK_WEB, 5460)];

/// The cinder drake's skin.
pub fn cinder_drake_skin() -> Image {
    let [a, b, c] =
        TORN.map(|(_, seed)| move |s: f32, t: f32, x: f32, y: f32| web(seed, s, t, x, y));
    let mut img = patchwork(&[
        (SKULL, &skull),
        (JAW, &jaw),
        (MOUTH, &mouth),
        (TORSO, &torso),
        (NECK, &neck),
        (TAIL, &tail),
        (WEBS[0], &a),
        (WEBS[1], &b),
        (FLANK_WEB, &c),
        (HIDE, &hide),
        (FINGER, &finger),
        (HORN, &horn),
        (CLAW, &claw),
        (TOE, &toe),
        (IRON, &rust),
        (WOOD, &shaft),
    ]);
    for (i, p) in img.pixels.iter_mut().enumerate() {
        let (x, y) = (
            (i as u32 % SIZE) as f32 * UNIT,
            (i as u32 / SIZE) as f32 * UNIT,
        );
        for (rect, seed) in TORN {
            if let Some((s, t)) = rect.inside(x, y)
                && whole(seed, s, t, x, y) < 0.0
            {
                p[3] = 0;
            }
        }
    }
    img
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Rect; 16] = [
        SKULL, JAW, MOUTH, TORSO, NECK, TAIL, WEBS[0], WEBS[1], FLANK_WEB, HIDE, FINGER, HORN,
        CLAW, TOE, IRON, WOOD,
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

    /// Every pixel of the patch `r`, with how far across and down it is.
    fn cut(img: &Image, r: Rect) -> Vec<(f32, f32, [u8; 4])> {
        let mut out = Vec::new();
        for py in 0..SIZE {
            for px in 0..SIZE {
                if let Some((s, t)) = r.inside(px as f32 * UNIT, py as f32 * UNIT) {
                    out.push((s, t, img.get(px, py)));
                }
            }
        }
        out
    }

    fn mean(of: impl Iterator<Item = [u8; 4]>) -> [f32; 3] {
        let (mut sum, mut n) = ([0.0f32; 3], 0.0);
        for p in of {
            for c in 0..3 {
                sum[c] += f32::from(p[c]) / 255.0;
            }
            n += 1.0;
        }
        assert!(n > 0.0);
        sum.map(|c| c / n)
    }

    #[test]
    fn the_hide_is_burnt_black_and_half_the_skull_is_bone() {
        let img = cinder_drake_skin();
        for r in [TORSO, NECK, TAIL, HIDE] {
            let [red, _, blue] = mean(cut(&img, r).into_iter().map(|p| p.2));
            assert!((0.08..0.3).contains(&red), "{r:?}: {red}");
            assert!(red - blue < 0.12, "{r:?}: {red} {blue}");
        }
        let side = |lo: f32, hi: f32| {
            let all = cut(&img, SKULL).into_iter();
            mean(
                all.filter(|p| (lo..hi).contains(&p.0) && p.1 > 0.45 && p.1 < 0.85)
                    .map(|p| p.2),
            )[0]
        };
        // Its left, and then its right.
        let (bone, hide) = (side(0.6, 0.82), side(0.18, 0.4));
        assert!(bone > 1.3 * hide && bone < 0.62, "{bone} {hide}");
    }

    #[test]
    fn the_wings_are_holed_and_ragged_and_nothing_else_is() {
        let img = cinder_drake_skin();
        for r in ALL {
            let all = cut(&img, r);
            let gone = |lo: f32, hi: f32| {
                let of: Vec<_> = all.iter().filter(|p| (lo..=hi).contains(&p.0)).collect();
                of.iter().filter(|p| p.2[3] == 0).count() as f32 / of.len() as f32
            };
            if r.width() <= 40.0 || r == SKULL || r == TORSO {
                assert_eq!(gone(0.0, 1.0), 0.0, "{r:?}");
                continue;
            }
            // Whole at the wrist, going at the edge, and mostly there.
            assert!(gone(0.0, 0.2) < 0.03, "{r:?}: {}", gone(0.0, 0.2));
            assert!(gone(0.8, 1.0) > 0.25, "{r:?}: {}", gone(0.8, 1.0));
            assert!(
                (0.06..0.4).contains(&gone(0.0, 1.0)),
                "{r:?}: {}",
                gone(0.0, 1.0)
            );
        }
    }
}
