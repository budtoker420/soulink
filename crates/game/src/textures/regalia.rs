//! Painted detail for what is worn or carried beside armour and weapons,
//! for what is only for selling and for what is taken off a boss: one
//! picture, cut into patches that the models in `models::regalia` lay over
//! their parts, as [`super::gear`] is.
//!
//! Some patches are painted at their final colour (a book's cover, a
//! compass's card). The rest are painted pale and near neutral, so that one
//! patch serves many things under their tints: the paintwork of every
//! shield, a carved row of runes in stone, in bone and in wood, a struck
//! device in brass and in silver. Each patch's own comment says which.
//!
//! What stands proud of a surface or is cut into it is painted from its
//! height ([`relief`]), lit from the upper left as everything painted here
//! is, so that a small thing seen close has carving on it that its few
//! triangles have not.

use std::f32::consts::{PI, TAU};

use engine::Image;

use super::materials::{cells, contour, grit, leather_at, patches, steel_at, strokes, timber_at};
use super::skeleton::{Painter, patchwork};
use super::*;

pub mod made;

// ---------------------------------------------------------------------------
// The patches.

/// Old paint on a shield's boards, pale and neutral for a tint to colour:
/// four boards running down it, the paint worn off along the grain and
/// chipped round old cuts. The wood under it takes the tint too, as wood
/// that has been painted and stained does.
pub const PAINTWORK: Rect = Rect::new(1.0, 1.0, 39.0, 55.0);
/// A tome's front board, its spine on the left: worn red-brown leather
/// tooled with a double border and a wheel in the middle, rubbed pale at
/// the edges. Painted at its final colour.
pub const TOME: Rect = Rect::new(42.0, 1.0, 64.0, 31.0);
/// One written page of an open book, its gutter on the left: two dozen
/// lines of faded ink, a red capital, and a circle drawn among them.
/// Painted at its final colour.
pub const PAGE: Rect = Rect::new(67.0, 1.0, 91.0, 31.0);
/// Where the circle on [`PAGE`] is drawn, in the patch's own fractions, and
/// its radius as a fraction of the width.
pub const PAGE_CIRCLE: (f32, f32, f32) = (0.55, 0.62, 0.3);
/// The cut edges of a book's leaves: `s` through the thickness of the book,
/// `t` along it.
pub const LEAVES: Rect = Rect::new(94.0, 1.0, 102.0, 31.0);
/// A book's spine, `s` round it and `t` down it: four raised bands and a
/// worn label. Painted at its final colour, to match [`TOME`].
pub const SPINE: Rect = Rect::new(105.0, 1.0, 113.0, 31.0);
/// A barred feather, its quill down the middle and its tip at the top, pale
/// for a tint.
pub const FEATHER: Rect = Rect::new(116.0, 1.0, 126.0, 31.0);
/// A quarter of a targe's face, its middle in the top left corner, so that
/// the same quarter turned over serves all four: leather tooled in rings
/// and knots, with rows of brass nails. Painted at its final colour.
pub const TARGE: Rect = Rect::new(42.0, 34.0, 66.0, 58.0);
/// Heavy patterned cloth, two tones of the one thread, that meets itself on
/// every side. Pale, for a tint.
pub const DAMASK: Rect = Rect::new(69.0, 34.0, 93.0, 58.0);
/// A hard leather case for arrows, `s` across its front and `t` down it: a
/// tooled panel inside a stitched border, a strap across. Pale enough for a
/// tint to darken.
pub const CASE: Rect = Rect::new(96.0, 34.0, 116.0, 62.0);
/// A band of couched gold thread on dark cloth, `s` across it and `t` along
/// it, that meets itself end to end. Painted at its final colour.
pub const EMBROIDERY: Rect = Rect::new(119.0, 34.0, 127.0, 64.0);
/// Thick fur lying down the picture, near neutral for a tint. It meets
/// itself on every side.
pub const FUR: Rect = Rect::new(1.0, 58.0, 29.0, 86.0);
/// Six runes cut one under another down a strip of stone, bone or wood,
/// pale for a tint.
pub const RUNES: Rect = Rect::new(32.0, 58.0, 39.0, 100.0);
/// A struck device, round: a tower under a horned moon in a corded border.
/// Neutral, for the tint of a metal.
pub const MEDAL: Rect = Rect::new(42.0, 61.0, 64.0, 83.0);
/// A compass's card, face on: a pale card with a dark star of eight points
/// and a ring of ticks. Painted at its final colour.
pub const DIAL: Rect = Rect::new(67.0, 61.0, 87.0, 81.0);
/// A face carved in a post, brow, eyes, beak and teeth, with a notched band
/// over and under it. Pale, for the tint of the wood.
pub const CARVING: Rect = Rect::new(96.0, 65.0, 116.0, 93.0);
/// Strips of old linen wound one over the next, `t` along what they are
/// wound on: stained, frayed at their edges. Painted at its final colour,
/// and meets itself end to end.
pub const WINDING: Rect = Rect::new(119.0, 67.0, 127.0, 93.0);
/// Enamel between fine wires, a flower of six petals in dull blue and green
/// on dark red, round. Painted at its final colour.
pub const ENAMEL: Rect = Rect::new(67.0, 84.0, 83.0, 100.0);
/// An eye the size of a fist, its pupil in the middle: a slit in a ring of
/// fire, and veins running back over the white. Painted at its final
/// colour.
pub const EYE: Rect = Rect::new(42.0, 86.0, 58.0, 102.0);
/// A cured hide with the hair on, tan with dark patches, half of it, its
/// spine down the left edge. Painted at its final colour.
pub const COWHIDE: Rect = Rect::new(1.0, 89.0, 29.0, 117.0);
/// A likeness no bigger than a thumb, oval: a pale face in a dark hood.
/// Painted at its final colour.
pub const LIKENESS: Rect = Rect::new(86.0, 96.0, 98.0, 112.0);
/// Raw muscle, wet and dark, with fat and vessels over it. Painted at its
/// final colour.
pub const MUSCLE: Rect = Rect::new(61.0, 103.0, 83.0, 126.0);
/// Fine wire scrolls soldered on a plate, neutral for the tint of a metal.
/// It meets itself on every side.
pub const FILIGREE: Rect = Rect::new(101.0, 96.0, 125.0, 120.0);

// ---------------------------------------------------------------------------
// Painting helpers.

/// The light on a surface whose height at (`s`, `t`) is `h`, from the upper
/// left: 1 where it is level, over it where it faces the light, under it
/// where it is turned away. `k` is how steep the carving stands.
fn relief(s: f32, t: f32, k: f32, h: impl Fn(f32, f32) -> f32) -> f32 {
    const E: f32 = 0.012;
    let dx = (h(s + E, t) - h(s - E, t)) / (2.0 * E);
    let dy = (h(s, t + E) - h(s, t - E)) / (2.0 * E);
    (1.0 + k * (0.6 * dx + 0.8 * dy)).clamp(0.35, 1.75)
}

/// 1 on a line of half width `w` at distance `d` from here, its edge soft
/// over `soft`.
fn line(d: f32, w: f32, soft: f32) -> f32 {
    1.0 - smoothstep(w, w + soft, d.abs())
}

/// The distance from (`x`, `y`) to the segment `a`..`b`.
fn to_segment(x: f32, y: f32, a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let u = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    (x - a.0 - u * dx).hypot(y - a.1 - u * dy)
}

/// The offset from the nearest of a row of points `pitch` apart, the first
/// at `phase`.
fn nearest(v: f32, pitch: f32, phase: f32) -> f32 {
    v - (phase + ((v - phase) / pitch).round() * pitch)
}

/// The height of a round nail head of radius `r` at distance `d`.
fn dome(d: f32, r: f32) -> f32 {
    r * (1.0 - (d / r).powi(2)).max(0.0).sqrt()
}

/// Dashes of thread `pitch` apart along a line, `side` from it.
fn stitching(along: f32, side: f32, pitch: f32, width: f32) -> f32 {
    let f = (along / pitch).rem_euclid(1.0);
    smoothstep(0.05, 0.2, f)
        * (1.0 - smoothstep(0.6, 0.75, f))
        * (1.0 - smoothstep(width * 0.5, width, side.abs()))
}

fn tinted(c: [f32; 3], t: [f32; 3]) -> [f32; 3] {
    [c[0] * t[0], c[1] * t[1], c[2] * t[2]]
}

/// Tarnished brass at its final colour.
fn brass(x: f32, y: f32) -> [f32; 3] {
    tinted(steel_at(x * 3.0, y * 3.0, 811), [1.0, 0.78, 0.42])
}

/// Bookbinder's and saddler's leather, red-brown.
fn binding(x: f32, y: f32, seed: u32) -> [f32; 3] {
    let c = leather_at(x * 3.0, y * 3.0, seed);
    tinted(c, [1.3, 0.86, 0.66])
}

// ---------------------------------------------------------------------------
// Shields.

fn paintwork(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let (gx, gy) = (x * 3.0, y * 3.0);
    let g = grit(gx, gy, 821);
    let b = s * 4.0;
    let plank = b.floor().min(3.0);
    let across = (b - plank - 0.5) * 28.0;
    let wood = scale(timber_at(gy, gx, across, 14.0, plank as u32, 822), 1.05);
    // Old limewash and oil: faded in patches, thin along the grain.
    let mut paint = scale(
        [0.74, 0.71, 0.66],
        0.86 + 0.2 * fbm(gx, gy, 5, 3, 823) + 0.1 * g,
    );
    let grime = patches(gx, gy, 5, 0.58, 824);
    paint = scale(paint, 1.0 - 0.22 * grime);
    let grain = 0.5 * fbm2(gy, gx, 3, 5, 3, 825) + 0.5 * noise2(gy, gx, 5, 52, 826);
    let e = s.min(1.0 - s).min(t).min(1.0 - t);
    let worn = 0.63 - 0.16 * (1.0 - smoothstep(0.0, 0.14, e));
    let chipped = smoothstep(worn - 0.02, worn + 0.02, grain + 0.08 * g);
    let mut col = mix(paint, wood, 0.9 * chipped);
    // The paint's broken edge throws a thin shadow on the wood.
    col = scale(
        col,
        1.0 - 0.25 * contour(0.5 + (grain + 0.08 * g - worn) * 3.0, 0.0, 0.1),
    );
    // Cuts: a dark slot with a splintered pale lip and bare wood round it.
    for (a, b, w) in [
        ((0.18, 0.3), (0.52, 0.22), 0.012),
        ((0.62, 0.46), (0.86, 0.6), 0.014),
        ((0.3, 0.72), (0.44, 0.58), 0.01),
        ((0.66, 0.14), (0.74, 0.3), 0.009),
        ((0.16, 0.86), (0.3, 0.9), 0.01),
    ] {
        // In the patch's own proportions, so a cut is as wide one way as
        // the other.
        let d = to_segment(s, t * 1.4, (a.0, a.1 * 1.4), (b.0, b.1 * 1.4)) + 0.008 * g;
        col = mix(col, scale(wood, 1.25), 0.8 * line(d, w * 1.6, 0.012));
        col = mix(col, SOOT, 0.85 * line(d, w * 0.35, 0.008));
    }
    // The seams between the boards.
    let edge = 14.0 - across.abs();
    col = mix(col, SOOT, 0.75 * (1.0 - smoothstep(0.4, 1.3, edge)));
    scale(col, 1.0 - 0.25 * (1.0 - smoothstep(0.0, 0.06, e)))
}

fn targe(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let r = s.hypot(t);
    let a = t.atan2(s);
    // Tooled knots between two plain rings, and a border by the rim.
    let knot = |s: f32, t: f32| {
        let (r, a) = (s.hypot(t), t.atan2(s));
        let ring = [0.3, 0.36, 0.62, 0.68, 0.94]
            .into_iter()
            .map(|c| line(r - c, 0.008, 0.02))
            .fold(0.0f32, f32::max);
        // Two waves crossing over each other, round the middle and again
        // outside it.
        let wave = |mid: f32, high: f32, n: f32| {
            let w = high * (a * n).cos();
            line(r - mid - w, 0.02, 0.025).max(line(r - mid + w, 0.02, 0.025))
        };
        ring.max(wave(0.49, 0.09, 8.0)).max(wave(0.81, 0.085, 12.0))
    };
    let mut col = binding(x, y, 831);
    let mut k = relief(s, t, 0.02, knot) * (1.0 - 0.3 * knot(s, t));
    // The middle, where the boss's plate has kept the light off it.
    k *= 0.7 + 0.3 * smoothstep(0.18, 0.4, r);
    // Rows of brass nails.
    for (ring, n) in [(0.33, 3.0), (0.65, 6.0), (0.95, 9.0)] {
        let step = PI / 2.0 / n;
        let da = nearest(a, step, step / 2.0) * r;
        let d = da.hypot(r - ring);
        let nail = 0.034;
        if d < nail {
            let lit = relief(s, t, 0.7, |s, t| {
                let (r, a) = (s.hypot(t), t.atan2(s));
                dome((nearest(a, step, step / 2.0) * r).hypot(r - ring), nail)
            });
            return scale(brass(x, y), lit);
        }
        k *= 1.0 - 0.5 * (1.0 - smoothstep(nail, nail * 1.7, d));
    }
    let scuff = patches(x * 3.0, y * 3.0, 6, 0.6, 832);
    col = mix(col, scale(OCHRE, 0.8), 0.25 * scuff);
    scale(col, k)
}

fn cowhide(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let (gx, gy) = (x * 2.0, y * 2.0);
    let (wx, wy) = warp(gx, gy, 14.0, 841);
    // Big dark blotches with ragged edges, where the hair changes colour.
    let blotch = smoothstep(
        0.5,
        0.53,
        fbm(wx, wy, 5, 2, 842) + 0.08 * noise2(gx, gy, 90, 14, 843) - 0.04,
    );
    let hair = noise2(gx, gy, 110, 12, 844);
    let long = noise2(gx + 2.0 * noise(gx, gy, 8, 845), gy, 64, 5, 846);
    let col = mix([0.62, 0.47, 0.32], [0.24, 0.15, 0.1], blotch);
    let mut k = 0.72 + 0.4 * hair + 0.25 * (long - 0.5);
    // Paler along the spine, thin and bare by the edge.
    k *= 1.0 + 0.2 * (1.0 - smoothstep(0.0, 0.16, s));
    let edge = (1.0 - s).min(t).min(1.0 - t);
    let bare = 1.0 - smoothstep(0.03, 0.12, edge + 0.05 * (hair - 0.5));
    mix(
        scale(col, k),
        scale([0.5, 0.38, 0.26], 0.8 + 0.3 * hair),
        bare,
    )
}

// ---------------------------------------------------------------------------
// Books.

fn tome(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let aspect = TOME.height() / TOME.width();
    let tooled = |s: f32, t: f32| {
        let e = s.min(1.0 - s).min(t.min(1.0 - t) * aspect);
        let border = line(e - 0.12, 0.012, 0.02).max(line(e - 0.17, 0.008, 0.02));
        // A wheel in the middle and a leaf in each corner of the panel.
        let (dx, dy) = (s - 0.5, (t - 0.5) * aspect);
        let (r, a) = (dx.hypot(dy), dy.atan2(dx));
        let wheel = line(r - 0.25, 0.012, 0.02)
            .max(line(r - 0.19, 0.008, 0.015))
            .max(line(r - 0.1 - 0.07 * (a * 4.0).cos().abs(), 0.01, 0.02));
        let (cx, cy) = (0.32 - dx.abs(), 0.32 * aspect * 1.05 - dy.abs());
        let leaf = line(cx.hypot(cy) - 0.13, 0.01, 0.02) * smoothstep(0.0, 0.02, cx.min(cy));
        border.max(wheel).max(leaf)
    };
    let mut col = binding(x, y, 851);
    let gone = patches(x * 3.0, y * 3.0, 7, 0.5, 852);
    let mut k = relief(s, t, -0.025, tooled);
    // Gold left in the tooling, where no thumb has worn it out.
    let gilt = tooled(s, t) * (1.0 - 0.75 * gone);
    col = mix(col, [0.68, 0.5, 0.22], 0.75 * gilt);
    // Rubbed at the edges, cracked by the hinge.
    let e = s.min(1.0 - s).min(t.min(1.0 - t) * aspect);
    let rub = (1.0 - smoothstep(0.0, 0.07, e + 0.04 * grit(x * 3.0, y * 3.0, 853))) * 0.6;
    col = mix(col, [0.55, 0.4, 0.27], rub);
    k *= 1.0 - 0.5 * line(s - 0.055, 0.012, 0.02);
    col = mix(col, SOOT, 0.3 * patches(x * 2.0, y * 2.0, 6, 0.6, 854));
    scale(col, k)
}

fn page(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let g = grit(x * 3.0, y * 3.0, 861);
    let (wx, wy) = warp(x * 2.0, y * 2.0, 10.0, 862);
    let stain = smoothstep(0.5, 0.72, fbm(wx, wy, 6, 4, 863) + 0.1 * g);
    let mut col = mix([0.78, 0.7, 0.53], [0.55, 0.42, 0.26], 0.15 + 0.65 * stain);
    // Dark down the gutter and brown at the edges.
    let e = (1.0 - s).min(t).min(1.0 - t);
    col = scale(col, 0.55 + 0.45 * smoothstep(0.0, 0.16, s));
    col = scale(col, 0.7 + 0.3 * smoothstep(0.0, 0.07 + 0.04 * g, e));
    let ink = [0.2, 0.14, 0.1];
    // The circle and what is drawn in it.
    let (cx, cy, cr) = PAGE_CIRCLE;
    let aspect = PAGE.height() / PAGE.width();
    let (dx, dy) = (s - cx, (t - cy) * aspect);
    let (r, a) = (dx.hypot(dy), dy.atan2(dx));
    let mut mark: f32 = 0.0;
    if r < cr * 1.12 {
        mark = line(r - cr, 0.008, 0.012).max(line(r - cr * 0.8, 0.005, 0.012));
        mark = mark.max(
            line(nearest(a, TAU / 12.0, 0.0) * r, 0.006, 0.01)
                * smoothstep(cr * 0.8, cr * 0.82, r)
                * (1.0 - smoothstep(cr, cr * 1.02, r)),
        );
        for k in 0..3 {
            let p = |k: i32| {
                let a = TAU * k as f32 / 3.0 - PI / 2.0;
                (0.78 * cr * a.cos(), 0.78 * cr * a.sin())
            };
            mark = mark.max(line(to_segment(dx, dy, p(k), p(k + 1)), 0.006, 0.012));
        }
    } else if s > 0.14 && s < 0.9 && t > 0.08 && t < 0.93 {
        // Lines of writing: words of uneven length in a cramped hand.
        let row = t / 0.045;
        let (n, f) = (row.floor(), row.fract());
        let word = noise2(s * 260.0, n * 17.0, 40, 40, 864);
        let end = 0.86 - 0.3 * rand(n as u32, 3, 865) * f32::from(n as u32 % 5 == 4);
        let stroke = noise2(s * 500.0, t * 700.0, 128, 64, 866);
        let on = line(f - 0.5, 0.18, 0.2)
            * smoothstep(0.3, 0.4, word)
            * smoothstep(0.36, 0.5, stroke)
            * f32::from(s < end);
        mark = 0.85 * on;
        // The red capital at the head of the page.
        if s < 0.3 && t < 0.21 {
            let (u, v) = ((s - 0.22) / 0.075, (t - 0.145) / 0.055);
            let bowl = line(u.hypot(v) - 0.7, 0.16, 0.12)
                .max(line(u + 0.65, 0.14, 0.1) * f32::from(v.abs() < 1.0));
            col = mix(col, [0.45, 0.11, 0.07], 0.85 * bowl);
            mark = 0.0;
        }
    }
    let faded = 0.65 + 0.35 * noise(x * 3.0, y * 3.0, 40, 867);
    mix(scale(col, 1.0 + 0.12 * g), ink, mark * faded)
}

fn leaves(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let g = grit(x * 3.0, y * 3.0, 871);
    // Leaves lying a little unevenly, some proud and some torn short.
    let u = s + 0.03 * (noise(t * 128.0, 3.0, 10, 872) - 0.5);
    let leaf = noise2(u * 128.0, t * 20.0, 26, 2, 873);
    let k = 0.62 + 0.55 * leaf + 0.15 * g;
    let col = mix(
        [0.66, 0.56, 0.4],
        [0.42, 0.3, 0.19],
        patches(x * 2.0, y * 2.0, 7, 0.55, 874),
    );
    let e = s.min(1.0 - s);
    scale(col, k * (0.55 + 0.45 * smoothstep(0.0, 0.16, e)))
}

fn spine(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let col = binding(x, y, 851);
    let d = nearest(t, 0.2, 0.1);
    let cord = |_: f32, t: f32| 0.03 * line(nearest(t, 0.2, 0.1), 0.008, 0.022);
    let mut k = relief(s, t, 0.35, cord);
    // Lit along its crown, dark where it turns under at both sides.
    k *= 0.55 + 0.6 * (1.0 - (2.0 * s - 0.85).powi(2)).max(0.0);
    if (t - 0.4).abs() < 0.07 && (s - 0.5).abs() < 0.42 {
        let e = 0.07 - (t - 0.4).abs();
        let gilt = line(e - 0.012, 0.004, 0.008).max(
            line(t - 0.4, 0.012, 0.01)
                * smoothstep(0.35, 0.5, noise(s * 300.0, t * 128.0, 60, 881)),
        );
        let label = mix([0.16, 0.08, 0.06], [0.66, 0.48, 0.22], 0.8 * gilt);
        return scale(label, k);
    }
    let rub = line(d, 0.008, 0.02) * 0.4;
    scale(mix(col, [0.55, 0.4, 0.27], rub), k)
}

// ---------------------------------------------------------------------------
// Cloth, fur and feathers.

fn damask(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    // An ogee of leaves about a flower, the next row's set half a step
    // over; every wave whole across the patch, so that it meets itself.
    let figure = |s: f32, t: f32| {
        let one = |s: f32, t: f32| {
            let (u, v) = (s.rem_euclid(1.0) - 0.5, t.rem_euclid(1.0) - 0.5);
            let ogee = u.abs() - 0.25 * (1.0 + (TAU * v).cos()) * 0.92;
            let (r, a) = (u.hypot(v * 0.8), (v * 0.8).atan2(u));
            let bloom = r - 0.13 * (1.0 + 0.45 * (a * 6.0).cos());
            let stem = line(u - 0.03 * (TAU * 2.0 * v).sin(), 0.015, 0.02)
                * smoothstep(0.17, 0.2, v.abs());
            line(ogee, 0.028, 0.02)
                .max(1.0 - smoothstep(0.0, 0.02, bloom))
                .max(stem)
        };
        one(s, t)
    };
    let f = figure(s, t);
    // A twill that runs one way in the ground and the other in the figure.
    let (tx, ty) = (s * 24.0, t * 24.0);
    let twill = |d: f32| 0.5 + 0.5 * ((tx + d * ty) * TAU).sin();
    let weave = lerp(twill(1.0), twill(-1.0), f);
    let col = mix([0.42, 0.41, 0.4], [0.74, 0.71, 0.66], f);
    let worn = patches(x * 2.0, y * 2.0, 8, 0.6, 891);
    let k = relief(s, t, 0.018, figure) * (0.86 + 0.2 * weave) * (1.0 - 0.18 * worn);
    scale(col, k)
}

fn embroidery(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    // Between two corded edges, a lozenge and a flower by turns.
    let sewn = |s: f32, t: f32| {
        let e = s.min(1.0 - s);
        let cord = line(e - 0.1, 0.035, 0.04) * (0.75 + 0.25 * (t * TAU * 24.0).sin());
        let u = (t * 3.0).rem_euclid(1.0) - 0.5;
        let (dx, dy) = ((s - 0.5) * 0.8, u * 1.25);
        let lozenge = line((dx.abs() * 1.2 + dy.abs()) - 0.36, 0.03, 0.04);
        let (r, a) = (dx.hypot(dy), dy.atan2(dx));
        let bloom = 1.0 - smoothstep(0.0, 0.04, r - 0.13 * (1.0 + 0.5 * (4.0 * a).cos()));
        let knot = 1.0 - smoothstep(0.05, 0.09, dx.abs().hypot(0.5 - u.abs()));
        cord.max(lozenge).max(bloom).max(knot)
    };
    let f = sewn(s, t);
    let g = grit(x * 3.0, y * 3.0, 901);
    let weave = 0.8 + 0.4 * noise2(x * 3.0, y * 3.0, 90, 90, 902);
    let cloth = scale([0.24, 0.13, 0.11], weave);
    let thread = 0.82 + 0.3 * ((s * 9.0 + t * 40.0) * TAU).sin() * 0.5;
    let gold = scale([0.7, 0.53, 0.26], thread + 0.2 * g);
    let gone = patches(x * 3.0, y * 3.0, 9, 0.62, 903);
    scale(
        mix(cloth, gold, f * (1.0 - 0.7 * gone)),
        relief(s, t, 0.03, sewn),
    )
}

fn fur(s: f32, t: f32, _x: f32, _y: f32) -> [f32; 3] {
    // Locks lying over one another down the picture, each a wedge of hairs
    // with a pale tip over a dark root.
    let (x, y) = (s * S, t * S);
    let mut k: f32 = 0.0;
    let mut top = 0.0;
    for (n, seed) in [(9u32, 911u32), (13, 912)] {
        let c = cells(x + 5.0 * (noise(x, y, 6, 913) - 0.5), y, n, seed);
        let lean = 0.5 * (rand(c.id, 1, seed) - 0.5);
        let (u, v) = (c.off.0 - lean * c.off.1, c.off.1);
        // Down the lock: narrower and paler to its tip.
        let tip = smoothstep(-0.7, 0.6, v);
        let side = 1.0 - smoothstep(0.1, 0.55 * (1.15 - 0.7 * tip), u.abs());
        let lock = side * (0.4 + 0.6 * tip);
        k += lock * 0.42;
        top += tip * side * 0.5;
    }
    let hair = noise2(x, y, 128, 14, 914);
    let fine = noise2(x, y, 256, 26, 915);
    let col = mix(
        [0.36, 0.33, 0.3],
        [0.74, 0.7, 0.63],
        (0.2 + 0.8 * top).min(1.0),
    );
    scale(
        col,
        0.42 + 0.55 * k + 0.34 * (hair - 0.5) + 0.25 * (fine - 0.5) + 0.15,
    )
}

fn feather(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let u = (s - 0.5).abs();
    // Barbs sweeping up from the quill, and dark bars across them.
    let sweep = t + 0.35 * u;
    let barb = 0.5 + 0.5 * (sweep * TAU * 26.0).sin();
    let bar = smoothstep(
        0.35,
        0.6,
        (sweep * TAU * 4.5).sin() + 0.5 * noise(x * 3.0, y * 3.0, 20, 921) - 0.2,
    );
    let mut col = mix([0.72, 0.67, 0.58], [0.3, 0.25, 0.2], 0.8 * bar);
    col = scale(col, 0.78 + 0.3 * barb);
    // Split here and there where the barbs have parted.
    let split = smoothstep(0.8, 0.86, noise2(s * 20.0, sweep * 128.0, 6, 22, 922));
    col = scale(col, 1.0 - 0.6 * split * smoothstep(0.1, 0.2, u));
    let quill = line(s - 0.5, 0.03, 0.03);
    col = mix(col, [0.8, 0.74, 0.6], quill);
    scale(col, 1.0 - 0.35 * line(s - 0.58, 0.02, 0.05))
}

fn winding(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    // Six turns of a strip, each lapping the last on a slant.
    let q = t * 6.0 + 0.45 * s + 0.5;
    let (n, f) = ((q.floor() as i32).rem_euclid(6) as u32, q - q.floor());
    let (gx, gy) = (x * 3.0, y * 3.0);
    let weave = 0.78 + 0.22 * ((gx * 2.2).sin() * (gy * 2.2).sin()) + 0.25 * grit(gx, gy, 931);
    let fray = 0.07 * noise(gx, gy, 90, 932);
    let mut k = weave * (0.9 + 0.12 * rand(n, 1, 933));
    // The dark tuck under the next turn, and the lit rolled edge over it.
    k *= 1.0 - 0.65 * (1.0 - smoothstep(0.02, 0.15 + fray, f));
    k *= 1.0 + 0.2 * line(f - 0.24, 0.04, 0.06);
    let stain = patches(x * 2.0, y * 2.0, 6, 0.54, 934);
    let col = mix([0.62, 0.55, 0.43], [0.38, 0.27, 0.17], 0.7 * stain);
    scale(col, k)
}

// ---------------------------------------------------------------------------
// Leather, wood and bone.

fn case(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let aspect = CASE.height() / CASE.width();
    let tooled = |s: f32, t: f32| {
        let e = s.min(1.0 - s).min(t.min(1.0 - t) * aspect);
        let border = line(e - 0.15, 0.01, 0.02);
        // Lozenges down the panel, a stud's dimple in each.
        let v = (t * 5.0).rem_euclid(1.0) - 0.5;
        let u = (s - 0.5) * 1.5;
        let net = line(u.abs() + v.abs() * 0.9 - 0.42, 0.02, 0.04);
        let dot = 1.0 - smoothstep(0.05, 0.1, u.hypot(v));
        border.max(net.max(dot) * smoothstep(0.17, 0.19, e))
    };
    let col = tinted(leather_at(x * 3.0, y * 3.0, 941), [1.5, 1.35, 1.2]);
    let mut k = relief(s, t, -0.03, tooled) * (1.0 - 0.35 * tooled(s, t));
    let e = s.min(1.0 - s);
    let v = t.min(1.0 - t) * aspect;
    let st = stitching(t, e - 0.07, 0.045, 0.03).max(stitching(s, v - 0.07, 0.06, 0.03));
    k *= 0.8 + 0.2 * smoothstep(0.0, 0.05, e.min(v));
    let col = mix(col, [0.72, 0.62, 0.44], 0.8 * st);
    // Scuffed along its edges and rained on.
    let scuff = patches(x * 3.0, y * 3.0, 6, 0.6, 942);
    scale(mix(col, [0.6, 0.48, 0.33], 0.22 * scuff), k)
}

/// A stroke of a pen or a chisel, from point to point.
pub type Stroke = ((f32, f32), (f32, f32));

/// The strokes of six runes, each in a box one unit square.
const RUNE_STROKES: [&[Stroke]; 6] = [
    &[
        ((0.3, 0.0), (0.3, 1.0)),
        ((0.3, 0.1), (0.8, 0.4)),
        ((0.3, 0.45), (0.8, 0.75)),
    ],
    &[
        ((0.5, 0.0), (0.5, 1.0)),
        ((0.5, 0.0), (0.1, 0.35)),
        ((0.5, 0.0), (0.9, 0.35)),
    ],
    &[
        ((0.2, 0.0), (0.2, 1.0)),
        ((0.8, 0.0), (0.8, 1.0)),
        ((0.2, 0.3), (0.8, 0.7)),
    ],
    &[
        ((0.8, 0.0), (0.25, 0.5)),
        ((0.25, 0.5), (0.8, 1.0)),
        ((0.55, 0.5), (0.95, 0.5)),
    ],
    &[((0.2, 0.0), (0.8, 1.0)), ((0.8, 0.0), (0.2, 1.0))],
    &[
        ((0.25, 0.0), (0.25, 1.0)),
        ((0.25, 0.05), (0.75, 0.3)),
        ((0.75, 0.3), (0.25, 0.55)),
        ((0.4, 0.5), (0.8, 1.0)),
    ],
];

fn runes(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let cut = |s: f32, t: f32| {
        let v = t * 6.0;
        let n = (v.floor().clamp(0.0, 5.0)) as usize;
        let (u, v) = ((s - 0.18) / 0.64, (v - n as f32 - 0.16) / 0.68);
        RUNE_STROKES[n]
            .iter()
            .map(|&(a, b)| line(to_segment(u, v, a, b), 0.05, 0.06))
            .fold(0.0f32, f32::max)
    };
    let g = grit(x * 3.0, y * 3.0, 951);
    let c = cut(s, t);
    let k = (0.86 + 0.24 * fbm(x * 3.0, y * 3.0, 10, 3, 952) + 0.25 * g) * relief(s, t, -0.05, cut);
    let col = scale([0.7, 0.67, 0.6], k);
    mix(col, [0.13, 0.1, 0.08], 0.85 * c)
}

fn carving(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let aspect = CARVING.height() / CARVING.width();
    let cut = |s: f32, t: f32| {
        let (u, v) = ((s - 0.5).abs() * 2.0, t);
        // Heavy brows slanting to a long beak of a nose, round eyes, a
        // square mouth of teeth, and a notched band over and under.
        let brow = 0.16
            * (1.0 - smoothstep(0.0, 0.05, (v - 0.25 + 0.1 * u).abs() - 0.025))
            * f32::from(u < 0.86);
        let nose = 0.2
            * (1.0
                - smoothstep(
                    0.06 + 0.22 * (v - 0.25).max(0.0),
                    0.13 + 0.3 * (v - 0.25).max(0.0),
                    u,
                ))
            * smoothstep(0.24, 0.3, v)
            * (1.0 - smoothstep(0.55, 0.6, v));
        let eye = (u - 0.47).hypot((v - 0.375) * aspect * 1.4);
        let ball = 0.13 * (1.0 - smoothstep(0.1, 0.17, eye)) - 0.12 * line(eye - 0.23, 0.02, 0.06);
        let mouth = f32::from(u < 0.72 && (0.65..0.82).contains(&v));
        let gap = line(nearest(u, 0.24, 0.12), 0.018, 0.03).max(line(v - 0.735, 0.006, 0.012));
        let teeth = mouth * (0.02 - 0.2 * gap);
        let lip = -0.16 * line((v - 0.735).abs() - 0.105, 0.006, 0.015) * f32::from(u < 0.8);
        let band = |c: f32| {
            let in_band = f32::from((v - c).abs() < 0.055);
            let notch = (nearest(s, 0.2, 0.1).abs() * 5.0 + (v - c) * 6.0).abs();
            in_band * (0.1 - 0.12 * line(notch - 0.3, 0.05, 0.1))
        };
        brow + nose + ball + teeth + lip + band(0.07) + band(0.93)
    };
    let wood = timber_at(y * 2.0, x * 2.0, (s - 0.5) * 40.0, 24.0, 3, 961);
    let col = mix(scale(wood, 1.35), [0.64, 0.52, 0.38], 0.35);
    let h = cut(s, t);
    let deep = smoothstep(0.0, 0.15, -h);
    let k = relief(s, t, 0.13, cut);
    // Old red paint left in the hollows of the bands and round the eyes.
    let red =
        f32::from((t - 0.07).abs() < 0.055 || (t - 0.93).abs() < 0.055 || (0.3..0.45).contains(&t))
            * smoothstep(0.02, 0.1, -h);
    let col = mix(col, [0.5, 0.17, 0.11], 0.6 * red);
    scale(mix(col, SOOT, 0.55 * deep), k)
}

// ---------------------------------------------------------------------------
// Struck, drawn and enamelled.

/// Neutral worked metal: rubbed bright on what stands up, dark in what does
/// not.
fn worked(h: f32, k: f32, x: f32, y: f32, seed: u32) -> [f32; 3] {
    let metal = scale(steel_at(x * 3.0, y * 3.0, seed), 1.25);
    let low = 1.0 - smoothstep(0.02, 0.4, h);
    scale(mix(metal, [0.24, 0.22, 0.19], 0.55 * low), k)
}

fn medal(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let struck = |s: f32, t: f32| {
        let (dx, dy) = (s * 2.0 - 1.0, t * 2.0 - 1.0);
        let (r, a) = (dx.hypot(dy), dy.atan2(dx));
        let rope = line(r - 0.86, 0.06, 0.05) * (0.7 + 0.3 * (a * 30.0 + r * 14.0).sin());
        let inner = 0.6 * line(r - 0.72, 0.015, 0.03);
        // The tower, battered at its foot, with a door and three merlons.
        let half = 0.17 + 0.1 * smoothstep(0.25, 0.6, dy);
        let wall = f32::from(dx.abs() < half && dy > -0.08 && dy < 0.56);
        let head = f32::from(dx.abs() < 0.25 && dy > -0.17 && dy <= -0.05);
        let merlon = f32::from(
            nearest(dx, 0.19, 0.0).abs() < 0.06 && dx.abs() < 0.26 && dy > -0.29 && dy <= -0.16,
        );
        let door = f32::from(dx.abs() < 0.07 && dy > 0.27);
        let tower = (wall.max(head).max(merlon)) * (1.0 - door);
        // The moon lying on its back over it.
        let moon = f32::from(dx.hypot(dy + 0.42) < 0.24 && dx.hypot(dy + 0.52) > 0.2);
        let star = |cx: f32, cy: f32| 1.0 - smoothstep(0.03, 0.07, (dx.abs() - cx).hypot(dy - cy));
        rope.max(inner)
            .max(tower * 0.9)
            .max(moon)
            .max(star(0.45, 0.05))
            .max(star(0.42, 0.36))
    };
    // Height smoothed a little, as a die leaves it.
    let soft = |s: f32, t: f32| {
        let e = 0.016;
        (struck(s, t) * 2.0
            + struck(s + e, t)
            + struck(s - e, t)
            + struck(s, t + e)
            + struck(s, t - e))
            / 6.0
    };
    worked(soft(s, t), relief(s, t, 0.045, soft), x, y, 971)
}

fn filigree(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let wire = |s: f32, t: f32| {
        // Scrolls: a spiral in each quarter turning against its neighbour.
        let (u, v) = (s * 4.0, t * 4.0);
        let odd = (u.floor() as i32 + v.floor() as i32).rem_euclid(2) == 1;
        let (fu, fv) = (u - u.floor() - 0.5, v - v.floor() - 0.5);
        let fu = if odd { -fu } else { fu };
        let (r, a) = (fu.hypot(fv), fv.atan2(fu));
        let turn = (a / TAU + r * 4.2).rem_euclid(1.0) - 0.5;
        let spiral = line(turn, 0.13, 0.12) * (1.0 - smoothstep(0.4, 0.47, r));
        let bead = 1.0 - smoothstep(0.06, 0.12, r);
        let (cu, cv) = (0.5 - fu.abs(), 0.5 - fv.abs());
        let corner = 1.0 - smoothstep(0.08, 0.15, cu.hypot(cv));
        spiral.max(bead).max(corner)
    };
    worked(wire(s, t), relief(s, t, 0.02, wire), x, y, 981)
}

fn dial(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let (dx, dy) = (s * 2.0 - 1.0, t * 2.0 - 1.0);
    let (r, a) = (dx.hypot(dy), dx.atan2(-dy));
    let g = grit(x * 3.0, y * 3.0, 991);
    let stain = patches(x * 2.0, y * 2.0, 6, 0.55, 992);
    let card = scale(
        mix([0.76, 0.69, 0.53], [0.55, 0.43, 0.27], 0.5 * stain),
        1.0 + 0.15 * g,
    );
    let ink = [0.13, 0.12, 0.13];
    let red = [0.44, 0.12, 0.08];
    let mut col = card;
    // Two rings with ticks between them.
    let ring = line(r - 0.93, 0.012, 0.03).max(line(r - 0.74, 0.012, 0.03));
    let tick =
        line(nearest(a, TAU / 32.0, 0.0) * r, 0.014, 0.025) * f32::from((0.74..0.93).contains(&r));
    col = mix(col, ink, 0.85 * ring.max(tick));
    // The star: four long points over four short, each half dark.
    for (turn, long, wide) in [(PI / 4.0, 0.46, 0.14), (0.0, 0.7, 0.17)] {
        let b = nearest(a, PI / 2.0, turn);
        let (across, out) = (r * b.sin(), r * b.cos());
        let half = wide * (1.0 - out / long) * smoothstep(0.0, 0.12, out);
        if out < long && across.abs() < half {
            let north = turn == 0.0 && a.abs() < 0.5;
            let shade = if across > 0.0 { ink } else { [0.5, 0.42, 0.3] };
            col = if north && across > 0.0 { red } else { shade };
            col = scale(col, 1.0 + 0.2 * g);
        }
    }
    scale(col, 1.0 - 0.45 * smoothstep(0.86, 1.05, r))
}

fn enamel(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let (dx, dy) = (s * 2.0 - 1.0, t * 2.0 - 1.0);
    let (r, a) = (dx.hypot(dy), dy.atan2(dx));
    let petal = 0.62 * (0.55 + 0.45 * (a * 3.0).cos().abs());
    let outer = 0.86;
    let g =
        1.0 + 0.3 * grit(x * 3.0, y * 3.0, 1001) + 0.25 * (noise(x * 2.0, y * 2.0, 20, 1002) - 0.5);
    let glass = if r < 0.2 {
        [0.62, 0.5, 0.3]
    } else if r < petal {
        [0.15, 0.25, 0.36]
    } else if r < outer {
        if (a * 6.0).cos() > 0.2 && r > 0.66 {
            [0.2, 0.33, 0.2]
        } else {
            [0.36, 0.1, 0.09]
        }
    } else {
        [0.15, 0.25, 0.36]
    };
    let wire = [
        line(r - 0.2, 0.02, 0.03),
        line(r - petal, 0.025, 0.035),
        line(r - outer, 0.025, 0.03),
        line(r - 0.97, 0.03, 0.03),
    ]
    .into_iter()
    .fold(0.0f32, f32::max);
    // A soft gleam on each cell, high and to the left.
    let gleam = 1.0 + 0.35 * (-0.5 * dx - 0.6 * dy);
    mix(scale(glass, g * gleam), scale([0.74, 0.58, 0.3], g), wire)
}

fn eye(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let (dx, dy) = (s * 2.0 - 1.0, t * 2.0 - 1.0);
    let (r, a) = (dx.hypot(dy), dy.atan2(dx));
    let (gx, gy) = (x * 3.0, y * 3.0);
    // The white, yellowed, its veins thickening away from the iris.
    let (wx, wy) = warp(gx, gy, 18.0, 1011);
    let vein = contour(fbm(wx, wy, 9, 3, 1012), 0.01, 0.045) * smoothstep(0.42, 0.8, r);
    let mut col = scale([0.66, 0.55, 0.4], 0.85 + 0.3 * noise(gx, gy, 40, 1013));
    col = mix(
        col,
        [0.45, 0.09, 0.05],
        0.8 * vein + 0.25 * smoothstep(0.6, 1.0, r),
    );
    if r < 0.5 {
        // The iris: fibres of fire, dark at its rim.
        let fibre = noise2(a / TAU * S, r * 60.0, 44, 5, 1014);
        let fire = mix(
            [0.75, 0.2, 0.04],
            [0.98, 0.7, 0.22],
            smoothstep(0.42, 0.12, r) * 0.7 + 0.5 * (fibre - 0.3),
        );
        col = scale(fire, 0.75 + 0.5 * fibre);
        col = mix(col, [0.14, 0.03, 0.02], smoothstep(0.42, 0.5, r));
    }
    // The slit of the pupil.
    let slit = (dx.abs() / 0.09).powi(2) + (dy.abs() / 0.36).powi(2);
    mix([0.03, 0.02, 0.02], col, smoothstep(0.75, 1.1, slit))
}

fn likeness(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let (dx, dy) = (
        s * 2.0 - 1.0,
        (t * 2.0 - 1.0) * LIKENESS.height() / LIKENESS.width(),
    );
    let g = 1.0 + 0.3 * grit(x * 3.0, y * 3.0, 1021);
    let crack = contour(fbm(x * 3.0, y * 3.0, 7, 3, 1022), 0.0, 0.012);
    let mut col = mix(
        [0.2, 0.24, 0.24],
        [0.1, 0.11, 0.11],
        smoothstep(0.2, 1.3, dx.hypot(dy)),
    );
    // Shoulders and a hood, dark red.
    let shoulders = dy > 0.62 - 0.12 * (1.0 - dx * dx) && dx.abs() < 0.86;
    let hood =
        (dx / 0.52).hypot((dy + 0.12) / 0.66) < 1.0 || (dx.abs() < 0.4 && dy > 0.0 && dy < 0.75);
    if shoulders || hood {
        col = scale([0.36, 0.13, 0.1], 1.0 - 0.35 * dx);
    }
    let face = (dx / 0.31).hypot((dy + 0.08) / 0.42);
    if face < 1.0 || (dx.abs() < 0.13 && dy > 0.2 && dy < 0.6) {
        col = scale(
            [0.72, 0.56, 0.42],
            1.0 - 0.45 * (dx + 0.12).max(0.0) / 0.4 - 0.2 * smoothstep(0.6, 1.0, face),
        );
        let socket = 1.0 - smoothstep(0.05, 0.09, (dx.abs() - 0.13).hypot((dy + 0.12) * 1.6));
        let mouth = line(dy - 0.14, 0.015, 0.03) * f32::from(dx.abs() < 0.09);
        let nose = line(dx - 0.03, 0.012, 0.03) * f32::from((-0.1..0.05).contains(&dy));
        col = mix(
            col,
            [0.24, 0.13, 0.1],
            0.8 * socket.max(mouth).max(0.5 * nose),
        );
    }
    scale(mix(col, SOOT, 0.5 * crack), g)
}

fn muscle(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let (gx, gy) = (x * 3.0, y * 3.0);
    let g = grit(gx, gy, 1031);
    // Fibres wound aslant round it.
    let fibre = noise2(gx + gy * 0.8, gy - gx * 0.8, 40, 8, 1032);
    let mut col = scale([0.42, 0.11, 0.09], 0.62 + 0.6 * fibre + 0.3 * g);
    let fat = patches(
        gx,
        gy,
        5,
        0.6 - 0.12 * (1.0 - smoothstep(0.0, 0.3, t)),
        1033,
    );
    col = mix(col, scale([0.66, 0.5, 0.3], 0.85 + 0.3 * g), 0.75 * fat);
    // Vessels branching down from the crown.
    let (wx, _) = warp(gx, gy, 16.0, 1034);
    let trunk =
        |at: f32, w: f32| line((wx / 128.0 * 2.0).rem_euclid(1.0) - at, w * (1.1 - t), 0.02);
    let vessel = trunk(0.32, 0.03).max(trunk(0.7, 0.024));
    col = mix(col, [0.2, 0.05, 0.08], 0.75 * vessel);
    let (wet, _) = strokes(gx, gy, 12, 1035, 0.3, 0.4, 0.5, (0.8, 0.5));
    scale(col, (1.0 + 0.5 * wet) * (1.0 - 0.2 * s * t))
}

// ---------------------------------------------------------------------------
// The sheet.

/// Every patch of the sheet, for the tests.
#[cfg(test)]
const ALL: [Rect; 22] = [
    PAINTWORK, TOME, PAGE, LEAVES, SPINE, FEATHER, TARGE, DAMASK, CASE, EMBROIDERY, FUR, RUNES,
    MEDAL, DIAL, CARVING, WINDING, ENAMEL, EYE, COWHIDE, LIKENESS, MUSCLE, FILIGREE,
];

/// Painted detail for regalia, prizes and trophies, cut into patches.
pub fn regalia() -> Image {
    patchwork(&PATCHES)
}

/// Every patch with its painter.
const PATCHES: [(Rect, Painter<'static>); 22] = [
    (PAINTWORK, &paintwork),
    (TOME, &tome),
    (PAGE, &page),
    (LEAVES, &leaves),
    (SPINE, &spine),
    (FEATHER, &feather),
    (TARGE, &targe),
    (DAMASK, &damask),
    (CASE, &case),
    (EMBROIDERY, &embroidery),
    (FUR, &fur),
    (RUNES, &runes),
    (MEDAL, &medal),
    (DIAL, &dial),
    (CARVING, &carving),
    (WINDING, &winding),
    (ENAMEL, &enamel),
    (EYE, &eye),
    (COWHIDE, &cowhide),
    (LIKENESS, &likeness),
    (MUSCLE, &muscle),
    (FILIGREE, &filigree),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patches_stay_on_the_sheet_and_apart() {
        for (i, a) in ALL.iter().enumerate() {
            assert!(
                a.x0 >= 1.0 && a.y0 >= 1.0 && a.x1 <= S - 1.0 && a.y1 <= S - 1.0,
                "{a:?}"
            );
            for b in &ALL[i + 1..] {
                // At least a two-unit gutter between any two.
                let apart = a.x1 + 2.0 <= b.x0
                    || b.x1 + 2.0 <= a.x0
                    || a.y1 + 2.0 <= b.y0
                    || b.y1 + 2.0 <= a.y0;
                assert!(apart, "{a:?} and {b:?} overlap");
            }
        }
    }

    fn at(img: &Image, r: Rect, s: f32, t: f32) -> f32 {
        let [u, v] = r.uv(s, t);
        let p = img.get((u * SIZE as f32) as u32, (v * SIZE as f32) as u32);
        0.299 * f32::from(p[0]) + 0.587 * f32::from(p[1]) + 0.114 * f32::from(p[2])
    }

    #[test]
    fn what_repeats_meets_itself() {
        let img = regalia();
        // End to end, about as like as any two neighbours: what runs down
        // the picture, and what is laid on every side.
        for (r, across) in [
            (EMBROIDERY, false),
            (WINDING, false),
            (FUR, false),
            (FUR, true),
            (DAMASK, false),
            (DAMASK, true),
            (FILIGREE, false),
            (FILIGREE, true),
        ] {
            let n = 24;
            let gap: f32 = (0..n)
                .map(|i| {
                    let u = (i as f32 + 0.5) / n as f32;
                    let (a, b) = if across {
                        (at(&img, r, 0.0, u), at(&img, r, 1.0, u))
                    } else {
                        (at(&img, r, u, 0.0), at(&img, r, u, 1.0))
                    };
                    (a - b).abs()
                })
                .sum::<f32>()
                / n as f32;
            assert!(gap < 32.0, "{r:?} across {across}: {gap}");
        }
    }

    #[test]
    fn nothing_on_it_is_black_or_white() {
        // A dark thing is soot, not a hole, and a pale one old bone.
        let img = regalia();
        for r in ALL {
            let n = 20;
            let mean = (0..n * n)
                .map(|i| at(&img, r, (i % n) as f32 / 19.0, (i / n) as f32 / 19.0))
                .sum::<f32>()
                / (n * n) as f32;
            assert!((30.0..185.0).contains(&mean), "{r:?}: {mean}");
        }
    }
}
