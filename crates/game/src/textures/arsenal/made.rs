//! The arsenal's patches, painted by hand for each rarity
//! ([`makes`](super::super::makes)): every one of them, since a weapon is
//! what the player looks at from one end of the game to the other. Each is
//! laid out as the plain one is, since the same models wear it, and is the
//! same bark, horn or bamboo in another state: weathered and split, or
//! scraped, oiled, bound and gilded.

use super::super::{
    gear::made::{panel, watered},
    makes::*,
};
use super::*;
use crate::items::Rarity;

/// The weapons' sheet (see [`arsenal`]) as a thing of `rarity` has it.
pub fn arsenal_made(rarity: Rarity) -> Image {
    sheet_made(plain, &BY_HAND, rarity, 0x5708)
}

/// Every patch with its painter.
pub(in crate::textures) const BY_HAND: [(Rect, ByHand); 16] = [
    (BACKED, backed),
    (RIND, bark),
    (RUNES, runes),
    (SKULL, skull),
    (GILT, gilt),
    (STONE, stone),
    (BAMBOO, bamboo),
    (HOOPED, hooped),
    (ENDGRAIN, endgrain),
    (HORN, horn),
    (CORD, cord),
    (SCALES, scales),
    (CASE, case),
    (FEATHER, feather),
    (TASSEL, tassel),
    (ETCHED, etched),
];

/// The dark of a notch, a crack or a hole.
const GAP: [f32; 3] = [0.085, 0.072, 0.06];

// ---------------------------------------------------------------------------
// Steel.

fn backed(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let (w, h) = (BACKED.width(), BACKED.height());
    let (u, v) = (s * w, t * h);
    let shoulder =
        BACKED_BEVEL + m.by([0.026, 0.014, 0.007, 0.003, 0.0]) * (noise(y, 11.0, 24, 1203) - 0.5);
    // The fuller under the spine, where the plain blade has it.
    let c = (s - 0.76) / 0.07;
    let run = smoothstep(0.24, 0.3, t) * (1.0 - smoothstep(0.95, 0.97, t));
    let wall = m.by([0.62, 0.7, 0.76, 0.8, 0.82]);
    let groove = (1.0 - smoothstep(wall, 1.0, c.abs())) * run;
    let low = (0.8 * groove)
        .max(smoothstep(0.8, 1.0, t))
        .max(0.4 * (1.0 - smoothstep(0.0, 0.05, s)))
        .max(0.35 * smoothstep(0.9, 1.0, s));
    let mut steel = steel_by(y * 1.5, x * 1.5, 1201, low, m);
    let mut k = m.by([0.76, 0.75, 0.74, 0.73, 0.72]);
    if s < shoulder {
        // The bevel, brighter all the way to its honed edge.
        let score = noise2(x, y + 0.35 * x, 3, 110, 1204);
        k *= m.by([1.12, 1.2, 1.24, 1.25, 1.26]);
        k *= 1.0 + m.by([0.2, 0.15, 0.1, 0.07, 0.05]) * (score - 0.5);
        k *= 1.0 + m.by([-0.08, 0.0, 0.05, 0.07, 0.09]) * (1.0 - s / shoulder);
        k *=
            1.0 - m.by([0.18, 0.2, 0.24, 0.26, 0.28]) * (1.0 - smoothstep(0.0, 0.03, shoulder - s));
        k *= 1.0 + m.by([-0.14, 0.12, 0.2, 0.24, 0.28]) * (1.0 - smoothstep(0.016, 0.04, s));
    } else {
        k *= 0.85 - 0.14 * smoothstep(0.7, 1.0, s);
        k *= 1.0 - groove * (0.38 - 0.24 * c);
        // Light along the shoulder, along the lip of the fuller and down
        // the back.
        let line = 1.0 - smoothstep(0.01, 0.035, s - shoulder);
        k *= 1.0 + m.by([0.0, 0.12, 0.36, 0.44, 0.52]) * line;
        let lip = (1.0 - smoothstep(0.0, 0.22, (c - 1.0).abs())) * run;
        let back = smoothstep(0.965, 0.985, s);
        k *= 1.0 + m.by([0.0, 0.05, 0.16, 0.2, 0.24]) * lip.max(back);
        if m.rarity == Rarity::Epic {
            let figure = watered(y, x, 1206) * (1.0 - 0.6 * groove);
            k *= 1.0 + 0.085 * figure;
            steel.1 *= 0.94 + 0.12 * figure;
        }
        steel.1 *= 1.0 - 0.45 * groove;
    }
    let mut blade = lit(steel, k);
    if m.rarity == Rarity::Common {
        let bite = 0.12 * notch(v, 6.0, 0.66, 1205);
        let burr = 1.0 - smoothstep(0.0, 0.03, (s - bite - 0.016).abs());
        blade = lit(blade, 1.0 + 0.28 * burr * f32::from(bite > 0.012));
        let gone = f32::from(bite > 0.0) * (1.0 - smoothstep(bite - 0.018, bite + 0.008, s));
        blade = covered(blade, GAP, 0.92 * gone);
        let spot = cells(x, y, 34, 1207);
        if rand(spot.id, 0, 1207) < 0.4 {
            let drop = 1.0 - smoothstep(0.09, 0.15, spot.f1);
            blade = covered(blade, DRIED, 0.8 * drop * (1.0 - smoothstep(0.12, 0.45, t)));
        }
    }
    if m.fine(Rarity::Epic) {
        // A line under the shoulder for the blade's whole length, and a
        // plaited panel between it and the fuller at the foot.
        let (v0, v1) = (0.862 * h, 0.955 * h);
        let line = rule(u - (BACKED_BEVEL * w + 1.5), 0.1) * f32::from(t > 0.13 && v < v0);
        let (a, b) = (BACKED_BEVEL * w + 1.2, 0.68 * w);
        let mark = line.max(panel(v, (v0, v1), u - (a + b) / 2.0, (b - a) / 2.0));
        blade = chased(blade, mark, (x, y), 1208, m);
    }
    if m.fine(Rarity::Rare) {
        lit(blade, 1.0 - 0.4 * smoothstep(0.978, 1.0, t))
    } else {
        let forged = lit(iron_by(x * 2.0, y * 2.0, 1209, 1.0, m), 1.15);
        over(blade, forged, smoothstep(0.96, 1.0, t))
    }
}

fn etched(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let (w, h) = (ETCHED.width(), ETCHED.height());
    let shoulder =
        ETCHED_BEVEL + m.by([0.024, 0.012, 0.006, 0.003, 0.0]) * (noise(x, y, 14, 1361) - 0.5);
    let eye = smoothstep(0.76, 1.0, s);
    let low =
        (0.8 * eye).max(0.6 * smoothstep(shoulder - 0.08, shoulder, s) * f32::from(s < shoulder));
    let steel = lit(
        steel_by(x * 2.0, y * 2.0, 1362, low, m),
        m.by([1.22, 1.06, 0.98, 0.95, 0.92]),
    );
    if s < shoulder {
        let mut k =
            1.08 + m.by([0.24, 0.18, 0.12, 0.08, 0.06]) * (noise2(x, y, 3, 120, 1363) - 0.5);
        k *= 1.0 - 0.26 * smoothstep(shoulder - 0.08, shoulder - 0.02, s);
        k *= 1.0
            + m.by([0.0, 0.1, 0.38, 0.48, 0.56]) * smoothstep(shoulder - 0.02, shoulder - 0.006, s);
        k *= 1.0 + m.by([-0.14, 0.08, 0.12, 0.15, 0.18]) * (1.0 - smoothstep(0.015, 0.045, s));
        let mut bevel = lit(steel, k);
        if m.rarity == Rarity::Common {
            let bite = 0.1 * notch(t * h, 6.0, 0.66, 1364);
            let gone = f32::from(bite > 0.0) * (1.0 - smoothstep(bite - 0.016, bite + 0.008, s));
            bevel = covered(bevel, GAP, 0.92 * gone);
        }
        return bevel;
    }
    // Two cords plaited down the cheek inside a drawn border, where the
    // plain bit has them: eaten half away on a poor one; standing bright
    // out of a blackened ground on a good one, in brass and then in gold.
    let mut cheek = lit(steel, m.by([0.72, 0.72, 0.7, 0.68, 0.68]));
    let v = (s - 0.56) / 0.2;
    let from = t * h;
    let knot = plait(t * 6.0 - 0.36, v / 1.25);
    let inside = v.abs() < 1.15 && (0.06..0.94).contains(&t);
    let faint = m.by([0.45, 0.85, 1.0, 1.0, 1.0]);
    if inside {
        cheek = lit(
            cheek,
            1.0 + faint * (m.by([-0.3, -0.38, -0.46, -0.6, -0.66]) + 0.72 * knot),
        );
        if knot > 0.0 {
            let cord = warmly_lit(
                brass_by(x, y, 1368, 0.3 * (1.0 - knot), m),
                0.62 + 0.5 * knot,
            );
            let metal = m.by([0.12, 0.3, 0.42, 0.95, 1.0]);
            cheek = over(cheek, cord, metal * smoothstep(0.35, 0.7, knot));
        }
    }
    let frame = ((v.abs() - 1.25) * 0.2 * w).abs();
    let ends = (from - 0.045 * h).abs().min((0.955 * h - from).abs());
    let border = rule(frame, 0.14) * f32::from((0.045..0.955).contains(&t));
    let border = border.max(rule(ends, 0.14) * f32::from(v.abs() < 1.25));
    cheek = if m.fine(Rarity::Legendary) {
        chased(cheek, border, (x, y), 1369, m)
    } else {
        lit(cheek, 1.0 - 0.55 * faint * border)
    };
    // Its outer edges dressed.
    let edge = from.min(h - from);
    lit(
        cheek,
        1.0 + m.by([0.0, 0.0, 0.18, 0.24, 0.3]) * (1.0 - smoothstep(0.3, 1.1, edge)),
    )
}

fn gilt(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let e = t.min(1.0 - t);
    // Beads and a scroll, as on the plain one: rubbed nearly flat on a poor
    // one, crisp on a good one.
    let worn = m.by([0.62, 0.85, 1.0, 1.1, 1.2]);
    if e < 0.16 {
        let f = (s * 9.0).rem_euclid(1.0) - 0.5;
        let (on, light) = rivet(f * 2.3, (e - 0.08) * 26.0, 1.0);
        let k = if on > 0.0 {
            0.55 + 0.6 * light
        } else {
            0.5 * light
        };
        let k = k * (1.0 + 0.5 * (1.0 - smoothstep(0.0, 0.014, (e - 0.15).abs())));
        let low = if on > 0.0 { 0.0 } else { 0.8 };
        return warmly_lit(brass_by(x, y, 1252, low, m), 1.0 + worn * (k - 1.0));
    }
    let v = (t - 0.5) / 0.34;
    let vine = v - 0.55 * (s * TAU * 2.0).sin();
    let stem = 1.0 - smoothstep(0.1, 0.2, vine.abs());
    let curl = ((s * 4.0).rem_euclid(1.0) - 0.5) * 1.5;
    let side = if (s * 4.0).rem_euclid(2.0) < 1.0 {
        -0.35
    } else {
        0.35
    };
    let r = curl.hypot(v - side);
    let leaf = 1.0 - smoothstep(0.05, 0.12, (r - 0.3).abs());
    // A berry in every curl, on a better one.
    let berry = m.by([0.0, 0.0, 0.6, 1.0, 1.0]) * (1.0 - smoothstep(0.07, 0.14, r));
    let cut = stem.max(leaf).max(berry);
    let metal = brass_by(x, y, 1252, 1.0 - cut, m);
    // The ground is sunk and blacked, so that the scroll stands out of it.
    let ground = m.by([0.12, 0.3, 0.45, 0.58, 0.54]) * (1.0 - cut);
    let metal = covered(metal, [0.13, 0.095, 0.065], ground);
    warmly_lit(metal, 1.0 + worn * (0.84 + 0.4 * cut - 1.0))
}

// ---------------------------------------------------------------------------
// Wood.

fn bark(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let g = grit(x, y, 1221);
    let mut bend = 0.0;
    let mut knot = 9.0f32;
    for (ks, kt) in [(0.36, 0.27), (0.68, 0.7)] {
        let (dx, dy) = ((s - ks) * 2.2, (t - kt) * 3.4);
        let near = (-7.0 * (dx * dx + dy * dy)).exp();
        bend += 0.05 * near * (dx * 9.0).clamp(-1.0, 1.0);
        knot = knot.min(dx.hypot(dy));
    }
    let seam = smoothstep(0.0, 0.12, s.min(1.0 - s));
    let wander = 0.07 * (noise(x, y, 14, 1222) - 0.5) * seam;
    let f = ((s + bend + wander) * 9.0).rem_euclid(1.0);
    let ridge = ((s + bend + wander) * 9.0).floor().rem_euclid(9.0) as u32;
    let step = t * 7.0 + 5.0 * rand(ridge, 3, 1225);
    let gap = step - step.floor();
    let plate = rand(ridge, step.floor() as u32, 1226);
    // Gaping and flaking away on a rotten club; closed, rubbed smooth and
    // oiled on one that has been cared for.
    let wide = m.by([0.3, 0.2, 0.17, 0.15, 0.14]);
    let furrow = 1.0 - smoothstep(0.0, wide, f.min(1.0 - f));
    let split = 1.0 - smoothstep(0.0, m.by([0.18, 0.13, 0.1, 0.09, 0.08]), gap.min(1.0 - gap));
    let (dark, pale) = m.by([
        ([0.185, 0.17, 0.15], [0.32, 0.295, 0.26]),
        ([0.25, 0.21, 0.17], [0.4, 0.335, 0.265]),
        ([0.27, 0.215, 0.16], [0.42, 0.335, 0.24]),
        ([0.29, 0.215, 0.145], [0.45, 0.335, 0.22]),
        ([0.32, 0.225, 0.145], [0.49, 0.35, 0.22]),
    ]);
    let mut col = mix(dark, pale, plate);
    let k = 1.18
        - 0.5 * f
        - m.by([0.72, 0.6, 0.56, 0.54, 0.54]) * furrow
        - m.by([0.55, 0.4, 0.32, 0.26, 0.22]) * split * (1.0 - furrow)
        + m.by([0.6, 0.42, 0.28, 0.2, 0.15]) * g;
    // The crown of each ridge, burnished by the hand.
    let crown = 1.0 - smoothstep(0.0, 0.3, (f - 0.38).abs());
    let k = k + m.by([0.0, 0.0, 0.08, 0.13, 0.18]) * crown;
    let mut shine = 0.3 * m.sheen * crown * (1.0 - split);
    if m.rarity == Rarity::Common {
        // Whole plates have come away, and the grubs have been at the wood.
        if rand(ridge, step.floor() as u32, 1227) < 0.22 {
            col = [0.4, 0.35, 0.28];
        }
        let hole = cells(x, y, 40, 1228);
        if rand(hole.id, 0, 1228) < 0.16 {
            col = mix(col, GAP, 0.9 * (1.0 - smoothstep(0.14, 0.24, hole.f1)));
        }
    }
    col = scale(col, k.max(0.26));
    let moss = patches(x, y, 9, m.by([0.52, 0.64, 9.0, 9.0, 9.0]), 1224);
    col = mix(col, scale(MOSS, 0.8), 0.55 * moss);
    let heart = 1.0 - smoothstep(0.08, 0.15, knot);
    col = mix(col, scale(SOOT, 1.6), 0.8 * heart);
    shine *= (1.0 - moss) * (1.0 - heart);
    let bark = (col, shine);
    if m.fine(Rarity::Epic) {
        // Each knot stopped with metal: a stud with a ring round it.
        let stud = 1.0 - smoothstep(0.075, 0.095, knot);
        let ring = 1.0 - smoothstep(0.012, 0.03, (knot - 0.135).abs());
        let metal = brass_by(x, y, 1229, 0.0, m);
        let k = 1.15 - 4.0 * knot.min(0.1) + 0.3 * ring;
        return over(
            lit(bark, 1.0 - 0.3 * (1.0 - smoothstep(0.15, 0.22, knot))),
            warmly_lit(metal, k * 0.9),
            stud.max(ring),
        );
    }
    bark
}

fn runes(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let g = grit(x, y, 1231);
    let mut wood = timber_made(y * 0.7, x * 0.7, 0.0, 40.0, (3, 1232), m);
    wood = lit(wood, 1.02);
    let e = s.min(1.0 - s);
    let edge = 1.0 - smoothstep(0.06, 0.1, e);
    wood = lit(wood, 1.0 + edge * if s < 0.5 { 0.35 } else { -0.35 });
    let row = t * 4.0;
    let (n, f) = (row.floor(), row - row.floor());
    let letter = LETTERS[(n as usize * 5 + 1) % LETTERS.len()];
    let (u, v) = ((s - 0.5) / 0.62 + 0.5, (f - 0.13) / 0.74);
    let near = |du: f32, dv: f32| {
        letter
            .iter()
            .map(|&(a, b)| stroke(u + du, v + dv, a, b))
            .fold(9.0, f32::min)
    };
    let d = near(0.0, 0.0);
    let cut = 1.0 - smoothstep(0.055, m.by([0.13, 0.11, 0.1, 0.1, 0.1]), d);
    let lip = 1.0 - smoothstep(0.05, 0.12, near(-0.09, -0.07));
    let bright = m.by([0.15, 0.4, 0.45, 0.45, 0.4]);
    wood = lit(wood, 1.0 + bright * lip * (1.0 - cut));
    // What is left in the cuts: dirt on a poor stave, a cold grey dust on a
    // sound one, and a lining of metal, with the dust along its floor, on a
    // fine one.
    let dust = smoothstep(0.35, 0.7, noise(x, y, 18, 1233));
    let floor = mix(
        scale(SOOT, 1.2),
        [0.4, 0.5, 0.52],
        m.by([0.04, 0.3, 0.42, 0.5, 0.5]) + m.by([0.1, 0.5, 0.5, 0.4, 0.4]) * dust,
    );
    if !m.fine(Rarity::Epic) {
        return lit(covered(wood, floor, 0.92 * cut), 1.0 + 0.2 * g);
    }
    let bed = lit(wood, 1.0 - 0.6 * (1.0 - smoothstep(0.12, 0.16, d)));
    let metal = brass_by(x, y, 1234, 0.0, m);
    let lined = over(
        bed,
        warmly_lit(metal, 1.12 - 3.0 * (d - 0.05).max(0.0)),
        1.0 - smoothstep(0.09, 0.125, d),
    );
    let lined = covered(lined, floor, 0.85 * (1.0 - smoothstep(0.02, 0.045, d)));
    if m.fine(Rarity::Legendary) {
        // And a gold line down either side of the column.
        return chased(
            lined,
            rule((e - 0.125) * RUNES.width(), 0.1),
            (x, y),
            1235,
            m,
        );
    }
    lined
}

fn hooped(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let e = t.min(1.0 - t);
    if e < HOOPED_BAND {
        // The hoop, of the thing's own fitting metal, and its rivets.
        let near = e.min(HOOPED_BAND - e);
        let f = (s * 8.0).rem_euclid(1.0) - 0.5;
        let (on, k) = rivet(f * 2.0, (e - HOOPED_BAND * 0.5) * 18.0, 0.62);
        let r = (f * 2.0).hypot((e - HOOPED_BAND * 0.5) * 18.0) / 0.62;
        let low = (1.0 - smoothstep(1.0, 2.0, r)).max(1.0 - smoothstep(0.0, 0.05, near));
        let metal = fitting_by(x * 1.4, y * 1.4, 1281, low, m);
        let edge = 1.0 - smoothstep(0.0, 0.035, near);
        let up = (e < HOOPED_BAND * 0.5) == (t < 0.5);
        let k = if on > 0.0 { 0.6 + 0.8 * k } else { k };
        let mut hoop = warmly_lit(
            metal,
            k * if up {
                1.0 + 0.4 * edge
            } else {
                1.0 - 0.4 * edge
            },
        );
        if m.fine(Rarity::Epic) {
            // Two lines turned in it.
            let line = 1.0 - smoothstep(0.004, 0.018, (near - 0.045).abs());
            hoop = lit(hoop, 1.0 - 0.45 * line);
        }
        return hoop;
    }
    let wood = timber_made(y * 0.8, x * 0.8, 0.0, 60.0, (5, 1282), m);
    let under = 1.0 - smoothstep(HOOPED_BAND, HOOPED_BAND + 0.08, e);
    let bruise = patches(x, y, 14, m.by([0.5, 0.6, 0.72, 0.9, 9.0]), 1283);
    let mut wood = lit(
        wood,
        m.by([1.1, 1.1, 1.03, 1.02, 1.0]) * (1.0 - 0.45 * under) * (1.0 - 0.32 * bruise),
    );
    if m.wear > 0.3 {
        // Rust has wept from the rivets down the wood.
        let f = (s * 8.0).rem_euclid(1.0) - 0.5;
        let run = (1.0 - smoothstep(0.05, 0.3, f.abs()))
            * (1.0 - smoothstep(HOOPED_BAND, HOOPED_BAND + 0.22, e))
            * smoothstep(0.3, 0.6, noise2(x, y, 60, 8, 1284));
        wood = covered(wood, [0.16, 0.1, 0.07], 0.8 * m.wear * run);
    }
    wood
}

fn endgrain(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let g = grit(x, y, 1291);
    let (dx, dy) = ((s - 0.53) * 2.0, (t - 0.47) * 2.0);
    let r = dx.hypot(dy) * (1.0 + 0.1 * (noise(x, y, 10, 1292) - 0.5));
    let ring = (r * 26.0).sin() * 0.5 + 0.5;
    let (dark, pale) = m.by([
        ([0.29, 0.26, 0.225], [0.43, 0.395, 0.34]),
        ([0.34, 0.265, 0.19], [0.46, 0.375, 0.25]),
        ([0.33, 0.245, 0.165], [0.49, 0.385, 0.25]),
        ([0.365, 0.265, 0.17], [0.565, 0.435, 0.275]),
        ([0.34, 0.235, 0.145], [0.545, 0.41, 0.25]),
    ]);
    let mut col = mix(
        dark,
        pale,
        m.by([0.35, 0.3, 0.25, 0.2, 0.15]) + m.by([0.4, 0.5, 0.6, 0.7, 0.75]) * ring,
    );
    let a = dy.atan2(dx);
    let open = m.by([0.075, 0.045, 0.026, 0.0, 0.0]);
    if open > 0.0 {
        let long = m.by([1.15, 1.0, 0.6, 0.0, 0.0]);
        for (at, reach) in [(0.4f32, 0.9f32), (2.3, 0.7), (-1.6, 0.8), (-2.7, 0.5)] {
            let off = (a - at + PI).rem_euclid(TAU) - PI;
            let line = 1.0 - smoothstep(0.4 * open, open, (off * r).abs());
            let reach = reach * long;
            col = scale(
                col,
                1.0 - 0.8 * line * (1.0 - smoothstep(reach - 0.1, reach, r)),
            );
        }
    }
    let dent = cells(x, y, 26, 1293);
    let k = 1.0 - m.by([0.34, 0.25, 0.1, 0.04, 0.0]) * (1.0 - smoothstep(0.1, 0.4, dent.f1))
        + m.by([0.42, 0.28, 0.18, 0.12, 0.09]) * g;
    let face = (
        scale(col, k * (1.0 - 0.45 * smoothstep(0.75, 1.0, r))),
        0.3 * m.sheen,
    );
    let face = soiled(face, x, y, 10, 1294, m);
    // A ring let in near the rim, and a plug at the heart.
    let units = 0.5 * ENDGRAIN.width();
    let mark = rule((dx.hypot(dy) - 0.72) * units, 0.22).max(rule(r * units, 0.9));
    chased(face, mark, (x, y), 1295, m)
}

fn bamboo(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let g = grit(x, y, 1271);
    let n = t * BAMBOO_NODES - 0.5;
    let from = n - n.round();
    let fibre = noise2(x, y, 90, 5, 1272);
    let tone = 0.5 * fbm(x, y, 8, 3, 1273) + 0.3 * (s * TAU).cos().abs();
    let (pale, dark) = m.by([
        ([0.4, 0.375, 0.3], [0.275, 0.27, 0.215]),
        ([0.5, 0.42, 0.245], [0.38, 0.345, 0.195]),
        ([0.55, 0.445, 0.24], [0.43, 0.35, 0.185]),
        ([0.61, 0.475, 0.24], [0.46, 0.355, 0.175]),
        ([0.66, 0.495, 0.235], [0.485, 0.355, 0.165]),
    ]);
    let mut col = mix(pale, dark, tone);
    let mut k = 0.86
        + m.by([0.4, 0.26, 0.2, 0.15, 0.12]) * (fibre - 0.5)
        + m.by([0.32, 0.2, 0.13, 0.09, 0.06]) * g;
    let ridge = 1.0 - smoothstep(0.0, 0.05, (from + 0.025).abs());
    let scar = 1.0 - smoothstep(0.0, 0.028, (from - 0.035).abs());
    k *= 1.0 + 0.35 * ridge;
    k *= 1.0 - 0.7 * scar;
    // Scorched below each joint: smeared on a poor pole, a clean dark band
    // on one toasted over the coals to harden it.
    let burnt = (1.0 - smoothstep(0.03, 0.22, from.abs())) * 0.6;
    col = mix(
        col,
        m.by([
            [0.16, 0.145, 0.12],
            scale(BARK, 0.9),
            [0.27, 0.17, 0.095],
            [0.25, 0.145, 0.08],
            [0.24, 0.13, 0.07],
        ]),
        burnt,
    );
    let mut cane = (scale(col, k), 0.36 * m.sheen * (1.0 - scar));
    if m.rarity == Rarity::Common {
        // Split along its length, and mouldy.
        let c = noise2(x, y, 9, 2, 1274);
        let open = contour(c, 0.01, 0.045) * smoothstep(0.4, 0.55, noise2(x, y, 6, 6, 1275));
        cane = covered(cane, GAP, 0.85 * open);
        cane = covered(
            cane,
            [0.17, 0.175, 0.13],
            0.6 * patches(x, y, 12, 0.54, 1276),
        );
    }
    // Drawn up with lines of metal above and below each joint.
    let units = BAMBOO.height() / BAMBOO_NODES;
    let mark = rule((from + 0.1) * units, 0.18).max(rule((from - 0.1) * units, 0.18));
    chased(cane, mark, (x, y), 1277, m)
}

fn case(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let (cx, cy) = (s.min(1.0 - s) * 1.5, t.min(1.0 - t));
    let e = cx.min(cy);
    if cx + cy < 0.34 {
        let k = 0.95 - 0.4 * smoothstep(0.28, 0.34, cx + cy);
        let (on, light) = rivet((cx - 0.1) * 14.0, (cy - 0.1) * 14.0, 0.8);
        let k = k * if on > 0.0 { 0.6 + 0.7 * light } else { light };
        let low = smoothstep(0.24, 0.34, cx + cy);
        return warmly_lit(brass_by(x, y, 1331, low, m), k);
    }
    let board = if t < 0.5 { 7 } else { 8 };
    let mut wood = lit(
        timber_made(x * 0.8, y * 0.8, 0.0, 30.0, (board, 1332), m),
        1.05,
    );
    let joint = 1.0 - smoothstep(0.0, m.by([0.05, 0.03, 0.02, 0.016, 0.014]), (t - 0.5).abs());
    wood = lit(wood, 1.0 - 0.6 * joint);
    let slot = ((s - 0.5).abs() - 0.22).max((t - 0.5).abs() - 0.07);
    // A plate round the slot, on a better one.
    if m.fine(Rarity::Rare) && slot < 0.05 {
        let k = 0.85 + 0.3 * (1.0 - smoothstep(0.0, 0.02, (slot - 0.035).abs()));
        wood = warmly_lit(brass_by(x, y, 1333, 0.0, m), k);
    }
    let wood = covered(wood, scale(SOOT, 1.2), 1.0 - smoothstep(-0.02, 0.02, slot));
    lit(wood, 1.0 - 0.35 * (1.0 - smoothstep(0.0, 0.06, e)))
}

// ---------------------------------------------------------------------------
// Bone, horn, stone and skin.

fn skull(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let g = grit(x, y, 1241);
    let stain = fbm(x, y, 12, 3, 1242);
    let brown = m.by([
        [0.33, 0.26, 0.175],
        [0.46, 0.38, 0.25],
        [0.55, 0.47, 0.32],
        [0.6, 0.52, 0.37],
        [0.62, 0.55, 0.4],
    ]);
    let clean = scale(BONE, m.by([0.74, 0.85, 0.9, 0.94, 0.98]));
    let from = m.by([0.32, 0.44, 0.48, 0.5, 0.52]);
    let mut col = mix(
        clean,
        brown,
        m.by([0.35, 0.25, 0.2, 0.16, 0.14]) + 0.55 * smoothstep(from, 0.75, stain),
    );
    let u = (s - 0.5) * 2.0;
    col = scale(col, 1.05 - 0.4 * u * u);
    let mut dark = 0.0f32;
    let (ex, ey) = (u.abs() - 0.44, t - 0.47);
    let socket = (ex / 0.3).hypot((ey - 0.12 * ex) / 0.13);
    dark = dark.max(1.0 - smoothstep(0.82, 1.05, socket));
    let brow = 1.0 - smoothstep(0.0, 0.05, (ey + 0.17 - 0.1 * ex).abs());
    col = scale(col, 1.0 + m.by([0.12, 0.18, 0.2, 0.22, 0.24]) * brow);
    let nose = u.abs() - 0.15 * smoothstep(0.56, 0.7, t);
    if (0.56..0.72).contains(&t) {
        dark = dark.max(1.0 - smoothstep(-0.03, 0.02, nose));
    }
    let cheek = smoothstep(0.55, 0.8, u.abs()) * smoothstep(0.6, 0.7, t);
    col = scale(col, 1.0 - 0.45 * cheek);
    let mut tooth = None;
    if t > 0.78 && u.abs() < 0.62 {
        let f = (u * 6.0).rem_euclid(1.0);
        let gap = 1.0 - smoothstep(0.0, 0.16, f.min(1.0 - f));
        let bite = 1.0 - smoothstep(0.0, 0.018, (t - 0.895).abs());
        dark = dark.max(0.85 * gap.max(bite));
        tooth = Some(((u * 6.0).floor() as i32 + 8) as u32 + if t < 0.895 { 0 } else { 32 });
    }
    let wander = 0.12 * (noise(x, y, 40, 1243) - 0.5);
    let crack = contour(
        0.5 + (s - 0.62) + wander,
        m.by([0.01, 0.004, 0.003, 0.003, 0.012]),
        m.by([0.034, 0.018, 0.013, 0.013, 0.026]),
    ) * (1.0 - smoothstep(0.2, 0.33, t));
    let k = 1.0 + m.by([0.34, 0.22, 0.15, 0.11, 0.08]) * g;
    let mut bone = (scale(col, k), 0.33 * m.sheen);
    if m.rarity == Rarity::Common {
        // A second crack over the brow, and teeth gone from the jaw.
        let other = contour(
            0.5 + (t - 0.19) + 0.5 * wander + 0.12 * (s - 0.3),
            0.004,
            0.022,
        );
        dark = dark.max(0.75 * other * f32::from(s < 0.55));
        if tooth.is_some_and(|n| rand(n, 1, 1244) < 0.3) {
            dark = dark.max(0.9);
        }
    }
    let legendary = m.fine(Rarity::Legendary);
    if !legendary {
        dark = dark.max(m.by([0.85, 0.7, 0.5, 0.35, 0.0]) * crack);
    }
    bone = covered(bone, [0.07, 0.055, 0.045], dark);
    if legendary {
        // The crack mended with gold, the sockets rimmed with it, and one
        // tooth of it.
        let gold = brass_by(x, y, 1245, 0.0, m);
        let rim = 1.0 - smoothstep(0.05, 0.13, (socket - 1.08).abs());
        bone = over(
            bone,
            warmly_lit(gold, 1.0),
            smoothstep(0.3, 0.8, crack).max(rim),
        );
        if tooth == Some(9) {
            bone = over(bone, warmly_lit(gold, 1.05), 0.9 * (1.0 - dark));
        }
    }
    bone
}

fn stone(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let g = grit(x, y, 1261);
    let e = s.min(1.0 - s).min(t.min(1.0 - t));
    let tone = 0.25 + 0.4 * fbm(x, y, 7, 4, 1262);
    let mut col = mix(scale(SLATE, 1.25), ASH, tone);
    col = scale(col, m.by([0.88, 0.95, 0.96, 0.97, 0.98]));
    // Pecked all over by the mason's point, and rubbed smooth again on a
    // better one.
    let peck = cells(x, y, 30, 1263);
    let rough = m.by([1.35, 1.0, 0.6, 0.35, 0.18]);
    let pit = 1.0 - smoothstep(0.1, 0.34, peck.f1);
    let mut k = 0.95 - rough * (0.22 * pit - 0.1 * (peck.off.0 + peck.off.1))
        + m.by([0.46, 0.34, 0.24, 0.17, 0.13]) * g;
    let chip = smoothstep(
        m.by([0.48, 0.56, 0.7, 0.9, 0.9]),
        m.by([0.54, 0.62, 0.76, 1.0, 1.0]),
        fbm(x, y, 16, 2, 1264),
    );
    k *= 1.0 + m.by([0.2, 0.3, 0.32, 0.34, 0.36]) * (1.0 - smoothstep(0.05, 0.13, e));
    k *= 1.0 - m.by([0.55, 0.3, 0.2, 0.0, 0.0]) * chip * (1.0 - smoothstep(0.08, 0.2, e));
    let cracked = m.by([0.72, 0.45, 0.15, 0.0, 0.0]);
    if cracked > 0.0 {
        let c = fbm(x, y, 5, 3, 1265);
        k *= 1.0
            - cracked
                * contour(
                    c,
                    m.by([0.01, 0.004, 0.003, 0.0, 0.0]),
                    m.by([0.034, 0.02, 0.012, 1.0, 1.0]),
                );
    }
    let foul = patches(x, y, 9, m.by([0.52, 0.64, 0.8, 9.0, 9.0]), 1266);
    col = mix(col, mix(UMBER, MOSS, 0.4 * m.wear), 0.55 * foul);
    let face = (scale(col, k), 0.24 * m.sheen * (1.0 - 0.6 * pit * rough));
    // Drafted lines inside the margin, crossing at the corners.
    let units = STONE.width();
    let mark = rule((e - 0.17) * units, 0.16).max(rule((e - 0.225) * units, 0.02) * 0.7);
    if m.rarity == Rarity::Rare {
        return lit(face, 1.0 - 0.35 * mark);
    }
    chased(face, mark, (x, y), 1267, m)
}

fn horn(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let g = grit(x, y, 1301);
    let fibre = noise2(x, y, 100, 6, 1302);
    let (pale, dark) = m.by([
        ([0.36, 0.315, 0.245], [0.17, 0.15, 0.125]),
        ([0.47, 0.39, 0.275], [0.17, 0.137, 0.108]),
        ([0.52, 0.425, 0.285], [0.165, 0.127, 0.097]),
        ([0.55, 0.445, 0.29], [0.16, 0.117, 0.088]),
        ([0.59, 0.475, 0.305], [0.155, 0.108, 0.08]),
    ]);
    let mut col = mix(
        pale,
        dark,
        smoothstep(0.25, 0.95, t + 0.2 * (fbm(x, y, 9, 3, 1303) - 0.5)),
    );
    let wave = (t.powf(0.8) * 13.0 + 0.12 * (s * TAU * 2.0).sin()) * TAU;
    let ring = wave.sin() * (1.0 - smoothstep(0.5, 0.8, t));
    col = scale(
        col,
        0.9 + m.by([0.36, 0.3, 0.24, 0.2, 0.18]) * ring
            + m.by([0.5, 0.36, 0.26, 0.2, 0.16]) * (fibre - 0.5)
            + m.by([0.36, 0.25, 0.16, 0.11, 0.08]) * g,
    );
    // The light goes into polished horn, and runs along it in a band.
    let band = (s * TAU).cos() * smoothstep(0.1, 0.8, t);
    col = scale(col, 1.0 + m.by([0.08, 0.22, 0.3, 0.36, 0.42]) * band);
    let mut horn = (col, 0.4 * m.sheen * (0.75 + 0.25 * ring));
    if m.rarity == Rarity::Common {
        // Dirt packed in the rings, flakes lifted, and splits up from the
        // base.
        horn = covered(horn, GRIME, 0.6 * smoothstep(0.2, 0.9, -ring));
        let flake = patches(x, y, 10, 0.58, 1304);
        horn = covered(horn, scale(ASH, 0.62), 0.35 * flake);
        let c = noise2(x, y, 7, 2, 1305);
        horn = covered(
            horn,
            GAP,
            0.85 * contour(c, 0.008, 0.035) * (1.0 - smoothstep(0.3, 0.6, t)),
        );
    }
    horn
}

fn scales(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let g = grit(x, y, 1321);
    let side = (s - 0.5).abs();
    let (pale, dark) = m.by([
        ([0.33, 0.295, 0.225], [0.215, 0.2, 0.165]),
        ([0.41, 0.335, 0.205], [0.265, 0.23, 0.162]),
        ([0.45, 0.35, 0.2], [0.27, 0.22, 0.145]),
        ([0.48, 0.36, 0.195], [0.275, 0.21, 0.13]),
        ([0.52, 0.38, 0.195], [0.285, 0.205, 0.12]),
    ]);
    let base = mix(pale, dark, fbm(x, y, 9, 3, 1322));
    let hard = m.by([0.62, 0.75, 0.82, 0.88, 0.94]);
    let (k, top) = if side < 0.24 {
        let f = (t * 8.0 + 1.4 * side * side * 8.0).rem_euclid(1.0);
        let plate = smoothstep(0.0, 0.2, f);
        // A lit lip along the head of each plate.
        let lip =
            m.by([0.0, 0.06, 0.18, 0.24, 0.3]) * (1.0 - smoothstep(0.0, 0.12, (f - 0.26).abs()));
        (0.5 + hard * plate * (1.0 - 0.35 * f) + lip, plate)
    } else {
        let c = cells(x, y, 52, 1323);
        let bead = smoothstep(0.0, 0.3, c.f2 - c.f1);
        (0.55 + 0.73 * hard * bead, bead)
    };
    let gritty = m.by([0.45, 0.3, 0.2, 0.14, 0.1]);
    let skin = (
        scale(base, k * (1.0 + gritty * g) * 1.08),
        0.24 * m.sheen * top,
    );
    let skin = soiled(skin, x, y, 10, 1324, m);
    if m.rarity == Rarity::Common {
        // Dead skin, peeling.
        let peel = patches(x, y, 14, 0.6, 1325);
        return covered(skin, scale(ASH, 0.72), 0.45 * peel);
    }
    skin
}

// ---------------------------------------------------------------------------
// Thread and feather.

fn cord(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let q = t * CORD_TURNS + s;
    let f = q - q.floor();
    let lay = (s * 22.0 + f * 1.4).rem_euclid(1.0);
    let twist = m.by([0.3, 0.35, 0.4, 0.42, 0.44]);
    let mut k = round(f) * (0.92 - 0.5 * twist + twist * (lay * PI).sin());
    k *= 1.0 + m.by([0.6, 0.4, 0.26, 0.18, 0.13]) * grit(x, y, 1311);
    // Drawn up close, so that a clean dark line lies between the turns.
    k *= 1.0 - m.by([0.0, 0.1, 0.25, 0.32, 0.36]) * (1.0 - smoothstep(0.0, 0.1, f.min(1.0 - f)));
    let mut col = m.by([
        [0.49, 0.45, 0.385],
        [0.6, 0.57, 0.51],
        [0.64, 0.61, 0.55],
        [0.66, 0.635, 0.575],
        [0.69, 0.665, 0.605],
    ]);
    if m.rarity == Rarity::Common {
        // Chafed through in places, and stiff with dirt.
        let chafed = smoothstep(0.6, 0.74, noise2(x, y, 30, 22, 1312));
        k *= 1.0 - 0.4 * chafed * smoothstep(0.35, 0.65, noise2(x, y, 120, 40, 1313));
        col = mix(col, [0.27, 0.225, 0.17], 0.6 * patches(x, y, 10, 0.5, 1314));
    }
    // Silk has a little light on the crown of every turn.
    (scale(col, k), 0.12 * m.sheen * round(f).min(1.0))
}

fn feather(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let u = (s - 0.5) * 2.0;
    let quill = 1.0 - smoothstep(0.08, 0.16, u.abs());
    let ragged = m.by([2.2, 0.8, 0.0, 0.0, 0.0]) * (noise(x, y, 26, 1342) - 0.5);
    let barb = ((t * 3.9 * 10.0 + u.abs() * 7.0 + ragged).rem_euclid(1.0) * PI).sin();
    let soft = m.by([0.24, 0.16, 0.1, 0.08, 0.06]);
    let bar = smoothstep(
        0.5 - soft,
        0.5 + soft,
        ((t + 0.12 * u.abs()) * TAU * 3.2).sin() * 0.5 + 0.5,
    );
    let (pale, dark) = m.by([
        ([0.57, 0.525, 0.45], [0.3, 0.255, 0.21]),
        ([0.58, 0.52, 0.42], [0.26, 0.195, 0.14]),
        ([0.62, 0.56, 0.45], [0.25, 0.18, 0.125]),
        ([0.65, 0.585, 0.47], [0.24, 0.17, 0.115]),
        ([0.735, 0.66, 0.525], [0.245, 0.165, 0.11]),
    ]);
    let mut col = mix(pale, dark, bar);
    let mut k = 0.75 + 0.35 * barb + m.by([0.42, 0.28, 0.2, 0.15, 0.12]) * grit(x, y, 1341);
    // Barbs parted and lost, right in to the quill.
    let parted = smoothstep(
        0.62,
        0.7,
        noise2(s * 12.0, t * 128.0 + 40.0 * u.abs(), 14, 26, 1343),
    );
    k *= 1.0 - m.by([0.6, 0.25, 0.0, 0.0, 0.0]) * parted * smoothstep(0.12, 0.3, u.abs());
    // Lit along the fold beside the quill.
    k *= 1.0 + m.by([0.0, 0.0, 0.1, 0.14, 0.18]) * (1.0 - smoothstep(0.0, 0.2, (u + 0.3).abs()));
    col = scale(col, k);
    let dip = m.by([
        [0.28, 0.1, 0.075],
        [0.4, 0.1, 0.07],
        [0.45, 0.1, 0.07],
        [0.48, 0.1, 0.07],
        [0.51, 0.1, 0.07],
    ]);
    let edge = m.by([0.1, 0.06, 0.04, 0.03, 0.025]);
    col = mix(
        col,
        scale(dip, 0.7 + 0.35 * barb),
        0.88 * (1.0 - smoothstep(0.17 - edge / 2.0, 0.17 + edge / 2.0, t)),
    );
    col = mix(
        col,
        m.by([
            [0.48, 0.43, 0.34],
            [0.64, 0.58, 0.46],
            [0.68, 0.62, 0.5],
            [0.7, 0.64, 0.51],
            [0.72, 0.66, 0.53],
        ]),
        0.9 * quill,
    );
    let plume = soiled((col, 0.08 * m.sheen * barb), x, y, 14, 1344, m);
    // A gilded quill, and a line of gold where the dye ends.
    if m.fine(Rarity::Legendary) {
        let gold = warmly_lit(
            brass_by(x, y, 1345, 0.0, m),
            1.1 - 0.35 * u.signum() * quill,
        );
        let line = rule((t - 0.185) * FEATHER.height(), 0.15);
        return over(plume, gold, (0.9 * quill).max(0.85 * line));
    }
    plume
}

fn tassel(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let tangle = m.by([1.6, 0.7, 0.35, 0.2, 0.12]) * (noise(x, y, 20, 1351) - 0.5);
    let strand = ((s * 9.0 + tangle).rem_euclid(1.0) * PI).sin();
    let fine = noise2(x, y, 110, 6, 1353);
    let mut k = 0.55
        + 0.5 * strand
        + m.by([0.34, 0.2, 0.12, 0.09, 0.07]) * grit(x, y, 1352)
        + m.by([0.0, 0.0, 0.14, 0.18, 0.2]) * (fine - 0.5);
    let bound = t < 0.2;
    if bound {
        k = round((t / 0.2 * 3.0).rem_euclid(1.0)) * m.by([0.75, 0.95, 1.05, 1.1, 1.15]);
    } else {
        k *= 0.7 + 0.4 * smoothstep(0.2, 0.45, t);
    }
    let mut col = m.by([
        [0.59, 0.54, 0.46],
        [0.64, 0.6, 0.54],
        [0.67, 0.63, 0.57],
        [0.69, 0.655, 0.595],
        [0.72, 0.685, 0.625],
    ]);
    if m.rarity == Rarity::Common {
        // Matted at the ends with whatever it has been dragged through.
        let matted = patches(x, y, 9, 0.62 - 0.22 * t, 1354);
        col = mix(col, [0.27, 0.225, 0.17], 0.6 * matted);
    }
    (
        scale(col, k),
        0.12 * m.sheen * if bound { 1.0 } else { strand },
    )
}
