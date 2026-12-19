//! The brute's skin: one picture, cut into patches that the model lays over
//! its parts. Also the painting tools the two bosses' skins share.
//!
//! The brute is a heavy, brown-hided half-giant: a scowling tusked face
//! under an iron half-helm, a riveted breastplate over a stitched leather
//! jerkin, a fur mantle, iron pauldrons, bare arms in leather bracers,
//! quilted leather breeches, iron greaves and heavy boots, and a gnarled,
//! iron-banded club. Tarnished brass is its one accent.

use super::*;

// ---------------------------------------------------------------------------
// Where each part's picture is (texture units, 128 across).

/// The trunk, as a mirrored half: its left edge is the spine, its right the
/// breastbone, its top the neck (y 1.09) and its bottom under the kilt
/// (y 0.5).
pub const TORSO: Rect = Rect::new(0.0, 0.0, 40.0, 44.0);
/// The head, wrapped all the way round with the face in the middle, from
/// the crown (y 1.3) down to the neck (y 1.03).
pub const FACE: Rect = Rect::new(74.0, 86.0, 128.0, 120.0);
/// The half-helm, wrapped all the way round, front in the middle.
pub const HELM: Rect = Rect::new(86.0, 0.0, 118.0, 10.0);
/// Tarnished brass, for small fittings.
pub const BRASS: Rect = Rect::new(120.0, 0.0, 128.0, 8.0);
/// Yellowed tusk.
pub const TUSK: Rect = Rect::new(120.0, 10.0, 128.0, 16.0);
/// Dark worn iron, for small fittings.
pub const IRON: Rect = Rect::new(120.0, 18.0, 128.0, 26.0);
/// The breastplate, seen from the front.
pub const PLATE: Rect = Rect::new(86.0, 12.0, 118.0, 36.0);
/// The fur collar, as a mirrored half: spine on the left, throat on the
/// right, the neck (y 1.12) at the top. Also the boots' fur cuffs.
pub const FUR: Rect = Rect::new(42.0, 0.0, 84.0, 24.0);
/// The belt, as a mirrored half: back on the left, the buckle on the right.
pub const BELT: Rect = Rect::new(42.0, 40.0, 78.0, 46.0);
/// A pauldron's dome, wrapped round it: the boss at the top, the rim at the
/// bottom.
pub const PAULDRON: Rect = Rect::new(86.0, 38.0, 124.0, 52.0);
/// One of the iron lames hanging under a pauldron.
pub const LAME: Rect = Rect::new(0.0, 46.0, 24.0, 54.0);
/// The kilt of leather strips, as a mirrored half: back on the left.
pub const KILT: Rect = Rect::new(0.0, 56.0, 40.0, 76.0);
/// The bare upper arm, wrapped round: shoulder at the top, the front of the
/// arm in the middle, its outer side left of the middle.
pub const ARM: Rect = Rect::new(42.0, 48.0, 76.0, 66.0);
/// The fist, wrapped round: wrist at the top, knuckles at the bottom.
pub const FIST: Rect = Rect::new(78.0, 54.0, 100.0, 66.0);
/// The forearm in its leather bracer, wrapped round: elbow at the top.
pub const FOREARM: Rect = Rect::new(102.0, 54.0, 128.0, 70.0);
/// The thigh in quilted leather, wrapped round: hip at the top.
pub const THIGH: Rect = Rect::new(0.0, 78.0, 36.0, 96.0);
/// The shin, its iron greave in front, wrapped round: knee at the top.
pub const SHIN: Rect = Rect::new(42.0, 68.0, 72.0, 86.0);
/// The boot, wrapped round the foot: toe at the top, heel at the bottom,
/// the instep in the middle and the sole at the edges.
pub const BOOT: Rect = Rect::new(74.0, 68.0, 100.0, 82.0);
/// The club's haft, wrapped round: the head end at the top, the butt at
/// the bottom.
pub const HAFT: Rect = Rect::new(0.0, 98.0, 14.0, 128.0);
/// The club's head, wrapped round: its striking face in the middle.
pub const CLUB: Rect = Rect::new(38.0, 88.0, 66.0, 104.0);

/// Every patch of the brute's skin.
#[cfg(test)]
pub const PATCHES: [Rect; 20] = [
    TORSO, FACE, HELM, BRASS, TUSK, IRON, PLATE, FUR, BELT, PAULDRON, LAME, KILT, ARM, FIST,
    FOREARM, THIGH, SHIN, BOOT, HAFT, CLUB,
];

/// The brute's skin.
pub fn brute_skin() -> Image {
    patched(&[
        Patch::new(TORSO, false, torso),
        Patch::new(FACE, true, face),
        Patch::new(HELM, true, helm),
        Patch::new(BRASS, false, |a| metal(a, BRASS_COLOUR, 0.0, 400)),
        Patch::new(TUSK, false, tusk),
        Patch::new(IRON, false, |a| metal(a, IRON_COLOUR, 0.4, 401)),
        Patch::new(PLATE, false, plate),
        Patch::new(FUR, false, mantle),
        Patch::new(BELT, false, belt),
        Patch::new(PAULDRON, true, pauldron),
        Patch::new(LAME, false, lame),
        Patch::new(KILT, false, kilt),
        Patch::new(ARM, true, arm),
        Patch::new(FIST, true, fist),
        Patch::new(FOREARM, true, forearm),
        Patch::new(THIGH, true, thigh),
        Patch::new(SHIN, true, shin),
        Patch::new(BOOT, true, boot),
        Patch::new(HAFT, true, haft),
        Patch::new(CLUB, true, club),
    ])
}

// ---------------------------------------------------------------------------
// Painting tools for skins.

/// Where a skin's painter is painting: (`u`, `v`) in units from its patch's
/// top left corner, the patch's size (`w`, `h`), and (`nx`, `ny`) where to
/// read noise. Lay things out by `u` and `v` and read every noise at `nx`,
/// `ny`: across the seam of a patch wrapped all the way round, the two are
/// told apart so the seam does not show.
#[derive(Debug, Clone, Copy)]
pub(super) struct At {
    pub(super) u: f32,
    pub(super) v: f32,
    pub(super) w: f32,
    pub(super) h: f32,
    pub(super) nx: f32,
    pub(super) ny: f32,
}

impl At {
    /// How far across the patch, 0 to 1.
    pub(super) fn s(&self) -> f32 {
        self.u / self.w
    }

    /// How far down the patch, 0 to 1.
    pub(super) fn t(&self) -> f32 {
        self.v / self.h
    }

    /// How far round from fraction `c` across a patch wrapped all the way
    /// round, the short way, in units.
    pub(super) fn round(&self, c: f32) -> f32 {
        let d = (self.s() - c).rem_euclid(1.0);
        d.min(1.0 - d) * self.w
    }
}

/// One patch of a skin and its painter.
pub(super) struct Patch {
    rect: Rect,
    /// Wrapped all the way round, so its left and right edges meet.
    wraps: bool,
    paint: fn(&At) -> [f32; 3],
}

impl Patch {
    pub(super) fn new(rect: Rect, wraps: bool, paint: fn(&At) -> [f32; 3]) -> Patch {
        Patch { rect, wraps, paint }
    }
}

/// A skin painted patch by patch. Every pixel goes to its nearest patch, so
/// the gutters between them carry on their edges. A patch that wraps all
/// the way round blends its noise across its two edges, so they meet
/// without a seam as long as its layout matches at both.
pub(super) fn patched(patches: &[Patch]) -> Image {
    paint(|x, y| {
        let gap = |r: &Rect| (r.x0 - x).max(x - r.x1).max(r.y0 - y).max(y - r.y1);
        let p = patches
            .iter()
            .min_by(|a, b| gap(&a.rect).total_cmp(&gap(&b.rect)))
            .expect("a skin has patches");
        let r = p.rect;
        let at = At {
            u: x.clamp(r.x0, r.x1) - r.x0,
            v: y.clamp(r.y0, r.y1) - r.y0,
            w: r.width(),
            h: r.height(),
            nx: x,
            ny: y,
        };
        // Nothing darker than soot.
        let floor = |c: [f32; 3]| [0, 1, 2].map(|i| c[i].max(0.85 * SOOT[i]));
        let here = floor((p.paint)(&at));
        if !p.wraps {
            return here;
        }
        let band = (0.2 * at.w).min(4.0);
        let (shift, k) = if at.u < band {
            (at.w, 0.5 * (1.0 - at.u / band))
        } else if at.u > at.w - band {
            (-at.w, 0.5 * (1.0 - (at.w - at.u) / band))
        } else {
            return here;
        };
        let there = floor((p.paint)(&At {
            nx: x + shift,
            ..at
        }));
        mix(here, there, k)
    })
}

/// 1 within `half` of `centre`, fading to 0 over `soft` beyond.
pub(super) fn band(x: f32, centre: f32, half: f32, soft: f32) -> f32 {
    1.0 - smoothstep(half, half + soft, (x - centre).abs())
}

/// A soft ellipse: 1 at its centre, `(du, dv)` away, falling to 0 at radii
/// `(ru, rv)`.
pub(super) fn blob(du: f32, dv: f32, ru: f32, rv: f32) -> f32 {
    1.0 - smoothstep(0.0, 1.0, (du / ru).powi(2) + (dv / rv).powi(2))
}

/// Distance from `p` to the segment `a`..`b`.
pub(super) fn segment(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
}

/// Offset from the nearest of `n` points spaced `pitch` apart from `first`.
pub(super) fn nearest(x: f32, first: f32, pitch: f32, n: u32) -> f32 {
    let i = ((x - first) / pitch).round().clamp(0.0, n as f32 - 1.0);
    x - (first + i * pitch)
}

/// Fine grit, 0 to 1 with mean a half: the pits and pores of any surface,
/// about a pixel across.
pub(super) fn grit(a: &At, seed: u32) -> f32 {
    0.55 * noise(a.nx, a.ny, 128, seed) + 0.45 * noise(a.nx, a.ny, 256, seed.wrapping_add(1))
}

/// Dull hammered metal of colour `base`: soft dents, pits, the odd bright
/// scratch, and rust where `rust` (0 to 1) lets it in.
pub(super) fn metal(a: &At, base: [f32; 3], rust: f32, seed: u32) -> [f32; 3] {
    let (wx, wy) = warp(a.nx, a.ny, 8.0, seed);
    let dents = fbm(a.nx, a.ny, 12, 3, seed.wrapping_add(1));
    let mut k = 0.82 + 0.5 * (dents - 0.5) + 0.22 * (grit(a, seed.wrapping_add(2)) - 0.5);
    k *= 1.0 - 0.3 * smoothstep(0.62, 0.8, fbm(wx, wy, 32, 2, seed.wrapping_add(3)));
    // Scratches: contour lines of a long, slanted noise, in places.
    let sc = noise2(
        a.nx + 0.5 * a.ny,
        a.ny - 0.4 * a.nx,
        5,
        36,
        seed.wrapping_add(4),
    );
    let line = 1.0 - smoothstep(0.0, 0.03, (sc - 0.5).abs());
    k += 0.3 * line * smoothstep(0.55, 0.75, noise(a.nx, a.ny, 8, seed.wrapping_add(5)));
    let r = smoothstep(
        0.66 - 0.3 * rust,
        0.82 - 0.3 * rust,
        fbm(wx, wy, 8, 3, seed.wrapping_add(6)),
    );
    let rusty = scale(RUST, 0.75 + 0.5 * grit(a, seed.wrapping_add(7)));
    mix(scale(base, k), rusty, 0.8 * r)
}

/// Worn hide of colour `base`: a pebbled grain, creases, pale scuffs and a
/// slow drift of tone.
pub(super) fn hide(a: &At, base: [f32; 3], seed: u32) -> [f32; 3] {
    let tone = fbm(a.nx, a.ny, 8, 3, seed);
    let mut col = scale(base, 0.78 + 0.44 * tone);
    let pebble = noise(a.nx, a.ny, 96, seed.wrapping_add(1));
    let mut k = 0.9 + 0.16 * pebble + 0.12 * (grit(a, seed.wrapping_add(2)) - 0.5);
    let (cx, cy) = warp(a.nx, a.ny, 12.0, seed.wrapping_add(3));
    let crease = 1.0
        - smoothstep(
            0.0,
            0.035,
            (fbm(cx, cy, 6, 2, seed.wrapping_add(4)) - 0.5).abs(),
        );
    k *= 1.0 - 0.28 * crease;
    let scuff = smoothstep(0.6, 0.8, fbm(a.nx, a.ny, 12, 3, seed.wrapping_add(5)));
    col = mix(col, scale(mix(OCHRE, ASH, 0.5), 0.7), 0.3 * scuff);
    scale(col, k)
}

/// A row of stitches along `along`, `across` from its line: how much
/// thread covers the point.
pub(super) fn stitches(along: f32, across: f32, pitch: f32) -> f32 {
    let f = (along / pitch).rem_euclid(1.0);
    let dash = smoothstep(0.08, 0.2, f) * (1.0 - smoothstep(0.55, 0.68, f));
    dash * (1.0 - smoothstep(0.2, 0.42, across.abs()))
}

/// A domed rivet of radius `r` with colour `head`, `(du, dv)` from its
/// centre, painted over `col`: lit from the top left, a shadow to its
/// bottom right.
pub(super) fn rivet(col: [f32; 3], head: [f32; 3], du: f32, dv: f32, r: f32) -> [f32; 3] {
    if du.hypot(dv) > 2.2 * r {
        return col;
    }
    let shadow = 1.0 - smoothstep(0.9 * r, 1.9 * r, (du - 0.35 * r).hypot(dv - 0.45 * r));
    let under = scale(col, 1.0 - 0.5 * shadow);
    let cover = 1.0 - smoothstep(0.7 * r, r, du.hypot(dv));
    let lit = (-(0.45 * du + 0.9 * dv) / r).clamp(-1.0, 1.0);
    let shine = (-((du + 0.35 * r).powi(2) + (dv + 0.4 * r).powi(2)) / (0.1 * r * r)).exp();
    mix(under, scale(head, 0.88 + 0.35 * lit + 0.3 * shine), cover)
}

/// An edge worn by use, `d` units in from it: a thin, broken line of the
/// surface's own colour lifted by `lift` (a little warmer where the torch
/// catches it), with gaps along it and nicks where it bites further in.
/// Worn edges keep a figure's shapes readable in poor light.
pub(super) fn worn(col: [f32; 3], a: &At, d: f32, lift: [f32; 3], seed: u32) -> [f32; 3] {
    let gaps = smoothstep(0.42, 0.56, noise(a.nx, a.ny, 64, seed));
    let nick = smoothstep(0.7, 0.8, noise(a.nx, a.ny, 128, seed.wrapping_add(2)));
    let m = band(d, 0.15, 0.06, 0.1).max(band(d, 0.3, 0.2, 0.1) * nick) * gaps;
    let k = 0.9 + 0.2 * grit(a, seed.wrapping_add(1));
    let lit = [0, 1, 2].map(|i| col[i] * lift[i] * k);
    mix(col, lit, m)
}

/// Blood over `col` where there is `amount` of it (0 to 1): splashes and
/// smears, dark where it has dried.
pub(super) fn blood(col: [f32; 3], a: &At, amount: f32, seed: u32) -> [f32; 3] {
    if amount <= 0.0 {
        return col;
    }
    let (wx, wy) = warp(a.nx, a.ny, 7.0, seed);
    let splash = fbm(wx, wy, 20, 3, seed.wrapping_add(1));
    let m = smoothstep(0.76 - 0.32 * amount, 0.8 - 0.32 * amount, splash) * amount.min(1.0);
    let wet = mix(
        DRIED,
        GORE,
        smoothstep(0.4, 0.7, noise(a.nx, a.ny, 24, seed.wrapping_add(2))),
    );
    mix(col, scale(wet, 0.85 + 0.3 * grit(a, seed)), 0.92 * m)
}

/// Fur of colour `base` hanging down in long locks.
pub(super) fn fur(a: &At, base: [f32; 3], seed: u32) -> [f32; 3] {
    // Long thin locks, four times as long as they are wide, running down
    // (outwards) in rows like thatch, each tip lying over the
    // roots of the row below: dark at the root, only a little paler at the
    // tip, each lock its own tone within a narrow range.
    const WIDE: f32 = 1.3;
    const LONG: f32 = 5.2;
    let (wx, wy) = warp(a.nx, a.ny, 5.0, seed);
    // Each column of locks starts its rows at its own height, so the
    // roots never line up across the fur.
    let column = (wx / WIDE).floor();
    let start = rand(column as i32 as u32, 1, seed) * LONG;
    let row = ((wy + start) / LONG).floor();
    let id = hash(column as i32 as u32, row as i32 as u32, seed);
    let across = 1.0 - (2.0 * (wx / WIDE - column - 0.5)).powi(2);
    let along = ((wy + start) / LONG).rem_euclid(1.0);
    let strands = noise2(a.nx, a.ny, 256, 12, seed.wrapping_add(1));
    let tone = rand(id, 3, seed);
    let mut k = 0.58 + 0.34 * along;
    k *= 0.78 + 0.22 * across;
    k *= 0.86 + 0.28 * strands;
    k *= 0.92 + 0.16 * tone;
    // The shadow the tips above cast over the roots.
    k *= 1.0 - 0.25 * (1.0 - smoothstep(0.0, 0.18, along));
    scale(base, k)
}

/// Rows of riveted mail, `pitch` units between rings: a brightness to
/// multiply by, dark in the holes and lit on the upper side of each ring.
pub(super) fn mail(u: f32, v: f32, pitch: f32) -> f32 {
    let row = (v / pitch).floor();
    let shift = if (row as i32).rem_euclid(2) == 1 {
        0.5
    } else {
        0.0
    };
    let fu = (u / pitch + shift).rem_euclid(1.0) - 0.5;
    let fv = (v / pitch).rem_euclid(1.0) - 0.5;
    let d = (fu * fu + 1.4 * fv * fv).sqrt();
    let ring = 1.0 - smoothstep(0.07, 0.17, (d - 0.3).abs());
    let lit = (0.85 - 1.1 * fv).clamp(0.45, 1.4);
    0.3 + (lit - 0.3) * ring
}

/// Skin of colour `base`, mottled: blotches, a drift of hue, pores.
pub(super) fn flesh(a: &At, base: [f32; 3], seed: u32) -> [f32; 3] {
    let (wx, wy) = warp(a.nx, a.ny, 6.0, seed);
    let mut col = mix(
        base,
        [base[0] * 1.08, base[1] * 0.86, base[2] * 0.86],
        0.6 * smoothstep(0.45, 0.72, fbm(wx, wy, 16, 3, seed.wrapping_add(1))),
    );
    col = mix(
        col,
        [base[0] * 0.9, base[1] * 0.98, base[2] * 0.82],
        0.5 * smoothstep(0.5, 0.72, fbm(wx, wy, 6, 2, seed.wrapping_add(2))),
    );
    scale(col, 0.93 + 0.16 * (grit(a, seed.wrapping_add(3)) - 0.5))
}

// ---------------------------------------------------------------------------
// The brute's colours.

const HIDE: [f32; 3] = [0.41, 0.37, 0.28];
const HIDE_LIGHT: [f32; 3] = [0.5, 0.46, 0.36];
const LEATHER: [f32; 3] = [0.25, 0.2, 0.155];
const LEATHER_DARK: [f32; 3] = [0.155, 0.13, 0.105];
const IRON_COLOUR: [f32; 3] = [0.27, 0.275, 0.28];
const BRASS_COLOUR: [f32; 3] = [0.55, 0.42, 0.21];
const FUR_COLOUR: [f32; 3] = [0.35, 0.315, 0.265];
/// How much paler iron and leather wear along their edges: at most half
/// as bright again, and a little warmer.
const IRON_WORN: [f32; 3] = [1.5, 1.45, 1.35];
const LEATHER_WORN: [f32; 3] = [1.4, 1.36, 1.28];
const THREAD: [f32; 3] = [0.42, 0.39, 0.32];
pub(super) const RUST: [f32; 3] = [0.38, 0.22, 0.12];
pub(super) const GORE: [f32; 3] = [0.4, 0.07, 0.05];
pub(super) const DRIED: [f32; 3] = [0.2, 0.06, 0.045];

// ---------------------------------------------------------------------------
// The brute's patches.

/// The face, round the head: a heavy overhanging brow, sunk eyes, a
/// broken nose, a downturned mouth over a heavy jaw, scars, ears, and the
/// shaved back of the head and the folds of a thick neck behind. Laid out
/// in the units of a patch 42 by 24, whatever its size.
fn face(a: &At) -> [f32; 3] {
    let row = |y: f32| (1.3 - y) / 0.27 * 24.0;
    let du = (a.u - a.w / 2.0) * 42.0 / a.w;
    let x = du.abs();
    let v = a.v * 24.0 / a.h;
    let mut col = flesh(a, HIDE, 300);
    let mut k = 1.0;
    // The face catches the light; the sides and back turn away.
    k *= 1.0 - 0.38 * smoothstep(4.0, 15.0, x);
    // Under the helm, deep shadow and cropped hair.
    let helmed = 1.0 - smoothstep(row(1.215), row(1.195), v);
    col = mix(col, scale(UMBER, 0.55), 0.65 * helmed);
    k *= 1.0 - 0.5 * helmed;
    // A heavy brow ridge, lit along its top, and a deep frown between.
    let brow = row(1.198);
    k += 0.42 * band(v, brow - 0.1, 0.4, 0.7) * (1.0 - smoothstep(5.0, 7.5, x));
    k *= 1.0 - 0.45 * blob(x, v - brow - 0.3, 0.55, 1.4);
    // Sunk sockets in the brow's shadow; small eyes glinting a dull amber.
    let eye = (2.7, row(1.175));
    let socket = blob(x - eye.0, v - eye.1 - 0.1, 2.6, 1.8);
    k *= 1.0 - 0.72 * socket;
    k *= 1.0 - 0.3 * band(v, brow + 0.9, 0.3, 0.5) * (1.0 - smoothstep(5.0, 7.0, x));
    // The nose: a broad lit bridge, a heavy tip, dark nostrils, shadow below.
    k += 0.3 * blob(x, v - row(1.165), 0.95, 2.3);
    k += 0.28 * blob(x, v - row(1.147), 1.6, 0.8);
    k *= 1.0 - 0.75 * blob(x - 0.95, v - row(1.139), 0.55, 0.42);
    k *= 1.0 - 0.45 * blob(x, v - row(1.132), 1.9, 0.6);
    // Cheekbones, and deep folds from the nose to the corners of the mouth.
    k += 0.22 * blob(x - 4.6, v - row(1.158), 2.3, 1.3);
    k *= 1.0 - 0.2 * blob(x - 4.8, v - row(1.13), 2.0, 1.4);
    let fold = segment((x, v), (1.7, row(1.141)), (3.6, row(1.1)));
    k *= 1.0 - 0.45 * (1.0 - smoothstep(0.15, 0.6, fold));
    // A wide mouth turned down at the corners, a shaded upper lip, a lit
    // lower one.
    let mouth = row(1.106) + 0.13 * x * x;
    k *= 1.0 - 0.8 * band(v, mouth, 0.18, 0.3) * (1.0 - smoothstep(3.0, 3.8, x));
    k *= 1.0 - 0.2 * blob(x, v - mouth + 0.7, 3.0, 0.6);
    k += 0.24 * blob(x, v - mouth - 0.8, 2.4, 0.5);
    // A heavy jaw: a lit jutting chin, the jaw's edge lit, its underside
    // dark, stubble along it.
    k += 0.22 * blob(x, v - row(1.078), 3.0, 1.3);
    k += 0.14
        * band(
            segment((x, v), (3.5, row(1.075)), (8.0, row(1.11))),
            0.0,
            0.4,
            0.5,
        );
    let jaw = smoothstep(row(1.13), row(1.1), v) * (1.0 - smoothstep(8.0, 11.0, x));
    col = mix(
        col,
        scale(UMBER, 0.7),
        0.45 * jaw * smoothstep(0.35, 0.65, grit(a, 304)),
    );
    k *= 1.0 - 0.5 * smoothstep(row(1.07), row(1.045), v);
    // Old scars: one from the left brow down across the cheek, one through
    // the right side of the lip.
    for (p, q) in [
        ((-1.0, row(1.215)), (-5.0, row(1.135))),
        ((1.6, row(1.125)), (2.4, row(1.092))),
    ] {
        let scar = segment((du, v), p, q);
        col = mix(
            col,
            [0.6, 0.47, 0.42],
            0.6 * (1.0 - smoothstep(0.12, 0.32, scar)),
        );
        k *= 1.0 - 0.35 * band(scar, 0.5, 0.15, 0.25);
    }
    // Ears, a quarter of the way round.
    let ear = blob(x - 10.4, v - row(1.16), 1.5, 2.4);
    let inner = blob(x - 10.3, v - row(1.158), 0.7, 1.3);
    k *= 1.0 + 0.25 * (ear - inner) - 0.5 * inner;
    // The back: shaved scalp, and folds across a thick neck.
    let back = smoothstep(12.0, 15.0, x);
    col = mix(
        col,
        scale(UMBER, 0.75),
        0.35 * back * smoothstep(0.4, 0.6, grit(a, 305)),
    );
    for fold in [row(1.075), row(1.055)] {
        k *= 1.0 - 0.4 * back * band(v, fold, 0.1, 0.4);
        k += 0.14 * back * band(v, fold - 0.7, 0.2, 0.4);
    }
    // A dark band under the helm's rim.
    k *= 1.0 - 0.45 * band(v, row(1.19), 0.4, 0.7);
    let mut out = scale(col, k);
    // The eyes: small and pale yellowed, a dark pupil, the upper lid's
    // shadow across their top, deep in the brow's shade.
    let white = blob(x - eye.0, v - eye.1 - 0.05, 0.95, 0.45);
    let lid = smoothstep(eye.1 + 0.05, eye.1 - 0.35, v);
    out = mix(
        out,
        scale([0.6, 0.53, 0.36], 1.0 - 0.45 * lid),
        0.95 * white,
    );
    out = mix(out, scale(SOOT, 0.8), blob(x - 2.6, v - eye.1, 0.38, 0.38));
    out = mix(
        out,
        SOOT,
        0.7 * band(v, eye.1 - 0.45, 0.08, 0.12) * blob(x - eye.0, 0.0, 1.2, 1.0),
    );
    out
}

fn helm(a: &At) -> [f32; 3] {
    let (u, v, w, h) = (a.u, a.v, a.w, a.h);
    let mut col = metal(a, IRON_COLOUR, 0.3, 310);
    let mut k = 0.78 + 0.35 * (1.0 - a.t());
    // Four bands over the crown, front, back and sides.
    let pitch = w / 4.0;
    let d = (u + pitch / 2.0).rem_euclid(pitch) - pitch / 2.0;
    let on_band = 1.0 - smoothstep(1.1, 1.35, d.abs());
    k += 0.14 * on_band * (-d / 1.2);
    k *= 1.0 - 0.45 * band(d.abs(), 1.4, 0.1, 0.3);
    for rv in [2.0, 4.4] {
        col = rivet(col, IRON_COLOUR, d, v - rv, 0.6);
    }
    // The rim: a raised strip, riveted.
    let rim = h - 2.6;
    if v > rim - 0.4 {
        k += 0.25 * band(v, rim + 0.4, 0.2, 0.4) - 0.4 * band(v, h - 0.1, 0.3, 0.4);
        k *= 1.0 - 0.4 * band(v, rim - 0.2, 0.1, 0.25);
    }
    let du = (u + 1.6).rem_euclid(3.2) - 1.6;
    col = rivet(col, IRON_COLOUR, du, v - (h - 1.3), 0.55);
    // Rust runs down from under the bands.
    let streak = noise2(a.nx, a.ny, 48, 3, 311);
    col = mix(col, RUST, 0.4 * smoothstep(0.6, 0.8, streak) * a.t());
    col = scale(col, k);
    // Worn bright along the bands' edges and the rim's top.
    col = worn(col, a, 1.35 - d.abs(), IRON_WORN, 312);
    worn(col, a, v - rim, IRON_WORN, 313)
}

/// The tusk: old yellowed bone, darker where it leaves the gum.
fn tusk(a: &At) -> [f32; 3] {
    let col = mix(BONE, OCHRE, 0.35 + 0.4 * a.t());
    let k = 0.85 + 0.25 * (grit(a, 320) - 0.5) + 0.15 * (1.0 - a.t());
    scale(col, k)
}

fn plate(a: &At) -> [f32; 3] {
    let (u, v, w, h) = (a.u, a.v, a.w, a.h);
    let cu = u - w / 2.0;
    // The lower edge curves up from the middle over the gut.
    let q = (cu.abs() / (0.43 * w)).min(1.0);
    let bottom = h * (1.0 - 0.32 * q * q);
    let mut col = metal(a, IRON_COLOUR, 0.2, 330);
    let mut k = 0.72 + 0.42 * (1.0 - ((cu + 2.5) / (0.6 * w)).powi(2)).max(0.0);
    // The keel down the middle: lit on its left, shaded on its right.
    let ridge = 1.0 - smoothstep(0.0, 4.5, cu.abs());
    k += 0.16 * ridge * if cu < 0.0 { 1.0 } else { -0.9 };
    k += 0.25 * band(cu, -0.3, 0.15, 0.35);
    // Brass trim on the rolled top edge, a groove below it.
    if v < 2.9 {
        col = metal(a, BRASS_COLOUR, 0.0, 331);
        k = 0.8 + 0.4 * band(v, 0.9, 0.3, 0.7) - 0.35 * smoothstep(1.8, 2.9, v);
    }
    k *= 1.0 - 0.55 * band(v, 3.1, 0.2, 0.35);
    // The bottom lip, the sides turning away, the belly under it shaded.
    k += 0.22 * band(v, bottom - 1.5, 0.3, 0.4);
    k *= 1.0 - 0.45 * band(v, bottom - 0.3, 0.3, 0.3);
    k *= 0.68 + 0.32 * smoothstep(0.0, 3.0, u.min(w - u));
    k *= 1.0 - 0.3 * smoothstep(0.55 * h, bottom, v);
    // A gouge across the right breast (the picture's left).
    let gouge = segment((u, v), (5.0, 8.0), (12.5, 13.5));
    k *= 1.0 - 0.55 * (1.0 - smoothstep(0.1, 0.35, gouge));
    k += 0.25 * band(gouge, 0.5, 0.12, 0.2);
    col = scale(col, k);
    // Worn bright along the keel, the sides and the lower edge.
    col = worn(col, a, cu.abs() + 0.1, IRON_WORN, 334);
    col = worn(col, a, u.min(w - u), IRON_WORN, 335);
    col = worn(col, a, bottom - v, IRON_WORN, 336);
    col = worn(col, a, v - 3.3, IRON_WORN, 337);
    // Rivets along the top, the bottom and the sides, rust under each.
    let mut rust: f32 = 0.0;
    let mut spots: Vec<(f32, f32)> = Vec::with_capacity(4);
    spots.push((nearest(u, 3.0, 3.25, 9), v - 4.4));
    spots.push((nearest(u, 3.0, 3.25, 9), v - (bottom - 3.0)));
    for side in [2.3, w - 2.3] {
        spots.push((u - side, nearest(v, 7.5, 3.6, 2)));
    }
    for (du, dv) in spots {
        col = rivet(col, IRON_COLOUR, du, dv, 0.7);
        rust = rust.max(band(du, 0.0, 0.25, 0.5) * band(dv, 3.0, 2.2, 1.0));
    }
    col = mix(
        col,
        RUST,
        0.5 * rust * smoothstep(0.3, 0.6, noise2(a.nx, a.ny, 64, 4, 332)),
    );
    blood(col, a, 0.8 * blob(u - 8.0, v - 15.0, 9.0, 6.0), 333)
}

/// The trunk, spine on the left and breastbone on the right: a stitched
/// leather jerkin with a strap round the back and lacing over the gut,
/// bare above the breastplate with the collarbones, the pit of the throat
/// and the edge of the chest painted in.
fn torso(a: &At) -> [f32; 3] {
    let (u, v, w) = (a.u, a.v, a.w);
    let row = |y: f32| (1.09 - y) / 0.59 * a.h;
    let mut col = hide(a, LEATHER, 340);
    let mut k = 0.82 + 0.25 * (1.0 - a.t());
    // Panel seams, stitched on both sides.
    for seam in [0.3 * w, 0.64 * w] {
        let d = u - seam;
        k *= 1.0 - 0.5 * (1.0 - smoothstep(0.15, 0.6, d.abs()));
        k += 0.1 * band(d, 0.9, 0.3, 0.3);
        col = mix(col, THREAD, 0.55 * stitches(v, d.abs() - 1.2, 1.5));
    }
    // A strap from high on the spine down round the side, buckled.
    let (p0, p1) = ((0.0, row(1.0)), (0.55 * w, row(0.8)));
    let d = segment((u, v), p0, p1);
    let strap = 1.0 - smoothstep(1.3, 1.5, d);
    if strap > 0.0 {
        let mut s = hide(a, LEATHER_DARK, 341);
        s = mix(s, THREAD, 0.5 * stitches(u, d - 0.85, 1.3));
        s = worn(s, a, 1.4 - d, LEATHER_WORN, 344);
        let along = ((u - p0.0) * (p1.0 - p0.0) + (v - p0.1) * (p1.1 - p0.1))
            / ((p1.0 - p0.0).powi(2) + (p1.1 - p0.1).powi(2));
        // The buckle: an iron frame across the strap.
        let du = (along - 0.62) * 18.0;
        let frame =
            band(du, 0.0, 1.2, 0.2) * (1.0 - band(du, 0.0, 0.5, 0.2) * band(d, 0.0, 0.6, 0.2));
        let iron = metal(a, IRON_COLOUR, 0.2, 342);
        s = mix(s, scale(iron, 1.1 + 0.3 * (0.5 - d / 2.0)), frame);
        col = mix(col, s, strap);
    }
    k *= 1.0 - 0.35 * band(d, 1.7, 0.2, 0.35);
    // Lacing up the gut below the breastplate.
    if v > row(0.84) {
        let gap = w - u;
        let lace_phase = ((v + gap) / 2.2).rem_euclid(1.0);
        let lace = band(lace_phase, 0.5, 0.12, 0.08) * (1.0 - smoothstep(1.6, 2.0, gap));
        k *= 1.0 - 0.6 * band(gap, 0.0, 0.4, 0.3);
        col = mix(col, scale(THREAD, 0.7), 0.85 * lace);
        col = rivet(
            col,
            IRON_COLOUR,
            gap - 2.2,
            nearest(v, row(0.83), 2.2, 4),
            0.45,
        );
    }
    // Shade under the arm, under the breastplate and under the belt.
    k *= 1.0 - 0.4 * blob(u - 0.5 * w, v - row(0.93), 7.0, 6.0);
    k *= 1.0 - 0.3 * band(v, row(0.8), 0.6, 1.2) * smoothstep(0.6 * w, 0.75 * w, u);
    k *= 1.0 - 0.5 * smoothstep(row(0.77), row(0.7), v);
    let leather = scale(col, k);
    // Bare neck and shoulders above the jerkin: the collarbones running
    // out from the pit of the throat, the edge of the chest under them,
    // the trapezius heaped behind, all darker in the hollows.
    let front = w - u;
    let mut sk = 0.78 + 0.3 * (1.0 - a.t());
    let clavicle = segment((front, v), (1.2, row(1.03)), (0.42 * w, row(1.05)));
    sk += 0.3 * band(clavicle, 0.0, 0.35, 0.5);
    sk *= 1.0 - 0.4 * band(clavicle, 1.3, 0.4, 0.6);
    sk *= 1.0 - 0.6 * blob(front, v - row(1.04), 1.6, 1.4);
    sk *= 1.0 - 0.35 * band(v, row(1.0), 0.4, 0.8) * smoothstep(0.45 * w, 0.7 * w, u);
    sk += 0.2 * blob(u, v - row(1.04), 0.35 * w, 2.5);
    sk *= 1.0 - 0.3 * band(u, 0.0, 0.4, 1.0);
    let skin = scale(flesh(a, HIDE, 343), sk);
    let collar = smoothstep(row(0.99), row(1.01), v);
    let edge = band(v, row(0.99), 0.3, 0.4);
    scale(mix(leather, skin, collar), 1.0 + 0.2 * edge)
}

/// The fur collar: long grey-brown locks, dark in at the neck, ragged at
/// its edge.
fn mantle(a: &At) -> [f32; 3] {
    let col = fur(a, FUR_COLOUR, 350);
    let mut k = 0.7 + 0.35 * smoothstep(0.0, 0.45, a.t());
    let ragged = smoothstep(0.8, 1.0, a.t()) * smoothstep(0.4, 0.6, noise(a.nx, a.ny, 48, 351));
    k *= 1.0 - 0.45 * ragged;
    scale(col, k)
}

/// A pauldron's dome: dark iron, a raised boss on top, flutes running
/// down, a ring of rivets and a rolled rim.
fn pauldron(a: &At) -> [f32; 3] {
    let (u, v, h) = (a.u, a.v, a.h);
    let mut col = metal(a, IRON_COLOUR, 0.1, 360);
    let mut k = 0.66 + 0.4 * (1.0 - a.t());
    // Flutes from the boss to the rim.
    k += 0.12 * (a.s() * TAU * 6.0).cos() * smoothstep(2.0, 6.0, v);
    // A little rust running down.
    let streak = noise2(a.nx, a.ny, 40, 3, 361);
    col = mix(col, RUST, 0.2 * smoothstep(0.66, 0.84, streak) * a.t());
    // The boss.
    if v < 2.8 {
        k = 1.1 - 0.2 * v;
    }
    k *= 1.0 - 0.5 * band(v, 3.0, 0.2, 0.3);
    // The rim.
    k += 0.3 * band(v, h - 1.9, 0.3, 0.4);
    k *= 1.0 - 0.5 * band(v, h - 0.2, 0.3, 0.3);
    k *= 1.0 - 0.4 * band(v, h - 2.6, 0.15, 0.3);
    col = scale(col, k);
    // Worn bright along the rim and the flutes' crests near it.
    col = worn(col, a, h - 1.2 - v, IRON_WORN, 363);
    let crest = (a.s() * 6.0 + 0.5).rem_euclid(1.0) - 0.5;
    let up = 2.0 * smoothstep(h * 0.75, h * 0.35, v);
    col = worn(col, a, crest.abs() * a.w / 6.0 + 0.3 + up, IRON_WORN, 364);
    let du = (u + 1.8).rem_euclid(3.6) - 1.8;
    rivet(col, IRON_COLOUR, du, v - (h - 3.6), 0.7)
}

fn lame(a: &At) -> [f32; 3] {
    let (u, v, w, h) = (a.u, a.v, a.w, a.h);
    let col = metal(a, IRON_COLOUR, 0.35, 370);
    let mut k = 0.55 + 0.45 * smoothstep(0.0, 3.0, v);
    k += 0.3 * band(v, h - 1.3, 0.3, 0.3);
    k *= 1.0 - 0.5 * band(v, h - 0.1, 0.2, 0.3);
    let mut out = worn(scale(col, k), a, h - v, IRON_WORN, 371);
    out = worn(out, a, u.min(w - u), IRON_WORN, 372);
    for x in [2.0, w / 2.0, w - 2.0] {
        out = rivet(out, IRON_COLOUR, u - x, v - h * 0.55, 0.7);
    }
    out
}

/// The belt, back on the left: thick stitched leather, brass studs, and
/// half the buckle at the right edge (the other half is its mirror).
fn belt(a: &At) -> [f32; 3] {
    let (u, v, w, h) = (a.u, a.v, a.w, a.h);
    let mut col = hide(a, LEATHER_DARK, 380);
    let mut k = 1.0 + 0.2 * band(v, 0.6, 0.3, 0.3) - 0.4 * band(v, h - 0.3, 0.3, 0.3);
    for row in [1.2, h - 1.2] {
        col = mix(col, THREAD, 0.5 * stitches(u, v - row, 1.2));
    }
    if u < w - 7.0 {
        col = rivet(col, IRON_COLOUR, nearest(u, 2.0, 4.5, 7), v - h / 2.0, 0.85);
    }
    // The buckle: a brass frame round the strap's end.
    let gap = w - u;
    if gap < 6.0 {
        let frame_u = band(gap, 5.0, 0.6, 0.2);
        let frame_v = band(v, 0.9, 0.5, 0.2) + band(v, h - 0.9, 0.5, 0.2);
        let frame = (frame_u * band(v, h / 2.0, h / 2.0 - 0.4, 0.2))
            .max(frame_v * (1.0 - smoothstep(5.4, 5.8, gap)));
        let brass = metal(a, BRASS_COLOUR, 0.0, 381);
        col = mix(col, scale(brass, 1.0 + 0.3 * band(v, 0.6, 0.2, 0.3)), frame);
        // The tongue lying across the strap.
        col = mix(
            col,
            scale(IRON_COLOUR, 1.2),
            band(v, h / 2.0, 0.35, 0.2) * band(gap, 2.5, 2.5, 0.2),
        );
        k *= 1.0 - 0.3 * band(gap, 5.8, 0.3, 0.4);
    }
    let col = worn(scale(col, k), a, v, LEATHER_WORN, 382);
    worn(col, a, h - v, LEATHER_WORN, 383)
}

/// The kilt, back on the left: strips of leather in different hides, each
/// stitched round and riveted under the belt, frayed at the bottom.
fn kilt(a: &At) -> [f32; 3] {
    let (u, v, h) = (a.u, a.v, a.h);
    let i = (u / 5.0).floor();
    let fu = u - i * 5.0 - 2.5;
    let id = i as u32;
    let tone = rand(id, 3, 390);
    let base = mix(LEATHER, [0.32, 0.27, 0.21], tone);
    let mut col = hide(a, base, 391 + id);
    let mut k = 0.62 + 0.4 * smoothstep(1.0, 5.0, v);
    k += 0.12 * band(fu, -1.9, 0.3, 0.3) - 0.12 * band(fu, 1.9, 0.3, 0.3);
    k *= 1.0 - 0.75 * smoothstep(2.05, 2.5, fu.abs());
    col = mix(col, THREAD, 0.5 * stitches(v, fu.abs() - 1.5, 1.4));
    // Worn and torn at the bottom, each strip to its own length.
    let tear = h - 1.5 - 3.0 * rand(id, 4, 390);
    k *= 1.0 - 0.35 * smoothstep(tear, h, v);
    col = mix(
        col,
        scale(mix(OCHRE, ASH, 0.5), 0.6),
        0.25 * smoothstep(tear, h, v) * grit(a, 392),
    );
    col = blood(col, a, 0.5 * smoothstep(8.0, h, v) * rand(id, 5, 390), 393);
    let col = worn(scale(col, k), a, 2.05 - fu.abs(), LEATHER_WORN, 394);
    rivet(col, IRON_COLOUR, fu, v - 3.4, 0.8)
}

/// The bare upper arm: the cap of the shoulder, the biceps in front and
/// the triceps behind, a pale inner arm with veins, a brass arm-ring.
fn arm(a: &At) -> [f32; 3] {
    let v = a.v;
    let mut col = flesh(a, HIDE, 400);
    let mut k = 0.74 + 0.24 * (1.0 - a.t());
    let outer = a.round(0.25);
    let front = a.round(0.5);
    let back = a.round(0.0);
    let inner = a.round(0.75);
    // Each mass lit on its top plane and shaded on its underside, with a
    // dark line where it meets the next: the deltoid's cap...
    k += 0.36 * blob(outer, v - 2.8, 8.0, 3.2);
    k *= 1.0 - 0.3 * blob(outer, v - 7.0, 7.5, 1.8);
    k *= 1.0 - 0.5 * blob(a.round(0.3), v - 8.6, 8.5, 0.9);
    // ...the biceps in front...
    k += 0.34 * blob(front, v - 9.6, 4.6, 2.6);
    k *= 1.0 - 0.32 * blob(front, v - 14.2, 4.2, 1.6);
    // ...the triceps behind...
    k += 0.28 * blob(back, v - 8.8, 5.2, 3.0);
    k *= 1.0 - 0.3 * blob(back, v - 13.6, 5.0, 1.8);
    // ...and the grooves between them.
    k *= 1.0 - 0.45 * blob(a.round(0.36), v - 11.5, 1.1, 5.5);
    k *= 1.0 - 0.45 * blob(a.round(0.64), v - 11.5, 1.1, 5.5);
    // The armpit's hollow at the top of the inside.
    k *= 1.0 - 0.45 * blob(inner, v - 1.5, 6.0, 4.0);
    col = mix(col, HIDE_LIGHT, 0.25 * blob(inner, v - 10.0, 5.0, 9.0));
    let (vx, vy) = warp(a.nx, a.ny, 10.0, 401);
    let vein = 1.0 - smoothstep(0.0, 0.03, (fbm2(vx, vy, 3, 6, 2, 402) - 0.5).abs());
    col = mix(
        col,
        [0.3, 0.29, 0.3],
        0.5 * vein
            * (blob(inner, v - 11.0, 6.0, 7.0) + 0.6 * blob(front, v - 12.0, 4.0, 5.0)).min(1.0),
    );
    // Old scars across the arm: pale, puckered, dark at their edges.
    for (p, q) in [
        ((6.0, 5.0), (12.0, 7.5)),
        ((19.0, 9.0), (24.0, 13.5)),
        ((27.0, 3.0), (30.5, 4.5)),
    ] {
        let scar = segment((a.u, v), p, q);
        col = mix(
            col,
            [0.56, 0.46, 0.41],
            0.65 * (1.0 - smoothstep(0.15, 0.35, scar)),
        );
        k *= 1.0 - 0.3 * band(scar, 0.55, 0.15, 0.25);
    }
    // And a few pale nicks.
    let nick = noise2(a.nx + a.ny, a.ny - a.nx, 4, 30, 403);
    col = mix(
        col,
        [0.6, 0.45, 0.38],
        0.5 * (1.0 - smoothstep(0.0, 0.02, (nick - 0.5).abs()))
            * smoothstep(0.6, 0.7, noise(a.nx, a.ny, 6, 404)),
    );
    k *= 1.0 - 0.3 * smoothstep(15.5, 18.0, v);
    let mut out = scale(col, k);
    // The arm-ring.
    let ring = band(v, 13.6, 0.8, 0.15);
    if ring > 0.0 {
        let brass = metal(a, BRASS_COLOUR, 0.0, 405);
        let shade = 1.15 - 0.5 * (v - 12.8) / 1.6;
        let engraved = 1.0 - 0.3 * band(v, 13.6, 0.08, 0.1);
        out = mix(out, scale(brass, shade * engraved), ring);
    }
    scale(out, 1.0 - 0.35 * band(v, 14.6, 0.15, 0.4))
}

/// The forearm: bare skin at the elbow, then a leather bracer with a rolled
/// top, rows of iron studs, and lacing up the inside.
fn forearm(a: &At) -> [f32; 3] {
    let (u, v, w) = (a.u, a.v, a.w);
    let row = |y: f32| (0.06 - y) / 0.295 * a.h;
    let top = row(-0.07);
    let skin = {
        let mut k = 0.85 + 0.2 * blob(a.round(0.45), v - 4.0, 6.0, 4.0);
        k += 0.2 * blob(a.round(0.0), v - 1.5, 3.0, 2.0);
        k *= 1.0 - 0.3 * band(a.round(0.0), 0.0, 0.3, 1.0) * band(v, 3.0, 0.2, 0.3);
        scale(flesh(a, HIDE, 410), k)
    };
    let mut col = hide(a, LEATHER_DARK, 411);
    let mut k = 1.0 + 0.3 * band(v, top + 0.6, 0.4, 0.4) - 0.3 * band(v, top + 1.6, 0.2, 0.3);
    col = mix(col, THREAD, 0.5 * stitches(u, v - (top + 2.1), 1.3));
    k *= 1.0 - 0.4 * smoothstep(a.h - 1.5, a.h, v);
    // Lacing up the inner side.
    let inner = (a.s() - 0.75) * w;
    if inner.abs() < 2.2 {
        k *= 1.0 - 0.6 * band(inner, 0.0, 0.35, 0.3);
        let phase = ((v + inner.abs() * 1.2) / 1.8).rem_euclid(1.0);
        col = mix(
            col,
            scale(THREAD, 0.8),
            0.8 * band(phase, 0.5, 0.12, 0.1) * (1.0 - smoothstep(1.4, 1.8, inner.abs())),
        );
    } else {
        for stud_row in [top + 4.0, top + 6.4] {
            col = rivet(
                col,
                IRON_COLOUR,
                nearest(u, 1.6, 3.25, 8),
                v - stud_row,
                0.65,
            );
        }
    }
    let bracer = worn(scale(col, k), a, v - top, LEATHER_WORN, 412);
    let cut = smoothstep(top - 0.15, top + 0.15, v);
    scale(
        mix(skin, bracer, cut),
        1.0 - 0.4 * band(v, top - 0.4, 0.15, 0.3),
    )
}

/// The fist: knuckles bound in strips of leather, fingers curled under.
fn fist(a: &At) -> [f32; 3] {
    let (u, v, h) = (a.u, a.v, a.h);
    let skin = flesh(a, HIDE, 420);
    let wrap = ((u + 1.3 * v) / 2.6).rem_euclid(1.0);
    let strip = band(wrap, 0.5, 0.3, 0.08);
    let mut col = mix(scale(skin, 0.8), hide(a, LEATHER, 421), strip);
    let mut k = 0.8 + 0.25 * (1.0 - a.t());
    k *= 1.0 - 0.35 * band(wrap, 0.12, 0.06, 0.08);
    // Fingers curled under at the front, knuckles lit along their tops.
    let front = (a.s() - 0.5) * a.w;
    if front.abs() < 6.0 && v > 0.45 * h {
        let f = (front + 0.75).rem_euclid(3.0) - 1.5;
        k *= 1.0 - 0.45 * band(f, 0.0, 0.15, 0.25);
        k += 0.2 * band(v, 0.62 * h, 0.4, 0.5);
        col = mix(col, skin, 0.4 * band(v, 0.62 * h, 0.4, 0.4));
    }
    k *= 1.0 - 0.3 * smoothstep(h - 1.5, h, v);
    scale(col, k)
}

/// The thigh: quilted leather breeches, seams up the back and the outside,
/// a strap with a brass buckle, creases at the knee.
fn thigh(a: &At) -> [f32; 3] {
    let (u, v, h) = (a.u, a.v, a.h);
    let mut col = hide(a, [0.27, 0.23, 0.18], 430);
    let mut k = 0.78 + 0.25 * (1.0 - a.t());
    // Quilted diamonds, puffed up between the stitched lines.
    let (p, q) = ((u + v) / 4.0, (u - v) / 4.0);
    let (dp, dq) = (
        (p.rem_euclid(1.0) - 0.5).abs(),
        (q.rem_euclid(1.0) - 0.5).abs(),
    );
    let edge = dp.max(dq);
    k *= 0.8 + 0.3 * (1.0 - edge * 2.0);
    k *= 1.0 - 0.3 * smoothstep(0.4, 0.5, edge);
    // Seams up the back and outside.
    for c in [0.0, 0.25] {
        let d = a.round(c);
        k *= 1.0 - 0.4 * (1.0 - smoothstep(0.15, 0.5, d));
        col = mix(col, THREAD, 0.5 * stitches(v, d - 1.0, 1.4));
    }
    // A strap round the thigh, buckled on the outside.
    let strap = band(v, 6.5, 1.1, 0.15);
    if strap > 0.0 {
        let mut s = scale(hide(a, LEATHER_DARK, 431), 1.0 + 0.25 * (6.5 - v) / 1.1);
        let du = a.round(0.25);
        let frame =
            band(du, 0.0, 1.4, 0.15) * (1.0 - band(du, 0.0, 0.7, 0.15) * band(v, 6.5, 0.5, 0.15));
        s = mix(
            s,
            scale(metal(a, IRON_COLOUR, 0.0, 432), 1.1 - 0.15 * (v - 6.5)),
            frame,
        );
        col = mix(col, s, strap);
        k = k.max(0.85) * strap + k * (1.0 - strap);
    }
    k *= 1.0 - 0.4 * band(v, 7.85, 0.15, 0.4);
    // Creases at the knee.
    let crease = (v * 1.6 + 2.0 * noise(a.nx, a.ny, 16, 433)).sin();
    k *= 1.0 - 0.18 * smoothstep(h - 4.0, h, v) * smoothstep(0.3, 1.0, crease);
    scale(col, k)
}

/// The shin: an iron greave in front, ridged and riveted down its edges,
/// strapped round a leather calf with brass buckles.
fn shin(a: &At) -> [f32; 3] {
    let (v, h) = (a.v, a.h);
    let front = (a.s() - 0.5) * a.w;
    let half = 0.21 * a.w;
    let mut out;
    if front.abs() < half + 0.3 {
        let mut col = metal(a, IRON_COLOUR, 0.3, 440);
        let mut k = 0.72 + 0.35 * (1.0 - (front / half).powi(2));
        k +=
            0.15 * (1.0 - smoothstep(0.0, 2.5, front.abs())) * if front < 0.0 { 1.0 } else { -0.8 };
        k += 0.3 * band(v, 0.9, 0.4, 0.5) - 0.4 * band(v, 2.0, 0.2, 0.3);
        k += 0.25 * band(front.abs(), half - 0.6, 0.2, 0.3);
        col = scale(col, k);
        col = worn(col, a, half - front.abs(), IRON_WORN, 445);
        col = worn(col, a, v - 0.2, IRON_WORN, 446);
        col = worn(col, a, front.abs() + 0.1, IRON_WORN, 447);
        for side in [-1.0, 1.0] {
            col = rivet(
                col,
                IRON_COLOUR,
                front - side * (half - 1.4),
                nearest(v, 3.5, 3.0, 5),
                0.6,
            );
        }
        let streak = noise2(a.nx, a.ny, 48, 3, 441);
        out = mix(col, RUST, 0.35 * smoothstep(0.62, 0.82, streak) * a.t());
    } else {
        out = scale(hide(a, LEATHER, 442), 0.75 + 0.2 * (1.0 - a.t()));
    }
    out = scale(out, 1.0 - 0.5 * band(front.abs(), half + 0.3, 0.15, 0.3));
    // Straps round the calf, buckled beside the greave.
    for row in [6.0, 12.5] {
        let strap = band(v, row, 0.9, 0.15) * smoothstep(half - 0.2, half + 0.2, front.abs());
        if strap > 0.0 {
            let mut s = scale(hide(a, LEATHER_DARK, 443), 1.05 + 0.25 * (row - v));
            let du = front.abs() - half - 1.5;
            let frame = band(du, 0.0, 1.1, 0.15)
                * (1.0 - band(du, 0.0, 0.5, 0.15) * band(v, row, 0.4, 0.15));
            s = mix(
                s,
                scale(metal(a, IRON_COLOUR, 0.0, 444), 1.1 - 0.2 * (v - row)),
                frame,
            );
            out = mix(out, s, strap);
        }
    }
    scale(out, 1.0 - 0.3 * smoothstep(h - 3.0, h, v))
}

/// The boot round the foot, toe at the top: a thick sole and its stitched
/// welt at the edges, a scuffed toe cap, straps over the instep.
fn boot(a: &At) -> [f32; 3] {
    let (v, h) = (a.v, a.h);
    let sole = a.round(0.0);
    let mut col = hide(a, LEATHER, 450);
    let mut k = 0.8 + 0.25 * (1.0 - a.round(0.5) / (0.5 * a.w));
    if sole < 4.2 {
        col = scale(hide(a, UMBER, 451), 0.55 + 0.1 * noise(a.nx, a.ny, 64, 452));
        k = 1.0;
    }
    k += 0.2 * band(sole, 4.5, 0.3, 0.3);
    col = mix(col, THREAD, 0.5 * stitches(v, sole - 5.0, 1.1));
    // The toe cap, scuffed pale.
    col = mix(
        col,
        scale(OCHRE, 0.7),
        0.35 * smoothstep(0.35, 0.0, a.t()) * grit(a, 453),
    );
    k *= 1.0 - 0.35 * band(v, 0.33 * h, 0.15, 0.35) * smoothstep(3.0, 6.0, sole);
    // Straps over the instep.
    for row in [0.5 * h, 0.7 * h] {
        let strap = band(v, row, 0.8, 0.15) * smoothstep(4.5, 5.0, sole);
        if strap > 0.0 {
            let s = scale(hide(a, LEATHER_DARK, 454), 1.05 + 0.25 * (row - v));
            col = mix(col, s, strap);
            col = rivet(col, IRON_COLOUR, a.round(0.62), v - row, 0.6);
        }
    }
    scale(col, k * (1.0 - 0.3 * smoothstep(0.8 * h, h, v)))
}

/// The haft: grained wood, a leather grip spiralling round where the fist
/// holds it, a brass ferrule on the butt.
fn haft(a: &At) -> [f32; 3] {
    let (u, v, h) = (a.u, a.v, a.h);
    let grain = fbm2(a.nx, a.ny, 32, 3, 2, 460);
    let mut col = mix(UMBER, BARK, 0.3 + 0.7 * grain);
    col = scale(col, 0.85 + 0.25 * noise2(a.nx, a.ny, 64, 4, 461));
    let knot = blob(a.round(0.3), v - 0.25 * h, 1.5, 2.0);
    col = mix(col, scale(UMBER, 0.6), 0.7 * knot);
    let mut k = 1.0 - 0.35 * smoothstep(0.1 * h, 0.0, v);
    if v > 0.55 * h && v < 0.95 * h {
        let wrap = ((u + 0.8 * v) / 2.4).rem_euclid(1.0);
        col = hide(a, LEATHER, 462);
        k = 0.9 + 0.2 * wrap - 0.5 * band(wrap, 0.0, 0.08, 0.08);
    }
    if v >= 0.95 * h {
        col = metal(a, IRON_COLOUR, 0.0, 463);
        k = 1.0 + 0.3 * band(v, 0.965 * h, 0.2, 0.3);
    }
    k *= 1.0 - 0.4 * band(v, 0.55 * h, 0.1, 0.3) - 0.3 * band(v, 0.95 * h, 0.1, 0.3);
    blood(scale(col, k), a, 0.6 * smoothstep(0.4 * h, 0.0, v), 464)
}

/// The club's head: gnarled, cracked wood with knots, soaked in old blood
/// on its striking face, dripping down.
fn club(a: &At) -> [f32; 3] {
    let (v, h) = (a.v, a.h);
    let (wx, wy) = warp(a.nx, a.ny, 10.0, 470);
    let grain = fbm2(wx, wy, 24, 4, 3, 471);
    let mut col = mix(scale(UMBER, 0.85), BARK, grain);
    let mut k = 0.85 + 0.2 * (1.0 - a.t());
    let crack = 1.0 - smoothstep(0.0, 0.03, (fbm(wx, wy, 6, 2, 472) - 0.5).abs());
    k *= 1.0 - 0.5 * crack;
    for (cu, cv) in [(0.2, 0.45), (0.7, 0.55), (0.45, 0.85)] {
        let d = blob(a.round(cu), v - cv * h, 2.0, 1.6);
        k *= 1.0 - 0.5 * d;
        col = mix(col, scale(OCHRE, 0.6), 0.3 * band(d, 0.5, 0.1, 0.15));
    }
    // Darker where the iron bands hold it.
    for c in [0.32, 0.78] {
        k *= 1.0 - 0.4 * band(v, c * h, 1.0, 0.8);
    }
    let face = blob(a.round(0.5), v - 0.3 * h, 9.0, 9.0);
    let drip = smoothstep(0.55, 0.75, noise2(a.nx, a.ny, 40, 3, 473))
        * (1.0 - a.t())
        * blob(a.round(0.5), 0.0, 8.0, 1.0);
    blood(scale(col, k), a, (face + drip).min(1.0), 474)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_patches_lie_apart_inside_the_picture() {
        let patches = &PATCHES;
        for (i, a) in patches.iter().enumerate() {
            assert!(
                a.x0 >= 0.0 && a.y0 >= 0.0 && a.x1 <= S && a.y1 <= S,
                "{a:?}"
            );
            assert!(a.width() > 4.0 && a.height() > 4.0, "{a:?}");
            for b in &patches[i + 1..] {
                let apart = a.x1 + 1.9 < b.x0
                    || b.x1 + 1.9 < a.x0
                    || a.y1 + 1.9 < b.y0
                    || b.y1 + 1.9 < a.y0;
                assert!(apart, "{a:?} and {b:?} touch");
            }
        }
    }

    #[test]
    fn the_skin_is_earthy_with_no_black_or_white() {
        let skin = brute_skin();
        for p in &skin.pixels {
            let (lo, hi) = (p[..3].iter().min().unwrap(), p[..3].iter().max().unwrap());
            assert!(*hi < 250 && *lo > 3, "{p:?}");
        }
        let mean: f32 = skin
            .pixels
            .iter()
            .map(|p| (u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2])) as f32 / 3.0)
            .sum::<f32>()
            / skin.pixels.len() as f32;
        assert!(mean > 40.0 && mean < 130.0, "{mean}");
    }

    #[test]
    fn a_wrapped_patch_meets_itself_at_the_back() {
        // The left and right columns of the face patch match closely.
        let skin = brute_skin();
        let px = |x: f32, y: f32| skin.get((x / UNIT) as u32, (y / UNIT) as u32);
        let mut worst: f32 = 0.0;
        for i in 0..40 {
            let y = FACE.y0 + 0.5 + i as f32 * 0.5;
            let (l, r) = (px(FACE.x0 + 0.1, y), px(FACE.x1 - 0.6, y));
            let d = (0..3)
                .map(|c| (f32::from(l[c]) - f32::from(r[c])).abs())
                .sum::<f32>()
                / 3.0;
            worst = worst.max(d);
        }
        assert!(worst < 30.0, "{worst}");
    }
}
