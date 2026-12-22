//! The dungeon's own surfaces: walls, floor, ceiling, doors and stairs.
//!
//! Each is painted the way the period's artists worked over photographs: a
//! height field first (stones and the joints between them, chipped arrises,
//! tool marks, pits, cracks, grain down to a pixel), lit by a painted light
//! from the upper left so that every edge and pore carries its own highlight
//! and shadow, with the hollows darkened; then colour, stone by stone or
//! plank by plank, with slow stains over the top.
//!
//! Walls and floors come in variants that the floor's mesh picks per tile so
//! the repeat breaks up. The variants of a surface share their courses and
//! the stone that straddles each side edge, and their large stains fade to a
//! shared field near those edges, so any variant meets any other (and
//! itself) without a seam.

use super::*;

/// The painted light, in texture space (x right, y down, z out of the
/// surface): from the upper left and in front. Unit length.
pub(super) const LIGHT: [f32; 3] = [-0.42, -0.56, 0.714];

/// Step for the height field's slope: one pixel.
pub(super) const D: f32 = UNIT;

/// How the painted light falls on a height field (heights in texture
/// units): `h` here, `hx` one pixel right and `hy` one pixel down. 1 on flat
/// ground, up to about 1.4 on a slope turned to the light, and `dark` on one
/// turned away.
pub(super) fn lit(h: f32, hx: f32, hy: f32, dark: f32) -> f32 {
    let (gx, gy) = ((hx - h) / D, (hy - h) / D);
    let ndl = (-gx * LIGHT[0] - gy * LIGHT[1] + LIGHT[2]) / (gx * gx + gy * gy + 1.0).sqrt();
    dark + (1.0 - dark) * ndl.max(0.0) / LIGHT[2]
}

/// Fine grit about 0 (within about ±0.5): pores and grains one to four
/// pixels across, the octaves that smooth noise leaves out.
pub(super) fn grit(x: f32, y: f32, seed: u32) -> f32 {
    0.5 * (noise(x, y, 256, seed) - 0.5)
        + 0.35 * (noise(x, y, 128, seed.wrapping_add(1)) - 0.5)
        + 0.25 * (noise(x, y, 64, seed.wrapping_add(2)) - 0.5)
}

/// Tiling cellular noise: `n` by `n` cells across the texture with one
/// jittered point in each. Distances are in texture units.
pub(super) struct Worley {
    /// Distance to the nearest point.
    pub(super) f1: f32,
    /// Distance to the second nearest.
    pub(super) f2: f32,
    /// A number for the nearest point.
    pub(super) id: u32,
}

pub(super) fn worley(x: f32, y: f32, n: u32, seed: u32) -> Worley {
    let c = S / n as f32;
    let (gx, gy) = (x / c, y / c);
    let (ix, iy) = (gx.floor() as i32, gy.floor() as i32);
    let mut out = Worley {
        f1: f32::MAX,
        f2: f32::MAX,
        id: 0,
    };
    for dy in -1..=1 {
        for dx in -1..=1 {
            let (cx, cy) = (ix + dx, iy + dy);
            let wx = cx.rem_euclid(n as i32) as u32;
            let wy = cy.rem_euclid(n as i32) as u32;
            let px = cx as f32 + 0.1 + 0.8 * rand(wx, wy, seed);
            let py = cy as f32 + 0.1 + 0.8 * rand(wx, wy, seed ^ 0x9e37);
            let d = (px - gx).hypot(py - gy) * c;
            if d < out.f1 {
                out.f2 = out.f1;
                out.f1 = d;
                out.id = hash(wx, wy, seed);
            } else if d < out.f2 {
                out.f2 = d;
            }
        }
    }
    out
}

/// A thin wandering line where fractal noise with `f` cells crosses its
/// middle: 1 on the line, falling to 0 about `width` units either side.
/// Everywhere there is some such line, so gate it with something else.
pub(super) fn vein(x: f32, y: f32, f: u32, seed: u32, width: f32) -> f32 {
    let n = |x: f32, y: f32| fbm(x, y, f, 3, seed) - 0.5;
    let v = n(x, y);
    let slope = ((n(x + 0.5, y) - v).hypot(n(x, y + 0.5) - v) / 0.5).max(1e-4);
    1.0 - smoothstep(0.0, width, v.abs() / slope)
}

/// A rounded arris: 0 at the edge of a stone or plank, rising steeply and
/// levelling off to 1 at `bevel` units in.
pub(super) fn arris(inner: f32, bevel: f32) -> f32 {
    let t = (inner / bevel).clamp(0.0, 1.0);
    1.0 - (1.0 - t) * (1.0 - t)
}

// ---------------------------------------------------------------------------
// Masonry: hand-laid courses in variants that fit together.

/// Courses of rough stones that tile in both directions and come in
/// variants. Every variant of one layout has the same courses, and in each
/// course the same stone across the side edges; the stones between, and
/// how some are split into smaller pieces, are each variant's own.
pub(super) struct Masonry {
    rows: Vec<Row>,
}

struct Row {
    top: f32,
    height: f32,
    /// Vertical joints in 0..S, ascending. Block `i` runs from joint `i` to
    /// joint `i + 1`; the last runs from the last joint round the wrap to
    /// the first, and is the stone every variant shares.
    joints: Vec<f32>,
    blocks: Vec<Block>,
}

#[derive(Clone, Copy)]
struct Block {
    id: u32,
    /// Where the block is split into an upper and a lower stone, as a
    /// fraction of the course's height; 0 for not at all.
    split: f32,
    /// Where the upper stone of a split block is cut in two, as a fraction
    /// across; 0 for not at all.
    cut: f32,
}

impl Block {
    fn new(id: u32, split_chance: f32) -> Self {
        let split = if rand(id, 20, 0x5b) < split_chance {
            0.38 + 0.24 * rand(id, 21, 0x5b)
        } else {
            0.0
        };
        let cut = if rand(id, 22, 0x5b) < 0.5 {
            0.3 + 0.4 * rand(id, 23, 0x5b)
        } else {
            0.0
        };
        Block { id, split, cut }
    }
}

impl Masonry {
    /// `rows` courses whose heights vary by up to `row_jitter` (a fraction),
    /// cut into stones from `widths.0` to `widths.1` units wide, of which
    /// about `split` are split into smaller pieces. Everything shared comes
    /// from `shared`; the variant's own stones from `own`.
    pub(super) fn new(
        rows: u32,
        row_jitter: f32,
        widths: (f32, f32),
        split: f32,
        shared: u32,
        own: u32,
    ) -> Self {
        let weights: Vec<f32> = (0..rows)
            .map(|r| 1.0 + row_jitter * (2.0 * rand(r, 0, shared) - 1.0))
            .collect();
        let total: f32 = weights.iter().sum();
        let width = |t: f32| lerp(widths.0, widths.1, t);
        // The closest any joint in `joints` comes to one in `rows`.
        let clearance = |joints: &[f32], rows: &[&Row]| {
            let mut best = S;
            for row in rows {
                for &a in joints {
                    for &b in &row.joints {
                        best = best.min(wrap_delta(a, b).abs());
                    }
                }
            }
            best
        };
        let mut out: Vec<Row> = Vec::new();
        let mut top = 0.0;
        for (r, weight) in (0..rows).zip(weights) {
            let height = weight / total * S;
            // The shared stone across the side edges, slid to clear the
            // shared stone of the course above.
            let seam = width(rand(r, 1, shared));
            let ends = |o: f32| [seam * (1.0 - o), S - seam * o];
            let shared_above: Vec<Row> = out
                .last()
                .map(|p| Row {
                    top: 0.0,
                    height: 0.0,
                    joints: vec![p.joints[0], p.joints[p.joints.len() - 1]],
                    blocks: Vec::new(),
                })
                .into_iter()
                .collect();
            let above: Vec<&Row> = shared_above.iter().collect();
            let o = (0..6)
                .map(|c| 0.2 + 0.6 * rand(r, 10 + c, shared))
                .max_by(|a, b| {
                    clearance(&ends(*a), &above).total_cmp(&clearance(&ends(*b), &above))
                })
                .unwrap_or(0.5);
            let [first, last] = ends(o);
            // The variant's own stones between, the best clear of the
            // joints of its neighbouring courses out of a few tries.
            let span = last - first;
            let neighbours: Vec<&Row> = out
                .last()
                .into_iter()
                .chain(if r + 1 == rows && r > 1 {
                    out.first()
                } else {
                    None
                })
                .collect();
            let candidate = |c: u32| {
                let n = (span / width(rand(r, 30 + c, own))).round().max(1.0) as u32;
                let ws: Vec<f32> = (0..n)
                    .map(|b| 0.6 + 0.8 * rand(r * 64 + b, 40 + c, own))
                    .collect();
                let sum: f32 = ws.iter().sum();
                let mut joints = vec![first];
                let mut at = first;
                for w in &ws[..ws.len() - 1] {
                    at += w / sum * span;
                    joints.push(at);
                }
                joints.push(last);
                joints
            };
            let joints = (0..8)
                .map(candidate)
                .max_by(|a, b| clearance(a, &neighbours).total_cmp(&clearance(b, &neighbours)))
                .unwrap_or_else(|| vec![first, last]);
            let n = joints.len();
            let blocks = (0..n)
                .map(|b| {
                    if b + 1 == n {
                        Block::new(hash(r, 0, shared), split)
                    } else {
                        Block::new(hash(r, b as u32 + 1, own), split)
                    }
                })
                .collect();
            out.push(Row {
                top,
                height,
                joints,
                blocks,
            });
            top += height;
        }
        Self { rows: out }
    }

    /// The stone under (`x`, `y`), wrapping both ways, and how far across
    /// and down it the point is (0..1).
    pub(super) fn locate(&self, x: f32, y: f32) -> (Cell, f32, f32) {
        let (x, y) = (x.rem_euclid(S), y.rem_euclid(S));
        let r = self.rows.iter().rposition(|c| c.top <= y).unwrap_or(0);
        let row = &self.rows[r];
        let ly = (y - row.top).clamp(0.0, row.height);
        let n = row.joints.len();
        let (b, start, end, lx) = match row.joints.iter().rposition(|&j| j <= x) {
            Some(i) if i + 1 < n => (i, row.joints[i], row.joints[i + 1], x),
            Some(i) => (i, row.joints[i], row.joints[0] + S, x),
            None => (n - 1, row.joints[n - 1], row.joints[0] + S, x + S),
        };
        let block = row.blocks[b];
        let (mut id, mut x0, mut x1, mut y0, mut y1) = (block.id, start, end, 0.0, row.height);
        if block.split > 0.0 {
            let sy = block.split * row.height;
            if ly < sy {
                y1 = sy;
                id = hash(id, 1, 0x5b1);
                if block.cut > 0.0 {
                    let cx = lerp(start, end, block.cut);
                    if lx < cx {
                        x1 = cx;
                        id = hash(id, 2, 0x5b1);
                    } else {
                        x0 = cx;
                        id = hash(id, 3, 0x5b1);
                    }
                }
            } else {
                y0 = sy;
                id = hash(id, 4, 0x5b1);
            }
        }
        let cell = Cell {
            id,
            dl: lx - x0,
            dr: x1 - lx,
            dt: ly - y0,
            db: y1 - ly,
            w: x1 - x0,
        };
        let (u, v) = (cell.dl / cell.w, cell.dt / (y1 - y0).max(1e-3));
        (cell, u, v)
    }
}

/// Flagstones of mixed sizes in a random bond, on a grid of `n` by `n`
/// cells that tiles both ways: each slab covers a rectangle of cells, some
/// spanning two or three of the others' rows. Comes in variants: the slabs
/// over the cells along the edges are laid first, the same in every
/// variant, so any variant meets any other on every side; the slabs within
/// are each variant's own.
pub(super) struct Flags {
    n: u32,
    /// Which slab covers each cell, row by row.
    cells: Vec<usize>,
    /// Each slab: its first cell across and down, its size in cells, and
    /// its number.
    slabs: Vec<(u32, u32, u32, u32, u32)>,
}

impl Flags {
    /// Slabs up to `most.0` cells across and `most.1` down.
    pub(super) fn new(n: u32, most: (u32, u32), shared: u32, own: u32) -> Self {
        let mut flags = Flags {
            n,
            cells: vec![usize::MAX; (n * n) as usize],
            slabs: Vec::new(),
        };
        let edge = |x: u32, y: u32| x == 0 || y == 0 || x + 1 == n || y + 1 == n;
        for (pass_edge, seed) in [(true, shared), (false, own)] {
            for y in 0..n {
                for x in 0..n {
                    if edge(x, y) == pass_edge {
                        flags.lay(x, y, most, seed);
                    }
                }
            }
        }
        flags
    }

    fn index(&self, x: u32, y: u32) -> usize {
        ((y % self.n) * self.n + x % self.n) as usize
    }

    /// Lays a slab with its first cell at (`x`, `y`), if that is free: a
    /// random size, cut down until it covers only free cells.
    fn lay(&mut self, x: u32, y: u32, most: (u32, u32), seed: u32) {
        if self.cells[self.index(x, y)] != usize::MAX {
            return;
        }
        let mut w = 1 + hash(x, y, seed) % most.0;
        let mut h = 1 + hash(x, y, seed ^ 0x77) % most.1;
        loop {
            let free =
                (0..h).all(|j| (0..w).all(|i| self.cells[self.index(x + i, y + j)] == usize::MAX));
            if free {
                break;
            }
            if w > 1 && (w >= h || h == 1) {
                w -= 1;
            } else {
                h -= 1;
            }
        }
        let slab = self.slabs.len();
        self.slabs.push((x, y, w, h, hash(x, y, seed ^ 0x51ab)));
        for j in 0..h {
            for i in 0..w {
                let at = self.index(x + i, y + j);
                self.cells[at] = slab;
            }
        }
    }

    /// The slab under (`x`, `y`), wrapping both ways, and how far across
    /// and down it the point is (0..1).
    pub(super) fn locate(&self, x: f32, y: f32) -> (Cell, f32, f32) {
        let unit = S / self.n as f32;
        let (x, y) = (x.rem_euclid(S), y.rem_euclid(S));
        let at = self.index((x / unit) as u32, (y / unit) as u32);
        let (sx, sy, w, h, id) = self.slabs[self.cells[at]];
        let dx = (x - sx as f32 * unit).rem_euclid(S);
        let dy = (y - sy as f32 * unit).rem_euclid(S);
        let (w, h) = (w as f32 * unit, h as f32 * unit);
        let cell = Cell {
            id,
            dl: dx,
            dr: w - dx,
            dt: dy,
            db: h - dy,
            w,
        };
        (cell, dx / w, dy / h)
    }
}

/// How the stones of a surface are laid out.
enum Bond {
    /// In courses: `rows` of them, their heights varying by `row_jitter`,
    /// stones `widths` wide, about `split` of them split smaller.
    Courses {
        rows: u32,
        row_jitter: f32,
        widths: (f32, f32),
        split: f32,
    },
    /// In a random bond on a grid `grid` cells across, slabs up to `most`
    /// cells across and down.
    Random { grid: u32, most: (u32, u32) },
}

enum Layout {
    Courses(Masonry),
    Random(Flags),
}

impl Layout {
    fn locate(&self, x: f32, y: f32) -> (Cell, f32, f32) {
        match self {
            Layout::Courses(m) => m.locate(x, y),
            Layout::Random(f) => f.locate(x, y),
        }
    }
}

// ---------------------------------------------------------------------------
// Walls and floors.

/// How a stone surface is laid and finished. Lengths and heights are in
/// texture units.
struct Stonework {
    seed: u32,
    bond: Bond,
    /// How far the joints wander off straight.
    wander: f32,
    /// Half-width of a joint, least to most; below 0 the stones touch.
    gap: (f32, f32),
    /// How far in a stone's arris rounds over, least to most.
    bevel: (f32, f32),
    /// How deep the bites out of the arrises go.
    chip: f32,
    /// How far a face stands above the bottom of the joints.
    face: f32,
    /// How rough the faces are.
    rough: f32,
    /// How deep a face is worn hollow in the middle.
    dish: f32,
    /// How often a stone is cracked across.
    cracks: f32,
    /// How high the joints are filled (mortar, or dirt).
    fill: f32,
    /// How much of the fill has crumbled out, leaving holes.
    crumble: f32,
    /// The fill's colour: the stone's own, this much darker, and turned
    /// this far towards umber.
    fill_value: f32,
    fill_brown: f32,
    /// How dark the deepest hollow goes, as a share of the light.
    deep: f32,
    /// Each stone's colour, from its number.
    stone: fn(u32) -> [f32; 3],
    /// How far one stone's brightness strays from the next, either way.
    spread: f32,
    /// How far dirt creeps out of the joints onto the faces.
    dirt: f32,
    /// Whether the surface meets its neighbours top and bottom too (a
    /// floor), not only at the sides (a wall).
    floor: bool,
    /// The most the painted light may brighten a slope turned to it, and
    /// the least it leaves on one turned away.
    cap: f32,
    dark: f32,
    /// How much pale flecks brighten the stone.
    fleck: f32,
    /// How far damp greens towards moss.
    moss: f32,
    /// How much of the ground moss and low weed cover, 0 for none and 1 for
    /// a thick growth: packing the joints, over the stones' shoulders and
    /// some low stones whole. On ground where nobody walks.
    weeds: f32,
    /// How much broad soot stains darken.
    soot: f32,
    /// Whether runs of stones along a course and streaks down the face
    /// drift darker, as on an upright wall.
    runs: bool,
    /// How far slow drifts of ochre warm the stones.
    ochre: f32,
    /// How strong the broad stains are (light and dark stretches, damp,
    /// grime), 1 for full.
    stains: f32,
    /// Whether only the joints hold shadow, not the low spots of a face:
    /// a worn floor is dished but not dark in the middle.
    flat_hollow: bool,
    brightness: f32,
}

/// Small rough hand-laid masonry: ten courses a tile of stones from a
/// hand's width to two across, in an olive grey-brown with only small
/// differences between them. The mortar is a recess a little darker than
/// the stone, of the same hue; its width wanders, and many joints all but
/// close.
const WALL: Stonework = Stonework {
    seed: 0x0a11,
    bond: Bond::Courses {
        rows: 10,
        row_jitter: 0.3,
        widths: (14.0, 34.0),
        split: 0.16,
    },
    wander: 2.2,
    gap: (-0.8, 1.4),
    bevel: (1.0, 2.6),
    chip: 1.8,
    face: 1.65,
    rough: 1.2,
    dish: 0.0,
    cracks: 0.12,
    fill: 0.75,
    crumble: 0.5,
    fill_value: 0.6,
    fill_brown: 0.1,
    deep: 0.62,
    stone: wall_stone,
    spread: 0.06,
    dirt: 0.1,
    floor: false,
    cap: 9.0,
    dark: 0.2,
    fleck: 0.15,
    moss: 0.45,
    weeds: 0.0,
    soot: 0.0,
    runs: true,
    ochre: 0.15,
    stains: 1.0,
    flat_hollow: false,
    brightness: 1.48,
};

fn wall_stone(id: u32) -> [f32; 3] {
    // Shades of one olive grey-brown, all about as bright as each other: a
    // little more ochre, olive or umber from stone to stone.
    let pick = rand(id, 10, 7);
    let base = if pick < 0.35 {
        mix(UMBER, OCHRE, 0.5)
    } else if pick < 0.6 {
        scale(mix(OLIVE, OCHRE, 0.35), 0.88)
    } else if pick < 0.8 {
        scale(mix(UMBER, OLIVE, 0.5), 1.2)
    } else {
        mix(BARK, OCHRE, 0.3)
    };
    scale(dull(mix(base, SLATE, 0.25), 0.35), 0.9)
}

/// `c` with `t` of its colour taken out, towards a grey of the same
/// brightness.
pub(super) fn dull(c: [f32; 3], t: f32) -> [f32; 3] {
    let l = 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2];
    mix(c, [l, l, l], t)
}

/// Big worn flags in a random bond, laid like the walls: each slab its own
/// slightly different warm dark earth grey-brown, faces flatter than the
/// walls' and dished broad by wear, a few cracked or chipped at a corner,
/// with joints of the slab's own colour in shadow that wander from closed
/// to a couple of units, and dirt gathered darker in the joints. Nothing
/// on it brighter than a slab's own lit face.
const FLOOR: Stonework = Stonework {
    seed: 0xf100,
    bond: Bond::Random {
        grid: 8,
        most: (2, 2),
    },
    wander: 2.0,
    gap: (-0.6, 1.0),
    bevel: (0.8, 1.6),
    chip: 0.8,
    face: 1.0,
    rough: 0.45,
    dish: 0.6,
    cracks: 0.2,
    fill: 0.75,
    crumble: 0.2,
    fill_value: 0.64,
    fill_brown: 0.1,
    deep: 0.62,
    stone: floor_stone,
    spread: 0.06,
    dirt: 0.12,
    floor: true,
    cap: 1.1,
    dark: 0.55,
    fleck: 0.0,
    moss: 0.0,
    weeds: 0.0,
    soot: 0.0,
    runs: false,
    ochre: 0.0,
    stains: 0.5,
    flat_hollow: true,
    brightness: 1.12,
};

fn floor_stone(id: u32) -> [f32; 3] {
    // Warm dark earth grey-browns, no greener than the walls.
    let pick = rand(id, 10, 8);
    let base = if pick < 0.4 {
        mix(UMBER, SLATE, 0.4)
    } else if pick < 0.75 {
        mix(UMBER, OCHRE, 0.3)
    } else {
        mix(BARK, SLATE, 0.45)
    };
    scale(dull(base, 0.3), 1.08)
}

/// Big rough-dressed stone slabs laid flat in courses, like the walls but
/// larger, darker, sootier and a little cooler, with broad soot and damp
/// stains drifting across many slabs.
const CEILING: Stonework = Stonework {
    seed: 0xce11,
    bond: Bond::Courses {
        rows: 6,
        row_jitter: 0.35,
        widths: (30.0, 60.0),
        split: 0.1,
    },
    wander: 2.5,
    gap: (-0.6, 1.4),
    bevel: (1.2, 3.0),
    chip: 2.0,
    face: 1.4,
    rough: 1.0,
    dish: 0.0,
    cracks: 0.05,
    fill: 0.75,
    crumble: 0.5,
    fill_value: 0.6,
    fill_brown: 0.05,
    deep: 0.6,
    stone: ceiling_stone,
    spread: 0.06,
    dirt: 0.1,
    floor: false,
    cap: 9.0,
    dark: 0.2,
    fleck: 0.1,
    moss: 0.2,
    weeds: 0.0,
    soot: 0.5,
    runs: false,
    ochre: 0.05,
    stains: 1.0,
    flat_hollow: false,
    brightness: 1.2,
};

fn ceiling_stone(id: u32) -> [f32; 3] {
    scale(dull(mix(wall_stone(id), SLATE, 0.4), 0.3), 0.85)
}

/// One point of a stone surface's height field.
struct Relief {
    h: f32,
    /// 1 on a stone, 0 on the fill between.
    stone: f32,
    id: u32,
    /// Distance in from the stone's edge (negative in the joint).
    inner: f32,
    /// How far down the picture the stone's middle is.
    middle: f32,
    /// The arris profile: 0 at the stone's edge, 1 once in from it.
    edge: f32,
}

/// Variant `variant` of the stone surface `p`.
fn stonework(p: &'static Stonework, variant: u32) -> Image {
    let shared = p.seed;
    let own = hash(p.seed, variant, 0x0a71);
    let lay = match p.bond {
        Bond::Courses {
            rows,
            row_jitter,
            widths,
            split,
        } => Layout::Courses(Masonry::new(rows, row_jitter, widths, split, shared, own)),
        Bond::Random { grid, most } => Layout::Random(Flags::new(grid, most, shared, own)),
    };
    // Seeds for the shared fields.
    let k = |n: u32| shared.wrapping_mul(97).wrapping_add(n);
    // How much of the variant's own stains shows: none near the edges it
    // shares with its neighbours.
    let own_part = |x: f32, y: f32| {
        let (x, y) = (x.rem_euclid(S), y.rem_euclid(S));
        let mut d = x.min(S - x);
        if p.floor {
            d = d.min(y.min(S - y));
        }
        smoothstep(6.0, 30.0, d)
    };
    let stain = move |x: f32, y: f32, f: u32, n: u32| {
        lerp(
            fbm(x, y, f, 3, k(n)),
            fbm(x, y, f, 3, own.wrapping_add(n)),
            own_part(x, y),
        )
    };

    let relief = move |x: f32, y: f32| {
        let wx = x
            + p.wander * (noise(x, y, 8, k(1)) - 0.5)
            + 0.35 * p.wander * (noise(x, y, 32, k(2)) - 0.5);
        let wy = y
            + 0.7 * p.wander * (noise(x, y, 8, k(3)) - 0.5)
            + 0.25 * p.wander * (noise(x, y, 32, k(4)) - 0.5);
        let (cell, u, v) = lay.locate(wx, wy);
        let id = cell.id;
        // Joints that wander in width, closing up in places; arrises
        // chipped, and worn round at the corners.
        let gap = lerp(p.gap.0, p.gap.1, fbm(x, y, 8, 3, k(5)));
        let chip = p.chip * smoothstep(0.56, 0.85, fbm(x, y, 32, 3, k(6)));
        let inner = cell.inner(lerp(1.0, 4.5, rand(id, 1, 7))) - gap - chip;
        let edge = arris(inner, lerp(p.bevel.0, p.bevel.1, rand(id, 2, 7)));

        // The face: hewn rough and dished by the tool or by wear, pitted
        // and grained; a few stones cracked across.
        let mut face = p.face * (0.9 + 0.2 * rand(id, 3, 7));
        face += p.rough * (fbm(x, y, 16, 4, k(8)) - 0.5) * (0.5 + rand(id, 4, 7));
        face -= p.rough * 0.1 * worley(x, y, 24, k(9)).f1;
        face -= p.dish * ((u * std::f32::consts::PI).sin() * (v * std::f32::consts::PI).sin());
        face += 0.16 * grit(x, y, k(10));
        let pit = worley(x, y, 44, k(11));
        if rand(pit.id, 0, 12) > 0.86 {
            let r = 0.4 + 0.7 * rand(pit.id, 1, 12);
            face -= 0.3 * (1.0 - smoothstep(0.2 * r, r, pit.f1));
        }
        if rand(id, 5, 7) < p.cracks {
            let along = vein(x + 37.0 * rand(id, 6, 7), y, 6, k(13), 0.5);
            face -= 0.8 * along * smoothstep(0.4, 0.55, noise(x, y, 4, id));
        }
        let stone = edge * face;

        // The fill, sunk below the faces and crumbled out in places.
        let fill = p.fill * (1.0 - p.crumble * smoothstep(0.55, 0.72, fbm(x, y, 16, 3, k(15))))
            + 0.4 * (fbm(x, y, 32, 3, k(14)) - 0.5)
            + 0.14 * grit(x, y, k(16));
        // On a floor the fill stays in the joints: a slab worn hollow in
        // the middle shows its own worn stone there, never dirt.
        let fill = if p.flat_hollow {
            lerp(fill, -1.0, smoothstep(0.0, 1.5, inner))
        } else {
            fill
        };
        Relief {
            h: stone.max(fill),
            stone: smoothstep(-0.04, 0.04, stone - fill),
            id,
            inner,
            middle: wy - cell.dt + 0.5 * (cell.dt + cell.db),
            edge,
        }
    };

    paint(move |x, y| {
        let c = relief(x, y);
        let shade = lit(c.h, relief(x + D, y).h, relief(x, y + D).h, p.dark).min(p.cap);
        // The hollows hold a little shadow.
        let mut hollow = p.deep + (1.0 - p.deep) * smoothstep(0.0, 0.8 * p.face, c.h);
        if p.flat_hollow {
            let face = p.deep + (1.0 - p.deep) * smoothstep(0.0, 0.5, c.edge);
            hollow = lerp(hollow, face, c.stone);
        }

        // Each stone its own shade and its own angle to the light, only a
        // little off its neighbours; mottled and flecked, with slow drifts
        // of ochre.
        let own_colour = (p.stone)(c.id);
        let mut stone = scale(own_colour, 0.82 + 0.36 * fbm(x, y, 8, 4, k(20)));
        stone = mix(
            stone,
            OCHRE,
            p.ochre * smoothstep(0.55, 0.75, fbm(x, y, 4, 3, k(21))),
        );
        stone = scale(
            stone,
            1.0 + p.fleck * smoothstep(0.72, 0.95, noise(x, y, 128, k(22))),
        );
        let stray = rand(c.id, 8, 7) + rand(c.id, 9, 7) - 1.0;
        stone = scale(stone, 1.0 + 2.0 * p.spread * stray);
        // The fill: the stone's own colour in shadow, browner for dirt.
        let fill = scale(
            mix(own_colour, UMBER, p.fill_brown),
            p.fill_value * (0.85 + 0.3 * fbm(x, y, 32, 2, k(23))),
        );
        let mut col = mix(fill, stone, c.stone);

        // Dirt creeps out of the joints onto the stones' edges.
        let creep = (1.0 - smoothstep(0.0, 6.0, c.inner)) * fbm(x, y, 16, 3, k(24));
        col = mix(col, fill, p.dirt * creep);

        // Slow drifts across many stones: broad light and dark stretches,
        // damp patches a third of a tile across greening where wettest,
        // grime, and runs of stones along a course a shade darker or
        // greener.
        // Big passages of light and dark, a third to a half of a tile
        // across, about 12 percent either way, that differ between the
        // variants away from the edges they share.
        let broad = 0.6 * smoothstep(0.3, 0.7, stain(x, y, 2, 34))
            + 0.4 * smoothstep(0.3, 0.7, stain(x, y, 3, 37));
        col = scale(col, 0.88 + 0.24 * broad);
        let damp = smoothstep(0.45, 0.7, stain(x, y, 3, 30));
        col = mix(
            col,
            scale(mix(col, MOSS, p.moss), 0.7),
            p.stains * 0.7 * damp,
        );
        let soot = smoothstep(0.4, 0.7, stain(x, y, 2, 36));
        col = mix(col, scale(SOOT, 1.3), p.soot * soot);
        let grime = smoothstep(0.45, 0.72, stain(x, y, 4, 31));
        col = mix(
            col,
            scale(mix(UMBER, SLATE, 0.4), 0.5),
            p.stains * 0.35 * grime,
        );

        // Moss and low weed where nobody walks, in ragged patches several
        // stones across that spread the thicker it grows (the thinner
        // growth is the thicker's in part, so the two lie side by side).
        // It packs the joints full, comes up over the stones' shoulders,
        // and deep in a patch climbs higher and swallows some of the
        // stones whole, the crowns of the rest poking through bare. Plainly
        // olive green but no brighter than the stone round it, tufted and
        // speckled, with a few paler leaves of weed.
        let mut overgrown = 0.0;
        let mut moss_light = 1.0;
        if p.weeds > 0.0 {
            let patch = stain(x, y, 6, 40);
            let at = lerp(0.71, 0.51, p.weeds);
            let grows = smoothstep(at - 0.05, at + 0.05, patch);
            let deep = smoothstep(at, at + 0.14, patch);
            let swallowed = smoothstep(0.0, 0.15, 0.55 * deep - rand(c.id, 11, 7));
            let up = lerp(1.0, 1.9, fbm(x, y, 24, 3, k(41))) + 0.9 * deep + 2.0 * swallowed;
            let shoulder = c.stone * smoothstep(0.75 * up, up, c.h);
            let tufts = smoothstep(0.3, 0.6, fbm(x, y, 48, 2, k(42)));
            overgrown = grows * (1.0 - shoulder) * lerp(1.0, tufts, 0.7 * c.stone);
            let drift = smoothstep(0.35, 0.75, fbm(x, y, 5, 3, k(43)));
            let grain = fbm(x, y, 64, 2, k(45));
            let speck = smoothstep(0.6, 0.9, noise(x, y, 128, k(46)));
            let leaf = smoothstep(0.8, 0.95, noise(x, y, 96, k(44)));
            let base = scale(mix([0.15, 0.225, 0.045], [0.205, 0.24, 0.065], drift), 0.68);
            let moss = mix(
                scale(base, (0.7 + 0.6 * grain) * (1.0 - 0.35 * speck)),
                scale(OLIVE, 1.1),
                0.5 * leaf,
            );
            col = mix(col, scale(moss, 1.06 + 0.24 * broad), overgrown);
            // Packed in a joint it fills it, so it is lit as a soft surface
            // of its own, not as a hollow, with the shape of a stone it
            // covers still showing a little under it.
            moss_light = (0.8 + 0.3 * tufts) * lerp(1.0, shade, 0.5);
        }
        if p.runs {
            let run = noise2(x, c.middle, 3, 24, k(35));
            col = scale(col, 1.0 - 0.18 * smoothstep(0.6, 0.8, run));
            col = mix(
                col,
                scale(OLIVE, 0.8),
                0.25 * smoothstep(0.65, 0.85, 1.0 - run),
            );
            // A few long water streaks, running the height of the wall.
            let water = smoothstep(0.84, 0.95, noise2(x, y, 16, 1, k(38)))
                * smoothstep(0.35, 0.6, noise2(x, y, 4, 2, k(39)));
            col = mix(col, scale(mix(col, MOSS, 0.3), 0.78), water);
            let streak = smoothstep(0.55, 0.85, noise2(x, y, 24, 2, k(32)));
            col = scale(
                col,
                1.0 - 0.2 * streak * smoothstep(0.4, 0.6, stain(x, y, 4, 33)),
            );
        }
        scale(
            col,
            p.brightness * lerp(shade * hollow, moss_light, overgrown),
        )
    })
}

/// Rough hand-laid masonry: small stones in uneven courses, one olive
/// grey-brown mass that the torches turn amber, with mortar sunk a little
/// between the stones and slow stains, damp and darker runs across many of
/// them. [`stone_wall_2`] and [`stone_wall_3`] are the same courses laid
/// with other stones, and fit against it either side.
pub fn stone_wall() -> Image {
    stonework(&WALL, 0)
}

pub fn stone_wall_2() -> Image {
    stonework(&WALL, 1)
}

pub fn stone_wall_3() -> Image {
    stonework(&WALL, 2)
}

/// Worn flagstones of mixed sizes in a random bond, with narrow joints of
/// packed dirt. Darker than the walls. [`flagstone_floor_2`] and
/// [`flagstone_floor_3`] lay other slabs within the same edge slabs, and
/// fit against it on every side.
pub fn flagstone_floor() -> Image {
    stonework(&FLOOR, 0)
}

pub fn flagstone_floor_2() -> Image {
    stonework(&FLOOR, 1)
}

pub fn flagstone_floor_3() -> Image {
    stonework(&FLOOR, 2)
}

// ---------------------------------------------------------------------------
// The ceiling, the doors and the stairs.

/// Big rough-dressed slabs laid flat overhead, sooty and dark: see
/// [`CEILING`]. Darker than the walls so it recedes.
pub fn ceiling() -> Image {
    stonework(&CEILING, 0)
}

/// A rough-hewn timber beam, the grain running down the picture: adze
/// marks, splits and knots, dark and weathered. Door frames: posts and
/// lintels. Tiles both ways.
pub fn timber_beam() -> Image {
    let relief = |x: f32, y: f32| {
        let bend = x + 8.0 * (fbm2(x, y, 3, 2, 2, 71) - 0.5);
        let grain = fbm2(bend, y, 32, 2, 3, 72);
        let mut h = 1.0 * (grain - 0.5) + 0.2 * (noise2(bend, y, 128, 4, 73) - 0.5);
        // Adze marks: shallow scoops across the grain.
        h += 0.9 * (noise2(x, y, 6, 10, 74) - 0.5);
        h -= 0.8 * smoothstep(0.82, 0.92, noise2(bend, y, 32, 3, 75));
        h += 0.06 * grit(x, y, 76);
        // Now and then a small knot.
        let k = worley(x, y, 6, 77);
        let knot = (1.0 - smoothstep(0.4, 1.6, k.f1)) * f32::from(rand(k.id, 0, 78) > 0.75);
        h -= 0.5 * knot;
        (h, grain, knot)
    };
    paint(|x, y| {
        let (h, grain, knot) = relief(x, y);
        let shade = lit(h, relief(x + D, y).0, relief(x, y + D).0, 0.25);
        let mut col = mix(UMBER, BARK, 0.5 + 0.3 * (fbm(x, y, 2, 2, 79) - 0.5));
        col = scale(col, 0.4 + 1.2 * grain);
        col = mix(
            col,
            scale(ASH, 0.65),
            0.25 * smoothstep(0.5, 0.75, fbm2(x, y, 3, 2, 3, 80)),
        );
        col = mix(col, SOOT, 0.5 * knot);
        scale(col, 0.95 * shade)
    })
}

/// One point of the door's height field.
struct Board {
    h: f32,
    id: u32,
    /// How much of the point is iron band, 0..1.
    band: f32,
    /// The grain here, 0..1, for the wood's colour.
    grain: f32,
    /// 1 in the gap between planks.
    gap: f32,
}

/// Heavy weathered vertical planks held by two dull iron bands with rivets:
/// doors, jambs and lintels. Deep grain, splits, worn edges, rust.
pub fn wooden_door() -> Image {
    const BANDS: [f32; 2] = [28.0, 96.0];
    const HALF: f32 = 8.0;
    const RIVET: f32 = 3.2;
    let planks = Courses::new(1, 0.0, (5, 5), 0.3, 51);
    let relief = move |x: f32, y: f32| {
        let cell = planks.locate(x, y);
        let id = cell.id;
        let s = hash(id, 52, 0x7140);
        let across = cell.dl.min(cell.dr);
        let mut h = arris(across - 0.5, 3.0);
        let gap = 1.0 - smoothstep(0.2, 0.9, across);
        // Fibres run along the plank, bending round knots; open grain and
        // splits cut into it.
        let bend = x + 6.0 * (fbm2(x, y, 3, 2, 2, s) - 0.5);
        let grain = fbm2(bend, y, 32, 2, 3, s.wrapping_add(1));
        h += 0.45 * (grain - 0.5) + 0.14 * (noise2(bend, y, 128, 4, s.wrapping_add(2)) - 0.5);
        h -= 0.7 * smoothstep(0.8, 0.9, noise2(bend, y, 48, 3, s.wrapping_add(3)));
        h += 0.06 * grit(x, y, s.wrapping_add(4));
        // A knot in some planks.
        if rand(id, 5, 52) > 0.45 {
            let da = wrap_delta(y, rand(id, 4, 52) * S);
            let db = (cell.dl - cell.dr) * 0.5 - 3.0 * (rand(id, 6, 52) - 0.5);
            let r = ((da / 5.0).powi(2) + (db / 3.0).powi(2)).sqrt();
            h -= 0.5 * (1.0 - smoothstep(0.4, 1.0, r));
        }

        // The iron bands, standing proud, hammered, with a domed rivet
        // across each plank.
        let dy = BANDS
            .iter()
            .map(|&b| y - b)
            .min_by(|a, b| a.abs().total_cmp(&b.abs()))
            .unwrap_or(S);
        let ragged = 0.8 * (noise(x, y, 16, 53) - 0.5);
        let band = 1.0 - smoothstep(HALF - 0.6, HALF + 0.3, dy.abs() + ragged);
        if band > 0.0 {
            let mut hb = 1.4 + 0.5 * arris(HALF - dy.abs() - ragged, 2.0);
            hb -= 0.06 * worley(x, y, 32, 54).f1;
            hb += 0.05 * grit(x, y, 55);
            let r = ((cell.dl - cell.w * 0.5) / RIVET).hypot(dy / RIVET);
            hb += 0.9 * (1.0 - r * r).max(0.0).sqrt();
            h = lerp(h, hb, band);
        }
        Board {
            h,
            id,
            band,
            grain,
            gap,
        }
    };
    paint(move |x, y| {
        let b = relief(x, y);
        let shade = lit(b.h, relief(x + D, y).h, relief(x, y + D).h, 0.2);
        // Wood: each plank its own brown, darker in the open grain, greying
        // where it weathers.
        let tone = rand(b.id, 3, 52);
        let mut wood = mix(UMBER, BARK, 0.4 + 0.6 * tone);
        wood = scale(wood, 0.75 + 0.55 * b.grain);
        let weather = smoothstep(0.5, 0.75, fbm2(x, y, 4, 2, 3, hash(b.id, 56, 0)));
        wood = mix(wood, scale(ASH, 0.7), 0.3 * weather);
        wood = mix(wood, SOOT, 0.85 * b.gap);
        // Iron: dark and dull, rusting at the edges and round the rivets.
        let rust = smoothstep(0.5, 0.72, fbm(x, y, 8, 3, 57));
        let iron = mix([0.24, 0.24, 0.25], [0.38, 0.22, 0.12], 0.65 * rust);
        let iron = scale(iron, 0.85 + 0.3 * fbm(x, y, 32, 2, 58));
        let col = mix(wood, iron, b.band);
        let hollow = 0.45 + 0.55 * smoothstep(-0.2, 0.6, b.h);
        scale(col, shade * hollow)
    })
}

/// Steps going down into the dark inside a kerb of pale worn stone, so the
/// stairs read clearly against the ordinary floor. One picture over the
/// stairs tile; it need not tile.
pub fn stairs_down() -> Image {
    const KERB: f32 = 12.0;
    const STEPS: [f32; 5] = [1.15, 0.82, 0.58, 0.38, 0.22];
    let well = S - 2.0 * KERB;
    let step = well / STEPS.len() as f32;
    // Where the kerb is cut into stones, along its length.
    const CUTS: [f32; 4] = [0.0, 30.0, 71.0, 98.0];
    let relief = |x: f32, y: f32| {
        let (x, y) = (x + 0.5, y + 0.5);
        let edge = x.min(y).min(S - x).min(S - y);
        let rough = 0.5 * (fbm(x, y, 16, 4, 61) - 0.5) + 0.12 * grit(x, y, 62);
        if edge < KERB {
            // The kerb: big blocks, worn round, set flush with the floor.
            let along = if y < KERB || y > S - KERB { x } else { y };
            let off = if y < KERB || y > S - KERB { 0.0 } else { 17.0 };
            let a = (along + off).rem_euclid(S);
            let i = CUTS.iter().rposition(|&c| c <= a).unwrap_or(0);
            let end = CUTS.get(i + 1).copied().unwrap_or(S);
            let to_cut = (a - CUTS[i]).min(end - a);
            let inner = to_cut.min(edge).min(KERB - edge) - 0.8;
            let id = hash(i as u32, u32::from(off > 0.0), 63);
            (arris(inner, 2.5) * 1.2 + rough, id, 0.0)
        } else {
            // The well: each step a slab with a worn, chipped nosing, lower
            // than the one before.
            let ly = (y - KERB).clamp(0.0, well - 0.01);
            let depth = ((ly / step) as usize).min(STEPS.len() - 1);
            let in_step = ly - depth as f32 * step;
            let chip = 1.5 * smoothstep(0.6, 0.85, fbm(x, y, 32, 2, 64));
            let nose = arris(step - in_step - chip, 2.0);
            let h = -0.9 * depth as f32 + 0.8 * nose + rough - 1.2;
            (h, depth as u32 + 10, (ly / well).min(1.0))
        }
    };
    paint(|x, y| {
        let (h, id, down) = relief(x, y);
        let shade = lit(h, relief(x + D, y).0, relief(x, y + D).0, 0.2);
        let (px, py) = (x + 0.5, y + 0.5);
        let edge = px.min(py).min(S - px).min(S - py);
        let mut col = mix(SLATE, ASH, 0.6 + 0.4 * (fbm(x, y, 2, 2, 65) - 0.5));
        col = mix(col, OCHRE, 0.25 * smoothstep(0.5, 0.7, fbm(x, y, 4, 2, 66)));
        col = scale(
            col,
            0.85 + 0.3 * fbm(x, y, 8, 3, 67) + 0.1 * (rand(id, 0, 68) - 0.5),
        );
        let k = if edge < KERB {
            1.1
        } else {
            // Each step darker the further down it is, and the well's side
            // walls shading in.
            let depth = (down * STEPS.len() as f32).min(STEPS.len() as f32 - 0.01);
            let side = (px - KERB).min(S - KERB - px);
            STEPS[depth as usize] * (0.55 + 0.45 * smoothstep(0.0, 12.0, side))
        };
        // The drop from the kerb into the well, in deep shadow.
        let drop = 1.0 - 0.7 * (1.0 - smoothstep(0.0, 2.5, (edge - KERB).abs()));
        scale(col, k * shade * drop)
    })
}

// ---------------------------------------------------------------------------
// The Town's stone: the square's cobbles, the houses' rubble walls and the
// town's own wall.

/// Rounded setts of mixed field stone in rough rows, close together and
/// bedded in dark packed dirt: each its own grey, tan or brown, domed and worn smooth on
/// top, the joints between them sunk and dirty. Laid like the floors, in
/// variants that meet on every side.
const COBBLES: Stonework = Stonework {
    seed: 0xc0bb,
    bond: Bond::Courses {
        rows: 11,
        row_jitter: 0.3,
        widths: (9.0, 18.0),
        split: 0.0,
    },
    wander: 1.6,
    gap: (0.1, 1.2),
    bevel: (2.2, 3.8),
    chip: 0.6,
    face: 1.5,
    rough: 0.35,
    dish: -1.0,
    cracks: 0.04,
    fill: 0.8,
    crumble: 0.35,
    fill_value: 0.62,
    fill_brown: 0.45,
    deep: 0.6,
    stone: cobble_stone,
    spread: 0.09,
    dirt: 0.14,
    floor: true,
    cap: 1.06,
    dark: 0.6,
    fleck: 0.06,
    moss: 0.25,
    weeds: 0.0,
    soot: 0.0,
    runs: false,
    ochre: 0.08,
    stains: 0.6,
    flat_hollow: false,
    brightness: 0.98,
};

fn cobble_stone(id: u32) -> [f32; 3] {
    // Field stones of every kind: slate greys, tans and browns, a few
    // nearly black.
    let pick = rand(id, 10, 9);
    let base = if pick < 0.35 {
        mix(SLATE, ASH, 0.12)
    } else if pick < 0.6 {
        mix(UMBER, OCHRE, 0.45)
    } else if pick < 0.85 {
        mix(BARK, SLATE, 0.5)
    } else {
        scale(SLATE, 0.75)
    };
    dull(base, 0.3)
}

/// The houses' rubble walls: rough stones of all sizes in ragged courses,
/// bedded in lime mortar a little paler than the stone, with slow damp and
/// grime over them.
const HOUSE_STONE: Stonework = Stonework {
    seed: 0x4005,
    bond: Bond::Courses {
        rows: 7,
        row_jitter: 0.4,
        widths: (18.0, 46.0),
        split: 0.25,
    },
    wander: 3.0,
    gap: (0.3, 2.4),
    bevel: (1.5, 3.5),
    chip: 2.0,
    face: 2.0,
    rough: 1.4,
    dish: 0.0,
    cracks: 0.08,
    fill: 0.9,
    crumble: 0.45,
    fill_value: 1.08,
    fill_brown: 0.0,
    deep: 0.55,
    stone: house_stone_colour,
    spread: 0.09,
    dirt: 0.12,
    floor: false,
    cap: 9.0,
    dark: 0.2,
    fleck: 0.12,
    moss: 0.35,
    weeds: 0.0,
    soot: 0.15,
    runs: true,
    ochre: 0.18,
    stains: 1.0,
    flat_hollow: false,
    brightness: 1.4,
};

fn house_stone_colour(id: u32) -> [f32; 3] {
    let pick = rand(id, 10, 11);
    let base = if pick < 0.4 {
        mix(OCHRE, ASH, 0.4)
    } else if pick < 0.7 {
        mix(UMBER, OCHRE, 0.6)
    } else {
        mix(SLATE, ASH, 0.4)
    };
    scale(dull(base, 0.4), 0.82)
}

/// The town's wall: big dressed blocks in even courses, tight joints, the
/// arrises chipped and the faces weathered, paler and more even than the
/// dungeon's rubble, damp and dark runs down it.
const RAMPART: Stonework = Stonework {
    seed: 0x7a11,
    bond: Bond::Courses {
        rows: 5,
        row_jitter: 0.12,
        widths: (38.0, 66.0),
        split: 0.06,
    },
    wander: 1.0,
    gap: (-0.2, 1.0),
    bevel: (1.0, 2.2),
    chip: 1.6,
    face: 1.5,
    rough: 0.8,
    dish: 0.0,
    cracks: 0.1,
    fill: 0.75,
    crumble: 0.4,
    fill_value: 0.72,
    fill_brown: 0.05,
    deep: 0.6,
    stone: rampart_stone_colour,
    spread: 0.06,
    dirt: 0.08,
    floor: false,
    cap: 9.0,
    dark: 0.22,
    fleck: 0.14,
    moss: 0.4,
    weeds: 0.0,
    soot: 0.0,
    runs: true,
    ochre: 0.14,
    stains: 1.0,
    flat_hollow: false,
    brightness: 1.4,
};

fn rampart_stone_colour(id: u32) -> [f32; 3] {
    let pick = rand(id, 10, 13);
    let base = if pick < 0.5 {
        mix(ASH, OCHRE, 0.35)
    } else if pick < 0.8 {
        mix(ASH, SLATE, 0.4)
    } else {
        mix(OCHRE, UMBER, 0.3)
    };
    scale(dull(base, 0.4), 0.78)
}

/// The square's cobbles: see [`COBBLES`]. [`cobbles_2`] and [`cobbles_3`]
/// lay other setts between the same edge stones, and any of the three
/// meets any other on every side.
pub fn cobbles() -> Image {
    stonework(&COBBLES, 0)
}

pub fn cobbles_2() -> Image {
    stonework(&COBBLES, 1)
}

pub fn cobbles_3() -> Image {
    stonework(&COBBLES, 2)
}

/// The same setts where few feet go: moss in some of the joints. Laid
/// stone for stone as [`COBBLES`], so a tile may change from one to the
/// other part way across.
const COBBLES_MOSSY: Stonework = Stonework {
    weeds: 0.45,
    ..COBBLES
};

/// The same setts where nobody walks: the joints packed with moss and weed.
const COBBLES_OVERGROWN: Stonework = Stonework {
    weeds: 1.0,
    ..COBBLES
};

/// [`cobbles`] and its variants with moss in some of their joints: see
/// [`COBBLES_MOSSY`].
pub fn cobbles_mossy() -> Image {
    stonework(&COBBLES_MOSSY, 0)
}

pub fn cobbles_mossy_2() -> Image {
    stonework(&COBBLES_MOSSY, 1)
}

pub fn cobbles_mossy_3() -> Image {
    stonework(&COBBLES_MOSSY, 2)
}

/// [`cobbles`] and its variants overgrown: see [`COBBLES_OVERGROWN`].
pub fn cobbles_overgrown() -> Image {
    stonework(&COBBLES_OVERGROWN, 0)
}

pub fn cobbles_overgrown_2() -> Image {
    stonework(&COBBLES_OVERGROWN, 1)
}

pub fn cobbles_overgrown_3() -> Image {
    stonework(&COBBLES_OVERGROWN, 2)
}

/// The houses' rubble walls: see [`HOUSE_STONE`].
pub fn house_stone() -> Image {
    stonework(&HOUSE_STONE, 0)
}

/// The town's wall and its gate: see [`RAMPART`].
pub fn rampart_stone() -> Image {
    stonework(&RAMPART, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Mean difference between column `a` of one image and column `b` of
    /// another, per channel.
    fn step(left: &Image, a: u32, right: &Image, b: u32) -> f32 {
        (0..SIZE)
            .map(|i| {
                let (p, q) = (left.get(a, i), right.get(b, i));
                (0..3)
                    .map(|c| (f32::from(p[c]) - f32::from(q[c])).abs())
                    .sum::<f32>()
                    / 3.0
            })
            .sum::<f32>()
            / SIZE as f32
    }

    /// The image turned a quarter, so its rows become columns.
    fn turned(img: &Image) -> Image {
        Image::from_fn(img.width, img.height, |x, y| img.get(y, x))
    }

    #[test]
    fn variants_meet_each_other_without_a_seam() {
        // Any variant may stand beside any other, so where one's right edge
        // meets another's left edge must look like any step inside one; and
        // floors meet top to bottom as well.
        let walls = [stone_wall(), stone_wall_2(), stone_wall_3()];
        let floors = [flagstone_floor(), flagstone_floor_2(), flagstone_floor_3()];
        let floors_turned: Vec<Image> = floors.iter().map(turned).collect();
        // Cobbles of one growth meet each other on every side too.
        let overgrown = [
            cobbles_overgrown(),
            cobbles_overgrown_2(),
            cobbles_overgrown_3(),
        ];
        let overgrown_turned: Vec<Image> = overgrown.iter().map(turned).collect();
        for set in [
            &walls[..],
            &floors[..],
            &floors_turned[..],
            &overgrown[..],
            &overgrown_turned[..],
        ] {
            for a in set {
                let harshest = (0..SIZE - 1)
                    .map(|i| step(a, i, a, i + 1))
                    .fold(0.0, f32::max);
                for b in set {
                    let seam = step(a, SIZE - 1, b, 0);
                    assert!(
                        seam <= 1.3 * harshest + 1.0,
                        "seam {seam} harsher than anything inside ({harshest})"
                    );
                }
            }
        }
    }

    #[test]
    fn variants_are_different_but_alike() {
        let luma = |img: &Image| {
            img.pixels
                .iter()
                .map(|p| {
                    0.299 * f32::from(p[0]) + 0.587 * f32::from(p[1]) + 0.114 * f32::from(p[2])
                })
                .sum::<f32>()
                / img.pixels.len() as f32
        };
        for set in [
            [stone_wall(), stone_wall_2(), stone_wall_3()],
            [flagstone_floor(), flagstone_floor_2(), flagstone_floor_3()],
        ] {
            let first = luma(&set[0]);
            for other in &set[1..] {
                assert_ne!(set[0].pixels, other.pixels);
                let l = luma(other);
                assert!((l - first).abs() < 8.0, "variant {l} vs {first}");
            }
        }
    }

    #[test]
    fn moss_greens_the_cobbles_without_brightening_or_darkening_the_ground() {
        let luma = |p: [u8; 4]| {
            0.299 * f32::from(p[0]) + 0.587 * f32::from(p[1]) + 0.114 * f32::from(p[2])
        };
        let mean = |img: &Image| {
            img.pixels.iter().map(|&p| luma(p)).sum::<f32>() / img.pixels.len() as f32
        };
        let tiers = [
            [cobbles(), cobbles_2(), cobbles_3()],
            [cobbles_mossy(), cobbles_mossy_2(), cobbles_mossy_3()],
            [
                cobbles_overgrown(),
                cobbles_overgrown_2(),
                cobbles_overgrown_3(),
            ],
        ];
        for v in 0..3 {
            let bare = &tiers[0][v];
            let b = mean(bare);
            // Where the moss lies: the pixels it plainly changes. The
            // thinner growth lies within the thicker.
            let mossed = |img: &Image| -> Vec<bool> {
                img.pixels
                    .iter()
                    .zip(&bare.pixels)
                    .map(|(p, q)| {
                        (0..3)
                            .map(|c| (f32::from(p[c]) - f32::from(q[c])).abs())
                            .sum::<f32>()
                            > 9.0
                    })
                    .collect()
            };
            let (m, o) = (mossed(&tiers[1][v]), mossed(&tiers[2][v]));
            let share = |s: &[bool]| s.iter().filter(|&&x| x).count() as f32 / s.len() as f32;
            let (sm, so) = (share(&m), share(&o));
            assert!(
                (0.12..=0.24).contains(&sm),
                "variant {v}: mossy covers {sm}"
            );
            assert!(
                (0.33..=0.5).contains(&so),
                "variant {v}: overgrown covers {so}"
            );
            let outside = m.iter().zip(&o).filter(|&(&a, &b)| a && !b).count() as f32;
            assert!(
                outside / m.len() as f32 <= 0.01,
                "variant {v}: {outside} apart"
            );
            for (t, s) in [(1, &m), (2, &o)] {
                let img = &tiers[t][v];
                // The ground neither brighter nor darker for it.
                let l = mean(img);
                assert!(
                    (0.95 * b..=1.03 * b).contains(&l),
                    "variant {v} tier {t}: {l} against bare {b}"
                );
                // And where it lies, plainly olive green: green over red,
                // red over blue.
                let n = s.iter().filter(|&&x| x).count() as f32;
                let [r, g, bl] = [0, 1, 2].map(|c| {
                    img.pixels
                        .iter()
                        .zip(s)
                        .filter(|&(_, &x)| x)
                        .map(|(p, _)| f32::from(p[c]))
                        .sum::<f32>()
                        / n
                });
                assert!(
                    g > r + 2.0 && r > bl + 5.0,
                    "variant {v} tier {t}: moss {r} {g} {bl}"
                );
            }
        }
    }
    #[test]
    fn masonry_shares_its_edge_stones_between_variants() {
        let a = Masonry::new(10, 0.3, (14.0, 34.0), 0.2, 5, 6);
        let b = Masonry::new(10, 0.3, (14.0, 34.0), 0.2, 5, 7);
        for i in 0..400u32 {
            let y = rand(i, 0, 3) * S;
            // Within a few units of either side edge, both are the same
            // stone.
            let x = (rand(i, 1, 3) - 0.5) * 5.0;
            let (ca, _, _) = a.locate(x, y);
            let (cb, _, _) = b.locate(x, y);
            assert_eq!(ca.id, cb.id);
            assert!((ca.dl - cb.dl).abs() < 1e-3 && (ca.dt - cb.dt).abs() < 1e-3);
            // And the layout repeats every texture.
            let (cc, _, _) = a.locate(x + S, y - S);
            assert_eq!(ca.id, cc.id);
        }
    }
}
