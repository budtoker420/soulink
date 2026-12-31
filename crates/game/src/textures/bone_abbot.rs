//! The bone abbot's skin: one picture, cut into patches that the model lays
//! over its parts. (Its skull wears the skeleton's.)
//!
//! What a dead priest was buried in, and has not taken off since: a linen
//! alb gone the colour of old candle wax, a cope, cape and stole of a blue
//! that is nearly black, worked in tarnished gilt, a stiff mitre, and in
//! the open front of it all bare ribs.

use super::{
    brute::{At, Patch, band, blob, grit, metal, patched, segment},
    skeleton::{HOLLOW, old_bone},
    *,
};

// ---------------------------------------------------------------------------
// Where each part's picture is (texture units, 128 across).

/// The alb, as a mirrored half: back on the left, the front's middle on the
/// right, the waist (y 0.79) at the top and the hem (y 0) at the bottom.
pub const ALB: Rect = Rect::new(0.0, 0.0, 46.0, 54.0);
/// The cope, as a mirrored half: the middle of the back on the left, its
/// outer edge on the right, the shoulders (y 0.97) at the top.
pub const COPE: Rect = Rect::new(48.0, 0.0, 82.0, 54.0);
/// The ribs and the belly, as a mirrored half: spine on the left,
/// breastbone on the right, the neck (y 1.1) at the top, the waist (y 0.74)
/// at the bottom.
pub const RIBS: Rect = Rect::new(84.0, 0.0, 116.0, 28.0);
/// Tarnished gilt.
pub const GILT: Rect = Rect::new(118.0, 0.0, 128.0, 10.0);
/// The mitre, wrapped round, its front in the middle, its peaks at the top.
pub const MITRE: Rect = Rect::new(84.0, 30.0, 128.0, 56.0);
/// The cape over the shoulders, as a mirrored half: back on the left, its
/// open edge on the right, the collar (y 1.115) at the top.
pub const CAPE: Rect = Rect::new(0.0, 56.0, 46.0, 76.0);
/// A sleeve's upper part, wrapped round: shoulder at the top.
pub const SLEEVE: Rect = Rect::new(48.0, 56.0, 82.0, 72.0);
/// The open bell of a sleeve, wrapped round: its hem at the bottom.
pub const BELL: Rect = Rect::new(84.0, 58.0, 116.0, 76.0);
/// The crozier's staff, wrapped round: its foot at the bottom.
pub const STAFF: Rect = Rect::new(118.0, 58.0, 128.0, 104.0);
/// The dark lining of everything, as a mirrored half.
pub const LINING: Rect = Rect::new(0.0, 78.0, 46.0, 96.0);
/// The stole and the mitre's lappets, laid flat, their ends at the bottom.
pub const STOLE: Rect = Rect::new(48.0, 74.0, 58.0, 122.0);
/// A bone of the forearm, wrapped round it.
pub const LONG: Rect = Rect::new(60.0, 78.0, 82.0, 94.0);
/// A hand, wrapped round: wrist at the top, fingers at the bottom.
pub const HAND: Rect = Rect::new(84.0, 78.0, 112.0, 98.0);

/// Every patch of the abbot's skin.
#[cfg(test)]
const PATCHES: [Rect; 13] = [
    ALB, COPE, RIBS, GILT, MITRE, CAPE, SLEEVE, BELL, STAFF, LINING, STOLE, LONG, HAND,
];

// ---------------------------------------------------------------------------
// Where things are on the model.

/// The mitre's band and the tips of its peaks.
pub const MITRE_SPAN: [f32; 2] = [1.163, 1.478];

/// How tall the mitre stands, of its whole height, where it faces `side`
/// (the sine of the angle round from its front): full at its peaks before
/// and behind, less than half at the sides.
pub fn mitre_height(side: f32) -> f32 {
    0.4 + 0.6 * (1.0 - side.abs()).powf(0.85)
}

/// The abbot's skin.
pub fn bone_abbot_skin() -> Image {
    patched(&[
        Patch::new(ALB, false, alb),
        Patch::new(COPE, false, cope),
        Patch::new(RIBS, false, ribs),
        Patch::new(GILT, false, |a| gilt(a, 1200)),
        Patch::new(MITRE, true, mitre),
        Patch::new(CAPE, false, cape),
        Patch::new(SLEEVE, true, sleeve),
        Patch::new(BELL, true, bell),
        Patch::new(STAFF, true, staff),
        Patch::new(LINING, false, |a| {
            scale(cloth(a, NIGHT, 5.0, 1201), 0.5 - 0.15 * a.t())
        }),
        Patch::new(STOLE, false, stole),
        Patch::new(LONG, true, |a| {
            let split = band(a.round(0.3), 0.0, 0.2, 0.3);
            scale(old_bone(a.nx, a.ny, 1202), 0.92 - 0.35 * split)
        }),
        Patch::new(HAND, true, hand),
    ])
}

// ---------------------------------------------------------------------------
// Its stuffs.

/// Linen gone the colour of tallow.
const LINEN: [f32; 3] = [0.59, 0.55, 0.43];
/// The blue of the cope, nearly black: the palette's Night, a little up.
const NIGHT: [f32; 3] = [0.145, 0.17, 0.235];
const GILT_COLOUR: [f32; 3] = [0.68, 0.545, 0.29];

/// Gilt gone dull, green in its hollows.
fn gilt(a: &At, seed: u32) -> [f32; 3] {
    let col = metal(a, GILT_COLOUR, -1.0, seed);
    let green = smoothstep(0.52, 0.72, fbm(a.nx, a.ny, 20, 2, seed.wrapping_add(8)));
    mix(col, [0.27, 0.33, 0.26], 0.45 * green)
}

/// Rotted cloth hanging in folds about `period` apart: threadbare on their
/// crests, damp in their hollows, mould and old stains over both, and the
/// weave showing.
pub(super) fn cloth(a: &At, base: [f32; 3], period: f32, seed: u32) -> [f32; 3] {
    let (wx, wy) = warp(a.nx, a.ny, 5.0, seed);
    let uneven = 1.6 * (fbm2(a.u * 3.0, a.ny * 0.6, 3, 2, 2, seed.wrapping_add(1)) - 0.5);
    let phase = a.u / (period * (0.7 + 0.3 * a.t())) + uneven;
    let ridge = 0.5 + 0.5 * (phase * TAU).sin();
    let deep = 0.5 + 0.5 * noise(phase.floor() * 13.0, 5.0, 128, seed.wrapping_add(2));
    let ridge = 0.5 + (ridge - 0.5) * deep;
    let mut k = 0.45 + 0.68 * ridge.powf(1.2);
    // Crumpled as well as hanging.
    k += 0.3 * (fbm2(wx, wy, 20, 5, 3, seed.wrapping_add(3)) - 0.5);
    let weave = (a.nx * TAU / 1.4).cos() * (a.ny * TAU / 1.4).cos();
    k *= (1.0 + 0.07 * weave) * (0.88 + 0.24 * grit(a, seed.wrapping_add(4)));
    // Runs of damp down it, and rounds of mould.
    let run = smoothstep(0.55, 0.8, noise2(a.nx, a.ny, 26, 3, seed.wrapping_add(5)));
    let mut col = mix(base, scale(UMBER, 0.6), 0.32 * run);
    let mould = smoothstep(0.6, 0.72, fbm(wx, wy, 8, 3, seed.wrapping_add(6)));
    col = mix(col, mix(MOSS, SLATE, 0.5), 0.35 * mould);
    // Worn through to the pale threads.
    let bare = smoothstep(0.62, 0.78, fbm(a.nx, a.ny, 10, 3, seed.wrapping_add(7))) * ridge;
    let col = mix(scale(col, k), scale(ASH, 0.62), 0.28 * bare);
    let hollow = smoothstep(0.45, 0.1, ridge);
    mix(col, scale(col, 0.75), hollow)
}

/// How much cloth is gone at a frayed edge `d` in from it: threads hanging
/// apart, dark between them.
pub(super) fn frayed(a: &At, d: f32, reach: f32, seed: u32) -> f32 {
    let threads = noise2(a.nx, a.ny, 72, 6, seed);
    let long = reach * (0.4 + 0.9 * noise2(a.nx, a.ny, 14, 2, seed.wrapping_add(1)));
    smoothstep(long, 0.0, d) * smoothstep(0.4, 0.62, threads)
}

/// A band of gilt embroidery, `d` from its middle and `half` its half
/// width, a chain of lozenges worked along it (`along`): how much gilt, and
/// how much of its dark ground.
fn orphrey(d: f32, along: f32, half: f32) -> (f32, f32) {
    let ground = band(d, 0.0, half, 0.15);
    let lines = band(d.abs(), half - 0.25, 0.2, 0.15);
    let cell = (along / (2.4 * half)).rem_euclid(1.0) * 2.0 - 1.0;
    let lozenge = (d / half).abs() * 1.35 + cell.abs();
    let work = band(lozenge, 0.72, 0.13, 0.12).max(1.0 - smoothstep(0.16, 0.3, lozenge));
    (lines.max(work * ground), ground)
}

/// `col` with a band of embroidery laid over it, threads of it missing.
fn embroidered(col: [f32; 3], a: &At, (thread, ground): (f32, f32), seed: u32) -> [f32; 3] {
    let kept = smoothstep(0.3, 0.45, fbm(a.nx, a.ny, 12, 2, seed));
    let col = mix(col, scale(NIGHT, 0.55), 0.75 * ground);
    // Lit by the folds under it.
    let lit = 0.75 + 0.5 * noise2(a.nx, a.ny, 40, 40, seed.wrapping_add(1));
    mix(
        col,
        scale(gilt(a, seed.wrapping_add(2)), lit),
        0.9 * thread * kept,
    )
}

// ---------------------------------------------------------------------------
// The abbot's patches.

/// The alb: tallow-coloured linen, a cord knotted round the waist with a
/// rosary of finger bones hanging off it, filth climbing from the hem.
fn alb(a: &At) -> [f32; 3] {
    let (u, v, w, h) = (a.u, a.v, a.w, a.h);
    let row = |y: f32| (0.79 - y) / 0.79 * h;
    let front = w - u;
    let mut col = cloth(a, LINEN, 5.5, 1210);
    // In the shade of the ribs at the top, and of the cope at the back.
    let mut k = 1.0 - 0.45 * smoothstep(row(0.7), row(0.79), v);
    k *= 1.0 - 0.35 * smoothstep(0.55 * w, 0.2 * w, u);
    // Filth from the floor, in uneven tide marks.
    let tide = row(0.2) + 14.0 * (fbm(a.nx, a.ny, 6, 3, 1211) - 0.5);
    let filth = smoothstep(tide - 5.0, tide + 7.0, v);
    col = mix(col, scale(UMBER, 0.62), 0.72 * filth);
    col = scale(col, 1.0 - 0.45 * band(v, tide - 1.0, 0.3, 0.8));
    k *= 1.0 - 0.75 * frayed(a, h - v, 7.0, 1212);
    // Rents, dark through.
    for (x, y, long) in [(9.0, 0.34, 6.0), (19.0, 0.26, 7.5), (31.0, 0.44, 4.0)] {
        let d = (u - x + 0.8 * (v / 3.0).sin()).abs();
        let open = 0.55 * (1.0 - ((v - row(y)) / long).powi(2)).max(0.0);
        k *= 1.0 - 0.8 * (1.0 - smoothstep(open, open + 0.25, d)) * f32::from(open > 0.0);
    }
    let mut out = scale(col, k);
    // The cord: two turns of it, its twist showing, and an end hanging.
    let twist = ((u + 1.6 * v) / 1.3).rem_euclid(1.0);
    let rope = scale(
        mix(OCHRE, BARK, 0.35),
        0.6 + 0.5 * (twist * TAU / 2.0).sin(),
    );
    let turns = band(v, row(0.735), 0.55, 0.12).max(band(v, row(0.712), 0.55, 0.12));
    let end = band(front - 3.0, 0.0, 0.5, 0.12) * band(v, row(0.6), row(0.5) - row(0.6), 0.2);
    out = scale(
        out,
        1.0 - 0.45 * band(v, row(0.69), 0.5, 0.9) * (1.0 - turns),
    );
    out = mix(out, rope, turns.max(end));
    // The rosary: a loop of small bones off the cord.
    let (cx, cy) = (9.5, row(0.712));
    let sag = cy + 8.0 * (1.0 - ((front - cx) / 5.2).powi(2)).max(0.0).powf(0.6);
    if (front - cx).abs() < 5.4 && v > cy {
        let d = v - sag;
        let bead = ((front / 1.05).rem_euclid(1.0) - 0.5) * 1.05;
        let on = 1.0 - smoothstep(0.4, 0.62, (bead * bead + d * d * 0.5).sqrt());
        out = scale(out, 1.0 - 0.35 * band(d, 0.7, 0.4, 0.5));
        out = mix(out, scale(old_bone(a.nx, a.ny, 1214), 1.05), on);
    }
    out
}

/// The cope: night blue, an embroidered border down its edge and along
/// its hem, a great worn cross on the back.
fn cope(a: &At) -> [f32; 3] {
    let (u, v, w, h) = (a.u, a.v, a.w, a.h);
    let mut col = cloth(a, NIGHT, 6.5, 1220);
    let cross = {
        let upright = orphrey(u, v, 1.7);
        let across = orphrey(v - 15.0, u, 1.7);
        if u < 1.8 && (4.0..36.0).contains(&v) {
            upright
        } else if (1.8..9.0).contains(&u) {
            across
        } else {
            (0.0, 0.0)
        }
    };
    col = embroidered(col, a, cross, 1221);
    col = embroidered(col, a, orphrey(w - u - 2.0, v, 1.6), 1222);
    let filth = smoothstep(0.62 * h, h, v + 9.0 * (fbm(a.nx, a.ny, 6, 2, 1223) - 0.5));
    col = mix(col, scale(BARK, 0.5), 0.6 * filth);
    let gone = frayed(a, h - v, 9.0, 1224);
    scale(col, (1.0 - 0.2 * a.t()) * (1.0 - 0.75 * gone))
}

/// The cape: the same stuff, bordered along its open edge and its hem, the
/// collar stiff with gilt.
fn cape(a: &At) -> [f32; 3] {
    let (u, v, w, h) = (a.u, a.v, a.w, a.h);
    let mut col = cloth(a, scale(NIGHT, 1.12), 6.0, 1230);
    // Lit on the shoulder, shaded under the collar.
    let mut k = 1.0 + 0.25 * band(v, 8.5, 1.5, 3.0);
    k *= 1.0 - 0.45 * band(v, 5.6, 0.6, 1.4);
    col = scale(col, k);
    col = embroidered(col, a, orphrey(v - (h - 3.2), u, 1.5), 1231);
    col = embroidered(col, a, orphrey(w - u - 1.9, v, 1.6), 1232);
    col = embroidered(col, a, orphrey(v - 1.7, u, 1.4), 1233);
    scale(col, 1.0 - 0.7 * frayed(a, h - v, 2.2, 1234))
}

/// Bare bone from the breastbone round to the spine: the ribs falling
/// forward in hoops, black between them, dried skin drawn over the hollow
/// of the belly.
fn ribs(a: &At) -> [f32; 3] {
    let (u, v, w, h) = (a.u, a.v, a.w, a.h);
    let row = |y: f32| (1.1 - y) / 0.36 * h;
    let front = w - u;
    let bone = old_bone(a.nx, a.ny, 1240);
    let mut col = scale(HOLLOW, 1.15);
    // Six ribs, dropping from the spine to the front and turning up a
    // little to the breastbone.
    let s = a.s();
    let fall = 4.2 * s - 3.0 * smoothstep(0.72, 1.0, s) * s;
    let pitch = 2.55;
    let rv = v - fall - row(1.0);
    let i = (rv / pitch).round();
    let last = if front < 6.0 { 4.0 } else { 5.0 };
    if (0.0..=last).contains(&i) {
        let d = rv - i * pitch;
        let on = 1.0 - smoothstep(0.62, 0.82, d.abs());
        let round = 1.12 - 0.42 * (d / 0.8);
        col = mix(col, scale(bone, round), on);
    }
    // The breastbone and the collarbones, the spine behind.
    let sternum = band(
        front,
        0.0,
        1.5 - 0.9 * smoothstep(row(0.95), row(0.88), v),
        0.2,
    ) * band(v, row(0.945), row(0.88) - row(0.945), 0.3);
    col = mix(col, scale(bone, 1.1 - 0.12 * front), sternum);
    let collar = segment((front, v), (0.5, row(0.995)), (12.0, row(1.012)));
    col = mix(
        scale(col, 1.0 - 0.4 * band(collar, 1.3, 0.3, 0.6)),
        scale(bone, 1.12),
        1.0 - smoothstep(0.75, 0.95, collar),
    );
    let spine = band(u, 0.0, 1.8, 0.3);
    let disc = band((v / 2.2).rem_euclid(1.0), 0.5, 0.36, 0.1);
    col = mix(col, scale(bone, 0.4 + 0.55 * disc), spine);
    // The neck is all vertebrae.
    let neck = smoothstep(row(1.03), row(1.035), v);
    let knuckle = band((v / 1.9).rem_euclid(1.0), 0.45, 0.33, 0.12);
    col = mix(col, scale(bone, 0.3 + 0.6 * knuckle), 1.0 - neck);
    // The belly: skin like old leather, sunk and creased.
    let sunk = row(0.855) + 2.2 * smoothstep(10.0, 0.0, front);
    let belly = smoothstep(sunk - 0.3, sunk + 0.5, v) * (1.0 - spine);
    let crease = noise2(a.nx, a.ny, 8, 40, 1241);
    let hide = scale(mix(BARK, OCHRE, 0.35), 0.45 + 0.4 * crease);
    let lip = 1.0 - 0.5 * band(v, sunk, 0.2, 0.7);
    mix(col, scale(hide, lip), belly)
}

/// The mitre: pale stiff linen, a band of gilt round its foot and one up
/// the middle of either face, its edges bound, water stains, a tear.
fn mitre(a: &At) -> [f32; 3] {
    let (u, v, w, h) = (a.u, a.v, a.w, a.h);
    // Round from the front, a turn either way, and how far down from the
    // peaked edge.
    let turn = (a.s() - 0.5) * TAU;
    let lip = h * (1.0 - mitre_height(turn.sin()));
    let mut col = scale(cloth(a, scale(LINEN, 1.12), 22.0, 1250), 0.98);
    let stain = fbm(a.nx, a.ny, 7, 3, 1251);
    col = mix(col, scale(BARK, 0.8), 0.45 * band(stain, 0.55, 0.012, 0.03));
    col = mix(col, scale(OCHRE, 0.7), 0.3 * smoothstep(0.55, 0.7, stain));
    // A face's own middle: the front's at the patch's, the back's at its
    // edges.
    let du = (u - w / 2.0).abs().min(a.round(0.0));
    let rise = orphrey(du, v, 1.9);
    col = embroidered(col, a, rise, 1252);
    // A small cross either side of it.
    let (cx, cy) = ((du - 5.4).abs(), (v - 0.66 * h).abs());
    let mark =
        (1.0 - smoothstep(0.35, 0.55, cx.min(cy))) * (1.0 - smoothstep(1.5, 1.7, cx.max(cy)));
    col = mix(col, scale(gilt(a, 1253), 0.9), 0.85 * mark);
    col = embroidered(col, a, orphrey(v - (h - 2.6), u, 2.1), 1254);
    // The bound edge.
    let bound = band(v - lip, 0.7, 0.6, 0.25);
    col = scale(col, 1.0 - 0.35 * band(v - lip, 1.9, 0.3, 0.5));
    col = mix(col, scale(gilt(a, 1255), 1.05), 0.9 * bound);
    // Torn on one side of the front, stitched once and torn again.
    let tear = segment(
        (u - w / 2.0 + (noise(a.nx, a.ny, 40, 1256) - 0.5), v),
        (4.0, 0.42 * h),
        (7.2, 0.6 * h),
    );
    scale(col, 1.0 - 0.75 * (1.0 - smoothstep(0.16, 0.42, tear)))
}

/// The upper sleeve: the alb's linen, creased round the arm.
fn sleeve(a: &At) -> [f32; 3] {
    let col = cloth(a, scale(LINEN, 0.95), 5.5, 1260);
    let crease = noise2(a.nx, a.ny + 0.4 * a.nx, 6, 26, 1261);
    scale(col, (0.72 + 0.45 * crease) * (0.75 + 0.35 * a.t()))
}

/// The bell of a sleeve: linen, with a band of the cope's blue and gilt
/// above its frayed hem.
fn bell(a: &At) -> [f32; 3] {
    let (u, v, h) = (a.u, a.v, a.h);
    let mut col = scale(cloth(a, LINEN, 5.0, 1265), 0.8 + 0.3 * a.t());
    col = embroidered(col, a, orphrey(v - (h - 5.0), u, 1.9), 1266);
    scale(col, 1.0 - 0.7 * frayed(a, h - v, 3.0, 1267))
}

/// The stole: night blue, edged in gilt, a cross near its end and a
/// fringe on it.
fn stole(a: &At) -> [f32; 3] {
    let (u, v, w, h) = (a.u, a.v, a.w, a.h);
    let du = (u - w / 2.0).abs();
    let mut col = cloth(a, scale(NIGHT, 1.2), 9.0, 1270);
    let thread = scale(gilt(a, 1271), 0.95);
    let kept = smoothstep(0.28, 0.42, fbm(a.nx, a.ny, 14, 2, 1272));
    col = mix(col, thread, 0.9 * kept * band(du, 0.4 * w, 0.32, 0.15));
    for at in [0.16, 0.46, 0.8] {
        let dv = (v - at * h).abs() * 1.15;
        let mark =
            (1.0 - smoothstep(0.5, 0.72, du.min(dv))) * (1.0 - smoothstep(2.0, 2.2, du.max(dv)));
        col = mix(col, thread, 0.9 * kept * mark);
    }
    let fringe = smoothstep(0.91 * h, 0.92 * h, v);
    let strands = 0.35 + 0.75 * (u * TAU / 1.25).cos().max(0.0);
    mix(col, scale(thread, strands), fringe)
}

/// A hand of bone: long rods down the back of it, dark between them,
/// knuckled where the fingers begin and along them.
fn hand(a: &At) -> [f32; 3] {
    let (v, h) = (a.v, a.h);
    let bone = old_bone(a.nx, a.ny, 1280);
    let rod = (a.s() * TAU * 5.0).cos();
    let palm = 1.0 - smoothstep(0.34 * h, 0.4 * h, v);
    let mut k = 1.0 - 0.62 * smoothstep(-0.2, -0.85, rod) * palm;
    // The small bones of the wrist.
    k *= 1.0 - 0.4 * smoothstep(0.55, 0.75, noise(a.nx, a.ny, 40, 1281)) * smoothstep(3.5, 1.5, v);
    for t in [0.37, 0.62, 0.82] {
        k *= 1.0 + 0.2 * band(v, t * h, 0.4, 0.5) - 0.4 * band(v, t * h + 1.0, 0.2, 0.35);
    }
    scale(bone, k * (1.05 - 0.2 * a.t()))
}

/// The staff: bog oak, near black, with rings of gilt and a gilt shoe.
fn staff(a: &At) -> [f32; 3] {
    let (v, h) = (a.v, a.h);
    let grain = fbm2(a.nx, a.ny, 40, 3, 2, 1290);
    let mut col = mix(scale(UMBER, 0.55), scale(BARK, 0.7), grain);
    for t in [0.02, 0.3, 0.33, 0.62] {
        let on = band(v, t * h, 0.4, 0.12);
        col = scale(col, 1.0 - 0.4 * band(v, t * h + 0.8, 0.2, 0.3));
        col = mix(col, gilt(a, 1291), on);
    }
    let shoe = smoothstep(0.93 * h, 0.935 * h, v);
    let scuff = blob(a.round(0.5), v - 0.45 * h, 4.0, 3.0);
    col = mix(col, scale(BARK, 1.1), 0.3 * scuff);
    mix(col, scale(gilt(a, 1292), 0.75), shoe)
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
    fn pale_linen_under_a_dark_cold_cope() {
        let skin = bone_abbot_skin();
        let mean = |r: Rect| {
            let mut sum = [0.0f32; 3];
            let mut n = 0.0;
            for y in (r.y0 as u32 * 2)..(r.y1 as u32 * 2) {
                for x in (r.x0 as u32 * 2)..(r.x1 as u32 * 2) {
                    let p = skin.get(x, y);
                    (0..3).for_each(|c| sum[c] += f32::from(p[c]));
                    n += 1.0;
                }
            }
            sum.map(|s| s / n)
        };
        let (alb, cope) = (mean(ALB), mean(COPE));
        assert!(alb[1] > 1.6 * cope[1], "{alb:?} {cope:?}");
        // Blue against the linen, where the lord is red.
        assert!(cope[2] > cope[0], "{cope:?}");
        assert!(alb[0] > 1.15 * alb[2], "{alb:?}");
    }

    #[test]
    fn the_mitre_stands_highest_before_and_behind() {
        assert_eq!(mitre_height(0.0), 1.0);
        for i in 1..=10 {
            let s = i as f32 / 10.0;
            assert!(mitre_height(s) < mitre_height(s - 0.1));
            assert_eq!(mitre_height(s), mitre_height(-s));
        }
        assert!(mitre_height(1.0) < 0.5);
    }
}
