//! The gaoler's skin: one picture, cut into patches that the model lays over
//! its parts, and over the hook he throws. As for the other creatures, each
//! patch's rectangle is a constant here, shared with the model.
//!
//! A living man gone to seed in a cellar: sallow, stubbled flesh where any
//! of him shows, a hood and mantle of leather black with grease, a padded
//! coat the colour of dust, and over it a slaughterman's apron, stiff and
//! brown with what has dried on it. His iron is dull and rusting. Tarnished
//! brass, the keys at his belt and what buckles him in, is his one accent.

use super::{
    brute::{
        At, GORE, Patch, RUST, band, blob, blood, flesh, grit, hide, metal, patched, rivet,
        segment, stitches, worn,
    },
    *,
};

// ---------------------------------------------------------------------------
// The patches.

/// The coat's body, as a mirrored half: its left edge the spine, its right
/// the breastbone, its top the neck and its bottom the hips.
pub const COAT: Rect = Rect::new(0.0, 0.0, 40.0, 40.0);
/// The apron from the front, bib to hem.
pub const APRON: Rect = Rect::new(42.0, 0.0, 74.0, 50.0);
/// The hood, wrapped all the way round, the slit for his eyes in the middle.
pub const HOOD: Rect = Rect::new(76.0, 0.0, 128.0, 28.0);
/// The iron half-mask over his nose and jaw, wrapped round the front.
pub const MASK: Rect = Rect::new(76.0, 30.0, 106.0, 44.0);
/// The limp point of the hood, laid along it from its root.
pub const POINT: Rect = Rect::new(108.0, 30.0, 128.0, 44.0);
/// The hood's mantle over his shoulders, as a mirrored half: spine on the
/// left, throat on the right.
pub const MANTLE: Rect = Rect::new(0.0, 42.0, 40.0, 58.0);
/// The skirt of the coat below the belt, as a mirrored half.
pub const SKIRT: Rect = Rect::new(0.0, 60.0, 40.0, 78.0);
/// The padded sleeve of an upper arm, wrapped round it: shoulder at the top.
pub const SLEEVE: Rect = Rect::new(42.0, 52.0, 74.0, 70.0);
/// The forearm, wrapped round: the rolled cuff at the top, bare below it, a
/// leather bracer to the wrist.
pub const FOREARM: Rect = Rect::new(76.0, 46.0, 106.0, 66.0);
/// The fist, wrapped round: wrist at the top, knuckles at the bottom.
pub const FIST: Rect = Rect::new(108.0, 46.0, 128.0, 58.0);
/// The belt, as a mirrored half: back on the left, the buckle on the right.
pub const BELT: Rect = Rect::new(0.0, 80.0, 40.0, 86.0);
/// The thigh, wrapped round: hip at the top.
pub const THIGH: Rect = Rect::new(42.0, 72.0, 74.0, 88.0);
/// The leg of a boot, wrapped round: its turned-down top at the top.
pub const BOOT: Rect = Rect::new(76.0, 68.0, 106.0, 86.0);
/// The foot of a boot, wrapped round: toe at the top, heel at the bottom.
pub const FOOT: Rect = Rect::new(76.0, 88.0, 102.0, 102.0);
/// The cleaver's blade from the side: the handle at the left, the ground
/// edge along the bottom.
pub const CLEAVER: Rect = Rect::new(0.0, 88.0, 36.0, 108.0);
/// The cleaver's handle, wrapped round it.
pub const HAFT: Rect = Rect::new(108.0, 60.0, 117.0, 78.0);
/// Dull worn iron, for small fittings.
pub const IRON: Rect = Rect::new(119.0, 60.0, 128.0, 68.0);
/// Tarnished brass, for his keys.
pub const BRASS: Rect = Rect::new(119.0, 70.0, 128.0, 78.0);
/// A length of chain, laid along it: a run of links, lit along their backs.
pub const CHAIN: Rect = Rect::new(38.0, 90.0, 74.0, 97.0);
/// The hook, laid along it from its eye to its point.
pub const HOOK: Rect = Rect::new(38.0, 99.0, 74.0, 107.0);

/// How many links the picture of a chain has along it.
pub const LINKS: f32 = 9.0;

/// Where the hood is laid: the height of its foot and of its crown.
pub const HOOD_SPAN: [f32; 2] = [0.835, 1.045];
/// The slit he looks out of: the height of its middle, half its height, and
/// how far round it goes either way, in radians.
pub const SLIT: [f32; 3] = [0.952, 0.015, 0.85];
/// Where the apron is laid: half its width, its top and its bottom.
pub const APRON_SPAN: [f32; 3] = [0.2, 0.775, 0.2];

/// Every patch of the gaoler's skin.
#[cfg(test)]
const PATCHES: [Rect; 20] = [
    COAT, APRON, HOOD, MASK, POINT, MANTLE, SKIRT, SLEEVE, FOREARM, FIST, BELT, THIGH, BOOT, FOOT,
    CLEAVER, HAFT, IRON, BRASS, CHAIN, HOOK,
];

/// The gaoler's skin.
pub fn gaoler_skin() -> Image {
    patched(&[
        Patch::new(COAT, false, coat),
        Patch::new(APRON, false, apron),
        Patch::new(HOOD, true, hood),
        Patch::new(MASK, false, mask),
        Patch::new(POINT, false, point),
        Patch::new(MANTLE, false, mantle),
        Patch::new(SKIRT, false, skirt),
        Patch::new(SLEEVE, true, sleeve),
        Patch::new(FOREARM, true, forearm),
        Patch::new(FIST, true, fist),
        Patch::new(BELT, false, belt),
        Patch::new(THIGH, true, thigh),
        Patch::new(BOOT, true, boot),
        Patch::new(FOOT, true, foot),
        Patch::new(CLEAVER, false, cleaver),
        Patch::new(HAFT, true, haft),
        Patch::new(IRON, false, |a| metal(a, IRON_COLOUR, 0.45, 1901)),
        Patch::new(BRASS, false, brass),
        Patch::new(CHAIN, false, chain),
        Patch::new(HOOK, false, hook),
    ])
}

// ---------------------------------------------------------------------------
// The gaoler's colours.

const FLESH: [f32; 3] = [0.5, 0.385, 0.29];
const PADDED: [f32; 3] = [0.37, 0.325, 0.24];
const APRON_HIDE: [f32; 3] = [0.28, 0.21, 0.15];
const HOOD_HIDE: [f32; 3] = [0.185, 0.15, 0.125];
const STRAP: [f32; 3] = [0.17, 0.135, 0.105];
const BREECHES: [f32; 3] = [0.255, 0.235, 0.195];
const IRON_COLOUR: [f32; 3] = [0.29, 0.285, 0.275];
const STEEL_COLOUR: [f32; 3] = [0.41, 0.41, 0.395];
const BRASS_COLOUR: [f32; 3] = [0.6, 0.45, 0.2];
const THREAD: [f32; 3] = [0.45, 0.41, 0.32];
/// How much paler a worn edge of leather is, and of iron.
const HIDE_WORN: [f32; 3] = [1.55, 1.45, 1.3];
const IRON_WORN: [f32; 3] = [1.55, 1.5, 1.4];

// ---------------------------------------------------------------------------
// Shared painting.

/// Padded canvas: sewn into upright rolls `wide` across, puffed between the
/// seams and dimpled where it is tacked down, greasy and grey with dust.
fn padded(a: &At, wide: f32, seed: u32) -> [f32; 3] {
    let (wx, wy) = warp(a.nx, a.ny, 6.0, seed);
    let mut col = mix(
        scale(PADDED, 0.82),
        PADDED,
        smoothstep(0.35, 0.65, fbm(wx, wy, 8, 3, seed + 1)),
    );
    // Grease and damp, in slow blots.
    col = mix(
        col,
        scale(UMBER, 0.85),
        0.6 * smoothstep(0.52, 0.74, fbm(wx, wy, 6, 3, seed + 2)),
    );
    let roll = (a.u / wide).rem_euclid(1.0) - 0.5;
    let mut k = 0.78 + 0.34 * (1.0 - (2.0 * roll).powi(2));
    k += 0.08 * band(roll, -0.2, 0.08, 0.14);
    k *= 1.0 - 0.45 * smoothstep(0.42, 0.5, roll.abs());
    // Tacked down in staggered rows.
    let odd = ((a.u / wide).floor() as i32).rem_euclid(2) as f32;
    let tack = ((a.v / 6.5 + 0.5 * odd).rem_euclid(1.0) - 0.5) * 6.5;
    k *= 1.0 - 0.32 * band(tack, 0.0, 0.1, 0.9);
    // The weave.
    k *= 0.92 + 0.16 * grit(a, seed + 3);
    scale(col, k)
}

/// The greasy leather of the hood and its mantle.
fn hooding(a: &At, seed: u32) -> [f32; 3] {
    let col = hide(a, HOOD_HIDE, seed);
    // Rubbed shiny where it is handled.
    let shine = smoothstep(0.55, 0.75, fbm(a.nx, a.ny, 7, 2, seed + 9));
    mix(col, scale(HOOD_HIDE, 1.75), 0.4 * shine)
}

/// A strap of dark leather with its edges stitched, `d` from its middle and
/// `half` wide, over `col`; `along` runs down it.
fn strapped(col: [f32; 3], a: &At, d: f32, along: f32, half: f32, seed: u32) -> [f32; 3] {
    let under = scale(col, 1.0 - 0.45 * band(d, 0.35, half + 0.2, 0.7));
    let mut strap = scale(hide(a, STRAP, seed), 1.12 - 0.25 * d / half);
    strap = mix(
        strap,
        THREAD,
        0.45 * stitches(along, d.abs() - half + 0.45, 1.2),
    );
    strap = worn(strap, a, half - d.abs(), HIDE_WORN, seed + 5);
    mix(under, strap, band(d, 0.0, half, 0.15))
}

/// A brass buckle's frame round (`du`, `dv`) from its middle, over `col`.
fn buckled(col: [f32; 3], a: &At, du: f32, dv: f32, (w, h): (f32, f32), seed: u32) -> [f32; 3] {
    let (x, y) = (du.abs() - w, dv.abs() - h);
    let edge = x.max(y);
    let frame = band(edge, -0.3, 0.35, 0.15);
    let tongue = band(dv, 0.0, 0.14, 0.12) * band(du, 0.0, w, 0.1);
    let lit = 1.1 - 0.22 * (dv + 0.5 * du) / h;
    mix(
        scale(col, 1.0 - 0.3 * band(edge, 0.5, 0.3, 0.5)),
        scale(metal(a, BRASS_COLOUR, 0.0, seed), lit),
        frame.max(0.8 * tongue),
    )
}

// ---------------------------------------------------------------------------
// The painters.

/// The coat, spine on the left: padded rolls, the straps of the apron
/// crossed over his back, sweat dark under the arm, buckled at the side.
fn coat(a: &At) -> [f32; 3] {
    let (u, v, h) = (a.u, a.v, a.h);
    let mut col = padded(a, 4.0, 1700);
    // The arm's shadow, half way round, and the sweat below it.
    let pit = blob(u - 20.0, v - 0.26 * h, 9.0, 11.0);
    col = mix(col, scale(UMBER, 0.6), 0.5 * pit);
    // Lit across the shoulders, dark under the belly.
    let k = 1.08 - 0.36 * smoothstep(0.45 * h, h, v);
    col = scale(col, k);
    // The apron's strings: over the shoulder to cross at the spine, and
    // round the waist.
    let cross = segment((u, v), (14.0, 0.0), (0.0, 0.62 * h));
    let along = v + 0.4 * u;
    let mut col = strapped(col, a, cross, along, 1.5, 1720);
    let tie = v - 0.62 * h - 0.05 * u;
    col = strapped(col, a, tie, u, 1.1, 1730);
    // Old spatter on the breast.
    blood(
        col,
        a,
        0.55 * smoothstep(24.0, 38.0, u) * smoothstep(0.1 * h, 0.5 * h, v),
        1740,
    )
}

/// The apron, bib to hem: one hide, scraped and scored, stitched round, a
/// pocket on it, and stiff and dark with blood that has run down it and
/// dried, wiped off by a hand on one side.
fn apron(a: &At) -> [f32; 3] {
    let (u, v, w, h) = (a.u, a.v, a.w, a.h);
    let x = u - w / 2.0;
    let mut col = hide(a, APRON_HIDE, 1750);
    // Folds hanging from the belt, a third of the way down.
    let waist = 0.42 * h;
    let below = smoothstep(waist, waist + 8.0, v);
    let fold = (x * 0.62 + 1.6 * fbm2(a.nx, a.ny, 4, 1, 2, 1751)).sin();
    let mut k = 1.04 - 0.2 * a.t() + 0.2 * below * fold;
    k *= 1.0 - 0.3 * smoothstep(0.32 * w, 0.5 * w, x.abs());
    k *= 1.0 - 0.45 * band(v, waist + 2.6, 0.4, 1.8);
    // Scored by the knife.
    for (p, q) in [
        ((-7.0, 0.55), (-2.0, 0.62)),
        ((3.0, 0.7), (9.0, 0.66)),
        ((-4.0, 0.2), (3.0, 0.15)),
        ((-9.0, 0.8), (-6.0, 0.72)),
    ] {
        let d = segment((x, v), (p.0, p.1 * h), (q.0, q.1 * h));
        k *= 1.0 - 0.4 * (1.0 - smoothstep(0.1, 0.35, d));
        k += 0.16 * band(d, 0.45, 0.1, 0.2);
    }
    col = scale(col, k);
    // A pocket, sewn on to one side.
    let (px, py) = (x + 5.5, v - 0.68 * h);
    let edge = (px.abs() - 4.6).max(py.abs() - 4.2);
    if edge < 0.0 {
        col = scale(col, 1.08);
        col = mix(col, scale(SOOT, 1.2), 0.75 * band(py, -3.9, 0.35, 0.3));
    }
    col = scale(col, 1.0 - 0.35 * band(edge, 0.0, 0.1, 0.35));
    let run = if px.abs() - 4.6 > py.abs() - 4.2 {
        py
    } else {
        px
    };
    col = mix(col, THREAD, 0.5 * stitches(run, edge + 0.7, 1.2));
    // Blood: thrown over the belly, and run down from there in streaks.
    let run = smoothstep(0.5, 0.74, noise2(a.nx, a.ny, 36, 2, 1760))
        * smoothstep(0.3 * h, 0.45 * h, v)
        * (1.0 - smoothstep(0.6 * h, 0.95 * h, v));
    let thrown = blob(x - 2.5, v - 0.42 * h, 12.0, 13.0);
    let hem = 0.6 * smoothstep(0.8 * h, h, v);
    // What has soaked in is brown and matt; what is newer is red.
    let soaked = (0.75 * thrown + 0.7 * run + hem).min(1.0)
        * smoothstep(0.3, 0.55, fbm(a.nx, a.ny, 9, 3, 1761));
    col = mix(col, [0.15, 0.08, 0.06], 0.72 * soaked);
    col = blood(col, a, (0.8 * thrown + 0.55 * run).min(0.9), 1762);
    // Four fingers wiped across the thigh.
    for i in 0..4 {
        let y = 0.56 * h + 1.5 * i as f32;
        let d = segment((x, v), (5.0, y), (12.0, y + 3.4));
        let smear = (1.0 - smoothstep(0.35, 0.65, d)) * smoothstep(0.25, 0.6, grit(a, 1765));
        col = mix(col, scale(GORE, 0.62), 0.6 * smear);
    }
    // Stitched and worn round its edge.
    let rim = (w / 2.0 - x.abs()).min(v).min(h - v);
    col = mix(col, THREAD, 0.45 * stitches(v + x, rim - 1.1, 1.3));
    worn(col, a, rim, HIDE_WORN, 1770)
}

/// The hood, all the way round: close, seamed over the crown and down
/// behind, and across the front the slit he looks out of, with a strip of
/// him in it: sallow skin, heavy lids, small eyes.
fn hood(a: &At) -> [f32; 3] {
    let [foot, crown] = HOOD_SPAN;
    let [at, half, round] = SLIT;
    let y = crown + (foot - crown) * a.t();
    let turn = (a.s() - 0.5) * TAU;
    // In a face's own measures: how far from its middle, and up from its
    // eyes, both in tiles.
    let (x, up) = (turn.abs() * 0.085, y - at);
    let mut col = hooding(a, 1780);
    let mut k = 0.82 + 0.3 * smoothstep(foot, 0.99, y);
    // Seams: over the crown from ear to ear, and up the back.
    for d in [
        (turn.abs() - 1.55) * 7.0,
        (std::f32::consts::PI - turn.abs()) * 7.0,
    ] {
        k *= 1.0 - 0.4 * band(d, 0.0, 0.15, 0.4);
        col = mix(col, THREAD, 0.4 * stitches(a.v, d.abs() - 0.8, 1.2));
    }
    // Creases round the jaw and the nape.
    for (c, w) in [(0.885, 0.0025), (0.862, 0.003)] {
        k *= 1.0 - 0.3 * band(y - 0.01 * (turn * 2.0).sin(), c, w, 0.005);
    }
    // The straps of the mask, round the back.
    let mut col = scale(col, k);
    if turn.abs() > 0.9 {
        for (c, seed) in [(0.905, 1785), (0.985, 1786)] {
            let lean = 0.03 * smoothstep(0.9, 2.6, turn.abs());
            let d = (y - c + lean) / (crown - foot) * a.h;
            col = strapped(col, a, d, a.u, 0.85, seed);
        }
    }
    // The slit: longer than it is high, its corners drawn down a little.
    let sag = up + 0.006 * (x / 0.07).powi(2);
    let slit = (sag.abs() / half).max(turn.abs() / round);
    let open = 1.0 - smoothstep(0.88, 1.0, slit);
    // A thick folded rim round it.
    col = scale(col, 1.0 + 0.55 * band(slit, 1.22, 0.08, 0.14));
    col = scale(col, 1.0 - 0.4 * band(slit, 1.55, 0.05, 0.2));
    if open > 0.0 {
        let mut skin = flesh(a, FLESH, 1790);
        // In the hood's shadow, deepest under its upper edge.
        let mut s = 0.8 - 0.5 * smoothstep(0.0, half, sag);
        s *= 1.0 - 0.4 * smoothstep(0.4, round, turn.abs());
        s += 0.25 * blob(x, up + 0.004, 0.012, 0.016);
        let (ex, ey) = (x - 0.031, up + 0.0005);
        s *= 1.0 - 0.6 * blob(ex, ey, 0.02, 0.013);
        // Pouched and red under the eyes.
        skin = mix(
            skin,
            [0.42, 0.22, 0.18],
            0.45 * blob(ex, ey + 0.009, 0.016, 0.006),
        );
        skin = scale(skin, s);
        let white = blob(ex, ey, 0.0125, 0.0062);
        skin = mix(skin, [0.62, 0.56, 0.44], (1.7 * white).min(1.0));
        let pupil = blob(ex + 0.002, ey, 0.0062, 0.0068);
        skin = mix(skin, scale(SOOT, 0.9), (1.9 * pupil).min(1.0));
        let lid = band(ey, 0.0058, 0.0008, 0.0018) * blob(ex, 0.0, 0.018, 1.0);
        skin = mix(skin, scale(UMBER, 0.6), 0.8 * lid);
        col = mix(col, skin, open);
    }
    col
}

/// The half-mask, round the front of him: a plate beaten to the shape of a
/// nose and a jaw, slotted for his breath, riveted to its straps, rust
/// where he breathes on it.
fn mask(a: &At) -> [f32; 3] {
    let (v, w, h) = (a.v, a.w, a.h);
    let x = (a.u - w / 2.0).abs();
    let mut col = metal(a, IRON_COLOUR, 0.35, 1800);
    let mut k = 1.08 - 0.3 * a.t();
    // The bridge of it catches the light; the cheeks turn away.
    k += 0.35 * band(x, 0.0, 0.25, 0.9) * (1.0 - a.t());
    k *= 1.0 - 0.3 * smoothstep(0.25 * w, 0.5 * w, x);
    k *= 1.0 - 0.25 * band(x, 2.2, 0.3, 1.2) * smoothstep(0.7 * h, 0.2 * h, v);
    // Three slots either side of the mouth.
    let mut wet = 0.0f32;
    for i in 0..3 {
        let c = 1.6 + 2.1 * i as f32;
        let top = 0.52 * h + 0.35 * i as f32;
        let d = segment((x, v), (c, top), (c + 0.35, 0.84 * h));
        let slot = 1.0 - smoothstep(0.3, 0.5, d);
        k += 0.25 * band(d, 0.75, 0.1, 0.2);
        k *= 1.0 - 0.9 * slot;
        wet = wet.max(blob(x - c, v - 0.86 * h, 1.4, 4.5));
    }
    col = mix(col, scale(RUST, 0.8 + 0.4 * grit(a, 1805)), 0.6 * wet);
    let mut col = scale(col, k);
    let rim = v.min(h - v).min(w / 2.0 - x);
    col = scale(col, 1.0 - 0.3 * band(rim, 1.0, 0.15, 0.3));
    col = worn(col, a, rim, IRON_WORN, 1806);
    for (c, y) in [(0.44 * w, 0.24), (0.44 * w, 0.72), (0.26 * w, 0.18)] {
        col = rivet(col, BRASS_COLOUR, x - c, v - y * h, 0.75);
    }
    col
}

/// The hood's point from its root (s = 0) to its tip, creased where it
/// flops over, a seam along it.
fn point(a: &At) -> [f32; 3] {
    let col = hooding(a, 1810);
    let mut k = 0.72 + 0.4 * bumped(a.t(), 0.35, 0.4);
    let crease = (a.u * 1.9 + 3.0 * noise(a.nx, a.ny, 24, 1815)).sin();
    k *= 1.0 - 0.25 * smoothstep(0.3, 1.0, crease);
    let col = scale(col, k * (1.0 - 0.25 * a.s()));
    mix(col, THREAD, 0.4 * stitches(a.u, a.v - 0.5 * a.h, 1.2))
}

/// 1 at `c`, falling smoothly to 0 `w` either side.
fn bumped(x: f32, c: f32, w: f32) -> f32 {
    1.0 - smoothstep(0.0, w, (x - c).abs())
}

/// The mantle, spine on the left: the hood's own leather spread over his
/// shoulders in pieces sewn side by side, scuffed pale at the hem, clasped
/// at the throat.
fn mantle(a: &At) -> [f32; 3] {
    let (u, v, h) = (a.u, a.v, a.h);
    let mut col = hooding(a, 1820);
    let mut k = 1.12 - 0.35 * a.t();
    // Panels, each seamed to the next, folds running down them.
    let d = (u / 8.0).rem_euclid(1.0) * 8.0;
    let d = d.min(8.0 - d);
    k *= 1.0 - 0.4 * band(d, 0.0, 0.15, 0.4);
    col = mix(col, THREAD, 0.45 * stitches(v, d - 0.8, 1.2));
    let fold = (u * 0.9 + 2.0 * fbm2(a.nx, a.ny, 5, 1, 2, 1825)).sin();
    k *= 1.0 + 0.16 * fold * a.t();
    // Shadow under the jaw.
    k *= 1.0 - 0.4 * (1.0 - smoothstep(0.0, 0.25 * h, v));
    let dust = smoothstep(0.7 * h, h, v) * smoothstep(0.4, 0.65, grit(a, 1826));
    col = mix(col, scale(OCHRE, 0.55), 0.35 * dust);
    let col = worn(scale(col, k), a, h - v, HIDE_WORN, 1827);
    // The clasp at his throat.
    rivet(col, BRASS_COLOUR, u - a.w, v - 0.36 * h, 1.7)
}

/// The coat's skirt, back on the left: the same padding hanging loose,
/// slit at the side, filthy at the hem.
fn skirt(a: &At) -> [f32; 3] {
    let (u, v, h) = (a.u, a.v, a.h);
    let col = padded(a, 4.0, 1840);
    let mut k = 0.72 + 0.3 * smoothstep(0.0, 0.3 * h, v);
    // The slit at his side.
    k *= 1.0 - 0.7 * band(u, 20.0 + 0.4 * (v * 0.6).sin(), 0.25, 0.5) * smoothstep(3.0, 6.0, v);
    let dirt = smoothstep(0.35, 1.0, a.t()) * smoothstep(0.3, 0.6, fbm(a.nx, a.ny, 14, 3, 1845));
    let col = mix(col, scale(UMBER, 0.62), 0.8 * dirt);
    let col = blood(col, a, 0.45 * smoothstep(26.0, 38.0, u) * a.t(), 1846);
    worn(scale(col, k), a, h - v, HIDE_WORN, 1847)
}

/// The sleeve, shoulder at the top: the coat's padding in rings, patched at
/// the outside of the elbow.
fn sleeve(a: &At) -> [f32; 3] {
    let (v, h) = (a.v, a.h);
    let col = padded(a, 4.0, 1850);
    let mut k = 0.8 + 0.3 * bumped(a.s(), 0.42, 0.5);
    let crease = (v * 1.3 + 2.4 * noise(a.nx, a.ny, 12, 1855)).sin();
    k *= 1.0 - 0.28 * smoothstep(0.55 * h, h, v) * smoothstep(0.2, 1.0, crease);
    let mut col = scale(col, k);
    let (du, dv) = (a.round(0.25), v - 0.78 * h);
    let edge = du.max(dv.abs()) - 3.4;
    if edge < 0.0 {
        col = scale(hide(a, APRON_HIDE, 1856), 0.95);
    }
    col = scale(col, 1.0 - 0.35 * band(edge, 0.0, 0.1, 0.4));
    mix(col, THREAD, 0.5 * stitches(v + du, edge + 0.7, 1.2))
}

/// The forearm: the sleeve rolled up in a fat cuff, a thick bare arm with
/// dark hair and old burns on it, and a bracer laced to the wrist.
fn forearm(a: &At) -> [f32; 3] {
    let (v, h) = (a.v, a.h);
    let mut col = flesh(a, FLESH, 1860);
    let mut k = 0.72 + 0.34 * bumped(a.s(), 0.42, 0.5);
    // Hair on the outside of it.
    let hair = noise2(a.nx + 0.5 * a.ny, a.ny, 90, 24, 1861);
    let outside = 1.0 - smoothstep(0.18 * a.w, 0.32 * a.w, a.round(0.3));
    col = mix(
        col,
        scale(UMBER, 0.6),
        0.55 * smoothstep(0.5, 0.68, hair) * outside,
    );
    // Burns off a brazier: pale and puckered.
    for (c, y) in [(0.62, 0.36), (0.36, 0.46)] {
        let d = blob(a.round(c), v - y * h, 1.6, 1.0);
        col = mix(col, [0.52, 0.32, 0.26], 0.6 * d);
    }
    // Dirt.
    col = mix(
        col,
        scale(UMBER, 0.8),
        0.5 * smoothstep(0.52, 0.72, fbm(a.nx, a.ny, 14, 3, 1862)),
    );
    let cuff = 0.24 * h;
    k *= 1.0 - 0.5 * band(v, cuff + 0.6, 0.3, 1.0);
    let mut col = scale(col, k);
    if v < cuff {
        let roll = (v / cuff * 2.0).rem_euclid(1.0);
        col = scale(
            padded(a, 60.0, 1864),
            (0.75 + 0.4 * bumped(roll, 0.4, 0.6)) * (0.8 + 0.25 * bumped(a.s(), 0.42, 0.5)),
        );
    }
    // The bracer, laced down the inside.
    let from = 0.6 * h;
    if v > from {
        let mut b = scale(
            hide(a, APRON_HIDE, 1865),
            0.8 + 0.3 * bumped(a.s(), 0.42, 0.5),
        );
        let lace = a.round(0.8);
        b = scale(b, 1.0 - 0.55 * band(lace, 0.0, 0.3, 0.3));
        let zig = ((v * 0.8).rem_euclid(1.0) - 0.5).abs() * 3.2;
        b = mix(b, THREAD, 0.7 * band(lace, zig, 0.12, 0.2));
        b = worn(b, a, (v - from).min(h - v), HIDE_WORN, 1866);
        col = mix(b, scale(b, 0.6), band(v, from, 0.05, 0.15));
        col = blood(col, a, 0.4 * a.t(), 1867);
    }
    col
}

/// The fist: bare and scarred, fingers curled under at the front, the
/// knuckles skinned.
fn fist(a: &At) -> [f32; 3] {
    let (v, h) = (a.v, a.h);
    let mut col = flesh(a, scale(FLESH, 0.95), 1870);
    let mut k = 0.72 + 0.3 * (1.0 - a.t());
    let front = (a.s() - 0.5) * a.w;
    if front.abs() < 6.5 && v > 0.42 * h {
        let f = (front + 0.8).rem_euclid(3.2) - 1.6;
        k *= 1.0 - 0.55 * band(f, 0.0, 0.12, 0.35);
        let knuckle = band(v, 0.6 * h, 0.5, 0.7);
        k += 0.22 * knuckle;
        col = mix(col, [0.45, 0.2, 0.16], 0.45 * knuckle);
    }
    col = mix(
        col,
        scale(UMBER, 0.65),
        0.6 * smoothstep(0.46, 0.7, fbm(a.nx, a.ny, 18, 3, 1871)),
    );
    k *= 1.0 - 0.35 * smoothstep(h - 2.0, h, v);
    blood(scale(col, k), a, 0.35 * a.t(), 1872)
}

/// The belt, back on the left: broad and thick, studded, with a big brass
/// buckle in front.
fn belt(a: &At) -> [f32; 3] {
    let (u, v, h) = (a.u, a.v, a.h);
    let mut col = scale(hide(a, STRAP, 1880), 1.2 - 0.35 * a.t());
    col = mix(col, THREAD, 0.4 * stitches(u, v.min(h - v) - 0.8, 1.2));
    col = worn(col, a, v.min(h - v), HIDE_WORN, 1881);
    let d = (u / 5.0).rem_euclid(1.0) * 5.0 - 2.5;
    if u < 32.0 {
        col = rivet(col, BRASS_COLOUR, d, v - h / 2.0, 0.7);
    }
    buckled(col, a, u - a.w, v - h / 2.0, (4.2, 2.3), 1882)
}

/// The thigh: coarse wool breeches, bagged and creased at the knee.
fn thigh(a: &At) -> [f32; 3] {
    let (v, h) = (a.v, a.h);
    let mut col = scale(BREECHES, 0.75 + 0.5 * fbm(a.nx, a.ny, 9, 3, 1890));
    col = mix(
        col,
        scale(UMBER, 0.75),
        0.6 * smoothstep(0.5, 0.72, fbm(a.nx, a.ny, 7, 3, 1891)),
    );
    let weave = 0.88 + 0.24 * noise2(a.nx, a.ny, 128, 40, 1892);
    let mut k = (0.72 + 0.36 * bumped(a.s(), 0.45, 0.5)) * weave;
    let crease = (v * 1.5 + 3.0 * noise(a.nx, a.ny, 12, 1893)).sin();
    k *= 1.0 - 0.3 * smoothstep(0.45 * h, h, v) * smoothstep(0.2, 1.0, crease);
    k *= 1.0 - 0.35 * band(a.round(0.25), 0.0, 0.12, 0.4);
    scale(col, k)
}

/// The leg of the boot: its top turned down in a pale cuff, two straps
/// buckled round the shin, sagging at the ankle.
fn boot(a: &At) -> [f32; 3] {
    let (v, h) = (a.v, a.h);
    let mut col = hide(a, scale(STRAP, 1.25), 1910);
    let mut k = 0.8 + 0.34 * bumped(a.s(), 0.45, 0.5);
    let sag = (v * 1.2 + 2.2 * noise(a.nx, a.ny, 14, 1911)).sin();
    k *= 1.0 - 0.25 * smoothstep(0.55 * h, 0.95 * h, v) * smoothstep(0.2, 1.0, sag);
    // Mud from the floor up.
    let mud = smoothstep(0.35, 1.0, a.t()) * smoothstep(0.35, 0.6, fbm(a.nx, a.ny, 12, 3, 1912));
    col = mix(col, scale(BARK, 0.62), 0.6 * mud);
    let mut col = scale(col, k);
    let cuff = 0.26 * h;
    if v < cuff {
        col = scale(
            hide(a, mix(APRON_HIDE, OCHRE, 0.25), 1913),
            0.78 + 0.34 * bumped(a.s(), 0.45, 0.5),
        );
        col = worn(col, a, cuff - v, HIDE_WORN, 1914);
    }
    col = scale(col, 1.0 - 0.45 * band(v, cuff + 0.4, 0.2, 0.7));
    for (y, seed) in [(0.46 * h, 1915), (0.68 * h, 1918)] {
        col = strapped(col, a, v - y, a.u, 0.95, seed);
        col = buckled(col, a, a.round(0.34), v - y, (1.2, 1.2), seed + 1);
    }
    col
}

/// The foot of the boot, toe at the top: a scuffed toe, a thick sole.
fn foot(a: &At) -> [f32; 3] {
    let v = a.v;
    let sole = a.round(0.0);
    let mut col = hide(a, scale(STRAP, 1.2), 1920);
    let mut k = 0.78 + 0.3 * bumped(a.s(), 0.5, 0.5);
    col = mix(
        col,
        scale(OCHRE, 0.65),
        0.5 * smoothstep(0.4, 0.0, a.t()) * grit(a, 1921),
    );
    if sole < 4.0 {
        col = scale(hide(a, UMBER, 1922), 0.6);
        k = 1.0;
    }
    k += 0.2 * band(sole, 4.3, 0.25, 0.3);
    col = mix(col, THREAD, 0.45 * stitches(v, sole - 4.9, 1.1));
    let mud = smoothstep(7.5, 3.5, sole) * smoothstep(0.3, 0.6, fbm(a.nx, a.ny, 16, 3, 1923));
    scale(mix(col, scale(BARK, 0.6), 0.65 * mud), k)
}

/// The cleaver's blade: a slab of forged steel, black from the fire along
/// its back, ground pale to a chipped edge, a hole in its far corner to hang
/// it by, and blood dried in from the edge.
fn cleaver(a: &At) -> [f32; 3] {
    let (u, v, w, h) = (a.u, a.v, a.w, a.h);
    let mut col = metal(a, STEEL_COLOUR, 0.4, 1930);
    // Hammer marks and scale, thickest along the back.
    let forged = (1.0 - smoothstep(0.1 * h, 0.62 * h, v))
        * smoothstep(0.3, 0.6, fbm(a.nx, a.ny, 14, 3, 1931));
    col = mix(col, scale(SLATE, 0.62), 0.7 * forged);
    // The grind: a straight bevel, and the bright edge itself, chipped.
    let bevel = 0.74 * h;
    let chips = 0.9 * smoothstep(0.62, 0.8, noise2(a.nx, a.ny, 30, 2, 1932));
    let ground = smoothstep(bevel, bevel + 0.6, v);
    let streaks = 0.88 + 0.24 * noise2(a.nx, a.ny, 70, 6, 1933);
    col = mix(col, scale([0.56, 0.555, 0.53], streaks), 0.8 * ground);
    let mut k = 1.0 - 0.3 * band(v, bevel, 0.1, 0.3);
    k += 0.25 * band(v, 0.4, 0.3, 0.4);
    k += 0.28 * smoothstep(h - 1.4 - chips, h - 0.5 - chips, v);
    let mut col = scale(col, k);
    // Old blood, from the edge up, wiped along the blade.
    let gore = smoothstep(0.45 * h, 0.95 * h, v)
        * smoothstep(0.38, 0.62, fbm2(a.nx, a.ny, 7, 12, 3, 1934));
    col = mix(col, [0.2, 0.075, 0.05], 0.72 * gore);
    col = blood(col, a, 0.5 * a.t() * smoothstep(0.2 * w, 0.7 * w, u), 1935);
    // The hole.
    let d = (u - 0.9 * w).hypot(v - 0.2 * h);
    col = scale(col, 1.0 + 0.3 * band(d, 2.1, 0.2, 0.3));
    mix(col, scale(SOOT, 0.9), 1.0 - smoothstep(1.35, 1.75, d))
}

/// The cleaver's handle: dark wood, bound with cord, brass pins.
fn haft(a: &At) -> [f32; 3] {
    let (v, h) = (a.v, a.h);
    let mut col = mix(scale(UMBER, 0.8), BARK, fbm2(a.nx, a.ny, 32, 3, 2, 1940));
    let mut k = 0.95;
    if (0.2 * h..0.8 * h).contains(&v) {
        let turn = ((v + 0.12 * a.u) / 1.5).rem_euclid(1.0);
        col = mix(THREAD, UMBER, 0.55);
        k = 0.65 + 0.45 * bumped(turn, 0.45, 0.5);
    }
    let col = scale(col, k * (0.9 + 0.2 * grit(a, 1941)));
    rivet(col, BRASS_COLOUR, a.round(0.5), v - 0.09 * h, 0.7)
}

/// Tarnished brass, rubbed bright where it is handled.
fn brass(a: &At) -> [f32; 3] {
    let col = metal(a, BRASS_COLOUR, 0.0, 1945);
    let rubbed = smoothstep(0.5, 0.7, noise(a.nx, a.ny, 40, 1946));
    let col = mix(col, scale(BRASS_COLOUR, 1.25), 0.45 * rubbed);
    let green = smoothstep(0.62, 0.78, fbm(a.nx, a.ny, 24, 2, 1947));
    mix(col, [0.3, 0.33, 0.22], 0.4 * green)
}

/// A length of chain, along it: links seen flat and on edge by turns, dark
/// between, rust in the crooks of them.
fn chain(a: &At) -> [f32; 3] {
    let x = a.s() * LINKS;
    let odd = (x.floor() as i32).rem_euclid(2) == 1;
    let (f, across) = (x.rem_euclid(1.0) - 0.5, (a.t() - 0.5).abs() * 2.0);
    let iron = metal(a, scale(IRON_COLOUR, 1.25), 0.5, 1950);
    let mut k = 1.12 - 0.5 * a.t();
    if odd {
        // On edge: a solid bar.
        k *= 1.0 - 0.5 * smoothstep(0.35, 0.9, across);
    } else {
        // Face on: a ring with a hole.
        let d = (f / 0.5).hypot(across);
        k *= 1.0 - 0.72 * (1.0 - smoothstep(0.38, 0.55, d));
    }
    // Where one goes through the next.
    k *= 1.0 - 0.55 * smoothstep(0.36, 0.5, f.abs());
    let col = mix(
        iron,
        scale(RUST, 0.8),
        0.45 * smoothstep(0.25, 0.5, f.abs()) * grit(a, 1951),
    );
    scale(col, k)
}

/// The hook, its eye at the left and its point at the right: black iron,
/// ground bright towards the point, and red from it.
fn hook(a: &At) -> [f32; 3] {
    let s = a.s();
    let col = metal(a, scale(IRON_COLOUR, 1.1), 0.5, 1960);
    let ground = smoothstep(0.6, 0.95, s);
    let col = mix(col, scale(STEEL_COLOUR, 1.3), 0.75 * ground);
    let col = scale(col, 1.18 - 0.42 * a.t());
    let used = smoothstep(0.45, 0.7, s) * smoothstep(0.4, 0.62, fbm(a.nx, a.ny, 16, 3, 1961));
    let col = mix(col, [0.22, 0.07, 0.05], 0.75 * used);
    blood(col, a, 0.7 * smoothstep(0.5, 0.95, s), 1962)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_patches_lie_apart_inside_the_picture() {
        for (i, a) in PATCHES.iter().enumerate() {
            assert!(
                a.x0 >= 0.0 && a.y0 >= 0.0 && a.x1 <= S && a.y1 <= S,
                "{a:?}"
            );
            for b in &PATCHES[i + 1..] {
                let apart = a.x1 + 1.9 < b.x0
                    || b.x1 + 1.9 < a.x0
                    || a.y1 + 1.9 < b.y0
                    || b.y1 + 1.9 < a.y0;
                assert!(apart, "{a:?} and {b:?} touch");
            }
        }
    }

    #[test]
    fn he_is_earth_and_dull_iron_and_only_his_brass_is_bright() {
        let img = gaoler_skin();
        for p in &img.pixels {
            let (lo, hi) = (p[..3].iter().min().unwrap(), p[..3].iter().max().unwrap());
            assert!(*hi < 250 && *lo > 3, "{p:?}");
        }
        let mean = |r: Rect| {
            let (mut sum, mut n) = ([0.0f32; 3], 0.0);
            for y in (r.y0 / UNIT) as u32..(r.y1 / UNIT) as u32 {
                for x in (r.x0 / UNIT) as u32..(r.x1 / UNIT) as u32 {
                    let p = img.get(x, y);
                    for c in 0..3 {
                        sum[c] += f32::from(p[c]) / 255.0;
                    }
                    n += 1.0;
                }
            }
            sum.map(|c| c / n)
        };
        // How far a colour is from grey, against how light it is.
        let strong = |c: [f32; 3]| (c[0] - c[2]) / c[0];
        let brass = mean(BRASS);
        for r in [COAT, APRON, HOOD, MANTLE, SKIRT, THIGH, BOOT, CLEAVER] {
            let c = mean(r);
            // Warm and dark: leather, wool and old steel.
            assert!(c[0] >= c[1] - 0.01 && c[1] >= c[2] - 0.01, "{r:?}: {c:?}");
            assert!((0.08..0.45).contains(&c[0]), "{r:?}: {c:?}");
            assert!(brass[0] > c[0] + 0.1 && strong(brass) > strong(c), "{c:?}");
        }
        // The hood is darker than the coat under it, so the head is told
        // from the shoulders.
        assert!(mean(MANTLE)[0] < 0.75 * mean(COAT)[0]);
    }
}
