//! What the shields wear of the regalia sheet, painted by hand for each
//! rarity ([`makes`](super::super::makes)): the paint on their boards, a
//! targe's tooled face, and hide with the hair on. The rest of the sheet is
//! books, charms and trophies, which have no rarity's make.

use super::super::{makes::*, skeleton::patched};
use super::*;
use crate::items::Rarity;

/// The sheet of everything else (see [`regalia`]) as a shield of `rarity`
/// has it.
pub fn regalia_made(rarity: Rarity) -> Image {
    sheet_made(|x, y| patched(&PATCHES, x, y), &BY_HAND, rarity, 0x570a)
}

/// The patches painted by hand.
pub(in crate::textures) const BY_HAND: [(Rect, ByHand); 3] =
    [(PAINTWORK, paintwork), (TARGE, targe), (COWHIDE, cowhide)];

fn paintwork(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let (gx, gy) = (x * 3.0, y * 3.0);
    let g = grit(gx, gy, 821);
    let b = s * 4.0;
    let plank = b.floor().min(3.0);
    let across = (b - plank - 0.5) * 28.0;
    let (wood, wood_shine) = timber_made(gy, gx, across, 14.0, (plank as u32, 822), m);
    let wood = scale(wood, 1.05);
    // Pale and neutral still, for the shield's own colours to dye: chalky
    // and mostly gone on a poor board; laid on thick, burnished and whole on
    // a good one.
    let coat = m.by([
        [0.64, 0.605, 0.545],
        [0.69, 0.66, 0.61],
        [0.66, 0.635, 0.59],
        [0.655, 0.63, 0.585],
        [0.68, 0.655, 0.61],
    ]);
    let mut paint = scale(
        coat,
        0.88 + m.by([0.26, 0.2, 0.15, 0.12, 0.1]) * fbm(gx, gy, 5, 3, 823)
            + m.by([0.2, 0.12, 0.08, 0.05, 0.04]) * g,
    );
    let grime = patches(gx, gy, 5, m.by([0.48, 0.6, 0.72, 9.0, 9.0]), 824);
    paint = scale(paint, 1.0 - m.by([0.42, 0.24, 0.14, 0.0, 0.0]) * grime);
    // The strokes of the brush, down the boards.
    paint = scale(paint, 1.0 + 0.08 * (noise2(gx, gy, 180, 6, 827) - 0.5));
    let grain = 0.5 * fbm2(gy, gx, 3, 5, 3, 825) + 0.5 * noise2(gy, gx, 5, 52, 826);
    let e = s.min(1.0 - s).min(t).min(1.0 - t);
    let worn = m.by([0.5, 0.63, 0.74, 0.88, 1.1])
        - m.by([0.18, 0.15, 0.1, 0.06, 0.0]) * (1.0 - smoothstep(0.0, 0.14, e));
    let level = grain + 0.08 * g;
    let chipped = smoothstep(worn - 0.02, worn + 0.02, level);
    let mut face = over((paint, 0.25 * m.sheen), (wood, wood_shine), 0.9 * chipped);
    face = lit(
        face,
        1.0 - 0.25 * contour(0.5 + (level - worn) * 3.0, 0.0, 0.1),
    );
    // Cuts taken in it: every one the plain board has and more, on a poor
    // one; two, healed over with paint, on a sound one; and none on a fine.
    let cuts = [
        ((0.18, 0.3), (0.52, 0.22), 0.012),
        ((0.62, 0.46), (0.86, 0.6), 0.014),
        ((0.3, 0.72), (0.44, 0.58), 0.01),
        ((0.66, 0.14), (0.74, 0.3), 0.009),
        ((0.16, 0.86), (0.3, 0.9), 0.01),
        ((0.44, 0.36), (0.6, 0.52), 0.015),
        ((0.1, 0.5), (0.24, 0.62), 0.012),
    ];
    for &(a, b, w) in &cuts[..m.by([7, 4, 1, 0, 0])] {
        let d = to_segment(s, t * 1.4, (a.0, a.1 * 1.4), (b.0, b.1 * 1.4)) + 0.008 * g;
        face = covered(face, scale(wood, 1.25), 0.8 * line(d, w * 1.6, 0.012));
        face = covered(face, SOOT, 0.85 * line(d, w * 0.35, 0.008));
    }
    let edge = 14.0 - across.abs();
    let open = m.by([1.7, 1.2, 0.8, 0.6, 0.5]);
    let seam = m.by([0.85, 0.75, 0.55, 0.4, 0.32]) * (1.0 - smoothstep(0.3 * open, open, edge));
    face = covered(face, SOOT, seam);
    lit(face, 1.0 - 0.25 * (1.0 - smoothstep(0.0, 0.06, e)))
}

fn targe(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let r = s.hypot(t);
    let a = t.atan2(s);
    // The plain one's tooling, worn half away on a poor face.
    let knot = |s: f32, t: f32| {
        let (r, a) = (s.hypot(t), t.atan2(s));
        let ring = [0.3, 0.36, 0.62, 0.68, 0.94]
            .into_iter()
            .map(|c| line(r - c, 0.008, 0.02))
            .fold(0.0f32, f32::max);
        let wave = |mid: f32, high: f32, n: f32| {
            let w = high * (a * n).cos();
            line(r - mid - w, 0.02, 0.025).max(line(r - mid + w, 0.02, 0.025))
        };
        ring.max(wave(0.49, 0.09, 8.0)).max(wave(0.81, 0.085, 12.0))
    };
    let (col, shine) = hide_by(x * 3.0, y * 3.0, 831, m);
    let red = scale([1.3, 0.86, 0.66], m.by([1.0, 1.0, 1.08, 1.12, 1.04]));
    let mut face = (tinted(col, red), shine);
    let deep = m.by([0.35, 0.85, 1.1, 1.25, 1.2]);
    let cut = knot(s, t);
    let mut k = 1.0 + deep * (relief(s, t, 0.02, knot) * (1.0 - 0.3 * cut) - 1.0);
    k *= 0.7 + 0.3 * smoothstep(0.18, 0.4, r);
    let mut nailed = None;
    for (ring, n) in [(0.33, 3.0), (0.65, 6.0), (0.95, 9.0)] {
        let step = PI / 2.0 / n;
        let d = (nearest(a, step, step / 2.0) * r).hypot(r - ring);
        let nail = 0.034;
        let id = hash((a / step) as u32, n as u32, 833);
        let lost = rand(id, 0, 834) < m.by([0.28, 0.0, 0.0, 0.0, 0.0]);
        if d < nail && lost {
            // The hole a nail was pulled from.
            face = covered(
                face,
                GRIME,
                0.9 * (1.0 - smoothstep(0.35 * nail, 0.6 * nail, d)),
            );
        } else if d < nail {
            nailed = Some(relief(s, t, 0.7, |s, t| {
                let (r, a) = (s.hypot(t), t.atan2(s));
                dome((nearest(a, step, step / 2.0) * r).hypot(r - ring), nail)
            }));
        }
        if !lost {
            k *= 1.0 - 0.5 * (1.0 - smoothstep(nail, nail * 1.7, d));
        }
    }
    if let Some(light) = nailed {
        return warmly_lit(brass_by(x * 3.0, y * 3.0, 811, 0.2, m), 0.9 * light);
    }
    if m.fine(Rarity::Legendary) {
        // Gold leaf rubbed into all the tooling.
        let gold = brass_by(x * 3.0, y * 3.0, 835, 0.0, m);
        return over(
            lit(face, k),
            warmly_lit(gold, 0.45 + 0.4 * k),
            0.85 * smoothstep(0.35, 0.9, cut),
        );
    }
    let scuff = patches(x * 3.0, y * 3.0, 6, m.by([0.48, 0.6, 0.72, 9.0, 9.0]), 832);
    face = covered(
        face,
        scale(OCHRE, m.by([0.55, 0.8, 0.8, 0.8, 0.8])),
        0.3 * scuff,
    );
    lit(face, k)
}

fn cowhide(s: f32, t: f32, x: f32, y: f32, m: Make) -> Texel {
    let (gx, gy) = (x * 2.0, y * 2.0);
    let (wx, wy) = warp(gx, gy, 14.0, 841);
    let blotch = smoothstep(
        0.5,
        0.53,
        fbm(wx, wy, 5, 2, 842) + 0.08 * noise2(gx, gy, 90, 14, 843) - 0.04,
    );
    let hair = noise2(gx, gy, 110, 12, 844);
    let long = noise2(gx + 2.0 * noise(gx, gy, 8, 845), gy, 64, 5, 846);
    let (tan, dark) = m.by([
        ([0.45, 0.365, 0.275], [0.21, 0.16, 0.125]),
        ([0.6, 0.46, 0.32], [0.24, 0.155, 0.105]),
        ([0.65, 0.49, 0.325], [0.235, 0.14, 0.092]),
        ([0.68, 0.505, 0.325], [0.225, 0.128, 0.082]),
        ([0.72, 0.53, 0.335], [0.215, 0.118, 0.074]),
    ]);
    let col = mix(tan, dark, blotch);
    let mut k = 0.72 + m.by([0.46, 0.4, 0.36, 0.33, 0.3]) * hair + 0.25 * (long - 0.5);
    // Brushed so that it lies in long smooth locks with light along them.
    k += m.by([0.0, 0.0, 0.1, 0.16, 0.2]) * smoothstep(0.55, 0.85, long);
    k *= 1.0 + 0.2 * (1.0 - smoothstep(0.0, 0.16, s));
    let edge = (1.0 - s).min(t).min(1.0 - t);
    let bald = 1.0 - smoothstep(0.03, 0.12, edge + 0.05 * (hair - 0.5));
    let mut bare = bald * m.by([1.0, 1.0, 0.7, 0.5, 0.4]);
    if m.wear > 0.3 {
        // Worn to the hide wherever it has been struck and rubbed.
        bare = bare.max(patches(gx, gy, 8, m.by([0.55, 0.68, 9.0, 9.0, 9.0]), 847));
    }
    let hide = m.by([
        [0.33, 0.265, 0.2],
        [0.48, 0.37, 0.255],
        [0.5, 0.375, 0.25],
        [0.51, 0.375, 0.245],
        [0.52, 0.375, 0.24],
    ]);
    let coat = (scale(col, k), 0.1 * m.sheen * long);
    let pelt = over(coat, (scale(hide, 0.8 + 0.3 * hair), 0.0), bare);
    soiled(pelt, gx, gy, 6, 848, m)
}
