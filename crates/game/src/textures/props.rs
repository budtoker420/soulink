//! The props sheet: one picture for the woodwork that stands about the
//! dungeon, cut into patches that the models in `models::furniture` lay
//! over their parts. Each patch's [`Rect`](super::Rect), and every
//! measurement its picture shares with a model, is a constant here that the
//! model uses too, as the gear sheet does, so painter and model cannot
//! drift apart.
//!
//! Patches are painted in their own fractions: `s` across (0 at the left)
//! and `t` down (0 at the top). Everything is old and long abandoned: grey,
//! split and rotting timber, iron rusted through and bleeding rust down the
//! wood, damp and mould rising from the floor, dust on what faces up.

use std::f32::consts::{PI, TAU};

use engine::Image;

use super::materials::{cells, contour, grit, iron_at, leather_at, patches, strokes, timber_at};
use super::skeleton::{Painter, patchwork};
use super::*;

// ---------------------------------------------------------------------------
// The patches.

/// The barrel's staves, to wrap all the way round: `s` once round, with a
/// joint every `1 / BARREL_STAVES` (and at 0 and 1, which meet at the
/// back), `t` from the top of the staves (0) to the floor (1). Rusted iron
/// hoops between each pair of [`BARREL_HOOPS`], rust run down the wood
/// under them, one stave split, damp and mould at the foot.
pub const STAVES: Rect = Rect::new(1.0, 1.0, 65.0, 27.0);
/// The barrel's top seen from above, over the square [`BARREL_LID_HALF`]
/// either side of its axis, -Z at the top of the picture: the staves'
/// ends round the rim, and inside [`BARREL_RIM`] the sunken lid of boards,
/// dusty, one broken through to the dark inside.
pub const BARREL_LID: Rect = Rect::new(67.0, 1.0, 93.0, 27.0);
/// The inside of the bookshelf's back seen from the front, from one side
/// to the other and from the top (`t` = 0) to the floor: upright boards in
/// the shadow of the case, darkest under each shelf, a pale scar where the
/// fallen shelf stood.
pub const SHELF_BACK: Rect = Rect::new(95.0, 1.0, 127.0, 43.0);
/// One side of the crate seen straight on, from the floor (`t` = 1) to its
/// top: a corner post down each edge, a batten across the top and the
/// foot, a brace along [`CRATE_BRACE_LINE`], all nailed over horizontal
/// boards, one of them split.
pub const CRATE_SIDE: Rect = Rect::new(1.0, 29.0, 41.0, 63.0);
/// The crate's top seen from above over the square `CRATE_HALF +
/// CRATE_PROUD` either side, -Z at the top: the posts' sawn ends at the
/// corners, the battens' edges round the rim, three nailed boards, the
/// last ([`CRATE_SPRUNG`]) torn up and gone to the dark, straw-strewn
/// inside.
pub const CRATE_TOP: Rect = Rect::new(43.0, 29.0, 77.0, 63.0);
/// An old sawn end of a board or a leg: rings, checks and rot.
pub const END_GRAIN: Rect = Rect::new(79.0, 29.0, 93.0, 43.0);
/// A fresh break across a board: pale torn fibres round a rotten heart.
pub const BREAK: Rect = Rect::new(79.0, 45.0, 93.0, 59.0);
/// A strip of hoop iron, `s` along it and `t` across: rusted through.
pub const HOOP: Rect = Rect::new(95.0, 45.0, 127.0, 51.0);
/// Old parchment: `s` round a rolled scroll and `t` along it, a cord tied
/// round the middle; the bottom of it (`t` past 0.6) also serves as the
/// page edges of a book.
pub const PARCHMENT: Rect = Rect::new(95.0, 53.0, 127.0, 63.0);
/// Four old boards, `s` along the grain at [`BOARD_DENSITY`] and `t`
/// across [`BOARD_WIDTH`] of it: grey, split and rotting, worn on their
/// edges, nailed here and there. Any board takes a length of one.
pub const BOARDS: [Rect; 4] = [
    Rect::new(1.0, 65.0, 127.0, 74.0),
    Rect::new(1.0, 76.0, 127.0, 85.0),
    Rect::new(1.0, 87.0, 127.0, 96.0),
    Rect::new(1.0, 98.0, 127.0, 107.0),
];
/// A board snapped at both ends, stretched whole over a broken piece:
/// torn pale fibres at either end.
pub const BROKEN: Rect = Rect::new(1.0, 109.0, 127.0, 118.0);
/// Four books' spines, `s` from the head of the book (0) to its foot and
/// `t` across the spine: rotten leather in four dull colours, raised
/// bands, a faded gilt title panel, mould.
pub const SPINES: [Rect; 4] = [
    Rect::new(1.0, 120.0, 31.0, 127.0),
    Rect::new(33.0, 120.0, 63.0, 127.0),
    Rect::new(65.0, 120.0, 95.0, 127.0),
    Rect::new(97.0, 120.0, 127.0, 127.0),
];

// ---------------------------------------------------------------------------
// Measurements shared with the models, in metres (one unit is a tile).

/// How tall the barrel's staves stand, and how many there are.
pub const BARREL_HEIGHT: f32 = 0.44;
pub const BARREL_STAVES: usize = 12;
/// The barrel's outline from the floor up: heights and radii to the
/// staves' corners, bulging at the middle.
pub const BARREL_PROFILE: [(f32, f32); 7] = [
    (0.0, 0.13),
    (0.07, 0.149),
    (0.15, 0.161),
    (0.22, 0.165),
    (0.29, 0.161),
    (0.37, 0.149),
    (BARREL_HEIGHT, 0.13),
];
/// The iron hoops round the barrel: the bottom and top of each.
pub const BARREL_HOOPS: [(f32, f32); 4] =
    [(0.03, 0.06), (0.12, 0.145), (0.295, 0.32), (0.375, 0.405)];
/// The hoop rusted through and sprung loose.
pub const BARREL_BROKEN_HOOP: usize = 3;
/// How far the hoops stand proud of the staves at their middle.
pub const BARREL_HOOP_PROUD: f32 = 0.006;
/// The lid sits this far up, inside the staves' inner radius.
pub const BARREL_LID_Y: f32 = 0.405;
pub const BARREL_RIM: f32 = 0.117;
/// Half the square the lid's picture spans.
pub const BARREL_LID_HALF: f32 = 0.135;
/// Round the barrel at its middle, for painting the staves to size.
const BARREL_GIRTH: f32 = TAU * 0.153;

/// The crate's body: half its width and depth, and its height.
pub const CRATE_HALF: f32 = 0.19;
pub const CRATE_HEIGHT: f32 = 0.32;
/// How far the posts and battens stand proud of the boards.
pub const CRATE_PROUD: f32 = 0.015;
/// The corner posts' width on each side, the battens' height, and the
/// brace's width.
pub const CRATE_POST: f32 = 0.035;
pub const CRATE_BATTEN: f32 = 0.045;
pub const CRATE_BRACE: f32 = 0.05;
/// The brace's middle line on every side, from its foot to its head, as
/// (across from the left, up) seen from outside.
pub const CRATE_BRACE_LINE: ((f32, f32), (f32, f32)) = (
    (CRATE_POST, CRATE_BATTEN),
    (2.0 * CRATE_HALF - CRATE_POST, CRATE_HEIGHT - CRATE_BATTEN),
);
/// The top's boards run along X; the one at +Z is torn up.
pub const CRATE_TOP_BOARDS: usize = 3;
pub const CRATE_SPRUNG: usize = 2;

/// The bookshelf: half its width outside, its sides' thickness, height
/// and depth.
pub const SHELF_HALF: f32 = 0.35;
pub const SHELF_SIDE: f32 = 0.025;
pub const SHELF_HEIGHT: f32 = 0.9;
pub const SHELF_DEPTH: f32 = 0.2;
/// The top of each shelf, from the floor up; the one at [`SHELF_FALLEN`]
/// has come off its right-hand cleat and fallen in at a slant.
pub const SHELF_LEVELS: [f32; 3] = [0.08, 0.36, 0.63];
pub const SHELF_FALLEN: usize = 2;
/// Shelves' and the top's thickness.
pub const SHELF_BOARD: f32 = 0.025;

/// Texture units per metre along a board strip, and the width of board a
/// strip's height stands for.
pub const BOARD_DENSITY: f32 = 100.0;
pub const BOARD_WIDTH: f32 = 0.12;

// ---------------------------------------------------------------------------
// Painting helpers.

/// Timber noise units per metre: the grain's scale on every patch, as the
/// chest's.
const UNITS: f32 = 128.0;

const RUST: [f32; 3] = [0.34, 0.17, 0.085];
const MOULD: [f32; 3] = [0.2, 0.23, 0.14];
const DUST: [f32; 3] = [0.4, 0.38, 0.34];
/// The dark inside a crate or a barrel, or a gap between boards: deep
/// brown, never black.
const VOID: [f32; 3] = [0.085, 0.07, 0.055];
/// Wood freshly broken: paler than the weathered face.
const RAW: [f32; 3] = [0.5, 0.39, 0.26];
/// Rotten wood gone soft and dark.
const PUNK: [f32; 3] = [0.15, 0.115, 0.085];

/// Old timber at (`a` along the grain, `b` across it) in metres, on board
/// `id`, `across` from its middle line and `half` its half width: the
/// timber of the finishes, greyed with age and rotting in soft dark
/// patches drawn out along the grain.
fn old_wood(a: f32, b: f32, across: f32, half: f32, id: u32, seed: u32) -> [f32; 3] {
    const AGED: [f32; 3] = [0.33, 0.27, 0.2];
    let (au, bu) = (a * UNITS, b * UNITS);
    let raw = timber_at(au, bu, across * UNITS, half * UNITS, id, seed);
    let col = mix(raw, AGED, 0.4);
    let rot = patches(au * 0.5, bu, 5, 0.66, seed ^ 0x5107);
    mix(col, PUNK, 0.6 * rot)
}

/// Damp risen from the floor, `low` 1 at the foot fading to 0 above:
/// the wood darkens and mould gathers on it in ragged patches.
fn damp(col: [f32; 3], low: f32, x: f32, y: f32, seed: u32) -> [f32; 3] {
    if low <= 0.0 {
        return col;
    }
    let wet = low * (0.6 + 0.4 * fbm(x, y, 6, 3, seed));
    let col = scale(col, 1.0 - 0.45 * wet);
    let mould = patches(x, y, 9, 0.62 - 0.14 * low, seed ^ 1) * low;
    let green = scale(MOULD, 0.85 + 0.3 * noise(x, y, 64, seed ^ 2));
    mix(col, green, 0.5 * mould)
}

/// Shading for a raised piece lit from the upper left: distances in to
/// its left, right, top and bottom edges, `w` the worn bevel.
fn raised(dl: f32, dr: f32, dt: f32, db: f32, w: f32) -> f32 {
    let lit = 1.0 - smoothstep(0.0, w, dt.min(dl).max(0.0));
    let shade = 1.0 - smoothstep(0.0, w, db.min(dr).max(0.0));
    1.0 + 0.3 * lit - 0.4 * shade
}

/// The shade of a domed head of radius `r` at offset (`dx`, `dy`) from its
/// centre (picture space, y down), lit from the upper left; 1 off it.
fn stud(dx: f32, dy: f32, r: f32) -> f32 {
    let d = dx.hypot(dy) / r;
    if d >= 1.0 {
        let side = ((0.6 * dx + 0.8 * dy) / (r * d)).max(0.0);
        return 1.0 - 0.5 * side * (1.0 - smoothstep(1.0, 1.5, d));
    }
    let nz = (1.0 - d * d).sqrt();
    0.45 + (-0.45 * dx / r - 0.55 * dy / r + 0.7 * nz).max(0.0)
}

/// The offset from the nearest of a row of points `pitch` apart, the
/// first at `phase`.
fn nearest(v: f32, pitch: f32, phase: f32) -> f32 {
    v - (phase + ((v - phase) / pitch).round() * pitch)
}

/// A nail head of radius `r` over `col`, here at (`dx`, `dy`) from it in
/// metres (`dy` down the picture): a dark domed head, a dark ring where it
/// went in, rust bled round it and run down below.
fn nail(col: [f32; 3], dx: f32, dy: f32, r: f32, x: f32, y: f32) -> [f32; 3] {
    let d = dx.hypot(dy) / r;
    if d > 8.0 {
        return col;
    }
    if d < 1.0 {
        let head = scale(iron_at(x * 3.0, y * 3.0, 455), 0.7 * stud(dx, dy, r));
        return mix(head, RUST, 0.4 * noise(x, y, 128, 456));
    }
    let ring = 1.0 - smoothstep(1.0, 1.5, d);
    let halo = 1.0 - smoothstep(1.2, 2.6, d);
    let run = if dy > 0.0 {
        (1.0 - smoothstep(0.4, 1.1, dx.abs() / r)) * (1.0 - smoothstep(0.0, 7.0, dy / r))
    } else {
        0.0
    };
    let rust = (0.55 * halo).max(0.7 * run) * (0.6 + 0.4 * noise(x, y, 96, 457));
    scale(mix(col, RUST, rust), 1.0 - 0.5 * ring)
}

/// Dark iron crusted with rust in patches.
fn rusty_iron(x: f32, y: f32, seed: u32) -> [f32; 3] {
    let col = scale(iron_at(x, y, seed), 0.9);
    let crust = patches(x, y, 8, 0.5, seed ^ 3);
    let rust = scale(RUST, 0.75 + 0.45 * noise(x, y, 96, seed ^ 4));
    mix(col, rust, 0.6 * crust)
}

/// Where iron has rusted right through: crumbling dark rust over the dark
/// beneath.
const RUSTED_THROUGH: [f32; 3] = [0.12, 0.075, 0.05];

// ---------------------------------------------------------------------------
// The barrel.

fn staves(s: f32, t: f32, _x: f32, y: f32) -> [f32; 3] {
    let n = BARREL_STAVES as f32;
    let h = (1.0 - t) * BARREL_HEIGHT;
    // Noise across the patch runs once round its period, so the picture
    // meets itself at the back.
    let x = s * S;
    for (j, &(y0, y1)) in BARREL_HOOPS.iter().enumerate() {
        if (y0..=y1).contains(&h) {
            return barrel_hoop(j, s, h, x, y);
        }
    }
    let q = s * n;
    let i = q.floor().min(n - 1.0);
    let f = q - i;
    let width = BARREL_GIRTH / n;
    let edge = f.min(1.0 - f) * width;
    let id = i as u32;
    let mut col = old_wood(
        h + 0.41 * i,
        s * BARREL_GIRTH,
        (f - 0.5) * width,
        width / 2.0,
        id,
        401,
    );
    // Each stave rounded a little: lit along its left edge, shaded along
    // its right, a dark joint between, as wide as the staves have shrunk.
    let gap = 0.0035 + 0.002 * noise(x, y, 48, 402);
    let mut k = 0.86 + 0.14 * smoothstep(0.0, 0.025, edge);
    if f < 0.5 {
        k += 0.16 * (1.0 - smoothstep(gap, gap + 0.008, edge));
    } else {
        k -= 0.12 * (1.0 - smoothstep(gap, gap + 0.01, edge));
    }
    // One stave split along its grain between the lower hoops.
    if id == 4 {
        let wander = 0.06 * (noise(x, y, 8, 403) - 0.5);
        let crack = contour(0.5 + (f - 0.6 - wander) * 5.0, 0.012, 0.035)
            * smoothstep(0.07, 0.1, h)
            * (1.0 - smoothstep(0.26, 0.29, h));
        k *= 1.0 - 0.75 * crack;
    }
    col = scale(col, k);
    col = mix(col, VOID, 0.9 * (1.0 - smoothstep(gap * 0.4, gap, edge)));
    for (j, &(y0, y1)) in BARREL_HOOPS.iter().enumerate() {
        // The hoop's shadow just under it, and rust run down from it in
        // streaks.
        let below = y0 - h;
        if below > 0.0 && below < 0.12 {
            col = scale(col, 1.0 - 0.45 * (1.0 - smoothstep(0.0, 0.008, below)));
            let streak = smoothstep(0.45, 0.8, noise2(x, y, 64, 2, 410 + j as u32));
            let reach = 0.02 + 0.06 * noise(x, 0.0, 16, 420 + j as u32);
            col = mix(col, RUST, 0.75 * streak * (-below / reach).exp());
        }
        // Grime caught along its top.
        let above = h - y1;
        if above > 0.0 && above < 0.008 {
            col = scale(col, 0.75 + 0.25 * above / 0.008);
        }
    }
    col = damp(col, 1.0 - smoothstep(0.0, 0.14, h), x, y, 430);
    // The chime, the staves' top edge, worn pale.
    col = scale(
        col,
        1.0 + 0.22 * smoothstep(BARREL_HEIGHT - 0.016, BARREL_HEIGHT, h),
    );
    scale(col, 1.0 + 0.2 * grit(x, y, 431))
}

/// Hoop `j` at height `h`, `s` round the barrel.
fn barrel_hoop(j: usize, s: f32, h: f32, x: f32, y: f32) -> [f32; 3] {
    let (y0, y1) = BARREL_HOOPS[j];
    let seed = 440 + 7 * j as u32;
    let col = rusty_iron(x, y * 2.0, seed);
    let mut k = raised(1.0, 1.0, y1 - h, h - y0, 0.005);
    // A rivet where the hoop's ends were joined.
    let at = 0.13 + 0.29 * j as f32;
    let dx = ((s - at + 0.5).rem_euclid(1.0) - 0.5) * BARREL_GIRTH;
    k *= stud(dx, (y0 + y1) / 2.0 - h, 0.0045);
    let col = scale(col, k * (1.0 + 0.2 * grit(x, y, seed ^ 5)));
    // Rusted through in places, the broken hoop most of all.
    let level = if j == BARREL_BROKEN_HOOP { 0.56 } else { 0.68 };
    let hole = patches(x, y * 3.0, 10, level, seed ^ 9);
    mix(col, RUSTED_THROUGH, 0.9 * hole)
}

fn barrel_lid(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let half = BARREL_LID_HALF;
    let (px, pz) = ((2.0 * s - 1.0) * half, (2.0 * t - 1.0) * half);
    let r = px.hypot(pz);
    let rim = BARREL_RIM;
    let g = grit(x, y, 461);
    let col = if r > rim {
        // The staves' ends round the rim: end grain in arcs, a joint
        // between each, the outer edge worn pale and the inner falling
        // into shadow. The joints sit where the model's staves meet.
        let n = BARREL_STAVES as f32;
        let a = px.atan2(-pz).rem_euclid(TAU);
        let q = a / TAU * n;
        let i = q.floor();
        let f = q - i;
        let wob = 6.0 * noise(x, y, 16, 462 + i as u32);
        let rings = 0.5 + 0.5 * (r * 700.0 + wob).sin();
        let mut col = mix(mix(BARK, UMBER, 0.4), mix(UMBER, SOOT, 0.4), 0.55 * rings);
        let edge = f.min(1.0 - f) * (TAU * r / n);
        col = mix(col, VOID, 0.85 * (1.0 - smoothstep(0.002, 0.004, edge)));
        let outer = BARREL_PROFILE[BARREL_PROFILE.len() - 1].1;
        let k = 1.0 + 0.25 * smoothstep(outer - 0.007, outer, r)
            - 0.4 * (1.0 - smoothstep(rim, rim + 0.006, r));
        scale(col, k)
    } else {
        // The sunken lid: four boards across, one broken through.
        let w = 2.0 * rim / 4.0;
        let b = ((pz + rim) / w).floor().clamp(0.0, 3.0);
        let across = pz + rim - (b + 0.5) * w;
        let mut col = old_wood(px + 0.6 * b, pz, across, w / 2.0, 470 + b as u32, 471);
        let e = w / 2.0 - across.abs();
        let gap = 0.002 + 0.002 * noise(x, y, 40, 472);
        col = scale(col, 0.85 + 0.15 * smoothstep(gap, gap + 0.01, e));
        col = mix(col, VOID, 0.9 * (1.0 - smoothstep(gap * 0.5, gap, e)));
        col = mix(col, DUST, 0.35 * patches(x, y, 7, 0.52, 474));
        col = mix(col, MOULD, 0.4 * patches(x, y, 11, 0.64, 475));
        if b == 3.0 {
            let jag = 0.012 * (noise(x, y, 24, 473) - 0.5);
            let inside = (px + 0.02 + jag).min(0.045 + jag - px);
            if inside > 0.0 {
                let deep = smoothstep(0.0, 0.02, inside.min(e));
                col = scale(VOID, 1.15 - 0.3 * deep);
            } else if inside > -0.006 {
                col = mix(col, RAW, 0.55);
            }
        }
        // The rim's shadow over the lid's edge.
        scale(col, 0.55 + 0.45 * smoothstep(0.0, 0.022, rim - r))
    };
    scale(col, 1.0 + 0.2 * g)
}

// ---------------------------------------------------------------------------
// The crate.

#[derive(Debug, Clone, Copy, PartialEq)]
enum Part {
    Post,
    Batten,
    Brace,
    Board,
}

/// How far along the brace's middle line a point (`u` across, `h` up) on
/// a side is from its foot, and how far below the line.
fn brace_at(u: f32, h: f32) -> (f32, f32) {
    let ((u0, h0), (u1, h1)) = CRATE_BRACE_LINE;
    let (du, dh) = (u1 - u0, h1 - h0);
    let len = du.hypot(dh);
    let (pu, ph) = (u - u0, h - h0);
    ((pu * du + ph * dh) / len, (pu * dh - ph * du) / len)
}

/// What a crate's side is at `u` across and `h` up.
fn crate_part(u: f32, h: f32) -> Part {
    let w = 2.0 * CRATE_HALF;
    if u < CRATE_POST || u > w - CRATE_POST {
        Part::Post
    } else if h < CRATE_BATTEN || h > CRATE_HEIGHT - CRATE_BATTEN {
        Part::Batten
    } else if brace_at(u, h).1.abs() < CRATE_BRACE / 2.0 {
        Part::Brace
    } else {
        Part::Board
    }
}

/// Where the nails are on each side, as (across, up).
fn crate_nails() -> [(f32, f32); 19] {
    let w = 2.0 * CRATE_HALF;
    let bh = CRATE_HEIGHT / 5.0;
    let (b0, b1) = (CRATE_BATTEN / 2.0, CRATE_HEIGHT - CRATE_BATTEN / 2.0);
    let ((u0, h0), (u1, h1)) = CRATE_BRACE_LINE;
    let on_brace = |f: f32| (u0 + (u1 - u0) * f, h0 + (h1 - h0) * f);
    let (l, r) = (CRATE_POST / 2.0, w - CRATE_POST / 2.0);
    let (bl, bm, br) = (CRATE_POST + 0.02, w / 2.0, w - CRATE_POST - 0.02);
    [
        (l, 0.5 * bh),
        (l, 1.5 * bh),
        (l, 2.5 * bh),
        (l, 3.5 * bh),
        (l, 4.5 * bh),
        (r, 0.5 * bh),
        (r, 1.5 * bh),
        (r, 2.5 * bh),
        (r, 3.5 * bh),
        (r, 4.5 * bh),
        (bl, b0),
        (bm, b0),
        (br, b0),
        (bl, b1),
        (bm, b1),
        (br, b1),
        on_brace(0.2),
        on_brace(0.5),
        on_brace(0.8),
    ]
}

fn crate_side(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let w = 2.0 * CRATE_HALF;
    let (u, h) = (s * w, (1.0 - t) * CRATE_HEIGHT);
    let top = CRATE_HEIGHT - CRATE_BATTEN;
    let mut col = match crate_part(u, h) {
        Part::Post => {
            let right = u > w / 2.0;
            let (dl, dr, mid) = if right {
                (u - (w - CRATE_POST), w - u, w - CRATE_POST / 2.0)
            } else {
                (u, CRATE_POST - u, CRATE_POST / 2.0)
            };
            let col = old_wood(
                h + if right { 1.7 } else { 0.0 },
                u,
                u - mid,
                CRATE_POST / 2.0,
                510 + right as u32,
                511,
            );
            scale(col, raised(dl, dr, CRATE_HEIGHT - h, h, 0.006))
        }
        Part::Batten => {
            let upper = h > top;
            let (y0, y1) = if upper {
                (top, CRATE_HEIGHT)
            } else {
                (0.0, CRATE_BATTEN)
            };
            let col = old_wood(
                u + if upper { 2.3 } else { 0.9 },
                h,
                h - (y0 + y1) / 2.0,
                CRATE_BATTEN / 2.0,
                520 + upper as u32,
                521,
            );
            scale(
                col,
                raised(u - CRATE_POST, w - CRATE_POST - u, y1 - h, h - y0, 0.006),
            )
        }
        Part::Brace => {
            let (along, off) = brace_at(u, h);
            let half = CRATE_BRACE / 2.0;
            let col = old_wood(along + 3.1, off, off, half, 530, 531);
            scale(col, raised(1.0, 1.0, half + off, half - off, 0.006))
        }
        Part::Board => {
            let bh = CRATE_HEIGHT / 5.0;
            let b = (h / bh).floor().min(4.0);
            let across = h - (b + 0.5) * bh;
            let mut col = old_wood(u + 0.7 * b, h, across, bh / 2.0, 540 + b as u32, 541);
            let e = bh / 2.0 - across.abs();
            let gap = 0.0025 + 0.002 * noise(x, y, 40, 542);
            col = scale(col, 0.82 + 0.18 * smoothstep(gap, gap + 0.008, e));
            col = mix(col, VOID, 0.9 * (1.0 - smoothstep(gap * 0.5, gap, e)));
            // One board split along its grain, its lip lifting.
            if b == 2.0 {
                let line = across - 0.006 - 0.004 * (noise(x, y, 10, 543) - 0.5);
                let reach = smoothstep(0.04, 0.07, u) * (1.0 - smoothstep(0.24, 0.28, u));
                let crack = (1.0 - smoothstep(0.0015, 0.003, line.abs())) * reach;
                let lip = smoothstep(0.002, 0.004, -line) * (1.0 - smoothstep(0.004, 0.008, -line));
                col = scale(col, (1.0 - 0.8 * crack) * (1.0 + 0.2 * lip * reach));
            }
            // The frame's shadow down and to the right, and grime against
            // it.
            let o = 0.008;
            if crate_part(u - o, h + o) != Part::Board {
                col = scale(col, 0.55);
            }
            let near = [(0.014, 0.0), (-0.014, 0.0), (0.0, 0.014), (0.0, -0.014)]
                .iter()
                .filter(|(a, c)| crate_part(u + a, h + c) != Part::Board)
                .count();
            scale(col, 1.0 - 0.08 * near as f32)
        }
    };
    for (nu, nh) in crate_nails() {
        col = nail(col, u - nu, nh - h, 0.007, x, y);
    }
    col = damp(col, 1.0 - smoothstep(0.0, 0.1, h), x, y, 550);
    scale(col, 1.0 + 0.2 * grit(x, y, 551))
}

fn crate_top(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let hw = CRATE_HALF;
    let r = hw + CRATE_PROUD;
    let (px, pz) = ((2.0 * s - 1.0) * r, (2.0 * t - 1.0) * r);
    let (ax, az) = (px.abs(), pz.abs());
    let post = hw - CRATE_POST;
    let col = if ax > post && az > post {
        // The corner posts' sawn ends.
        end_grain_at(
            (ax - post) / (r - post),
            (az - post) / (r - post),
            x,
            y,
            562,
        )
    } else if ax > hw || az > hw {
        // The battens' top edges round the rim, a dark line where they
        // meet the boards.
        let (along, out) = if ax > hw { (pz, ax) } else { (px, az) };
        let col = old_wood(along + 1.3, out, out - hw, CRATE_PROUD / 2.0, 563, 564);
        scale(col, 0.95 - 0.5 * (1.0 - smoothstep(0.0, 0.003, out - hw)))
    } else {
        let bw = 2.0 * hw / CRATE_TOP_BOARDS as f32;
        let b = ((pz + hw) / bw)
            .floor()
            .clamp(0.0, CRATE_TOP_BOARDS as f32 - 1.0);
        let across = pz + hw - (b + 0.5) * bw;
        let e = bw / 2.0 - across.abs();
        if b as usize == CRATE_SPRUNG {
            // The board torn up: the dark inside, old straw in it.
            let (straw, _) = strokes(x, y, 18, 571, 0.75, 0.45, 0.8, (0.4, 1.2));
            let deep = smoothstep(0.0, 0.04, e.min(hw - ax));
            let col = scale(VOID, 1.25 - 0.35 * deep);
            mix(
                col,
                scale(OCHRE, 0.42 + 0.2 * noise(x, y, 64, 572)),
                0.7 * straw * (1.0 - 0.6 * deep),
            )
        } else {
            let mut col = old_wood(px + 0.8 * b, pz, across, bw / 2.0, 580 + b as u32, 581);
            let gap = 0.0025 + 0.002 * noise(x, y, 40, 582);
            col = scale(col, 0.82 + 0.18 * smoothstep(gap, gap + 0.01, e));
            col = mix(col, VOID, 0.9 * (1.0 - smoothstep(gap * 0.5, gap, e)));
            let centre = -hw + (b + 0.5) * bw;
            for nx in [-(hw - 0.022), hw - 0.022] {
                for nz in [centre - 0.03, centre + 0.03] {
                    col = nail(col, px - nx, pz - nz, 0.007, x, y);
                }
            }
            col
        }
    };
    let col = mix(col, DUST, 0.3 * patches(x, y, 6, 0.5, 590));
    scale(col, 1.0 + 0.2 * grit(x, y, 591))
}

// ---------------------------------------------------------------------------
// Ends and breaks.

/// An old sawn end at (`s`, `t`) across it: rings arcing round a pith off
/// past one corner, a few checks running out from it, rot, the arrises
/// worn.
fn end_grain_at(s: f32, t: f32, x: f32, y: f32, seed: u32) -> [f32; 3] {
    let (cx, cy) = (-0.4 + 0.3 * rand(seed, 0, 1), 1.35);
    let (dx, dy) = (s - cx, t - cy);
    let r = dx.hypot(dy);
    let wob = 0.06 * (fbm(x, y, 8, 3, seed) - 0.5);
    let f = (r + wob) * 9.0;
    let ring = smoothstep(0.55, 0.95, f - f.floor());
    let mut col = mix(mix(BARK, OCHRE, 0.12), mix(UMBER, SOOT, 0.45), 0.7 * ring);
    let angle = dy.atan2(dx);
    let mut check: f32 = 0.0;
    for c in 0..3u32 {
        let a = -2.2 + 0.45 * c as f32 + 0.25 * rand(seed, c, 2);
        let off = ((angle - a) * r).abs();
        check = check.max(1.0 - smoothstep(0.008, 0.02, off));
    }
    col = scale(col, 1.0 - 0.65 * check);
    col = mix(col, PUNK, 0.6 * patches(x, y, 8, 0.6, seed ^ 3));
    let e = s.min(1.0 - s).min(t.min(1.0 - t));
    col = scale(col, 0.82 + 0.3 * (1.0 - smoothstep(0.0, 0.12, e)));
    scale(col, 1.0 + 0.22 * grit(x, y, seed ^ 4))
}

fn end_grain(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    end_grain_at(s, t, x, y, 600)
}

/// A fresh break: torn fibres standing in ridges, paler than the old
/// face, round a dark rotten heart, the old weathered surface round its
/// edge.
fn fresh_break(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let fibre = 0.6 * noise2(x, y, 64, 6, 601) + 0.4 * noise2(x, y, 128, 12, 602);
    let mut col = mix(scale(RAW, 0.62), scale(RAW, 1.1), fibre);
    col = mix(col, PUNK, 0.65 * patches(x, y, 6, 0.66, 603));
    let e = s.min(1.0 - s).min(t.min(1.0 - t));
    col = mix(col, mix(BARK, UMBER, 0.4), 1.0 - smoothstep(0.05, 0.14, e));
    scale(col, 1.0 + 0.25 * grit(x, y, 604))
}

// ---------------------------------------------------------------------------
// Boards.

/// Old board `k` (one of [`BOARDS`]), or with `broken` the snapped piece.
fn plank(k: u32, broken: bool, s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let len = (BOARDS[0].width()) / BOARD_DENSITY;
    let a = s * len;
    let across = (t - 0.5) * BOARD_WIDTH;
    let seed = 610 + 10 * k;
    let mut col = old_wood(
        a + 1.9 * k as f32,
        t * BOARD_WIDTH,
        across,
        BOARD_WIDTH / 2.0,
        k + 3,
        seed,
    );
    // Worn, rounded arrises: a pale lip, and a dark line of dirt at the
    // very edge.
    let e = t.min(1.0 - t) * BOARD_WIDTH;
    col = scale(
        col,
        1.0 + 0.18 * (1.0 - smoothstep(0.004, 0.014, e)) - 0.35 * (1.0 - smoothstep(0.0, 0.005, e)),
    );
    // Nails where it was fixed, every so often.
    let pitch = 0.27 + 0.04 * k as f32;
    let nu = nearest(a, pitch, 0.05 + 0.03 * k as f32);
    for nt in [0.28, 0.72] {
        col = nail(col, nu, (t - nt) * BOARD_WIDTH, 0.006, x, y);
    }
    // Damp in patches along it.
    let wet = patches(x, y, 5, 0.6, seed + 1);
    col = damp(col, 0.6 * wet, x, y, seed + 2);
    if broken {
        // Both ends snapped: pale torn fibres, the break ragged across.
        let jag = 0.06 + 0.05 * noise2(x, y, 4, 64, 631);
        let end = s.min(1.0 - s);
        let torn = 1.0 - smoothstep(jag, jag + 0.012, end);
        let fibres = noise2(x, y, 6, 96, 632);
        let raw = scale(RAW, 0.55 + 0.6 * fibres);
        col = mix(col, raw, torn);
        col = scale(col, 1.0 - 0.35 * torn * smoothstep(0.6, 0.8, 1.0 - fibres));
    }
    scale(col, 1.0 + 0.2 * grit(x, y, seed + 3))
}

// ---------------------------------------------------------------------------
// The bookshelf.

fn shelf_back(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let inner = SHELF_HALF - SHELF_SIDE;
    let (u, h) = (s * 2.0 * inner, (1.0 - t) * SHELF_HEIGHT);
    let bw = 2.0 * inner / 4.0;
    let b = (u / bw).floor().min(3.0);
    let across = u - (b + 0.5) * bw;
    let mut col = old_wood(h + 1.1 * b, u, across, bw / 2.0, 650 + b as u32, 651);
    let e = bw / 2.0 - across.abs();
    let gap = 0.005 + 0.003 * noise(x, y, 40, 652);
    col = scale(col, 0.85 + 0.15 * smoothstep(gap, gap + 0.015, e));
    col = mix(col, VOID, 0.9 * (1.0 - smoothstep(gap * 0.5, gap, e)));
    // Deep in the case, and darkest under each shelf and the top.
    let mut k = 0.62;
    let top = SHELF_HEIGHT - SHELF_BOARD;
    k *= 1.0 - 0.5 * (1.0 - smoothstep(0.0, 0.1, top - h));
    for (i, &level) in SHELF_LEVELS.iter().enumerate() {
        let under = level - SHELF_BOARD - h;
        if i == SHELF_FALLEN {
            // A pale scar where the shelf stood, and its nail holes.
            let scar = smoothstep(-0.004, 0.0, -under) * (1.0 - smoothstep(0.022, 0.03, -under));
            k *= 1.0 + 0.4 * scar * (0.7 + 0.3 * noise(x, y, 64, 653));
        } else if under > 0.0 {
            k *= 1.0 - 0.5 * (1.0 - smoothstep(0.0, 0.09, under));
        }
        // Dust and droppings along the back of each shelf.
        let above = h - level;
        if above > 0.0 && above < 0.02 {
            col = mix(col, DUST, 0.4 * (1.0 - above / 0.02));
        }
    }
    col = scale(col, k);
    // One board split from the top.
    if b == 1.0 {
        let line = across + 0.02 + 0.01 * (noise(x, y, 6, 654) - 0.5);
        let crack = (1.0 - smoothstep(0.002, 0.005, line.abs())) * smoothstep(0.45, 0.55, h);
        col = mix(col, VOID, 0.85 * crack);
    }
    col = damp(col, 1.0 - smoothstep(0.0, 0.2, h), x, y, 655);
    scale(col, 1.0 + 0.2 * grit(x, y, 656))
}

/// Rotten leather for each book's binding: oxblood, olive, brown and a
/// grey once blue.
const COVERS: [[f32; 3]; 4] = [
    [0.3, 0.14, 0.1],
    [0.25, 0.24, 0.15],
    [0.3, 0.21, 0.13],
    [0.2, 0.2, 0.2],
];

fn spine(k: usize, s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let seed = 700 + 10 * k as u32;
    let hide = leather_at(x * 2.0, y * 2.0, seed);
    let lum = (0.3 * hide[0] + 0.59 * hide[1] + 0.11 * hide[2]) / 0.22;
    let mut col = scale(COVERS[k], lum.clamp(0.45, 1.5));
    // A rounded spine, lighter along the middle.
    let mut shade = 0.62 + 0.42 * (t * PI).sin();
    // Raised bands across it, lit above and shadowed below.
    for c in [0.1, 0.19, 0.81, 0.9] {
        let d = (s - c) / 0.025;
        if d.abs() < 1.0 {
            shade *= 1.0 + 0.3 * (1.0 - d.abs()) - 0.35 * smoothstep(0.3, 1.0, d);
        }
    }
    // The title panel, its gilt faded and flaking.
    if (0.28..0.5).contains(&s) {
        let flake = patches(x, y, 16, 0.5, seed + 1);
        let border = 1.0 - smoothstep(0.0, 0.015, (s - 0.28).min(0.5 - s));
        col = mix(col, scale(OCHRE, 0.75), 0.55 * (1.0 - flake).max(border));
    }
    // Head and tail scuffed through to pale, mould blooming, cracks.
    let e = s.min(1.0 - s);
    col = mix(
        col,
        scale(OCHRE, 0.55),
        0.6 * (1.0 - smoothstep(0.0, 0.05, e)),
    );
    col = mix(
        col,
        [0.38, 0.4, 0.31],
        0.5 * patches(x, y, 12, 0.6, seed + 2),
    );
    let (crack, _) = strokes(x, y, 20, seed + 3, 0.5, 0.4, 0.4, (PI / 2.0, 0.4));
    shade *= 1.0 - 0.4 * crack;
    scale(col, shade * (1.0 + 0.2 * grit(x, y, seed + 4)))
}

fn parchment(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let g = grit(x, y, 801);
    let (wx, wy) = warp(x, y, 6.0, 802);
    let stain = smoothstep(0.5, 0.72, fbm(wx, wy, 8, 4, 803) + 0.1 * g);
    let mut col = scale(mix(BONE, OCHRE, 0.3 + 0.5 * stain), 0.8);
    // Leaves rolled or bound one on the next: fine lines along `s`.
    let mut k = 0.82 + 0.28 * noise2(x, y, 3, 128, 804);
    // Foxing.
    let spot = cells(x, y, 30, 805);
    if rand(spot.id, 0, 805) < 0.3 {
        col = mix(col, BARK, 0.6 * (1.0 - smoothstep(0.1, 0.25, spot.f1)));
    }
    // A cord tied round the middle.
    if (t - 0.48).abs() < 0.05 {
        let twist = 0.6 + 0.4 * ((s * 60.0 + t * 30.0) * PI).sin();
        col = scale([0.26, 0.13, 0.08], twist);
        k = 1.0;
    }
    let e = t.min(1.0 - t);
    k *= 0.6 + 0.4 * smoothstep(0.0, 0.12, e);
    scale(col, k * (1.0 + 0.15 * g))
}

fn hoop_strip(_s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let col = rusty_iron(x * 2.0, y * 2.0, 820);
    let k = raised(1.0, 1.0, t, 1.0 - t, 0.2);
    let col = scale(col, k * (1.0 + 0.2 * grit(x, y, 821)));
    let hole = patches(x, y * 3.0, 10, 0.62, 822);
    mix(col, RUSTED_THROUGH, 0.9 * hole)
}

// ---------------------------------------------------------------------------
// The sheet.

type Paint = Box<dyn Fn(f32, f32, f32, f32) -> [f32; 3]>;

/// Painted detail for the woodwork that stands about the dungeon.
pub fn props() -> Image {
    let boards: Vec<Paint> = (0..4u32)
        .map(|k| Box::new(move |s, t, x, y| plank(k, false, s, t, x, y)) as Paint)
        .collect();
    let spines: Vec<Paint> = (0..4usize)
        .map(|k| Box::new(move |s, t, x, y| spine(k, s, t, x, y)) as Paint)
        .collect();
    let broken = |s, t, x, y| plank(1, true, s, t, x, y);
    let mut list: Vec<(Rect, Painter)> = vec![
        (STAVES, &staves),
        (BARREL_LID, &barrel_lid),
        (SHELF_BACK, &shelf_back),
        (CRATE_SIDE, &crate_side),
        (CRATE_TOP, &crate_top),
        (END_GRAIN, &end_grain),
        (BREAK, &fresh_break),
        (HOOP, &hoop_strip),
        (PARCHMENT, &parchment),
        (BROKEN, &broken),
    ];
    for (k, paint) in boards.iter().enumerate() {
        list.push((BOARDS[k], paint.as_ref()));
    }
    for (k, paint) in spines.iter().enumerate() {
        list.push((SPINES[k], paint.as_ref()));
    }
    patchwork(&list)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn every_patch() -> Vec<Rect> {
        let mut all = vec![
            STAVES, BARREL_LID, SHELF_BACK, CRATE_SIDE, CRATE_TOP, END_GRAIN, BREAK, HOOP,
            PARCHMENT, BROKEN,
        ];
        all.extend(BOARDS);
        all.extend(SPINES);
        all
    }

    fn luma(p: [u8; 4]) -> f32 {
        0.299 * f32::from(p[0]) + 0.587 * f32::from(p[1]) + 0.114 * f32::from(p[2])
    }

    /// Mean brightness over the fractions `s0..s1` and `t0..t1` of `r`.
    fn mean(img: &Image, r: Rect, (s0, s1): (f32, f32), (t0, t1): (f32, f32)) -> f32 {
        let mut sum = 0.0;
        for i in 0..16 {
            for j in 0..16 {
                let [u, v] = r.uv(
                    s0 + (s1 - s0) * i as f32 / 15.0,
                    t0 + (t1 - t0) * j as f32 / 15.0,
                );
                sum += luma(img.get((u * SIZE as f32) as u32, (v * SIZE as f32) as u32));
            }
        }
        sum / 256.0
    }

    #[test]
    fn patches_stay_on_the_sheet_and_apart() {
        let all = every_patch();
        for (i, a) in all.iter().enumerate() {
            assert!(a.x0 >= 1.0 && a.y0 >= 1.0 && a.x1 <= S - 1.0 && a.y1 <= S - 1.0);
            assert!(a.width() >= 6.0 && a.height() >= 6.0, "{a:?}");
            for b in &all[i + 1..] {
                let apart = a.x1 + 2.0 <= b.x0
                    || b.x1 + 2.0 <= a.x0
                    || a.y1 + 2.0 <= b.y0
                    || b.y1 + 2.0 <= a.y0;
                assert!(apart, "{a:?} and {b:?} overlap");
            }
        }
    }

    #[test]
    fn the_sheet_is_opaque_and_never_black_or_white() {
        let img = props();
        assert_eq!((img.width, img.height), (SIZE, SIZE));
        for p in &img.pixels {
            assert_eq!(p[3], 255);
            assert!(p[..3].iter().any(|&c| c > 6), "pure black {p:?}");
            assert!(p[..3].iter().any(|&c| c < 245), "pure white {p:?}");
        }
        // Old wood in the dark: low to middling, never bright.
        let all = luma_mean(&img);
        assert!((35.0..110.0).contains(&all), "mean {all}");
    }

    fn luma_mean(img: &Image) -> f32 {
        img.pixels.iter().map(|&p| luma(p)).sum::<f32>() / img.pixels.len() as f32
    }

    #[test]
    fn joints_holes_and_hoops_are_painted_where_the_models_put_them() {
        let img = props();
        let n = BARREL_STAVES as f32;
        // Stave joints are darker than the middles of the staves, between
        // the hoops.
        let (t0, t1) = (
            1.0 - BARREL_HOOPS[2].0 / BARREL_HEIGHT + 0.08,
            1.0 - BARREL_HOOPS[1].1 / BARREL_HEIGHT - 0.08,
        );
        let mut joints = 0.0;
        let mut middles = 0.0;
        for i in 1..BARREL_STAVES {
            let j = i as f32 / n;
            joints += mean(&img, STAVES, (j - 0.002, j + 0.002), (t0, t1));
            middles += mean(&img, STAVES, (j + 0.3 / n, j + 0.6 / n), (t0, t1));
        }
        assert!(joints < 0.8 * middles, "joints {joints}, middles {middles}");
        // The wrapped staves meet round the back: both edges are a joint.
        let (a, b) = (
            mean(&img, STAVES, (0.0, 0.0), (t0, t1)),
            mean(&img, STAVES, (1.0, 1.0), (t0, t1)),
        );
        assert!((a - b).abs() < 25.0, "{a} vs {b}");
        // The crate's torn-up board is a dark hole beside its neighbour.
        let third = 1.0 / CRATE_TOP_BOARDS as f32;
        let hole = mean(
            &img,
            CRATE_TOP,
            (0.3, 0.7),
            (1.0 - 0.8 * third, 1.0 - 0.3 * third),
        );
        let board = mean(
            &img,
            CRATE_TOP,
            (0.3, 0.7),
            (0.5 - 0.3 * third, 0.5 + 0.3 * third),
        );
        assert!(hole < 0.6 * board, "hole {hole}, board {board}");
        // A fresh break is paler than an old sawn end.
        let fresh = mean(&img, BREAK, (0.25, 0.75), (0.25, 0.75));
        let old = mean(&img, END_GRAIN, (0.25, 0.75), (0.25, 0.75));
        assert!(fresh > old + 8.0, "fresh {fresh}, old {old}");
        // The back of the bookshelf is in the case's shadow.
        let back = mean(&img, SHELF_BACK, (0.1, 0.9), (0.1, 0.9));
        let side = mean(&img, BOARDS[0], (0.1, 0.9), (0.2, 0.8));
        assert!(back < side, "back {back}, board {side}");
    }
}
