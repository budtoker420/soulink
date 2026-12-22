//! The tomb guardian's skin: one picture, cut into patches that the model
//! lays over its parts.
//!
//! The guardian is an effigy got up off its tomb: armour, mail and cloth
//! all carved out of the one pale stone, weathered, cracked and chipped,
//! dust lying where it lay face up and lichen where the damp got at it. Its
//! maul is the same stone strapped in rusted iron, the only thing about it
//! that is not.

use super::{
    brute::{At, Patch, band, blob, grit, mail, metal, nearest, patched, segment},
    skeleton::pores,
    *,
};

// ---------------------------------------------------------------------------
// Where each part's picture is (texture units, 128 across).

/// The breastplate round the trunk, as a mirrored half: spine on the left,
/// breastbone on the right, the neck (y 1.09) at the top and under the
/// belt (y 0.66) at the bottom.
pub const CUIRASS: Rect = Rect::new(0.0, 0.0, 40.0, 34.0);
/// The great helm, wrapped round, its face in the middle, from its flat
/// top (y 1.318) to the neck (y 1.05).
pub const HELM: Rect = Rect::new(42.0, 0.0, 86.0, 22.0);
/// Plain weathered stone, for small parts and broken edges.
pub const STONE: Rect = Rect::new(88.0, 0.0, 112.0, 24.0);
/// Rusted iron.
pub const IRON: Rect = Rect::new(114.0, 0.0, 128.0, 12.0);
/// The dark inside of what is hollow.
pub const DARK: Rect = Rect::new(114.0, 14.0, 128.0, 24.0);
/// The carved skirt, as a mirrored half: back on the left.
pub const SKIRT: Rect = Rect::new(0.0, 36.0, 40.0, 54.0);
/// A pauldron's dome, wrapped round: the top at the top.
pub const PAULDRON: Rect = Rect::new(42.0, 24.0, 80.0, 36.0);
/// One of the lames under a pauldron.
pub const LAME: Rect = Rect::new(88.0, 26.0, 112.0, 33.0);
/// The upper arm in carved mail, a plate on its outside, wrapped round.
pub const ARM: Rect = Rect::new(50.0, 38.0, 80.0, 54.0);
/// The forearm's vambrace, wrapped round: elbow at the top.
pub const FOREARM: Rect = Rect::new(82.0, 38.0, 110.0, 54.0);
/// A gauntlet, wrapped round: wrist at the top.
pub const HAND: Rect = Rect::new(112.0, 38.0, 128.0, 52.0);
/// The piece of the tomb's lid on its back, seen from behind.
pub const SLAB: Rect = Rect::new(0.0, 56.0, 48.0, 104.0);
/// The thigh in carved mail, wrapped round: hip at the top.
pub const THIGH: Rect = Rect::new(50.0, 56.0, 80.0, 74.0);
/// The shin in its greave, wrapped round: knee at the top.
pub const SHIN: Rect = Rect::new(82.0, 56.0, 110.0, 74.0);
/// The maul's haft, wrapped round: the head end at the top.
pub const HAFT: Rect = Rect::new(114.0, 56.0, 128.0, 104.0);
/// A sabaton, wrapped round the foot: toe at the top, the instep in the
/// middle.
pub const FOOT: Rect = Rect::new(50.0, 76.0, 80.0, 92.0);
/// The maul's head, wrapped round it from one striking face to the other.
pub const MAUL: Rect = Rect::new(82.0, 76.0, 112.0, 104.0);
/// The belt, as a mirrored half: back on the left, the buckle on the right.
pub const BELT: Rect = Rect::new(50.0, 95.0, 80.0, 102.0);

/// Every patch of the guardian's skin.
#[cfg(test)]
const PATCHES: [Rect; 18] = [
    CUIRASS, HELM, STONE, IRON, DARK, SKIRT, PAULDRON, LAME, ARM, FOREARM, HAND, SLAB, THIGH, SHIN,
    HAFT, FOOT, MAUL, BELT,
];

/// The guardian's skin.
pub fn tomb_guardian_skin() -> Image {
    patched(&[
        Patch::new(CUIRASS, false, cuirass),
        Patch::new(HELM, true, helm),
        Patch::new(STONE, false, |a| stone(a, 1100)),
        Patch::new(IRON, false, |a| metal(a, IRON_COLOUR, 0.6, 1101)),
        Patch::new(DARK, false, |a| scale(stone(a, 1102), 0.2)),
        Patch::new(SKIRT, false, skirt),
        Patch::new(PAULDRON, true, pauldron),
        Patch::new(LAME, false, lame),
        Patch::new(ARM, true, arm),
        Patch::new(FOREARM, true, forearm),
        Patch::new(HAND, true, hand),
        Patch::new(SLAB, false, slab),
        Patch::new(THIGH, true, thigh),
        Patch::new(SHIN, true, shin),
        Patch::new(HAFT, true, haft),
        Patch::new(FOOT, true, foot),
        Patch::new(MAUL, true, maul),
        Patch::new(BELT, false, belt),
    ])
}

// ---------------------------------------------------------------------------
// The guardian's stone.

/// Pale limestone gone grey.
const PALE: [f32; 3] = [0.53, 0.52, 0.465];
/// Where it has broken lately and shows clean.
const FRESH: [f32; 3] = [0.66, 0.635, 0.555];
const IRON_COLOUR: [f32; 3] = [0.25, 0.24, 0.235];

/// How much of a crack lies on (`x`, `y`): a few long wandering lines that
/// come and go, each the edge between two sides of a slow noise.
fn crack(x: f32, y: f32, seed: u32) -> f32 {
    let (wx, wy) = warp(x, y, 9.0, seed);
    let line = (fbm(wx, wy, 5, 3, seed.wrapping_add(1)) - 0.5).abs();
    let here = smoothstep(0.5, 0.6, fbm(x, y, 5, 2, seed.wrapping_add(2)));
    (1.0 - smoothstep(0.004, 0.014, line)) * here
}

/// Old carved stone: pitted, stained by water that ran down it, grey dust
/// and patches of lichen, cracked right across in places with the lower
/// lip of each crack catching the light.
fn stone(a: &At, seed: u32) -> [f32; 3] {
    let (x, y) = (a.nx, a.ny);
    let (wx, wy) = warp(x, y, 10.0, seed);
    let tone = fbm(wx, wy, 6, 4, seed.wrapping_add(1));
    let mut col = mix(scale(PALE, 0.7), scale(PALE, 1.12), tone);
    // It drifts between a warm cast and a cold one.
    let warm = fbm(x, y, 4, 2, seed.wrapping_add(2));
    col = mix(
        col,
        mix(scale(OCHRE, 0.95), SLATE, warm),
        0.24 * (2.0 * warm - 1.0).abs() + 0.08,
    );
    // Runs of damp, and lichen in blotches with a crisp edge.
    let run = noise2(x, y, 40, 4, seed.wrapping_add(3));
    let damp = smoothstep(0.55, 0.8, run) * smoothstep(0.4, 0.6, tone);
    col = mix(col, scale(UMBER, 0.9), 0.4 * damp);
    let growth = fbm(wx + 9.0, wy, 9, 3, seed.wrapping_add(4));
    let lichen = smoothstep(0.6, 0.7, growth);
    col = mix(col, mix(OLIVE, ASH, 0.25), 0.36 * lichen);
    // Grain and pits.
    let mut k = 0.86 + 0.3 * grit(a, seed.wrapping_add(5));
    k *= 0.93 + 0.14 * noise(x, y, 48, seed.wrapping_add(6));
    // Pits: fine ones all over, and a scatter of deeper ones.
    k *= pores(x, y, seed.wrapping_add(7), 0.22);
    let (px, py) = warp(x, y, 22.0, seed.wrapping_add(8));
    let pit = smoothstep(0.7, 0.8, fbm(px, py, 44, 2, seed.wrapping_add(9)));
    k *= 1.0 - 0.34 * pit;
    // The cracks, common to the whole skin.
    let dark = crack(x, y, 1190);
    let lip = (crack(x, y - 0.9, 1190) - dark).max(0.0);
    k *= 1.0 - 0.72 * dark;
    col = mix(col, FRESH, 0.5 * lip);
    scale(col, k)
}

/// The brightness of a groove cut across the stone, `d` below its middle
/// and `half` its half width: dark in it, its lower lip lit.
fn groove(d: f32, half: f32) -> f32 {
    (1.0 - 0.62 * band(d, 0.0, half, 0.25)) * (1.0 + 0.3 * band(d, half + 0.45, 0.15, 0.3))
}

/// The edge of a carved plate, `d` in from it: worn round and pale, chipped
/// back to clean stone here and there, with a shade further in.
fn edge(col: [f32; 3], a: &At, d: f32, seed: u32) -> [f32; 3] {
    let (cx, cy) = warp(a.nx, a.ny, 16.0, seed);
    let chip = smoothstep(0.52, 0.66, fbm(cx, cy, 26, 2, seed.wrapping_add(2)));
    let pale = band(d, 0.4, 0.3, 0.35) * (0.45 + 0.55 * chip);
    let bite = band(d, 0.5, 0.7, 0.2) * chip;
    let col = scale(col, 1.0 - 0.28 * band(d, 1.5, 0.25, 0.4));
    mix(
        col,
        scale(FRESH, 0.85 + 0.25 * grit(a, seed.wrapping_add(1))),
        (0.6 * pale).max(0.75 * bite),
    )
}

/// A carved boss of radius `r`, (`du`, `dv`) from its centre: lit above,
/// shaded below, of the stone it stands on.
fn boss(du: f32, dv: f32, r: f32) -> f32 {
    let d = du.hypot(dv) / r;
    if d > 1.6 {
        return 1.0;
    }
    let on = 1.0 - smoothstep(0.85, 1.0, d);
    let round = 1.0 - 0.34 * (dv / r).clamp(-1.0, 1.0);
    let shade = 1.0 - 0.4 * band(d, 1.15, 0.12, 0.3) * smoothstep(-0.4, 0.6, dv / r);
    shade * (1.0 + (round - 1.0) * on)
}

/// Dust and grime over a carved thing `t` of the way down it: pale where it
/// settled, dark low down.
fn settled(col: [f32; 3], a: &At, t: f32) -> [f32; 3] {
    let dust = smoothstep(0.45, 0.0, t) * (0.6 + 0.8 * (grit(a, 1191) - 0.5));
    let col = mix(col, scale(BONE, 0.8), 0.22 * dust);
    scale(col, 1.1 - 0.38 * smoothstep(0.35, 1.0, t))
}

// ---------------------------------------------------------------------------
// The guardian's patches.

/// The breastplate, spine on the left: a cross standing proud on the chest,
/// a ridge down the back, a moulded edge at neck and arm, the straps at the
/// side carved with the rest.
fn cuirass(a: &At) -> [f32; 3] {
    let (u, v, w) = (a.u, a.v, a.w);
    let row = |y: f32| (1.09 - y) / 0.43 * a.h;
    let front = w - u;
    let side = u - 0.5 * w;
    let mut k = 1.0;
    // The swell of the chest, and the hollow under it.
    k += 0.14 * blob(front - 6.0, v - row(0.96), 9.0, 7.0);
    k *= 1.0 - 0.2 * band(v, row(0.8), 1.0, 2.5);
    // The plates meet under the arm, strapped.
    k *= 1.0 - 0.5 * band(side, 0.0, 0.35, 0.3);
    for strap in [row(0.96), row(0.84)] {
        let on = 1.0 - smoothstep(3.0, 3.3, side.abs());
        k *= 1.0 + (groove(v - strap + 1.1, 0.12) * groove(v - strap - 1.1, 0.12) - 1.0) * on;
        k *= boss(side.abs() - 1.8, v - strap, 0.55);
    }
    // The spine.
    k *= 1.0 + 0.2 * band(u, 0.6, 0.4, 0.5) - 0.22 * band(u, 1.9, 0.4, 0.7);
    // Mouldings: round the neck, and over the belt.
    k *= groove(v - row(1.035), 0.22) * groove(v - row(0.75), 0.2);
    let mut col = settled(scale(stone(a, 1110), k), a, a.t());
    // The cross: its upright down the breastbone, its arms splayed.
    let (top, foot, arms) = (row(1.02), row(0.775), row(0.945));
    let upright = (front - 1.7 - 0.5 * band(v, foot, 1.0, 2.0))
        .max(top - v)
        .max(v - foot);
    let reach = 0.16 * front;
    let across = ((v - arms).abs() - 1.0 - reach).max(front - 8.4);
    let d = upright.min(across);
    // Proud of the plate: pale on its face, lit along the top of it and
    // throwing a shade below.
    let under = {
        let up = 0.8;
        let upright = (front - 1.7).max(top - v + up).max(v - up - foot);
        let across = ((v - up - arms).abs() - 1.0 - reach).max(front - 8.4);
        upright.min(across)
    };
    let on = 1.0 - smoothstep(-0.15, 0.15, d);
    let shade = (1.0 - smoothstep(-0.1, 0.5, under)) * (1.0 - on);
    col = scale(col, 1.0 - 0.5 * shade - 0.25 * band(d, 0.35, 0.1, 0.25));
    col = mix(col, scale(col, 1.22), on);
    col = mix(col, scale(FRESH, 0.95), 0.4 * on * band(d, -0.3, 0.15, 0.2));
    // The edge of the breastplate towards the arm.
    let col = if side > 0.0 {
        edge(col, a, side - 0.2, 1112)
    } else {
        col
    };
    edge(col, a, v - row(0.755), 1113)
}

/// The helm, front in the middle: a long slit either side of the ridge, a
/// cross of breaths below it, bands riveted over the crown, a crack from
/// the slit up over the brow.
fn helm(a: &At) -> [f32; 3] {
    let (u, v, w) = (a.u, a.v, a.w);
    let row = |y: f32| (1.318 - y) / 0.268 * a.h;
    let du = u - 0.5 * w;
    let x = du.abs();
    let mut k = 1.0 - 0.18 * smoothstep(6.0, 18.0, x);
    // The band round the brow and the one down the face, riveted.
    let slit = row(1.2125);
    k *= groove(v - row(1.262), 0.16);
    k *= groove(v - row(1.183), 0.16);
    for i in 0..12 {
        let at = (i as f32 + 0.5) * w / 12.0;
        k *= boss(u - at, v - row(1.24), 0.5);
        k *= boss(u - at, v - row(1.196), 0.42);
    }
    k *= 1.0 - 0.3 * band(x, 1.7, 0.12, 0.3) * smoothstep(row(1.183), row(1.18), v);
    let mut col = settled(scale(stone(a, 1120), k), a, a.t());
    col = edge(col, a, v, 1121);
    col = edge(col, a, a.h - v, 1122);
    // The slit, deep and black, its lower edge lit.
    let cut = band(v, slit, 0.62, 0.14) * band(x, 4.5, 3.6, 0.2);
    let lip = band(v, slit + 1.15, 0.2, 0.25) * band(x, 4.5, 3.7, 0.3);
    col = mix(col, scale(FRESH, 1.05), 0.55 * lip);
    col = mix(col, SOOT, cut);
    // Breaths: little crosses cut in the cheeks.
    for (bx, by) in [(3.6, 1.15), (6.4, 1.15), (3.6, 1.115), (6.4, 1.115)] {
        let (cx, cy) = ((x - bx).abs(), (v - row(by)).abs());
        let hole =
            (1.0 - smoothstep(0.2, 0.36, cx.min(cy))) * (1.0 - smoothstep(0.85, 1.0, cx.max(cy)));
        col = mix(col, scale(SOOT, 1.15), 0.92 * hole);
    }
    // The great crack, on one side only.
    let wander = 1.2 * (noise(a.nx, a.ny, 32, 1124) - 0.5);
    for (p, q, wide) in [
        ((-5.6, slit), (-8.6, row(1.29)), 0.24),
        ((-7.4, row(1.255)), (-11.5, row(1.235)), 0.14),
        ((-5.0, slit), (-7.0, row(1.12)), 0.16),
    ] {
        let d = segment((du + wander, v), p, q);
        col = scale(col, 1.0 - 0.8 * (1.0 - smoothstep(wide, wide + 0.2, d)));
        let lit = segment((du + wander - 0.55, v - 0.4), p, q);
        col = mix(
            col,
            FRESH,
            0.4 * (1.0 - smoothstep(0.1, 0.4, lit)) * smoothstep(wide, wide + 0.2, d),
        );
    }
    col
}

/// Cloth carved in stone: deep folds falling straight, their crests worn
/// pale, a carved border along the hem.
fn skirt(a: &At) -> [f32; 3] {
    let (u, v, w, h) = (a.u, a.v, a.w, a.h);
    let fold = (u / w * 9.0 + 0.12 * (v / h * 3.0).sin()) * TAU / 2.0;
    let ridge = fold.cos().abs();
    let mut k = 0.55 + 0.6 * ridge.powf(0.7);
    k *= 1.0 - 0.35 * smoothstep(3.5, 0.0, v);
    k *= groove(v - (h - 3.2), 0.18);
    let mut col = settled(scale(stone(a, 1130), k), a, 0.25 + 0.6 * a.t());
    let crest = band(ridge, 1.0, 0.04, 0.08) * smoothstep(0.4, 0.6, noise(a.nx, a.ny, 24, 1131));
    col = mix(col, scale(FRESH, 0.95), 0.4 * crest);
    edge(col, a, h - v, 1132)
}

fn belt(a: &At) -> [f32; 3] {
    let (u, v, w, h) = (a.u, a.v, a.w, a.h);
    let front = w - u;
    let mut k = groove(v - 1.0, 0.14) * groove(v - (h - 1.2), 0.14);
    // Square plaques round it, and a great round buckle in front.
    k *= boss(nearest(u, 2.5, 5.0, 5), v - h / 2.0, 1.3);
    let col = settled(scale(stone(a, 1135), 0.92 * k), a, 0.4);
    let ring = front.hypot(v - h / 2.0);
    let buckle = 1.0 - smoothstep(2.9, 3.1, ring);
    let face = scale(
        stone(a, 1136),
        1.2 * boss(front, v - h / 2.0, 1.4) * (1.0 - 0.4 * band(ring, 2.0, 0.2, 0.3)),
    );
    mix(
        scale(col, 1.0 - 0.45 * band(ring, 3.3, 0.2, 0.4)),
        face,
        buckle,
    )
}

/// A pauldron's dome: a carved star of flutes, a moulded rim.
fn pauldron(a: &At) -> [f32; 3] {
    let (v, h) = (a.v, a.h);
    let flute = (a.s() * TAU * 8.0).cos();
    let mut k = 1.0 + 0.16 * flute * smoothstep(1.0, 4.0, v) * (1.0 - smoothstep(6.8, 7.4, v));
    k *= groove(v - 8.2, 0.2);
    let mut col = settled(scale(stone(a, 1140), k), a, 0.9 * a.t());
    for i in 0..10 {
        let at = (i as f32 + 0.5) * a.w / 10.0;
        col = scale(col, boss(a.u - at, v - 10.0, 0.55));
    }
    edge(col, a, h - v, 1141)
}

fn lame(a: &At) -> [f32; 3] {
    let (u, v, w, h) = (a.u, a.v, a.w, a.h);
    let mut k = 0.62 + 0.45 * smoothstep(0.0, 2.6, v);
    for x in [2.0, w - 2.0] {
        k *= boss(u - x, v - 3.4, 0.55);
    }
    edge(scale(stone(a, 1145), k), a, h - v, 1146)
}

/// Mail as a mason cuts it: rows of small crescents, half worn away.
fn carved_mail(a: &At, seed: u32) -> [f32; 3] {
    let ring = mail(a.u, a.v, 1.5);
    let worn = smoothstep(0.42, 0.66, fbm(a.nx, a.ny, 8, 2, seed));
    let k = (0.45 + 0.62 * ring) * (1.0 - worn) + 0.95 * worn;
    scale(stone(a, seed.wrapping_add(1)), k)
}

/// The upper arm: mail, with a plate over its outside.
fn arm(a: &At) -> [f32; 3] {
    let (v, h) = (a.v, a.h);
    let mail = settled(carved_mail(a, 1150), a, a.t());
    let outer = a.round(0.25);
    let d = (6.0 - outer).min(v - 1.0).min(h - 4.0 - v);
    if d < 0.0 {
        return scale(mail, 1.0 - 0.45 * smoothstep(-0.9, 0.0, d));
    }
    let k = 1.05 - 0.2 * (outer / 6.0).powi(2);
    edge(settled(scale(stone(a, 1152), k), a, a.t()), a, d, 1153)
}

/// The vambrace: two plates hinged down the inside, a moulding at either
/// end.
fn forearm(a: &At) -> [f32; 3] {
    let (v, h) = (a.v, a.h);
    let mut k = 1.0 - 0.45 * band(a.round(0.75), 0.0, 0.25, 0.25);
    k *= 1.0 + 0.14 * band(a.round(0.25), 0.0, 0.4, 1.2);
    k *= groove(v - 2.6, 0.18) * groove(v - (h - 2.6), 0.18);
    k *= boss(a.round(0.75) - 1.1, nearest(v, 4.5, 3.4, 3), 0.45);
    let col = settled(scale(stone(a, 1155), k), a, a.t());
    edge(col, a, h - v, 1156)
}

/// A gauntlet: lames over the back of the hand, fingers cut apart at the
/// end of it.
fn hand(a: &At) -> [f32; 3] {
    let (v, h) = (a.v, a.h);
    let mut k = 1.0;
    for i in 1..5 {
        k *= groove(v - i as f32 * h / 6.0, 0.16);
    }
    let finger = (a.s() * TAU * 4.0).cos();
    k *= 1.0 - 0.45 * smoothstep(0.75, 1.0, finger) * smoothstep(0.55 * h, 0.7 * h, v);
    settled(scale(stone(a, 1160), k), a, 0.8 * a.t())
}

/// The broken lid: a moulded border along its sides, an inscription in
/// worn rows with a line of it gone, and the cracks it broke along.
fn slab(a: &At) -> [f32; 3] {
    let (u, v, w) = (a.u, a.v, a.w);
    let x = (u - w / 2.0).abs();
    let mut k = 0.92;
    // The border: two rolls down either side.
    k *= 1.0 - 0.4 * band(x, 13.6, 0.2, 0.3) + 0.18 * band(x, 14.5, 0.3, 0.4);
    k *= 1.0 - 0.4 * band(x, 15.6, 0.2, 0.3) + 0.18 * band(x, 16.5, 0.3, 0.4);
    // The words: strokes of letters nobody can read now.
    let line = ((v - 12.0) / 4.4).floor();
    let lv = (v - 12.0).rem_euclid(4.4);
    if (0.0..6.0).contains(&line) && x < 11.5 {
        let cell = (u / 1.15).floor();
        let id = hash(cell as u32, line as u32, 1171);
        let cu = (u / 1.15).rem_euclid(1.0) * 1.15 - 0.5;
        let stem = band(cu, 0.0, 0.14, 0.14) * band(lv, 1.6, 1.1, 0.2);
        let bar_at = 0.7 + 0.9 * (id % 3) as f32;
        let bar = band(lv, bar_at, 0.13, 0.14) * f32::from(!id.is_multiple_of(4));
        let gap = f32::from(id % 6 != 1);
        let kept = smoothstep(0.32, 0.5, fbm(a.nx, a.ny, 7, 2, 1172));
        k *= 1.0 - 0.5 * stem.max(bar) * gap * kept;
    }
    let mut col = scale(stone(a, 1170), k);
    let grime = smoothstep(0.35, 1.0, a.t());
    col = mix(col, scale(UMBER, 0.8), 0.3 * grime);
    let break_line = 0.8 * (noise(a.nx, a.ny, 24, 1173) - 0.5);
    let d = segment((u + 3.0 * break_line, v), (30.0, 2.0), (17.0, 44.0));
    col = scale(col, 1.0 - 0.75 * (1.0 - smoothstep(0.2, 0.5, d)));
    mix(col, FRESH, 0.35 * band(d, 0.8, 0.12, 0.3))
}

fn thigh(a: &At) -> [f32; 3] {
    settled(carved_mail(a, 1180), a, 0.3 + 0.6 * a.t())
}

/// The greave: a ridge down the front, moulded top and bottom, grime
/// climbing from the floor.
fn shin(a: &At) -> [f32; 3] {
    let (u, v, w, h) = (a.u, a.v, a.w, a.h);
    let du = u - w / 2.0;
    let mut k = 1.0 + 0.22 * band(du, -0.4, 0.35, 0.4) - 0.22 * band(du, 0.8, 0.35, 0.6);
    k *= groove(v - 3.4, 0.18) * groove(v - (h - 2.4), 0.2);
    k *= 1.0 - 0.4 * band(a.round(0.02), 0.0, 0.2, 0.3);
    let col = settled(scale(stone(a, 1182), k), a, 0.35 + 0.65 * a.t());
    let low = smoothstep(0.55 * h, h, v) * (0.4 + 0.6 * grit(a, 1183));
    mix(col, scale(UMBER, 0.7), 0.5 * low)
}

/// A sabaton: lames over the instep, worn at the toe.
fn foot(a: &At) -> [f32; 3] {
    let sole = a.round(0.0);
    let mut k = 0.95;
    for i in 1..6 {
        k *= groove(a.v - i as f32 * a.h / 6.5, 0.16);
    }
    k *= 1.0 - 0.6 * (1.0 - smoothstep(4.0, 6.5, sole));
    let col = scale(stone(a, 1185), k);
    let dirt = (1.0 - smoothstep(4.5, 10.0, sole)) * (0.5 + 0.5 * grit(a, 1186));
    let col = mix(col, scale(UMBER, 0.65), 0.6 * dirt);
    edge(col, a, a.v, 1187)
}

/// The haft: a stone pole, faintly fluted, dark and smooth where the hands
/// have it.
fn haft(a: &At) -> [f32; 3] {
    let mut k = 0.86 + 0.1 * (a.s() * TAU * 6.0).cos();
    let gripped = band(a.t(), 0.86, 0.1, 0.05);
    k *= 1.0 - 0.3 * gripped;
    for t in [0.24, 0.7] {
        k *= groove(a.v - t * a.h, 0.3);
    }
    scale(stone(a, 1188), k)
}

/// The maul's head from one face to the other: stone, dressed rough, with
/// a rusted iron strap round either end and its faces chipped white.
fn maul(a: &At) -> [f32; 3] {
    let (v, h) = (a.v, a.h);
    let end = v.min(h - v);
    let mut col = scale(stone(a, 1192), 0.95);
    // Tooled in short strokes on the waist.
    let tool = noise2(a.nx + a.ny, a.ny, 60, 12, 1193);
    col = scale(col, 1.0 - 0.2 * smoothstep(0.55, 0.7, tool));
    col = scale(col, 1.0 - 0.4 * band(end, 9.0, 0.6, 1.2));
    let strap = band(end, 5.2, 1.35, 0.12);
    let mut iron = metal(a, IRON_COLOUR, 0.25, 1194);
    iron = scale(iron, 1.0 + 0.35 * band(end, 4.0, 0.15, 0.25));
    let stud = (a.s() * 8.0).rem_euclid(1.0) - 0.5;
    iron = scale(iron, boss(stud * a.w / 8.0, end - 5.2, 0.6));
    col = scale(col, 1.0 - 0.45 * band(end, 5.2, 1.6, 0.6) * (1.0 - strap));
    col = mix(col, iron, strap);
    // The striking faces, bruised and splintered.
    let bruise = smoothstep(3.4, 1.0, end);
    let chip = smoothstep(0.45, 0.62, noise(a.nx, a.ny, 28, 1195));
    mix(
        col,
        scale(FRESH, 0.8 + 0.35 * grit(a, 1196)),
        0.75 * bruise * chip,
    )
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
    fn it_is_all_one_pale_dull_stone() {
        // Its armour is paler than the brute's hide or the lord's plate and
        // hardly coloured at all, and only the slit and the hollows are
        // near black.
        let skin = tomb_guardian_skin();
        for patch in [CUIRASS, HELM, SKIRT, PAULDRON, SHIN, SLAB] {
            let mut sum = [0.0f32; 3];
            let mut n = 0.0;
            for y in (patch.y0 as u32 * 2)..(patch.y1 as u32 * 2) {
                for x in (patch.x0 as u32 * 2)..(patch.x1 as u32 * 2) {
                    let p = skin.get(x, y);
                    (0..3).for_each(|c| sum[c] += f32::from(p[c]));
                    n += 1.0;
                }
            }
            let [r, g, b] = sum.map(|s| s / n);
            assert!(r > 75.0 && r < 150.0, "{patch:?}: {r}");
            assert!(r < 1.35 * b && g > 0.9 * r, "{patch:?}: {r} {g} {b}");
        }
    }
}
