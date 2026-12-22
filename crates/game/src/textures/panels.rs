//! What the menus are made of (`docs/ART.md`, 2.7): old planks for the
//! boards behind everything, and a sheet of worked trim, cut into pieces
//! that [`crate::trim`] lays round panels, plates, cells and buttons.
//!
//! The trim is painted at two texels to a pixel of the design, so it is
//! sharp on a large window and smoothed down on a small one. Where a colour
//! is up to the screen (an item's rarity, a bar's fill) the piece is
//! painted in greys, to be tinted.

use std::f32::consts::PI;

use super::materials::timber_at;
use super::*;

/// Planks across the board layer, one above another, each running the whole
/// width and tiling along it.
pub const PLANKS: u32 = 8;

/// A piece of the trim sheet, in texels, and how far in from its edges its
/// corners reach: between them its edges repeat.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    pub cut: u32,
}

const fn piece(x: u32, y: u32, w: u32, h: u32, cut: u32) -> Piece {
    Piece { x, y, w, h, cut }
}

/// A worked-iron frame with bronze inside it, forged corners and bosses.
pub const FRAME: Piece = piece(0, 0, 128, 128, 32);
/// The worn bronze edge and stitching of a leather plate, with rivets.
pub const PLATE: Piece = piece(132, 0, 64, 64, 16);
/// A sunken well for one thing, filled.
pub const WELL: Piece = piece(132, 68, 64, 64, 24);
/// A bevelled metal rim and the light it throws inward, in greys.
pub const RIM: Piece = piece(0, 132, 64, 64, 24);
/// A raised button, filled, in bronze.
pub const BUTTON: Piece = piece(200, 0, 48, 48, 14);
/// A soft shadow, dark in the middle and gone at its edges.
pub const SHADOW: Piece = piece(68, 136, 64, 64, 28);
/// A round pool of light, in white.
pub const POOL: Piece = piece(136, 136, 64, 64, 0);
/// A domed rivet.
pub const STUD: Piece = piece(200, 52, 16, 16, 0);
/// The knob of a slider.
pub const KNOB: Piece = piece(220, 52, 28, 28, 0);
/// A check mark and a plus, in white.
pub const CHECK: Piece = piece(204, 84, 40, 40, 0);
pub const PLUS: Piece = piece(204, 128, 40, 40, 0);
/// A rule that thins away to both ends from a lozenge, in white.
pub const RULE: Piece = piece(0, 204, 128, 16, 0);
/// The roundness of a bar's fill, in greys.
pub const BAR: Piece = piece(136, 208, 16, 32, 0);
/// The thin lit frame round what is chosen, in greys.
pub const CHOSEN: Piece = piece(204, 172, 48, 48, 20);

const PIECES: [Piece; 14] = [
    FRAME, PLATE, WELL, RIM, BUTTON, SHADOW, POOL, STUD, KNOB, CHECK, PLUS, RULE, BAR, CHOSEN,
];

const IRON: [f32; 3] = [0.27, 0.26, 0.25];
const RUST: [f32; 3] = [0.30, 0.19, 0.12];
const BRONZE: [f32; 3] = [0.47, 0.37, 0.23];
const TARNISH: [f32; 3] = [0.25, 0.23, 0.16];
const THREAD: [f32; 3] = [0.45, 0.37, 0.26];
const HOLLOW: [f32; 3] = [0.075, 0.062, 0.05];

/// Old planks, one above another, for [`crate::trim::boards`] to cut
/// lengths from.
pub fn planks() -> Image {
    let tall = S / PLANKS as f32;
    paint(|x, y| {
        let id = (y / tall) as u32;
        let across = y - (id as f32 + 0.5) * tall;
        let col = timber_at(x, y, across, tall / 2.0, id, 0x9a11);
        // Handled smooth: the grain stays, its harshest contrast goes.
        let worn = mix(col, [0.27, 0.21, 0.15], 0.35);
        let edge = tall / 2.0 - across.abs();
        let round = smoothstep(0.0, 5.0, edge);
        let lit = if across < 0.0 { 0.22 } else { -0.18 };
        scale(
            worn,
            (0.45 + 0.55 * round) * (1.0 + lit * (1.0 - smoothstep(1.0, 7.0, edge))),
        )
    })
}

/// A colour and how much of it covers what is behind, both straight.
type Ink = ([f32; 3], f32);
const NOTHING: Ink = ([0.05, 0.04, 0.03], 0.0);

/// `top` laid over `under`.
fn over(top: Ink, under: Ink) -> Ink {
    let a = top.1 + under.1 * (1.0 - top.1);
    if a <= 0.0 {
        return NOTHING;
    }
    (mix(under.0, top.0, top.1 / a), a)
}

/// Where a texel is in a frame: how far in from the nearest edge, how far
/// along that edge from its left or top end, and how squarely the edge
/// there faces the light, up and to the left (1 to -1).
struct Edge {
    depth: f32,
    along: f32,
    light: f32,
}

fn edge(x: f32, y: f32, w: f32, h: f32) -> Edge {
    let sides = [
        (y, x, 1.0),
        (x, y, 0.65),
        (w - x, y, -0.65),
        (h - y, x, -1.0),
    ];
    let mut best = sides[0];
    for s in sides {
        if s.0 < best.0 {
            best = s;
        }
    }
    Edge {
        depth: best.0,
        along: best.1,
        light: best.2,
    }
}

/// Noise along a piece's edge that repeats with the stretch between its
/// corners, so the repeats join.
fn along(p: Piece, e: &Edge, cells: u32, seed: u32) -> f32 {
    let run = (p.w - 2 * p.cut) as f32;
    let t = (e.along - p.cut as f32) * S / run;
    fbm2(t, e.depth * 6.0, cells, 24, 3, seed)
}

/// How a rounded bar of metal from `a` to `b` in from the edge takes the
/// light at `depth`: up to about 1 either way from 0.
fn bevel(depth: f32, a: f32, b: f32, light: f32) -> f32 {
    let t = ((depth - a) / (b - a)).clamp(0.0, 1.0);
    (t * PI).cos() * light
}

/// Covers from `a` to `b`, soft over half a texel each way.
fn band(d: f32, a: f32, b: f32) -> f32 {
    smoothstep(a - 0.5, a + 0.5, d) * (1.0 - smoothstep(b - 0.5, b + 0.5, d))
}

/// A dome of radius `r` centred on (`cx`, `cy`), its cast shadow with it.
fn dome(x: f32, y: f32, cx: f32, cy: f32, r: f32, col: [f32; 3]) -> Ink {
    let (dx, dy) = ((x - cx) / r, (y - cy) / r);
    let d = dx.hypot(dy);
    let cover = 1.0 - smoothstep(1.0 - 0.6 / r, 1.0 + 0.6 / r, d);
    let z = (1.0 - (d * d).min(1.0)).sqrt();
    let lit = (-0.5 * dx - 0.62 * dy + 0.6 * z).max(0.0);
    let glint = lit.powi(12) * 0.5;
    let c = scale(col, 0.3 + 1.1 * lit);
    let body = ([c[0] + glint, c[1] + glint, c[2] + glint * 0.85], cover);
    let under = ((x - cx - 0.25 * r).hypot(y - cy - 0.35 * r)) / r;
    let shade = (
        [0.03, 0.025, 0.02],
        0.7 * (1.0 - smoothstep(0.8, 1.35, under)),
    );
    over(body, shade)
}

/// Distance from a point to a segment.
fn to_line(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
}

/// How far in from the edge of a round-cornered box; negative outside it.
fn inside(x: f32, y: f32, w: f32, h: f32, r: f32) -> f32 {
    let dx = (x - w / 2.0).abs() - (w / 2.0 - r);
    let dy = (y - h / 2.0).abs() - (h / 2.0 - r);
    r - dx.max(0.0).hypot(dy.max(0.0)) - dx.max(dy).min(0.0)
}

fn frame(x: f32, y: f32) -> Ink {
    let p = FRAME;
    let (w, h) = (p.w as f32, p.h as f32);
    let e = edge(x, y, w, h);
    let n = along(p, &e, 6, 0xf4a);
    let fine = along(p, &e, 24, 0xf4b);
    // The iron band: hammered, its edges knocked about and gone to rust.
    let ragged = 1.0 + 1.6 * (fine - 0.5);
    let rust = smoothstep(0.55, 0.7, n + 0.25 * (fine - 0.5));
    let metal = mix(IRON, RUST, 0.6 * rust);
    let face = 0.72 + 0.5 * fine + 0.3 * n;
    let rolled = bevel(e.depth, 0.5, 11.0, e.light);
    let nick = smoothstep(0.62, 0.7, fine) * band(e.depth, 0.0, 3.5);
    let iron = scale(metal, face * (1.0 + 0.55 * rolled) * (1.0 + 0.7 * nick));
    let mut out = (iron, band(e.depth, ragged, 11.0));
    // A groove, a bead of bronze, and the shadow both throw on the boards.
    let groove = band(e.depth, 10.5, 12.5);
    out = over((scale(IRON, 0.22), groove), out);
    let bead = scale(
        mix(BRONZE, TARNISH, smoothstep(0.45, 0.62, n)),
        (0.8 + 0.5 * fine) * (1.0 + 0.6 * bevel(e.depth, 12.5, 16.0, e.light)),
    );
    out = over((bead, band(e.depth, 12.5, 16.0)), out);
    let deep = if e.light > 0.0 { 0.72 } else { 0.4 };
    let cast = deep * (1.0 - smoothstep(16.0, 30.0, e.depth)) * smoothstep(15.0, 16.0, e.depth);
    out = over(out, ([0.03, 0.025, 0.02], cast));
    // Forged corner plates, bevelled, each held by a bronze boss.
    let (qx, qy) = (x.min(w - x), y.min(h - y));
    let plate = inside(qx, qy, 27.0, 27.0, 4.0).min((44.0 - qx - qy) * 0.7);
    if plate > -0.5 {
        let fx = if x < w / 2.0 { 1.0 } else { -1.0 };
        let fy = if y < h / 2.0 { 1.0 } else { -1.0 };
        // Which way the plate's rim faces here, for the light.
        let toward = if 44.0 - qx - qy < 6.0 {
            -(fx + fy) * 0.5
        } else if qx.min(qy) < 5.0 {
            if qx < qy { 0.65 * fx } else { fy }
        } else if qx > qy {
            -0.65 * fx
        } else {
            -fy
        };
        let rim = 1.0 - smoothstep(1.0, 4.0, plate);
        let k = 1.1 * (0.75 + 0.45 * noise(x, y, 40, 0xc0e) + 0.2 * noise(x, y, 14, 0xc0f));
        let c = scale(IRON, k * (1.0 + 0.6 * rim * toward));
        out = over((c, smoothstep(-0.5, 0.5, plate)), out);
        let line = band(plate, 4.5, 5.6);
        out = over((scale(IRON, 0.35), 0.8 * line), out);
        out = over(dome(qx, qy, 13.0, 13.0, 5.5, [0.0; 3]), out);
        let (cx, cy) = (
            if fx > 0.0 { 13.0 } else { w - 13.0 },
            if fy > 0.0 { 13.0 } else { h - 13.0 },
        );
        out = over(dome(x, y, cx, cy, 5.5, scale(BRONZE, 1.15)), out);
    }
    out
}

fn plate(x: f32, y: f32) -> Ink {
    let p = PLATE;
    let (w, h) = (p.w as f32, p.h as f32);
    let e = edge(x, y, w, h);
    let n = along(p, &e, 5, 0xb1a);
    let fine = along(p, &e, 20, 0xb1b);
    // The leather dips where the edging binds it, lit on the far side.
    let dip = 1.0 - smoothstep(2.0, 12.0, e.depth);
    let mut out = if e.light < 0.0 {
        ([0.42, 0.33, 0.24], 0.16 * dip)
    } else {
        ([0.03, 0.025, 0.02], 0.6 * dip)
    };
    // Saddle stitches, four to a repeat.
    let t = (e.along / 8.0).fract() * 8.0;
    if e.along > 12.0 && e.along < w - 12.0 {
        let hole = (t - 1.0).hypot(e.depth - 8.0) - 0.9;
        out = over(
            ([0.04, 0.03, 0.02], 0.8 * (1.0 - smoothstep(0.0, 1.0, hole))),
            out,
        );
        let s = to_line((t, e.depth), (2.4, 8.2), (6.6, 7.6));
        let c = scale(THREAD, 0.62 + 0.4 * fine);
        out = over((c, 0.75 * (1.0 - smoothstep(0.5, 1.3, s))), out);
    }
    let edging = scale(
        mix(BRONZE, TARNISH, smoothstep(0.42, 0.6, n)),
        (0.55 + 0.6 * fine) * (1.0 + 0.55 * bevel(e.depth, 0.0, 3.0, e.light)),
    );
    out = over((edging, 1.0 - smoothstep(2.3, 3.3, e.depth)), out);
    for (cx, cy) in [
        (7.0, 7.0),
        (w - 7.0, 7.0),
        (7.0, h - 7.0),
        (w - 7.0, h - 7.0),
    ] {
        out = over(dome(x, y, cx, cy, 3.4, BRONZE), out);
    }
    out
}

fn well(x: f32, y: f32) -> Ink {
    let p = WELL;
    let (w, h) = (p.w as f32, p.h as f32);
    let e = edge(x, y, w, h);
    let fine = along(p, &e, 20, 0x3e1);
    // Dark in the hollow, darkest under the upper edge, a little light
    // caught on the slope below.
    let floor = scale(HOLLOW, 1.15);
    let shade = 1.0 - 0.6 * (1.0 - smoothstep(2.0, 20.0, y.min(x * 1.3)));
    let slope = 1.0 + 0.9 * (1.0 - smoothstep(2.0, 11.0, (h - y).min((w - x) * 1.3)));
    let mut out = (scale(floor, shade * slope), 1.0);
    // The rim: the lower lip takes the light, the upper is in shade.
    let lip = scale(
        [0.31, 0.25, 0.18],
        (0.55 + 0.6 * fine) * (1.0 - 0.45 * e.light),
    );
    out = over((lip, 1.0 - smoothstep(1.6, 2.6, e.depth)), out);
    out.1 = smoothstep(-0.5, 0.5, inside(x, y, w, h, 3.0));
    out
}

fn rim(x: f32, y: f32) -> Ink {
    let p = RIM;
    let (w, h) = (p.w as f32, p.h as f32);
    let e = edge(x, y, w, h);
    let fine = along(p, &e, 18, 0x71a);
    let (qx, qy) = (x.min(w - x), y.min(h - y));
    // Heavier at the corners, like the mount of a stone.
    let claw = 1.6 * (1.0 - smoothstep(9.0, 14.0, qx.max(qy)));
    let wide = 3.4 + claw;
    let k = (0.72 + 0.3 * fine) * (0.86 + 0.34 * bevel(e.depth, 0.0, wide, e.light));
    let metal = ([k; 3], 1.0 - smoothstep(wide - 0.5, wide + 0.5, e.depth));
    let glow = 1.0 - smoothstep(wide, 24.0, inside(x, y, w, h, 14.0));
    let mut out = over(metal, ([0.8; 3], 0.2 * glow * glow));
    let dark = band(e.depth, wide, wide + 1.2);
    out = over(out, ([0.0; 3], 0.5 * dark));
    out.1 *= smoothstep(-0.5, 0.5, inside(x, y, w, h, 3.0));
    out
}

fn button(x: f32, y: f32) -> Ink {
    let p = BUTTON;
    let (w, h) = (p.w as f32, p.h as f32);
    let d = inside(x, y, w, h, 6.0);
    let e = edge(x, y, w, h);
    let n = noise(x, y, 30, 0x81);
    let fall = 1.12 - 0.35 * y / h;
    let face = scale(mix(BRONZE, TARNISH, 0.35), (0.9 + 0.2 * n) * fall);
    let raised = 1.0 + 0.75 * bevel(e.depth, 1.5, 7.0, e.light) * band(e.depth, 0.0, 7.0);
    let mut out = (scale(face, raised), 1.0);
    out = over(([0.06, 0.045, 0.03], 1.0 - smoothstep(1.0, 2.0, d)), out);
    out.1 = smoothstep(-0.5, 0.5, d);
    out
}

/// A straight stroke, from one end to the other.
type Line = ((f32, f32), (f32, f32));

/// White strokes `half` wide each way through `points`, for a mark.
fn mark(x: f32, y: f32, half: f32, lines: &[Line]) -> Ink {
    let d = lines
        .iter()
        .map(|&(a, b)| to_line((x, y), a, b))
        .fold(99.0, f32::min);
    ([1.0; 3], 1.0 - smoothstep(half - 0.5, half + 0.5, d))
}

/// What is at a texel of `p`, from its own top-left corner.
fn ink(p: Piece, x: f32, y: f32) -> Ink {
    let (w, h) = (p.w as f32, p.h as f32);
    if p == FRAME {
        frame(x, y)
    } else if p == PLATE {
        plate(x, y)
    } else if p == WELL {
        well(x, y)
    } else if p == RIM {
        rim(x, y)
    } else if p == BUTTON {
        button(x, y)
    } else if p == SHADOW {
        let t = smoothstep(0.0, 26.0, inside(x, y, w, h, 26.0));
        ([0.02, 0.016, 0.012], t)
    } else if p == POOL {
        let d = ((x - w / 2.0) / (w / 2.0)).hypot((y - h / 2.0) / (h / 2.0));
        (
            [1.0; 3],
            (1.0 - d.min(1.0)).powi(2) * (1.0 + 2.0 * d.min(1.0)),
        )
    } else if p == STUD {
        dome(x, y, 7.5, 7.0, 5.5, BRONZE)
    } else if p == KNOB {
        let ring = dome(x, y, 13.5, 13.0, 11.5, scale(BRONZE, 1.2));
        let d = (x - 13.5).hypot(y - 13.0);
        let cup = over(([0.07, 0.05, 0.03], 0.85 * band(d, 6.0, 7.2)), ring);
        over(
            (
                scale(BRONZE, 1.75 - 0.06 * y),
                1.0 - smoothstep(5.4, 6.4, d),
            ),
            cup,
        )
    } else if p == CHECK {
        // A pen's check: a short stroke down, a long one thinning upward.
        let short = mark(x, y, 2.5, &[((9.0, 21.0), (16.0, 29.0))]);
        let t = ((x - 16.0) / 16.0).clamp(0.0, 1.0);
        over(
            mark(x, y, 2.7 - 1.2 * t, &[((16.0, 29.0), (32.0, 9.0))]),
            short,
        )
    } else if p == PLUS {
        mark(
            x,
            y,
            2.6,
            &[((20.0, 8.0), (20.0, 32.0)), ((8.0, 20.0), (32.0, 20.0))],
        )
    } else if p == RULE {
        let c = (x - w / 2.0).abs();
        let half = 1.1 * (1.0 - c / (w / 2.0)).max(0.0).powf(0.5);
        let fade = 1.0 - smoothstep(30.0, 63.0, c);
        let line =
            band(c, 9.0, 70.0) * fade * (1.0 - smoothstep(half - 0.4, half + 0.6, (y - 8.0).abs()));
        let lozenge = 1.0 - smoothstep(5.2, 6.4, c + (y - 8.0).abs());
        ([1.0; 3], line.max(lozenge))
    } else if p == BAR {
        // Round like a glass tube: lit above the middle, dark below.
        let t = y / h;
        let k = 0.62 + 0.38 * (1.0 - ((t - 0.3) / 0.7).abs()).max(0.0);
        let gleam = 0.0f32.max(1.0 - ((t - 0.2) / 0.1).abs());
        ([(k + 0.1 * gleam).min(1.0); 3], 1.0)
    } else {
        // CHOSEN: a fine bright line with heavier corners and a warm haze.
        let e = edge(x, y, w, h);
        let (qx, qy) = (x.min(w - x), y.min(h - y));
        let heavy = 1.0 - smoothstep(14.0, 16.0, qx.max(qy));
        let line = band(e.depth, 5.0, 6.6 + 1.6 * heavy) * (0.75 + 0.25 * heavy);
        let haze = 1.0 - smoothstep(0.0, 6.5, (e.depth - 6.0).abs());
        let k = 0.88 + 0.12 * e.light;
        over(([k; 3], line), ([0.8; 3], 0.26 * haze * haze))
    }
}

/// The trim sheet: every piece at its place, nothing between them.
pub fn trim() -> Image {
    // Each texel is taken at four points and weighed by their cover.
    const TAPS: [(f32, f32); 4] = [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)];
    Image::from_fn(SIZE, SIZE, |x, y| {
        // Just outside a piece take its colour with no cover, so smoothing
        // at its edge does not darken it.
        let Some(p) = PIECES
            .into_iter()
            .find(|p| x + 1 >= p.x && y + 1 >= p.y && x <= p.x + p.w && y <= p.y + p.h)
        else {
            return [13, 10, 8, 0];
        };
        let on = x >= p.x && y >= p.y && x < p.x + p.w && y < p.y + p.h;
        let cx = x.clamp(p.x, p.x + p.w - 1) - p.x;
        let cy = y.clamp(p.y, p.y + p.h - 1) - p.y;
        let (mut sum, mut cover) = ([0.0f32; 3], 0.0);
        for (dx, dy) in TAPS {
            let (c, a) = ink(p, cx as f32 + dx, cy as f32 + dy);
            for i in 0..3 {
                sum[i] += c[i] * a;
            }
            cover += a;
        }
        let c = if cover > 0.0 {
            scale(sum, 1.0 / cover)
        } else {
            NOTHING.0
        };
        let [r, g, b, _] = pixel(c);
        let a = if on { cover / TAPS.len() as f32 } else { 0.0 };
        [r, g, b, (a.clamp(0.0, 1.0) * 255.0).round() as u8]
    })
}

/// How many layers the menus have.
pub const LAYERS: u32 = 2;

/// The menus' layers, in the order [`crate::trim`] counts them.
pub fn layers() -> Vec<Image> {
    vec![planks(), trim()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pieces_keep_clear_of_each_other_and_of_the_sheets_edge() {
        for (i, a) in PIECES.iter().enumerate() {
            assert!(a.x + a.w <= SIZE && a.y + a.h <= SIZE, "{a:?}");
            assert!(2 * a.cut < a.w.min(a.h), "{a:?} has no middle");
            for b in &PIECES[i + 1..] {
                let apart = a.x + a.w + 3 <= b.x
                    || b.x + b.w + 3 <= a.x
                    || a.y + a.h + 3 <= b.y
                    || b.y + b.h + 3 <= a.y;
                assert!(apart, "{a:?} runs into {b:?}");
            }
        }
    }

    #[test]
    fn frames_are_open_in_the_middle_and_wells_are_not() {
        let sheet = trim();
        let middle = |p: Piece| sheet.get(p.x + p.w / 2, p.y + p.h / 2)[3];
        for p in [FRAME, PLATE, RIM, CHOSEN] {
            assert!(middle(p) < 8, "{p:?}: {}", middle(p));
        }
        for p in [WELL, BUTTON, SHADOW, POOL, STUD, KNOB, PLUS, RULE, BAR] {
            assert!(middle(p) > 240, "{p:?}: {}", middle(p));
        }
    }

    #[test]
    fn edges_join_where_they_repeat() {
        let sheet = trim();
        for p in [FRAME, PLATE, WELL, RIM] {
            // The step over the join is no harder than the steps beside it.
            let step = |xa: u32, xb: u32| {
                (0..p.cut / 2)
                    .map(|d| {
                        let a = sheet.get(p.x + xa, p.y + d);
                        let b = sheet.get(p.x + xb, p.y + d);
                        a[0].abs_diff(b[0]) as u32
                    })
                    .sum::<u32>()
            };
            let last = p.w - p.cut - 1;
            let usual = (p.cut..last).map(|x| step(x, x + 1)).max().unwrap();
            assert!(step(last, p.cut) <= usual + 30, "{p:?}");
        }
    }
}
