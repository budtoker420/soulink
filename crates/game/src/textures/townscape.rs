//! The Town's own surfaces, besides its stone (the cobbles, the houses'
//! rubble and the town's wall are laid in `world` with the dungeon's
//! masonry): the lane's packed earth, the houses' limewashed plaster,
//! their roofs of wooden shingles or old thatch, the great gate's leaves
//! and the leaded panes of the windows.
//!
//! Painted as the dungeon's surfaces are: a height field lit by a painted
//! light from the upper left, then colour, then slow stains. The plaster,
//! the roofs and the earth repeat at a fixed density on the houses and the
//! ground, so they tile; the gate and the window are each one picture laid
//! over one leaf or one pane, and need not.

use std::f32::consts::PI;

use super::materials::strokes;
use super::world::{D, arris, dull, grit, lit, vein, worley};
use super::*;

/// How much taller than wide the picture of one leaf of the gate is laid:
/// the painter draws it squashed by this much down the picture, so that
/// stretched over the leaf its studs come out round.
pub const GATE_ASPECT: f32 = 3.0;

/// Limewashed daub between a house's timbers: pale, trowelled uneven,
/// hairline cracks, the wash flaked off in places to show the brown daub
/// and its straw, dirt run down it in streaks and damp greening it. Near
/// bone in colour so a tint on each house can make it its own.
pub fn plaster() -> Image {
    let relief = |x: f32, y: f32| {
        let (wx, wy) = warp(x, y, 10.0, 0x91);
        let mut h = 0.9 * (fbm(wx, wy, 4, 4, 0x92) - 0.5);
        h += 0.22 * grit(x, y, 0x93);
        // Where the wash and the skin of the daub have fallen away: sunk,
        // with a crisp, ragged edge.
        let flake = smoothstep(
            0.69,
            0.705,
            fbm(wx, wy, 10, 4, 0x94) + 0.05 * grit(x, y, 0x9f),
        );
        h -= 0.6 * flake;
        let crack = vein(x, y, 5, 0x95, 0.45) * smoothstep(0.56, 0.66, fbm(x, y, 3, 2, 0x96));
        h -= 0.7 * crack;
        (h, flake, crack)
    };
    paint(move |x, y| {
        let (h, flake, crack) = relief(x, y);
        let shade = lit(h, relief(x + D, y).0, relief(x, y + D).0, 0.45).min(1.25);
        let mut wash = mix(BONE, OCHRE, 0.2 + 0.3 * fbm(x, y, 3, 3, 0x97));
        wash = mix(
            wash,
            ASH,
            0.35 * smoothstep(0.4, 0.7, fbm(x, y, 2, 3, 0x98)),
        );
        wash = scale(wash, 0.86 + 0.18 * fbm(x, y, 16, 3, 0x99));
        // The daub: brown earth with straw chopped into it.
        let (straw, _) = strokes(x, y, 40, 0x9a, 0.7, 0.4, 0.7, (0.4, 1.2));
        let daub = scale(
            mix(mix(BARK, OCHRE, 0.55), OCHRE, 0.6 * straw),
            0.95 + 0.3 * fbm(x, y, 32, 2, 0x9b),
        );
        let mut col = mix(wash, daub, flake);
        // Dirt run down in streaks from the timbers above, and damp.
        let drip = smoothstep(0.6, 0.85, noise2(x, y, 20, 2, 0x9c))
            * smoothstep(0.35, 0.65, fbm(x, y, 3, 2, 0x9d));
        col = mix(col, scale(mix(col, UMBER, 0.5), 0.75), 0.55 * drip);
        let damp = smoothstep(0.55, 0.75, fbm(x, y, 3, 3, 0x9e));
        col = mix(col, scale(mix(col, MOSS, 0.35), 0.8), 0.45 * damp);
        col = mix(col, SOOT, 0.7 * crack);
        scale(col, 0.74 * shade)
    })
}

/// Wooden shingles, split not sawn, in courses running across the picture
/// with the slope running down it: each course's butts cast a shadow on
/// the course below, the keyways between shingles gape, and the wood has
/// weathered silver-brown with moss and lichen on it; here and there one is
/// split, darker and newer, or gone.
pub fn shingles() -> Image {
    let courses = Courses::new(8, 0.15, (7, 11), 0.45, 0x5a1);
    let relief = move |x: f32, y: f32| {
        let wx = x + 1.5 * (noise(x, y, 16, 0x5a2) - 0.5);
        let wy = y + 0.8 * (noise(x, y, 16, 0x5a3) - 0.5);
        let cell = courses.locate(wx, wy);
        let t = cell.dt / (cell.dt + cell.db).max(1e-3);
        let across = cell.dl.min(cell.dr);
        let gap = 0.3 + 0.8 * rand(cell.id, 1, 0x5a4);
        let key = 1.0 - smoothstep(gap, gap + 0.7, across);
        let s = hash(cell.id, 2, 0x5a5);
        let grain = fbm2(x, y, 48, 3, 3, s);
        // Thicker towards the butt, cupped a little at the edges.
        let mut h = 1.5 * t + 0.4 * (grain - 0.5) + 0.07 * grit(x, y, s);
        h += 0.25 * (1.0 - smoothstep(0.0, 3.0, across));
        if rand(cell.id, 6, 0x5a4) < 0.2 {
            // A split along the grain.
            let at = cell.dl - cell.w * (0.3 + 0.4 * rand(cell.id, 7, 0x5a4));
            h -= 0.9 * (1.0 - smoothstep(0.2, 0.7, at.abs())) * smoothstep(0.3, 0.6, t);
        }
        let missing = rand(cell.id, 3, 0x5a6) < 0.035;
        if missing {
            h -= 2.0;
        }
        h -= 1.4 * key;
        (h, cell.id, t, key, grain, missing)
    };
    paint(move |x, y| {
        let (h, id, t, key, grain, missing) = relief(x, y);
        let shade = lit(h, relief(x + D, y).0, relief(x, y + D).0, 0.3).min(1.3);
        let tone = rand(id, 4, 0x5a7);
        let mut col = mix(scale(ASH, 0.8), BARK, 0.35 + 0.4 * tone);
        if rand(id, 5, 0x5a7) < 0.08 {
            // A newer shingle, still brown.
            col = mix(BARK, OCHRE, 0.25);
        }
        col = scale(col, 0.7 + 0.55 * grain);
        col = dull(col, 0.25);
        // Moss and lichen, thickest towards the butts and in slow patches.
        let moss = smoothstep(0.5, 0.75, fbm(x, y, 4, 3, 0x5a8)) * (0.4 + 0.6 * t);
        col = mix(col, scale(MOSS, 0.9), 0.65 * moss);
        let lichen = smoothstep(0.78, 0.86, noise(x, y, 48, 0x5a9))
            * smoothstep(0.45, 0.6, fbm(x, y, 3, 2, 0x5aa));
        col = mix(col, scale(ASH, 1.05), 0.5 * lichen);
        // The shadow under the course above, and the dark of the keyways.
        let under = 1.0 - 0.55 * (1.0 - smoothstep(0.0, 0.16, t));
        let dark = if missing { 0.25 } else { 1.0 };
        col = mix(col, SOOT, 0.85 * key);
        scale(col, 0.85 * shade * under * dark)
    })
}

/// Old thatch, combed straight down the slope: straw in fine streaks and
/// clumps, laid in courses whose ends step down the roof, gone dark and
/// grey with age, with moss in the hollows and the paler ends of newer
/// straw where it has been patched.
pub fn thatch() -> Image {
    const COURSES: f32 = 4.0;
    let relief = |x: f32, y: f32| {
        let (wx, wy) = warp(x, y, 7.0, 0x7a1);
        // The courses' ends are ragged, not one line.
        let ragged = wy + 4.0 * (noise(x, y, 32, 0x7a9) - 0.5);
        let t = (ragged / (S / COURSES)).rem_euclid(1.0);
        let straw = fbm2(wx, wy, 64, 4, 3, 0x7a2);
        let clump = fbm2(wx, wy, 8, 4, 3, 0x7a3);
        let h = 0.7 * t + 1.1 * (straw - 0.5) + 0.7 * (clump - 0.5) + 0.1 * grit(x, y, 0x7a4);
        (h, straw, clump, t)
    };
    paint(move |x, y| {
        let (h, straw, clump, t) = relief(x, y);
        let shade = lit(h, relief(x + D, y).0, relief(x, y + D).0, 0.35).min(1.3);
        let mut col = mix(UMBER, OCHRE, 0.35 + 0.25 * fbm(x, y, 3, 3, 0x7a5));
        col = scale(col, 0.6 + 0.7 * straw);
        // Patches of newer straw, and grey rot.
        let fresh = smoothstep(0.6, 0.72, fbm(x, y, 3, 3, 0x7a6));
        col = mix(
            col,
            scale(mix(OCHRE, BONE, 0.3), 0.75 + 0.4 * straw),
            0.5 * fresh,
        );
        let rot = smoothstep(0.5, 0.7, fbm(x, y, 4, 3, 0x7a7));
        col = mix(col, scale(mix(SLATE, UMBER, 0.5), 0.8), 0.45 * rot);
        let moss = smoothstep(0.55, 0.7, fbm(x, y, 4, 3, 0x7a8)) * (1.0 - clump);
        col = mix(col, MOSS, 0.6 * moss);
        // Each course's ends overhang the next: dark just under them.
        let under = 1.0 - 0.3 * (1.0 - smoothstep(0.0, 0.15, t));
        scale(dull(col, 0.15), 0.9 * shade * under)
    })
}

/// The lane's packed earth: trodden dirt in browns and olive, small stones
/// worked into it, damp patches where puddles stood, bits of straw.
pub fn earth() -> Image {
    let relief = |x: f32, y: f32| {
        let (wx, wy) = warp(x, y, 12.0, 0xea1);
        let mut h = 0.9 * (fbm(wx, wy, 4, 4, 0xea2) - 0.5) + 0.25 * grit(x, y, 0xea3);
        let p = worley(x, y, 22, 0xea4);
        let r = 0.9 + 1.5 * rand(p.id, 1, 0xea5);
        let pebble = if rand(p.id, 0, 0xea5) > 0.6 {
            1.0 - smoothstep(0.5 * r, r, p.f1)
        } else {
            0.0
        };
        h += 0.8 * pebble * (1.0 - (p.f1 / r).min(1.0).powi(2)).sqrt();
        // Footprints and scuffs: shallow dents.
        let dent = worley(x, y, 9, 0xea9);
        h -= 0.4 * (1.0 - smoothstep(1.5, 4.0, dent.f1)) * f32::from(rand(dent.id, 0, 0xeaa) > 0.6);
        (h, pebble, p.id)
    };
    paint(move |x, y| {
        let (h, pebble, id) = relief(x, y);
        let shade = lit(h, relief(x + D, y).0, relief(x, y + D).0, 0.4).min(1.3);
        let mut col = mix(UMBER, BARK, 0.3 + 0.5 * fbm(x, y, 4, 3, 0xea6));
        col = mix(
            col,
            OLIVE,
            0.3 * smoothstep(0.5, 0.7, fbm(x, y, 3, 2, 0xeab)),
        );
        col = scale(col, 0.85 + 0.3 * fbm(x, y, 32, 2, 0xeac));
        let stone = mix(SLATE, OCHRE, rand(id, 2, 0xea5));
        col = mix(col, scale(stone, 0.9 + 0.3 * rand(id, 3, 0xea5)), pebble);
        let damp = smoothstep(0.55, 0.7, fbm(x, y, 3, 3, 0xea7));
        col = scale(col, 1.0 - 0.3 * damp);
        let (bit, _) = strokes(x, y, 36, 0xea8, 0.3, 0.4, 0.6, (0.0, PI));
        col = mix(col, scale(OCHRE, 0.85), 0.6 * bit);
        scale(col, 0.95 * shade)
    })
}

/// One leaf of the town's great gate, face on, its hanging edge at the
/// left and its meeting edge at the right, laid squashed by
/// [`GATE_ASPECT`] down the picture: six heavy oak planks gone dark and
/// grey, four broad iron straps across with a rivet in every plank, rows
/// of nail heads between, rust bleeding down from the iron.
pub fn gate() -> Image {
    const PLANKS: f32 = 6.0;
    /// Where the straps run across, and how broad they are, in the leaf's
    /// own units (the picture's width is [`S`]).
    const STRAPS: [f32; 4] = [36.0, 132.0, 236.0, 330.0];
    const HALF: f32 = 8.0;
    let relief = |x: f32, y: f32| {
        let py = y * GATE_ASPECT;
        let w = S / PLANKS;
        let i = (x / w).floor().clamp(0.0, PLANKS - 1.0);
        let dl = x - i * w;
        let across = dl.min(w - dl);
        let s = hash(i as u32, 7, 0x9a7e);
        let grain = fbm2(x, py, 24, 3, 3, s);
        let mut h = arris(across - 0.6, 3.0) + 0.5 * (grain - 0.5) + 0.06 * grit(x, py, s);
        h -= 0.6 * smoothstep(0.8, 0.9, noise2(x, py, 24, 4, s ^ 3));
        let gap = 1.0 - smoothstep(0.2, 0.9, across);
        // The straps, standing proud, a domed rivet in each plank.
        let dy = STRAPS
            .iter()
            .map(|&b| py - b)
            .min_by(|a, b| a.abs().total_cmp(&b.abs()))
            .unwrap_or(S);
        let ragged = 0.8 * (noise(x, py, 16, 53) - 0.5);
        let band = 1.0 - smoothstep(HALF - 0.6, HALF + 0.4, dy.abs() + ragged);
        let mut iron = band;
        if band > 0.0 {
            let mut hb = 1.5 + 0.5 * arris(HALF - dy.abs() - ragged, 2.0);
            hb += 0.05 * grit(x, py, 55);
            let r = (dl - w * 0.5).hypot(dy) / 3.4;
            hb += 1.0 * (1.0 - r * r).max(0.0).sqrt();
            h = lerp(h, hb, band);
        }
        // Nail heads between the straps, two to a plank, every so often.
        let row = 24.0;
        let ny = py.rem_euclid(row) - row * 0.5;
        let nx = (dl - w * 0.5).abs() - w * 0.25;
        let r = nx.hypot(ny) / 2.0;
        if r < 1.0 && dy.abs() > HALF + 4.0 && py > 8.0 {
            h += 0.9 * (1.0 - r * r).sqrt();
            iron = iron.max(1.0 - smoothstep(0.7, 1.0, r));
        }
        (h, grain, gap, iron, i as u32)
    };
    paint(move |x, y| {
        let (h, grain, gap, iron, plank) = relief(x, y);
        let shade = lit(
            h,
            relief(x + D, y).0,
            relief(x, y + D / GATE_ASPECT).0,
            0.25,
        );
        let py = y * GATE_ASPECT;
        let mut wood = mix(UMBER, BARK, 0.3 + 0.4 * rand(plank, 3, 0x9a7f));
        wood = scale(wood, 0.7 + 0.5 * grain);
        wood = mix(
            wood,
            scale(ASH, 0.6),
            0.3 * smoothstep(0.5, 0.75, fbm2(x, py, 4, 6, 3, 0x9a80)),
        );
        wood = mix(wood, SOOT, 0.85 * gap);
        // Rust run down the wood under the iron.
        let run = smoothstep(0.55, 0.8, noise2(x, py, 24, 3, 0x9a81));
        wood = mix(wood, [0.3, 0.17, 0.09], 0.35 * run);
        let rust = smoothstep(0.5, 0.72, fbm(x, py, 8, 3, 57));
        let metal = mix([0.2, 0.2, 0.21], [0.34, 0.2, 0.11], 0.6 * rust);
        let metal = scale(metal, 0.85 + 0.3 * fbm(x, py, 32, 2, 58));
        let col = mix(wood, metal, iron);
        let hollow = 0.45 + 0.55 * smoothstep(-0.2, 0.6, h);
        scale(col, shade * hollow)
    })
}

/// A window's glazing, face on: small panes of horn or thick greenish
/// glass held in diamonds of lead, in a thin dark frame. Pale and nearly
/// grey, brightest in the middle: the glow of a lit window sets its
/// colour, and a dark tint makes an unlit one.
pub fn window_pane() -> Image {
    paint(|x, y| {
        let (u, v) = (x / S, y / S);
        let frame = u.min(v).min(1.0 - u).min(1.0 - v);
        // Lozenges four across and three down, their lines in a lattice.
        let (a, b) = (u * 4.0 + v * 3.0, u * 4.0 - v * 3.0);
        let len = 5.0;
        let da = (a - a.round()).abs() / len;
        let db = (b - b.round()).abs() / len;
        let lead = 1.0 - smoothstep(0.012, 0.02, da.min(db));
        let cell = hash(a.floor() as i32 as u32, b.floor() as i32 as u32, 0x3a1e);
        let mut glass = scale(
            mix(BONE, [0.82, 0.8, 0.62], rand(cell, 0, 1)),
            0.8 + 0.2 * rand(cell, 1, 1),
        );
        // Cloudy, with bubbles and a streak or two.
        glass = scale(glass, 0.85 + 0.25 * fbm(x, y, 8, 3, 0x3a1f));
        let r = (u - 0.5).hypot(v - 0.55);
        glass = scale(glass, 1.15 - 0.6 * r * r);
        let col = mix(glass, [0.09, 0.085, 0.08], lead);
        let edge = 1.0 - smoothstep(0.04, 0.06, frame);
        mix(col, scale(UMBER, 0.6), edge)
    })
}

/// The clusters of leaves a far tree's crown is heaped from: the middle of
/// each across and down the picture, and its radius, as fractions of it.
const LUMPS: [(f32, f32, f32); 12] = [
    (0.5, 0.42, 0.27),
    (0.3, 0.4, 0.19),
    (0.71, 0.37, 0.2),
    (0.49, 0.2, 0.19),
    (0.33, 0.2, 0.13),
    (0.67, 0.19, 0.14),
    (0.16, 0.5, 0.13),
    (0.85, 0.48, 0.12),
    (0.37, 0.6, 0.15),
    (0.63, 0.59, 0.16),
    (0.5, 0.06, 0.07),
    (0.23, 0.29, 0.1),
];

/// A far tree, face on, as it stands against the night sky over the
/// roofs: a ragged crown heaped from clusters of leaves on a short trunk
/// that forks up into it, cut out so the sky shows round it and through it
/// near its edge. Near black olive, the tops of the clusters a dull
/// yellow-green where the light catches them; under the holes lies the
/// leaves' own dark, so filtering never rims it with anything else. One
/// picture over a card, the trunk's foot at the bottom middle; it need not
/// tile. Its alpha matters, as the clutter sheet's does.
pub fn crown() -> Image {
    use super::brute::segment;
    let dark = mix(SOOT, MOSS, 0.4);
    let catch = mix(MOSS, OLIVE, 0.45);
    super::clutter::paint_alpha(move |x, y| {
        let (u, v) = (x / S, y / S);
        // The cluster that rules here: 1 at its middle, 0 at its rim, and
        // how far round towards the light (up and to the left) it is.
        let (mut best, mut lit) = (f32::MIN, 0.0);
        for (cu, cv, r) in LUMPS {
            let (du, dv) = ((u - cu) / r, (v - cv) / r);
            let k = 1.0 - du.hypot(dv);
            if k > best {
                best = k;
                lit = (-0.5 * du - 0.85 * dv).clamp(-1.0, 1.0);
            }
        }
        // A ragged edge of leaves, and the sky through it: specks near the
        // edge, a few gaps between the clusters. The leaves thin out before
        // the picture's edge, so the card never cuts the crown straight.
        let (wx, wy) = warp(x, y, 8.0, 0xc70);
        let border = u.min(1.0 - u).min(v);
        let edge =
            best + 0.3 * (fbm(wx, wy, 10, 3, 0xc71) - 0.5) + 0.18 * (noise(x, y, 40, 0xc72) - 0.5)
                - 0.6 * (1.0 - smoothstep(0.0, 0.07, border));
        let leaves = fbm(x, y, 24, 2, 0xc73);
        let speck = edge < 0.2 && leaves < 0.37;
        let gap = best < 0.5 && fbm(wx, wy, 6, 2, 0xc74) < 0.27;
        let leafy = smoothstep(-0.015, 0.015, edge) * f32::from(!(speck || gap));
        // The trunk, and the limbs it forks into.
        let p = (u, v);
        let limbs = [
            ((0.5, 1.0), (0.49, 0.7), 0.05, 0.035),
            ((0.49, 0.72), (0.34, 0.5), 0.026, 0.012),
            ((0.495, 0.7), (0.66, 0.48), 0.024, 0.012),
            ((0.49, 0.74), (0.52, 0.45), 0.02, 0.01),
        ];
        let mut wood = 0.0f32;
        for (a, b, w0, w1) in limbs {
            let along = (((p.0 - a.0) * (b.0 - a.0) + (p.1 - a.1) * (b.1 - a.1))
                / ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)))
            .clamp(0.0, 1.0);
            let half = w0 + (w1 - w0) * along;
            wood = wood.max(1.0 - smoothstep(half - 0.004, half + 0.004, segment(p, a, b)));
        }
        let shade = smoothstep(-0.2, 0.9, lit) * (0.55 + 0.45 * leaves);
        let leaf = scale(
            mix(dark, catch, 0.6 * shade),
            0.75 + 0.45 * noise(x, y, 64, 0xc75),
        );
        let bark = scale(
            mix(UMBER, SOOT, 0.5),
            0.8 + 0.3 * noise2(x, y, 3, 40, 0xc76),
        );
        // Leaves over the limbs where both are.
        let col = if leafy > 0.5 {
            leaf
        } else {
            mix(dark, bark, wood)
        };
        (col, leafy.max(wood))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_crown_is_cut_out_ragged_and_dark() {
        let img = crown();
        let solid = |px: u32, py: u32| img.get(px, py)[3] >= 128;
        // Clear all round the picture's edge, but for the trunk's foot.
        let mut clear_rim = 0;
        let mut rim = 0;
        for i in 0..SIZE {
            for (px, py) in [(i, 0), (0, i), (SIZE - 1, i)] {
                rim += 1;
                clear_rim += usize::from(!solid(px, py));
            }
        }
        assert_eq!(clear_rim, rim);
        assert!(solid(SIZE / 2, SIZE - 1), "no trunk at the foot");
        assert!(!solid(SIZE / 8, SIZE - 1) && !solid(SIZE * 7 / 8, SIZE - 1));
        // Solid in the middle of the crown, a fair share of it see-through
        // round its edge, and dark: near black, never brighter than
        // the shade of a roof.
        assert!(solid(SIZE / 2, SIZE * 2 / 5));
        let (mut lit, mut total, mut luma) = (0, 0, 0.0);
        for p in &img.pixels {
            total += 1;
            if p[3] >= 128 {
                lit += 1;
                luma += 0.299 * f32::from(p[0]) + 0.587 * f32::from(p[1]) + 0.114 * f32::from(p[2]);
            }
        }
        let share = lit as f32 / total as f32;
        assert!((0.3..0.7).contains(&share), "{share} of it solid");
        let mean = luma / lit as f32;
        assert!(mean < 45.0, "{mean}");
    }
}
