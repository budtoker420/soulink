//! Painted detail for armour and clothes: mail, quilting, studs, lames,
//! laced fronts, embroidered hems, straps and buckles, cut into patches as
//! [`super::gear`] is. The wardrobe's models are cut from these as a
//! tailor cuts from bolts: a few are cloth by the yard (mail, plaid), the
//! rest trimmings laid along an edge.
//!
//! What is meant to be dyed is painted near grey, so that one bolt makes
//! many garments; what has colours of its own (brass, gold thread, a
//! herald's paint) is painted in them and laid on untinted.
//!
//! Patches are painted in their own fractions, `s` across and `t` down,
//! and each paints a band a unit wide round itself with its edge colours.

use super::materials::{grit, iron_at, leather_at, patches, steel_at, strokes};
use super::*;

pub mod made;

// ---------------------------------------------------------------------------
// The bolts.

/// Riveted mail, four rings through each one, the rows hanging down the
/// picture. Grey iron, for a tint to brighten or rust.
pub const MAIL: Rect = Rect::new(1.0, 1.0, 61.0, 57.0);
/// Linen stuffed and sewn into upright channels, [`QUILT_CHANNELS`] across.
pub const QUILT: Rect = Rect::new(63.0, 1.0, 95.0, 41.0);
const QUILT_CHANNELS: f32 = 9.0;
/// Heavy cloth over hidden plates: rows of rivet heads in threes, the
/// plates' edges showing through.
pub const STUDDED: Rect = Rect::new(97.0, 1.0, 127.0, 41.0);
/// Steel lames lying one over the next down the picture, [`LAMES_COUNT`]
/// of them, each with a turned lower edge and a rivet at either end.
pub const LAMES: Rect = Rect::new(63.0, 43.0, 95.0, 69.0);
pub const LAMES_COUNT: f32 = 4.0;
/// Upright steel splints riveted to leather, five across.
pub const SPLINTS: Rect = Rect::new(97.0, 43.0, 127.0, 69.0);
/// Checked wool, its colours its own: madder, moss and a thin pale line.
pub const PLAID: Rect = Rect::new(63.0, 71.0, 91.0, 99.0);

// ---------------------------------------------------------------------------
// The trimmings.

/// The laced front of a leather coat: two edges with eyelets, a dark gap,
/// and thongs crossing it down the picture.
pub const LACING: Rect = Rect::new(1.0, 59.0, 11.0, 99.0);
/// An upright band of gold thread on dark silk: lozenges in a border.
pub const ORPHREY: Rect = Rect::new(13.0, 59.0, 23.0, 99.0);
/// The same work along a hem, `s` along it.
pub const HEM: Rect = Rect::new(25.0, 59.0, 61.0, 67.0);
/// The rolled steel edge of a plate, `s` along it: the roll above, a row
/// of rivets below.
pub const RIM: Rect = Rect::new(25.0, 69.0, 61.0, 75.0);
/// A turned leather edge with two rows of waxed stitching, `s` along it.
pub const STITCH: Rect = Rect::new(25.0, 77.0, 61.0, 83.0);
/// Hempen rope, `s` along it.
pub const ROPE: Rect = Rect::new(25.0, 85.0, 61.0, 91.0);
/// A fringe hanging from its heading, `s` along it.
pub const FRINGE: Rect = Rect::new(25.0, 93.0, 61.0, 101.0);
/// A brass buckle on its strap, the strap running across the picture.
pub const BUCKLE: Rect = Rect::new(93.0, 71.0, 107.0, 83.0);
/// Linen wound round and round, each turn over the last.
pub const WINDING: Rect = Rect::new(93.0, 85.0, 107.0, 99.0);
/// A row of cloth buttons down a pale placket.
pub const BUTTONS: Rect = Rect::new(109.0, 71.0, 115.0, 99.0);
/// Leather punched and tooled for a strap, `t` along it.
pub const STRAP: Rect = Rect::new(117.0, 71.0, 127.0, 99.0);

// ---------------------------------------------------------------------------
// Whole pictures.

/// A great helm's skull, to wrap all the way round with its front in the
/// middle: `t` from its flat top (0) to its rim (1). A brass cross down
/// and across the face, eye slits in its arms, breaths punched below.
pub const GREAT_HELM: Rect = Rect::new(63.0, 101.0, 127.0, 127.0);
/// Where the eye slits are down it.
pub const GREAT_HELM_EYES: f32 = 0.36;
/// The front of a breastplate, from the neck (0) to the waist: polished
/// steel over a keel, an etched band below the neck and rust in the
/// hollows.
pub const BREAST: Rect = Rect::new(1.0, 103.0, 31.0, 127.0);
/// A square brass belt plaque with a boss in the middle.
pub const PLAQUE: Rect = Rect::new(33.0, 103.0, 47.0, 117.0);
/// Coarse fur, combed down.
pub const FUR: Rect = Rect::new(33.0, 119.0, 47.0, 127.0);
/// A herald's board: a field parted by a pale bend, old chipped paint.
pub const BLAZON: Rect = Rect::new(49.0, 103.0, 61.0, 127.0);

// ---------------------------------------------------------------------------
// Painting helpers.

const GOLD_THREAD: [f32; 3] = [0.66, 0.52, 0.27];
const BRASS: [f32; 3] = [0.6, 0.46, 0.24];
const SILK: [f32; 3] = [0.17, 0.13, 0.14];

fn tinted(c: [f32; 3], t: [f32; 3]) -> [f32; 3] {
    [c[0] * t[0], c[1] * t[1], c[2] * t[2]]
}

/// How far through its period `v` is, from the middle of it: -0.5..0.5.
fn off(v: f32) -> f32 {
    v - v.floor() - 0.5
}

/// The light on a rivet head of radius 1 at (`dx`, `dy`) from its middle,
/// lit from the upper left, and the shadow it throws; 1 away from it.
fn rivet(dx: f32, dy: f32) -> f32 {
    let d = dx.hypot(dy);
    if d < 1.0 {
        let nz = (1.0 - d * d).sqrt();
        0.35 + 1.25 * (-0.45 * dx - 0.6 * dy + 0.65 * nz).max(0.0)
    } else {
        let side = ((0.5 * dx + 0.85 * dy) / d).max(0.0);
        1.0 - 0.6 * side * (1.0 - smoothstep(1.0, 1.9, d))
    }
}

/// Where damp or grease has got in, 0..1: slow and soft-edged, so that it
/// never reads as a shape of its own.
fn soil(x: f32, y: f32, f: u32, seed: u32) -> f32 {
    smoothstep(
        0.46,
        0.74,
        fbm(x, y, f, 4, seed) + 0.12 * grit(x, y, seed ^ 1),
    )
}

/// Brass, tarnished in its low places.
fn brass(x: f32, y: f32, seed: u32) -> [f32; 3] {
    let col = tinted(steel_at(x, y, seed), scale(BRASS, 1.9));
    mix(col, UMBER, 0.5 * soil(x, y, 10, seed ^ 5))
}

/// Dark plate as armourers left it: steel with a bloom of brown on it.
fn plate(x: f32, y: f32, seed: u32) -> [f32; 3] {
    let col = scale(steel_at(x, y, seed), 1.12);
    let rust = scale(iron_at(x, y, seed ^ 3), 1.35);
    mix(col, rust, 0.6 * soil(x, y, 7, seed ^ 7))
}

/// Plain weave too fine to count, near grey.
fn weave(x: f32, y: f32, seed: u32) -> [f32; 3] {
    let thread = 0.5 * noise2(x, y, 128, 12, seed) + 0.5 * noise2(x, y, 12, 128, seed ^ 1);
    let k = 0.8 + 0.5 * (thread - 0.5) + 0.2 * fbm(x, y, 5, 3, seed ^ 2) + 0.16 * grit(x, y, seed);
    scale([0.68, 0.66, 0.62], k)
}

// ---------------------------------------------------------------------------
// The bolts, painted.

fn mail(_: f32, _: f32, x: f32, y: f32) -> [f32; 3] {
    // Rings across a row, and rows down: each ring passes through those of
    // the rows above and below, and the rows lean to left and right in
    // turn, which is what makes mail look combed.
    const ACROSS: f32 = 2.5;
    const DOWN: f32 = 1.75;
    let ring = |px: f32, py: f32| {
        let mut best = (0.0f32, 0.13f32);
        let row = (py / DOWN).floor();
        for r in -1..=2 {
            let j = row + r as f32;
            let odd = (j as i32).rem_euclid(2) == 1;
            let shift = if odd { ACROSS / 2.0 } else { 0.0 };
            let i = ((px - shift) / ACROSS).round();
            let (dx, dy) = (px - shift - i * ACROSS, py - j * DOWN);
            let lean = if odd { 0.25 } else { -0.25 };
            let d = (dx + lean * dy).hypot(dy * 0.95) / (ACROSS * 0.5);
            // The wire's own roundness, brightest up and to the left.
            let wire = 1.0 - ((d - 0.76) / 0.3).powi(2);
            if wire <= 0.0 {
                continue;
            }
            let lit = 0.55 - 0.5 * (0.5 * dx + 0.85 * dy) / (ACROSS * 0.5);
            // Whichever ring's wire stands highest here is the one seen.
            let high = wire + if odd { 0.25 } else { 0.0 } * (dy / DOWN);
            if high > best.0 {
                best = (high, (0.28 + 0.62 * lit) * (0.45 + 0.55 * wire.sqrt()));
            }
        }
        best.1
    };
    let mut k = 0.0;
    for (ox, oy) in [(0.12, 0.12), (0.37, 0.12), (0.12, 0.37), (0.37, 0.37)] {
        k += 0.25 * ring(x + ox, y + oy);
    }
    let wear = 0.72 + 0.56 * fbm(x, y, 6, 3, 1101) + 0.3 * grit(x, y, 1102);
    let col = scale([0.72, 0.71, 0.69], k * wear);
    mix(
        col,
        tinted(col, [0.95, 0.68, 0.48]),
        0.4 * soil(x, y, 7, 1103),
    )
}

fn quilt(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let c = off(s * QUILT_CHANNELS);
    // Puckers run in from the seams, where the thread pulls the cloth.
    let pucker = noise2(x, y, 6, 40, 1111) - 0.5;
    let round = (1.0 - (2.0 * c).powi(2)).max(0.0).powf(0.55);
    let mut k = 0.42 + 0.72 * round - 0.22 * c + 0.35 * pucker * (1.0 - round);
    // Stitches in the bottom of the seam.
    if 0.5 - c.abs() < 0.06 {
        k *= if off(t * 34.0).abs() < 0.3 { 1.5 } else { 0.75 };
    }
    let mut col = scale(weave(x, y, 1112), k);
    col = mix(
        col,
        tinted(col, [0.8, 0.62, 0.42]),
        0.6 * soil(x, y, 7, 1113),
    );
    scale(col, 1.05)
}

fn studded(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let (across, down) = (5.0, 7.0);
    let mut col = scale(weave(x, y, 1121), 0.95);
    let (pu, pv) = (off(s * across), off(t * down));
    // The plates under the cloth: it dips where one ends.
    let dip = 1.0 - smoothstep(0.0, 0.12, 0.5 - pv.abs());
    let side = 1.0 - smoothstep(0.0, 0.08, 0.5 - pu.abs());
    col = scale(col, (1.0 - 0.42 * dip.max(0.7 * side)) * (1.08 - 0.3 * pv));
    // Three heads to a plate, set in a triangle.
    let (cw, ch) = (STUDDED.width() / across, STUDDED.height() / down);
    let mut k = 1.0;
    let mut on = 0.0f32;
    for (a, b) in [(-0.2, -0.2), (0.2, -0.2), (0.0, 0.16)] {
        let (dx, dy) = ((pu - a) * cw / 0.62, (pv - b) * ch / 0.62);
        k *= rivet(dx, dy);
        on = on.max(1.0 - smoothstep(0.85, 1.05, dx.hypot(dy)));
    }
    mix(scale(col, k), scale([0.78, 0.66, 0.42], k), on)
}

fn lames(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let f = t * LAMES_COUNT - (t * LAMES_COUNT).floor();
    let mut k = 1.12 - 0.3 * f;
    // Shadow under the lame above, a bright turned lip at this one's foot.
    k *= 0.3 + 0.7 * smoothstep(0.0, 0.2, f);
    k += 0.55 * smoothstep(0.78, 0.86, f) * (1.0 - smoothstep(0.9, 0.97, f));
    k *= 1.0 - 0.6 * smoothstep(0.94, 1.0, f);
    let e = s.min(1.0 - s);
    let (dx, dy) = (
        (e - 0.08) * LAMES.width() / 0.8,
        (f - 0.5) * LAMES.height() / LAMES_COUNT / 0.8,
    );
    k *= rivet(dx, dy);
    k *= 0.82 + 0.18 * smoothstep(0.0, 0.16, e);
    scale(plate(x, y, 1131), k)
}

fn splints(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let c = off(s * 5.0);
    let (w, h) = (SPLINTS.width() / 5.0, SPLINTS.height());
    if c.abs() < 0.34 && (0.05..0.95).contains(&t) {
        // A strip of steel, ridged down its middle, a rivet at each end
        // and one between.
        let mut k = if c < 0.0 { 1.2 } else { 0.72 };
        k += 0.4 * (1.0 - smoothstep(0.0, 0.06, (c + 0.3).abs()));
        for at in [0.13, 0.5, 0.87] {
            k *= rivet(c * w / 0.75, (t - at) * h / 0.75);
        }
        scale(plate(x, y, 1141), k)
    } else {
        // The hide between, in the strips' shadow.
        let gap = smoothstep(0.34, 0.42, c.abs());
        scale(leather_at(x, y, 1142), 0.45 + 0.6 * gap)
    }
}

fn plaid(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let (u, v) = (off(s * 3.0), off(t * 3.0));
    let ground = [0.36, 0.13, 0.09];
    let stripe = |c: f32| -> ([f32; 3], f32) {
        if c.abs() < 0.17 {
            ([0.2, 0.23, 0.14], 1.0)
        } else if (c.abs() - 0.32).abs() < 0.035 {
            ([0.62, 0.52, 0.32], 0.8)
        } else {
            (ground, 0.0)
        }
    };
    let ((a, wa), (b, wb)) = (stripe(u), stripe(v));
    // Half its colour from the warp and half from the weft, as twill has.
    let mut col = mix(mix(ground, a, 0.55 * wa), b, 0.5 * wb);
    let twill = 0.86 + 0.28 * (0.5 + 0.5 * ((x + y) * 5.2).sin());
    let k = twill * (0.8 + 0.35 * fbm(x, y, 6, 3, 1151)) + 0.2 * grit(x, y, 1152);
    col = scale(col, k * 1.1);
    mix(col, UMBER, 0.4 * soil(x, y, 7, 1153))
}

// ---------------------------------------------------------------------------
// The trimmings, painted.

fn lacing(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    const TURNS: f32 = 6.0;
    let (w, h) = (LACING.width(), LACING.height());
    let from = (s - 0.5).abs() * w;
    let mut col = scale(leather_at(x, y, 1161), 1.1);
    // The gap between the two edges, its lips turned and lit.
    let gap = 1.4;
    if from < gap {
        col = scale(SOOT, 1.1);
    } else {
        let lip = 1.0 - smoothstep(gap, gap + 0.7, from);
        col = scale(col, 1.0 + 0.45 * lip * if s < 0.5 { 0.3 } else { 1.0 });
        col = scale(col, 1.0 - 0.35 * smoothstep(3.9, 5.0, from));
    }
    let f = off(t * TURNS);
    let step = h / TURNS;
    // Eyelets, either side of every crossing.
    let (ex, ey) = ((from - 3.0) / 0.8, f * step / 0.8);
    let e = ex.hypot(ey);
    if e < 1.4 {
        col = mix(
            scale(BRASS, 1.1),
            scale(SOOT, 0.9),
            1.0 - smoothstep(0.5, 0.8, e),
        );
    }
    // Thongs from each eyelet over to the next one down, crossing.
    let run = |dir: f32| {
        let along = off(t * TURNS + 0.5) + 0.5;
        ((s - 0.5) * w - dir * (along - 0.5) * 6.0).abs()
    };
    let (a, b) = (run(1.0), run(-1.0));
    let d = a.min(b);
    if from < 3.2 {
        let thong = 1.0 - smoothstep(0.45, 0.75, d);
        let lit = [0.5, 0.38, 0.25];
        let under = if a < 0.75 && b < a { 0.8 } else { 1.0 };
        col = scale(col, 1.0 - 0.45 * (1.0 - smoothstep(0.7, 1.3, d)));
        col = mix(col, scale(lit, under * (1.1 - 0.5 * d)), thong);
    }
    col
}

/// Gold thread worked on dark silk at (`a` along the band, `b` across it,
/// 0..1): a border either side and lozenges between, `count` along it.
fn embroidered(a: f32, b: f32, count: f32, x: f32, y: f32) -> [f32; 3] {
    let e = b.min(1.0 - b);
    let u = off(a * count);
    let lozenge = u.abs() * 2.0 + (b - 0.5).abs() * 3.2;
    let line = |v: f32, w: f32| 1.0 - smoothstep(w * 0.6, w, v.abs());
    let thread = line(e - 0.1, 0.075)
        .max(line(lozenge - 0.82, 0.16))
        .max(1.0 - smoothstep(0.22, 0.34, lozenge));
    // Each stitch catches the light by itself.
    let stitch = 0.7 + 0.6 * noise(x, y, 128, 1171);
    let worn = 1.0 - 0.75 * patches(x, y, 16, 0.62, 1172);
    let ground = scale(SILK, 0.8 + 0.5 * noise(x, y, 96, 1173));
    let gold = scale(GOLD_THREAD, stitch * (1.1 - 0.25 * b));
    mix(ground, gold, thread * worn)
}

fn orphrey(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    embroidered(t, s, 5.0, x, y)
}

fn hem(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    embroidered(s, t, 6.0, x, y)
}

fn rim(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let mut k = if t < 0.4 {
        // The roll: a bright line along its crown.
        let c = t / 0.4;
        0.5 + 1.1 * (1.0 - (c * 2.0 - 0.7).powi(2)).max(0.0)
    } else {
        0.55 + 0.5 * smoothstep(0.4, 0.6, t)
    };
    let count = 9.0;
    let dx = off(s * count) * RIM.width() / count / 0.8;
    let dy = (t - 0.72) * RIM.height() / 0.8;
    k *= rivet(dx, dy);
    scale(plate(x, y, 1181), k)
}

fn stitch(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let mut col = scale(leather_at(x, y, 1191), 1.15);
    let e = t.min(1.0 - t);
    col = scale(col, 0.6 + 0.6 * smoothstep(0.0, 0.18, e) - 0.25 * t);
    for row in [0.28, 0.72] {
        let d = (t - row).abs() * STITCH.height();
        let on = off(s * 22.0).abs() < 0.32;
        col = scale(col, 1.0 - 0.4 * (1.0 - smoothstep(0.3, 0.8, d)));
        if on && d < 0.42 {
            col = scale([0.47, 0.39, 0.28], 0.85 + 0.3 * noise(x, y, 128, 1192));
        }
    }
    col
}

fn rope(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    // Three strands laid round each other: the seams run aslant.
    let c = off(s * 12.0 + t * 1.5);
    let round = (1.0 - (2.0 * c).powi(2)).max(0.0).sqrt();
    let fibre = noise2(x + y * 2.0, y, 90, 24, 1201);
    let k = (0.3 + 0.8 * round) * (0.75 + 0.5 * fibre) * (1.05 - 0.3 * t);
    scale([0.66, 0.56, 0.38], k)
}

fn fringe(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    if t < 0.22 {
        // The heading, bound with thread.
        let k = 0.7 + 0.5 * off(s * 40.0).abs() - 1.2 * (t - 0.1).abs();
        return scale([0.7, 0.68, 0.62], k);
    }
    let sway = 0.12 * (noise2(x, y, 40, 6, 1211) - 0.5);
    let c = off((s + sway * (t - 0.2) * 0.2) * 26.0);
    let round = (1.0 - (2.0 * c).powi(2)).max(0.0);
    let k = (0.16 + 0.95 * round) * (1.1 - 0.35 * t);
    scale([0.7, 0.68, 0.62], k * (0.85 + 0.3 * noise(x, y, 128, 1212)))
}

fn buckle(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let (dx, dy) = ((s - 0.45) * BUCKLE.width(), (t - 0.5) * BUCKLE.height());
    let mut col = scale(leather_at(x, y, 1221), 0.95);
    // The strap's own edges, rounded over.
    col = scale(col, 0.55 + 0.45 * smoothstep(0.0, 0.14, t.min(1.0 - t)));
    // Its holes beyond the buckle.
    let hole = (off(s * 5.0) * BUCKLE.width() / 5.0).hypot(dy);
    if s > 0.8 && hole < 0.6 {
        return scale(SOOT, 0.9);
    }
    // The frame: a rounded square ring, lit on its upper left.
    let d = (dx.abs() / 4.2).powi(4) + (dy.abs() / 4.9).powi(4);
    let inner = (dx.abs() / 2.6).powi(4) + (dy.abs() / 3.3).powi(4);
    let metal = brass(x, y, 1222);
    if d < 1.0 && inner > 1.0 {
        let lit = 1.25 - 0.09 * (dx + dy);
        return scale(metal, lit);
    }
    // The tongue, across the frame to its bar.
    if dy.abs() < 0.75 && (-2.7..4.0).contains(&dx) {
        return scale(metal, 1.35 - 0.6 * (dy + 0.4));
    }
    // The shadow the buckle throws.
    let shade = 1.0 - smoothstep(1.0, 2.4, d);
    scale(col, 1.0 - 0.55 * shade)
}

fn winding(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let v = t * 5.0 + 0.55 * (s - 0.5) + 0.12 * (noise(x, y, 20, 1231) - 0.5);
    let f = v - v.floor();
    let mut k = 0.5 + 0.65 * smoothstep(0.0, 0.25, f) - 0.2 * f;
    k *= 1.0 - 0.5 * smoothstep(0.93, 1.0, f);
    let col = scale(weave(x, y, 1232), k * 1.15);
    mix(
        col,
        tinted(col, [0.75, 0.55, 0.36]),
        0.6 * soil(x, y, 12, 1233),
    )
}

fn buttons(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let count = 6.0;
    let (dx, dy) = (
        (s - 0.5) * BUTTONS.width() / 1.35,
        off(t * count) * BUTTONS.height() / count / 1.35,
    );
    let mut col = scale(weave(x, y, 1241), 0.95);
    col = scale(col, 0.6 + 0.4 * smoothstep(0.0, 0.2, s.min(1.0 - s)));
    let k = rivet(dx, dy);
    if dx.hypot(dy) < 1.0 {
        scale(brass(x, y, 1242), k * 1.1)
    } else {
        scale(col, k)
    }
}

fn strap(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let e = s.min(1.0 - s);
    let mut col = scale(leather_at(x, y, 1251), 0.6 + 0.6 * smoothstep(0.0, 0.16, e));
    // A tooled line down either side, and a row of brass studs between.
    let line = 1.0 - smoothstep(0.02, 0.05, (e - 0.2).abs());
    col = scale(col, 1.0 - 0.5 * line);
    let count = 6.0;
    let (dx, dy) = (
        (s - 0.5) * STRAP.width() / 1.15,
        off(t * count) * STRAP.height() / count / 1.15,
    );
    let k = rivet(dx, dy);
    if dx.hypot(dy) < 1.0 {
        scale(brass(x, y, 1252), k * 1.15)
    } else {
        scale(col, k)
    }
}

// ---------------------------------------------------------------------------
// The whole pictures, painted.

fn great_helm(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let (w, h) = (GREAT_HELM.width(), GREAT_HELM.height());
    let dx = (s - 0.5) * w;
    let dy = (t - GREAT_HELM_EYES) * h;
    let mut col = scale(plate(x, y, 1261), 0.95 - 0.25 * t);
    // The upper plates lap the lower: a riveted seam just under the eyes.
    let seam = (t - 0.55) * h;
    if seam > 0.0 {
        col = scale(col, 0.45 + 0.55 * smoothstep(0.0, 1.6, seam));
    } else if seam > -0.6 {
        col = scale(col, 1.4);
    }
    col = scale(
        col,
        rivet(off(s * 16.0) * w / 16.0 / 0.6, (t - 0.49) * h / 0.6),
    );
    // Rivets round the crown and the rim.
    for row in [0.07, 0.94] {
        col = scale(
            col,
            rivet(off(s * 20.0) * w / 20.0 / 0.55, (t - row) * h / 0.55),
        );
    }
    // Breaths, in rows either side of the face.
    if (0.62..0.88).contains(&t) && (3.0..11.0).contains(&dx.abs()) {
        let (bx, by) = (off(dx.abs() / 2.0) * 2.0, off((t - 0.62) * 11.5) * h / 11.5);
        let d = bx.hypot(by);
        if d < 0.62 {
            return scale(SOOT, 0.8);
        }
        col = scale(col, 1.0 + 0.4 * (1.0 - smoothstep(0.6, 0.95, d)));
    }
    // The cross, laid on in brass, and its shadow.
    let arm = (dy.abs() - 1.9).max(dx.abs() - 14.0);
    let post = dx.abs() - 1.7;
    let d = arm.min(post);
    if d < 0.0 {
        // The eyes, cut through its arms.
        if dy.abs() < 0.85 && (2.6..11.5).contains(&dx.abs()) {
            return scale(SOOT, 0.6);
        }
        let edge = 1.0 - smoothstep(0.0, 0.6, -d);
        let lit = if dx + dy < 0.0 { 0.35 } else { -0.35 };
        let mut k = 1.1 + lit * edge;
        k *= rivet(dx / 0.7, off(t * 5.0) * h / 5.0 / 0.7);
        return scale(brass(x, y, 1262), k);
    }
    scale(col, 1.0 - 0.45 * (1.0 - smoothstep(0.0, 1.2, d)))
}

fn breast(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let mut col = plate(x, y, 1271);
    let c = s - 0.5;
    // The keel: light runs off one side of it and leaves the other.
    let mut k = 1.0 - 1.1 * c * (1.0 - smoothstep(0.0, 0.5, c.abs()));
    k += 0.45 * (1.0 - smoothstep(0.0, 0.03, (c + 0.01).abs()));
    // An etched band below the neck, and two down from it.
    let sweep = 0.16 + 0.5 * c * c;
    let band = (t - sweep).abs();
    let down = (c.abs() - 0.2 - 0.12 * t).abs();
    for (d, w) in [(band, 0.045), (down.max(sweep - t), 0.03)] {
        let line = 1.0 - smoothstep(0.004, 0.018, (d - w).abs());
        k *= 1.0 - 0.5 * line;
        if d < w - 0.012 {
            let scroll = (x * 3.1).sin() * (y * 3.1 + 1.7 * (x * 1.6).sin()).sin();
            k *= 0.72 + 0.45 * smoothstep(-0.15, 0.25, scroll);
            col = mix(col, tinted(col, [1.12, 0.92, 0.6]), 0.7);
        }
    }
    let (scratch, _) = strokes(x, y, 12, 1272, 0.5, 0.42, 0.35, (0.8, 0.5));
    k *= 1.0 + 0.3 * scratch;
    k *= 1.0 - 0.3 * smoothstep(0.7, 1.0, t);
    scale(col, k)
}

fn plaque(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let (dx, dy) = ((s - 0.5) * 2.0, (t - 0.5) * 2.0);
    let e = 1.0 - dx.abs().max(dy.abs());
    let mut k = 1.0;
    // A raised border with a sunk field in it.
    if e < 0.2 {
        k *= if dx + dy < 0.0 { 1.3 } else { 0.7 };
        k *= 0.5 + 0.5 * smoothstep(0.0, 0.08, e);
    } else {
        k *= 0.62 + 0.25 * smoothstep(0.2, 0.34, e);
        // Four petals round the boss.
        let a = dy.atan2(dx);
        let r = dx.hypot(dy);
        let petal = 0.62 * (2.0 * a).cos().abs().powf(0.6);
        k *= 1.0 + 0.6 * (1.0 - smoothstep(petal - 0.08, petal, r));
    }
    k *= rivet(dx / 0.3, dy / 0.3);
    scale(brass(x, y, 1281), k)
}

fn fur(_: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let bend = 1.6 * (noise(x, y, 24, 1291) - 0.5);
    let lock = noise2(x + bend, y, 56, 14, 1292);
    let hair = noise2(x + bend, y, 128, 20, 1293);
    let k = 0.35 + 0.8 * lock * (0.6 + 0.8 * hair) + 0.2 * (1.0 - t);
    scale([0.56, 0.45, 0.32], k)
}

fn blazon(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let bend = (t - 0.5) * 1.6 - (0.5 - s) * 1.3;
    let mut col = if bend.abs() < 0.2 {
        [0.6, 0.53, 0.38]
    } else if bend < 0.0 {
        [0.36, 0.09, 0.07]
    } else {
        [0.13, 0.17, 0.24]
    };
    col = scale(
        col,
        0.78 + 0.4 * fbm(x, y, 8, 3, 1301) + 0.25 * grit(x, y, 1302),
    );
    // The paint has gone where the edge is handled, and in flakes.
    let e = s.min(1.0 - s).min(1.8 * t.min(1.0 - t));
    let bare = (0.7 * soil(x, y, 14, 1303)).max(1.0 - smoothstep(0.05, 0.13, e));
    col = mix(col, scale(leather_at(x, y, 1304), 1.2), 0.9 * bare);
    scale(col, 0.55 + 0.45 * smoothstep(0.0, 0.08, e))
}

/// Paints one patch, given the fractions across and down it and the
/// position in units.
type Painter = fn(f32, f32, f32, f32) -> [f32; 3];

const PATCHES: [(Rect, Painter); 22] = [
    (MAIL, mail),
    (QUILT, quilt),
    (STUDDED, studded),
    (LAMES, lames),
    (SPLINTS, splints),
    (PLAID, plaid),
    (LACING, lacing),
    (ORPHREY, orphrey),
    (HEM, hem),
    (RIM, rim),
    (STITCH, stitch),
    (ROPE, rope),
    (FRINGE, fringe),
    (BUCKLE, buckle),
    (WINDING, winding),
    (BUTTONS, buttons),
    (STRAP, strap),
    (GREAT_HELM, great_helm),
    (BREAST, breast),
    (PLAQUE, plaque),
    (FUR, fur),
    (BLAZON, blazon),
];

/// The wardrobe's sheet.
pub fn wardrobe() -> Image {
    paint(plain)
}

/// The plain sheet at (`x`, `y`).
fn plain(x: f32, y: f32) -> [f32; 3] {
    for (r, painter) in PATCHES {
        // A unit's band round each patch takes its edge colours.
        if x >= r.x0 - 1.0 && x <= r.x1 + 1.0 && y >= r.y0 - 1.0 && y <= r.y1 + 1.0 {
            let (cx, cy) = (x.clamp(r.x0, r.x1), y.clamp(r.y0, r.y1));
            return painter((cx - r.x0) / r.width(), (cy - r.y0) / r.height(), cx, cy);
        }
    }
    scale(UMBER, 0.6)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patches_stay_on_the_sheet_and_apart() {
        for (i, (a, _)) in PATCHES.iter().enumerate() {
            assert!(a.x0 >= 1.0 && a.y0 >= 1.0 && a.x1 <= S - 1.0 && a.y1 <= S - 1.0);
            assert!(a.width() >= 6.0 && a.height() >= 6.0);
            for (b, _) in &PATCHES[i + 1..] {
                // At least a two-unit gutter between any two.
                let apart = a.x1 + 2.0 <= b.x0
                    || b.x1 + 2.0 <= a.x0
                    || a.y1 + 2.0 <= b.y0
                    || b.y1 + 2.0 <= a.y0;
                assert!(apart, "{a:?} and {b:?} overlap");
            }
        }
    }

    #[test]
    fn every_patch_is_more_than_a_flat_tint() {
        // The detail is the point of the sheet: each patch has a real
        // spread of light and dark, and none of it is pure black or white.
        let sheet = wardrobe();
        for (i, (r, _)) in PATCHES.iter().enumerate() {
            let mut luma = Vec::new();
            for y in (r.y0 / UNIT) as u32..(r.y1 / UNIT) as u32 {
                for x in (r.x0 / UNIT) as u32..(r.x1 / UNIT) as u32 {
                    let p = sheet.get(x, y);
                    luma.push(
                        0.299 * f32::from(p[0]) + 0.587 * f32::from(p[1]) + 0.114 * f32::from(p[2]),
                    );
                }
            }
            let n = luma.len() as f32;
            let mean = luma.iter().sum::<f32>() / n;
            let spread = (luma.iter().map(|l| (l - mean).powi(2)).sum::<f32>() / n).sqrt();
            assert!(spread > 10.0, "patch {i}: spread {spread}");
            assert!((30.0..170.0).contains(&mean), "patch {i}: mean {mean}");
        }
    }
}
