//! Finishes shared by models. Models project these at a fixed texel
//! density, so all of them tile; V runs down each face.
//!
//! Each is painted like a photograph of the real surface: grit down to the
//! pixel (fibre, pores, pitting, the weave of cloth) under cracks, chips,
//! stains and wear with crisp edges, and slow drifts of tone. Tints across
//! the models assume each finish's overall colour, so each is held to a
//! fixed mean ([`finish`]) and all the character goes into its contrast.
//!
//! The `*_at` painters are shared with the gear sheet, which paints the
//! same timber, iron, steel and leather into its patches.

use std::f32::consts::PI;

use super::*;

// ---------------------------------------------------------------------------
// Helpers for gritty surfaces.

/// Where a point falls in a tiling scatter of points, `n` cells across the
/// texture each holding one point: the stuff of pits, pebbles, facets and
/// cracks.
pub(super) struct Cells {
    /// Distance to the nearest point and to the next nearest, in cells.
    pub(super) f1: f32,
    pub(super) f2: f32,
    /// The nearest point's own number.
    pub(super) id: u32,
    /// From the nearest point to here, in cells.
    pub(super) off: (f32, f32),
}

/// The scatter of [`Cells`] at (`x`, `y`) in texture units: `n` by `n`
/// jittered points, repeating every texture both ways.
pub(super) fn cells(x: f32, y: f32, n: u32, seed: u32) -> Cells {
    let k = n as f32 / S;
    let (gx, gy) = (x * k, y * k);
    let (ix, iy) = (gx.floor() as i32, gy.floor() as i32);
    let mut out = Cells {
        f1: 9.0,
        f2: 9.0,
        id: 0,
        off: (0.0, 0.0),
    };
    for dy in -1..=1 {
        for dx in -1..=1 {
            let (cx, cy) = (ix + dx, iy + dy);
            let wx = cx.rem_euclid(n as i32) as u32;
            let wy = cy.rem_euclid(n as i32) as u32;
            let px = cx as f32 + 0.1 + 0.8 * rand(wx, wy, seed);
            let py = cy as f32 + 0.1 + 0.8 * rand(wx, wy, seed ^ 0x51ed);
            let off = (gx - px, gy - py);
            let d = off.0.hypot(off.1);
            if d < out.f1 {
                out.f2 = out.f1;
                out.f1 = d;
                out.id = hash(wx, wy, seed);
                out.off = off;
            } else if d < out.f2 {
                out.f2 = d;
            }
        }
    }
    out
}

/// Fine grit in -0.5..0.5, down to the single pixel: the grain of a
/// photographed surface. Tiles.
pub(super) fn grit(x: f32, y: f32, seed: u32) -> f32 {
    0.45 * noise(x, y, 256, seed)
        + 0.35 * noise(x, y, 128, seed ^ 0x11)
        + 0.2 * noise(x, y, 64, seed ^ 0x22)
        - 0.5
}

/// 1 on the line where `v` crosses 0.5, falling to 0 between `w0` and `w1`
/// either side: a crack or crease drawn along a contour of some noise.
pub(super) fn contour(v: f32, w0: f32, w1: f32) -> f32 {
    1.0 - smoothstep(w0, w1, (v - 0.5).abs())
}

/// Short, thin, nearly straight strokes: cracks, creases and scratches.
/// Each cell of an `n`-wide scatter holds one with chance `chance`,
/// reaching `len` of a cell either side of its point (at most 0.45), `width`
/// units wide, at an angle within `spread` either way of `angle`. Gives how
/// much of a stroke is here (0..1) and which stroke it is.
#[allow(clippy::too_many_arguments)]
pub(super) fn strokes(
    x: f32,
    y: f32,
    n: u32,
    seed: u32,
    chance: f32,
    len: f32,
    width: f32,
    (angle, spread): (f32, f32),
) -> (f32, u32) {
    let c = cells(x, y, n, seed);
    if rand(c.id, 0, seed) >= chance {
        return (0.0, c.id);
    }
    let a = angle + spread * (2.0 * rand(c.id, 1, seed) - 1.0);
    let (dx, dy) = (a.cos(), a.sin());
    let along = c.off.0 * dx + c.off.1 * dy;
    // A slight bend, and tapering to nothing at both ends.
    let bend = 0.15 * (rand(c.id, 2, seed) - 0.5) * along * along;
    let side = (c.off.1 * dx - c.off.0 * dy + bend) * S / n as f32;
    let reach = len * (0.6 + 0.4 * rand(c.id, 3, seed));
    let taper = 1.0 - (along / reach).powi(2);
    let w = width * taper.max(0.0);
    let line = (1.0 - smoothstep(w * 0.35, w.max(1e-3), side.abs())) * smoothstep(0.0, 0.2, taper);
    (line, c.id)
}

/// A patchy mask, 0..1: where slow fractal noise of `f` cells passes
/// `level`, its edge decided by fine noise rather than blurred, so a
/// stain has a ragged, speckled margin and no clean soft outline.
pub(super) fn patches(x: f32, y: f32, f: u32, level: f32, seed: u32) -> f32 {
    let coarse = fbm(x, y, f, 3, seed);
    let fine = 0.5 * noise(x, y, 64, seed ^ 1) + 0.5 * noise(x, y, 128, seed ^ 2);
    smoothstep(level - 0.012, level + 0.012, coarse + 0.24 * (fine - 0.5))
}

/// A texture painted by `colour` (see [`paint`]) and then scaled, channel
/// by channel, so that its mean colour is `mean` (0..255 sRGB): the tints
/// on every model assume a finish's overall colour, whatever its detail.
fn finish(mean: [f32; 3], colour: impl Fn(f32, f32) -> [f32; 3]) -> Image {
    let n = (SIZE * SIZE) as usize;
    let mut px: Vec<[f32; 3]> = Vec::with_capacity(n);
    for py in 0..SIZE {
        for pxx in 0..SIZE {
            px.push(colour(pxx as f32 * UNIT, py as f32 * UNIT));
        }
    }
    // Clamping bites a little, so settle on the scale in a few passes.
    let mut k = [1.0f32; 3];
    for _ in 0..4 {
        for c in 0..3 {
            let got: f32 = px
                .iter()
                .map(|p| (p[c] * k[c]).clamp(0.0, 1.0) * 255.0)
                .sum::<f32>()
                / n as f32;
            k[c] *= mean[c] / got.max(1e-3);
        }
    }
    let mut i = 0;
    Image::from_fn(SIZE, SIZE, |_, _| {
        let p = px[i];
        i += 1;
        pixel([p[0] * k[0], p[1] * k[1], p[2] * k[2]])
    })
}

// ---------------------------------------------------------------------------
// The surfaces, as painters shared with the gear sheet.

/// How weather, or care, has left a piece of timber: how strongly each
/// thing that shows in its surface does ([`timber_by`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Timber {
    /// How dark the late wood of each year is over the early.
    pub(super) late: f32,
    /// Fine grit, and open pores.
    pub(super) grit: f32,
    pub(super) pore: f32,
    /// How dark the splits are, how pale their lips, from where to where
    /// along slow noise the wood has opened, and their half widths, as
    /// [`contour`] takes them.
    pub(super) split: f32,
    pub(super) lip: f32,
    pub(super) open: (f32, f32),
    pub(super) width: (f32, f32),
    /// How silver it has weathered, and how black with grime.
    pub(super) grey: f32,
    pub(super) grime: f32,
}

impl Timber {
    /// Left out for years, as the dungeon's own woodwork has been.
    const WEATHERED: Timber = Timber {
        late: 0.92,
        grit: 0.45,
        pore: 0.45,
        split: 0.7,
        lip: 0.18,
        open: (0.52, 0.7),
        width: (0.008, 0.03),
        grey: 0.5,
        grime: 0.45,
    };
}

/// Rough timber at (`a` along the grain, `b` across it), in texture units,
/// on board `id`. `across` is the distance from the board's middle line,
/// signed, and `half` the board's half width: knots and the sweep of the
/// growth rings are laid out within the board. Grey weathering, dark late
/// wood, fibre, open pores, splits running with the grain, knots with the
/// rings swirling round them. Mean about the wood finish's.
pub(super) fn timber_at(a: f32, b: f32, across: f32, half: f32, id: u32, seed: u32) -> [f32; 3] {
    timber_by(a, b, across, half, id, seed, &Timber::WEATHERED).0
}

/// [`timber_at`] in the state `how` says, and how sound its surface is
/// here, 0 to 1: nothing in a split, a pore or grime, for what takes oil.
pub(super) fn timber_by(
    a: f32,
    b: f32,
    across: f32,
    half: f32,
    id: u32,
    seed: u32,
    how: &Timber,
) -> ([f32; 3], f32) {
    let s = hash(id, seed, 0x6a1e);
    let g = grit(a, b, s);

    // Knots: one or two in most boards. The rings bulge round each, so
    // their contours close into loops about it.
    let mut swirl = 0.0;
    let mut knot = 9.0f32;
    for k in 0..2 {
        if rand(id, 20 + k, seed) < 0.4 {
            continue;
        }
        let ka = rand(id, 30 + k, seed) * S;
        let kb = (rand(id, 40 + k, seed) - 0.5) * half * 1.1;
        let size = 1.6 + 2.2 * rand(id, 50 + k, seed);
        let da = wrap_delta(a, ka) / (size * 1.7);
        let db = (across - kb) / size;
        let r = da.hypot(db);
        swirl += 2.2 * size * (-0.45 * r * r).exp();
        knot = knot.min(r);
    }

    // Growth rings: contours of a field rising across the board, swept
    // into long arches by slow noise along it. Each year's wood darkens
    // to a hard late line, then starts pale again.
    let sweep = 16.0 * (fbm2(a, b, 2, 1, 3, s) - 0.5) + 3.0 * (noise2(a, b, 6, 3, s ^ 1) - 0.5);
    let spacing = 3.2 + 2.2 * rand(id, 3, seed);
    let f = (across + sweep + swirl) / spacing;
    let r = f - f.floor();
    let late = smoothstep(0.35, 0.92, r).powi(2) * (1.0 - smoothstep(0.92, 1.0, r));

    // Fibre and open pores, both drawn out along the grain.
    let fibre = 0.55 * noise2(a, b, 5, 150, s ^ 2) + 0.45 * noise2(a, b, 9, 256, s ^ 3);
    let pore = smoothstep(0.7, 0.86, noise2(a, b, 44, 230, s ^ 4));

    // Splits running with the grain, broken into lengths, each with a
    // pale lip on one side where the fibres lift.
    let c = noise2(a, b + 4.0 * (noise2(a, b, 4, 2, s ^ 5) - 0.5), 2, 26, s ^ 6);
    let open = smoothstep(how.open.0, how.open.1, noise2(a, b, 5, 3, s ^ 7));
    let split = contour(c, how.width.0, how.width.1) * open;
    let lip = smoothstep(0.03, 0.045, c - 0.5) * (1.0 - smoothstep(0.045, 0.08, c - 0.5)) * open;

    // Weathering: wood exposed for years goes silver-grey; damp and old
    // grime leave dark patches with ragged edges.
    let grey = smoothstep(0.45, 0.68, fbm2(a, b, 3, 4, 4, s ^ 8) + 0.2 * g);
    let grime = smoothstep(0.6, 0.65, fbm2(a, b, 6, 8, 4, s ^ 9) + 0.25 * g);

    let tone = rand(id, 1, seed);
    let early = mix(BARK, OCHRE, 0.2 + 0.3 * tone);
    let dark = mix(UMBER, SOOT, 0.35);
    let mut col = mix(early, dark, how.late * late);
    col = mix(
        col,
        mix(scale(ASH, 0.78), dark, 0.6 * late),
        how.grey * grey,
    );
    let mut k = 0.95 + 0.65 * (fibre - 0.5) + how.grit * g;
    k *= 1.0 - how.pore * pore;
    k *= 1.0 - how.split * split;
    k += how.lip * lip;

    // The knot: a dark, tight core ringed by its own growth and a check
    // where it shrank from the board.
    if knot < 1.6 {
        let inside = 1.0 - smoothstep(0.75, 1.0, knot);
        let rings = 0.5 + 0.5 * (knot * 15.0).cos();
        col = mix(col, mix(UMBER, SOOT, 0.3 + 0.3 * rings), 0.85 * inside);
        k *= 1.0 - 0.6 * contour(0.5 + (knot - 1.0) * 0.5, 0.02, 0.06);
    }
    col = mix(col, SOOT, how.grime * grime);
    let sound = (1.0 - 0.7 * pore) * (1.0 - split) * (1.0 - grime.min(2.0 * how.grime));
    (scale(col, k), sound)
}

/// Dark, dull iron at (`x`, `y`): a dark neutral grey leaning brown,
/// hammered into facets and pitted, with rust as a fine dull red-brown
/// speckle and thin lines along the facets' edges, heaviest in the pits
/// and low points; a few dull scratches. Mean about the iron finish's.
pub(super) fn iron_at(x: f32, y: f32, seed: u32) -> [f32; 3] {
    const METAL: [f32; 3] = [0.255, 0.24, 0.222];
    const RUST: [f32; 3] = [0.3, 0.165, 0.105];
    const SCALE: [f32; 3] = [0.16, 0.105, 0.08];
    let g = grit(x, y, seed);

    // Hammered facets, each tilted its own way, with a faint ridge where
    // two meet; the side tilted away is a low point.
    let f = cells(x, y, 9, seed ^ 1);
    let tilt = rand(f.id, 0, seed) * TAU;
    let lean = 0.24 * (f.off.0 * tilt.cos() + f.off.1 * tilt.sin());
    let ridge = 1.0 - smoothstep(0.0, 0.06, f.f2 - f.f1);
    let mut k = 0.98 + 0.1 * (rand(f.id, 1, seed) - 0.5) + lean + 0.06 * ridge;
    k *= 0.82 + 0.36 * fbm(x, y, 3, 3, seed ^ 2);

    // Pits: some cells of a fine scatter hold one, its far rim catching
    // the light.
    let p = cells(x, y, 40, seed ^ 3);
    let size = 0.12 + 0.22 * rand(p.id, 1, seed);
    let holed = if rand(p.id, 2, seed) < 0.5 { 1.0 } else { 0.0 };
    let pit = holed * (1.0 - smoothstep(size * 0.55, size, p.f1));
    let towards = (0.6 * p.off.0 + 0.8 * p.off.1) / p.f1.max(1e-3);
    let rim = holed
        * smoothstep(size * 0.7, size, p.f1)
        * (1.0 - smoothstep(size, size * 1.5, p.f1))
        * towards.max(0.0);
    k *= 1.0 - 0.55 * pit;
    k += 0.14 * rim;
    k *= 1.0 - 0.3 * smoothstep(0.74, 0.9, noise(x, y, 128, seed ^ 4));
    k += 0.34 * g;
    let mut col = scale(METAL, k);

    // Rust: a fine speckle, densest in pits, on the low side of facets
    // and where the iron has lain damp; thin broken lines along the
    // facets' edges.
    let low = (-lean * 4.0).clamp(0.0, 1.0);
    let damp = fbm(x, y, 4, 3, seed ^ 5);
    let density = (0.08 + 0.35 * low + 0.5 * smoothstep(0.5, 0.7, damp)).min(0.85);
    let fine = 0.6 * noise(x, y, 128, seed ^ 6) + 0.4 * noise(x, y, 256, seed ^ 7);
    let speck = smoothstep(1.0 - density - 0.03, 1.0 - density + 0.03, fine);
    let seam = ridge * smoothstep(0.45, 0.55, noise(x, y, 48, seed ^ 8));
    let rust = speck.max(0.9 * pit).max(0.6 * seam);
    let tone = noise(x, y, 96, seed ^ 9);
    col = mix(
        col,
        scale(mix(RUST, SCALE, tone), 0.8 + 0.4 * g),
        0.75 * rust,
    );

    // A few dull scratches back to the metal.
    let (scratch, _) = strokes(x, y, 7, seed ^ 10, 0.25, 0.4, 0.35, (0.0, PI));
    mix(col, scale(ASH, 0.6), 0.35 * scratch * (1.0 - rust))
}

/// Grey steel at (`x`, `y`): ground in fine streaks along U, a soft sheen,
/// a few scratches light and dark, specks of corrosion and faint tarnish
/// whose edges the grit breaks up. Mean about the steel finish's.
pub(super) fn steel_at(x: f32, y: f32, seed: u32) -> [f32; 3] {
    const STEEL: [f32; 3] = [0.5, 0.51, 0.53];
    const TARNISH: [f32; 3] = [0.43, 0.42, 0.4];
    const SPECK: [f32; 3] = [0.3, 0.22, 0.17];
    let g = grit(x, y, seed);
    let ground = 0.6 * noise2(x, y, 3, 220, seed ^ 1) + 0.4 * noise2(x, y, 7, 128, seed ^ 2);
    let sheen = fbm(x, y, 2, 3, seed ^ 3);
    let mut k = (0.94 + 0.22 * (ground - 0.5)) * (0.86 + 0.28 * sheen) + 0.14 * g;
    for (n, salt, w) in [(9u32, 4u32, 0.3f32), (15, 5, 0.22)] {
        let (line, id) = strokes(x, y, n, seed ^ salt, 0.45, 0.42, w, (0.0, PI));
        k += if rand(id, 5, seed) < 0.6 { 0.14 } else { -0.12 } * line;
    }
    let t = patches(x, y, 4, 0.58, seed ^ 7);
    let col = scale(mix(STEEL, TARNISH, 0.3 * t), k);
    let p = cells(x, y, 44, seed ^ 8);
    let speck =
        if rand(p.id, 1, seed) < 0.25 { 1.0 } else { 0.0 } * (1.0 - smoothstep(0.08, 0.2, p.f1));
    mix(col, SPECK, 0.5 * speck)
}

/// Dark worn hide at (`x`, `y`): a pebbled grain with dark valleys, short
/// sparse creases, and faint dry scuffs and oily stains broken up by the
/// grain. Mean about the leather finish's.
pub(super) fn leather_at(x: f32, y: f32, seed: u32) -> [f32; 3] {
    let g = grit(x, y, seed);
    let mut col = mix(UMBER, BARK, 0.35 + 0.35 * fbm(x, y, 3, 3, seed ^ 1));
    // Pebbles, lit from the upper left, with dark creased valleys.
    let c = cells(x, y, 46, seed ^ 2);
    let valley = 1.0 - smoothstep(0.0, 0.14, c.f2 - c.f1);
    let dome = -0.14 * (0.6 * c.off.0 + 0.8 * c.off.1);
    let mut k = 1.0 - 0.3 * valley + dome + 0.22 * g;
    // Creases: short and sparse, mostly across the hide.
    let (crease, _) = strokes(x, y, 10, seed ^ 3, 0.45, 0.42, 0.5, (0.3, 0.6));
    k *= 1.0 - 0.35 * crease;
    // Scuffs and stains, faint.
    let scuff = patches(x, y, 5, 0.6, seed ^ 8);
    col = mix(col, scale(OCHRE, 0.72), 0.18 * scuff);
    k += 0.04 * scuff;
    k *= 1.0 - 0.12 * patches(x, y, 6, 0.62, seed ^ 9);
    scale(col, k)
}

// ---------------------------------------------------------------------------
// The finishes.

/// Old bone: tan with faint ochre and brown stains broken up by the
/// grain, fine fibres running down it, sparse pores and a few short
/// hairline cracks along the fibre. Never white.
pub fn bone() -> Image {
    finish([165.9, 152.2, 119.5], |x, y| {
        let g = grit(x, y, 78);
        let mut col = mix(BONE, OCHRE, 0.12 + 0.18 * fbm(x, y, 3, 3, 71));
        col = mix(col, OCHRE, 0.22 * patches(x, y, 4, 0.56, 70));
        col = mix(col, BARK, 0.18 * patches(x, y, 5, 0.62, 72));
        // Fibres running down the bone (along V).
        let fibres = 0.7 * noise2(x, y, 96, 6, 73) + 0.3 * noise2(x, y, 192, 12, 79);
        let mut k = 0.92 + 0.24 * (fibres - 0.5) + 0.2 * g;
        // Pores.
        let p = cells(x, y, 38, 74);
        let open = if rand(p.id, 0, 74) < 0.22 { 1.0 } else { 0.0 };
        let pore = open * (1.0 - smoothstep(0.06, 0.16, p.f1));
        k *= 1.0 - 0.3 * pore;
        col = mix(col, BARK, 0.4 * pore);
        // Hairline cracks: short, sparse, running with the fibre.
        let (crack, _) = strokes(x, y, 8, 76, 0.35, 0.44, 0.4, (PI / 2.0, 0.3));
        k *= 1.0 - 0.4 * crack;
        col = mix(col, UMBER, 0.3 * crack);
        scale(col, k)
    })
}

/// Pale, near-neutral skin, faintly mottled, with pores, short fine
/// wrinkles and faint old stains broken up by the grain. Near grey so each
/// creature's tint decides its colour; nothing in it runs in bands, so
/// thin limbs come out mottled.
pub fn flesh() -> Image {
    const SKIN: [f32; 3] = [0.66, 0.655, 0.625];
    const BRUISE: [f32; 3] = [0.50, 0.47, 0.49];
    const SALLOW: [f32; 3] = [0.65, 0.62, 0.54];
    const STAIN: [f32; 3] = [0.40, 0.31, 0.29];
    finish([158.3, 155.1, 148.3], |x, y| {
        let g = grit(x, y, 88);
        let mut col = mix(SKIN, SALLOW, 0.3 * fbm(x, y, 3, 3, 82));
        col = mix(col, BRUISE, 0.25 * patches(x, y, 6, 0.57, 81));
        col = mix(col, STAIN, 0.22 * patches(x, y, 7, 0.63, 87));
        let mut k = 0.92 + 0.2 * (fbm(x, y, 16, 2, 83) - 0.5) + 0.16 * g;
        // Pores.
        let p = cells(x, y, 60, 89);
        let pore =
            if rand(p.id, 0, 89) < 0.45 { 1.0 } else { 0.0 } * (1.0 - smoothstep(0.08, 0.2, p.f1));
        k *= 1.0 - 0.22 * pore;
        // Fine wrinkles: short, sparse and roughly level.
        let (wrinkle, _) = strokes(x, y, 14, 91, 0.4, 0.42, 0.35, (0.0, 0.35));
        k *= 1.0 - 0.2 * wrinkle;
        scale(col, k)
    })
}

/// The iron and steel finishes' mean colours. Iron is a dark neutral grey
/// leaning brown; steel a mid grey, a little cool.
const IRON_MEAN: [f32; 3] = [61.0, 57.0, 52.0];
const STEEL_MEAN: [f32; 3] = [122.0, 124.0, 128.0];

/// Dark, dull iron: hammered, pitted, scratched and rusty (see
/// [`iron_at`]). No direction to it, so it never bands.
pub fn iron() -> Image {
    finish(IRON_MEAN, |x, y| iron_at(x, y, 90))
}

/// Coarse woven cloth: a plain weave of uneven, slubbed threads, soft
/// folds, threadbare patches and stains. Near grey so a tint sets its
/// colour.
pub fn cloth() -> Image {
    const WEAVE: [f32; 3] = [0.62, 0.60, 0.58];
    const STAIN: [f32; 3] = [0.48, 0.45, 0.41];
    // Threads each way across the texture.
    const THREADS: u32 = 48;
    finish([131.2, 126.9, 122.5], |x, y| {
        let g = grit(x, y, 108);
        let pitch = S / THREADS as f32;
        // Half a thread in, so the wrap falls mid-thread.
        let (u, v) = (x / pitch + 0.5, y / pitch + 0.5);
        let (i, j) = (u.floor(), v.floor());
        let (fu, fv) = (u - i, v - j);
        let (iu, jv) = (i as u32 % THREADS, j as u32 % THREADS);
        // Plain weave: the warp (running down) over the weft, then under.
        let warp_up = (iu + jv) % 2 == 0;
        let (across, along, thread) = if warp_up {
            (fu, fv, iu)
        } else {
            (fv, fu, jv + 100)
        };
        let round = (across * PI).sin().powf(0.7);
        let arch = 0.7 + 0.3 * (along * PI).sin();
        // Each thread its own shade, slubbed along its length.
        let tone = 0.85 + 0.3 * rand(thread, 0, 109);
        let slub = if warp_up {
            noise2(x, y, 48, 6, 110 + iu)
        } else {
            noise2(x, y, 6, 48, 110 + jv)
        };
        let mut k = (0.74 + 0.26 * round * arch) * tone * (0.86 + 0.28 * slub) + 0.16 * g;
        // Soft folds and creases.
        k *= 0.8 + 0.4 * fbm(x, y, 3, 3, 101);
        let (crease, _) = strokes(x, y, 8, 102, 0.4, 0.44, 0.6, (PI / 2.0, 0.25));
        k *= 1.0 - 0.25 * crease;
        // Threadbare patches, darker where the weave has opened.
        let bare = smoothstep(0.62, 0.72, fbm(x, y, 6, 4, 104) + 0.1 * g);
        k *= 1.0 - 0.3 * bare * (1.0 - round);
        let stain = patches(x, y, 4, 0.6, 105);
        scale(mix(WEAVE, STAIN, 0.4 * stain), k)
    })
}

/// Rough weathered timber in two boards running along U: real grain,
/// splits, knots, grey weather and grime (see [`timber_at`]), the seam
/// between the boards a dark irregular crack.
pub fn wood() -> Image {
    const BOARD: f32 = S / 2.0;
    finish([75.0, 59.3, 41.9], |x, y| {
        // The seam wanders a little along the board.
        let wobble = 1.4 * (fbm2(x, 0.0, 3, 1, 2, 113) - 0.5);
        let b = (y - wobble).rem_euclid(S);
        let board = (b / BOARD).floor();
        let across = b - board * BOARD - BOARD / 2.0;
        let col = timber_at(x, y, across, BOARD / 2.0, board as u32, 112);
        // Worn, rounded edges: a pale lip on the upper edge, shade on the
        // lower, and between boards a dark gap with ragged edges.
        let edge = BOARD / 2.0 - across.abs();
        let gap = 0.5 + 0.8 * noise(x, y, 40, 114);
        let seam = 1.0 - smoothstep(gap, gap + 0.7, edge);
        let lip = 1.0 - smoothstep(gap + 0.5, gap + 3.0, edge);
        let k = if across < 0.0 {
            1.0 + 0.15 * lip
        } else {
            1.0 - 0.25 * lip
        };
        mix(scale(col, k), SOOT, 0.92 * seam)
    })
}

/// Grey steel with a soft sheen (see [`steel_at`]); no mirror highlights
/// and no banding, since dark tints (the Lord's plate) make any stripes
/// stand out.
pub fn steel() -> Image {
    finish(STEEL_MEAN, |x, y| steel_at(x, y, 120))
}

/// Dark worn hide (see [`leather_at`]).
pub fn leather() -> Image {
    finish([72.1, 56.0, 39.9], |x, y| leather_at(x, y, 130))
}

/// Near-white with the faintest smooth variation: for parts that are all
/// tint.
pub fn plain() -> Image {
    paint(|x, y| {
        let k = 0.94 + 0.06 * fbm(x, y, 4, 2, 141);
        [k, k, k]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Mean colour, spread of brightness, and the mean step in brightness
    /// between neighbouring pixels: how much grit there is.
    pub(crate) fn stats(img: &Image) -> ([f32; 3], f32, f32) {
        let n = img.pixels.len() as f32;
        let mut mean = [0.0f32; 3];
        for p in &img.pixels {
            for c in 0..3 {
                mean[c] += f32::from(p[c]) / n;
            }
        }
        let luma: Vec<f32> = img
            .pixels
            .iter()
            .map(|p| 0.299 * f32::from(p[0]) + 0.587 * f32::from(p[1]) + 0.114 * f32::from(p[2]))
            .collect();
        let m = luma.iter().sum::<f32>() / n;
        let spread = (luma.iter().map(|l| (l - m).powi(2)).sum::<f32>() / n).sqrt();
        let w = img.width as usize;
        let mut step = 0.0;
        for row in luma.chunks(w) {
            for pair in row.windows(2) {
                step += (pair[0] - pair[1]).abs();
            }
        }
        (mean, spread, step / (n - img.height as f32))
    }

    #[test]
    fn finishes_keep_their_colour_and_gain_grit() {
        // The mean colour each finish had before it was repainted (every
        // tint on the models assumes it), and the least spread of
        // brightness and grit each must now have. Before: wood had a
        // spread of 16 and a step of 0.24, iron 7 and 0.7, steel 7 and
        // 0.35.
        for (name, img, mean, spread, step) in [
            ("bone", bone(), [165.9, 152.2, 119.5], 12.0, 4.0),
            ("flesh", flesh(), [158.3, 155.1, 148.3], 9.0, 3.0),
            ("iron", iron(), IRON_MEAN, 10.0, 4.0),
            ("cloth", cloth(), [131.2, 126.9, 122.5], 15.0, 6.0),
            ("wood", wood(), [75.0, 59.3, 41.9], 20.0, 4.0),
            ("steel", steel(), STEEL_MEAN, 8.0, 3.5),
            ("leather", leather(), [72.1, 56.0, 39.9], 7.0, 3.0),
        ] {
            let (got, s, g) = stats(&img);
            println!("{name}: mean {got:?} spread {s:.1} step {g:.2}");
            for c in 0..3 {
                assert!(
                    (got[c] - mean[c]).abs() < 2.0,
                    "{name}: mean {got:?}, want {mean:?}"
                );
            }
            assert!(s >= spread, "{name}: spread {s}");
            assert!(g >= step, "{name}: grit {g}");
        }
    }

    #[test]
    fn cells_and_grit_repeat_every_texture() {
        for i in 0..100u32 {
            let x = rand(i, 0, 5) * S;
            let y = rand(i, 1, 5) * S;
            let (a, b) = (cells(x, y, 9, 3), cells(x + S, y - S, 9, 3));
            assert_eq!(a.id, b.id);
            assert!((a.f1 - b.f1).abs() < 1e-3 && (a.f2 - b.f2).abs() < 1e-3);
            assert!(a.f1 <= a.f2);
            assert!((grit(x, y, 7) - grit(x + S, y + S, 7)).abs() < 1e-4);
        }
    }
}
