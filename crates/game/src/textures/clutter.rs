//! The clutter sheet: one picture for what gathers in the dungeon (the
//! cobwebs, the dust, the urn and its shards), cut into patches that the
//! models in `models::clutter` lay over their parts. Keep each patch's
//! [`Rect`](super::Rect) here, beside the painter, as the gear sheet does.
//!
//! This is a layer whose alpha matters (the far trees' crown is the
//! other): where it is low, the renderer draws nothing, which is how a
//! cobweb is seen through. The webs live in the top of the sheet, above
//! [`WEB_ZONE`], on a see-through ground; everything below it is opaque,
//! so a mip level never smears a
//! web's holes into the clay or the clay's solid into a web. Under every
//! hole lies the web's own grey, so filtering never darkens a strand's
//! edge.
//!
//! Patches are painted in their own fractions: `s` across (0 at the left)
//! and `t` down (0 at the top), and each paints a band a unit wide round
//! itself with its edge colours.

use std::f32::consts::PI;

use engine::Image;

use super::materials::{cells, grit, patches, strokes};
use super::*;

// ---------------------------------------------------------------------------
// The patches.

/// A web spun out of a corner, unrolled: `s` across the fan from one wall
/// (0) to the other (1), `t` out from the hub (0) to the torn hem (1).
/// The radial strands run straight down the patch, with a heavier anchor
/// thread down each side; the ladder strands run across it, sagging
/// towards the hub between the radials. Laid on a fan with `s` as its
/// angle and `t` as its radius, it draws a spider's web: dusty knots where
/// strands cross, a felt of dust about the hub, torn holes, and a ragged
/// hem with loose threads hanging past it.
pub const WEB: Rect = Rect::new(2.0, 2.0, 62.0, 62.0);
/// A web strung along a wall under the ceiling: `s` along the wall, `t`
/// from the ceiling (0), where a heavy thread holds it, down to its torn
/// hem (1). Threads drop from the ceiling and are crossed every which way.
pub const WEB_CURTAIN: Rect = Rect::new(66.0, 2.0, 126.0, 34.0);
/// A tatter of web hanging free: `s` across, `t` down from where it hangs
/// (0) to its frayed end (1). A few threads twisted together at the top,
/// splaying apart and fraying lower down.
pub const WEB_TATTER: Rect = Rect::new(66.0, 38.0, 76.0, 62.0);
/// The webs' part of the sheet: everything above this many units down.
/// The ground there is see-through; below it, the sheet is opaque.
pub const WEB_ZONE: f32 = 66.0;

/// An urn's clay, to wrap all the way round it with its front in the
/// middle, `t` from the lip (0) down to the foot (1) by height. A dull
/// glaze over the upper body running down in drips, the painted band of
/// [`CLAY_BAND`] round the shoulder, long cracks down from the lip, crazing
/// in the glaze, and grime gathered at the foot. Its left and right edges
/// meet round the back.
pub const CLAY: Rect = Rect::new(2.0, 70.0, 64.0, 104.0);
/// The painted band round the urn's shoulder, as `t` of [`CLAY`] from its
/// top to its bottom.
pub const CLAY_BAND: (f32, f32) = (0.27, 0.36);
/// How tall the urn is, in tiles: [`CLAY`] runs from its foot to its lip.
pub const URN_HEIGHT: f32 = 0.36;
/// The urn's inside: dark clay in the rings the wheel left, sooted.
pub const CLAY_INSIDE: Rect = Rect::new(2.0, 108.0, 34.0, 126.0);
/// A fresh break through the urn's wall, `t` across it from the outer
/// face (0) to the inner (1): pale clay with a grey core and grains of
/// grog.
pub const CLAY_BREAK: Rect = Rect::new(38.0, 108.0, 52.0, 126.0);
/// A drift of dust against a wall, `s` along the wall and `t` out from it
/// (0) to the drift's edge (1): pale powder and fluff, crumbs of mortar
/// and grit, straws, a dark crease against the wall, thinning out and
/// darkening into the floor at its edge.
pub const DUST: Rect = Rect::new(68.0, 70.0, 126.0, 92.0);

// ---------------------------------------------------------------------------
// Colours.

/// Old web: grey with dust, never white.
const WEB_GREY: [f32; 3] = [0.5, 0.48, 0.43];
/// Dust caught in a web's knots and felt: browner and darker.
const WEB_DUST: [f32; 3] = [0.36, 0.32, 0.26];
/// Dull terracotta, the urn's unglazed clay.
const TERRACOTTA: [f32; 3] = [0.46, 0.33, 0.22];
/// The urn's glaze: a dull olive brown.
const GLAZE: [f32; 3] = [0.3, 0.25, 0.165];
/// The dark slip its band is painted in, and the ochre of its pattern.
const SLIP: [f32; 3] = [0.16, 0.115, 0.085];
const MOTIF: [f32; 3] = [0.56, 0.44, 0.27];
/// Grime and old dirt, dark and grey-brown.
const GRIME: [f32; 3] = [0.19, 0.165, 0.135];
/// The dust's powder, and the dark of the floor it thins into.
const POWDER: [f32; 3] = [0.37, 0.35, 0.31];
const FLOOR_DARK: [f32; 3] = [0.15, 0.135, 0.115];

// ---------------------------------------------------------------------------
// Painting helpers.

/// A texture painted by `colour`, as [`paint`] does, which also gives each
/// pixel's alpha (0 see-through to 1 solid).
pub(super) fn paint_alpha(colour: impl Fn(f32, f32) -> ([f32; 3], f32)) -> Image {
    Image::from_fn(SIZE, SIZE, |px, py| {
        let (c, a) = colour(px as f32 * UNIT, py as f32 * UNIT);
        let mut p = pixel(c);
        p[3] = (a.clamp(0.0, 1.0) * 255.0).round() as u8;
        p
    })
}

/// How solid a strand of half width `half` is at distance `d` from its
/// middle (both in texture units): solid inside, see-through outside, with
/// a soft edge about a pixel wide, so the cutout follows a smooth line
/// when the picture is magnified.
fn strand(d: f32, half: f32) -> f32 {
    1.0 - smoothstep(half - 0.3, half + 0.3, d)
}

/// A slow wobble in -1..1, along `v`, for thread `k`.
fn wobble(k: u32, v: f32, f: u32, seed: u32) -> f32 {
    2.0 * noise(k as f32 * 13.0, v, f, seed) - 1.0
}

/// The web's own colour at (`x`, `y`): grey, here and there dustier.
fn web_colour(x: f32, y: f32, seed: u32) -> [f32; 3] {
    let g = grit(x, y, seed);
    let dusty = fbm(x, y, 6, 3, seed ^ 0x33);
    scale(mix(WEB_GREY, WEB_DUST, 0.45 * dusty), 1.0 + 0.3 * g)
}

/// The dusty felt an old web gathers, at (`x`, `y`): its colour, mottled.
fn felt_colour(x: f32, y: f32, seed: u32) -> [f32; 3] {
    let g = grit(x, y, seed ^ 0x44);
    let clot = patches(x, y, 7, 0.55, seed ^ 0x45);
    let c = mix(mix(WEB_GREY, WEB_DUST, 0.35), WEB_DUST, 0.6 * clot);
    scale(c, 0.9 + 0.4 * g)
}

// ---------------------------------------------------------------------------
// The webs.

/// The interior radial strands of [`WEB`], between its two anchors.
const RADIALS: u32 = 9;

/// The fan web (see [`WEB`]).
fn web(s: f32, t: f32, x: f32, y: f32) -> ([f32; 3], f32) {
    const SEED: u32 = 400;
    let (w, h) = (WEB.width(), WEB.height());
    // The hem, torn raggedly across the fan.
    let hem = 0.8 + 0.22 * (fbm(s * S, 5.0, 6, 3, SEED) - 0.5) + 0.04 * wobble(0, s * S, 40, SEED);

    // Radial strands: an anchor down each side, and the rest spread
    // unevenly between them, each wandering a little. Some are broken
    // short; past the hem they hang loose and drift.
    let mut base = [0.0f32; RADIALS as usize + 2];
    base[0] = 0.025;
    base[RADIALS as usize + 1] = 0.975;
    for k in 1..=RADIALS {
        let jitter = 0.7 * (rand(k, 1, SEED) - 0.5);
        base[k as usize] = 0.04 + 0.92 * (k as f32 - 0.5 + jitter) / RADIALS as f32;
    }
    let mut radial = 0.0f32;
    for (k, &s0) in base.iter().enumerate() {
        let k = k as u32;
        let anchor = k == 0 || k == RADIALS + 1;
        let end = if anchor {
            1.1
        } else if rand(k, 2, SEED) < 0.22 {
            0.35 + 0.4 * rand(k, 3, SEED)
        } else {
            hem + 0.2 * rand(k, 4, SEED)
        };
        if t > end {
            continue;
        }
        let loose = (t - hem).max(0.0) * 0.25 * wobble(k, 7.0, 4, SEED ^ 5);
        let sk = s0 + 0.007 * wobble(k, t * S, 10, SEED ^ 6) + loose;
        let half = if anchor { 0.9 } else { 0.55 };
        // Thinning to a frayed end.
        let half = half * (1.0 - 0.5 * smoothstep(end - 0.12, end, t));
        radial = radial.max(strand((s - sk).abs() * w, half));
    }

    // Big tears, where the ladder and the felt are gone and only radials
    // are left.
    let tear = patches(x, y, 4, 0.72, SEED ^ 7);

    // Ladder strands: rings out from the hub, more widely spaced further
    // out, each sagging towards the hub between two radials. Segments are
    // broken here and there, most of them near the hem.
    let seg = base.iter().rposition(|&b| b <= s).unwrap_or(0);
    let (sa, sb) = if seg + 1 < base.len() {
        (base[seg], base[seg + 1])
    } else {
        (base[seg], 1.0)
    };
    let (sa, sb) = if s < base[0] {
        (0.0, base[0])
    } else {
        (sa, sb)
    };
    let u = ((s - sa) / (sb - sa).max(1e-3)).clamp(0.0, 1.0);
    let mut ladder = 0.0f32;
    let mut knot = 0.0f32;
    let mut tj = 0.055;
    let mut j = 0u32;
    while tj < hem {
        let broken = 0.1 + 0.6 * smoothstep(hem - 0.22, hem, tj);
        let present = rand(j * 31 + seg as u32, 7, SEED) > broken;
        if present {
            let sag = (0.012 + 0.028 * tj) * ((sb - sa) / 0.11);
            let tl = tj - sag * (u * PI).sin();
            ladder = ladder.max(strand((t - tl).abs() * h, 0.5));
            // A dusty knot where it crosses the radials at either end.
            for (k, sk) in [(seg, sa), (seg + 1, sb)] {
                let id = k as u32 * 17 + j;
                if rand(id, 9, SEED) < 0.45 {
                    let r = 0.6 + 0.8 * rand(id, 10, SEED);
                    let d = ((s - sk) * w).hypot((t - tj) * h);
                    knot = knot.max(strand(d, r));
                }
            }
        }
        j += 1;
        tj += 0.05 + 0.035 * rand(j, 11, SEED) + 0.03 * tj;
    }
    ladder *= 1.0 - tear;
    knot *= 1.0 - 0.7 * tear;

    // A felt of dust about the hub and along the anchors, torn into holes,
    // gone towards the hem.
    let edge = s.min(1.0 - s);
    let bias = 0.4 * (1.0 - smoothstep(0.0, 0.45, t)) + 0.16 * (1.0 - smoothstep(0.0, 0.1, edge))
        - 0.4 * smoothstep(hem - 0.3, hem, t);
    let level = fbm(x, y, 5, 4, SEED ^ 8) + 0.15 * grit(x, y, SEED ^ 9) + bias;
    let holes = patches(x, y, 11, 0.64, SEED ^ 10);
    let felt = smoothstep(0.58, 0.62, level) * (1.0 - holes) * (1.0 - tear);
    let felt = if t < hem { felt } else { 0.0 };

    let col = web_colour(x, y, SEED);
    let col = mix(
        col,
        scale(WEB_DUST, 0.85 + 0.3 * grit(x, y, SEED ^ 11)),
        knot,
    );
    let col = mix(
        col,
        felt_colour(x, y, SEED),
        felt * (1.0 - radial.max(ladder)),
    );
    (col, radial.max(ladder).max(knot).max(felt))
}

/// The web along a wall (see [`WEB_CURTAIN`]).
fn curtain(s: f32, t: f32, x: f32, y: f32) -> ([f32; 3], f32) {
    const SEED: u32 = 430;
    const DROPS: u32 = 11;
    let (w, h) = (WEB_CURTAIN.width(), WEB_CURTAIN.height());
    let hem = 0.72 + 0.26 * (fbm(s * S, 9.0, 6, 3, SEED) - 0.5) + 0.05 * wobble(0, s * S, 48, SEED);

    // The thread along the ceiling it hangs from.
    let top = strand(
        (t - 0.04 - 0.012 * wobble(1, s * S, 6, SEED)).abs() * h,
        0.75,
    );

    // Threads dropping from the ceiling, each leaning its own way; some
    // broken short, the rest hanging loose past the hem.
    let mut drop = 0.0f32;
    for k in 0..DROPS {
        let s0 = (k as f32 + 0.5 + 0.6 * (rand(k, 1, SEED) - 0.5)) / DROPS as f32;
        let lean = 0.16 * (rand(k, 2, SEED) - 0.5);
        let end = if rand(k, 3, SEED) < 0.2 {
            0.3 + 0.4 * rand(k, 4, SEED)
        } else {
            hem + 0.25 * rand(k, 5, SEED)
        };
        if t > end {
            continue;
        }
        let sk = s0 + lean * t + 0.016 * wobble(k, t * S, 6, SEED ^ 1);
        let half = 0.4 * (1.0 - 0.5 * smoothstep(end - 0.12, end, t));
        drop = drop.max(strand((s - sk).abs() * w, half));
    }

    // Threads crossing them every which way, above the hem.
    let tear = patches(x, y, 4, 0.66, SEED ^ 2);
    let (across, _) = strokes(x, y, 11, SEED ^ 3, 0.9, 0.45, 0.9, (0.0, 0.45));
    let (rising, _) = strokes(x, y, 7, SEED ^ 4, 0.7, 0.45, 0.9, (0.55, 0.3));
    let (falling, _) = strokes(x, y, 7, SEED ^ 5, 0.7, 0.45, 0.9, (-0.55, 0.3));
    let (fine, _) = strokes(x, y, 17, SEED ^ 11, 0.7, 0.45, 0.7, (0.0, 0.9));
    let cross = across.max(rising).max(falling).max(fine) * (1.0 - tear);
    let cross = cross * (1.0 - smoothstep(hem - 0.06, hem, t));

    // Beads of dust caught on the drops.
    let c = cells(x, y, 20, SEED ^ 6);
    let r = 0.5 + 0.7 * rand(c.id, 1, SEED);
    let bead = if rand(c.id, 0, SEED) < 0.5 {
        strand(c.f1 * S / 20.0, r) * drop.max(cross).min(1.0)
    } else {
        0.0
    };

    // Felt, heaviest along the ceiling, torn, gone towards the hem.
    let bias = 0.22 * (1.0 - smoothstep(0.0, 0.4, t)) - 0.35 * smoothstep(hem - 0.3, hem, t);
    let level = fbm(x, y, 5, 4, SEED ^ 7) + 0.15 * grit(x, y, SEED ^ 8) + bias;
    let holes = patches(x, y, 11, 0.62, SEED ^ 9);
    let felt = smoothstep(0.61, 0.65, level) * (1.0 - holes) * (1.0 - tear);
    let felt = if t < hem { felt } else { 0.0 };

    let lines = top.max(drop).max(cross);
    let col = web_colour(x, y, SEED);
    let col = mix(
        col,
        scale(WEB_DUST, 0.85 + 0.3 * grit(x, y, SEED ^ 10)),
        bead,
    );
    let col = mix(col, felt_colour(x, y, SEED), felt * (1.0 - lines));
    (col, lines.max(bead).max(felt))
}

/// A hanging tatter (see [`WEB_TATTER`]).
fn tatter(s: f32, t: f32, x: f32, y: f32) -> ([f32; 3], f32) {
    const SEED: u32 = 460;
    let w = WEB_TATTER.width();
    // Three threads twisted together where it hangs, splaying apart lower
    // down, each ending frayed at its own length.
    let mut threads = 0.0f32;
    let mut spread = 0.0f32;
    for (k, off) in [(0u32, -0.55f32), (1, 0.08), (2, 0.6)] {
        let off = off * (0.8 + 0.4 * rand(k, 1, SEED));
        let end = 0.72 + 0.26 * rand(k, 2, SEED);
        let sk = 0.5 + off * (0.05 + 0.55 * t.powf(1.4)) + 0.04 * wobble(k, t * S, 6, SEED);
        spread = spread.max((sk - 0.5).abs());
        if t < end {
            let half = 0.55 * (1.0 - 0.5 * smoothstep(end - 0.15, end, t));
            threads = threads.max(strand((s - sk).abs() * w, half));
        }
    }
    // A felt between them in the upper half, holed, and a dusty clump.
    let level = fbm(x, y, 6, 3, SEED ^ 3) + 0.15 * grit(x, y, SEED ^ 4);
    let inside = 1.0 - smoothstep(spread * 0.7, spread * 0.9, (s - 0.5).abs());
    let felt = smoothstep(0.5, 0.54, level) * inside * (1.0 - smoothstep(0.4, 0.6, t));
    let clump = strand(
        ((s - 0.5) * w).hypot((t - 0.3) * 0.6 * WEB_TATTER.height()),
        1.4,
    );
    let knot = strand(((s - 0.5) * w).hypot(t * WEB_TATTER.height()), 1.6);
    let dust = clump.max(knot);
    let col = web_colour(x, y, SEED);
    let col = mix(
        col,
        felt_colour(x, y, SEED),
        felt.max(dust) * (1.0 - threads),
    );
    (col, threads.max(felt).max(dust))
}

// ---------------------------------------------------------------------------
// The urn.

/// The urn's clay (see [`CLAY`]).
fn clay(s: f32, t: f32, _x: f32, _y: f32) -> [f32; 3] {
    const SEED: u32 = 500;
    let w = CLAY.width();
    // Noise round the urn runs on `s` stretched over a whole period, so the
    // left and right edges meet; down it, in proportion.
    let xs = s * S;
    let ys = t * S * CLAY.height() / w + 300.0;
    let g = grit(xs, ys, SEED);

    // Clay, warmer and cooler in slow drifts.
    let drift = fbm(xs, ys, 4, 3, SEED ^ 1);
    let mut col = mix(TERRACOTTA, mix(OCHRE, BARK, 0.5), 0.5 * drift);
    let mut k = 1.0 + 0.3 * g;

    // The glaze over the upper body, running down in drips, pooled darker
    // along its lower edge, crazed, with dull streaks down it.
    let edge = 0.55 + 0.16 * (fbm(xs, 11.0, 4, 2, SEED ^ 2) - 0.5);
    let drip = 0.2
        * smoothstep(0.6, 0.9, noise2(xs, 0.0, 40, 1, SEED ^ 3)).powi(2)
        * (0.6 + 0.4 * noise(xs, 2.0, 16, SEED ^ 4));
    let line = edge + drip;
    let glazed = 1.0 - smoothstep(line - 0.008, line + 0.008, t);
    let pooled = smoothstep(line - 0.045, line - 0.005, t) * glazed;
    let streak = noise2(xs, ys, 60, 3, SEED ^ 5);
    let c = cells(xs, ys, 22, SEED ^ 6);
    let craze = 1.0 - smoothstep(0.0, 0.04, c.f2 - c.f1);
    let glaze = scale(
        GLAZE,
        (0.9 + 0.2 * streak) * (1.0 - 0.3 * pooled) * (1.0 - 0.2 * craze),
    );
    col = mix(col, glaze, 0.9 * glazed);
    k *= 1.0 - 0.1 * glazed * (1.0 - streak);

    // The painted band round the shoulder: dark slip with an ochre zigzag
    // between two ochre lines, worn through to the clay in places, and an
    // incised groove above and below it.
    let (b0, b1) = CLAY_BAND;
    if t > b0 && t < b1 {
        let v = (t - b0) / (b1 - b0);
        let zig = 2.0 * ((s * 14.0).fract() - 0.5).abs();
        let motif = 1.0 - smoothstep(0.08, 0.13, (v - (0.25 + 0.5 * zig)).abs());
        let rule = 1.0 - smoothstep(0.05, 0.09, (v - 0.08).abs().min((v - 0.92).abs()));
        let paint = mix(SLIP, MOTIF, motif.max(rule));
        let worn = patches(xs, ys, 8, 0.62, SEED ^ 7);
        col = mix(col, paint, 0.92 * (1.0 - worn));
    }
    for groove in [b0 - 0.025, b1 + 0.025] {
        let d = (t - groove) * CLAY.height();
        k *= 1.0 - 0.45 * (1.0 - smoothstep(0.15, 0.5, d.abs()));
        k += 0.1 * smoothstep(0.4, 0.6, d) * (1.0 - smoothstep(0.6, 0.9, d));
    }

    // A shadow under the rolled lip.
    k *= 1.0 - 0.3 * smoothstep(0.03, 0.06, t) * (1.0 - smoothstep(0.06, 0.13, t));

    // Damp stains, and chips knocked out of the lip.
    col = mix(col, scale(col, 0.7), patches(xs, ys, 5, 0.63, SEED ^ 8));
    let chips = patches(xs, ys, 10, 0.68, SEED ^ 9) * (1.0 - smoothstep(0.02, 0.07, t));
    col = mix(col, [0.52, 0.39, 0.28], chips);

    // Long cracks down from the lip, each with a branch, dark and crisp
    // with a pale lip along one side.
    for n in 0..3u32 {
        let s0 = (n as f32 + 0.2 + 0.5 * rand(n, 1, SEED)) / 3.0;
        let end = 0.4 + 0.45 * rand(n, 2, SEED);
        let path = |t: f32| {
            s0 + 0.035 * wobble(n, t * S, 5, SEED ^ 10) + 0.008 * wobble(n, t * S, 30, SEED ^ 11)
        };
        let fork = 0.45 * end;
        let slope = if rand(n, 3, SEED) < 0.5 { 0.22 } else { -0.22 };
        let mut branches = vec![(path(t), end, 0.0)];
        if t > fork {
            branches.push((path(fork) + slope * (t - fork), fork + 0.2, fork));
        }
        for (sc, stop, start) in branches {
            if t > stop || t < start {
                continue;
            }
            let half = 0.45 * (1.0 - (t - start) / (stop - start)).sqrt();
            let d = ((s - sc + 0.5).rem_euclid(1.0) - 0.5) * w;
            let crack = 1.0 - smoothstep(0.5 * half, half + 0.05, d.abs());
            let lip =
                smoothstep(half, half + 0.2, d) * (1.0 - smoothstep(half + 0.3, half + 0.7, d));
            col = mix(col, [0.09, 0.07, 0.055], crack);
            k += 0.12 * lip;
        }
    }

    // Grime gathered at the foot, with pale dust settled in it.
    let foot = smoothstep(
        0.74,
        0.97,
        t + 0.12 * (fbm(xs, ys, 6, 3, SEED ^ 12) - 0.5) + 0.05 * g,
    );
    let settled = smoothstep(0.72, 0.85, noise(xs, ys, 64, SEED ^ 13));
    col = mix(col, mix(GRIME, POWDER, 0.4 * settled), 0.8 * foot);
    scale(col, k)
}

/// The urn's inside (see [`CLAY_INSIDE`]).
fn clay_inside(_s: f32, _t: f32, x: f32, y: f32) -> [f32; 3] {
    const SEED: u32 = 530;
    let g = grit(x, y, SEED);
    // The rings the potter's fingers left as the wheel turned.
    let rings = (y * 2.3 + 2.5 * noise(x, y, 8, SEED ^ 1)).sin();
    let soot = patches(x, y, 5, 0.55, SEED ^ 2);
    let col = mix([0.21, 0.155, 0.115], [0.11, 0.09, 0.075], 0.7 * soot);
    scale(col, 1.0 + 0.14 * rings + 0.35 * g)
}

/// A break through the urn's wall (see [`CLAY_BREAK`]).
fn clay_break(_s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    const SEED: u32 = 540;
    let g = grit(x, y, SEED);
    // A grey core where the firing never reached, wandering a little.
    let core = 1.0 - smoothstep(0.1, 0.22, (t - 0.5 + 0.08 * wobble(1, x, 8, SEED)).abs());
    let mut col = mix([0.53, 0.39, 0.28], [0.31, 0.28, 0.25], 0.8 * core);
    // Grains of grog, dark and pale.
    let c = cells(x, y, 40, SEED ^ 1);
    let grain = 1.0 - smoothstep(0.12, 0.22, c.f1);
    if rand(c.id, 0, SEED) < 0.4 {
        let tone = if rand(c.id, 1, SEED) < 0.5 { 0.6 } else { 1.3 };
        col = mix(col, scale(col, tone), grain);
    }
    // The weathered faces darken the break's two edges.
    let faces = 1.0 - smoothstep(0.0, 0.12, t.min(1.0 - t));
    scale(col, (1.0 + 0.35 * g) * (1.0 - 0.3 * faces))
}

// ---------------------------------------------------------------------------
// The dust.

/// A drift of dust (see [`DUST`]).
fn dust(_s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    const SEED: u32 = 560;
    let g = grit(x, y, SEED);
    let mut col = mix(
        POWDER,
        mix(UMBER, OCHRE, 0.5),
        0.35 * fbm(x, y, 5, 3, SEED ^ 1),
    );
    let mut k = 1.0 + 0.24 * g + 0.16 * (fbm(x, y, 16, 3, SEED ^ 2) - 0.5);

    // Balls of fluff, pale and fibrous at their edges.
    let f = cells(x, y, 12, SEED ^ 3);
    if rand(f.id, 0, SEED) < 0.35 {
        let r = 0.22 + 0.15 * rand(f.id, 1, SEED);
        let fibre = 0.1 * (noise2(x, y, 96, 24, SEED ^ 4) - 0.5);
        let fluff = 1.0 - smoothstep(0.6 * r, r, f.f1 + fibre);
        col = mix(col, [0.47, 0.45, 0.41], 0.8 * fluff);
    }
    // Crumbs of mortar and grit, lit from the upper left.
    let c = cells(x, y, 34, SEED ^ 5);
    if rand(c.id, 0, SEED) < 0.4 {
        let r = 0.14 + 0.16 * rand(c.id, 1, SEED);
        let d = c.f1 / r;
        if d < 1.0 {
            let lit = -0.5 * (c.off.0 + c.off.1) / r;
            let tone = mix(ASH, OCHRE, rand(c.id, 2, SEED));
            col = mix(
                col,
                scale(tone, 0.85 + 0.35 * lit),
                1.0 - smoothstep(0.75, 1.0, d),
            );
        } else {
            let shade = ((c.off.0 + c.off.1) / c.f1.max(1e-3)).max(0.0);
            k *= 1.0 - 0.35 * shade * (1.0 - smoothstep(1.0, 1.5, d));
        }
    }
    // Straws and hairs.
    let (straw, _) = strokes(x, y, 9, SEED ^ 6, 0.3, 0.45, 0.35, (0.0, PI));
    col = mix(col, [0.5, 0.42, 0.28], 0.7 * straw);
    // Dark specks.
    let p = cells(x, y, 50, SEED ^ 7);
    if rand(p.id, 0, SEED) < 0.18 {
        k *= 1.0 - 0.5 * (1.0 - smoothstep(0.08, 0.16, p.f1));
    }
    // A dark crease against the wall, and the edge thinning to the floor.
    k *= 0.7 + 0.3 * smoothstep(0.0, 0.1, t);
    let thin = smoothstep(0.5, 1.0, t + 0.18 * (fbm(x, y, 6, 3, SEED ^ 8) - 0.5));
    let col = scale(col, k);
    mix(col, scale(FLOOR_DARK, 1.0 + 0.3 * g), thin)
}

// ---------------------------------------------------------------------------
// The sheet.

type WebPainter = fn(f32, f32, f32, f32) -> ([f32; 3], f32);
type Painter = fn(f32, f32, f32, f32) -> [f32; 3];

/// The webs, with their painters: see-through between the strands.
const WEBS: [(Rect, WebPainter); 3] = [(WEB, web), (WEB_CURTAIN, curtain), (WEB_TATTER, tatter)];

/// Everything else, opaque.
const SOLIDS: [(Rect, Painter); 4] = [
    (CLAY, clay),
    (CLAY_INSIDE, clay_inside),
    (CLAY_BREAK, clay_break),
    (DUST, dust),
];

/// Whether (`x`, `y`) is in the band a unit wide round `r` or inside it,
/// and if so where in it, clamped, as (s, t, x, y).
fn within(r: Rect, x: f32, y: f32) -> Option<(f32, f32, f32, f32)> {
    let near = x >= r.x0 - 1.0 && x <= r.x1 + 1.0 && y >= r.y0 - 1.0 && y <= r.y1 + 1.0;
    near.then(|| {
        let (cx, cy) = (x.clamp(r.x0, r.x1), y.clamp(r.y0, r.y1));
        ((cx - r.x0) / r.width(), (cy - r.y0) / r.height(), cx, cy)
    })
}

/// The clutter sheet: the webs on a see-through ground above
/// [`WEB_ZONE`], the clay and the dust on a dark opaque one below.
pub fn clutter() -> Image {
    paint_alpha(|x, y| {
        for (r, painter) in WEBS {
            if let Some((s, t, cx, cy)) = within(r, x, y) {
                return painter(s, t, cx, cy);
            }
        }
        for (r, painter) in SOLIDS {
            if let Some((s, t, cx, cy)) = within(r, x, y) {
                return (painter(s, t, cx, cy), 1.0);
            }
        }
        if y < WEB_ZONE {
            (web_colour(x, y, 400), 0.0)
        } else {
            (scale(SLATE, 0.4), 1.0)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> Vec<Rect> {
        WEBS.iter()
            .map(|(r, _)| *r)
            .chain(SOLIDS.iter().map(|(r, _)| *r))
            .collect()
    }

    fn luma(p: [u8; 4]) -> f32 {
        0.299 * f32::from(p[0]) + 0.587 * f32::from(p[1]) + 0.114 * f32::from(p[2])
    }

    /// Every pixel of `img` inside `r`.
    fn pixels(img: &Image, r: Rect) -> Vec<[u8; 4]> {
        let (x0, x1) = ((r.x0 / UNIT).ceil() as u32, (r.x1 / UNIT) as u32);
        let (y0, y1) = ((r.y0 / UNIT).ceil() as u32, (r.y1 / UNIT) as u32);
        (y0..y1)
            .flat_map(|y| (x0..x1).map(move |x| (x, y)))
            .map(|(x, y)| img.get(x, y))
            .collect()
    }

    #[test]
    fn patches_stay_on_the_sheet_apart_and_on_their_side_of_the_zone() {
        let rects = all();
        for (i, a) in rects.iter().enumerate() {
            assert!(a.x0 >= 1.0 && a.y0 >= 1.0 && a.x1 <= S - 1.0 && a.y1 <= S - 1.0);
            assert!(a.width() >= 6.0 && a.height() >= 6.0);
            for b in &rects[i + 1..] {
                let apart = a.x1 + 2.0 <= b.x0
                    || b.x1 + 2.0 <= a.x0
                    || a.y1 + 2.0 <= b.y0
                    || b.y1 + 2.0 <= a.y0;
                assert!(apart, "{a:?} and {b:?} overlap");
            }
        }
        // Four units of ground between the webs and the solids, so the
        // first few mip levels keep them apart.
        for (r, _) in WEBS {
            assert!(r.y1 + 4.0 <= WEB_ZONE, "{r:?}");
        }
        for (r, _) in SOLIDS {
            assert!(r.y0 >= WEB_ZONE + 4.0, "{r:?}");
        }
    }

    #[test]
    fn opaque_outside_the_webs_and_holed_inside_them() {
        let img = clutter();
        for py in 0..SIZE {
            for px in 0..SIZE {
                if py as f32 * UNIT >= WEB_ZONE {
                    assert_eq!(img.get(px, py)[3], 255, "({px}, {py})");
                }
            }
        }
        for (r, _) in WEBS {
            let p = pixels(&img, r);
            let solid = p.iter().filter(|p| p[3] >= 128).count() as f32 / p.len() as f32;
            let clear = p.iter().filter(|p| p[3] == 0).count() as f32 / p.len() as f32;
            assert!((0.15..0.65).contains(&solid), "{r:?}: {solid} solid");
            assert!(clear > 0.25, "{r:?}: {clear} clear");
            for p in &p {
                // Grey with dust, never white, never black, even under the
                // holes, which filtering blends into the strands' edges.
                assert!(p[..3].iter().all(|&c| c < 190), "{p:?}");
                assert!(luma(*p) > 30.0, "{p:?}");
            }
        }
        // The web thins out towards its hem: more of it is solid near the
        // hub than near the hem.
        let near = pixels(&img, Rect::new(WEB.x0, WEB.y0, WEB.x1, WEB.y0 + 15.0));
        let far = pixels(&img, Rect::new(WEB.x0, WEB.y1 - 15.0, WEB.x1, WEB.y1));
        let solid =
            |p: &[[u8; 4]]| p.iter().filter(|p| p[3] >= 128).count() as f32 / p.len() as f32;
        assert!(
            solid(&near) > 1.5 * solid(&far),
            "{} vs {}",
            solid(&near),
            solid(&far)
        );
    }

    #[test]
    fn the_urn_wraps_and_the_dust_dies_into_the_floor() {
        let img = clutter();
        let at = |r: Rect, s: f32, t: f32| {
            let [u, v] = r.uv(s, t);
            img.get((u * SIZE as f32) as u32, (v * SIZE as f32) as u32)
        };
        // The clay's left and right edges meet round the back.
        let mut seam = 0.0;
        for i in 0..40 {
            let t = 0.02 + 0.96 * i as f32 / 39.0;
            seam += (luma(at(CLAY, 0.0, t)) - luma(at(CLAY, 1.0, t))).abs();
        }
        assert!(seam / 40.0 < 14.0, "{}", seam / 40.0);
        // The foot is grimier than the body, the inside darker still than
        // the clay, the break paler.
        let mean = |r: Rect, t0: f32, t1: f32| {
            let mut sum = 0.0;
            for i in 0..20 {
                for j in 0..20 {
                    let s = 0.02 + 0.96 * i as f32 / 19.0;
                    sum += luma(at(r, s, t0 + (t1 - t0) * j as f32 / 19.0));
                }
            }
            sum / 400.0
        };
        let body = mean(CLAY, 0.6, 0.75);
        assert!(mean(CLAY, 0.93, 1.0) < body - 10.0);
        assert!(mean(CLAY_INSIDE, 0.0, 1.0) < body - 25.0);
        assert!(mean(CLAY_BREAK, 0.0, 1.0) > body);
        // The dust is paler than the floor by the wall and dark at its edge.
        let wall = mean(DUST, 0.15, 0.35);
        let edge = mean(DUST, 0.95, 1.0);
        assert!(wall > edge + 30.0, "{wall} vs {edge}");
        assert!(edge < 50.0, "{edge}");
    }
}
