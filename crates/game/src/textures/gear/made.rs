//! The gear sheet's weapon and armour patches, painted by hand for each
//! rarity ([`makes`](super::super::makes)): laid out as the plain ones are,
//! line for line, since the same models wear them, and rusted, notched,
//! ground, engraved and gilded as a thing of that rarity is.

use super::super::makes::*;
use super::*;
use crate::items::Rarity;

/// The gear sheet (see [`gear`]) as a thing of `rarity` has it.
pub fn gear_made(rarity: Rarity) -> Image {
    sheet_made(plain, &BY_HAND, rarity, 0x5707)
}

/// The patches painted by hand. The rest (the chest, the torch, the flask,
/// what is only loot) are worn by nothing that has a rarity's make.
pub(in crate::textures) const BY_HAND: [(Rect, ByHand); 10] = [
    (BLADE, blade),
    (AXE, axe),
    (GRIP, grip),
    (HELM, helm),
    (SHIELD, shield),
    (CUIRASS, cuirass),
    (GAUNTLET, gauntlet),
    (BOOT, boot),
    (FOOT, foot),
    (BELT, belt),
];

// ---------------------------------------------------------------------------
// Weapons.

/// The figure in steel folded and welded on itself: wavering lines along
/// the blade like the grain of wood, -1 to 1, `a` units along and `b`
/// across.
pub(in crate::textures) fn watered(a: f32, b: f32, seed: u32) -> f32 {
    let field = fbm2(a, b, 8, 13, 2, seed) + 0.35 * noise2(a, b, 3, 18, seed ^ 1);
    (field * TAU * 7.0).sin()
}

/// The panel at the foot of a good blade's flat: a plait between two rules
/// drawn across, from `v0` to `v1` units down, `d` units from the middle of
/// a flat `half` units either way.
pub(in crate::textures) fn panel(v: f32, (v0, v1): (f32, f32), d: f32, half: f32) -> f32 {
    if d.abs() > half + 0.6 || v < v0 - 1.0 || v > v1 + 1.0 {
        return 0.0;
    }
    let ends = rule(v - v0, 0.3).max(rule(v - v1, 0.3));
    let turns = ((v1 - v0) / 3.8).round();
    let a = (v - v0) / (v1 - v0) * turns;
    let cord = if v > v0 && v < v1 {
        plait(a, d / (0.85 * half))
    } else {
        0.0
    };
    ends.max(cord)
}

fn blade(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let (w, h) = (BLADE.width(), BLADE.height());
    let e = s.min(1.0 - s);
    let side = if s < 0.5 { 0u32 } else { 1 };
    let v = t * h;
    // Hand grinding wanders; a master's does not.
    let shoulder = BLADE_BEVEL
        + m.by([0.024, 0.012, 0.006, 0.003, 0.0]) * (noise(y, side as f32 * 40.0, 24, 203) - 0.5);

    // The fuller: as the plain blade's, its walls cut crisper.
    let c = (s - 0.5) / BLADE_FULLER_HALF;
    let along = (t - BLADE_FULLER) / 0.06;
    let reach = if along < 1.0 {
        (1.0 - (along - 1.0).powi(2)).max(0.0).sqrt()
    } else {
        1.0
    };
    let inside = if along > 0.0 && t < 0.985 {
        1.0 - smoothstep(reach - m.by([0.24, 0.18, 0.14, 0.12, 0.1]), reach, c.abs())
    } else {
        0.0
    };

    // Water runs down it to the guard, and stands in the fuller.
    let foot = smoothstep(0.8, 1.0, t);
    let low = (0.75 * inside)
        .max(foot)
        .max(0.4 * (1.0 - smoothstep(0.0, 0.07, e)));
    let mut steel = steel_by(y * 1.5, x * 1.5, 201, low, m);
    let mut k = m.by([0.73, 0.72, 0.71, 0.7, 0.68]);

    if e < shoulder {
        // The ground bevel, scored by the stone across the blade and
        // rising in brightness to the edge as it thins.
        let score = noise2(x, y + 0.35 * x, 3, 110, 204);
        k *= 1.03 + m.by([0.16, 0.12, 0.09, 0.06, 0.05]) * (score - 0.5);
        k *= 1.0 + m.by([-0.06, 0.02, 0.1, 0.14, 0.17]) * (1.0 - e / shoulder);
        // The shoulder's own crease, just outside the line of light.
        k *= 1.0
            - m.by([0.16, 0.15, 0.2, 0.22, 0.24]) * (1.0 - smoothstep(0.0, 0.025, shoulder - e));
        // The honed edge.
        let honed = 1.0 - smoothstep(0.022, 0.05, e);
        k *= 1.0 + m.by([-0.12, 0.16, 0.34, 0.42, 0.5]) * honed;
    } else {
        // The crisp line where the stone stopped, and a flat a shade darker
        // than the bevel.
        let arris = 1.0 - smoothstep(0.012, 0.038, e - shoulder);
        k *= m.by([1.0, 0.98, 0.95, 0.94, 0.93]);
        k *= 1.0 + m.by([0.0, 0.06, 0.24, 0.3, 0.38]) * arris;
        if m.rarity == Rarity::Epic {
            let figure = watered(y, x, 206) * (1.0 - 0.6 * inside);
            k *= 1.0 + 0.085 * figure;
            steel.1 *= 0.94 + 0.12 * figure;
        }
    }
    // Dark in the groove, one wall in shadow and the other catching light
    // on its lip.
    let depth = m.by([0.24, 0.22, 0.28, 0.32, 0.34]);
    k *= 1.0 - inside * (depth - 0.12 * c);
    let lip = (1.0 - smoothstep(0.0, 0.22, (c.abs() - reach).abs())) * f32::from(along > 0.0);
    k *= 1.0 + m.by([0.0, 0.03, 0.1, 0.12, 0.15]) * lip * if c > 0.0 { 1.0 } else { -0.6 };
    steel.1 *= 1.0 - 0.45 * inside;
    let mut blade = lit(steel, k);

    if m.rarity == Rarity::Common {
        // Notches knocked in the edge, burred at their lips, and old blood
        // nobody wiped from the point.
        let bite = 0.13 * notch(v + 200.0 * side as f32, 6.5, 0.62, 205);
        blade = lit(
            blade,
            1.0 + 0.3
                * (1.0 - smoothstep(0.0, 0.035, (e - bite - 0.02).abs()))
                * f32::from(bite > 0.015),
        );
        let gone = f32::from(bite > 0.0) * (1.0 - smoothstep(bite - 0.02, bite + 0.008, e));
        blade = covered(blade, [0.085, 0.072, 0.06], 0.92 * gone);
        let blood = spatter(x, y, 207, 0.4) * (1.0 - smoothstep(0.15, 0.45, t));
        blade = covered(blade, DRIED, 0.85 * blood);
    }

    // An epic blade is engraved, and a legendary one inlaid with gold: a
    // line up either side of the fuller to a point above it, and a plaited
    // panel at the foot of each flat.
    if m.fine(Rarity::Epic) {
        let from = (s - 0.5).abs() * w;
        let (v0, v1) = (0.862 * h, 0.968 * h);
        let tip = BLADE_FULLER * h - 5.0;
        let run = ((v - tip) / 12.0).clamp(0.0, 1.0);
        let beside = 2.75 * (1.0 - (1.0 - run).powi(2)).sqrt();
        let mark = if v > tip && v < v0 {
            rule(from - beside, 0.12)
        } else {
            0.0
        };
        let flat = (0.1 * w + 0.7, (0.5 - BLADE_BEVEL) * w - 0.5);
        let (mid, half) = ((flat.0 + flat.1) / 2.0, (flat.1 - flat.0) / 2.0);
        let mark = mark.max(panel(v, (v0, v1), from - mid, half));
        blade = chased(blade, mark, (x, y), 208, m);
    }

    // The shoulder at the guard: rough from the forge and rusting on a
    // poor blade, only in the guard's shadow on a good one.
    if m.fine(Rarity::Rare) {
        lit(blade, 1.0 - 0.4 * smoothstep(0.978, 1.0, t))
    } else {
        let forged = lit(iron_by(x * 2.0, y * 2.0, 209, 1.0, m), 1.2);
        over(blade, forged, smoothstep(0.965, 1.0, t))
    }
}

fn axe(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let (w, h) = (AXE.width(), AXE.height());
    let (u, v) = (s * w, t * h);
    let g = grit(x, y, 211);
    let shoulder = AXE_BEVEL
        + m.by([0.035, 0.022, 0.01, 0.005, 0.0]) * (noise(x, y, 12, 212) - 0.5)
        + m.by([0.02, 0.012, 0.004, 0.0, 0.0]) * g;
    if s < shoulder {
        // The ground bevel, brightest at the edge.
        let low = 0.7 * smoothstep(shoulder - 0.12, shoulder, s);
        let steel = steel_by(x * 2.0, y * 2.0, 213, low, m);
        let score = noise2(x, y, 3, 120, 214);
        let mut k = m.by([1.0, 1.04, 1.05, 1.04, 1.02]);
        k *= 1.0 + m.by([0.24, 0.18, 0.12, 0.08, 0.06]) * (score - 0.5);
        k *= 1.0 + m.by([-0.1, 0.0, 0.04, 0.05, 0.06]) * (1.0 - s / shoulder);
        // Darker towards the shoulder, where the grinding stopped, with a
        // line of light on its very corner.
        k *= 1.0
            - m.by([0.32, 0.26, 0.24, 0.24, 0.24]) * smoothstep(shoulder - 0.1, shoulder - 0.02, s);
        k *= 1.0
            + m.by([0.0, 0.1, 0.4, 0.5, 0.6]) * smoothstep(shoulder - 0.022, shoulder - 0.008, s);
        k *= 1.0 + m.by([-0.15, 0.08, 0.14, 0.17, 0.2]) * (1.0 - smoothstep(0.015, 0.04, s));
        let mut bevel = lit(steel, k);
        if m.rarity == Rarity::Common {
            let bite = 0.095 * notch(v, 6.0, 0.7, 215);
            bevel = lit(
                bevel,
                1.0 + 0.2
                    * f32::from(bite > 0.01)
                    * (1.0 - smoothstep(0.0, 0.02, (s - bite - 0.012).abs())),
            );
            let gone = f32::from(bite > 0.0) * (1.0 - smoothstep(bite - 0.014, bite + 0.006, s));
            bevel = covered(bevel, [0.085, 0.072, 0.06], 0.92 * gone);
            let blood = spatter(x, y, 216, 0.4) * (1.0 - smoothstep(0.0, 0.2, s));
            bevel = covered(bevel, DRIED, 0.8 * blood);
        }
        return bevel;
    }
    // The forged cheek: scaled and rusting out from the eye, or blacked
    // and oiled.
    let eye = smoothstep(0.72, 1.0, s);
    let mut cheek = lit(
        iron_by(x * 2.2, y * 2.2, 218, eye, m),
        m.by([0.86, 0.88, 0.9, 0.9, 0.88]),
    );
    let line = 1.0 - smoothstep(0.0, 0.03, s - shoulder);
    cheek = lit(cheek, 1.0 - 0.5 * line);
    // Its own edges, dressed on a better one.
    let edge = v.min(h - v);
    cheek = lit(
        cheek,
        1.0 + m.by([0.0, 0.0, 0.2, 0.25, 0.3]) * (1.0 - smoothstep(0.3, 1.1, edge)),
    );
    if m.fine(Rarity::Epic) {
        // A border let in round the cheek, a plait beside the eye, and a
        // knot of four loops in a ring in the middle.
        let (a, b) = (u - 0.38 * w, (w - 1.8) - u);
        let frame = a.min(b).min(v - 3.2).min(h - 3.2 - v);
        let mut mark = rule(frame, 0.16);
        if frame > 0.0 {
            let band = u - 0.86 * w;
            let turns = ((h - 6.4) / 4.0).round();
            mark = mark.max(rule(band + 2.3, 0.14)).max(if band.abs() < 2.2 {
                plait((v - 3.2) / (h - 6.4) * turns, band / 1.9)
            } else {
                0.0
            });
            let (dx, dy) = (u - 0.585 * w, v - h / 2.0);
            let r = dx.hypot(dy);
            if r < 7.0 {
                let loops = 3.0 + 1.5 * (4.0 * dy.atan2(dx)).cos();
                mark = mark.max(rule(r - loops, 0.3)).max(rule(r - 5.5, 0.18));
                mark = mark.max(1.0 - smoothstep(0.5, 1.0, r));
            }
        }
        cheek = chased(cheek, mark, (x, y), 219, m);
    }
    cheek
}

fn grip(s: f32, t: f32, _x: f32, _y: f32, m: Make) -> Texel {
    // Wound as the plain one is, a turn for each width of the thong, so its
    // edges meet round the back and end to end.
    let q = t * GRIP_TURNS + s;
    let f = q - q.floor();
    let round = (f * PI).sin().max(0.0).powf(0.6);
    let (px, py) = (s * S * 2.0, t * S);
    let mut hide = hide_by(px, py, 221, m);
    let mut k =
        m.by([1.0, 0.92, 0.9, 0.9, 0.9]) * (0.5 + m.by([0.55, 0.62, 0.68, 0.7, 0.72]) * round);
    // Where the next turn tucks over this one: gaping on a perished grip,
    // drawn down tight on a good one.
    let tuck = m.by([0.22, 0.15, 0.12, 0.11, 0.1]);
    k *= 1.0 - m.by([0.78, 0.62, 0.6, 0.62, 0.62]) * (1.0 - smoothstep(0.0, tuck, f));
    // Its cut edge catches the light.
    k *= 1.0
        + m.by([0.0, 0.06, 0.14, 0.16, 0.18])
            * (1.0 - smoothstep(0.0, 0.07, (f - tuck - 0.06).abs()));
    if m.rarity == Rarity::Common {
        // Frayed where hands have been at it.
        let fray = smoothstep(0.62, 0.8, noise2(px, py, 90, 20, 222)) * smoothstep(0.55, 0.95, f);
        k *= 1.0 + 0.35 * fray;
        hide = covered(hide, GRIME, 0.45 * patches(px, py, 7, 0.52, 223));
    }
    if m.rarity == Rarity::Epic {
        // Two lines tooled along the thong.
        for at in [0.36, 0.7] {
            let d = (f - at).abs();
            k *= 1.0 - 0.4 * (1.0 - smoothstep(0.015, 0.045, d));
            k *= 1.0 + 0.16 * (1.0 - smoothstep(0.0, 0.03, (f - at - 0.06).abs()));
        }
    }
    let hide = lit(hide, k);
    if !m.fine(Rarity::Legendary) {
        return hide;
    }
    // Gold wire, two strands twisted, laid down in the crease between the
    // turns.
    let d = (if f > 0.5 { f - 1.0 } else { f } - 0.035) / 0.1;
    let wire = 1.0 - smoothstep(0.8, 1.05, d.abs());
    let shade = 1.0 - 0.45 * (1.0 - smoothstep(1.0, 1.8, d.abs()));
    if wire <= 0.0 {
        return lit(hide, shade);
    }
    let twist = ((s * 13.0 + 0.5 * d) * TAU).sin();
    let gold = brass_by(px, py, 224, 0.0, m);
    let k = (0.5 + 0.62 * (1.0 - d * d).max(0.0).sqrt() - 0.12 * d) * (0.94 + 0.24 * twist);
    over(lit(hide, shade), warmly_lit(gold, k), wire)
}

// ---------------------------------------------------------------------------
// Armour.

/// Plate at the depth of grey the loot armour wears it (see
/// [`worn_plate`]).
fn plate(x: f32, y: f32, seed: u32, hollow: f32, m: Make) -> Texel {
    lit(
        steel_by(x, y, seed, hollow, m),
        m.by([0.58, 0.5, 0.48, 0.48, 0.47]),
    )
}

/// Boot and glove leather, at its final colour (see [`hide`]).
fn upper(x: f32, y: f32, seed: u32, m: Make) -> Texel {
    let (col, shine) = hide_by(x, y, seed, m);
    (tinted(col, [0.95, 0.85, 0.72]), shine)
}

/// `texel` with a row of stitches in it (`on`, 0 to 1): dark holes and
/// perished thread on a common thing, waxed thread on a good one and gold
/// on a legendary.
fn sewn(texel: Texel, on: f32, m: Make) -> Texel {
    let thread = m.by([
        [0.075, 0.065, 0.055],
        [0.12, 0.095, 0.07],
        [0.36, 0.29, 0.2],
        [0.42, 0.33, 0.21],
        [0.56, 0.4, 0.16],
    ]);
    covered(texel, thread, m.by([0.6, 0.5, 0.75, 0.8, 0.9]) * on)
}

/// [`buckle`] in the metal of the thing's fittings.
fn clasp(dx: f32, dy: f32, w: f32, h: f32, x: f32, y: f32, m: Make) -> Option<Texel> {
    buckle(dx, dy, w, h, x, y)?;
    let (ax, ay) = (dx.abs() / (w / 2.0), dy.abs() / (h / 2.0));
    let k = 0.85 + 0.4 * (1.0 - ay) * (1.0 - 0.5 * ax);
    Some(warmly_lit(
        brass_by(x * 2.0, y * 2.0, 381, 0.6 * ax.max(ay), m),
        k,
    ))
}

fn helm(s: f32, t: f32, _x: f32, _y: f32, m: Make) -> Texel {
    let (sx, sy) = (s * S, t * 40.0);
    let (b0, b1) = HELM_BAND;
    let rib = nearest(s, 0.25, 0.125);
    let rib_w = 0.022;
    let nasal = s - 0.5;
    // Rust gets in under the ribs and the band first.
    let by_rib = if t < b0 {
        1.0 - smoothstep(rib_w, rib_w + 0.035, rib.abs())
    } else {
        0.0
    };
    let by_band = 1.0 - smoothstep(0.0, 0.08, (t - b0).abs().min((t - b1).abs()));
    let seam = by_rib.max(by_band).max(smoothstep(0.88, 1.0, t));
    let mut k = 1.0;
    let fitting = |k: f32, low: f32| warmly_lit(fitting_by(sx, sy * 2.0, 354, low, m), k);
    if t < b0 && rib.abs() < rib_w {
        k *= edges(rib + rib_w, rib_w - rib, 1.0, 1.0, 0.006);
        k *= stud(rib * 2.4, nearest(t, 0.12, 0.08) * 0.8, 0.018);
        return fitting(k, 0.4);
    }
    if (b0..=b1).contains(&t) {
        k *= edges(1.0, 1.0, t - b0, b1 - t, 0.02);
        k *= stud(
            nearest(s, 1.0 / 20.0, 0.0) * 2.4,
            (t - (b0 + b1) / 2.0) * 0.8,
            0.018,
        );
        return fitting(k, 0.5);
    }
    if t > b1 && nasal.abs() < rib_w {
        k *= edges(nasal + rib_w, rib_w - nasal, 1.0, 1.0, 0.006);
        k *= stud(nasal * 2.4, nearest(t, 0.13, b1 + 0.09) * 0.8, 0.016);
        return fitting(k, 0.4);
    }
    // The dome, dented on a poor one.
    let dent = cells(sx, sy, 10, 353);
    k += m.by([0.3, 0.14, 0.05, 0.0, 0.0])
        * (0.6 * dent.off.0 + 0.8 * dent.off.1)
        * (1.0 - smoothstep(0.2, 0.5, dent.f1));
    if t > b1 {
        k *= 1.0 - 0.5 * smoothstep(0.93, 1.0, t);
        k *=
            1.0 + m.by([0.0, 0.0, 0.2, 0.25, 0.3]) * (1.0 - smoothstep(0.0, 0.03, (t - 0.9).abs()));
    } else {
        // Raised between its ribs, so each panel has a light of its own.
        let across = (rib.abs() - rib_w) / (0.125 - rib_w);
        k *= 1.0 + m.by([0.0, 0.05, 0.12, 0.14, 0.16]) * (across - 0.4);
    }
    k *= 1.0
        - 0.3 * (1.0 - smoothstep(0.0, 0.012, (rib.abs() - rib_w).max(0.0))) * f32::from(t < b0);
    let dome = lit(
        steel_by(sx, sy * 2.0, 351, seam, m),
        m.by([0.95, 0.9, 0.85, 0.85, 0.83]) * k,
    );
    if t < b0 {
        // A line let in inside each panel's edge.
        let mark = rule((rib.abs() - rib_w - 0.014) * HELM.width(), 0.05).max(
            rule((t - b0 + 0.06) * HELM.height(), 0.05) * f32::from(rib.abs() > rib_w + 0.014),
        );
        return chased(
            dome,
            0.9 * mark * f32::from(t < b0 - 0.05),
            (sx, sy),
            356,
            m,
        );
    }
    dome
}

fn shield(s: f32, t: f32, _x: f32, _y: f32, m: Make) -> Texel {
    let (x0, z0, x1, z1) = SHIELD_BOX;
    let (xm, zm) = (x0 + s * (x1 - x0), z0 + t * (z1 - z0));
    let flip = if shield_inside(0.0, 0.0) < 0.0 {
        -1.0
    } else {
        1.0
    };
    let d = flip * shield_inside(xm, zm);
    let (gx, gy) = (xm * 400.0, zm * 400.0);
    let g = grit(gx, gy, 361);
    let rim = 0.015;
    if d < rim {
        let along = (xm.atan2(zm - 0.02) / TAU + 0.5) * 22.0;
        let k = edges(d, rim - d, d, rim - d, 0.004)
            * stud((along - along.round()) * 0.045, d - rim / 2.0, 0.0045);
        return warmly_lit(fitting_by(gx, gy, 362, 0.5, m), k * 0.62);
    }
    // Boards under paint, chipped away along the grain on a poor one and
    // whole on a good one, whose cross is fresh and lined with gold.
    let plank = ((xm + 0.15) / 0.075).floor();
    let across = ((xm + 0.15) / 0.075 - plank - 0.5) * 0.075 * 400.0;
    let (wood, wood_shine) = timber_made(
        gy * 0.6,
        gx * 0.6,
        across * 0.6,
        9.0,
        (plank as u32, 363),
        m,
    );
    let bar = (zm + 0.058).abs() - 0.017;
    let post = xm.abs() - 0.017;
    let arms = bar.max(xm.abs() - 0.105);
    let long = post.max((zm - 0.015).abs() - 0.14);
    let cross = arms.min(long);
    let paint = if cross < 0.0 {
        m.by([
            [0.17, 0.05, 0.04],
            [0.2, 0.05, 0.038],
            [0.27, 0.055, 0.04],
            [0.3, 0.055, 0.04],
            [0.33, 0.058, 0.042],
        ])
    } else {
        m.by([
            [0.25, 0.215, 0.155],
            [0.3, 0.25, 0.17],
            [0.335, 0.28, 0.19],
            [0.375, 0.315, 0.21],
            [0.385, 0.325, 0.218],
        ])
    };
    let paint = scale(paint, 0.84 + 0.2 * fbm(gx, gy, 4, 3, 364) + 0.1 * g);
    let grain = 0.55 * fbm(gy, gx, 3, 3, 366) + 0.45 * noise2(gy, gx, 4, 48, 367);
    let rimward = m.wear * 0.2 * (1.0 - smoothstep(rim, rim + 0.03, d));
    let level = m.by([0.5, 0.6, 0.74, 0.9, 1.0]) - rimward;
    let chipped = smoothstep(level - 0.02, level + 0.02, grain + 0.08 * (g + 0.5));
    let mut face = over((paint, 0.1 * m.sheen), (wood, wood_shine), chipped);
    face = chased(face, rule(cross * 95.0, 0.1), (gx, gy), 368, m);
    face = chased(face, rule((d - rim - 0.012) * 95.0, 0.1), (gx, gy), 369, m);
    let edge = 15.0 - across.abs();
    face = covered(
        face,
        SOOT,
        m.by([0.8, 0.6, 0.4, 0.3, 0.25]) * (1.0 - smoothstep(0.3, 0.9, edge)),
    );
    face = soiled(face, gx, gy, 5, 370, m);
    lit(face, 1.0 - 0.4 * (1.0 - smoothstep(rim, rim + 0.012, d)))
}

fn cuirass(s: f32, t: f32, _x: f32, _y: f32, m: Make) -> Texel {
    let (x0, y0, x1, y1) = CUIRASS_BOX;
    let (xm, ym) = (x1 - s * (x1 - x0), y1 - t * (y1 - y0));
    let (px, py) = (xm * 400.0, ym * 400.0);
    let ax = xm.abs();
    if (0.065..0.095).contains(&ax) && ym > 0.236 {
        if let Some(b) = clasp(ax - 0.08, ym - 0.262, 0.036, 0.02, px, py, m) {
            return b;
        }
        let side = (ax - 0.08) / 0.015;
        let st =
            stitches(ym, ax - 0.068, 0.006, 0.0025).max(stitches(ym, ax - 0.092, 0.006, 0.0025));
        return sewn(lit(upper(px, py, 391, m), 1.0 - 0.35 * side * side), st, m);
    }
    // How strong the roll of an edge stands: knocked flat, or crisp.
    let crisp = m.by([0.7, 0.9, 1.1, 1.2, 1.3]);
    let roll = |d: f32, w: f32| 1.0 + crisp * (rolled(d, w) - 1.0);
    if ym < 0.012 {
        let (top, bottom) = if ym < -0.032 {
            (-0.032, -0.075)
        } else {
            (0.012, -0.035)
        };
        let mut k = roll(ym - bottom, 0.008);
        k *= 1.0 - 0.35 * (1.0 - smoothstep(0.0, 0.004, top - ym));
        let (dx, dy) = (nearest(xm, 0.1, 0.0), (top + bottom) / 2.0 - ym);
        k *= stud(dx, dy, 0.0045);
        if dx.hypot(dy) < 0.0045 {
            return warmly_lit(fitting_by(px, py, 394, 0.3, m), 0.8 * k);
        }
        return lit(plate(px, py, 392, 0.75, m), k);
    }
    let mut k = 1.0;
    // The keel, lit on its left, with a hard line down its crown.
    if ax < 0.014 {
        let u = xm / 0.014;
        k *= 1.0
            + crisp
                * if u < 0.0 {
                    0.35 * (1.0 + u)
                } else {
                    -0.3 * (1.0 - u)
                };
    }
    k *= roll(y1 - ym, 0.016);
    if ym > 0.17 {
        k *= roll(x1 - ax, 0.014);
    }
    let studs = [
        (nearest(xm, 0.045, 0.0225), 0.282 - ym),
        (x1 - 0.024 - ax, nearest(ym, 0.045, 0.04)),
        (nearest(xm, 0.05, 0.025), ym - 0.024),
    ];
    let mut on = false;
    for (dx, dy) in studs {
        k *= stud(dx, dy, 0.004);
        on |= dx.hypot(dy) < 0.004;
    }
    if on {
        return warmly_lit(fitting_by(px, py, 395, 0.3, m), 0.8 * k);
    }
    let hollow = (1.0 - smoothstep(0.012, 0.08, ym)) + 0.6 * (1.0 - smoothstep(0.0, 0.03, x1 - ax));
    // The chest swells to the light, and falls away at the sides.
    k *= 1.0 + m.by([0.0, 0.06, 0.12, 0.15, 0.18]) * (0.6 - (xm + 0.03).abs() / 0.13);
    let breast = lit(plate(px, py, 393, hollow.min(1.0), m), k);
    // A rule below the neck, and two drawn down from it to the waist.
    let unit = CUIRASS.width() / (x1 - x0);
    let neck = (ym - (0.262 - 1.6 * (0.1 - ax).max(0.0) * 0.12)) * unit;
    let down = (ax - 0.052 - 0.16 * (ym - 0.03).max(0.0)) * unit;
    let mark = rule(neck, 0.1).max(rule(down, 0.1) * f32::from(ym < 0.258 && ym > 0.034));
    chased(breast, mark, (px, py), 396, m)
}

fn gauntlet(s: f32, t: f32, _x: f32, _y: f32, m: Make) -> Texel {
    let (x0, z0, x1, z1) = GAUNTLET_BOX;
    let (xm, zm) = (x0 + s * (x1 - x0), z0 + t * (z1 - z0));
    let (px, py) = (xm * 500.0, zm * 500.0);
    if zm > 0.012 {
        let k = 1.0 - 0.4 * smoothstep(0.085, 0.1, zm);
        let st = stitches(xm, zm - 0.024, 0.005, 0.002)
            .max(stitches(xm, zm - 0.082, 0.005, 0.002))
            .max(stitches(zm, xm.abs() - 0.034, 0.005, 0.002));
        return sewn(lit(upper(px, py, 401, m), k), st, m);
    }
    if zm < -0.07 {
        let centre = nearest(xm, 0.0172, 0.0086);
        let w = 0.0072;
        if centre.abs() > w {
            return lit(upper(px, py, 402, m), 0.45);
        }
        let mut k = 1.1 - 0.5 * (centre / w).powi(2);
        let seg = nearest(zm, 0.016, -0.078);
        k *= 1.0 - 0.5 * (1.0 - smoothstep(0.0, 0.002, seg.abs()));
        k *= 1.0
            + m.by([0.1, 0.22, 0.34, 0.4, 0.46])
                * (1.0 - smoothstep(0.0, 0.003, (seg - 0.003).abs()));
        return lit(plate(px, py, 403, 0.45, m), k);
    }
    if zm < -0.052 {
        let (dx, dy) = (nearest(xm, 0.0172, 0.0086), zm + 0.061);
        let k = rolled(-0.052 - zm, 0.006) * stud(dx, dy, 0.004);
        if dx.hypot(dy) < 0.004 {
            return warmly_lit(fitting_by(px, py, 406, 0.2, m), 0.8 * k);
        }
        return lit(plate(px, py, 404, 0.5, m), k);
    }
    let u = (zm + 0.052) / 0.0213;
    let f = u - u.floor();
    let mut k = 1.0 + m.by([0.18, 0.28, 0.38, 0.44, 0.5]) * (1.0 - smoothstep(0.0, 0.2, f))
        - 0.45 * smoothstep(0.82, 1.0, f);
    let (dx, dy) = (xm.abs() - 0.03, (0.5 - f) * 0.0213);
    k *= stud(dx, dy, 0.0035);
    k *= 1.0 - 0.3 * (1.0 - smoothstep(0.0, 0.006, x1 - xm.abs()));
    if dx.hypot(dy) < 0.0035 {
        return warmly_lit(fitting_by(px, py, 407, 0.2, m), 0.8 * k);
    }
    let lame = lit(plate(px, py, 405, 0.5 * f, m), k);
    // A line let in along each lame's foot.
    chased(lame, 0.8 * rule((f - 0.68) * 3.2, 0.05), (px, py), 408, m)
}

fn boot(s: f32, t: f32, _x: f32, _y: f32, m: Make) -> Texel {
    let ym = 0.19 - t * 0.17;
    let (px, py) = (s * S * 2.0, ym * 600.0);
    let back = s.min(1.0 - s);
    let front = s - 0.5;
    if front.abs() < 0.06 && (0.05..0.15).contains(&ym) {
        let mut k = edges(front + 0.06, 0.06 - front, 0.15 - ym, ym - 0.05, 0.005);
        let (dx, dy) = (front * 0.3, nearest(ym, 0.085, 0.064));
        k *= stud(dx, dy, 0.0045);
        if dx.hypot(dy) < 0.0045 {
            return warmly_lit(fitting_by(px, py, 416, 0.3, m), 0.8 * k);
        }
        // Keeled down the shin.
        k *= 1.0 + m.by([0.05, 0.1, 0.16, 0.2, 0.24]) * if front < 0.0 { 1.0 } else { -0.8 };
        return lit(plate(px, py, 411, 0.5, m), k);
    }
    if (0.042..0.062).contains(&ym) {
        if let Some(b) = clasp((s - 0.25) * 0.28, ym - 0.052, 0.024, 0.02, px, py, m) {
            return b;
        }
        let k = 0.75 * edges(1.0, 1.0, 0.062 - ym, ym - 0.042, 0.003);
        let st = stitches(s * 0.28, ym - 0.045, 0.005, 0.0016).max(stitches(
            s * 0.28,
            ym - 0.059,
            0.005,
            0.0016,
        ));
        return sewn(lit(upper(px, py, 412, m), k), st, m);
    }
    let mut k = 1.0;
    let mut st = stitches(ym, back - 0.014, 0.006, 0.006);
    if ym > 0.14 {
        k *= 0.78 * (1.0 + 0.3 * (1.0 - smoothstep(0.0, 0.004, ym - 0.142)));
        st = st.max(stitches(s * 0.28, ym - 0.15, 0.005, 0.0016));
    } else {
        k *= 1.0 - 0.45 * (1.0 - smoothstep(0.0, 0.01, 0.14 - ym));
        let (crease, _) = strokes_round(px, py);
        let creased = m.by([0.5, 0.32, 0.22, 0.16, 0.12]);
        k *= 1.0 - creased * crease * (1.0 - smoothstep(0.06, 0.11, ym));
    }
    k *= 1.0 - 0.6 * (1.0 - smoothstep(0.004, 0.008, back));
    let mut leather = upper(px, py, 413, m);
    if m.wear > 0.3 {
        // Mud dried on it, thickest at the foot.
        let level = 0.72 - 0.26 * m.wear * (1.0 - smoothstep(0.02, 0.12, ym));
        let mud = scale(mix(BARK, ASH, 0.2), 0.62 + 0.3 * grit(px, py, 417));
        leather = covered(leather, mud, 0.75 * patches(px, py, 7, level, 414));
    }
    sewn(lit(leather, k), st, m)
}

fn foot(s: f32, t: f32, _x: f32, _y: f32, m: Make) -> Texel {
    let (z0, y0, z1, y1) = FOOT_BOX;
    let (zm, ym) = (z0 + s * (z1 - z0), y1 - t * (y1 - y0));
    let (px, py) = (zm * 600.0, ym * 600.0);
    let heel = zm > 0.03;
    let sole_top = if heel { 0.018 } else { 0.008 };
    if ym < sole_top {
        let k = 1.0 + 0.5 * (1.0 - smoothstep(0.0, 0.0025, sole_top - ym));
        let (col, shine) = hide_by(px, py, 421, m);
        return lit((tinted(col, [0.5, 0.42, 0.36]), shine), k);
    }
    let cap = -0.085 + 0.25 * (ym - 0.03);
    let mut k = 1.0 - 0.4 * (1.0 - smoothstep(0.0, 0.002, ym - sole_top));
    if zm > 0.045 {
        k *= 0.85;
    }
    let mut leather = upper(px, py, 422, m);
    if zm < cap && m.wear > 0.3 {
        let scuff = patches(px, py, 5, m.by([0.42, 0.52, 1.0, 1.0, 1.0]), 423);
        leather = covered(leather, scale(OCHRE, 0.6), 0.5 * scuff);
    } else if zm < cap {
        // A cap that has been blacked and rubbed up.
        leather = lit(leather, 0.92);
        leather.1 += 0.08 * m.sheen;
    }
    if m.wear > 0.3 {
        let level = 0.7 - 0.28 * m.wear * (1.0 - smoothstep(sole_top, sole_top + 0.03, ym));
        let mud = scale(mix(BARK, ASH, 0.2), 0.62 + 0.3 * grit(px, py, 424));
        leather = covered(leather, mud, 0.75 * patches(px, py, 7, level, 425));
    }
    let st = stitches(zm, ym - sole_top - 0.004, 0.006, 0.0022)
        .max(stitches(ym, zm - cap, 0.005, 0.002))
        .max(stitches(ym, zm - 0.045, 0.005, 0.002));
    sewn(lit(leather, k), st, m)
}

fn belt(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let e = s.min(1.0 - s);
    let mut k = 0.75 + 0.25 * smoothstep(0.0, 0.14, e);
    k *= 1.0 + m.by([0.0, 0.05, 0.14, 0.18, 0.2]) * (1.0 - smoothstep(0.02, 0.07, (e - 0.1).abs()));
    let zig = 0.5 + 0.24 * (1.0 - 4.0 * ((t * 2.0).rem_euclid(1.0) - 0.5).abs());
    let near = (s - zig).abs().min((s - (1.0 - zig)).abs());
    let tooled = 1.0 - smoothstep(0.02, 0.055, near);
    k *= 1.0 - m.by([0.22, 0.34, 0.45, 0.5, 0.0]) * tooled;
    let leather = lit(upper(x * 3.0, y * 3.0, 431, m), k);
    let mut leather = sewn(leather, stitches(t, e - 0.2, 0.125, 0.07), m);
    if m.fine(Rarity::Legendary) {
        // The tooling is filled with gold leaf.
        let gold = brass_by(x * 2.0, y * 2.0, 432, 0.0, m);
        leather = over(leather, warmly_lit(gold, 0.58), 0.9 * tooled);
    }
    leather
}
