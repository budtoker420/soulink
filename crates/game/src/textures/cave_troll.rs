//! The cave troll's skin: one picture, cut into patches that the model lays
//! over its parts. As for the other creatures, each patch's rectangle is a
//! constant here, shared with the model.
//!
//! Hide the grey-green of wet slate, cracked like mud and pale on the
//! belly; where it is thickest it goes over into stone, broken in layers as
//! the walls of the Caves are, with pale lichen on it; and on everything
//! that faces up, moss. Old ivory in the tusks and a dull amber in the eyes
//! are all it has besides.

use super::{
    brute::{At, Patch, band, blob, grit, hide, patched, segment},
    skeleton::{HOLLOW, bump},
    *,
};

/// The trunk, as a mirrored half: its left edge is the spine, its right the
/// breastbone, its top the hump (y 1.37) and its bottom the loins (y 0.44).
pub const TORSO: Rect = Rect::new(0.0, 0.0, 52.0, 56.0);
/// The head, wrapped all the way round with the face in the middle, from
/// the crown (y 1.245) down to the throat (y 0.965).
pub const FACE: Rect = Rect::new(56.0, 0.0, 116.0, 28.0);
/// A tusk, laid along it from the gum.
pub const TUSK: Rect = Rect::new(119.0, 0.0, 128.0, 8.0);
/// An ear, laid along it from its root, its hollow above.
pub const EAR: Rect = Rect::new(119.0, 11.0, 128.0, 19.0);
/// A slab of rock seen square on, its broken end at the top.
pub const STONE: Rect = Rect::new(56.0, 32.0, 92.0, 60.0);
/// The boulder of a shoulder, wrapped round it, its outside in the middle.
pub const BOULDER: Rect = Rect::new(96.0, 32.0, 128.0, 60.0);
/// The upper arm, wrapped round: shoulder at the top, the front of the arm
/// in the middle, its outer side left of the middle.
pub const ARM: Rect = Rect::new(0.0, 60.0, 36.0, 82.0);
/// The forearm, wrapped round the same way: elbow at the top.
pub const FOREARM: Rect = Rect::new(40.0, 64.0, 80.0, 90.0);
/// The fist, wrapped round: wrist at the top, knuckles at the bottom.
pub const FIST: Rect = Rect::new(84.0, 64.0, 116.0, 84.0);
/// A hank of hanging moss, laid along it from its root.
pub const MOSS_HANK: Rect = Rect::new(84.0, 88.0, 112.0, 98.0);
/// The thigh, wrapped round: hip at the top.
pub const THIGH: Rect = Rect::new(0.0, 86.0, 36.0, 104.0);
/// The shin, wrapped round: knee at the top.
pub const SHIN: Rect = Rect::new(40.0, 94.0, 76.0, 112.0);
/// The foot, wrapped round it: toes at the top, heel at the bottom, the
/// instep in the middle and the sole at the edges.
pub const FOOT: Rect = Rect::new(84.0, 102.0, 111.0, 118.0);
/// A toe laid along it, ending in its nail.
pub const TOE: Rect = Rect::new(115.0, 102.0, 128.0, 112.0);
/// The rags round its loins, as a mirrored half: back on the left.
pub const RAGS: Rect = Rect::new(0.0, 108.0, 36.0, 128.0);

/// Its hide on the back and the limbs, and on the belly and the throat.
const HIDE: [f32; 3] = [0.365, 0.37, 0.305];
const PALE: [f32; 3] = [0.5, 0.475, 0.38];
/// The stone in it, in shadow and on a broken edge, and the lichen on that.
const ROCK: [f32; 3] = [0.35, 0.34, 0.315];
const BROKEN: [f32; 3] = [0.57, 0.55, 0.49];
const LICHEN: [f32; 3] = [0.5, 0.49, 0.33];
/// Moss, in its own shade and lit.
const DEEP_MOSS: [f32; 3] = [0.15, 0.175, 0.1];
const LIT_MOSS: [f32; 3] = [0.3, 0.325, 0.175];

/// Hide, `soft` (0 to 1) of the way from its back to its belly: pebbled,
/// split into plates by cracks as dry mud is, warted, and stained by what
/// has run down it.
fn skin(a: &At, soft: f32, seed: u32) -> [f32; 3] {
    let mut col = hide(a, mix(HIDE, PALE, soft), seed);
    let (wx, wy) = warp(a.nx, a.ny, 8.0, seed + 10);
    // Slow drifts: ochre in places, a cold grey in others.
    col = mix(
        col,
        scale(OCHRE, 0.72),
        0.35 * smoothstep(0.5, 0.75, fbm(wx, wy, 6, 2, seed + 11)),
    );
    col = mix(
        col,
        scale(SLATE, 0.9),
        0.5 * smoothstep(0.5, 0.75, fbm(wx, wy, 5, 2, seed + 12)),
    );
    // Cracks with a lit lip, close and deep on the back, few on the belly.
    let split = fbm(wx, wy, 13, 2, seed + 13);
    let crack = 1.0 - smoothstep(0.0, 0.032, (split - 0.5).abs());
    let lip = bump(split, 0.55, 0.035);
    let mut k = 1.0 - (0.52 - 0.28 * soft) * crack + 0.15 * lip;
    // Warts, each lit above and dark below.
    let wart = |y: f32| smoothstep(0.7, 0.86, noise(a.nx, y, 52, seed + 14));
    k += 0.5 * (1.0 - 0.75 * soft) * (wart(a.ny + 0.5) - wart(a.ny - 0.5));
    // Dirt run down in streaks.
    let run = fbm2(a.nx, a.ny, 26, 4, 2, seed + 15);
    col = mix(col, scale(UMBER, 0.75), 0.45 * smoothstep(0.55, 0.78, run));
    scale(col, k)
}

/// Rock: broken in thin uneven layers that dip a little, each lit along the
/// edge it broke at, split across, gritty, with rounds of pale lichen.
fn rock(a: &At, seed: u32) -> [f32; 3] {
    let (wx, wy) = warp(a.nx, a.ny, 7.0, seed);
    let level = wy + 0.22 * wx + 2.6 * (fbm(wx, wy, 9, 2, seed + 1) - 0.5);
    let row = (level / 4.3).floor();
    let f = level / 4.3 - row;
    let tone = rand(row as i32 as u32, 3, seed);
    let mut col = scale(
        mix(ROCK, scale(UMBER, 1.35), 0.55 * tone),
        0.82 + 0.36 * tone,
    );
    let mut k = 0.8 + 0.42 * (grit(a, seed + 2) - 0.5) + 0.5 * (fbm(wx, wy, 14, 3, seed + 3) - 0.5);
    k *= 1.0 - 0.6 * (1.0 - smoothstep(0.0, 0.16, f));
    let edge = band(f, 0.27, 0.05, 0.13) * smoothstep(0.35, 0.6, noise(wx, wy, 30, seed + 4));
    col = mix(col, BROKEN, 0.6 * edge);
    let split = fbm(wx, wy, 8, 2, seed + 5);
    k *= 1.0 - 0.6 * (1.0 - smoothstep(0.0, 0.026, (split - 0.5).abs()));
    let bloom = fbm(a.nx, a.ny, 15, 3, seed + 6);
    let spots = 0.75 + 0.5 * noise(a.nx, a.ny, 110, seed + 7);
    col = scale(col, k);
    mix(
        col,
        scale(LICHEN, spots),
        0.7 * smoothstep(0.6, 0.68, bloom),
    )
}

/// `amount` (0 to 1) of moss over `col`: ragged cushions, dark in their
/// depths and lit on their crowns, throwing a shadow round their edges.
fn mossed(col: [f32; 3], a: &At, amount: f32, seed: u32) -> [f32; 3] {
    let (wx, wy) = warp(a.nx, a.ny, 6.0, seed);
    let lie = amount + 0.85 * (fbm(wx, wy, 15, 3, seed + 1) - 0.5);
    let on = smoothstep(0.5, 0.6, lie);
    let tuft = 0.6 * noise(wx, wy, 60, seed + 2) + 0.4 * noise(a.nx, a.ny, 128, seed + 3);
    let green = mix(DEEP_MOSS, LIT_MOSS, smoothstep(0.25, 0.8, tuft));
    // Browned in places.
    let green = mix(
        green,
        scale(BARK, 0.8),
        0.45 * smoothstep(0.5, 0.75, fbm(wx, wy, 8, 2, seed + 4)),
    );
    let shade = 1.0 - 0.35 * smoothstep(0.32, 0.5, lie);
    mix(scale(col, shade), green, on)
}

/// The trunk, its spine on the left and its breastbone on the right: stone
/// and moss over the hump, the ribs' great barrel, a pale paunch with a
/// deep navel, old gouges.
fn torso(a: &At) -> [f32; 3] {
    let (u, s) = (a.u, a.s());
    let row = |y: f32| (1.37 - y) / 0.93 * a.h;
    let v = a.v;
    let front = smoothstep(0.5, 0.95, s);
    let low = smoothstep(row(1.05), row(0.8), v);
    let mut col = skin(a, front * (0.3 + 0.7 * low), 2000);
    let mut k = 1.08 - 0.3 * a.t();
    let from_middle = a.w - u;
    // Slabs of breast, lit above, a deep fold under each and between them.
    k += 0.25 * blob(from_middle - 10.0, v - row(1.04), 11.0, 6.0);
    let under = row(0.93) + 0.02 * (from_middle - 9.0).powi(2);
    k *= 1.0 - 0.55 * band(v, under, 0.5, 1.4) * (1.0 - smoothstep(15.0, 19.0, from_middle));
    k *= 1.0
        - 0.4
            * band(from_middle, 0.0, 0.3, 1.6)
            * smoothstep(row(1.15), row(1.05), v)
            * (1.0 - low);
    // The paunch: rounded, folded, the navel a dark pit.
    k += 0.2 * blob(from_middle - 5.0, v - row(0.74), 14.0, 8.0);
    for fold in [row(0.845), row(0.635)] {
        let at = fold + 0.012 * from_middle * from_middle;
        k *= 1.0 - 0.4 * band(v, at, 0.2, 0.9) * (1.0 - smoothstep(9.0, 16.0, from_middle));
    }
    k *= 1.0 - 0.5 * blob(from_middle, v - row(0.7), 1.3, 1.5);
    // Ribs down the side.
    let ribs = ((v + 0.18 * u) * TAU / 4.6).sin();
    k *= 1.0 + 0.15 * ribs * bump(s, 0.58, 0.17) * bump(v, row(0.86), 9.0);
    // The spine's knuckles, for what shows of them between the slabs.
    k *= 1.0 + 0.2 * (v * TAU / 5.0).sin() * (1.0 - smoothstep(1.5, 4.0, u));
    col = scale(col, k);
    // Three old gouges across the ribs, healed pale.
    for i in 0..3 {
        let off = 2.6 * i as f32;
        let d = segment((u, v), (28.0, row(0.93) + off), (39.0, row(0.83) + off));
        col = scale(col, 1.0 - 0.45 * band(d, 0.8, 0.1, 0.4));
        col = mix(col, scale(PALE, 1.12), 0.75 * band(d, 0.0, 0.25, 0.35));
    }
    // Going over into stone up the back and over the hump, and mossed.
    let back = 1.0 - smoothstep(0.34, 0.66, s + 0.16 * (fbm(a.nx, a.ny, 9, 3, 2040) - 0.5));
    let high = 1.0
        - smoothstep(
            row(1.2),
            row(1.08),
            v + 3.0 * (noise(a.nx, a.ny, 14, 2041) - 0.5),
        );
    let stone = back.max(high);
    col = mix(col, rock(a, 2050), stone);
    let growth = 0.52 * high + 0.42 * back * (1.0 - a.t()) + 0.1 * (1.0 - front);
    mossed(col, a, growth, 2060)
}

/// The face, round the head: eyes like coals under the ledge of the brow, a
/// flat split nose, cheeks seamed like bark, a mouth like a crack from one
/// tusk to the other, and moss over the crown and down the back.
fn face(a: &At) -> [f32; 3] {
    let row = |y: f32| (1.245 - y) * 100.0;
    let (du, v) = (a.u - a.w / 2.0, a.v);
    let x = du.abs();
    let front = 1.0 - smoothstep(9.0, 15.0, x);
    let mut col = skin(a, 0.45 * front, 2100);
    let mut k = 1.1 - 0.35 * smoothstep(6.0, 17.0, x);
    // The dark under the brow, and the eye deep in it.
    k *= 1.0 - 0.65 * band(v, row(1.133), 1.3, 1.8) * (1.0 - smoothstep(8.0, 11.0, x));
    let eye = (4.4, row(1.128));
    k *= 1.0 - 0.7 * blob(x - eye.0, v - eye.1, 3.4, 2.6);
    // The nose: lit on its flat top, two wide nostrils, a split between.
    k += 0.3 * blob(x, v - row(1.105), 2.2, 3.0);
    k *= 1.0 - 0.85 * blob(x - 1.7, v - row(1.079), 1.0, 0.8);
    // Cheeks: hard lit knobs over a hollow, and seams running down.
    k += 0.35 * blob(x - 7.2, v - row(1.09), 2.8, 2.0);
    let seam = noise2(a.nx + 0.35 * a.ny * du.signum(), a.ny, 44, 7, 2110);
    k *= 1.0 - 0.35 * smoothstep(0.58, 0.74, seam) * band(v, row(1.065), 3.0, 2.0);
    let fold = segment((x, v), (2.6, row(1.09)), (6.4, row(1.035)));
    k *= 1.0 - 0.5 * (1.0 - smoothstep(0.2, 0.9, fold));
    // The mouth, turned down at the corners, the underlip shoved up over it.
    let mouth = row(1.052) + 0.035 * x * x;
    let wide = 1.0 - smoothstep(6.6, 8.0, x);
    k *= 1.0 - 0.85 * band(v, mouth, 0.35, 0.55) * wide;
    k += 0.32 * band(v, mouth + 1.7, 0.4, 1.0) * wide;
    k *= 1.0 - 0.3 * band(v, mouth + 3.6, 0.2, 0.8) * wide;
    // The jaw's underside.
    k *= 1.0 - 0.5 * smoothstep(row(1.0), row(0.975), v);
    col = scale(col, k);
    // A split healed crooked from the left cheek down through the lip.
    let scar = segment((du, v), (-9.0, row(1.1)), (-3.4, row(1.02)));
    col = mix(col, scale(PALE, 1.15), 0.7 * band(scar, 0.0, 0.25, 0.35));
    col = scale(col, 1.0 - 0.4 * band(scar, 0.85, 0.12, 0.35));
    // Stone and moss over the crown and the nape.
    let crown = 1.0 - smoothstep(row(1.2), row(1.17), v);
    let nape = smoothstep(13.0, 18.0, x);
    col = mix(col, rock(a, 2120), crown.max(0.8 * nape));
    col = mossed(
        col,
        a,
        0.68 * crown + 0.45 * nape * (1.0 - 0.6 * a.t()),
        2130,
    );
    // The eyes themselves: small and dull amber, a slot of a pupil.
    let glow = blob(x - eye.0, v - eye.1, 1.5, 0.95);
    col = mix(col, [0.78, 0.47, 0.13], smoothstep(0.1, 0.5, glow));
    mix(
        col,
        HOLLOW,
        0.95 * blob(x - eye.0 + 0.2, v - eye.1, 0.42, 0.95),
    )
}

/// A tusk from the gum to its point: old ivory, brown and grooved at the
/// root, chipped.
fn tusk(a: &At) -> [f32; 3] {
    let groove = noise2(a.nx, a.ny, 5, 70, 2200);
    let mut col = mix(scale(BARK, 0.9), BONE, smoothstep(0.0, 0.55, a.s()));
    col = mix(col, scale(OCHRE, 0.9), 0.35 * noise(a.nx, a.ny, 60, 2210));
    scale(col, 0.72 + 0.36 * groove + 0.16 * bump(a.t(), 0.35, 0.4))
}

/// An ear from its root to its tip.
fn ear(a: &At) -> [f32; 3] {
    let inner = scale(PALE, 0.45 + 0.45 * a.s());
    let col = mix(inner, skin(a, 0.0, 2250), smoothstep(0.4, 0.6, a.t()));
    scale(col, 1.0 - 0.45 * smoothstep(0.8, 1.0, a.s()))
}

/// A slab square on: rock, paler where it broke along the top and the
/// sides, sunk in a dark rim of hide at the foot, moss over the top.
fn stone(a: &At) -> [f32; 3] {
    let (s, t) = (a.s(), a.t());
    let mut col = rock(a, 2300);
    let side = (2.0 * (s - 0.5)).abs();
    col = mix(col, BROKEN, 0.3 * smoothstep(0.7, 0.95, side) * (1.0 - t));
    let k = 1.18 - 0.55 * t - 0.25 * smoothstep(0.8, 1.0, t);
    let growth = 0.95 - 1.5 * t + 0.25 * bump(s, 0.3, 0.3);
    mossed(scale(col, k), a, growth, 2320)
}

/// The boulder of a shoulder, from its top: mossed over like one in a
/// stream, bare rock on its sides, going over into hide beneath.
fn boulder(a: &At) -> [f32; 3] {
    let t = a.t();
    let col = scale(rock(a, 2400), 1.15 - 0.45 * t);
    let bare = smoothstep(0.68, 0.86, t + 0.25 * (fbm(a.nx, a.ny, 10, 3, 2410) - 0.5));
    let col = mix(col, scale(skin(a, 0.0, 2420), 0.8), bare);
    mossed(col, a, 1.0 - 1.45 * t, 2430)
}

/// How far the painter is from the outside of an arm or a leg, which lies a
/// quarter of the way across its patch: 0 there, 1 on the inside.
fn inside(a: &At) -> f32 {
    a.round(0.25) / (0.5 * a.w)
}

/// The upper arm: cords of muscle under cracked hide, dark on the inside.
fn arm(a: &At) -> [f32; 3] {
    let inner = inside(a);
    let cords = ((a.u + 0.25 * a.v) * TAU / 6.0).sin();
    let k =
        (1.05 + 0.13 * cords) * (1.1 - 0.4 * inner) * (0.72 + 0.4 * smoothstep(0.1, 0.4, a.t()));
    let col = scale(skin(a, 0.35 * inner, 2500), k);
    let strip = 0.5 - 0.9 * inner + 0.8 * (fbm(a.nx, a.ny, 9, 3, 2510) - 0.5);
    mix(col, rock(a, 2520), smoothstep(0.35, 0.5, strip))
}

/// The forearm: the same, the hide of it all but gone over into rock down
/// the outside, a tangle of veins inside.
fn forearm(a: &At) -> [f32; 3] {
    let inner = inside(a);
    let cords = ((a.u - 0.2 * a.v) * TAU / 6.7).sin();
    let k = (1.05 + 0.12 * cords) * (1.12 - 0.35 * inner) * (1.08 - 0.25 * a.t());
    let mut col = scale(skin(a, 0.45 * inner, 2600), k);
    let (vx, vy) = warp(a.nx, a.ny, 9.0, 2610);
    let vein = 1.0 - smoothstep(0.0, 0.03, (fbm2(vx, vy, 9, 5, 2, 2611) - 0.5).abs());
    col = mix(
        col,
        scale(SLATE, 0.75),
        0.5 * vein * smoothstep(0.4, 0.7, inner),
    );
    let strip = 0.75 - 1.1 * inner + 0.7 * (fbm(a.nx, a.ny, 9, 3, 2620) - 0.5);
    col = mix(col, rock(a, 2630), smoothstep(0.35, 0.5, strip));
    mossed(col, a, 0.42 - 0.35 * inner - 0.25 * a.t(), 2640)
}

/// The fist, from the wrist to the knuckles: hide like a paved road, the
/// knuckles worn to pale stone, earth and old blood ground into them.
fn fist(a: &At) -> [f32; 3] {
    let t = a.t();
    let mut col = scale(skin(a, 0.25, 2700), 1.12 - 0.3 * t);
    let worn = smoothstep(0.72, 0.95, t + 0.3 * (fbm(a.nx, a.ny, 12, 3, 2710) - 0.5));
    let knuckle = scale(mix(rock(a, 2720), BROKEN, 0.15), 0.9);
    col = mix(col, knuckle, 0.85 * worn);
    // The dark between the fingers.
    let gap = (a.u * TAU / 4.0).cos();
    col = scale(
        col,
        1.0 - 0.4 * smoothstep(0.55, 1.0, gap) * smoothstep(0.55, 0.75, t),
    );
    super::brute::blood(col, a, 0.75 * worn, 2730)
}

/// Hanging moss from its root to its ragged end: long strands, dark at the
/// root, browned at the tips.
fn moss_hank(a: &At) -> [f32; 3] {
    let s = a.s();
    let strands = noise2(a.nx, a.ny, 9, 128, 2800);
    let green = mix(DEEP_MOSS, LIT_MOSS, 0.15 + 0.75 * strands);
    let col = mix(green, scale(BARK, 0.9), 0.55 * smoothstep(0.45, 1.0, s));
    scale(col, 0.7 + 0.5 * bump(s, 0.45, 0.5))
}

/// A thigh, dark under the rags at its top.
fn thigh(a: &At) -> [f32; 3] {
    let k = (0.55 + 0.6 * smoothstep(0.05, 0.6, a.t())) * (1.1 - 0.4 * inside(a));
    scale(skin(a, 0.15, 2900), k)
}

/// A shin: a knee capped in stone in front, moss and mud lower down.
fn shin(a: &At) -> [f32; 3] {
    let t = a.t();
    let mut col = scale(skin(a, 0.1, 3000), 1.1 - 0.35 * inside(a));
    let cap = blob(a.u - 0.5 * a.w, a.v - 0.24 * a.h, 0.2 * a.w, 0.36 * a.h);
    let ragged = cap + 0.4 * (fbm(a.nx, a.ny, 12, 3, 3010) - 0.5);
    col = mix(
        col,
        scale(rock(a, 3020), 1.15),
        smoothstep(0.25, 0.4, ragged),
    );
    col = mix(
        col,
        scale(UMBER, 0.85),
        0.65 * smoothstep(0.5, 1.0, t + 0.3 * (noise(a.nx, a.ny, 20, 3030) - 0.5)),
    );
    mossed(col, a, 0.3 * (1.0 - t), 3040)
}

/// A foot round it (its instep in the middle) from the toes to the heel.
fn foot(a: &At) -> [f32; 3] {
    let under = (2.0 * (a.s() - 0.5)).abs();
    let mud = smoothstep(
        0.35,
        0.8,
        under + 0.4 * (fbm(a.nx, a.ny, 10, 3, 3100) - 0.5),
    );
    let col = mix(skin(a, 0.1, 3110), scale(UMBER, 0.8), mud);
    scale(col, 1.08 - 0.35 * a.t())
}

/// A toe from its root to a broken nail of stone.
fn toe(a: &At) -> [f32; 3] {
    let (s, t) = (a.s(), a.t());
    let nail = smoothstep(0.6, 0.68, s) * (1.0 - smoothstep(0.5, 0.62, t));
    let col = mix(
        skin(a, 0.1, 3200),
        scale(mix(BROKEN, OCHRE, 0.4), 0.9),
        nail,
    );
    let rim = 1.0 - 0.45 * bump(s, 0.6, 0.06);
    scale(col, rim * (1.08 - 0.5 * t))
}

/// The rags round its loins, from the waist to the hem: roots and strips of
/// some old pelt under moss, all hanging down.
fn rags(a: &At) -> [f32; 3] {
    let t = a.t();
    let (wx, _) = warp(a.nx, a.ny, 5.0, 3300);
    let strip = noise2(wx, a.ny, 26, 3, 3310);
    let thread = noise2(wx, a.ny, 110, 9, 3320);
    let mut col = mix(
        scale(UMBER, 0.95),
        scale(BARK, 1.05),
        smoothstep(0.35, 0.65, strip),
    );
    col = scale(col, 0.6 + 0.75 * thread);
    // The dark between the strips.
    col = scale(col, 1.0 - 0.6 * bump(strip, 0.5, 0.06));
    col = mossed(col, a, 0.6 - 0.4 * t, 3330);
    scale(col, 1.12 - 0.45 * t)
}

/// The cave troll's skin.
pub fn cave_troll_skin() -> Image {
    patched(&[
        Patch::new(TORSO, false, torso),
        Patch::new(FACE, true, face),
        Patch::new(TUSK, false, tusk),
        Patch::new(EAR, false, ear),
        Patch::new(STONE, false, stone),
        Patch::new(BOULDER, true, boulder),
        Patch::new(ARM, true, arm),
        Patch::new(FOREARM, true, forearm),
        Patch::new(FIST, true, fist),
        Patch::new(MOSS_HANK, false, moss_hank),
        Patch::new(THIGH, true, thigh),
        Patch::new(SHIN, true, shin),
        Patch::new(FOOT, true, foot),
        Patch::new(TOE, false, toe),
        Patch::new(RAGS, false, rags),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_patch_overlaps_another_and_moss_lies_on_what_faces_up() {
        let patches = [
            TORSO, FACE, TUSK, EAR, STONE, BOULDER, ARM, FOREARM, FIST, MOSS_HANK, THIGH, SHIN,
            FOOT, TOE, RAGS,
        ];
        for (i, a) in patches.iter().enumerate() {
            assert!(a.x0 >= 0.0 && a.y0 >= 0.0 && a.x1 <= S && a.y1 <= S);
            for b in &patches[..i] {
                let apart = a.x0 >= b.x1 + 1.0
                    || b.x0 >= a.x1 + 1.0
                    || a.y0 >= b.y1 + 1.0
                    || b.y0 >= a.y1 + 1.0;
                assert!(apart, "{a:?} over {b:?}");
            }
        }
        // The top of a slab and of a shoulder is greener than its foot.
        let img = cave_troll_skin();
        let green = |r: Rect, t0: f32, t1: f32| {
            let (mut sum, mut n) = (0.0, 0.0);
            for x in (r.x0 / UNIT) as u32 + 1..(r.x1 / UNIT) as u32 - 1 {
                let row = |t: f32| ((r.y0 + t * r.height()) / UNIT) as u32;
                for y in row(t0)..row(t1) {
                    let p = img.get(x, y).map(f32::from);
                    sum += p[1] / (p[0] + p[2]);
                    n += 1.0;
                }
            }
            sum / n
        };
        for r in [STONE, BOULDER] {
            assert!(green(r, 0.02, 0.25) > green(r, 0.6, 0.9) + 0.05, "{r:?}");
        }
    }
}
