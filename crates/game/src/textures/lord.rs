//! The lord's skin: one picture, cut into patches that the model lays over
//! its parts.
//!
//! The lord wears blackened plate etched and trimmed in tarnished gold over
//! a tattered robe of blood red, a deeper red cape behind, a closed helm
//! with a T-shaped slit under a jewelled crown, dark ridged horns, and
//! carries a notched, bloodied greatsword.

use super::{
    brute::{
        At, DRIED, Patch, band, blob, grit, hide, mail, metal, nearest, patched, rivet, segment,
    },
    *,
};

// ---------------------------------------------------------------------------
// Where each part's picture is (texture units, 128 across).

/// The cuirass round the trunk, as a mirrored half: spine on the left,
/// breastbone on the right, the gorget at the top (y 1.17) and the waist at
/// the bottom (y 0.72).
pub const CUIRASS: Rect = Rect::new(0.0, 0.0, 40.0, 32.0);
/// The closed helm, wrapped round, its face in the middle, from the top
/// (y 1.31) to the neck (y 1.13).
pub const HELM: Rect = Rect::new(42.0, 0.0, 82.0, 18.0);
/// The crown's band, wrapped round, front in the middle.
pub const CROWN: Rect = Rect::new(84.0, 0.0, 118.0, 6.0);
/// Tarnished gold, for small fittings and the crown's points.
pub const GOLD: Rect = Rect::new(120.0, 0.0, 128.0, 8.0);
/// A horn, wrapped round: its tip at the top, its root at the bottom.
pub const HORN: Rect = Rect::new(84.0, 8.0, 96.0, 28.0);
/// One of the lames under a pauldron.
pub const LAME: Rect = Rect::new(98.0, 8.0, 118.0, 14.0);
/// Blackened steel, for small fittings.
pub const STEEL: Rect = Rect::new(120.0, 10.0, 128.0, 16.0);
/// The lames round the waist, as a mirrored half: back on the left.
pub const FAULD: Rect = Rect::new(98.0, 18.0, 128.0, 24.0);
/// A pauldron's dome, wrapped round: the top at the top.
pub const PAULDRON: Rect = Rect::new(42.0, 20.0, 78.0, 32.0);
/// The robe, as a mirrored half: back on the left, the front's middle on
/// the right, the waist (y 0.8) at the top and the hem (y 0) at the bottom.
pub const ROBE: Rect = Rect::new(0.0, 34.0, 48.0, 90.0);
/// The cape, as a mirrored half: the middle of the back on the left, its
/// outer edge on the right, the shoulders (y 1.12) at the top.
pub const CAPE: Rect = Rect::new(50.0, 34.0, 82.0, 92.0);
/// The upper arm in mail with a plate on its outside, wrapped round:
/// shoulder at the top, the front in the middle.
pub const ARM: Rect = Rect::new(84.0, 30.0, 110.0, 46.0);
/// The forearm's vambrace, wrapped round: elbow at the top.
pub const FOREARM: Rect = Rect::new(84.0, 48.0, 110.0, 62.0);
/// A gauntlet, wrapped round: wrist at the top.
pub const HAND: Rect = Rect::new(84.0, 64.0, 104.0, 76.0);
/// The greatsword's blade, seen flat: the point at the top, the guard at
/// the bottom.
pub const BLADE: Rect = Rect::new(114.0, 30.0, 124.0, 80.0);
/// The sword's grip, wrapped round: the guard end at the top.
pub const GRIP: Rect = Rect::new(84.0, 80.0, 98.0, 96.0);
/// The dark lining inside the robe and the cape, as a mirrored half.
pub const LINING: Rect = Rect::new(0.0, 92.0, 48.0, 110.0);

/// Every patch of the lord's skin.
#[cfg(test)]
pub const PATCHES: [Rect; 17] = [
    CUIRASS, HELM, CROWN, GOLD, HORN, LAME, STEEL, FAULD, PAULDRON, ROBE, CAPE, ARM, FOREARM, HAND,
    BLADE, GRIP, LINING,
];

/// The lord's skin.
pub fn lord_skin() -> Image {
    patched(&[
        Patch::new(CUIRASS, false, cuirass),
        Patch::new(HELM, true, helm),
        Patch::new(CROWN, true, crown),
        Patch::new(GOLD, false, |a| scale(metal(a, GILT, -1.0, 500), 0.85)),
        Patch::new(HORN, true, horn),
        Patch::new(LAME, false, lame),
        Patch::new(STEEL, false, |a| blackened(a, 501)),
        Patch::new(FAULD, false, fauld),
        Patch::new(PAULDRON, true, pauldron),
        Patch::new(ROBE, false, robe),
        Patch::new(CAPE, false, cape),
        Patch::new(ARM, true, arm),
        Patch::new(FOREARM, true, forearm),
        Patch::new(HAND, true, hand),
        Patch::new(BLADE, false, blade),
        Patch::new(GRIP, true, grip),
        Patch::new(LINING, false, lining),
    ])
}

// ---------------------------------------------------------------------------
// The lord's colours.

const BLACK_STEEL: [f32; 3] = [0.2, 0.195, 0.2];
const WORN_STEEL: [f32; 3] = [0.44, 0.43, 0.42];
const GILT: [f32; 3] = [0.66, 0.51, 0.25];
const RED: [f32; 3] = [0.41, 0.1, 0.08];
const DEEP_RED: [f32; 3] = [0.3, 0.075, 0.062];
const LINING_RED: [f32; 3] = [0.12, 0.05, 0.045];
const SLIT: [f32; 3] = [0.07, 0.065, 0.07];
const BLADE_STEEL: [f32; 3] = [0.33, 0.335, 0.34];

fn blackened(a: &At, seed: u32) -> [f32; 3] {
    let worn = smoothstep(0.6, 0.8, fbm(a.nx, a.ny, 10, 3, seed.wrapping_add(9)));
    // No rust patches (`-1`): only a fine, dark pitting of it.
    let col = metal(a, mix(BLACK_STEEL, WORN_STEEL, 0.35 * worn), -1.0, seed);
    let pits = smoothstep(0.72, 0.86, grit(a, seed.wrapping_add(10)))
        * smoothstep(0.5, 0.7, fbm(a.nx, a.ny, 8, 2, seed.wrapping_add(11)));
    mix(col, [0.17, 0.11, 0.08], 0.6 * pits)
}

/// Bare steel worn bright through the black along a plate's edge, chipped
/// here and there: `d` is how far in from the edge. It keeps the plate's
/// shape readable in poor light.
fn wear(col: [f32; 3], a: &At, d: f32, seed: u32) -> [f32; 3] {
    let chip = 0.5 + 0.5 * smoothstep(0.3, 0.6, noise(a.nx, a.ny, 48, seed));
    let m = band(d, 0.35, 0.3, 0.35) * chip;
    mix(
        col,
        scale(WORN_STEEL, 0.9 + 0.3 * grit(a, seed.wrapping_add(1))),
        0.9 * m,
    )
}

/// A raised edge of plate catching the light, `d` units in from it.
fn lit_edge(d: f32) -> f32 {
    0.45 * band(d, 0.5, 0.3, 0.4) - 0.3 * band(d, 1.4, 0.2, 0.3)
}

/// A gold line etched into plate, `d` from its middle: how much gold shows.
fn etched(d: f32) -> f32 {
    band(d, 0.0, 0.22, 0.18)
}

fn cloth(a: &At, base: [f32; 3], period: f32, seed: u32) -> [f32; 3] {
    let (wx, wy) = warp(a.nx, a.ny, 4.0, seed);
    // Hanging folds: light ridges and dark hollows in turn across the
    // patch, closer together towards its top, wandering a little.
    // Each fold its own width: the phase runs on unevenly across.
    let uneven = 1.8 * (fbm2(a.u * 3.0, a.ny * 0.5, 3, 2, 2, seed.wrapping_add(5)) - 0.5);
    let spacing = period * (0.65 + 0.35 * a.t());
    let phase = a.u / spacing + uneven + 0.15 * (a.v / period).sin();
    let ridge = 0.5 + 0.5 * (phase * TAU).sin();
    // Some folds stand out further than others.
    let depth = 0.55 + 0.45 * noise(phase.floor() * 11.0, 3.0, 128, seed.wrapping_add(6));
    let ridge = 0.5 + (ridge - 0.5) * depth;
    let fine = fbm2(wx, wy, 24, 2, 2, seed.wrapping_add(1));
    let mut k = 0.38 + 0.7 * ridge.powf(1.3) + 0.2 * (fine - 0.5);
    // Broad, slow light across the whole drape.
    k *= 0.85 + 0.3 * fbm2(a.nx, a.ny, 2, 1, 2, seed.wrapping_add(7));
    let weave = (a.nx * TAU / 1.5).cos() * (a.ny * TAU / 1.5).cos();
    k *= 1.0 + 0.06 * weave;
    k *= 0.94 + 0.12 * noise2(a.nx, a.ny, 4, 96, seed.wrapping_add(2));
    // Threadbare patches and old stains.
    k += 0.08 * smoothstep(0.62, 0.8, fbm(a.nx, a.ny, 8, 3, seed.wrapping_add(3)));
    let stain = smoothstep(0.58, 0.78, fbm(wx, wy, 6, 3, seed.wrapping_add(4)));
    let col = mix(base, scale(UMBER, 0.5), 0.35 * stain);
    // Hollows go colder and greyer as well as darker.
    let col = mix(col, [0.1, 0.06, 0.06], 0.4 * (1.0 - ridge));
    scale(col, k)
}

// ---------------------------------------------------------------------------
// The lord's patches.

/// The cuirass, spine on the left: a backplate, straps at the side, the
/// breastplate etched in gold with a horned sigil, a ridge down the front,
/// two gorget lames at the top.
fn cuirass(a: &At) -> [f32; 3] {
    let (u, v, w) = (a.u, a.v, a.w);
    let row = |y: f32| (1.17 - y) / 0.45 * a.h;
    let mut col = blackened(a, 510);
    let mut k = 0.78 + 0.3 * (1.0 - a.t());
    let side = u - 0.5 * w;
    // The plates' edges either side of the straps under the arm.
    let gap = side.abs();
    if gap < 2.0 {
        col = hide(a, [0.2, 0.15, 0.11], 511);
        k = 0.7;
        for strap in [row(1.02), row(0.9)] {
            let s = band(v, strap, 0.8, 0.15);
            col = mix(col, hide(a, [0.28, 0.2, 0.14], 512), s);
            col = mix(
                col,
                metal(a, GILT, 0.0, 513),
                s * band(side, 0.0, 0.7, 0.2) * (1.0 - band(side, 0.0, 0.3, 0.1)),
            );
        }
    } else {
        k += lit_edge(gap - 2.0);
        // Rivets down the plates' edges.
        let du = gap - 3.0;
        col = rivet(col, GILT, du, nearest(v, row(1.08), 3.0, 4), 0.55);
    }
    // The spine's ridge and the breastbone's ridge, lit on one side.
    k += 0.2 * band(u, 0.8, 0.4, 0.5) - 0.1 * band(u, 2.2, 0.5, 0.8);
    let front = w - u;
    k += 0.25 * band(front, 0.6, 0.35, 0.5);
    k *= 1.0 - 0.15 * band(front, 2.4, 0.6, 1.0);
    // The breastplate swells: lit across the chest, shaded under it.
    k += 0.15 * blob(front - 5.0, v - row(1.02), 9.0, 6.0);
    k *= 1.0 - 0.3 * band(v, row(0.86), 0.6, 1.2) * smoothstep(0.5 * w, 0.6 * w, u);
    // The gorget: two lames round the neck, gilt along their lower edges.
    for lame in [row(1.14), row(1.1)] {
        k += 0.3 * band(v, lame - 0.2, 0.2, 0.3);
        k *= 1.0 - 0.4 * band(v, lame + 0.3, 0.15, 0.25);
        col = mix(col, metal(a, GILT, 0.0, 514), etched(v - lame + 0.6));
    }
    k *= 1.0 - 0.4 * smoothstep(row(1.13), row(1.17), v);
    col = scale(col, k);
    let gold = metal(a, GILT, 0.0, 515);
    // Gilt etching: a border round the breastplate, and the sigil, a ring
    // with horns sweeping up from it and a blade falling through it.
    if u > 0.5 * w + 2.0 {
        let border = etched(gap - 3.8).max(etched(v - row(0.85)));
        let centre = (w, row(1.0));
        let ring = etched(((front).hypot(v - centre.1) - 3.0) / 1.2);
        let horn = etched(segment((front, v), (2.2, centre.1 - 2.0), (5.5, centre.1 - 6.5)) / 1.1)
            * smoothstep(centre.1 - 1.0, centre.1 - 2.0, v);
        let sword = etched(front / 1.2) * band(v, centre.1 + 1.0, 6.0, 0.4);
        let mark = border.max(ring).max(horn).max(sword);
        col = mix(col, gold, 0.9 * mark);
    }
    if gap >= 2.0 {
        col = wear(col, a, gap - 2.0, 517);
    }
    for lame in [row(1.14), row(1.1)] {
        col = wear(col, a, lame + 0.15 - v, 518);
    }
    col = wear(col, a, front + 0.35 - 0.6, 519);
    wear(col, a, v - row(0.74), 520)
}

/// The closed helm, front in the middle: a ridge over the crown, a heavy
/// brow, a T-shaped slit edged in gilt, breathing holes, a neck guard of
/// lames behind.
fn helm(a: &At) -> [f32; 3] {
    let (u, v, w) = (a.u, a.v, a.w);
    let row = |y: f32| (1.31 - y) / 0.18 * a.h;
    let du = u - 0.5 * w;
    let x = du.abs();
    let mut col = blackened(a, 520);
    let mut k = 0.72 + 0.4 * (1.0 - a.t());
    // The face turns towards the light; the back turns away.
    k *= 1.0 - 0.25 * smoothstep(5.0, 16.0, x);
    // The ridge over the crown, lit on its left.
    k += 0.25 * band(du, -0.4, 0.3, 0.4) - 0.15 * band(du, 0.6, 0.3, 0.4);
    // The brow: a raised band over the slit.
    let brow = row(1.232);
    k += 0.3 * band(v, brow - 0.4, 0.3, 0.4) * (1.0 - smoothstep(6.0, 8.0, x));
    k *= 1.0 - 0.3 * band(v, brow + 0.5, 0.2, 0.3) * (1.0 - smoothstep(6.0, 8.0, x));
    col = scale(col, k);
    // The slit: across the eyes, and down the middle of the face.
    let eyes = band(v, row(1.216), 0.7, 0.2) * (1.0 - smoothstep(3.9, 4.2, x));
    let down = band(du, 0.0, 0.4, 0.15)
        * band(
            v,
            (row(1.216) + row(1.155)) / 2.0,
            (row(1.155) - row(1.216)) / 2.0,
            0.2,
        );
    let slit = eyes.max(down);
    let rim = (band(v, row(1.216), 1.25, 0.2) * (1.0 - smoothstep(4.5, 4.8, x))).max(
        band(du, 0.0, 0.9, 0.15)
            * band(
                v,
                (row(1.216) + row(1.15)) / 2.0,
                (row(1.15) - row(1.216)) / 2.0 + 0.3,
                0.2,
            ),
    );
    let gold = metal(a, GILT, 0.0, 521);
    col = mix(col, scale(gold, 0.9), 0.85 * (rim - slit).max(0.0));
    col = mix(col, SLIT, slit);
    // Breathing holes on the cheeks.
    for (hx, hy) in [(4.0, 1.175), (5.0, 1.175), (4.5, 1.162), (5.5, 1.162)] {
        let hole = blob(x - hx, v - row(hy), 0.35, 0.35);
        col = mix(col, SLIT, 0.9 * hole);
    }
    // Rivets along the bottom edge and round the brow at the back.
    col = rivet(col, GILT, nearest(u, 1.5, 3.0, 13), v - row(1.142), 0.45);
    // The neck guard's lames behind.
    let back = smoothstep(8.0, 11.0, x);
    for lame in [row(1.185), row(1.16)] {
        col = scale(
            col,
            1.0 + back
                * (0.3 * band(v, lame - 0.3, 0.2, 0.3) - 0.4 * band(v, lame + 0.2, 0.15, 0.2)),
        );
    }
    col = scale(col, 1.0 - 0.45 * smoothstep(row(1.15), row(1.13), v));
    col = wear(col, a, (v - (brow - 0.75)).abs() * 1.4 + 0.35 - 0.2, 523);
    col = wear(col, a, du.abs() + 0.15, 524);
    col = wear(col, a, row(1.135) - v, 525);
    for lame in [row(1.185), row(1.16)] {
        col = mix(col, wear(col, a, lame + 0.25 - v, 526), back);
    }
    col
}

/// The crown's band: tarnished gold, engraved at its edges, set with dull
/// red stones, a big one in front.
fn crown(a: &At) -> [f32; 3] {
    let (u, v, h) = (a.u, a.v, a.h);
    let mut col = metal(a, GILT, 0.0, 530);
    let mut k = 0.9 + 0.3 * band(v, 0.5, 0.3, 0.4) - 0.35 * band(v, h - 0.3, 0.3, 0.3);
    k *= 1.0 - 0.35 * (band(v, 1.2, 0.1, 0.15) + band(v, h - 1.3, 0.1, 0.15));
    // Verdigris in the engraving.
    col = mix(
        col,
        [0.32, 0.38, 0.3],
        0.35 * smoothstep(0.55, 0.75, fbm(a.nx, a.ny, 24, 2, 531))
            * (1.0 - band(v, h / 2.0, 1.4, 0.4)),
    );
    col = scale(col, k);
    let du = (u - a.w / 2.0 + 3.0).rem_euclid(6.0) - 3.0;
    let front = (u - a.w / 2.0).abs() < 3.0;
    let r = if front { 1.6 } else { 1.05 };
    let stone = blob(du, v - h / 2.0, r, r);
    let lit = (-(0.5 * du + 0.8 * (v - h / 2.0)) / r).clamp(-1.0, 1.0);
    let gem = scale(
        [0.42, 0.05, 0.05],
        0.8 + 0.5 * lit + 0.6 * blob(du + 0.35 * r, v - h / 2.0 + 0.35 * r, 0.3 * r, 0.3 * r),
    );
    mix(col, gem, stone)
}

/// A horn, tip at the top: dark and ridged at the root, paling towards the
/// smooth tip, with fine streaks along it.
fn horn(a: &At) -> [f32; 3] {
    let t = a.t();
    let col = mix(
        [0.62, 0.56, 0.44],
        [0.2, 0.16, 0.12],
        smoothstep(0.1, 0.85, t),
    );
    let ridge = (a.v * (1.2 + 1.6 * t) + 2.0 * noise(a.nx, a.ny, 16, 540)).sin();
    let mut k = 0.9 + 0.25 * ridge * smoothstep(0.2, 0.6, t);
    k *= 0.9 + 0.2 * noise2(a.nx, a.ny, 64, 3, 541);
    k *= 0.85 + 0.25 * (grit(a, 542) - 0.5);
    scale(col, k)
}

/// A lame under a pauldron: blackened, gilt along its lower edge, riveted.
fn lame(a: &At) -> [f32; 3] {
    let (u, v, w, h) = (a.u, a.v, a.w, a.h);
    let mut col = blackened(a, 550);
    let k = 0.6 + 0.4 * smoothstep(0.0, 2.5, v) + lit_edge(h - v) * 0.6;
    col = scale(col, k);
    col = mix(col, metal(a, GILT, 0.0, 551), etched(v - (h - 1.6)));
    col = wear(col, a, h - v, 552);
    col = wear(col, a, u.min(w - u), 553);
    for x in [1.8, w / 2.0, w - 1.8] {
        col = rivet(col, GILT, u - x, v - h * 0.45, 0.55);
    }
    col
}

/// The lames round the waist, back on the left: two bands of blackened
/// steel edged in gilt, riveted.
fn fauld(a: &At) -> [f32; 3] {
    let (u, v, h) = (a.u, a.v, a.h);
    let half = h / 2.0;
    let lv = v.rem_euclid(half);
    let mut col = blackened(a, 560);
    let k = 0.62 + 0.45 * smoothstep(0.0, 1.5, lv) + 0.35 * band(lv, half - 0.6, 0.25, 0.3)
        - 0.35 * band(lv, half - 0.05, 0.1, 0.2);
    col = scale(col, k);
    col = mix(
        col,
        metal(a, GILT, 0.0, 561),
        0.8 * etched(lv - (half - 1.0)),
    );
    col = wear(col, a, half - lv, 562);
    rivet(col, GILT, nearest(u, 2.0, 4.0, 8), lv - 1.2, 0.5)
}

/// A pauldron's dome: blackened, fluted, a gilt edge and rivets, worn grey
/// on top.
fn pauldron(a: &At) -> [f32; 3] {
    let (u, v, h) = (a.u, a.v, a.h);
    let mut col = blackened(a, 570);
    let mut k = 0.7 + 0.45 * (1.0 - a.t());
    k += 0.12 * (a.s() * TAU * 8.0).cos() * smoothstep(1.0, 4.0, v);
    k += 0.35 * band(v, h - 1.6, 0.3, 0.4);
    k *= 1.0 - 0.5 * band(v, h - 0.2, 0.3, 0.3);
    col = scale(col, k);
    let gold = metal(a, GILT, 0.0, 571);
    col = mix(col, gold, 0.85 * etched(v - (h - 2.6)));
    // A gilt line spiralling down from the top.
    let spiral = ((u + 2.0 * v) / 6.0).rem_euclid(1.0);
    col = mix(
        col,
        gold,
        0.6 * etched((spiral - 0.5) * 6.0) * band(v, h * 0.45, h * 0.3, 1.0),
    );
    col = wear(col, a, h - v, 572);
    // The flutes' crests worn bright towards the rim.
    let crest = (a.s() * 8.0 + 0.5).rem_euclid(1.0) - 0.5;
    let up = 2.0 * smoothstep(h * 0.75, h * 0.3, v);
    col = wear(col, a, crest.abs() * a.w / 8.0 + 0.35 + up, 573);
    let du = (u + 1.5).rem_euclid(3.0) - 1.5;
    rivet(col, GILT, du, v - (h - 3.6), 0.55)
}

fn robe(a: &At) -> [f32; 3] {
    let (u, v, w) = (a.u, a.v, a.w);
    let row = |y: f32| (0.8 - y) / 0.8 * a.h;
    let mut col = cloth(a, RED, 7.0, 580);
    // The front panel, near black.
    let front = w - u;
    if front < 4.5 {
        col = cloth(a, [0.075, 0.055, 0.055], 4.0, 581);
    }
    let gold = scale(metal(a, GILT, -1.0, 582), 0.75);
    col = mix(col, gold, 0.7 * band(front, 4.8, 0.35, 0.2));
    // The embroidered band: a zigzag between two lines.
    let (top, bottom) = (row(0.15), row(0.09));
    let mid = (top + bottom) / 2.0;
    let zig = ((u / 3.0).rem_euclid(1.0) - 0.5).abs() * 2.0;
    let zigzag = etched((v - (top + 0.6 + zig * (bottom - top - 1.2))) / 1.3);
    let lines = etched(v - top).max(etched(v - bottom));
    if v > top - 1.0 && v < bottom + 1.0 {
        col = mix(
            col,
            scale(DEEP_RED, 0.5),
            0.6 * band(v, mid, (bottom - top) / 2.0, 0.3),
        );
        col = mix(col, gold, 0.8 * lines.max(zigzag));
    }
    // The waist under the faulds, in shadow; grime rising from the floor,
    // and old blood dried brown in the hem, in uneven tide-marks.
    let mut k = 1.0 - 0.45 * smoothstep(row(0.68), row(0.8), v);
    k *= 1.0 - 0.35 * smoothstep(row(0.3), row(0.0), v);
    col = mix(
        col,
        scale(UMBER, 0.45),
        0.4 * smoothstep(row(0.22), row(0.0), v) * grit(a, 583),
    );
    let tide = row(0.12) + 6.0 * (fbm(a.nx, a.ny, 6, 2, 586) - 0.5);
    col = mix(
        col,
        scale(DRIED, 0.8),
        0.5 * smoothstep(tide - 1.0, tide + 1.5, v),
    );
    // The hem, frayed to threads and holes.
    let fray =
        smoothstep(row(0.07), row(0.0), v) * smoothstep(0.35, 0.65, noise2(a.nx, a.ny, 64, 6, 584));
    k *= 1.0 - 0.6 * fray;
    scale(col, k)
}

fn cape(a: &At) -> [f32; 3] {
    let (u, v, w) = (a.u, a.v, a.w);
    let row = |y: f32| (1.12 - y) / 1.12 * a.h;
    let mut col = cloth(a, DEEP_RED, 6.0, 590);
    let mut k = 0.85 + 0.2 * smoothstep(row(1.12), row(0.9), v);
    k *= 1.0 - 0.35 * smoothstep(row(0.35), row(0.0), v);
    let gold = scale(metal(a, GILT, -1.0, 591), 0.7);
    col = mix(col, gold, 0.65 * band(w - u, 1.2, 0.45, 0.2));
    // Filth and old blood soaked up from the floor, in uneven tide-marks.
    col = mix(
        col,
        scale(UMBER, 0.45),
        0.45 * smoothstep(row(0.3), row(0.0), v) * grit(a, 592),
    );
    let tide = row(0.15) + 8.0 * (fbm(a.nx, a.ny, 5, 2, 594) - 0.5);
    col = mix(
        col,
        scale(DRIED, 0.75),
        0.55 * smoothstep(tide - 1.0, tide + 2.0, v),
    );
    // Holes and tears near the bottom.
    let tear =
        smoothstep(row(0.14), row(0.0), v) * smoothstep(0.4, 0.6, noise2(a.nx, a.ny, 24, 4, 593));
    k *= 1.0 - 0.7 * tear;
    scale(col, k)
}

/// The lining inside the robe and the cape: dark red-black cloth in
/// folds, filthy towards the hem.
fn lining(a: &At) -> [f32; 3] {
    let col = cloth(a, LINING_RED, 6.0, 650);
    scale(col, 1.0 - 0.4 * smoothstep(0.6, 1.0, a.t()))
}

/// The upper arm: a mail sleeve, with a gilt-edged plate over its outside.
fn arm(a: &At) -> [f32; 3] {
    let (u, v, h) = (a.u, a.v, a.h);
    let ring = mail(u, v, 1.1);
    let mut col = scale(
        mix(BLACK_STEEL, WORN_STEEL, 0.5),
        ring * (0.8 + 0.3 * (1.0 - a.t())),
    );
    let outer = a.round(0.25);
    let plate = 1.0 - smoothstep(5.5, 5.9, outer);
    let span = band(v, h * 0.45, h * 0.4, 0.2);
    if plate * span > 0.0 {
        let mut p = blackened(a, 600);
        let k = 0.75 + 0.35 * (1.0 - (outer / 5.5).powi(2)) + lit_edge(h * 0.85 - v) * 0.5;
        p = scale(p, k);
        p = mix(
            p,
            metal(a, GILT, 0.0, 601),
            0.8 * etched(outer - 4.8).max(etched(v - h * 0.12)),
        );
        p = rivet(p, GILT, outer - 3.8, nearest(v, h * 0.2, 3.5, 4), 0.45);
        p = wear(p, a, 5.5 - outer, 602);
        p = wear(p, a, h * 0.85 - v, 603);
        col = mix(col, p, plate * span);
    }
    scale(col, 1.0 - 0.4 * band(outer, 5.9, 0.2, 0.4) * span)
}

/// The forearm: a vambrace of blackened plate with gilt bands at either
/// end, a ridge down its outside and a hinge down its inside.
fn forearm(a: &At) -> [f32; 3] {
    let (v, h) = (a.v, a.h);
    let mut col = blackened(a, 610);
    let outer = a.round(0.25);
    let mut k = 0.75 + 0.3 * (1.0 - a.t()) + 0.2 * band(outer, 0.0, 0.5, 1.5);
    k *= 1.0 - 0.4 * band(a.round(0.75), 0.0, 0.25, 0.3);
    col = scale(col, k);
    let gold = metal(a, GILT, 0.0, 611);
    for b in [1.6, h - 1.4] {
        let g = band(v, b, 0.6, 0.15);
        col = mix(col, scale(gold, 1.0 + 0.3 * (b - v)), g);
    }
    col = rivet(
        col,
        GILT,
        a.round(0.75) - 0.9,
        nearest(v, 3.5, 3.0, 3),
        0.45,
    );
    col = wear(col, a, v - 2.3, 612);
    col = wear(col, a, h - 2.1 - v, 613);
    wear(col, a, outer + 0.35, 614)
}

/// A gauntlet: lames across the back of the hand, plates on the fingers.
fn hand(a: &At) -> [f32; 3] {
    let (v, h) = (a.v, a.h);
    let col = blackened(a, 620);
    let lv = (v / 1.6).rem_euclid(1.0);
    let mut k = 0.7 + 0.35 * lv - 0.3 * band(lv, 0.0, 0.08, 0.1);
    k *= 0.9 + 0.2 * (1.0 - a.t());
    let mut out = scale(col, k);
    out = mix(out, metal(a, GILT, 0.0, 621), 0.7 * etched(v - 1.0));
    out = wear(out, a, (1.0 - lv) * 1.6, 622);
    scale(out, 1.0 - 0.3 * smoothstep(h - 2.0, h, v))
}

fn blade(a: &At) -> [f32; 3] {
    let (u, v, w, h) = (a.u, a.v, a.w, a.h);
    let cu = u - w / 2.0;
    let mut col = metal(a, BLADE_STEEL, -1.0, 630);
    let edge = w / 2.0 - cu.abs();
    let mut k = 1.0 + 0.25 * smoothstep(1.6, 0.4, edge) - 0.15 * band(edge, 1.8, 0.15, 0.3);
    // The fuller, stopping short of the point.
    let fuller = band(cu, 0.0, 0.8, 0.35) * smoothstep(0.22 * h, 0.3 * h, v);
    k *= 1.0 - 0.35 * fuller;
    k += 0.2 * band(cu, 0.9, 0.15, 0.2) * smoothstep(0.22 * h, 0.3 * h, v);
    // Nicks along the edges.
    let nick = smoothstep(0.75, 0.85, noise2(a.nx, a.ny, 4, 48, 631)) * smoothstep(1.2, 0.3, edge);
    k *= 1.0 - 0.5 * nick;
    col = scale(col, k);
    col = mix(
        col,
        scale(BLADE_STEEL, 0.7),
        0.4 * grit(a, 632) * smoothstep(0.6, 1.0, a.t()),
    );
    // Old blood, dried a dark brown-red, along one edge and run down
    // towards the guard.
    let (wx, wy) = warp(a.nx, a.ny, 5.0, 633);
    let reach = 1.2 + 2.2 * fbm(wx, wy, 8, 3, 634);
    let along = smoothstep(0.15 * h, 0.4 * h, v) * (1.0 - smoothstep(0.85 * h, h, v));
    let stain = smoothstep(reach + 0.4, reach - 0.4, w - u) * along;
    let drip = smoothstep(0.7, 0.85, noise2(a.nx, a.ny, 24, 3, 635)) * along * 0.7;
    mix(
        col,
        scale([0.2, 0.075, 0.05], 0.8 + 0.4 * grit(a, 636)),
        0.9 * stain.max(drip),
    )
}

/// The grip: dark leather bound with gilt wire.
fn grip(a: &At) -> [f32; 3] {
    let col = hide(a, [0.22, 0.15, 0.11], 640);
    let wrap = ((a.u + 1.4 * a.v) / 2.0).rem_euclid(1.0);
    let k = 0.8 + 0.3 * wrap;
    let wire = band(wrap, 0.05, 0.05, 0.06);
    mix(scale(col, k), metal(a, GILT, 0.0, 641), 0.7 * wire)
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
    fn red_is_the_lords_one_strong_colour() {
        // The robe is clearly red; the plate is dark and near grey.
        let skin = lord_skin();
        let mean = |r: Rect| {
            let mut sum = [0.0f32; 3];
            let mut n = 0.0;
            for y in (r.y0 as u32 * 2 + 2)..(r.y1 as u32 * 2 - 2) {
                for x in (r.x0 as u32 * 2 + 2)..(r.x1 as u32 * 2 - 2) {
                    let p = skin.get(x, y);
                    for c in 0..3 {
                        sum[c] += f32::from(p[c]);
                    }
                    n += 1.0;
                }
            }
            sum.map(|s| s / n)
        };
        let robe = mean(ROBE);
        assert!(robe[0] > 2.0 * robe[1] && robe[0] > 50.0, "{robe:?}");
        let plate = mean(CUIRASS);
        assert!(plate[0] < 90.0 && plate[0] < 1.6 * plate[2], "{plate:?}");
    }
}
