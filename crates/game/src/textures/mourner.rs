//! The mourner's skin: one picture, cut into patches that the model lays
//! over its parts. As for the skeleton, each patch's rectangle is a constant
//! here, shared with the model, and so is the span of the model it covers.
//!
//! Everything she has on was black once and has gone brown, and grey with
//! dust from the floor up. Her skin is a drowned grey-green, and down it run
//! the tracks of what she weeps, which is not water. The one pale thing on
//! her is the funeral band.

use super::{
    bone_abbot::{cloth, frayed},
    brute::{At, Patch, band, blob, grit, metal, patched, segment},
    ghoul::dead_skin,
    skeleton::{ENAMEL, HOLLOW, bump},
    *,
};

// ---------------------------------------------------------------------------
// The patches.

/// The face from the front, brow to chin, the jaw with it.
pub const FACE: Rect = Rect::new(0.0, 0.0, 42.0, 48.0);
/// The veil, wrapped round: its front in the middle, its crown at the top.
pub const VEIL: Rect = Rect::new(44.0, 0.0, 96.0, 48.0);
/// An upper arm, or the neck, wrapped round it, its front in the middle.
pub const ARM: Rect = Rect::new(98.0, 0.0, 112.0, 30.0);
/// A forearm, the same way, its wrist at the bottom.
pub const FOREARM: Rect = Rect::new(114.0, 0.0, 128.0, 30.0);
/// A hand, wrapped round it, its back in the middle.
pub const HAND: Rect = Rect::new(98.0, 32.0, 112.0, 46.0);
/// A finger laid along it, its nail the last of it.
pub const FINGER: Rect = Rect::new(114.0, 32.0, 128.0, 38.0);
/// A tooth, laid along it from the gum.
pub const TOOTH: Rect = Rect::new(114.0, 40.0, 128.0, 46.0);
/// The skirts, wrapped round, waist to floor.
pub const DRESS: Rect = Rect::new(0.0, 50.0, 66.0, 106.0);
/// The bodice, wrapped round, its front in the middle.
pub const BODICE: Rect = Rect::new(68.0, 50.0, 112.0, 80.0);
/// Iron, wrapped round the crown's bands.
pub const IRON: Rect = Rect::new(114.0, 48.0, 128.0, 64.0);
/// An iron thorn, laid along it from its root.
pub const THORN: Rect = Rect::new(114.0, 66.0, 128.0, 80.0);
/// The inside of the mouth.
pub const MAW: Rect = Rect::new(68.0, 82.0, 88.0, 94.0);
/// The inside of the skirts.
pub const LINING: Rect = Rect::new(90.0, 82.0, 128.0, 94.0);
/// A strip torn off the veil, laid along it from where it hangs.
pub const VEIL_RAG: Rect = Rect::new(68.0, 96.0, 128.0, 106.0);
/// The band where it goes round her.
pub const BAND: Rect = Rect::new(0.0, 108.0, 66.0, 116.0);
/// An end of the band, laid along it from the knot.
pub const BAND_END: Rect = Rect::new(0.0, 118.0, 48.0, 128.0);
/// A strip torn off the dress, laid along it from where it hangs.
pub const RAG: Rect = Rect::new(50.0, 118.0, 84.0, 128.0);
/// A torn-off sleeve, wrapped round, its shoulder at the top.
pub const SLEEVE: Rect = Rect::new(86.0, 108.0, 128.0, 128.0);

/// Every patch of her skin.
#[cfg(test)]
const PATCHES: [Rect; 18] = [
    FACE, VEIL, ARM, FOREARM, HAND, FINGER, TOOTH, DRESS, BODICE, IRON, THORN, MAW, LINING,
    VEIL_RAG, BAND, BAND_END, RAG, SLEEVE,
];

// ---------------------------------------------------------------------------
// Where things are on the model.

/// The face patch, laid flat over the head from the front: half its width,
/// its top and its bottom.
pub const FACE_SPAN: [f32; 3] = [0.0445, 1.06, 0.905];
/// The eye sockets: centre (x either side, y), half width, half height.
pub const EYE: [f32; 4] = [0.0185, 1.001, 0.0125, 0.0105];
/// The heights the wrapped patches reach from and to.
pub const VEIL_SPAN: [f32; 2] = [0.37, 1.1];
pub const DRESS_SPAN: [f32; 2] = [0.0, 0.63];
pub const BODICE_SPAN: [f32; 2] = [0.55, 0.88];

/// The mourner's skin.
pub fn mourner_skin() -> Image {
    patched(&[
        Patch::new(FACE, false, face),
        Patch::new(VEIL, true, veil),
        Patch::new(ARM, true, arm),
        Patch::new(FOREARM, true, forearm),
        Patch::new(HAND, true, hand),
        Patch::new(FINGER, false, finger),
        Patch::new(TOOTH, false, tooth),
        Patch::new(DRESS, true, dress),
        Patch::new(BODICE, true, bodice),
        Patch::new(IRON, true, |a| metal(a, IRON_COLOUR, 0.5, 1410)),
        Patch::new(THORN, false, thorn),
        Patch::new(MAW, false, maw),
        Patch::new(LINING, true, |a| scale(cloth(a, BLACK, 5.0, 1411), 0.55)),
        Patch::new(VEIL_RAG, false, |a| {
            torn(a, scale(net(a, 1412), 1.05), 0.55, 1413)
        }),
        Patch::new(BAND, true, |a| linen(a, 1414)),
        Patch::new(BAND_END, false, band_end),
        Patch::new(RAG, false, |a| {
            torn(a, scale(cloth(a, DUSTY, 4.0, 1415), 1.1), 0.5, 1416)
        }),
        Patch::new(SLEEVE, true, |a| {
            let col = cloth(a, BLACK, 6.0, 1417);
            torn_low(a, col, 4.0, 1418)
        }),
    ])
}

// ---------------------------------------------------------------------------
// Her stuffs.

/// Mourning black, forty years gone.
const BLACK: [f32; 3] = [0.21, 0.18, 0.16];
/// The same with the dust of the Crypt in it.
const DUSTY: [f32; 3] = [0.38, 0.33, 0.265];
/// The net of the veil, greyer than what is under it.
const NET: [f32; 3] = [0.33, 0.315, 0.28];
/// The funeral band.
const LINEN: [f32; 3] = [0.62, 0.595, 0.52];
/// What she weeps.
const TEARS: [f32; 3] = [0.085, 0.068, 0.058];
const IRON_COLOUR: [f32; 3] = [0.3, 0.29, 0.275];
const NAIL: [f32; 3] = [0.3, 0.245, 0.165];

/// Skin at (`a`): the dead's grey-green, colder and darker than a ghoul's.
fn drowned(a: &At, seed: u32) -> [f32; 3] {
    let col = dead_skin(a.nx, a.ny, seed);
    scale(mix(col, [0.4, 0.45, 0.4], 0.35), 0.92)
}

/// Fine net gone to holes, hanging in thin folds: the threads of it, what
/// they let through, and figured sprigs worked into it here and there.
fn net(a: &At, seed: u32) -> [f32; 3] {
    // Too thin to hold a deep fold.
    let col = mix(cloth(a, NET, 6.5, seed), NET, 0.5);
    // The mesh, slantwise.
    let (p, q) = ((a.nx + a.ny) * TAU / 1.9, (a.nx - a.ny) * TAU / 1.9);
    let threads = p.cos().max(q.cos());
    let mut k = 0.76 + 0.34 * threads.max(0.0);
    let sprig = smoothstep(0.66, 0.72, noise(a.nx, a.ny, 22, seed + 20));
    k += 0.28 * sprig;
    let col = scale(col, k);
    // Worn away to nothing but what is behind it.
    let hole = smoothstep(0.62, 0.7, fbm(a.nx, a.ny, 11, 3, seed + 21));
    mix(col, scale(SOOT, 1.3), 0.8 * hole)
}

/// `col` torn to threads along both long edges and at the end of a strip
/// laid along its patch, a share `from` of the way down it on.
fn torn(a: &At, col: [f32; 3], from: f32, seed: u32) -> [f32; 3] {
    let edge = (a.t() - 0.5).abs() * 2.0;
    let ragged = noise2(a.nx, a.ny, 40, 10, seed);
    let k = 1.0 - 0.45 * smoothstep(0.55, 1.0, edge + 0.5 * (ragged - 0.5));
    let thread = noise2(a.nx, a.ny, 6, 90, seed + 1);
    let gone = smoothstep(from, 1.0, a.s()) * smoothstep(0.42, 0.6, thread);
    mix(scale(col, k), scale(SOOT, 1.5), 0.7 * gone)
}

/// `col` frayed for `reach` units up from the bottom of its patch.
fn torn_low(a: &At, col: [f32; 3], reach: f32, seed: u32) -> [f32; 3] {
    let gone = frayed(a, a.h - a.v, reach, seed);
    mix(col, scale(SOOT, 1.5), 0.7 * gone)
}

/// The band's linen: grey as a dead face, creased where it is wound tight
/// and spotted black.
fn linen(a: &At, seed: u32) -> [f32; 3] {
    let col = cloth(a, LINEN, 9.0, seed);
    // Creases run the way it is pulled.
    let crease = noise2(a.nx, a.ny, 5, 46, seed + 1);
    let mut col = scale(mix(col, LINEN, 0.45), 0.78 + 0.42 * crease);
    let spot = smoothstep(0.68, 0.74, fbm(a.nx, a.ny, 26, 2, seed + 2));
    col = mix(col, TEARS, 0.7 * spot);
    let edge = (a.t() - 0.5).abs() * 2.0;
    scale(col, 1.0 - 0.4 * smoothstep(0.75, 1.0, edge))
}

/// An end of the band: stained up from where it has dragged, and in threads.
fn band_end(a: &At) -> [f32; 3] {
    let col = linen(a, 1420);
    let wet = smoothstep(
        0.35,
        0.95,
        a.s() + 0.5 * (fbm(a.nx, a.ny, 10, 3, 1421) - 0.5),
    );
    let col = mix(col, scale(DUSTY, 0.7), 0.75 * wet);
    torn(a, col, 0.72, 1422)
}

// ---------------------------------------------------------------------------
// The painters.

/// The veil, wrapped round: net all over, worn pale over the crown and the
/// shoulders, darkening down her back, with a lighter worked edge.
fn veil(a: &At) -> [f32; 3] {
    let [foot, top] = VEIL_SPAN;
    let y = top + (foot - top) * a.t();
    let mut col = net(a, 1430);
    let mut k = 0.72 + 0.5 * smoothstep(0.55, 1.05, y);
    // Over the points of her shoulders.
    k *= 1.0 + 0.25 * bump(y, 0.86, 0.05);
    // Dirt up from its foot.
    col = mix(
        col,
        scale(DUSTY, 0.75),
        0.55 * (1.0 - smoothstep(0.4, 0.62, y)),
    );
    scale(col, k)
}

/// The skirts: black folds down to a hem grey with dust, damp up them in
/// tongues, and their rents dark.
fn dress(a: &At) -> [f32; 3] {
    let [foot, top] = DRESS_SPAN;
    let y = top + (foot - top) * a.t();
    let col = cloth(a, BLACK, 5.2, 1440);
    let dust = cloth(a, DUSTY, 5.2, 1440);
    let up = 0.16 + 0.24 * noise2(a.nx, a.ny, 18, 3, 1441);
    let mut col = mix(col, dust, 0.85 * (1.0 - smoothstep(0.02, up, y)));
    // Tide marks where the damp stopped.
    let tide = band(y, 0.9 * up, 0.004, 0.012);
    col = mix(col, scale(OCHRE, 0.62), 0.35 * tide);
    // Drips off her chin, all down the front.
    let front = (a.s() - 0.5) * a.w;
    let lane = noise2(a.nx, a.ny, 50, 3, 1442);
    let wept = blob(front, a.v - 10.0, 8.0, 30.0) * smoothstep(0.55, 0.7, lane);
    col = mix(col, TEARS, 0.6 * wept);
    // Long rents, threads across them.
    let split = noise2(a.nx, a.ny, 26, 5, 1443);
    let rent = smoothstep(0.72, 0.8, split) * smoothstep(0.5, 0.15, y);
    let rungs = 0.5 + 0.5 * (a.ny * TAU / 2.3).sin();
    mix(col, scale(SOOT, 1.2), rent * (0.85 - 0.45 * rungs))
}

/// The bodice: tight seams, a row of little jet buttons to the throat, and
/// the left side of it rotted off her ribs.
fn bodice(a: &At) -> [f32; 3] {
    let mut col = cloth(a, scale(BLACK, 1.1), 7.0, 1450);
    let x = a.u - a.w / 2.0;
    for seam in [-8.5, 8.5] {
        let bow = seam * (1.0 - 0.25 * (a.t() * 3.0).sin());
        col = scale(col, 1.0 - 0.4 * band(x, bow, 0.15, 0.5));
        col = scale(col, 1.0 + 0.3 * band(x, bow + 0.9, 0.2, 0.4));
    }
    col = scale(col, 1.0 - 0.35 * band(x, 1.2, 0.1, 0.5));
    let row = (a.v / 2.6).rem_euclid(1.0) - 0.5;
    let button = 1.0 - smoothstep(0.5, 0.75, (x).hypot(row * 2.6));
    let glint = 1.0 - smoothstep(0.1, 0.35, (x + 0.2).hypot(row * 2.6 + 0.2));
    col = mix(col, mix(scale(SOOT, 1.2), ASH, 0.7 * glint), button);
    // The hole, its edge frayed, and the ribs in it. (Her left is to the
    // right of the picture.)
    let ragged = 0.55 * (fbm(a.nx, a.ny, 18, 3, 1451) - 0.5);
    let d = 1.0 - blob(x - 8.0, a.v - 15.0, 7.5, 9.0) + ragged;
    let hole = 1.0 - smoothstep(0.62, 0.7, d);
    let rib = (0.5 + 0.5 * ((a.v + 0.25 * x) * TAU / 3.3).sin()).powf(1.4);
    let skin = scale(drowned(a, 1452), 0.4 + 0.62 * rib);
    col = mix(col, skin, hole);
    let hem = band(d, 0.68, 0.02, 0.06);
    scale(col, 1.0 - 0.5 * hem)
}

/// The face. Nothing in the sockets but the dark, and what comes out of
/// them in two broad black tracks to the chin; a brow drawn up in the middle
/// with grief and set so; the skin sunk between the bones, and creased from
/// the corners of a mouth that has been opened too far too often.
fn face(a: &At) -> [f32; 3] {
    let [half, top, bottom] = FACE_SPAN;
    let mx = half * (1.0 - 2.0 * a.s());
    let my = top + (bottom - top) * a.t();
    let ax = mx.abs();
    let mut col = drowned(a, 1460);
    let near = |x: f32, y: f32, r: f32| 1.0 - smoothstep(0.2 * r, r, (ax - x).hypot(my - y));
    // In the veil's shadow from above, dim to the sides.
    let mut k = 1.12 - 0.35 * smoothstep(1.015, 1.045, my) - 0.35 * smoothstep(0.028, 0.044, ax);
    // The brow's ridge, going up to the middle; furrows between.
    let [ex, ey, ew, eh] = EYE;
    let ridge = ey + eh + 0.0065 - 0.28 * (ax - 0.012);
    k *= 1.0 + 0.32 * bump(my, ridge, 0.0055) * (1.0 - smoothstep(0.03, 0.04, ax));
    k *= 1.0 - 0.3 * bump(ax, 0.004, 0.0018) * bump(my, 1.02, 0.01);
    // Cheekbones lit, hollows under them, the bridge of the nose.
    k *= 1.0 + 0.3 * near(0.033, 0.985, 0.01);
    k *= 1.0 - 0.5 * near(0.028, 0.968, 0.017);
    k *= 1.0 + 0.24 * bump(ax, 0.0, 0.004) * bump(my, 0.994, 0.016);
    // Nostrils, pinched.
    let nostril = near(0.0036, 0.981, 0.0034);
    // The skin of the cheek and the jaw drawn into long creases.
    let pull = (ax + 0.16 * (my - 0.93)) * TAU / 0.0052;
    let creased = smoothstep(0.978, 0.955, my) * smoothstep(0.012, 0.02, ax);
    k *= 1.0 - 0.24 * creased * (0.5 + 0.5 * pull.sin());
    // The jaw: its corners sunk, the point of the chin just caught.
    let jaw = smoothstep(0.957, 0.945, my);
    k *= 1.0 - jaw * (0.25 + 0.4 * smoothstep(0.006, 0.02, ax));
    k *= 1.0 + 0.3 * near(0.002, 0.917, 0.008);
    col = scale(col, k);
    col = mix(col, HOLLOW, 0.85 * nostril);
    // The sockets, drooping to their outer ends.
    let droop = my - ey + 0.34 * (ax - ex);
    let d = ((ax - ex) / ew).hypot(droop / eh);
    col = mix(
        col,
        [0.2, 0.15, 0.15],
        0.75 * (1.0 - smoothstep(0.95, 1.6, d)),
    );
    col = mix(col, scale(HOLLOW, 0.8), 1.0 - smoothstep(0.78, 1.0, d));
    // What runs from them: broad under the eye, wavering, parting round the
    // corners of the mouth, and never the same on both sides.
    let side = if mx > 0.0 { 0 } else { 1 };
    let wave = 0.0028 * (fbm(a.ny, side as f32 * 40.0, 14, 2, 1461) - 0.5) * 2.0;
    let mut wept: f32 = 0.0;
    for (from, to, long, wide) in [
        (0.0165, 0.0195, 0.1, 0.0042),
        (0.0235, 0.0275, 0.062, 0.0026),
        (0.0125, 0.0085, [0.045, 0.02][side], 0.002),
        // Out of the corners of the mouth and off the chin.
        (0.0165, 0.004, [0.092, 0.1][side], 0.0034),
    ] {
        let along = (ey - my) / long;
        let at = from + (to - from) * along + wave;
        let thin = wide * (1.0 - 0.55 * along);
        let run = 1.0 - smoothstep(0.55 * thin, thin.max(1e-5), (ax - at).abs());
        wept =
            wept.max(run * smoothstep(-0.02, 0.04, along) * (1.0 - smoothstep(0.85, 1.0, along)));
    }
    col = mix(col, TEARS, 0.92 * wept);
    // The lips: dried back off the gums, dark along the line of the mouth.
    let lip = 0.9655 + 0.2 * (ax - 0.012).max(0.0);
    let mouth = 1.0 - smoothstep(0.022, 0.032, ax);
    col = mix(
        col,
        [0.23, 0.16, 0.15],
        0.75 * mouth * bump(my, lip + 0.003, 0.0055),
    );
    mix(col, HOLLOW, mouth * bump(my, lip - 0.001, 0.0028))
}

/// The inside of her mouth: black, wet, a rib or two of the palate.
fn maw(a: &At) -> [f32; 3] {
    let rib = 0.5 + 0.5 * (a.v * TAU / 2.6).sin();
    let col = mix(scale(HOLLOW, 0.8), [0.19, 0.075, 0.065], 0.45 * rib);
    let wet = smoothstep(0.68, 0.76, noise(a.nx, a.ny, 44, 1470));
    mix(col, [0.34, 0.2, 0.17], 0.4 * wet)
}

/// A tooth: long, bare of gum, brown at the root.
fn tooth(a: &At) -> [f32; 3] {
    let col = mix(
        scale(BARK, 0.8),
        scale(ENAMEL, 0.92),
        smoothstep(0.1, 0.6, a.s()),
    );
    scale(col, 0.85 + 0.3 * grit(a, 1471))
}

/// Skin over the bones of an arm, `lines` of sinew down it, and thin black
/// veins.
fn wasted(a: &At, lines: f32, seed: u32) -> [f32; 3] {
    let mut col = drowned(a, seed);
    let bow = 1.2 * (a.t() * 5.0).sin();
    let cord = 0.5 + 0.5 * ((a.u + bow) * TAU * lines / a.w).cos();
    let mut k = 0.66 + 0.46 * cord;
    // The knobs at either end.
    k *= 1.0 + 0.22 * smoothstep(0.86, 1.0, a.t()) + 0.16 * smoothstep(0.12, 0.0, a.t());
    k *= 1.0 - 0.25 * band(a.t(), 0.82, 0.02, 0.06);
    let (vx, vy) = warp(a.nx, a.ny, 9.0, seed + 1);
    let vein = 1.0 - smoothstep(0.0, 0.035, (noise2(vx, vy, 16, 6, seed + 2) - 0.5).abs());
    col = mix(col, [0.2, 0.2, 0.19], 0.5 * vein);
    scale(col, k)
}

fn arm(a: &At) -> [f32; 3] {
    wasted(a, 3.0, 1480)
}

/// The forearm: two bones and the cords between, and black that has run
/// down it from hands held to her face.
fn forearm(a: &At) -> [f32; 3] {
    let col = wasted(a, 2.0, 1481);
    let lane = noise2(a.nx, a.ny, 46, 2, 1482);
    let run = smoothstep(0.56, 0.68, lane) * smoothstep(0.15, 0.95, a.t());
    mix(col, TEARS, 0.8 * run)
}

/// The back of a hand in the middle, its bones fanned out to the knuckles;
/// the palm, black in its creases, round the edges.
fn hand(a: &At) -> [f32; 3] {
    let mut col = drowned(a, 1483);
    let x = (a.s() - 0.5).abs() * 2.0;
    let bones =
        (0.5 + 0.5 * ((a.s() - 0.5) * a.w * TAU / 2.3 * (1.35 - 0.35 * a.t())).cos()).powf(1.5);
    let back = 1.0 - smoothstep(0.42, 0.6, x);
    col = scale(col, 1.0 - back * 0.5 * (1.0 - bones));
    let stain = smoothstep(0.42, 0.62, fbm(a.nx, a.ny, 24, 3, 1484));
    mix(col, TEARS, 0.75 * stain * (1.0 - 0.6 * back))
}

/// A finger: skin to the last joint, dark in the creases of the knuckles,
/// then a long, ridged, yellow-brown nail, black under it.
fn finger(a: &At) -> [f32; 3] {
    let s = a.s();
    let mut col = scale(drowned(a, 1485), 0.95);
    for knuckle in [0.3, 0.55] {
        col = scale(col, 1.0 + 0.2 * band(s, knuckle, 0.02, 0.05));
        let crease = band((s - knuckle).abs(), 0.045, 0.006, 0.015);
        col = scale(col, 1.0 - 0.45 * crease);
    }
    col = mix(col, TEARS, 0.55 * smoothstep(0.35, 0.6, s));
    let ridged = 0.8 + 0.4 * noise2(a.nx, a.ny, 8, 80, 1486);
    let nail = scale(mix(NAIL, scale(NAIL, 0.5), smoothstep(0.8, 1.0, s)), ridged);
    let quick = segment((s, 0.0), (0.62, 0.0), (0.64, 0.0));
    let col = mix(col, nail, smoothstep(0.6, 0.64, s));
    scale(col, 1.0 - 0.5 * (1.0 - smoothstep(0.0, 0.025, quick)))
}

/// A thorn of wrought iron, rusted at its root, filed bright at its point.
fn thorn(a: &At) -> [f32; 3] {
    let col = metal(a, IRON_COLOUR, 0.9 - a.s(), 1490);
    scale(col, 0.75 + 0.75 * a.s().powi(2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_patches_lie_apart_inside_the_picture() {
        for (i, a) in PATCHES.iter().enumerate() {
            assert!(a.x0 >= 0.0 && a.y0 >= 0.0 && a.x1 <= 128.0 && a.y1 <= 128.0);
            for b in &PATCHES[i + 1..] {
                let apart = a.x1 < b.x0 || b.x1 < a.x0 || a.y1 < b.y0 || b.y1 < a.y0;
                assert!(apart, "{a:?} {b:?}");
            }
        }
    }

    /// The mean brightness of the part of patch `r` between these shares of
    /// it across and down.
    fn luma(img: &Image, r: Rect, [s0, s1]: [f32; 2], [t0, t1]: [f32; 2]) -> f32 {
        let (mut sum, mut n) = (0.0, 0.0);
        for i in 0..20 {
            for j in 0..20 {
                let s = s0 + (s1 - s0) * (i as f32 + 0.5) / 20.0;
                let t = t0 + (t1 - t0) * (j as f32 + 0.5) / 20.0;
                let [u, v] = r.uv(s, t);
                let size = img.width as f32;
                let [r, g, b, _] =
                    img.pixels[((v * size) as u32 * img.width + (u * size) as u32) as usize];
                sum += (r as f32 + g as f32 + b as f32) / 3.0;
                n += 1.0;
            }
        }
        sum / n
    }

    #[test]
    fn her_band_and_her_skin_stand_out_of_her_black_and_her_eyes_are_holes() {
        let img = mourner_skin();
        let all = [0.05, 0.95];
        let dress = luma(&img, DRESS, all, [0.0, 0.5]);
        let linen = luma(&img, BAND, all, all);
        let skin = luma(&img, ARM, all, all);
        assert!(
            linen > 2.0 * dress && skin > 1.7 * dress,
            "{dress} {linen} {skin}"
        );
        // Dusty at the hem, so that the end of it is seen against the dark.
        assert!(luma(&img, DRESS, all, [0.85, 1.0]) > 1.2 * dress);
        let [half, top, bottom] = FACE_SPAN;
        let [ex, ey, ..] = EYE;
        let (s, t) = (0.5 - 0.5 * ex / half, (ey - top) / (bottom - top));
        let eye = luma(&img, FACE, [s - 0.03, s + 0.03], [t - 0.02, t + 0.02]);
        let brow = luma(&img, FACE, [0.4, 0.6], [0.2, 0.28]);
        assert!(eye < 0.4 * brow, "{eye} {brow}");
    }
}
