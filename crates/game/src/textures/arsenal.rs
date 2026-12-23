//! Painted detail for the weapons' named forms (`models::arsenal`): one
//! picture, cut into patches as the [`super::gear`] sheet is and laid over
//! the models the same way. Here is what sets one form apart from another
//! once its outline has: the bark on a club, the runes on a stave, the
//! nodes of a bamboo pole, the scales on a talon.

use std::f32::consts::{PI, TAU};

use super::materials::{cells, contour, grit, iron_at, leather_at, patches, steel_at, timber_at};
use super::*;

pub mod made;

// ---------------------------------------------------------------------------
// The patches.

/// A blade with one edge, both flats alike: `s` from the edge (0) back to
/// the spine (1), `t` from the point (0) down to the hilt (1). A ground
/// bevel to [`BACKED_BEVEL`], a narrow fuller under the spine.
pub const BACKED: Rect = Rect::new(1.0, 1.0, 25.0, 127.0);
pub const BACKED_BEVEL: f32 = 0.3;

/// Rough bark, to wrap all the way round: ridges running up it, knots.
pub const RIND: Rect = Rect::new(28.0, 1.0, 51.0, 49.0);
/// One face of a squared timber, `s` across it, with a column of runes cut
/// down it, `t` from the top (0).
pub const RUNES: Rect = Rect::new(54.0, 1.0, 75.0, 64.0);
/// A skull's face seen straight on, crown to teeth, over a box.
pub const SKULL: Rect = Rect::new(78.0, 1.0, 103.0, 31.0);
/// Engraved gilt, to wrap all the way round: beaded bands above and below
/// a running scroll. Its top and bottom rows meet.
pub const GILT: Rect = Rect::new(106.0, 1.0, 127.0, 31.0);
/// The face of a dressed block of stone, chipped at its edges.
pub const STONE: Rect = Rect::new(28.0, 52.0, 51.0, 74.0);
/// Bamboo, to wrap all the way round, holding [`BAMBOO_NODES`] joints down
/// it, the first half a joint's length from the top.
pub const BAMBOO: Rect = Rect::new(54.0, 67.0, 68.0, 127.0);
pub const BAMBOO_NODES: f32 = 3.0;
/// A cylinder of wood hooped with iron, to wrap all the way round: `t`
/// from one end to the other, a riveted band at each to [`HOOPED_BAND`].
pub const HOOPED: Rect = Rect::new(78.0, 34.0, 103.0, 63.0);
pub const HOOPED_BAND: f32 = 0.2;
/// The end of a log: rings, checks and the bruises of use, its middle in
/// the patch's.
pub const ENDGRAIN: Rect = Rect::new(106.0, 34.0, 127.0, 55.0);
/// Ridged horn, to wrap all the way round: `t` from the base (0), pale and
/// ringed, to the tip (1), dark and smooth.
pub const HORN: Rect = Rect::new(28.0, 77.0, 51.0, 127.0);
/// Cord wound round and round, to wrap all the way round, its ends
/// meeting; near grey, for a tint to dye.
pub const CORD: Rect = Rect::new(71.0, 67.0, 85.0, 83.0);
/// Whole turns of the cord down the patch.
pub const CORD_TURNS: f32 = 6.0;
/// The scaled skin of a bird's leg, to wrap all the way round: broad plates
/// down its front, pebbles behind.
pub const SCALES: Rect = Rect::new(71.0, 86.0, 85.0, 107.0);
/// A magazine's side: two boards, brass corners, a keyhole of a slot.
pub const CASE: Rect = Rect::new(106.0, 58.0, 127.0, 72.0);
/// One feather, quill up the middle, its root at the bottom.
pub const FEATHER: Rect = Rect::new(88.0, 86.0, 98.0, 125.0);
/// A bunch of threads hanging, bound at the top; near grey, to dye.
pub const TASSEL: Rect = Rect::new(71.0, 110.0, 85.0, 126.0);
/// A bit forged to be looked at, laid as the gear sheet's `AXE` is: `s`
/// from the edge (0) back to the eye (1). A bright bevel to
/// [`ETCHED_BEVEL`], then grey steel etched with a knotted border.
pub const ETCHED: Rect = Rect::new(101.0, 75.0, 127.0, 126.0);
pub const ETCHED_BEVEL: f32 = 0.24;

// ---------------------------------------------------------------------------
// Painting helpers.

/// Old blood, dried dark brown-red.
const DRIED: [f32; 3] = [0.2, 0.065, 0.045];
/// Tarnished brass, before its shading.
const BRASS: [f32; 3] = [0.6, 0.46, 0.24];

/// The shade of a round thing `f` (0..1) across it, lit from its middle,
/// dark where it turns under at both sides.
fn round(f: f32) -> f32 {
    0.45 + 0.65 * (f.clamp(0.0, 1.0) * PI).sin().max(0.0).powf(0.6)
}

/// A domed rivet of radius `r` at offset (`dx`, `dy`) from its middle: how
/// much of it is here, and its shade, lit from the upper left. Past its
/// edge the shade is that of its shadow.
fn rivet(dx: f32, dy: f32, r: f32) -> (f32, f32) {
    let d = dx.hypot(dy) / r;
    if d < 1.0 {
        let lit = (-0.45 * dx - 0.55 * dy) / r + 0.7 * (1.0 - d * d).sqrt();
        (1.0, 0.5 + 0.9 * lit.max(0.0))
    } else {
        let side = ((0.6 * dx + 0.8 * dy) / (d * r)).max(0.0);
        (0.0, 1.0 - 0.5 * side * (1.0 - smoothstep(1.0, 1.6, d)))
    }
}

/// How near (`x`, `y`) is to the line from `a` to `b`.
fn stroke(x: f32, y: f32, a: (f32, f32), b: (f32, f32)) -> f32 {
    let d = (b.0 - a.0, b.1 - a.1);
    let len = d.0 * d.0 + d.1 * d.1;
    let u = (((x - a.0) * d.0 + (y - a.1) * d.1) / len).clamp(0.0, 1.0);
    (x - a.0 - u * d.0).hypot(y - a.1 - u * d.1)
}

// ---------------------------------------------------------------------------
// The painters. Each is given its patch's own fractions, then the place on
// the texture for its noise.

fn backed(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let col = scale(steel_at(y * 1.5, x * 1.5, 1201), 0.74);
    let shoulder = BACKED_BEVEL + 0.014 * (noise(y, 11.0, 24, 1203) - 0.5);
    let mut k;
    if s < shoulder {
        // The ground bevel, scored across by the stone, and the honed edge.
        let score = noise2(x, y + 0.35 * x, 3, 110, 1204);
        k = 1.3 + 0.16 * (score - 0.5);
        let bite = smoothstep(0.8, 0.92, noise(t * 60.0, 9.0, 128, 1205));
        let depth = 0.06 * bite;
        if s < depth {
            k *= 0.7;
        } else if s < depth + 0.03 {
            k *= 1.3;
        }
        k *= 1.0 - 0.2 * (1.0 - smoothstep(0.0, 0.03, shoulder - s));
    } else {
        // The flat, darker towards the spine, with a narrow fuller.
        k = 0.84 - 0.14 * smoothstep(0.7, 1.0, s);
        let c = (s - 0.76) / 0.07;
        let run = smoothstep(0.24, 0.3, t) * (1.0 - smoothstep(0.95, 0.97, t));
        let groove = (1.0 - smoothstep(0.7, 1.0, c.abs())) * run;
        k *= 1.0 - groove * (0.36 - 0.22 * c);
        // A line of light along the shoulder.
        k *= 1.0 + 0.14 * (1.0 - smoothstep(0.0, 0.03, s - shoulder));
    }
    let mut col = scale(col, k);
    let foul = patches(x, y, 12, 0.62, 1206);
    col = mix(
        col,
        [0.25, 0.2, 0.16],
        0.28 * foul * smoothstep(0.4, 0.8, s),
    );
    let spot = cells(x, y, 34, 1207);
    if rand(spot.id, 0, 1207) < 0.3 {
        let drop = 1.0 - smoothstep(0.09, 0.15, spot.f1);
        col = mix(col, DRIED, 0.8 * drop * (1.0 - smoothstep(0.12, 0.4, t)));
    }
    mix(
        col,
        scale(iron_at(x * 2.0, y * 2.0, 1209), 1.2),
        smoothstep(0.97, 1.0, t),
    )
}

fn bark(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let g = grit(x, y, 1221);
    // Ridges up the wood, parting round two knots.
    let mut bend = 0.0;
    let mut knot = 0.0f32;
    for (ks, kt) in [(0.36, 0.27), (0.68, 0.7)] {
        let (dx, dy) = ((s - ks) * 2.2, (t - kt) * 3.4);
        let near = (-7.0 * (dx * dx + dy * dy)).exp();
        bend += 0.05 * near * (dx * 9.0).clamp(-1.0, 1.0);
        knot = knot.max(1.0 - smoothstep(0.08, 0.15, dx.hypot(dy)));
    }
    // The sheet's own noise does not meet round the back, so what shifts
    // the ridges fades out there.
    let seam = smoothstep(0.0, 0.12, s.min(1.0 - s));
    let wander = 0.07 * (noise(x, y, 14, 1222) - 0.5) * seam;
    let f = ((s + bend + wander) * 9.0).rem_euclid(1.0);
    // Each ridge is lit on one flank; the furrow between is sharp and dark.
    let furrow = 1.0 - smoothstep(0.0, 0.2, f.min(1.0 - f));
    // Broken across every so often, never level with its neighbours.
    let ridge = ((s + bend + wander) * 9.0).floor().rem_euclid(9.0) as u32;
    let step = t * 7.0 + 5.0 * rand(ridge, 3, 1225);
    let gap = step - step.floor();
    let split = 1.0 - smoothstep(0.0, 0.13, gap.min(1.0 - gap));
    let plate = rand(ridge, step.floor() as u32, 1226);
    let mut col = mix([0.27, 0.225, 0.18], [0.43, 0.36, 0.28], plate);
    let k = 1.18 - 0.5 * f - 0.6 * furrow - 0.4 * split * (1.0 - furrow) + 0.45 * g;
    col = scale(col, k.max(0.3));
    col = mix(col, scale(MOSS, 0.95), 0.45 * patches(x, y, 9, 0.62, 1224));
    mix(col, scale(SOOT, 1.6), 0.8 * knot)
}

/// One cut of the knife, from one point to another.
type Cut = ((f32, f32), (f32, f32));

/// Runes as strokes in a square 0..1: made up, of upright staves and
/// slants alone, as anything cut across the grain with a knife must be.
const LETTERS: [&[Cut]; 6] = [
    &[
        ((0.3, 0.05), (0.3, 0.95)),
        ((0.3, 0.1), (0.75, 0.38)),
        ((0.75, 0.38), (0.3, 0.6)),
    ],
    &[
        ((0.5, 0.05), (0.5, 0.95)),
        ((0.5, 0.35), (0.15, 0.08)),
        ((0.5, 0.35), (0.85, 0.08)),
    ],
    &[
        ((0.25, 0.05), (0.25, 0.95)),
        ((0.75, 0.05), (0.75, 0.95)),
        ((0.25, 0.32), (0.75, 0.62)),
    ],
    &[((0.5, 0.05), (0.5, 0.95)), ((0.2, 0.3), (0.8, 0.62))],
    &[
        ((0.7, 0.05), (0.25, 0.4)),
        ((0.25, 0.4), (0.72, 0.6)),
        ((0.72, 0.6), (0.3, 0.95)),
    ],
    &[
        ((0.3, 0.05), (0.3, 0.95)),
        ((0.3, 0.05), (0.8, 0.32)),
        ((0.3, 0.38), (0.8, 0.65)),
    ],
];

fn runes(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let g = grit(x, y, 1231);
    // Quartered timber, its grain along the stave.
    let mut col = scale(timber_at(y * 0.7, x * 0.7, 0.0, 40.0, 3, 1232), 1.0);
    // The corners' chamfers, lit on one side and dark on the other.
    let e = s.min(1.0 - s);
    let edge = 1.0 - smoothstep(0.06, 0.1, e);
    col = scale(col, 1.0 + edge * if s < 0.5 { 0.35 } else { -0.35 });
    // Four to the length, each cut deep, sooted, and lit on its far lip.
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
    let cut = 1.0 - smoothstep(0.055, 0.11, near(0.0, 0.0));
    let lip = 1.0 - smoothstep(0.05, 0.12, near(-0.09, -0.07));
    col = scale(col, 1.0 + 0.45 * lip * (1.0 - cut));
    // A cold dust is left in the cuts, worn out of some.
    let dust = smoothstep(0.35, 0.7, noise(x, y, 18, 1233));
    let floor = mix(scale(SOOT, 1.2), [0.3, 0.55, 0.68], 0.35 + 0.6 * dust);
    scale(mix(col, floor, 0.92 * cut), 1.0 + 0.2 * g)
}

fn skull(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let g = grit(x, y, 1241);
    let stain = fbm(x, y, 12, 3, 1242);
    let mut col = mix(
        scale(BONE, 0.88),
        OCHRE,
        0.25 + 0.5 * smoothstep(0.45, 0.75, stain),
    );
    // Rounding away at the sides and under the brow.
    let u = (s - 0.5) * 2.0;
    col = scale(col, 1.05 - 0.4 * u * u);
    let mut dark = 0.0f32;
    // Sockets, slanted down and out, under a heavy brow.
    let (ex, ey) = (u.abs() - 0.44, t - 0.47);
    let socket = (ex / 0.3).hypot((ey - 0.12 * ex) / 0.13);
    dark = dark.max(1.0 - smoothstep(0.82, 1.05, socket));
    let brow = 1.0 - smoothstep(0.0, 0.05, (ey + 0.17 - 0.1 * ex).abs());
    col = scale(col, 1.0 + 0.18 * brow);
    // The nose, a spade on its head.
    let nose = u.abs() - 0.15 * smoothstep(0.56, 0.7, t);
    if (0.56..0.72).contains(&t) {
        dark = dark.max(1.0 - smoothstep(-0.03, 0.02, nose));
    }
    // Cheeks sink in above the teeth.
    let cheek = smoothstep(0.55, 0.8, u.abs()) * smoothstep(0.6, 0.7, t);
    col = scale(col, 1.0 - 0.45 * cheek);
    // Teeth: a dark row's gaps, and the line where they meet.
    if t > 0.78 && u.abs() < 0.62 {
        let f = (u * 6.0).rem_euclid(1.0);
        let gap = 1.0 - smoothstep(0.0, 0.16, f.min(1.0 - f));
        let bite = 1.0 - smoothstep(0.0, 0.018, (t - 0.895).abs());
        dark = dark.max(0.85 * gap.max(bite));
    }
    // A crack down the crown.
    let crack = contour(
        0.5 + (s - 0.62) + 0.12 * (noise(x, y, 40, 1243) - 0.5),
        0.004,
        0.018,
    );
    dark = dark.max(0.7 * crack * (1.0 - smoothstep(0.2, 0.33, t)));
    scale(mix(col, [0.07, 0.055, 0.045], dark), 1.0 + 0.22 * g)
}

fn gilt(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let g = grit(x, y, 1251);
    let mut k = 0.86 + 0.3 * (fbm(x, y, 8, 3, 1252) - 0.5) + 0.16 * g;
    let e = t.min(1.0 - t);
    let mut foul = patches(x, y, 14, 0.58, 1253) * 0.4;
    if e < 0.16 {
        // A string of beads between two fillets.
        let f = (s * 9.0).rem_euclid(1.0) - 0.5;
        let (on, lit) = rivet(f * 2.3, (e - 0.08) * 26.0, 1.0);
        k *= if on > 0.0 {
            0.55 + 0.6 * lit
        } else {
            0.5 * lit
        };
        k *= 1.0 + 0.5 * (1.0 - smoothstep(0.0, 0.014, (e - 0.15).abs()));
    } else {
        // A scroll running round, chased into the metal.
        let v = (t - 0.5) / 0.34;
        let vine = v - 0.55 * (s * TAU * 2.0).sin();
        let stem = 1.0 - smoothstep(0.1, 0.2, vine.abs());
        let curl = ((s * 4.0).rem_euclid(1.0) - 0.5) * 1.5;
        let side = if (s * 4.0).rem_euclid(2.0) < 1.0 {
            -0.35
        } else {
            0.35
        };
        let leaf = 1.0 - smoothstep(0.05, 0.12, (curl.hypot(v - side) - 0.3).abs());
        let cut = stem.max(leaf);
        k *= 0.78 + 0.55 * cut;
        foul = foul.max(0.55 * (1.0 - cut));
    }
    mix(scale(BRASS, k * 1.15), scale(UMBER, 0.75), foul)
}

fn stone(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let g = grit(x, y, 1261);
    let e = s.min(1.0 - s).min(t.min(1.0 - t));
    let mut col = mix(scale(SLATE, 1.25), ASH, 0.25 + 0.4 * fbm(x, y, 7, 4, 1262));
    // Pecked all over by the mason's point.
    let peck = cells(x, y, 30, 1263);
    let pit = 1.0 - smoothstep(0.1, 0.34, peck.f1);
    let mut k = 0.95 - 0.22 * pit + 0.1 * (peck.off.0 + peck.off.1) + 0.35 * g;
    // A drafted margin, worn pale and chipped away in places.
    let chip = smoothstep(0.56, 0.62, fbm(x, y, 16, 2, 1264));
    k *= 1.0 + 0.3 * (1.0 - smoothstep(0.05, 0.13, e));
    k *= 1.0 - 0.3 * chip * (1.0 - smoothstep(0.08, 0.2, e));
    let crack = contour(fbm(x, y, 5, 3, 1265), 0.004, 0.02);
    k *= 1.0 - 0.5 * crack;
    col = mix(col, UMBER, 0.35 * patches(x, y, 9, 0.62, 1266));
    scale(col, k)
}

fn bamboo(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let g = grit(x, y, 1271);
    let n = t * BAMBOO_NODES - 0.5;
    let from = n - n.round();
    let fibre = noise2(x, y, 90, 5, 1272);
    let tone = 0.5 * fbm(x, y, 8, 3, 1273) + 0.3 * (s * TAU).cos().abs();
    let mut col = mix([0.52, 0.43, 0.23], [0.4, 0.36, 0.19], tone);
    let mut k = 0.86 + 0.24 * (fibre - 0.5) + 0.2 * g;
    // A joint: a ridge with a dark scar under it, the cane bloomed pale
    // above and burnt a little brown below.
    let ridge = 1.0 - smoothstep(0.0, 0.05, (from + 0.025).abs());
    let scar = 1.0 - smoothstep(0.0, 0.028, (from - 0.035).abs());
    k *= 1.0 + 0.35 * ridge;
    k *= 1.0 - 0.7 * scar;
    let burnt = (1.0 - smoothstep(0.03, 0.22, from.abs())) * 0.6;
    col = mix(col, scale(BARK, 0.9), burnt);
    scale(col, k)
}

fn hooped(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let e = t.min(1.0 - t);
    if e < HOOPED_BAND {
        let mut col = scale(mix(iron_at(x * 1.4, y * 1.4, 1281), SLATE, 0.45), 1.25);
        let edge = 1.0 - smoothstep(0.0, 0.035, e.min(HOOPED_BAND - e));
        let lit = (e < HOOPED_BAND * 0.5) == (t < 0.5);
        col = scale(
            col,
            if lit {
                1.0 + 0.4 * edge
            } else {
                1.0 - 0.4 * edge
            },
        );
        let f = (s * 8.0).rem_euclid(1.0) - 0.5;
        let (on, k) = rivet(f * 2.0, (e - HOOPED_BAND * 0.5) * 18.0, 0.62);
        return scale(col, if on > 0.0 { 0.6 + 0.8 * k } else { k });
    }
    let col = timber_at(y * 0.8, x * 0.8, 0.0, 60.0, 5, 1282);
    // Shaded where the hoops bite in, bruised along the middle.
    let under = 1.0 - smoothstep(HOOPED_BAND, HOOPED_BAND + 0.08, e);
    let bruise = patches(x, y, 14, 0.6, 1283);
    scale(col, (1.1 - 0.5 * under) * (1.0 - 0.3 * bruise))
}

fn endgrain(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let g = grit(x, y, 1291);
    let (dx, dy) = ((s - 0.53) * 2.0, (t - 0.47) * 2.0);
    let r = dx.hypot(dy) * (1.0 + 0.1 * (noise(x, y, 10, 1292) - 0.5));
    let ring = (r * 26.0).sin() * 0.5 + 0.5;
    let mut col = mix(scale(BARK, 0.95), OCHRE, 0.3 + 0.35 * ring);
    // Checks opening from the heart, and dents all over from use.
    let a = dy.atan2(dx);
    for (at, reach) in [(0.4f32, 0.9f32), (2.3, 0.7), (-1.6, 0.8), (-2.7, 0.5)] {
        let off = (a - at + PI).rem_euclid(TAU) - PI;
        let line = 1.0 - smoothstep(0.02, 0.05, (off * r).abs());
        col = scale(
            col,
            1.0 - 0.75 * line * (1.0 - smoothstep(reach - 0.1, reach, r)),
        );
    }
    let dent = cells(x, y, 26, 1293);
    let k = 1.0 - 0.25 * (1.0 - smoothstep(0.1, 0.4, dent.f1)) + 0.3 * g;
    scale(col, k * (1.0 - 0.45 * smoothstep(0.75, 1.0, r)))
}

fn horn(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let g = grit(x, y, 1301);
    let fibre = noise2(x, y, 100, 6, 1302);
    let mut col = mix(
        [0.5, 0.41, 0.28],
        [0.17, 0.135, 0.105],
        smoothstep(0.25, 0.95, t + 0.2 * (fbm(x, y, 9, 3, 1303) - 0.5)),
    );
    // Rings of growth, close at the base and gone by the tip.
    let wave = (t.powf(0.8) * 13.0 + 0.12 * (s * TAU * 2.0).sin()) * TAU;
    let ring = wave.sin() * (1.0 - smoothstep(0.5, 0.8, t));
    col = scale(col, 0.9 + 0.3 * ring + 0.35 * (fibre - 0.5) + 0.25 * g);
    // A band of light along it, as polished horn has.
    scale(col, 1.0 + 0.25 * (s * TAU).cos() * smoothstep(0.3, 0.8, t))
}

fn cord(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let q = t * CORD_TURNS + s;
    let f = q - q.floor();
    // Two strands laid together, slanting across the cord.
    let lay = (s * 22.0 + f * 1.4).rem_euclid(1.0);
    let k = round(f) * (0.75 + 0.35 * (lay * PI).sin()) * (1.0 + 0.4 * grit(x, y, 1311));
    scale([0.62, 0.59, 0.53], k)
}

fn scales(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let g = grit(x, y, 1321);
    let side = (s - 0.5).abs();
    let base = mix([0.42, 0.34, 0.2], [0.27, 0.23, 0.16], fbm(x, y, 9, 3, 1322));
    let k = if side < 0.24 {
        // Broad plates, each lapping the one below.
        let f = (t * 8.0 + 1.4 * side * side * 8.0).rem_euclid(1.0);
        0.5 + 0.75 * smoothstep(0.0, 0.2, f) * (1.0 - 0.35 * f)
    } else {
        let c = cells(x, y, 52, 1323);
        0.55 + 0.55 * smoothstep(0.0, 0.3, c.f2 - c.f1)
    };
    scale(base, k * (1.0 + 0.3 * g) * 1.1)
}

fn case(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let e = (s.min(1.0 - s) * 1.5).min(t.min(1.0 - t));
    let (cx, cy) = (s.min(1.0 - s) * 1.5, t.min(1.0 - t));
    // Brass at the corners, cut off on the slant and pinned.
    if cx + cy < 0.34 {
        let k = 0.95 + 0.4 * grit(x, y, 1331) - 0.4 * smoothstep(0.28, 0.34, cx + cy);
        let (on, lit) = rivet((cx - 0.1) * 14.0, (cy - 0.1) * 14.0, 0.8);
        return scale(BRASS, k * if on > 0.0 { 0.6 + 0.7 * lit } else { lit });
    }
    let board = if t < 0.5 { 7 } else { 8 };
    let mut col = scale(timber_at(x * 0.8, y * 0.8, 0.0, 30.0, board, 1332), 1.05);
    let joint = 1.0 - smoothstep(0.0, 0.03, (t - 0.5).abs());
    col = scale(col, 1.0 - 0.6 * joint);
    // The slot that shows how many bolts are left.
    let slot = ((s - 0.5).abs() - 0.22).max((t - 0.5).abs() - 0.07);
    col = mix(col, scale(SOOT, 1.2), 1.0 - smoothstep(-0.02, 0.02, slot));
    scale(col, 1.0 - 0.35 * (1.0 - smoothstep(0.0, 0.06, e)))
}

fn feather(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let u = (s - 0.5) * 2.0;
    let quill = 1.0 - smoothstep(0.08, 0.16, u.abs());
    // Barbs sweep up and out from the quill; dark bars cross them.
    let barb = ((t * 3.9 * 10.0 + u.abs() * 7.0).rem_euclid(1.0) * PI).sin();
    let bar = smoothstep(
        0.35,
        0.65,
        ((t + 0.12 * u.abs()) * TAU * 3.2).sin() * 0.5 + 0.5,
    );
    let mut col = mix([0.6, 0.54, 0.43], [0.26, 0.19, 0.13], bar);
    col = scale(col, 0.75 + 0.35 * barb + 0.3 * grit(x, y, 1341));
    // The tip is dipped in red.
    col = mix(
        col,
        [0.42, 0.1, 0.07],
        0.85 * (1.0 - smoothstep(0.14, 0.2, t)),
    );
    mix(col, [0.66, 0.6, 0.48], 0.9 * quill)
}

fn tassel(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let strand = ((s * 9.0 + 0.6 * (noise(x, y, 20, 1351) - 0.5)).rem_euclid(1.0) * PI).sin();
    let mut k = 0.55 + 0.5 * strand + 0.2 * grit(x, y, 1352);
    if t < 0.2 {
        // The binding round its neck.
        k = round((t / 0.2 * 3.0).rem_euclid(1.0)) * 0.95;
    } else {
        k *= 0.7 + 0.4 * smoothstep(0.2, 0.45, t);
    }
    scale([0.66, 0.62, 0.56], k)
}

fn etched(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let shoulder = ETCHED_BEVEL + 0.012 * (noise(x, y, 14, 1361) - 0.5);
    let steel = steel_at(x * 2.0, y * 2.0, 1362);
    if s < shoulder {
        let mut k = 1.12 + 0.2 * (noise2(x, y, 3, 120, 1363) - 0.5);
        let bite = 0.05 * smoothstep(0.82, 0.92, noise(t * 50.0, 5.0, 128, 1364));
        if s < bite {
            k *= 0.55;
        }
        k *= 1.0 - 0.3 * smoothstep(shoulder - 0.06, shoulder, s);
        return scale(steel, k);
    }
    let mut col = scale(steel, 0.72);
    // Two cords plaited down the cheek inside a drawn border, blackened
    // where the acid bit.
    let v = (s - 0.56) / 0.2;
    let wave = (t * TAU * 3.0).sin() * 0.75;
    let cord = |c: f32| 1.0 - smoothstep(0.14, 0.24, (v - c).abs());
    let over = (t * TAU * 3.0).cos() > 0.0;
    let gap = |c: f32| 1.0 - smoothstep(0.24, 0.4, (v - c).abs());
    let (a, b) = (cord(wave), cord(-wave));
    let knot = if over {
        a.max(b * (1.0 - gap(wave)))
    } else {
        b.max(a * (1.0 - gap(-wave)))
    };
    if v.abs() < 1.15 && (0.06..0.94).contains(&t) {
        col = scale(col, 0.62 + 0.7 * knot);
        col = mix(col, scale(BRASS, 1.05), 0.3 * knot);
    }
    let rule = (v.abs() - 1.25).abs().min(9.0);
    col = scale(col, 1.0 - 0.5 * (1.0 - smoothstep(0.03, 0.12, rule)));
    // Rust creeping out from the eye.
    let eye = smoothstep(0.8, 1.0, s) * smoothstep(0.4, 0.62, noise(x, y, 24, 1365));
    let col = mix(col, [0.24, 0.16, 0.1], 0.5 * eye);
    // Handled with oily gloves.
    mix(
        col,
        leather_at(x, y, 1366),
        0.14 * patches(x, y, 7, 0.55, 1367),
    )
}

// ---------------------------------------------------------------------------
// The sheet.

type Painter = fn(f32, f32, f32, f32) -> [f32; 3];

/// Every patch with its painter.
const PATCHES: [(Rect, Painter); 16] = [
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

/// Painted detail for the weapons' named forms, cut into [`PATCHES`] on a
/// dark ground.
pub fn arsenal() -> Image {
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
    scale(SLATE, 0.4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patches_stay_on_the_sheet_and_apart() {
        for (i, (a, _)) in PATCHES.iter().enumerate() {
            assert!(a.x0 >= 1.0 && a.y0 >= 1.0 && a.x1 <= S - 1.0 && a.y1 <= S - 1.0);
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
    fn no_patch_is_flat_or_burnt_out() {
        // Painted detail is the whole of what a patch is for: each has its
        // lights and its darks, and none is pure black or white all over.
        let img = arsenal();
        for (i, (r, _)) in PATCHES.iter().enumerate() {
            let lumas: Vec<f32> = (0..400)
                .map(|k| {
                    let [u, v] = r.uv((k % 20) as f32 / 19.0, (k / 20) as f32 / 19.0);
                    let p = img.get((u * SIZE as f32) as u32, (v * SIZE as f32) as u32);
                    0.299 * f32::from(p[0]) + 0.587 * f32::from(p[1]) + 0.114 * f32::from(p[2])
                })
                .collect();
            let mean = lumas.iter().sum::<f32>() / lumas.len() as f32;
            let spread =
                (lumas.iter().map(|l| (l - mean).powi(2)).sum::<f32>() / lumas.len() as f32).sqrt();
            assert!((35.0..190.0).contains(&mean), "patch {i}: mean {mean}");
            assert!(spread > 7.0, "patch {i}: spread {spread}");
        }
    }
}
