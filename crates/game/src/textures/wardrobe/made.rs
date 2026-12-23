//! The wardrobe's bolts and trimmings, painted by hand for each rarity
//! ([`makes`](super::super::makes)): the same mail, quilting and tooled
//! straps as the plain ones, cut to the same places, but rusted, burst and
//! stained on a common thing, sound on an uncommon one, and close, bright
//! and worked with metal thread on a fine one.
//!
//! What is dyed stays near grey here as it does there, whatever its
//! rarity: only what has colours of its own takes brass or gold.

use super::super::makes::*;
use super::*;
use crate::items::Rarity;

/// The armour's sheet (see [`wardrobe`]) as a thing of `rarity` has it.
pub fn wardrobe_made(rarity: Rarity) -> Image {
    sheet_made(plain, &BY_HAND, rarity, 0x5709)
}

/// Every patch with its painter.
pub(in crate::textures) const BY_HAND: [(Rect, ByHand); 22] = [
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

/// Dark plate as this sheet has it (see [`plate`]): bare steel, with
/// whatever rust its make lets in, the more where it is `low`.
fn steel(x: f32, y: f32, seed: u32, low: f32, m: Make) -> Texel {
    lit(
        steel_by(x, y, seed, low, m),
        m.by([1.16, 1.06, 1.0, 0.98, 0.96]),
    )
}

/// How near a rivet its `dx`, `dy` (in its own radii) are: 1 at its foot,
/// where water sits round it, to 0 two radii out.
fn round_rivet(dx: f32, dy: f32) -> f32 {
    1.0 - smoothstep(0.9, 2.2, dx.hypot(dy))
}

/// `texel` with waxed thread, or perished, or gold, over it as far as `on`.
fn sewn(texel: Texel, on: f32, m: Make) -> Texel {
    let thread = m.by([
        [0.2, 0.175, 0.14],
        [0.42, 0.35, 0.255],
        [0.52, 0.43, 0.3],
        [0.56, 0.45, 0.29],
        [0.66, 0.48, 0.2],
    ]);
    covered(texel, thread, on)
}

// ---------------------------------------------------------------------------
// The bolts.

fn mail(_: f32, _: f32, x: f32, y: f32, m: Make) -> Texel {
    // Ring for ring as the plain mail is; and since the ring that shows is
    // known, each may rust by itself, or be gone.
    const ACROSS: f32 = 2.5;
    const DOWN: f32 = 1.75;
    let lost = m.by([0.035, 0.0, 0.0, 0.0, 0.0]);
    let ring = |px: f32, py: f32| {
        let mut best = (0.0f32, 0.13f32, 0u32);
        let row = (py / DOWN).floor();
        for r in -1..=2 {
            let j = row + r as f32;
            let odd = (j as i32).rem_euclid(2) == 1;
            let shift = if odd { ACROSS / 2.0 } else { 0.0 };
            let i = ((px - shift) / ACROSS).round();
            let id = hash((i as i32 + 64) as u32, (j as i32 + 64) as u32, 1104);
            if rand(id, 2, 1104) < lost {
                continue;
            }
            let (dx, dy) = (px - shift - i * ACROSS, py - j * DOWN);
            let lean = if odd { 0.25 } else { -0.25 };
            let d = (dx + lean * dy).hypot(dy * 0.95) / (ACROSS * 0.5);
            let wire = 1.0 - ((d - 0.76) / 0.3).powi(2);
            if wire <= 0.0 {
                continue;
            }
            let light = 0.55 - 0.5 * (0.5 * dx + 0.85 * dy) / (ACROSS * 0.5);
            let high = wire + if odd { 0.25 } else { 0.0 } * (dy / DOWN);
            if high > best.0 {
                best = (
                    high,
                    (0.28 + 0.62 * light) * (0.45 + 0.55 * wire.sqrt()),
                    id,
                );
            }
        }
        best
    };
    let (mut k, mut wire, mut id) = (0.0, 0.0, 0);
    for (ox, oy) in [(0.12, 0.12), (0.37, 0.12), (0.12, 0.37), (0.37, 0.37)] {
        let (high, light, of) = ring(x + ox, y + oy);
        k += 0.25 * light;
        wire += 0.25 * f32::from(high > 0.0);
        id = id.max(of);
    }
    let drift = fbm(x, y, 6, 3, 1101) - 0.5;
    let wear = m.by([1.0, 1.0, 1.04, 1.09, 1.13])
        + m.by([0.5, 0.45, 0.36, 0.3, 0.26]) * drift
        + m.by([0.34, 0.24, 0.14, 0.09, 0.06]) * grit(x, y, 1102)
        // No two rings were ever drawn quite alike.
        + m.by([0.24, 0.16, 0.1, 0.06, 0.04]) * (rand(id, 0, 1105) - 0.5);
    let steel = m.by([
        [0.62, 0.6, 0.565],
        [0.7, 0.69, 0.67],
        [0.72, 0.725, 0.735],
        [0.73, 0.742, 0.765],
        [0.745, 0.76, 0.79],
    ]);
    let links = (
        scale(steel, k * wear),
        0.9 * m.sheen * wire * smoothstep(0.35, 0.8, k),
    );
    if m.wear < 0.15 {
        return links;
    }
    // Rust takes a ring here and there, and whole breadths of a poor coat.
    let damp = fbm(x, y, 5, 3, 1103) + 0.16 * (rand(id, 1, 1106) - 0.5);
    let level = m.by([0.5, 0.7, 9.0, 9.0, 9.0]);
    let rust = smoothstep(level - 0.03, level + 0.03, damp);
    let brown = scale(
        mix([0.5, 0.33, 0.225], [0.34, 0.215, 0.15], rand(id, 3, 1107)),
        k * 1.05,
    );
    covered(links, brown, 0.88 * rust)
}

fn quilt(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let c = off(s * QUILT_CHANNELS);
    let pucker = noise2(x, y, 6, 40, 1111) - 0.5;
    // Stuffed full, or gone flat and lumpy.
    let full = m.by([0.75, 0.55, 0.5, 0.48, 0.46]);
    let round = (1.0 - (2.0 * c).powi(2)).max(0.0).powf(full);
    let mut k = 0.42 + m.by([0.6, 0.7, 0.75, 0.78, 0.8]) * round - 0.22 * c
        + m.by([0.55, 0.36, 0.26, 0.2, 0.17]) * pucker * (1.0 - round);
    k += m.by([0.34, 0.0, 0.0, 0.0, 0.0]) * (fbm(x, y, 9, 2, 1114) - 0.5) * round;
    let mut cloth = linen_by(x, y, 1112, m);
    let seam = 0.5 - c.abs();
    let mut thread = 0.0;
    if seam < 0.07 {
        let on = off(t * 34.0).abs() < 0.3;
        // Perished thread has let go for a stretch here and there.
        let burst = noise2(x, y, 5, 9, 1115) < m.by([0.42, 0.0, 0.0, 0.0, 0.0]);
        k *= if on && !burst { 1.4 } else { 0.72 };
        thread = f32::from(on && !burst);
    }
    if m.rarity == Rarity::Common {
        // Split along a seam, the tow coming out of it.
        let split =
            smoothstep(0.58, 0.64, noise2(x, y, 7, 5, 1116)) * (1.0 - smoothstep(0.08, 0.2, seam));
        let tow = [0.5, 0.42, 0.29];
        cloth = covered(
            cloth,
            scale(tow, 0.7 + 0.7 * noise(x, y, 128, 1117)),
            0.75 * split,
        );
    }
    let cloth = soiled(
        lit(cloth, k * m.by([1.18, 1.12, 1.0, 0.98, 0.97])),
        x,
        y,
        7,
        1113,
        m,
    );
    if m.fine(Rarity::Epic) {
        // Sewn in silk, which shines a little.
        return (scale(cloth.0, 1.0 + 0.12 * thread), 0.2 * m.sheen * thread);
    }
    cloth
}

fn studded(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let (across, down) = (5.0, 7.0);
    let (pu, pv) = (off(s * across), off(t * down));
    let dip = 1.0 - smoothstep(0.0, 0.12, 0.5 - pv.abs());
    let side = 1.0 - smoothstep(0.0, 0.08, 0.5 - pu.abs());
    let plates =
        (1.0 - m.by([0.52, 0.44, 0.4, 0.4, 0.4]) * dip.max(0.7 * side)) * (1.08 - 0.3 * pv);
    let mut cloth = lit(
        linen_by(x, y, 1121, m),
        m.by([1.05, 1.05, 1.0, 1.0, 1.0]) * plates,
    );
    let (cw, ch) = (STUDDED.width() / across, STUDDED.height() / down);
    let plate = hash((s * across) as u32, (t * down) as u32, 1122);
    let mut k = 1.0;
    let mut on = 0.0f32;
    let mut wept = 0.0f32;
    for (i, (a, b)) in [(-0.2, -0.2), (0.2, -0.2), (0.0, 0.16)]
        .into_iter()
        .enumerate()
    {
        let (dx, dy) = ((pu - a) * cw / 0.62, (pv - b) * ch / 0.62);
        // A head is missing here and there, and the hole shows.
        if rand(plate, i as u32, 1123) < m.by([0.2, 0.0, 0.0, 0.0, 0.0]) {
            let hole = 1.0 - smoothstep(0.35, 0.7, dx.hypot(dy));
            cloth = covered(cloth, GRIME, 0.9 * hole);
            continue;
        }
        k *= rivet(dx, dy);
        on = on.max(1.0 - smoothstep(0.85, 1.05, dx.hypot(dy)));
        wept = wept.max(
            (1.0 - smoothstep(0.4, 1.3, dx.abs()))
                * smoothstep(0.2, 0.8, dy)
                * (1.0 - smoothstep(1.5, 4.0, dy)),
        );
    }
    cloth = soiled(cloth, x, y, 7, 1124, m);
    cloth = covered(
        cloth,
        [0.24, 0.16, 0.11],
        0.6 * m.wear * wept * f32::from(m.wear > 0.3),
    );
    let head = warmly_lit(brass_by(x, y, 1125, 0.3, m), 1.12 * k);
    over(lit(cloth, k), head, on)
}

fn lames(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let f = t * LAMES_COUNT - (t * LAMES_COUNT).floor();
    let crisp = m.by([0.55, 0.85, 1.1, 1.2, 1.3]);
    let mut k = 1.12 - 0.3 * f;
    k *= 0.3 + 0.7 * smoothstep(0.0, 0.2, f);
    k += 0.55 * crisp * smoothstep(0.78, 0.86, f) * (1.0 - smoothstep(0.9, 0.97, f));
    k *= 1.0 - 0.6 * smoothstep(0.94, 1.0, f);
    let e = s.min(1.0 - s);
    let (dx, dy) = (
        (e - 0.08) * LAMES.width() / 0.8,
        (f - 0.5) * LAMES.height() / LAMES_COUNT / 0.8,
    );
    k *= rivet(dx, dy);
    k *= 0.82 + 0.18 * smoothstep(0.0, 0.16, e);
    if dx.hypot(dy) < 1.0 {
        return warmly_lit(fitting_by(x, y, 1132, 0.3, m), 1.15 * k);
    }
    // Water is held under the lame above, and by the turned lip.
    let low = (1.0 - smoothstep(0.05, 0.3, f))
        .max(0.6 * smoothstep(0.66, 0.8, f))
        .max(round_rivet(dx, dy));
    let lame = lit(steel(x, y, 1131, low, m), k);
    chased(
        lame,
        0.8 * rule((f - 0.7) * LAMES.height() / LAMES_COUNT, 0.02),
        (x, y),
        1133,
        m,
    )
}

fn splints(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let c = off(s * 5.0);
    let (w, h) = (SPLINTS.width() / 5.0, SPLINTS.height());
    if c.abs() < 0.34 && (0.05..0.95).contains(&t) {
        let mut k = if c < 0.0 { 1.2 } else { 0.72 };
        k += m.by([0.15, 0.36, 0.5, 0.56, 0.62]) * (1.0 - smoothstep(0.0, 0.06, (c + 0.3).abs()));
        k += m.by([0.0, 0.0, 0.18, 0.24, 0.3]) * (1.0 - smoothstep(0.0, 0.05, c.abs()));
        let mut low = 0.35f32;
        for at in [0.13, 0.5, 0.87] {
            let (dx, dy) = (c * w / 0.75, (t - at) * h / 0.75);
            k *= rivet(dx, dy);
            if dx.hypot(dy) < 1.0 {
                return warmly_lit(fitting_by(x, y, 1143, 0.2, m), 1.05 * k);
            }
            low = low.max(round_rivet(dx, dy));
        }
        return lit(steel(x, y, 1141, low, m), k);
    }
    let gap = smoothstep(0.34, 0.42, c.abs());
    lit(hide_by(x, y, 1142, m), 0.45 + 0.6 * gap)
}

fn plaid(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let (u, v) = (off(s * 3.0), off(t * 3.0));
    // Madder, moss and a pale line: faded nearly to one brown, or deep.
    let ground = m.by([
        [0.27, 0.15, 0.115],
        [0.34, 0.135, 0.095],
        [0.37, 0.125, 0.085],
        [0.39, 0.12, 0.08],
        [0.41, 0.115, 0.075],
    ]);
    let moss = m.by([
        [0.2, 0.2, 0.15],
        [0.2, 0.225, 0.14],
        [0.19, 0.23, 0.13],
        [0.18, 0.235, 0.125],
        [0.17, 0.235, 0.12],
    ]);
    let pale = m.by([
        [0.42, 0.365, 0.26],
        [0.58, 0.49, 0.315],
        [0.65, 0.54, 0.33],
        [0.69, 0.56, 0.32],
        [0.72, 0.56, 0.27],
    ]);
    let soft = m.by([0.05, 0.02, 0.012, 0.008, 0.006]);
    let stripe = |c: f32| -> ([f32; 3], f32) {
        let broad = 1.0 - smoothstep(0.17 - soft, 0.17 + soft, c.abs());
        let line = 1.0 - smoothstep(0.035 - soft / 2.0, 0.035 + soft, (c.abs() - 0.32).abs());
        if broad > 0.0 {
            (moss, broad)
        } else {
            (pale, 0.8 * line)
        }
    };
    let ((a, wa), (b, wb)) = (stripe(u), stripe(v));
    let mut col = mix(mix(ground, a, 0.55 * wa), b, 0.5 * wb);
    let twill = 0.86 + 0.28 * (0.5 + 0.5 * ((x + y) * 5.2).sin());
    let k = twill * (0.82 + 0.32 * fbm(x, y, 6, 3, 1151))
        + m.by([0.34, 0.2, 0.13, 0.09, 0.07]) * grit(x, y, 1152);
    col = scale(col, k * 1.1);
    if m.wear > 0.3 {
        // Worn through to the bare threads.
        let bare = smoothstep(0.6, 0.66, fbm(x, y, 9, 3, 1154)) * m.wear;
        col = mix(col, [0.3, 0.25, 0.19], 0.7 * bare * noise(x, y, 128, 1155));
    }
    soiled((col, 0.0), x, y, 7, 1153, m)
}

// ---------------------------------------------------------------------------
// The trimmings.

fn lacing(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    const TURNS: f32 = 6.0;
    let (w, h) = (LACING.width(), LACING.height());
    let from = (s - 0.5).abs() * w;
    let gap = 1.4;
    let mut coat = if from < gap {
        (scale(SOOT, 1.1), 0.0)
    } else {
        let lip = 1.0 - smoothstep(gap, gap + 0.7, from);
        let k = 1.1
            * (1.0 + 0.45 * lip * if s < 0.5 { 0.3 } else { 1.0 })
            * (1.0 - 0.35 * smoothstep(3.9, 5.0, from));
        lit(hide_by(x, y, 1161, m), k)
    };
    let f = off(t * TURNS);
    let step = h / TURNS;
    let e = ((from - 3.0) / 0.8).hypot(f * step / 0.8);
    if e < 1.4 {
        // The eyelet: a torn hole, or a ring of metal in it.
        let ring: f32 = m.by([0.25, 0.85, 1.0, 1.0, 1.0]);
        let metal = warmly_lit(brass_by(x, y, 1162, 0.2, m), 1.1 - 0.25 * f * step);
        let bored = covered(metal, scale(SOOT, 0.9), 1.0 - smoothstep(0.5, 0.8, e));
        coat = over(
            covered(coat, GRIME, 0.8),
            bored,
            ring.max(1.0 - smoothstep(0.5, 0.9, e)),
        );
    }
    let run = |dir: f32| {
        let along = off(t * TURNS + 0.5) + 0.5;
        ((s - 0.5) * w - dir * (along - 0.5) * 6.0).abs()
    };
    let (a, b) = (run(1.0), run(-1.0));
    let turn = (t * TURNS + 0.5).floor() as u32;
    // A lace has snapped here and there.
    let b = if rand(turn, 0, 1163) < m.by([0.45, 0.0, 0.0, 0.0, 0.0]) {
        9.0
    } else {
        b
    };
    let d = a.min(b);
    if from < 3.2 {
        let thong = 1.0 - smoothstep(0.45, 0.75, d);
        let lace = m.by([
            [0.29, 0.235, 0.175],
            [0.47, 0.36, 0.24],
            [0.52, 0.39, 0.245],
            [0.55, 0.4, 0.235],
            [0.62, 0.45, 0.19],
        ]);
        let under = if a < 0.75 && b < a { 0.8 } else { 1.0 };
        coat = lit(coat, 1.0 - 0.45 * (1.0 - smoothstep(0.7, 1.3, d)));
        // Plaited from two strands, on a fine one.
        let twist = 1.0 + m.by([0.0, 0.0, 0.0, 0.22, 0.26]) * (t * TURNS * 5.0 * TAU).sin();
        let lace = scale(lace, under * (1.1 - 0.5 * d) * twist);
        coat = over(
            coat,
            (lace, m.by([0.0, 0.0, 0.0, 0.06, 0.4]) * m.sheen),
            thong,
        );
    }
    coat
}

/// [`embroidered`], as a thing of `m` has it: the thread tarnished and half
/// unpicked, or whole, close and bright.
fn worked(a: f32, b: f32, count: f32, x: f32, y: f32, m: Make) -> Texel {
    let e = b.min(1.0 - b);
    let u = off(a * count);
    let lozenge = u.abs() * 2.0 + (b - 0.5).abs() * 3.2;
    let line = |v: f32, w: f32| 1.0 - smoothstep(w * 0.6, w, v.abs());
    let heart = 1.0 - smoothstep(0.22, 0.34, lozenge);
    // Between the lozenges a fine piece has a little star as well.
    let star = m.by([0.0, 0.0, 0.0, 0.9, 1.0])
        * (1.0 - smoothstep(0.1, 0.2, (0.5 - u.abs()) * 1.6 + (b - 0.5).abs() * 0.7));
    let thread = line(e - 0.1, 0.075)
        .max(line(lozenge - 0.82, 0.16))
        .max(heart)
        .max(star);
    let stitch = 1.0 + m.by([0.8, 0.6, 0.5, 0.42, 0.38]) * (noise(x, y, 128, 1171) - 0.5);
    let left = 1.0
        - m.by([0.95, 0.7, 0.4, 0.0, 0.0])
            * patches(x, y, 16, m.by([0.46, 0.6, 0.72, 9.0, 9.0]), 1172);
    let silk = m.by([
        [0.155, 0.13, 0.115],
        [0.17, 0.13, 0.135],
        [0.175, 0.12, 0.13],
        [0.18, 0.105, 0.115],
        [0.19, 0.09, 0.1],
    ]);
    let ground = scale(silk, 0.8 + 0.5 * noise(x, y, 96, 1173));
    let gold = m.by([
        [0.36, 0.305, 0.195],
        [0.58, 0.465, 0.255],
        [0.66, 0.515, 0.26],
        [0.7, 0.53, 0.245],
        [0.76, 0.545, 0.21],
    ]);
    let shine = 0.55 * m.sheen * stitch.min(1.0);
    let gold = warmly_lit((gold, shine), stitch * (1.1 - 0.25 * b));
    over((ground, 0.06 * m.sheen), gold, thread * left)
}

fn orphrey(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    worked(t, s, 5.0, x, y, m)
}

fn hem(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    worked(s, t, 6.0, x, y, m)
}

fn rim(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let crisp = m.by([0.8, 1.0, 1.15, 1.22, 1.3]);
    let mut k = if t < 0.4 {
        let c = t / 0.4;
        0.5 + 1.1 * crisp * (1.0 - (c * 2.0 - 0.7).powi(2)).max(0.0)
    } else {
        0.55 + 0.5 * smoothstep(0.4, 0.6, t)
    };
    // The roll of a poor plate has been knocked flat in places.
    let dented = smoothstep(0.6, 0.68, noise2(x, y, 14, 3, 1182)) * f32::from(t < 0.4);
    k *= 1.0 - m.by([0.4, 0.1, 0.0, 0.0, 0.0]) * dented;
    let count = 9.0;
    let dx = off(s * count) * RIM.width() / count / 0.8;
    let dy = (t - 0.72) * RIM.height() / 0.8;
    k *= rivet(dx, dy);
    // Left in steel to its rivets, since it is tinted for other metals too.
    let low = (1.0 - smoothstep(0.0, 0.16, (t - 0.44).abs())).max(round_rivet(dx, dy));
    lit(steel(x, y, 1181, low, m), k)
}

fn stitch(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let e = t.min(1.0 - t);
    let k = 1.15 * (0.6 + 0.6 * smoothstep(0.0, 0.18, e) - 0.25 * t);
    let mut edge = lit(hide_by(x, y, 1191, m), k);
    for row in [0.28, 0.72] {
        let d = (t - row).abs() * STITCH.height();
        let n = (s * 22.0).floor() as u32;
        let on = off(s * 22.0).abs() < 0.32;
        edge = lit(edge, 1.0 - 0.4 * (1.0 - smoothstep(0.3, 0.8, d)));
        let gone = rand(n, (row * 10.0) as u32, 1193) < m.by([0.4, 0.06, 0.0, 0.0, 0.0]);
        if on && d < 0.42 && !gone {
            let twist = 0.85 + 0.3 * noise(x, y, 128, 1192);
            edge = lit(sewn(edge, 1.0, m), twist);
        }
    }
    // A creased line between the rows, on a better one.
    let crease = 1.0 - smoothstep(0.02, 0.09, (t - 0.5).abs());
    lit(edge, 1.0 - m.by([0.0, 0.0, 0.22, 0.32, 0.36]) * crease)
}

fn rope(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let c = off(s * 12.0 + t * 1.5);
    let round = (1.0 - (2.0 * c).powi(2)).max(0.0).sqrt();
    let fibre = noise2(x + y * 2.0, y, 90, 24, 1201);
    let rough = m.by([0.8, 0.52, 0.36, 0.28, 0.22]);
    let k = (0.3 + 0.8 * round) * (1.0 + rough * (fibre - 0.5)) * (1.05 - 0.3 * t);
    let hemp = m.by([
        [0.45, 0.4, 0.305],
        [0.64, 0.545, 0.375],
        [0.69, 0.58, 0.39],
        [0.72, 0.6, 0.39],
        [0.76, 0.625, 0.395],
    ]);
    let mut col = scale(hemp, k);
    if m.rarity == Rarity::Common {
        // Fibres sprung out of the lay, and one strand worn half through.
        let sprung = smoothstep(0.7, 0.82, noise2(x - y * 1.4, y, 70, 30, 1202));
        col = mix(col, [0.52, 0.47, 0.37], 0.6 * sprung);
        col = scale(
            col,
            1.0 - 0.45 * smoothstep(0.58, 0.66, noise(x, y, 14, 1203)) * (1.0 - round),
        );
    }
    soiled((col, 0.05 * m.sheen * round), x, y, 9, 1204, m)
}

fn fringe(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let col = m.by([
        [0.68, 0.625, 0.535],
        [0.73, 0.7, 0.64],
        [0.71, 0.69, 0.63],
        [0.73, 0.71, 0.65],
        [0.75, 0.73, 0.67],
    ]);
    if t < 0.22 {
        let k = 0.7 + 0.5 * off(s * 40.0).abs() - 1.2 * (t - 0.1).abs();
        return (scale(col, k), 0.12 * m.sheen);
    }
    let sway = m.by([0.3, 0.14, 0.09, 0.06, 0.05]) * (noise2(x, y, 40, 6, 1211) - 0.5);
    let c = off((s + sway * (t - 0.2) * 0.2) * 26.0);
    let round = (1.0 - (2.0 * c).powi(2)).max(0.0);
    let mut k = (0.16 + 0.95 * round) * (1.1 - 0.35 * t);
    k *= 1.0 + m.by([0.5, 0.32, 0.22, 0.17, 0.13]) * (noise(x, y, 128, 1212) - 0.5);
    let strand = (s * 26.0) as u32;
    // Threads pulled out short, or gone.
    let short = 0.45 + 0.75 * rand(strand, 0, 1213);
    if short < t && m.rarity == Rarity::Common {
        k *= 0.42;
    }
    soiled((scale(col, k), 0.1 * m.sheen * round), x, y, 9, 1214, m)
}

fn buckle(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let (dx, dy) = ((s - 0.45) * BUCKLE.width(), (t - 0.5) * BUCKLE.height());
    let e = t.min(1.0 - t);
    let mut strap = lit(
        hide_by(x, y, 1221, m),
        0.95 * (0.55 + 0.45 * smoothstep(0.0, 0.14, e)),
    );
    // A line of stitches inside either edge.
    let line =
        (1.0 - smoothstep(0.02, 0.05, (e - 0.13).abs())) * f32::from(off(s * 16.0).abs() < 0.32);
    strap = sewn(strap, m.by([0.0, 0.5, 0.8, 0.85, 0.95]) * line, m);
    let hole = (off(s * 5.0) * BUCKLE.width() / 5.0).hypot(dy);
    if s > 0.8 && hole < 0.6 {
        return (scale(SOOT, 0.9), 0.0);
    }
    let d = (dx.abs() / 4.2).powi(4) + (dy.abs() / 4.9).powi(4);
    let inner = (dx.abs() / 2.6).powi(4) + (dy.abs() / 3.3).powi(4);
    if d < 1.0 && inner > 1.0 {
        let k = 1.25 - 0.09 * (dx + dy);
        // Dark where the frame turns under, outside and in; a line engraved
        // round the middle of a good one.
        let low = smoothstep(0.6, 1.0, d).max(1.0 - smoothstep(1.0, 1.6, inner));
        let ring = 1.0 - smoothstep(0.0, 0.1, (d - 0.45).abs());
        let k = k * (1.0 - 0.25 * low) * (1.0 - m.by([0.0, 0.0, 0.0, 0.4, 0.45]) * ring);
        return warmly_lit(brass_by(x, y, 1222, low, m), k);
    }
    if dy.abs() < 0.75 && (-2.7..4.0).contains(&dx) {
        return warmly_lit(brass_by(x, y, 1222, 0.0, m), 1.35 - 0.6 * (dy + 0.4));
    }
    let shade = 1.0 - smoothstep(1.0, 2.4, d);
    lit(strap, 1.0 - 0.55 * shade)
}

fn winding(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let slack = m.by([0.3, 0.13, 0.07, 0.04, 0.03]);
    let v = t * 5.0 + 0.55 * (s - 0.5) + slack * (noise(x, y, 20, 1231) - 0.5);
    let f = v - v.floor();
    let mut k = 0.5 + 0.65 * smoothstep(0.0, 0.25, f) - 0.2 * f;
    k *= 1.0 - 0.5 * smoothstep(0.93, 1.0, f);
    // The selvedge of each turn: frayed, or turned and lit.
    let fray = smoothstep(0.5, 0.8, noise(x, y, 128, 1234)) * smoothstep(0.7, 0.92, f);
    k *= 1.0 - m.by([0.5, 0.1, 0.0, 0.0, 0.0]) * fray;
    k *= 1.0 + m.by([0.0, 0.0, 0.14, 0.18, 0.2]) * (1.0 - smoothstep(0.0, 0.06, (f - 0.86).abs()));
    let linen = lit(linen_by(x, y, 1232, m), k * 1.15);
    let linen = soiled(linen, x, y, 10, 1233, m);
    if m.rarity == Rarity::Common {
        // Old blood, soaked through.
        return covered(
            linen,
            scale([0.3, 0.14, 0.1], k),
            0.55 * patches(x, y, 9, 0.6, 1235),
        );
    }
    linen
}

fn buttons(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let count = 6.0;
    let (dx, dy) = (
        (s - 0.5) * BUTTONS.width() / 1.35,
        off(t * count) * BUTTONS.height() / count / 1.35,
    );
    let mut cloth = lit(
        linen_by(x, y, 1241, m),
        0.95 * (0.6 + 0.4 * smoothstep(0.0, 0.2, s.min(1.0 - s))),
    );
    cloth = soiled(cloth, x, y, 10, 1243, m);
    let n = (t * count) as u32;
    let r = dx.hypot(dy);
    if m.rarity == Rarity::Common && n % 6 == 3 {
        // One is gone, and its threads are left.
        let ends = (1.0 - smoothstep(0.1, 0.25, (dx - 0.3 * dy).abs())) * f32::from(r < 0.7);
        return covered(cloth, GRIME, 0.7 * ends);
    }
    let k = rivet(dx, dy);
    if r < 1.0 {
        // A ring turned in a good one's face.
        let ring = 1.0 - smoothstep(0.0, 0.16, (r - 0.62).abs());
        let k = k * (1.0 - m.by([0.0, 0.0, 0.2, 0.35, 0.4]) * ring);
        warmly_lit(brass_by(x, y, 1242, smoothstep(0.6, 1.0, r), m), k * 1.1)
    } else {
        lit(cloth, k)
    }
}

fn strap(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let e = s.min(1.0 - s);
    let mut leather = lit(hide_by(x, y, 1251, m), 0.6 + 0.6 * smoothstep(0.0, 0.16, e));
    let line = 1.0 - smoothstep(0.02, 0.05, (e - 0.2).abs());
    leather = lit(leather, 1.0 - m.by([0.35, 0.5, 0.55, 0.6, 0.0]) * line);
    let count = 6.0;
    let along = off(t * count);
    let (dx, dy) = (
        (s - 0.5) * STRAP.width() / 1.15,
        along * STRAP.height() / count / 1.15,
    );
    if m.fine(Rarity::Epic) {
        // A lozenge tooled round each stud; and on the best, the lines are
        // filled with gold.
        let lozenge = 1.0
            - smoothstep(
                0.02,
                0.06,
                ((s - 0.5).abs() * 3.0 + along.abs() * 1.7 - 0.78).abs(),
            );
        if m.fine(Rarity::Legendary) {
            let gold = warmly_lit(brass_by(x, y, 1253, 0.0, m), 0.9);
            leather = over(leather, gold, 0.92 * line.max(lozenge));
        } else {
            leather = lit(leather, 1.0 - 0.5 * lozenge);
        }
    }
    let k = rivet(dx, dy);
    if dx.hypot(dy) < 1.0 {
        warmly_lit(
            brass_by(x, y, 1252, 0.3 * smoothstep(0.6, 1.0, dx.hypot(dy)), m),
            k * 1.15,
        )
    } else {
        lit(leather, k)
    }
}

// ---------------------------------------------------------------------------
// The whole pictures.

fn great_helm(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let (w, h) = (GREAT_HELM.width(), GREAT_HELM.height());
    let dx = (s - 0.5) * w;
    let dy = (t - GREAT_HELM_EYES) * h;
    let arm = (dy.abs() - 1.9).max(dx.abs() - 14.0);
    let post = dx.abs() - 1.7;
    let d = arm.min(post);
    if d < 0.0 {
        // The cross, and the eyes cut through its arms.
        if dy.abs() < 0.85 && (2.6..11.5).contains(&dx.abs()) {
            return (scale(SOOT, 0.6), 0.0);
        }
        let edge = 1.0 - smoothstep(0.0, 0.6, -d);
        let up = if dx + dy < 0.0 { 0.35 } else { -0.35 };
        let mut k = 1.1 + up * edge;
        let (rx, ry) = (dx / 0.7, off(t * 5.0) * h / 5.0 / 0.7);
        k *= rivet(rx, ry);
        let low = edge.max(round_rivet(rx, ry) * f32::from(rx.hypot(ry) > 1.0));
        return warmly_lit(brass_by(x, y, 1262, 0.7 * low, m), k);
    }
    let seam = (t - 0.55) * h;
    let mut k = 0.95 - 0.25 * t;
    if seam > 0.0 {
        k *= 0.45 + 0.55 * smoothstep(0.0, 1.6, seam);
    } else if seam > -0.6 {
        k *= m.by([1.15, 1.35, 1.5, 1.55, 1.6]);
    }
    let mut low = 1.0 - smoothstep(0.0, 2.0, seam.abs());
    let mut heads = None;
    for (n, r, row) in [(16.0, 0.6, 0.49), (20.0, 0.55, 0.07), (20.0, 0.55, 0.94)] {
        let (rx, ry) = (off(s * n) * w / n / r, (t - row) * h / r);
        k *= rivet(rx, ry);
        low = low.max(round_rivet(rx, ry));
        if rx.hypot(ry) < 1.0 {
            heads = Some(fitting_by(x, y, 1263, 0.3, m));
        }
    }
    if let Some(head) = heads {
        return warmly_lit(head, 1.1 * k);
    }
    if (0.62..0.88).contains(&t) && (3.0..11.0).contains(&dx.abs()) {
        let (bx, by) = (off(dx.abs() / 2.0) * 2.0, off((t - 0.62) * 11.5) * h / 11.5);
        let hole = bx.hypot(by);
        if hole < 0.62 {
            return (scale(SOOT, 0.8), 0.0);
        }
        k *= 1.0 + 0.4 * (1.0 - smoothstep(0.6, 0.95, hole));
        low = low.max(1.0 - smoothstep(0.6, 1.3, hole));
    }
    // Knocked about, on a poor one.
    k *= 1.0 + m.by([0.5, 0.18, 0.0, 0.0, 0.0]) * (fbm(x, y, 12, 2, 1264) - 0.5);
    let skull = lit(steel(x, y, 1261, low, m), k);
    // A rule following the cross, and one under the crown's rivets.
    let mark = rule(d - 1.1, 0.12).max(rule((t - 0.14) * h, 0.12) * f32::from(d > 1.2));
    let skull = chased(skull, mark, (x, y), 1265, m);
    lit(skull, 1.0 - 0.45 * (1.0 - smoothstep(0.0, 1.2, d)))
}

fn breast(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let c = s - 0.5;
    let mut k = 1.0 - 1.1 * c * (1.0 - smoothstep(0.0, 0.5, c.abs()));
    k += m.by([0.15, 0.4, 0.55, 0.62, 0.7]) * (1.0 - smoothstep(0.0, 0.03, (c + 0.01).abs()));
    k *= 1.0 - 0.3 * smoothstep(0.7, 1.0, t);
    let sweep = 0.16 + 0.5 * c * c;
    let band = (t - sweep).abs();
    let down = (c.abs() - 0.2 - 0.12 * t).abs();
    // Damp gathers at the waist and in the cut lines.
    let waist = smoothstep(0.62, 1.0, t);
    let mut plate = steel(
        x,
        y,
        1271,
        (0.8 * waist).max(0.5 * (1.0 - smoothstep(0.02, 0.07, band))),
        m,
    );
    // The etching: rubbed out, crisp, or cut deep and laid with metal.
    let deep = m.by([0.35, 0.8, 1.0, 1.1, 1.0]);
    for (i, (d, wide)) in [(band, 0.045), (down.max(sweep - t), 0.03)]
        .into_iter()
        .enumerate()
    {
        let line = 1.0 - smoothstep(0.004, 0.018, (d - wide).abs());
        if m.fine(Rarity::Legendary) {
            plate = chased(plate, line, (x, y), 1273, m);
        } else {
            k *= 1.0 - 0.5 * deep * line;
        }
        if d < wide - 0.012 {
            let scroll = (x * 3.1).sin() * (y * 3.1 + 1.7 * (x * 1.6).sin()).sin();
            let on = smoothstep(-0.15, 0.25, scroll);
            // What is etched away is blackened, and what stands is metal.
            let ground = m.by([0.1, 0.24, 0.32, 0.55, 0.62]) * (1.0 - on);
            plate = lit(plate, 1.0 - ground);
            let laid = m.by([0.1, 0.3, 0.42, 0.85, 0.95]) * on;
            plate = over(plate, brass_by(x, y, 1274 + i as u32, 0.0, m), laid);
        }
    }
    let scored = m.by([0.75, 0.5, 0.12, 0.0, 0.0]);
    if scored > 0.0 {
        let (scratch, _) = strokes(x, y, 12, 1272, scored, 0.42, 0.35, (0.8, 0.5));
        k *= 1.0 + 0.28 * scratch;
    }
    k *= 1.0 + m.by([0.5, 0.15, 0.0, 0.0, 0.0]) * (fbm(x, y, 11, 2, 1276) - 0.5);
    lit(plate, k)
}

fn plaque(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let (dx, dy) = ((s - 0.5) * 2.0, (t - 0.5) * 2.0);
    let e = 1.0 - dx.abs().max(dy.abs());
    let r = dx.hypot(dy);
    let mut k = 1.0;
    let mut low = 0.0f32;
    if e < 0.2 {
        k *= if dx + dy < 0.0 { 1.3 } else { 0.7 };
        k *= 0.5 + 0.5 * smoothstep(0.0, 0.08, e);
        // A string of beads along the border, on a good one.
        let along = if dx.abs() > dy.abs() { dy } else { dx };
        let bead = (off(along * 5.0 + 0.5) / 0.34).hypot((e - 0.11) / 0.07);
        k *= 1.0 + m.by([0.0, 0.0, 0.2, 0.3, 0.34]) * (1.0 - smoothstep(0.5, 1.0, bead));
    } else {
        k *= 0.62 + 0.25 * smoothstep(0.2, 0.34, e);
        let a = dy.atan2(dx);
        let petal = 0.62 * (2.0 * a).cos().abs().powf(0.6);
        let on = 1.0 - smoothstep(petal - 0.08, petal, r);
        k *= 1.0 + m.by([0.35, 0.55, 0.65, 0.72, 0.78]) * on;
        // A vein cut down each petal.
        let vein = on * (1.0 - smoothstep(0.02, 0.07, dx.abs().min(dy.abs())));
        k *= 1.0 - m.by([0.0, 0.1, 0.24, 0.32, 0.36]) * vein;
        low = 1.0 - on;
    }
    k *= rivet(dx / 0.3, dy / 0.3);
    let metal = brass_by(x, y, 1281, 0.8 * low * f32::from(r > 0.3), m);
    // The sunk field is blacked behind a fine one's petals.
    let field = low * f32::from(r > 0.32) * m.by([0.2, 0.2, 0.28, 0.5, 0.45]);
    warmly_lit(covered(metal, [0.14, 0.1, 0.07], field), k)
}

fn fur(_: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let bend = m.by([3.4, 1.8, 1.4, 1.2, 1.0]) * (noise(x, y, 24, 1291) - 0.5);
    let lock = noise2(x + bend, y, 56, 14, 1292);
    let hair = noise2(x + bend, y, 128, 20, 1293);
    let mut k = 0.35 + 0.8 * lock * (0.6 + 0.8 * hair) + 0.2 * (1.0 - t);
    let mut col = m.by([
        [0.4, 0.34, 0.265],
        [0.54, 0.44, 0.32],
        [0.58, 0.465, 0.325],
        [0.61, 0.48, 0.325],
        [0.645, 0.5, 0.33],
    ]);
    if m.rarity == Rarity::Common {
        // Mangy: matted in clumps, and bald down to the hide in patches.
        let bald = patches(x, y, 13, 0.57, 1294);
        col = mix(col, [0.3, 0.235, 0.175], 0.85 * bald);
        k = lerp(k, 0.75, 0.7 * bald);
    }
    // Pale tips to the hairs of a prime pelt.
    let tips = m.by([0.0, 0.0, 0.14, 0.2, 0.26]) * smoothstep(0.55, 0.85, lock * hair * 1.6);
    soiled(
        (scale(col, k + tips), 0.08 * m.sheen * lock),
        x,
        y,
        12,
        1295,
        m,
    )
}

fn blazon(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let bend = (t - 0.5) * 1.6 - (0.5 - s) * 1.3;
    let across = bend.abs() - 0.2;
    let col = if across < 0.0 {
        m.by([
            [0.42, 0.375, 0.285],
            [0.57, 0.5, 0.36],
            [0.62, 0.54, 0.38],
            [0.65, 0.56, 0.385],
            [0.68, 0.585, 0.4],
        ])
    } else if bend < 0.0 {
        m.by([
            [0.245, 0.095, 0.08],
            [0.34, 0.09, 0.07],
            [0.38, 0.08, 0.06],
            [0.4, 0.075, 0.055],
            [0.42, 0.07, 0.05],
        ])
    } else {
        m.by([
            [0.135, 0.145, 0.165],
            [0.13, 0.165, 0.225],
            [0.125, 0.17, 0.245],
            [0.12, 0.17, 0.25],
            [0.115, 0.17, 0.26],
        ])
    };
    let col = scale(
        col,
        0.8 + 0.36 * fbm(x, y, 8, 3, 1301) + m.by([0.4, 0.25, 0.16, 0.11, 0.08]) * grit(x, y, 1302),
    );
    let mut board = (col, 0.12 * m.sheen);
    // The bend is edged, and the board bordered.
    let e = s.min(1.0 - s).min(1.8 * t.min(1.0 - t));
    let mark = rule(across * 7.0, 0.1).max(rule((e - 0.13) * BLAZON.width(), 0.1));
    if m.rarity == Rarity::Epic {
        board = over(
            board,
            warmly_lit(brass_by(x, y, 1305, 0.0, m), 0.95),
            0.85 * mark,
        );
    } else {
        board = chased(board, mark, (x, y), 1305, m);
    }
    let flaked = m.by([0.44, 0.58, 0.74, 9.0, 9.0]);
    let rubbed = m.by([1.0, 0.8, 0.4, 0.2, 0.12]) * (1.0 - smoothstep(0.03, 0.11, e));
    let bare = patches(x, y, 14, flaked, 1303).max(rubbed);
    let hide = lit(hide_by(x, y, 1304, m), 1.2);
    let board = over(board, hide, 0.92 * bare);
    lit(board, 0.55 + 0.45 * smoothstep(0.0, 0.08, e))
}
