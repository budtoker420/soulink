//! Procedural textures, generated at startup.
//!
//! They are painted rather than pixelled (see `docs/ART.md`): soft shapes
//! built from smooth multi-octave noise, with the shading painted in (dark
//! recessed joints, lighter worn edges, grime and damp, slow drifts of hue
//! between the palette anchors). The renderer samples them with bilinear
//! filtering and blended mips, which softens them further, so every shape is
//! kept broad enough to survive that. Every layer is deterministic and tiles
//! seamlessly in both directions: walls and floors repeat once per tile and
//! models project them at a fixed texel density.

use std::f32::consts::TAU;

use engine::Image;

/// Texture size in pixels (square). One texture spans one tile.
pub const SIZE: u32 = 128;

/// [`SIZE`] as a float, for pixel-space maths.
const S: f32 = SIZE as f32;

/// Texture array layers, in the order [`all`] returns them.
pub mod layer {
    pub const WALL: u32 = 0;
    pub const FLOOR: u32 = 1;
    pub const CEILING: u32 = 2;
    pub const DOOR: u32 = 3;
    pub const STAIRS: u32 = 4;
    /// Old tan bone with stains, pores and hairline cracks: skeletons,
    /// skulls, teeth.
    pub const BONE: u32 = 5;
    /// Pale mottled skin with veins, near grey so a tint sets the colour.
    pub const FLESH: u32 = 6;
    /// Dark hammered iron with rust: armour, bands, spikes.
    pub const IRON: u32 = 7;
    /// Coarse woven cloth with folds and wear, near grey for tinting.
    pub const CLOTH: u32 = 8;
    /// Horizontal weathered planks: chests, clubs, hafts.
    pub const WOOD: u32 = 9;
    /// Grey steel with a soft brushed sheen: blades, crowns (tinted gold),
    /// locks.
    pub const STEEL: u32 = 10;
    /// Dark worn leather: grips, straps, boots.
    pub const LEATHER: u32 = 11;
    /// Near-white and almost flat: eyes, mouths, anything that is all tint.
    pub const PLAIN: u32 = 12;
    /// How many layers there are.
    pub const COUNT: u32 = 13;
}

/// Every texture layer, indexed by the constants in [`layer`].
pub fn all() -> Vec<Image> {
    let layers = vec![
        stone_wall(),
        flagstone_floor(),
        ceiling(),
        wooden_door(),
        stairs_down(),
        bone(),
        flesh(),
        iron(),
        cloth(),
        wood(),
        steel(),
        leather(),
        plain(),
    ];
    debug_assert_eq!(layers.len(), layer::COUNT as usize);
    layers
}

/// Palette anchors from the art direction, as 0..1 sRGB.
mod pal {
    pub const SOOT: [f32; 3] = [0.078, 0.075, 0.059];
    pub const UMBER: [f32; 3] = [0.227, 0.184, 0.141];
    pub const BARK: [f32; 3] = [0.357, 0.271, 0.188];
    pub const OCHRE: [f32; 3] = [0.541, 0.455, 0.282];
    pub const OLIVE: [f32; 3] = [0.361, 0.353, 0.220];
    pub const MOSS: [f32; 3] = [0.247, 0.290, 0.173];
    pub const SLATE: [f32; 3] = [0.298, 0.310, 0.290];
    pub const ASH: [f32; 3] = [0.545, 0.541, 0.494];
    pub const BONE: [f32; 3] = [0.761, 0.710, 0.573];
}

use pal::{ASH, BARK, BONE, MOSS, OCHRE, OLIVE, SLATE, SOOT, UMBER};

// ---------------------------------------------------------------------------
// Noise and colour helpers.

/// Integer hash: cheap, deterministic, good enough for texture noise.
fn hash(x: u32, y: u32, seed: u32) -> u32 {
    let mut h =
        x.wrapping_mul(0x8da6_b343) ^ y.wrapping_mul(0xd816_3841) ^ seed.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^ (h >> 15)
}

/// Random value in 0..1 for an integer cell.
fn rand(x: u32, y: u32, seed: u32) -> f32 {
    (hash(x, y, seed) & 0xffff) as f32 / 65535.0
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Hermite ease from 0 at `e0` to 1 at `e1`, clamped.
fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Quintic fade: smooth value noise without creases along the lattice.
fn fade(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// Smooth value noise in 0..1 at pixel position (`x`, `y`), with `fx` by
/// `fy` lattice cells across the texture, so it tiles every [`SIZE`] pixels
/// in both directions. Unequal counts stretch it: few cells along one axis
/// and many along the other give streaks, grain or folds.
fn noise2(x: f32, y: f32, fx: u32, fy: u32, seed: u32) -> f32 {
    let gx = x * fx as f32 / S;
    let gy = y * fy as f32 / S;
    let (x0, y0) = (gx.floor(), gy.floor());
    let (tx, ty) = (fade(gx - x0), fade(gy - y0));
    let xi = (x0 as i32).rem_euclid(fx as i32) as u32;
    let yi = (y0 as i32).rem_euclid(fy as i32) as u32;
    let (x1, y1) = ((xi + 1) % fx, (yi + 1) % fy);
    let top = lerp(rand(xi, yi, seed), rand(x1, yi, seed), tx);
    let bottom = lerp(rand(xi, y1, seed), rand(x1, y1, seed), tx);
    lerp(top, bottom, ty)
}

/// [`noise2`] with square cells.
fn noise(x: f32, y: f32, f: u32, seed: u32) -> f32 {
    noise2(x, y, f, f, seed)
}

/// Fractal noise in 0..1 (mean 0.5): `octaves` layers of [`noise2`], each
/// with twice the cells and half the weight of the last. Each octave is
/// shifted so their lattices do not line up.
fn fbm2(x: f32, y: f32, fx: u32, fy: u32, octaves: u32, seed: u32) -> f32 {
    let (mut sum, mut amp, mut total) = (0.0, 1.0, 0.0);
    for o in 0..octaves {
        let s = hash(seed, o, 0x5eed);
        let (ox, oy) = (rand(o, 1, s) * S, rand(o, 2, s) * S);
        sum += amp * noise2(x + ox, y + oy, fx << o, fy << o, s);
        total += amp;
        amp *= 0.5;
    }
    sum / total
}

/// [`fbm2`] with square cells.
fn fbm(x: f32, y: f32, f: u32, octaves: u32, seed: u32) -> f32 {
    fbm2(x, y, f, f, octaves, seed)
}

/// (`x`, `y`) pushed about by up to `amp` / 2 pixels of slow noise, so
/// shapes thresholded out of value noise come out organic rather than
/// squarish.
fn warp(x: f32, y: f32, amp: f32, seed: u32) -> (f32, f32) {
    (
        x + amp * (fbm(x, y, 4, 2, seed) - 0.5),
        y + amp * (fbm(x, y, 4, 2, seed.wrapping_add(1)) - 0.5),
    )
}

/// Linear blend of two colours.
fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// A colour scaled by `k`.
fn scale(c: [f32; 3], k: f32) -> [f32; 3] {
    [c[0] * k, c[1] * k, c[2] * k]
}

/// An sRGB colour as an opaque pixel, clamped.
fn pixel(c: [f32; 3]) -> [u8; 4] {
    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    [q(c[0]), q(c[1]), q(c[2]), 255]
}

/// Signed offset from `from` to `to` the short way round the tiling period.
fn wrap_delta(to: f32, from: f32) -> f32 {
    (to - from + S * 0.5).rem_euclid(S) - S * 0.5
}

// ---------------------------------------------------------------------------
// Block layouts.

/// One course of blocks: a horizontal band cut into blocks of varied width.
struct Course {
    top: f32,
    height: f32,
    /// How far the course is slid sideways, so joints stagger.
    shift: f32,
    /// Where each block starts, from 0 up, before the shift.
    cuts: Vec<f32>,
}

/// Courses of blocks that tile in both directions: rows of differing height,
/// each cut into a few blocks of differing width and slid so that vertical
/// joints do not line up with the course above.
struct Courses {
    rows: Vec<Course>,
}

/// Where a point falls in a [`Courses`] layout.
struct Cell {
    /// Stable per-block number for per-block variation.
    id: u32,
    /// Distances to the block's left, right, top and bottom edges.
    dl: f32,
    dr: f32,
    dt: f32,
    db: f32,
    /// The block's width.
    w: f32,
}

impl Cell {
    /// Distance in from the block's edge, with its corners rounded off by
    /// `r` pixels like a worn, hand-cut stone.
    fn inner(&self, r: f32) -> f32 {
        let dx = self.dl.min(self.dr);
        let dy = self.dt.min(self.db);
        if dx < r && dy < r {
            r - (r - dx).hypot(r - dy)
        } else {
            dx.min(dy)
        }
    }
}

impl Courses {
    /// `rows` courses whose heights vary by up to `row_jitter` (as a
    /// fraction), each with `blocks.0..=blocks.1` blocks whose widths vary
    /// by up to `block_jitter`.
    fn new(rows: u32, row_jitter: f32, blocks: (u32, u32), block_jitter: f32, seed: u32) -> Self {
        let weights: Vec<f32> = (0..rows)
            .map(|r| 1.0 + row_jitter * (2.0 * rand(r, 0, seed) - 1.0))
            .collect();
        let total: f32 = weights.iter().sum();
        let mut out: Vec<Course> = Vec::new();
        let mut top = 0.0;
        for (r, weight) in (0..rows).zip(weights) {
            let height = weight / total * S;
            let n = blocks.0 + hash(r, 1, seed) % (blocks.1 - blocks.0 + 1);
            let widths: Vec<f32> = (0..n)
                .map(|b| 1.0 + block_jitter * (2.0 * rand(r, b + 2, seed) - 1.0))
                .collect();
            let sum: f32 = widths.iter().sum();
            let mut cuts = Vec::with_capacity(n as usize);
            let mut at = 0.0;
            for w in widths {
                cuts.push(at);
                at += w / sum * S;
            }
            // Try a few slides and keep the one whose joints sit furthest
            // from those of the neighbouring courses (above, and for the last
            // course the first one too, which it meets across the wrap).
            let neighbours: Vec<&Course> = out
                .last()
                .into_iter()
                .chain(if r + 1 == rows && r > 1 {
                    out.first()
                } else {
                    None
                })
                .collect();
            let clearance = |shift: f32| {
                let mut best = S;
                for n in &neighbours {
                    for &a in &cuts {
                        for &b in &n.cuts {
                            best = best.min(wrap_delta(a + shift, b + n.shift).abs());
                        }
                    }
                }
                best
            };
            let shift = (0..8)
                .map(|c| rand(r, 100 + c, seed) * S)
                .max_by(|a, b| clearance(*a).total_cmp(&clearance(*b)))
                .unwrap_or(0.0);
            out.push(Course {
                top,
                height,
                shift,
                cuts,
            });
            top += height;
        }
        Self { rows: out }
    }

    /// The block under pixel position (`x`, `y`), wrapping both ways.
    fn locate(&self, x: f32, y: f32) -> Cell {
        let y = y.rem_euclid(S);
        let r = self.rows.iter().rposition(|c| c.top <= y).unwrap_or(0);
        let row = &self.rows[r];
        let ly = y - row.top;
        let lx = (x - row.shift).rem_euclid(S);
        let b = row.cuts.iter().rposition(|&c| c <= lx).unwrap_or(0);
        let start = row.cuts[b];
        let end = row.cuts.get(b + 1).copied().unwrap_or(S);
        Cell {
            id: hash(r as u32, b as u32, 0xb10c),
            dl: lx - start,
            dr: end - lx,
            dt: ly,
            db: (row.height - ly).max(0.0),
            w: end - start,
        }
    }
}

// ---------------------------------------------------------------------------
// World surfaces.

/// Big, irregular hand-cut stone blocks in courses of differing height:
/// slate-to-ash grey with a slight drift of ochre and olive, separated by
/// narrow shadowed seams, with lit top edges and blotchy damp and moss
/// gathering low down. The colour stays cool: the torches bring the warmth.
pub fn stone_wall() -> Image {
    let courses = Courses::new(4, 0.4, (2, 3), 0.45, 1);
    Image::from_fn(SIZE, SIZE, |px, py| {
        let (x, y) = (px as f32, py as f32);
        // Hand-cut joints wander a little rather than running ruler-straight.
        let wx = x + 8.0 * (noise(x, y, 4, 2) - 0.5) + 3.0 * (noise(x, y, 16, 14) - 0.5);
        let wy = y + 5.0 * (noise(x, y, 4, 3) - 0.5) + 2.0 * (noise(x, y, 16, 15) - 0.5);
        let cell = courses.locate(wx, wy);
        // Chipped arrises bite a little, unevenly, into each block's edge.
        let chip = smoothstep(0.5, 0.8, fbm(x, y, 16, 2, 4));
        let inner = cell.inner(1.5) - chip;
        let joint = 1.0 - smoothstep(-0.2, 1.1, inner);

        // Colour: each block its own shade of slate-to-ash, with slight slow
        // drifts of ochre and olive across the whole wall.
        let tone = rand(cell.id, 0, 5);
        let drift = fbm(x, y, 2, 2, 6) - 0.5;
        let mut col = mix(SLATE, ASH, 0.15 + 0.35 * tone + 0.45 * drift);
        col = mix(col, OCHRE, 0.14 * smoothstep(0.5, 0.72, fbm(x, y, 2, 3, 7)));
        col = mix(col, OLIVE, 0.2 * smoothstep(0.5, 0.72, fbm(x, y, 4, 3, 8)));

        // Painted relief: a lumpy, blotchily weathered face with a few soft
        // pits, a lit top edge and shaded underside, and a little shadow
        // gathering along the seams.
        let mut k = 0.72 + 0.4 * fbm(wx, wy, 8, 4, 9);
        k *= 0.9 + 0.2 * fbm(wx, wy, 4, 3, 16);
        k *= 1.0 - 0.15 * smoothstep(0.6, 0.74, fbm(x, y, 8, 3, 10));
        let bevel = |d: f32| 1.0 - smoothstep(0.5, 5.0, d - chip);
        k += 0.12 * bevel(cell.dt) + 0.05 * bevel(cell.dl)
            - 0.14 * bevel(cell.db)
            - 0.06 * bevel(cell.dr);
        k *= 0.85 + 0.15 * smoothstep(0.0, 5.0, inner);

        // Damp creeps up from below in blotches; moss takes hold where it is
        // wettest. Kept moderate: the texture also repeats up the upper part
        // of the wall.
        let low = smoothstep(0.55, 1.0, y / S);
        let blotch = smoothstep(0.45, 0.7, fbm(x, y, 4, 3, 11));
        let damp = 0.7 * low * (0.3 + 0.7 * blotch);
        k *= 1.0 - 0.25 * damp;
        let moss = damp * smoothstep(0.45, 0.65, fbm(x, y, 8, 3, 12));
        col = mix(col, MOSS, 0.45 * moss);

        // The seam: the same stone in shadow, a little browner, not black.
        let face = scale(col, k);
        let seam = scale(
            mix(col, UMBER, 0.35),
            0.55 * (0.9 + 0.2 * fbm(x, y, 8, 2, 13)),
        );
        pixel(mix(face, seam, joint))
    })
}

/// Big, worn, irregular flagstones of dark slate with grime in the hollows,
/// slightly rounded worn edges and narrow grimy seams. A little darker than
/// the walls.
pub fn flagstone_floor() -> Image {
    let slabs = Courses::new(3, 0.35, (2, 3), 0.4, 21);
    Image::from_fn(SIZE, SIZE, |px, py| {
        let (x, y) = (px as f32, py as f32);
        let wx = x + 9.0 * (noise(x, y, 4, 22) - 0.5) + 3.0 * (noise(x, y, 16, 36) - 0.5);
        let wy = y + 9.0 * (noise(x, y, 4, 23) - 0.5) + 3.0 * (noise(x, y, 16, 37) - 0.5);
        let cell = slabs.locate(wx, wy);
        let chip = smoothstep(0.5, 0.8, fbm(x, y, 16, 2, 24));
        let inner = cell.inner(2.0) - chip;
        let joint = 1.0 - smoothstep(-0.2, 1.3, inner);

        let tone = rand(cell.id, 0, 25);
        let drift = fbm(x, y, 2, 2, 26) - 0.5;
        let mut col = mix(SLATE, ASH, 0.08 + 0.3 * tone + 0.4 * drift);
        col = mix(col, OCHRE, 0.1 * smoothstep(0.5, 0.72, fbm(x, y, 2, 3, 27)));

        // Grime settles in the hollows; feet polish the rest.
        let relief = fbm(wx, wy, 8, 4, 28);
        let grime = smoothstep(0.5, 0.75, fbm(x, y, 4, 4, 29));
        col = mix(col, mix(scale(SLATE, 0.6), UMBER, 0.5), 0.45 * grime);
        let mut k = (0.62 + 0.4 * relief) * (1.0 - 0.15 * grime);
        // Worn, rounded edges catch a little light before dropping into the
        // seam.
        k += 0.08 * (1.0 - smoothstep(1.0, 6.0, inner)) * noise(x, y, 8, 30);
        k *= 0.85 + 0.15 * smoothstep(0.0, 5.0, inner);

        // Faint old cracks wandering across some slabs.
        let field = fbm(x + 12.0 * (noise(x, y, 4, 31) - 0.5), y, 2, 3, 32);
        let crack = (1.0 - smoothstep(0.004, 0.016, (field - 0.5).abs()))
            * smoothstep(0.5, 0.62, noise(x, y, 4, 33))
            * if rand(cell.id, 1, 34) > 0.5 { 1.0 } else { 0.0 };
        k *= 1.0 - 0.25 * crack;

        let face = scale(col, k);
        let seam = scale(
            mix(col, UMBER, 0.4),
            0.5 * (0.9 + 0.2 * fbm(x, y, 8, 2, 35)),
        );
        pixel(mix(face, seam, joint))
    })
}

/// Dark, rough, layered rock, low in contrast so it recedes.
pub fn ceiling() -> Image {
    Image::from_fn(SIZE, SIZE, |px, py| {
        let (x, y) = (px as f32, py as f32);
        let rock = fbm(x, y, 4, 5, 41);
        // Layered, broken strata: ridged noise stretched sideways, only
        // faintly marked.
        let strata = 1.0 - (2.0 * fbm2(x, y, 2, 6, 3, 42) - 1.0).abs();
        let breaks = smoothstep(0.82, 0.95, strata);
        let mut col = mix(SLATE, UMBER, 0.35 + 0.3 * (fbm(x, y, 2, 2, 43) - 0.5));
        col = mix(col, OLIVE, 0.1 * smoothstep(0.5, 0.7, fbm(x, y, 4, 2, 44)));
        let k = (0.68 + 0.3 * rock + 0.04 * (strata - 0.5)) * (1.0 - 0.07 * breaks);
        pixel(scale(col, k))
    })
}

/// Weathered timber. `a` runs along the grain and `b` across it (both in
/// pixels, both tiling); `lo` and `hi` are the distances to the plank's two
/// long edges, and `id` picks this plank's own grain and shade.
fn timber(a: f32, b: f32, lo: f32, hi: f32, id: u32, seed: u32) -> [f32; 3] {
    let s = hash(id, seed, 0x7140);
    // Fibres wander: bend the across coordinate with slow noise.
    let bend = b + 10.0 * (fbm2(b, a, 2, 3, 2, s) - 0.5);
    let grain = fbm2(bend, a, 20, 2, 2, s.wrapping_add(1));
    let figure = 0.5 + 0.5 * (bend * TAU * 6.0 / S).sin();
    let tone = rand(id, 3, seed);
    let mut col = mix(UMBER, BARK, 0.55 + 0.5 * tone);
    col = mix(
        col,
        OCHRE,
        0.3 * smoothstep(0.5, 0.75, fbm2(b, a, 2, 2, 2, s.wrapping_add(2))),
    );
    // Exposed wood greys as it weathers.
    let weather = smoothstep(0.5, 0.75, fbm2(b, a, 4, 2, 3, s.wrapping_add(3)));
    col = mix(col, scale(ASH, 0.8), 0.3 * weather);
    let mut k = 0.88 + 0.6 * (grain - 0.5) + 0.08 * figure;
    // Splits running with the grain.
    k *= 1.0 - 0.4 * smoothstep(0.8, 0.9, noise2(b, a, 40, 3, s.wrapping_add(4)));
    // A knot in some planks, the grain darkening round it.
    if rand(id, 5, seed) > 0.45 {
        let da = wrap_delta(a, rand(id, 4, seed) * S);
        let db = (lo - hi) * 0.5 - 3.0 * (rand(id, 6, seed) - 0.5);
        let r = ((da / 6.0).powi(2) + (db / 3.0).powi(2)).sqrt();
        k *= 1.0 - 0.45 * (1.0 - smoothstep(0.5, 1.0, r));
        col = mix(col, UMBER, 0.5 * (1.0 - smoothstep(1.0, 2.5, r)));
    }
    // Worn, rounded plank edges: a light lip on one side, shade on the
    // other, and a dark gap between planks.
    k += 0.1 * (1.0 - smoothstep(1.5, 5.0, lo)) - 0.12 * (1.0 - smoothstep(1.5, 6.0, hi));
    let gap = 1.0 - smoothstep(0.6, 2.2, lo.min(hi));
    mix(scale(col, k), SOOT, 0.9 * gap)
}

/// Heavy weathered vertical planks held by two dull iron bands with rivets:
/// doors, jambs and lintels.
pub fn wooden_door() -> Image {
    const BANDS: [f32; 2] = [28.0, 96.0];
    const HALF: f32 = 8.0;
    const RIVET: f32 = 3.5;
    let planks = Courses::new(1, 0.0, (5, 5), 0.3, 51);
    // Light falling from the upper left, for the rivet heads.
    let light = {
        let l = [-0.45f32, -0.6, 0.66];
        let n = (l[0] * l[0] + l[1] * l[1] + l[2] * l[2]).sqrt();
        [l[0] / n, l[1] / n, l[2] / n]
    };
    Image::from_fn(SIZE, SIZE, |px, py| {
        let (x, y) = (px as f32, py as f32);
        let cell = planks.locate(x, y);
        let mut c = timber(y, x, cell.dl, cell.dr, cell.id, 52);

        let dy = BANDS
            .iter()
            .map(|&b| y - b)
            .min_by(|a, b| a.abs().total_cmp(&b.abs()))
            .unwrap_or(S);
        // The band's shadow on the wood just beneath it.
        let below = dy - HALF;
        if below > 0.0 {
            c = scale(c, 1.0 - 0.45 * (1.0 - smoothstep(0.0, 5.0, below)));
        }
        let ragged = 0.8 * (noise(x, y, 16, 53) - 0.5);
        let band = 1.0 - smoothstep(HALF - 1.0, HALF + 0.5, dy.abs() + ragged);
        if band > 0.0 {
            let rust = smoothstep(0.5, 0.72, fbm(x, y, 8, 3, 54));
            let iron = mix([0.25, 0.25, 0.26], [0.36, 0.22, 0.13], 0.6 * rust);
            let t = dy + HALF; // 0 at the band's top edge
            let mut k = 0.85 + 0.3 * fbm(x, y, 16, 2, 55);
            k += 0.35 * (1.0 - smoothstep(0.0, 3.0, t))
                - 0.35 * smoothstep(2.0 * HALF - 3.0, 2.0 * HALF, t);
            // A domed rivet across the middle of each plank.
            let rx = (cell.dl - cell.w * 0.5) / RIVET;
            let ry = dy / RIVET;
            let r = rx.hypot(ry);
            let head = 1.0 - smoothstep(0.8, 1.05, r);
            if head > 0.0 {
                let h = (1.0 - r * r).max(0.0).sqrt();
                let lit = (rx * light[0] + ry * light[1] + h * light[2]).max(0.0);
                k = lerp(k, 0.45 + 0.9 * lit, head);
            }
            k *= 1.0 - 0.3 * (1.0 - smoothstep(1.0, 1.5, r)) * (1.0 - head);
            c = mix(c, scale(iron, k), band);
        }
        pixel(c)
    })
}

/// Steps descending into darkness inside a pale stone kerb, so the stairs
/// read clearly against the ordinary floor.
pub fn stairs_down() -> Image {
    const KERB: f32 = 12.0;
    const STEPS: [f32; 5] = [1.15, 0.82, 0.58, 0.38, 0.22];
    let well = S - 2.0 * KERB;
    let step = well / STEPS.len() as f32;
    Image::from_fn(SIZE, SIZE, |px, py| {
        let (x, y) = (px as f32 + 0.5, py as f32 + 0.5);
        let rough = fbm(x, y, 8, 4, 61);
        let col = mix(SLATE, ASH, 0.7 + 0.6 * (fbm(x, y, 2, 2, 62) - 0.5));
        let col = mix(col, OCHRE, 0.25 * smoothstep(0.5, 0.7, fbm(x, y, 4, 2, 63)));
        let edge = x.min(y).min(S - x).min(S - y);

        // The kerb: worn pale stone with a rounded lip at the drop.
        let lip = smoothstep(KERB - 5.0, KERB - 1.0, edge);
        let kerb = (1.15 + 0.35 * (rough - 0.5)) * (1.0 + 0.15 * lip);

        // The well: each step darker the further down it is, with a lit
        // nosing and the next step's riser in shadow below it, and the side
        // walls of the well shading in.
        let ly = (y - KERB).clamp(0.0, well - 0.01);
        let depth = ((ly / step) as usize).min(STEPS.len() - 1);
        let in_step = ly - depth as f32 * step;
        let mut k = STEPS[depth] * (0.85 + 0.3 * rough);
        k *= 1.0 + 0.35 * (1.0 - smoothstep(0.0, 3.5, in_step));
        k *= 1.0 - 0.5 * smoothstep(step - 7.0, step, in_step);
        let side = (x - KERB).min(S - KERB - x);
        k *= 0.6 + 0.4 * smoothstep(0.0, 12.0, side);

        let inside = smoothstep(KERB - 1.0, KERB + 1.0, edge);
        let joint = 1.0 - smoothstep(0.5, 2.5, (edge - KERB).abs());
        let k = lerp(kerb, k, inside) * (1.0 - 0.6 * joint);
        pixel(scale(col, k))
    })
}

// ---------------------------------------------------------------------------
// Model materials. Models project these at a fixed texel density, so all of
// them tile; V runs down each face.

/// Old bone: tan with ochre and brown stains, fibres running along it, soft
/// pores and the odd faint hairline crack. Never white.
pub fn bone() -> Image {
    Image::from_fn(SIZE, SIZE, |px, py| {
        let (x, y) = (px as f32, py as f32);
        let (wx, wy) = warp(x, y, 10.0, 70);
        let stain = fbm(wx, wy, 4, 4, 71);
        let mut col = mix(BONE, OCHRE, 0.1 + 0.7 * smoothstep(0.42, 0.75, stain));
        let dirt = smoothstep(0.58, 0.8, fbm(wx, wy, 4, 4, 72));
        col = mix(col, BARK, 0.4 * dirt);
        let fibres = fbm2(x, y, 16, 2, 3, 73);
        let mut k = 0.86 + 0.18 * fibres;
        k *= 1.0 - 0.1 * smoothstep(0.6, 0.75, fbm(x, y, 16, 3, 74));
        // Hairline cracks: faint, soft contour lines of a warped noise, in
        // places.
        let field = fbm(wx, y, 4, 3, 76);
        let crack = (1.0 - smoothstep(0.006, 0.03, (field - 0.5).abs()))
            * smoothstep(0.5, 0.62, noise(x, y, 4, 77));
        k *= 1.0 - 0.2 * crack;
        pixel(scale(col, k))
    })
}

/// Pale, near-neutral skin, mottled and bruised, with faint veins and old
/// stains. Near grey so each creature's tint decides its colour; the
/// mottling is fine enough that thin limbs come out mottled, not banded.
pub fn flesh() -> Image {
    const SKIN: [f32; 3] = [0.66, 0.655, 0.625];
    const BRUISE: [f32; 3] = [0.50, 0.47, 0.49];
    const SALLOW: [f32; 3] = [0.65, 0.62, 0.54];
    const VEIN: [f32; 3] = [0.44, 0.45, 0.51];
    const STAIN: [f32; 3] = [0.40, 0.31, 0.29];
    Image::from_fn(SIZE, SIZE, |px, py| {
        let (x, y) = (px as f32, py as f32);
        let (wx, wy) = warp(x, y, 8.0, 80);
        let mut col = mix(
            SKIN,
            BRUISE,
            0.7 * smoothstep(0.5, 0.72, fbm(wx, wy, 8, 3, 81)),
        );
        col = mix(
            col,
            SALLOW,
            0.5 * smoothstep(0.5, 0.72, fbm(wx, wy, 4, 2, 82)),
        );
        let k = 0.9 + 0.18 * fbm(x, y, 16, 2, 83);
        // Veins: faint, soft contour lines of a warped noise.
        let (vx, vy) = warp(x, y, 14.0, 84);
        let field = fbm(vx, vy, 4, 2, 86);
        let vein = 1.0 - smoothstep(0.008, 0.03, (field - 0.5).abs());
        col = mix(col, VEIN, 0.3 * vein);
        // Old stains and sores.
        col = mix(
            col,
            STAIN,
            0.4 * smoothstep(0.66, 0.8, fbm(wx, wy, 8, 4, 87)),
        );
        pixel(scale(col, k))
    })
}

/// Dark, dull hammered slate-grey iron: soft dents, pitting, worn patches
/// and rust in scattered patches over a minority of the surface. No
/// direction to it, so it never bands.
pub fn iron() -> Image {
    const METAL: [f32; 3] = [0.29, 0.30, 0.31];
    const RUST: [f32; 3] = [0.34, 0.24, 0.17];
    Image::from_fn(SIZE, SIZE, |px, py| {
        let (x, y) = (px as f32, py as f32);
        let (wx, wy) = warp(x, y, 12.0, 90);
        let mut col = mix(METAL, SLATE, 0.6 * fbm(x, y, 2, 2, 91));
        let rust = smoothstep(0.6, 0.74, fbm(wx, wy, 4, 4, 92));
        col = mix(col, RUST, 0.7 * rust);
        col = mix(
            col,
            UMBER,
            0.4 * rust * smoothstep(0.55, 0.7, fbm(wx, wy, 8, 3, 93)),
        );
        // Hammer dents: soft light and dark patches.
        let mut k = 0.92 + 0.5 * (fbm(x, y, 8, 2, 94) - 0.5);
        // Pitting.
        k *= 1.0 - 0.18 * smoothstep(0.62, 0.76, fbm(wx, wy, 16, 3, 95));
        // Worn, slightly brighter patches where nothing has rusted.
        k += 0.08 * smoothstep(0.6, 0.75, fbm(x, y, 8, 3, 96)) * (1.0 - rust);
        pixel(scale(col, k))
    })
}

/// Coarse woven cloth with soft hanging folds, uneven threads, threadbare
/// patches and stains. Near grey so a tint sets its colour.
pub fn cloth() -> Image {
    const WEAVE: [f32; 3] = [0.62, 0.60, 0.58];
    const STAIN: [f32; 3] = [0.50, 0.47, 0.43];
    Image::from_fn(SIZE, SIZE, |px, py| {
        let (x, y) = (px as f32, py as f32);
        // Folds hang down: noise that changes slowly along V.
        let fold = fbm2(x, y, 6, 1, 3, 101);
        let mut k = 0.56 + 0.66 * fold;
        // Coarse basket weave and slubbed threads.
        let weave = (x * TAU / 4.0).cos() * (y * TAU / 4.0).cos();
        k *= 1.0 + 0.05 * weave;
        k *= 0.96 + 0.08 * noise2(x, y, 2, 48, 102);
        k *= 0.96 + 0.08 * noise2(x, y, 48, 2, 103);
        // Threadbare patches and stains.
        k += 0.08 * smoothstep(0.62, 0.8, fbm(x, y, 8, 3, 104));
        let stain = smoothstep(0.6, 0.78, fbm(x, y, 4, 3, 105));
        let col = mix(WEAVE, STAIN, 0.6 * stain);
        pixel(scale(col, k))
    })
}

/// Horizontal weathered planks with grain, splits, knots and dark seams.
pub fn wood() -> Image {
    let planks = Courses::new(1, 0.0, (4, 4), 0.3, 111);
    Image::from_fn(SIZE, SIZE, |px, py| {
        let (x, y) = (px as f32, py as f32);
        // Planks stacked down the texture, grain running along U.
        let cell = planks.locate(y, x);
        pixel(timber(x, y, cell.dl, cell.dr, cell.id, 112))
    })
}

/// Grey steel with a soft sheen, the faintest brushing along U and patches
/// of dull grey tarnish; no mirror highlights and no banding, since dark
/// tints (the Lord's plate) make any stripes stand out.
pub fn steel() -> Image {
    const STEEL: [f32; 3] = [0.585, 0.595, 0.615];
    const TARNISH: [f32; 3] = [0.46, 0.46, 0.45];
    Image::from_fn(SIZE, SIZE, |px, py| {
        let (x, y) = (px as f32, py as f32);
        let brushed = fbm2(x, y, 2, 16, 2, 121);
        let sheen = fbm(x, y, 2, 2, 122);
        let mut k = (0.97 + 0.06 * brushed) * (0.86 + 0.28 * sheen);
        k *= 1.0 - 0.08 * smoothstep(0.6, 0.75, fbm(x, y, 8, 3, 123));
        let (wx, wy) = warp(x, y, 10.0, 125);
        let tarnish = smoothstep(0.6, 0.78, fbm(wx, wy, 4, 3, 124));
        pixel(scale(mix(STEEL, TARNISH, 0.5 * tarnish), k))
    })
}

/// Dark worn hide with a pebbled grain, creases, lighter scuffs and a faint
/// diagonal wrap: reads as binding on a grip and as worn hide on anything
/// bigger.
pub fn leather() -> Image {
    Image::from_fn(SIZE, SIZE, |px, py| {
        let (x, y) = (px as f32, py as f32);
        let mut col = mix(UMBER, BARK, 0.3 + 0.6 * fbm(x, y, 4, 3, 131));
        let mut k = 0.9 + 0.14 * fbm(x, y, 24, 2, 132);
        // Creases: soft contour lines.
        let (cx, cy) = warp(x, y, 10.0, 133);
        let field = fbm(cx, cy, 4, 2, 134);
        k *= 1.0 - 0.18 * (1.0 - smoothstep(0.008, 0.03, (field - 0.5).abs()));
        // Scuffs where the surface has worn pale.
        let scuff = smoothstep(0.62, 0.8, fbm(x, y, 8, 3, 135));
        col = mix(col, scale(OCHRE, 0.75), 0.35 * scuff);
        // The wrap: a soft groove every 16 px along the diagonal.
        let t = (x + y).rem_euclid(16.0);
        k *= 1.0 - 0.25 * (1.0 - smoothstep(0.0, 2.5, t.min(16.0 - t)));
        pixel(scale(col, k))
    })
}

/// Near-white with the faintest smooth variation: for parts that are all
/// tint.
pub fn plain() -> Image {
    Image::from_fn(SIZE, SIZE, |px, py| {
        let (x, y) = (px as f32, py as f32);
        let k = 0.94 + 0.06 * fbm(x, y, 4, 2, 141);
        pixel([k, k, k])
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mean_luma(img: &Image) -> f32 {
        let sum: f32 = img
            .pixels
            .iter()
            .map(|p| 0.299 * f32::from(p[0]) + 0.587 * f32::from(p[1]) + 0.114 * f32::from(p[2]))
            .sum();
        sum / img.pixels.len() as f32
    }

    /// Every layer constant with the generator that must sit at its index.
    fn generators() -> Vec<(u32, fn() -> Image)> {
        vec![
            (layer::WALL, stone_wall),
            (layer::FLOOR, flagstone_floor),
            (layer::CEILING, ceiling),
            (layer::DOOR, wooden_door),
            (layer::STAIRS, stairs_down),
            (layer::BONE, bone),
            (layer::FLESH, flesh),
            (layer::IRON, iron),
            (layer::CLOTH, cloth),
            (layer::WOOD, wood),
            (layer::STEEL, steel),
            (layer::LEATHER, leather),
            (layer::PLAIN, plain),
        ]
    }

    #[test]
    fn all_layers_same_size_and_in_layer_order() {
        let layers = all();
        let gens = generators();
        assert_eq!(layers.len(), layer::COUNT as usize);
        assert_eq!(gens.len(), layer::COUNT as usize);
        assert!(layers.iter().all(|l| l.width == SIZE && l.height == SIZE));
        assert!(
            layers
                .iter()
                .all(|l| l.pixels.len() == (SIZE * SIZE) as usize)
        );
        for (i, (index, generate)) in gens.into_iter().enumerate() {
            // The constants count up from 0 with no gaps, and each layer is
            // the image its constant names.
            assert_eq!(index, i as u32);
            assert_eq!(layers[index as usize], generate());
        }
        // The original five layers never move.
        assert_eq!(
            [
                layer::WALL,
                layer::FLOOR,
                layer::CEILING,
                layer::DOOR,
                layer::STAIRS
            ],
            [0, 1, 2, 3, 4]
        );
    }

    #[test]
    fn deterministic() {
        assert_eq!(all(), all());
    }

    #[test]
    fn model_materials_are_distinguishable() {
        // Bone is the brightest material, steel is bright, iron is dark.
        let bone = mean_luma(&bone());
        let iron = mean_luma(&iron());
        let steel = mean_luma(&steel());
        assert!(bone > iron + 40.0, "bone {bone} vs iron {iron}");
        assert!(steel > iron + 30.0, "steel {steel} vs iron {iron}");
        // Every layer has some texture to it: not one flat colour.
        for img in all() {
            let first = img.pixels[0];
            assert!(img.pixels.iter().any(|p| *p != first));
        }
    }

    #[test]
    fn surfaces_are_distinguishable_by_brightness() {
        let wall = mean_luma(&stone_wall());
        let ceiling = mean_luma(&ceiling());
        assert!(ceiling < wall, "ceiling should be darker than walls");
        let floor = mean_luma(&flagstone_floor());
        let stairs = mean_luma(&stairs_down());
        assert!(
            (floor - stairs).abs() > 5.0,
            "stairs must not look like floor"
        );
    }

    /// Mean colour difference between two pixels, per channel.
    fn diff(a: [u8; 4], b: [u8; 4]) -> f32 {
        (0..3)
            .map(|c| (f32::from(a[c]) - f32::from(b[c])).abs())
            .sum::<f32>()
            / 3.0
    }

    #[test]
    fn noise_and_layouts_repeat_every_texture() {
        // The building blocks are exactly periodic in SIZE both ways.
        let courses = Courses::new(4, 0.4, (2, 3), 0.45, 1);
        for i in 0..200u32 {
            let x = rand(i, 0, 900) * S;
            let y = rand(i, 1, 900) * S;
            for (dx, dy) in [(S, 0.0), (0.0, S), (-S, S)] {
                let close = |a: f32, b: f32| (a - b).abs() < 1e-3;
                assert!(close(
                    noise2(x, y, 5, 3, 7),
                    noise2(x + dx, y + dy, 5, 3, 7)
                ));
                assert!(close(fbm(x, y, 4, 4, 8), fbm(x + dx, y + dy, 4, 4, 8)));
                let (a, b) = (courses.locate(x, y), courses.locate(x + dx, y + dy));
                assert_eq!(a.id, b.id);
                assert!(close(a.inner(5.0), b.inner(5.0)));
            }
        }
    }

    #[test]
    fn tiling_layers_wrap_without_seams() {
        // Walls and floors repeat every tile and models project every
        // material at a fixed density, so each layer's wrap-around (last
        // column against first, last row against first) must look like any
        // other step between neighbouring columns or rows inside it: about
        // as harsh as the harshest of them at most (a joint or plank edge
        // can legitimately fall on the wrap), and on layers without joints,
        // an ordinary step. The stairs are one tile on their own and need not
        // tile.
        let jointed = [layer::WALL, layer::FLOOR, layer::DOOR, layer::WOOD];
        let n = SIZE;
        // Mean difference between column (or row) `a` and `b`.
        let step = |img: &Image, a: u32, b: u32, columns: bool| {
            (0..n)
                .map(|i| {
                    if columns {
                        diff(img.get(a, i), img.get(b, i))
                    } else {
                        diff(img.get(i, a), img.get(i, b))
                    }
                })
                .sum::<f32>()
                / n as f32
        };
        for (index, generate) in generators() {
            if index == layer::STAIRS {
                continue;
            }
            let img = generate();
            for columns in [true, false] {
                let inside: Vec<f32> = (0..n - 1).map(|a| step(&img, a, a + 1, columns)).collect();
                let harshest = inside.iter().copied().fold(0.0, f32::max);
                let mean = inside.iter().sum::<f32>() / inside.len() as f32;
                let seam = step(&img, n - 1, 0, columns);
                assert!(
                    seam <= 1.3 * harshest + 1.0,
                    "layer {index}: seam {seam} harsher than anything inside ({harshest})"
                );
                assert!(
                    jointed.contains(&index) || seam <= 1.6 * mean + 1.0,
                    "layer {index}: seam {seam} vs a typical step of {mean}"
                );
            }
        }
    }
}
