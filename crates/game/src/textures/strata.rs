//! The surfaces of the deeper places, a set of seven for each: three walls,
//! three floors and a ceiling. The Cellars at the top keep the brown brick
//! and flags of [`world`](super::world).
//!
//! - The **Crypt**: big pale dressed blocks with hair-thin joints under a
//!   carved band, a floor of dark crazy paving inlaid with pale bands, a
//!   ceiling of plain slabs.
//! - The **Caves**: living rock in flat broken shards, mossy low down, over
//!   gravel and trodden earth.
//! - The **Burning Deep**: black blocks split by heat, basalt slabs with a
//!   dull glow down a few of their cracks, a sooted roof.
//!
//! They are painted as the first set is (a height field, lit from the upper
//! left, its hollows darkened, then stains), and their variants fit together
//! by the same rule: whatever a variant has of its own keeps clear of the
//! edges it shares, so any variant meets any other, at the sides for a wall
//! and on every side for a floor.
//!
//! A wall stands one and a half tiles high and its picture is one tile, the
//! foot of the picture at the floor: the lower half of the picture shows
//! again above the upper. So what belongs in one place only (the Crypt's
//! band) lies in the picture's upper half.

use std::f32::consts::{PI, SQRT_2};

use super::{
    world::{Flags, Masonry, arris, dull, grit, lit, worley},
    *,
};

/// The palette's Molten: the glow of molten rock.
const MOLTEN: [f32; 3] = [0.725, 0.333, 0.196];

/// One variant of a surface: where its random numbers come from.
#[derive(Clone, Copy)]
struct Variant {
    /// The seed all variants of the surface share.
    shared: u32,
    /// The variant's own seed.
    own: u32,
    /// Whether it meets its neighbours top and bottom too (a floor), not
    /// only at the sides (a wall).
    floor: bool,
}

impl Variant {
    fn wall(seed: u32, variant: u32) -> Self {
        Variant {
            shared: seed,
            own: hash(seed, variant, 0x57a7),
            floor: false,
        }
    }

    fn floor(seed: u32, variant: u32) -> Self {
        Variant {
            floor: true,
            ..Variant::wall(seed, variant)
        }
    }

    /// Seed `n` of the fields every variant shares.
    fn k(&self, n: u32) -> u32 {
        self.shared.wrapping_mul(97).wrapping_add(n)
    }

    /// How much of the variant's own shows: none near the edges it shares.
    fn own_part(&self, x: f32, y: f32) -> f32 {
        let (x, y) = (x.rem_euclid(S), y.rem_euclid(S));
        let mut d = x.min(S - x);
        if self.floor {
            d = d.min(y.min(S - y));
        }
        smoothstep(6.0, 28.0, d)
    }

    /// Fractal noise number `n`, the variant's own but for the shared edges.
    fn stain(&self, x: f32, y: f32, f: u32, octaves: u32, n: u32) -> f32 {
        let t = self.own_part(x, y);
        let field = |seed: u32| fbm(x, y, f, octaves, seed);
        if t <= 0.0 {
            field(self.k(n))
        } else if t >= 1.0 {
            field(self.own.wrapping_add(n))
        } else {
            lerp(field(self.k(n)), field(self.own.wrapping_add(n)), t)
        }
    }

    /// The seed of cell (`i`, `j`) of an `nx` by `ny` grid: the shared one
    /// for the two rings of cells nearest a shared edge, which are all that
    /// can be felt there.
    fn cell_seed(&self, i: u32, j: u32, nx: u32, ny: u32) -> u32 {
        let near = |i: u32, n: u32| i < 2 || i + 2 >= n;
        if near(i, nx) || (self.floor && near(j, ny)) {
            self.shared
        } else {
            self.own
        }
    }
}

/// Where a point falls among straight-edged shards (a Voronoi diagram).
struct Shard {
    /// A number for the shard.
    id: u32,
    /// Distance to the shard's nearest edge.
    edge: f32,
    /// The point's offset from the shard's heart.
    dx: f32,
    dy: f32,
}

/// Straight-edged shards, `nx` by `ny` of them, tiling both ways: broken
/// rock, crazy paving, pebbles. Unequal counts flatten them. `salt` sets one
/// layout of a surface apart from another.
fn shards(v: &Variant, x: f32, y: f32, nx: u32, ny: u32, salt: u32) -> Shard {
    let (cx, cy) = (S / nx as f32, S / ny as f32);
    let (ix, iy) = ((x / cx).floor() as i32, (y / cy).floor() as i32);
    let mut hearts = [(0.0f32, 0.0f32, 0u32); 9];
    let (mut near, mut best) = (0, f32::MAX);
    for (n, heart) in hearts.iter_mut().enumerate() {
        let (gx, gy) = (ix + n as i32 % 3 - 1, iy + n as i32 / 3 - 1);
        let wx = gx.rem_euclid(nx as i32) as u32;
        let wy = gy.rem_euclid(ny as i32) as u32;
        let seed = v.cell_seed(wx, wy, nx, ny) ^ salt.wrapping_mul(0x9e37_79b1);
        let id = hash(wx, wy, seed);
        let px = gx as f32 + 0.15 + 0.7 * rand(id, 0, 1) - x / cx;
        let py = gy as f32 + 0.15 + 0.7 * rand(id, 1, 1) - y / cy;
        *heart = (px, py, id);
        let d = px * px + py * py;
        if d < best {
            (near, best) = (n, d);
        }
    }
    let (ax, ay, id) = hearts[near];
    let mut edge = f32::MAX;
    for (n, &(bx, by, _)) in hearts.iter().enumerate() {
        if n != near {
            let (nx, ny) = (bx - ax, by - ay);
            let half = 0.5 * ((ax + bx) * nx + (ay + by) * ny);
            // Measured in cells so far; the edge's distance is in units.
            edge = edge.min(half / (nx / cx).hypot(ny / cy).max(1e-4));
        }
    }
    Shard {
        id,
        edge: edge.max(0.0),
        dx: -ax * cx,
        dy: -ay * cy,
    }
}

/// One point of a surface: how high it stands, its colour before any light,
/// and how much it glows of itself.
#[derive(Clone, Copy)]
struct Point {
    h: f32,
    col: [f32; 3],
    glow: f32,
}

/// Paints a surface point by point, lit from the upper left. `dark` is the
/// light left on a slope turned away, and `hollow` how far the ground that
/// lies lower than what is round it falls into shadow.
fn carve(dark: f32, hollow: f32, at: impl Fn(f32, f32) -> Point) -> Image {
    let n = SIZE as usize;
    let points: Vec<Point> = (0..n * n)
        .map(|i| at((i % n) as f32 * UNIT, (i / n) as f32 * UNIT))
        .collect();
    let height: Vec<f32> = points.iter().map(|p| p.h).collect();
    let round = blurred(&blurred(&height, 5), 5);
    Image::from_fn(SIZE, SIZE, |px, py| {
        let (x, y) = (px as usize, py as usize);
        let p = points[y * n + x];
        let right = height[y * n + (x + 1) % n];
        let below = height[(y + 1) % n * n + x];
        let shade = lit(p.h, right, below, dark).min(1.32);
        let sunk = (round[y * n + x] - p.h).clamp(-0.5, 1.2);
        let lit = scale(p.col, shade * (1.0 - hollow * sunk));
        pixel(mix(lit, MOLTEN, p.glow))
    })
}

/// A square field averaged over boxes `r` pixels either way, wrapping.
fn blurred(field: &[f32], r: usize) -> Vec<f32> {
    let n = SIZE as usize;
    // Averages along the rows and turns the field, so twice does both ways.
    let pass = |src: &[f32]| {
        let mut out = vec![0.0; n * n];
        for y in 0..n {
            let row = &src[y * n..(y + 1) * n];
            let mut sum: f32 = (0..=2 * r).map(|i| row[(n + i - r) % n]).sum();
            for x in 0..n {
                out[x * n + y] = sum / (2 * r + 1) as f32;
                sum += row[(x + r + 1) % n] - row[(n + x - r) % n];
            }
        }
        out
    };
    pass(&pass(field))
}

/// Small pits: how deep the surface is pocked at a point, 0 to 1, with
/// about `share` of an `n` by `n` grid's cells holding one.
fn pits(x: f32, y: f32, n: u32, share: f32, seed: u32) -> f32 {
    let p = worley(x, y, n, seed);
    if rand(p.id, 0, 12) > share {
        return 0.0;
    }
    let r = 0.5 + 0.9 * rand(p.id, 1, 12);
    1.0 - smoothstep(0.3 * r, r, p.f1)
}

// ---------------------------------------------------------------------------
// The Crypt.

/// How tall the carved band is, from the top of the picture down.
const BAND: f32 = 23.0;

/// How the carved band stands at `x` along and `v` down it: a roll along
/// either side, and between them two strands plaited round a row of pellets.
/// Four turns to a tile, so it runs on from one to the next.
fn plait(x: f32, v: f32) -> f32 {
    let bump = |d: f32, r: f32| (1.0 - (d / r).powi(2)).max(0.0).sqrt();
    let turn = x / S * 4.0 * TAU;
    let mid = 0.5 * BAND;
    let mut h = 0.35;
    for side in [1.0, -1.0] {
        let slope = 4.0 * side * turn.cos() * 4.0 * TAU / S;
        let d = (v - mid - 4.0 * side * turn.sin()) / slope.hypot(1.0);
        // One passes over the other, turn and turn about.
        h = f32::max(h, 0.35 + bump(d, 1.75) * (1.15 + 0.35 * side * turn.cos()));
    }
    let along = (x + 8.0).rem_euclid(16.0) - 8.0;
    let pellet = (along.abs() - 8.0).hypot(v - mid);
    h = h.max(0.35 + 1.0 * bump(pellet, 1.5));
    let edge = (v - 2.6).abs().min((BAND - 2.6 - v).abs());
    h.max(0.35 + 1.5 * bump(edge, 2.2))
}

fn crypt_stone(id: u32) -> [f32; 3] {
    let base = mix(ASH, BONE, 0.1 + 0.4 * rand(id, 10, 21));
    scale(dull(base, 0.25), 0.68 + 0.1 * rand(id, 11, 21))
}

/// Big dressed blocks, three courses to a tile and about two to a course,
/// worked flat with a chiselled margin, the joints a hair wide. Above them
/// the band, its carving worn soft in places; from it long dark stains run
/// down the wall.
fn crypt(variant: u32) -> Image {
    let v = Variant::wall(0xc4b7, variant);
    let lay = Masonry::new(3, 0.06, (52.0, 72.0), 0.0, v.shared, v.own);
    let squash = (S - BAND) / S;
    carve(0.25, 0.3, move |x, y| {
        let wx = x + 0.9 * (noise(x, y, 8, v.k(1)) - 0.5);
        let wy = (y + 0.8 * (noise(x, y, 8, v.k(2)) - 0.5)).rem_euclid(S);
        let chip = 1.6 * smoothstep(0.6, 0.85, fbm(x, y, 24, 3, v.k(3)));
        let gap = 0.55 * noise(x, y, 16, v.k(4)) - 0.1;
        let worn = v.stain(x, y, 5, 3, 5);
        let coarse = fbm(x, y, 16, 4, v.k(6));
        let fine = grit(x, y, v.k(7));

        let (id, inner, mut face);
        if wy < BAND {
            // The band is cut from long stones, jointed like the rest.
            let joint = |at: f32| wrap_delta(wx, at).abs();
            id = hash(u32::from((45.0..109.0).contains(&wx)), 1, v.shared);
            inner = joint(45.0).min(joint(109.0)).min(wy).min(BAND - wy) - gap - 0.5 * chip;
            let carving = plait(wx, wy) - 1.0;
            face = 1.5 + 1.4 * carving * (1.0 - 0.6 * smoothstep(0.55, 0.75, worn));
            face += 0.5 * (coarse - 0.5);
        } else {
            let (mut cell, ..) = lay.locate(wx, (wy - BAND) / squash);
            cell.dt *= squash;
            cell.db *= squash;
            id = cell.id;
            inner = cell.inner(1.5) - gap - chip;
            // Tooled in slanting strokes inside a smooth margin.
            let slant = if rand(id, 1, 5) < 0.5 { 1.0 } else { -1.0 };
            let strokes = noise2(x + slant * y, y, 64, 4, v.k(8)) - 0.5;
            let inside = smoothstep(3.0, 4.2, inner);
            face = 1.55 + 0.12 * inside + 0.3 * strokes * inside * (1.0 - worn);
            face += 0.9 * (coarse - 0.5) * (0.4 + worn);
            // A few blocks have cracked through.
            if rand(id, 2, 5) < 0.3 {
                let line = cell.dl - cell.w * (0.35 + 0.3 * rand(id, 3, 5))
                    + 26.0 * (fbm(x, y, 6, 4, v.k(9)) - 0.5);
                face -= 0.8 * (1.0 - smoothstep(0.2, 0.9, line.abs()));
            }
        }
        face += 0.12 * fine - 0.4 * pits(x, y, 32, 0.12, v.k(10));
        let stone = arris(inner, 1.0) * face;
        let fill = 0.8 + 0.2 * fine;

        let on = smoothstep(-0.05, 0.15, stone - fill);
        let own = crypt_stone(id);
        let mut col = scale(own, 0.86 + 0.28 * coarse);
        col = mix(scale(mix(own, UMBER, 0.4), 0.55), col, on);
        // Old water: runs from under the band, browned at their edges.
        let down = (wy - BAND).rem_euclid(S) / (S - BAND);
        let runs = noise2(x + 5.0 * (worn - 0.5), y, 26, 1, v.k(11)) + 0.35 * (coarse - 0.5);
        let reach = 0.35 + 0.65 * noise2(x, 0.0, 13, 1, v.k(12));
        let run = smoothstep(0.52, 0.8, runs) * (1.0 - smoothstep(0.4 * reach, reach, down));
        col = mix(col, scale(mix(UMBER, SLATE, 0.45), 0.9), 0.55 * run);
        // Broad stains, ochre and grey, and grime in every low place.
        let rust = smoothstep(0.5, 0.75, v.stain(x, y, 4, 3, 13));
        col = mix(col, scale(OCHRE, 0.78), 0.3 * rust);
        let damp = smoothstep(0.45, 0.72, v.stain(x, y, 3, 4, 14));
        col = mix(col, scale(SLATE, 0.8), 0.5 * damp);
        let grime = smoothstep(1.7, 0.6, stone) * fbm(x, y, 12, 3, v.k(15));
        col = mix(col, scale(UMBER, 0.75), 0.7 * grime);
        Point {
            h: stone.max(fill),
            col,
            glow: 0.0,
        }
    })
}

pub fn crypt_wall() -> Image {
    crypt(0)
}

pub fn crypt_wall_2() -> Image {
    crypt(1)
}

pub fn crypt_wall_3() -> Image {
    crypt(2)
}

/// Half the width of the pale bands in the Crypt's floor.
const INLAY: f32 = 4.6;

/// Dark crazy paving, crossed slantwise by bands of pale stone that meet at
/// the middle of each side of the tile, so that over a room they run on as
/// one lattice. Pieces of the bands are cracked, sunk or gone.
fn crypt_paving(variant: u32) -> Image {
    let v = Variant::floor(0xc4f1, variant);
    carve(0.5, 0.3, move |x, y| {
        let wx = x + 1.3 * (noise(x, y, 8, v.k(1)) - 0.5);
        let wy = y + 1.3 * (noise(x, y, 8, v.k(2)) - 0.5);
        let gap = 0.9 * fbm(x, y, 12, 2, v.k(3)) - 0.2;
        let chip = 1.2 * smoothstep(0.6, 0.85, fbm(x, y, 24, 3, v.k(4)));
        let coarse = fbm(x, y, 16, 4, v.k(5));
        let fine = grit(x, y, v.k(6));

        // Across each of the two ways the bands run, and along it from the
        // crossing.
        let rising = wrap_delta(wx + wy, 0.5 * S) / SQRT_2;
        let falling = wrap_delta(wx - wy, 0.5 * S) / SQRT_2;
        let (across, along) = if rising.abs() < falling.abs() {
            (rising.abs(), falling)
        } else {
            (falling.abs(), rising)
        };
        let (id, inner, pale);
        if across < INLAY {
            pale = 1.0;
            let from_side = INLAY - across;
            if along.abs() < INLAY {
                // The square where two bands cross, on the tile's edge.
                id = hash(0, 0, v.shared);
                inner = from_side.min(INLAY - along.abs());
            } else {
                // Lengths of band between crossings, of the variant's own.
                let run = along.rem_euclid(S / SQRT_2) - INLAY;
                let long = S / SQRT_2 - 2.0 * INLAY;
                let half = |c: f32| u32::from(c.rem_euclid(S) > 0.5 * S);
                let side = 2 * half(wx) + half(wy);
                let cut = |i: u32| {
                    let shift = 0.3 * (rand(i, side, v.own) - 0.5);
                    (i as f32 + if i.is_multiple_of(4) { 0.0 } else { shift }) * 0.25 * long
                };
                let piece = (1..4).filter(|&i| run >= cut(i)).count() as u32;
                id = hash(piece + 1, side, v.own);
                inner = from_side.min(run - cut(piece)).min(cut(piece + 1) - run);
            }
        } else {
            pale = 0.0;
            let s = shards(&v, wx, wy, 6, 6, 1);
            id = s.id;
            inner = s.edge.min(across - INLAY);
        }
        let inner = inner - gap - chip;
        let sunk = 0.35 * rand(id, 1, 5) + 0.7 * pale * f32::from(rand(id, 2, 5) < 0.07);
        let mut face = 1.35 - sunk + 0.5 * (coarse - 0.5) + 0.1 * fine;
        face -= 0.3 * pits(x, y, 32, 0.15, v.k(7));
        // Some of the paving has cracked again underfoot.
        if rand(id, 3, 5) < 0.3 {
            let line = v.stain(x, y, 6, 3, 8) - 0.5;
            face -= 0.6 * (1.0 - smoothstep(0.004, 0.018, line.abs()));
        }
        let stone = arris(inner, 1.2) * face;
        let fill = 0.5 + 0.35 * (coarse - 0.5) + 0.2 * fine;
        let on = smoothstep(-0.05, 0.12, stone - fill);

        let tone = rand(id, 10, 22);
        let own = if pale > 0.0 {
            scale(
                dull(mix(ASH, BONE, 0.6 * tone), 0.2),
                0.74 + 0.12 * rand(id, 11, 22),
            )
        } else {
            let cold = mix(SLATE, scale(UMBER, 1.1), 0.7 * tone);
            scale(dull(cold, 0.3), 0.88 + 0.3 * rand(id, 11, 22))
        };
        let mut col = scale(own, 0.8 + 0.4 * coarse);
        col = mix(scale(dull(UMBER, 0.35), 0.75 + 0.4 * coarse), col, on);
        let tread = v.stain(x, y, 3, 4, 9);
        col = scale(col, 0.86 + 0.28 * smoothstep(0.3, 0.7, tread));
        let grime = smoothstep(0.46, 0.72, v.stain(x, y, 5, 4, 10));
        col = mix(col, scale(mix(UMBER, SLATE, 0.3), 0.72), 0.6 * grime);
        Point {
            h: stone.max(fill),
            col,
            glow: 0.0,
        }
    })
}

pub fn crypt_floor() -> Image {
    crypt_paving(0)
}

pub fn crypt_floor_2() -> Image {
    crypt_paving(1)
}

pub fn crypt_floor_3() -> Image {
    crypt_paving(2)
}

/// Plain slabs the width of half a tile and more, laid flat overhead: only
/// their thin joints and the stains that have come through.
pub fn crypt_ceiling() -> Image {
    let v = Variant::wall(0xc4ce, 0);
    let lay = Masonry::new(2, 0.05, (60.0, 74.0), 0.0, v.shared, v.own);
    carve(0.3, 0.3, move |x, y| {
        let wx = x + 0.9 * (noise(x, y, 8, v.k(1)) - 0.5);
        let wy = y + 0.9 * (noise(x, y, 8, v.k(2)) - 0.5);
        let (cell, ..) = lay.locate(wx, wy);
        let chip = 2.0 * smoothstep(0.62, 0.85, fbm(x, y, 20, 3, v.k(3)));
        let coarse = fbm(x, y, 12, 5, v.k(4));
        let fine = grit(x, y, v.k(5));
        let inner = cell.inner(1.5) - 0.3 - 0.5 * noise(x, y, 16, v.k(6)) - chip;
        let face = 1.5 + 1.1 * (coarse - 0.5) + 0.13 * fine - 0.4 * pits(x, y, 32, 0.12, v.k(7));
        let stone = arris(inner, 1.6) * face;
        let fill = 0.5 + 0.2 * fine;
        let on = smoothstep(-0.05, 0.15, stone - fill);
        let own = scale(crypt_stone(cell.id), 0.7);
        let mut col = mix(scale(own, 0.5), scale(own, 0.8 + 0.4 * coarse), on);
        // Water rings and lamp soot.
        let seep = fbm(x, y, 3, 4, v.k(8));
        let ring = 1.0 - smoothstep(0.0, 0.03, (seep - 0.57).abs());
        col = mix(col, scale(SLATE, 0.62), 0.6 * smoothstep(0.52, 0.62, seep));
        col = mix(col, scale(OCHRE, 0.5), 0.35 * ring);
        col = mix(
            col,
            scale(SOOT, 1.5),
            0.6 * smoothstep(0.45, 0.72, fbm(x, y, 2, 4, v.k(9))),
        );
        Point {
            h: stone.max(fill),
            col,
            glow: 0.0,
        }
    })
}

// ---------------------------------------------------------------------------
// The Caves.

/// Broken rock: shards at two sizes, `wide` by `tall` of the big ones to a
/// tile, each face lying at its own slant, so that light catches them one by
/// one and only their steps show between them. Returns the height, a number
/// for the big shard, one for the small, and how deep in a crack the point
/// is.
fn broken(v: &Variant, x: f32, y: f32, wide: u32, tall: u32, lean: f32) -> (f32, u32, u32, f32) {
    let wander = |amp: f32, f: u32, n: u32| amp * (fbm(x, y, f, 3, v.k(n)) - 0.5);
    let wx = x + wander(22.0, 4, 60) + wander(3.0, 24, 61);
    let wy = y + wander(22.0, 4, 62) + wander(3.0, 24, 63);
    let big = shards(v, wx, wy, wide, tall, 1);
    let small = shards(v, wx, wy, 2 * wide - 1, 2 * tall - 3, 2);
    let slant = |s: &Shard, k: f32| {
        let (a, b) = (rand(s.id, 2, 3) - 0.5, rand(s.id, 3, 3) - 0.5);
        k * (a * s.dx + 1.4 * b * s.dy)
    };
    let mut h = 2.6 * rand(big.id, 1, 3) + slant(&big, 0.24 * lean);
    h += 1.1 * rand(small.id, 1, 3) + slant(&small, 0.4 * lean);
    // Here and there the rock has parted between two shards.
    let parted = smoothstep(0.42, 0.6, fbm(x, y, 6, 2, v.k(64)));
    let wide = 0.5 + 1.1 * parted;
    let crack = parted * (1.0 - smoothstep(0.2 * wide, wide, big.edge));
    (h - 1.1 * crack, big.id, small.id, crack)
}

/// Living rock: flat shards in layers that rise, dip and break off, with no
/// line running straight or far. Damp has come through it, and moss has
/// taken the ledges low down.
fn cave(variant: u32) -> Image {
    let v = Variant::wall(0xca7e, variant);
    carve(0.38, 0.25, move |x, y| {
        let (mut h, big, small, crack) = broken(&v, x, y, 5, 11, 1.0);
        let coarse = fbm(x, y, 12, 5, v.k(1));
        let fine = grit(x, y, v.k(2));
        // The bedding shows as thin lines, following the layers.
        let bed = y + 26.0 * (fbm(x, y, 4, 3, v.k(62)) - 0.5);
        let grain = noise2(x, bed, 5, 48, v.k(3)) - 0.5;
        h += 1.5 * (coarse - 0.5) + 0.95 * grain + 0.17 * fine;
        h -= 0.4 * pits(x, y, 32, 0.15, v.k(4));

        let tone = rand(big, 10, 23);
        let mut col = mix(SLATE, mix(UMBER, OLIVE, 0.55), 0.25 + 0.6 * tone);
        col = scale(dull(col, 0.15), 1.1 + 0.32 * rand(small, 10, 23));
        col = scale(col, 0.75 + 0.5 * coarse + 0.3 * grain);
        let ochre = smoothstep(0.52, 0.75, v.stain(x, y, 4, 3, 5));
        col = mix(col, scale(BARK, 0.95), 0.4 * ochre);
        // Damp: dark sheets of it, a third of a tile across.
        let damp = smoothstep(0.45, 0.68, v.stain(x, y, 3, 4, 6));
        col = mix(col, scale(mix(col, SLATE, 0.3), 0.66), 0.6 * damp);
        col = mix(col, scale(SOOT, 1.4), 0.45 * crack);
        // Moss on what stands out near the foot, thinning upwards. Just
        // over the wrap it ends raggedly: the picture's foot also shows
        // a tile up.
        let low = smoothstep(0.42, 0.85, y / S) * (1.0 - smoothstep(0.86, 1.0, y / S));
        let patch = v.stain(x, y, 5, 4, 7) + 0.3 * (low - 1.0) + 0.07 * (fine + coarse - 0.5);
        let moss = smoothstep(0.44, 0.54, patch);
        let tuft = fbm(x, y, 48, 2, v.k(8));
        let green = scale(dull(mix(MOSS, OLIVE, 0.7 * tuft), 0.25), 0.6 + 0.7 * tuft);
        col = mix(col, green, 0.8 * moss);
        h += moss * (0.4 + 0.9 * (tuft - 0.5));
        Point { h, col, glow: 0.0 }
    })
}

pub fn cave_wall() -> Image {
    cave(0)
}

pub fn cave_wall_2() -> Image {
    cave(1)
}

pub fn cave_wall_3() -> Image {
    cave(2)
}

/// Trodden earth with gravel in it: stones of three sizes, bedded deep where
/// feet have gone and lying thick where they have not.
fn cave_ground(variant: u32) -> Image {
    let v = Variant::floor(0xca6f, variant);
    carve(0.45, 0.3, move |x, y| {
        let coarse = fbm(x, y, 12, 5, v.k(1));
        let fine = grit(x, y, v.k(2));
        let thick = v.stain(x, y, 4, 3, 3);
        let mut h = 2.4 * (v.stain(x, y, 5, 3, 4) - 0.5) + 2.0 * (coarse - 0.5) + 0.32 * fine;
        let dry = smoothstep(0.35, 0.68, v.stain(x, y, 3, 3, 5));
        let earth = dull(
            mix(
                scale(mix(UMBER, OLIVE, 0.25), 1.12),
                mix(BARK, OLIVE, 0.5),
                dry,
            ),
            0.2,
        );
        let mut col = scale(earth, 0.82 + 0.6 * coarse + 0.4 * fine);

        let wx = x + 1.6 * (noise(x, y, 32, v.k(6)) - 0.5);
        let wy = y + 1.6 * (noise(x, y, 32, v.k(7)) - 0.5);
        for (n, salt, share) in [(40, 3, 0.75), (22, 2, 0.5), (11, 1, 0.22)] {
            let s = shards(&v, wx, wy, n, n, salt);
            let cell = S / n as f32;
            // How likely a stone is here, from its own heart's ground.
            if rand(s.id, 4, 4) > share * (0.25 + 1.5 * smoothstep(0.35, 0.65, thick)) {
                continue;
            }
            // A pebble: the shard's own corners, rounded off, cut down to
            // a stone's size and turned.
            let turn = PI * rand(s.id, 5, 4);
            let (a, b) = (
                s.dx * turn.cos() + s.dy * turn.sin(),
                s.dy * turn.cos() - s.dx * turn.sin(),
            );
            let r = cell * (0.34 + 0.2 * rand(s.id, 6, 4));
            let out = 1.0 - (a / r).hypot(b / (r * (0.6 + 0.35 * rand(s.id, 7, 4))));
            let inside = (out * r).min(s.edge - 0.15);
            if inside <= 0.0 {
                continue;
            }
            let dome = arris(inside, 0.45 * r) * (0.35 + 0.17 * cell);
            let top = h.min(0.6) + dome - 0.25 * rand(s.id, 8, 4) + 0.12 * fine;
            if top <= h {
                continue;
            }
            h = top;
            let pick = rand(s.id, 10, 24);
            let stone = if pick < 0.5 {
                mix(mix(SLATE, UMBER, 0.25), ASH, 0.45 * rand(s.id, 11, 24))
            } else if pick < 0.8 {
                mix(UMBER, OCHRE, 0.55)
            } else {
                scale(SLATE, 0.7)
            };
            let bedded = smoothstep(0.0, 0.3 * r, inside);
            let own = scale(
                dull(stone, 0.2),
                0.7 + 0.35 * coarse + 0.12 * rand(s.id, 12, 24),
            );
            col = mix(scale(col, 0.62), mix(own, earth, 0.3), bedded);
        }
        let damp = smoothstep(0.5, 0.72, v.stain(x, y, 3, 4, 8));
        col = mix(col, scale(mix(col, MOSS, 0.25), 0.68), 0.7 * damp);
        Point { h, col, glow: 0.0 }
    })
}

pub fn cave_floor() -> Image {
    cave_ground(0)
}

pub fn cave_floor_2() -> Image {
    cave_ground(1)
}

pub fn cave_floor_3() -> Image {
    cave_ground(2)
}

/// Rough rock overhead: blunt lumps and hollows rather than layers, darker
/// than the walls, wet in places.
pub fn cave_ceiling() -> Image {
    let v = Variant::wall(0xcace, 0);
    carve(0.3, 0.22, move |x, y| {
        let (mut h, big, _, crack) = broken(&v, x, y, 5, 5, 0.9);
        let coarse = fbm(x, y, 10, 5, v.k(1));
        h += 2.4 * (coarse - 0.5) + 0.18 * grit(x, y, v.k(2));
        let mut col = mix(SLATE, UMBER, 0.2 + 0.6 * rand(big, 10, 25));
        col = scale(dull(col, 0.2), (0.7 + 0.6 * coarse) * 0.92);
        let wet = smoothstep(0.45, 0.7, fbm(x, y, 3, 4, v.k(3)));
        col = mix(col, scale(mix(col, MOSS, 0.4), 0.6), 0.7 * wet);
        col = mix(col, scale(SOOT, 1.1), 0.6 * crack);
        Point { h, col, glow: 0.0 }
    })
}

// ---------------------------------------------------------------------------
// The Burning Deep.

/// The scorched stone's colour: char, a breath of burnt red in some.
fn burnt(id: u32) -> [f32; 3] {
    let char = mix(
        scale(SLATE, 0.68),
        scale(UMBER, 0.95),
        0.7 * rand(id, 10, 26),
    );
    let red = mix(char, [0.25, 0.165, 0.13], 0.4 * rand(id, 11, 26).powi(2));
    scale(red, 1.12 + 0.3 * rand(id, 12, 26))
}

/// Great blocks, three uneven courses to a tile, black with fire and split by it:
/// each has cracked into a web of its own whose pieces have shifted, and
/// where a face has flaked away the stone shows ashen.
fn deep(variant: u32) -> Image {
    let v = Variant::wall(0xdee9, variant);
    let lay = Masonry::new(3, 0.45, (46.0, 88.0), 0.0, v.shared, v.own);
    carve(0.25, 0.3, move |x, y| {
        let wx = x + 7.0 * (fbm(x, y, 6, 4, v.k(1)) - 0.5);
        let wy = y + 9.0 * (fbm(x, y, 6, 4, v.k(2)) - 0.5);
        let (cell, ..) = lay.locate(wx, wy);
        let coarse = fbm(x, y, 12, 5, v.k(3));
        let fine = grit(x, y, v.k(4));
        let chip = 3.0 * smoothstep(0.55, 0.85, fbm(x, y, 16, 3, v.k(5)));
        let inner = cell.inner(3.5) - 0.1 - 1.1 * noise(x, y, 12, v.k(6)) - chip;

        // The web: the block's own, so every variant with the block has it.
        let web = Variant {
            shared: cell.id,
            own: cell.id,
            floor: false,
        };
        let jag = 9.0 * (fbm(x, y, 14, 4, v.k(7)) - 0.5);
        let s = shards(&web, x + jag, y - jag, 7, 7, 1);
        let open = smoothstep(0.35, 0.7, fbm(x, y, 6, 3, v.k(8)));
        let split = (0.35 + 0.65 * open) * (1.0 - smoothstep(0.2 * open, 0.4 + 0.8 * open, s.edge));
        let mut face = 2.1 + 0.7 * (rand(s.id, 1, 6) - 0.5) + 1.0 * (coarse - 0.5) + 0.14 * fine;
        face += 0.08 * ((rand(s.id, 2, 6) - 0.5) * s.dx + (rand(s.id, 3, 6) - 0.5) * s.dy);
        face -= 1.3 * split;
        let flake = f32::from(rand(s.id, 4, 6) < 0.16) * smoothstep(0.6, 1.4, s.edge);
        face -= 0.5 * flake;
        let stone = arris(inner, 2.2) * face;
        let fill = 0.35 + 0.5 * (coarse - 0.5) + 0.2 * fine;
        let on = smoothstep(-0.05, 0.15, stone - fill);

        let own = scale(burnt(cell.id), 0.88 + 0.24 * rand(s.id, 5, 6));
        let mut col = scale(own, 0.7 + 0.6 * coarse);
        col = mix(
            col,
            scale(mix(ASH, BARK, 0.4), 0.72),
            0.55 * flake * (0.4 + coarse),
        );
        col = mix(scale(SOOT, 0.95), col, on * (1.0 - 0.7 * split));
        // Ash has settled pale, soot has licked up black.
        let ash = smoothstep(0.52, 0.76, v.stain(x, y, 5, 4, 9));
        col = mix(col, scale(ASH, 0.55), 0.35 * ash * on);
        let licks = 0.6 * v.stain(x, y, 3, 4, 10) + 0.4 * noise2(x, y, 10, 2, v.k(11));
        col = mix(col, scale(SOOT, 1.25), 0.72 * smoothstep(0.46, 0.68, licks));
        Point {
            h: stone.max(fill),
            col,
            glow: 0.0,
        }
    })
}

pub fn deep_wall() -> Image {
    deep(0)
}

pub fn deep_wall_2() -> Image {
    deep(1)
}

pub fn deep_wall_3() -> Image {
    deep(2)
}

/// Big slabs of basalt, close laid, crazed by heat. Long cracks run across
/// slab and joint alike, most of them dead; down a few the rock beneath
/// still shows, dull red.
fn deep_slabs(variant: u32) -> Image {
    let v = Variant::floor(0xdef1, variant);
    let lay = Flags::new(5, (2, 2), v.shared, v.own);
    carve(0.5, 0.3, move |x, y| {
        let wx = x + 1.8 * (noise(x, y, 8, v.k(1)) - 0.5);
        let wy = y + 1.8 * (noise(x, y, 8, v.k(2)) - 0.5);
        let (cell, ..) = lay.locate(wx, wy);
        let coarse = fbm(x, y, 12, 5, v.k(3));
        let fine = grit(x, y, v.k(4));
        let chip = 1.8 * smoothstep(0.6, 0.85, fbm(x, y, 20, 3, v.k(5)));
        let inner = cell.inner(2.0) - 0.2 - 0.6 * noise(x, y, 12, v.k(6)) - chip;

        let jag = |n: u32| 9.0 * (fbm(x, y, 8, 4, v.k(n)) - 0.5);
        let s = shards(&v, x + jag(7), y + jag(8), 6, 6, 1);
        let life = v.stain(x, y, 4, 2, 9);
        let open = smoothstep(0.4, 0.62, life);
        let crack = open * (1.0 - smoothstep(0.25, 0.95, s.edge));

        let mut face = 1.5 + 0.35 * (rand(cell.id, 1, 6) - 0.5) + 0.7 * (coarse - 0.5);
        face += 0.1 * fine - 0.35 * pits(x, y, 40, 0.3, v.k(10));
        let stone = arris(inner, 1.5) * face - 1.1 * crack;
        let fill = 0.4 + 0.2 * fine - 0.4 * crack;
        let on = smoothstep(-0.05, 0.15, stone - fill);

        let mut col = scale(burnt(cell.id), 1.05 * (0.72 + 0.56 * coarse));
        col = mix(scale(SOOT, 1.0), col, on);
        let ash = smoothstep(0.5, 0.75, v.stain(x, y, 4, 4, 11));
        col = mix(col, scale(ASH, 0.5), 0.35 * ash * on);
        let soot = smoothstep(0.48, 0.72, v.stain(x, y, 3, 4, 12));
        col = mix(col, scale(SOOT, 1.3), 0.6 * soot);
        col = mix(col, scale(SOOT, 0.8), 0.8 * crack);

        // Alive only along the middle of the widest, and unevenly; and not
        // near the edges, where every tile would glow in the same place.
        let hot = v.own_part(x, y)
            * smoothstep(0.6, 0.76, life)
            * smoothstep(0.3, 0.6, fbm(x, y, 16, 2, v.k(13)));
        let glow = hot * (1.0 - smoothstep(0.1, 0.75, s.edge));
        let warmth = hot * (1.0 - smoothstep(0.0, 4.5, s.edge));
        col = mix(col, scale(MOLTEN, 0.45), 0.3 * warmth);
        Point {
            h: stone.max(fill),
            col,
            glow: 0.85 * glow,
        }
    })
}

pub fn deep_floor() -> Image {
    deep_slabs(0)
}

pub fn deep_floor_2() -> Image {
    deep_slabs(1)
}

pub fn deep_floor_3() -> Image {
    deep_slabs(2)
}

/// Rock roofed in soot: the lumps of it blurred by a black crust that has
/// scaled off in places down to burnt stone.
pub fn deep_ceiling() -> Image {
    let v = Variant::wall(0xdece, 0);
    carve(0.3, 0.25, move |x, y| {
        let (mut h, big, small, crack) = broken(&v, x, y, 5, 5, 0.7);
        let coarse = fbm(x, y, 10, 5, v.k(1));
        h = 0.7 * h + 1.8 * (coarse - 0.5) + 0.18 * grit(x, y, v.k(2));
        let scaled = smoothstep(0.48, 0.56, fbm(x, y, 6, 4, v.k(3)));
        h -= 0.6 * scaled;
        let own = scale(dull(burnt(big), 0.45), 0.9 + 0.2 * rand(small, 10, 27));
        let mut col = mix(scale(SOOT, 1.9), own, 0.3 + 0.6 * scaled);
        col = scale(col, 0.65 + 0.7 * coarse);
        col = mix(col, scale(SOOT, 0.9), 0.7 * crack);
        Point { h, col, glow: 0.0 }
    })
}
// ---------------------------------------------------------------------------
// Boards, laid over any of them where people lived.

/// How many boards lie side by side across a tile.
const BOARDS: f32 = 5.0;

/// Wide old boards running down the picture: each its own brown, the grain
/// drawn out along it round a knot here and there, its edges worn round and
/// its crown walked pale, nailed down in pairs and split at the ends. Every
/// board runs on from one tile to the next; between two butt joints some
/// way in from the edges each variant has lengths of its own.
fn planking(variant: u32) -> Image {
    let v = Variant::floor(0xb0a2, variant);
    let wide = S / BOARDS;
    carve(0.4, 0.35, move |x, y| {
        let wx = x + 0.7 * (noise2(x, y, 4, 3, v.k(1)) - 0.5);
        let n = (wx / wide).floor();
        let i = n.rem_euclid(BOARDS) as u32;
        let across = wx - n * wide;
        // The two joints of this board, if it has them, and whether this is
        // the length between them.
        let cut = rand(i, 1, v.own) < 0.55;
        let top = S * (0.16 + 0.2 * rand(i, 2, v.own));
        let bottom = S * (0.62 + 0.22 * rand(i, 3, v.own));
        let down = y.rem_euclid(S);
        let own = cut && down > top && down < bottom;
        let id = if own {
            hash(i, 7, v.own)
        } else {
            hash(i, 7, v.shared)
        };
        let to_end = if cut {
            (down - top).abs().min((down - bottom).abs())
        } else {
            S
        };
        let side = across.min(wide - across);

        // The grain: fibres along the board, bowed by slow swells and
        // thrown round the knots.
        let knot = worley(x, y, 4, v.k(2));
        let near = f32::from(rand(knot.id, 1, 3) < 0.35) * smoothstep(9.0, 1.0, knot.f1);
        let bow = 3.4 * (fbm2(x, y, 5, 2, 2, v.k(3)) - 0.5) + 2.2 * near;
        let gx = x + bow + 37.0 * rand(id, 4, 6);
        let ring = noise2(gx, y, 48, 2, v.k(4));
        let fibre = noise2(gx, y, 128, 5, v.k(5));
        let fine = grit(x, y, v.k(6));
        let coarse = fbm2(x, y, 12, 5, 3, v.k(7));

        // A crack that runs in from some of the ends.
        let split = f32::from(rand(id, 5, 6) < 0.6)
            * (1.0
                - smoothstep(
                    0.15,
                    0.55,
                    (across - wide * (0.3 + 0.4 * rand(id, 6, 6))
                        + 1.6 * (noise2(x, y, 3, 14, v.k(8)) - 0.5))
                        .abs(),
                ))
            * (1.0 - smoothstep(4.0, 15.0, to_end));

        let edge = arris(side.min(to_end) - 0.35 - 0.5 * coarse, 1.7);
        let mut face = 1.4 + 0.25 * (rand(id, 8, 6) - 0.5);
        face += 0.38 * (ring - 0.5) + 0.26 * (fibre - 0.5) + 0.08 * fine;
        face += 0.35 * smoothstep(0.0, wide * 0.5, side) - 0.9 * split - 0.3 * near;
        // Pairs of nails either side of each joint, and over the joists.
        let mut nail = 1.0f32;
        for at in [top - 3.2, top + 3.2, bottom - 3.2, bottom + 3.2] {
            if cut {
                for a in [0.22, 0.78] {
                    nail = nail.min((across - a * wide).hypot(down - at) / 0.95);
                }
            }
        }
        for a in [0.24, 0.76] {
            nail = nail.min((across - a * wide).hypot(down - 0.5 * S) / 0.95);
        }
        let nailed = 1.0 - smoothstep(0.55, 1.0, nail);
        face -= 0.25 * nailed;
        let wood = edge * face;

        // Its colour: browns that have gone grey, no two alike.
        let base = mix(BARK, mix(UMBER, OCHRE, 0.55), rand(id, 9, 6));
        let base = mix(base, ASH, 0.10 + 0.16 * rand(id, 10, 6));
        let mut col = scale(dull(base, 0.2), 0.84 + 0.26 * rand(id, 11, 6));
        col = scale(col, 0.62 + 0.42 * ring + 0.34 * fibre);
        // Trodden pale down the middle of the boards and in broad paths.
        let trod = smoothstep(0.42, 0.7, v.stain(x, y, 3, 3, 9)) * smoothstep(1.5, 9.0, side);
        col = mix(
            col,
            scale(dull(mix(OCHRE, BONE, 0.35), 0.3), 0.72 + 0.3 * fibre),
            0.42 * trod,
        );
        // Dirt in the grain, the gaps and slow old stains.
        let grime = smoothstep(0.5, 0.74, v.stain(x, y, 4, 4, 10));
        col = mix(col, scale(UMBER, 0.7), 0.55 * grime);
        col = mix(
            col,
            scale(UMBER, 0.55),
            0.7 * near * smoothstep(0.35, 0.6, ring + 0.3 * near),
        );
        col = mix(col, scale(SOOT, 1.0), 0.8 * split);
        col = mix(scale(SOOT, 0.9), col, smoothstep(0.0, 0.5, edge));
        col = mix(col, scale(mix(SLATE, BARK, 0.4), 0.62), 0.9 * nailed);
        Point {
            h: wood,
            col,
            glow: 0.0,
        }
    })
}

pub fn boards() -> Image {
    planking(0)
}

pub fn boards_2() -> Image {
    planking(1)
}

pub fn boards_3() -> Image {
    planking(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A place's walls, its floors and its ceiling, as the layers have them.
    type Place = ([u32; 3], [u32; 3], u32);

    const CELLARS: Place = (layer::WALLS, layer::FLOORS, layer::CEILING);
    const PLACES: [Place; 3] = [
        (
            layer::CRYPT_WALLS,
            layer::CRYPT_FLOORS,
            layer::CRYPT_CEILING,
        ),
        (layer::CAVE_WALLS, layer::CAVE_FLOORS, layer::CAVE_CEILING),
        (layer::DEEP_WALLS, layer::DEEP_FLOORS, layer::DEEP_CEILING),
    ];

    fn image(index: u32) -> Image {
        (LAYERS[index as usize].paint)()
    }

    fn turned(img: &Image) -> Image {
        Image::from_fn(img.width, img.height, |x, y| img.get(y, x))
    }

    /// Mean difference per channel between column `a` of one image and
    /// column `b` of another.
    fn step(left: &Image, a: u32, right: &Image, b: u32) -> f32 {
        let sum: f32 = (0..SIZE)
            .flat_map(|i| {
                let (p, q) = (left.get(a, i), right.get(b, i));
                (0..3).map(move |c| (f32::from(p[c]) - f32::from(q[c])).abs())
            })
            .sum();
        sum / (3 * SIZE) as f32
    }

    fn luma(p: [u8; 4]) -> f32 {
        0.299 * f32::from(p[0]) + 0.587 * f32::from(p[1]) + 0.114 * f32::from(p[2])
    }

    fn mean(img: &Image) -> f32 {
        img.pixels.iter().map(|&p| luma(p)).sum::<f32>() / img.pixels.len() as f32
    }

    /// How strongly a wall is laid in level courses: how far its rows'
    /// brightnesses stray from their mean, as a share of it.
    fn coursed(img: &Image) -> f32 {
        let rows: Vec<f32> = (0..SIZE)
            .map(|y| (0..SIZE).map(|x| luma(img.get(x, y))).sum::<f32>() / SIZE as f32)
            .collect();
        let m = rows.iter().sum::<f32>() / SIZE as f32;
        (rows.iter().map(|r| (r - m).powi(2)).sum::<f32>() / SIZE as f32).sqrt() / m
    }

    #[test]
    fn variants_of_a_place_meet_without_a_seam() {
        for (walls, floors, _) in PLACES {
            let walls = walls.map(image);
            let floors = floors.map(image);
            let across = floors.each_ref().map(turned);
            for set in [&walls, &floors, &across] {
                for a in set {
                    let steps: Vec<f32> = (0..SIZE - 1).map(|i| step(a, i, a, i + 1)).collect();
                    let harshest = steps.iter().copied().fold(0.0, f32::max);
                    for b in set {
                        let seam = step(a, SIZE - 1, b, 0);
                        assert!(seam <= 1.3 * harshest + 1.0, "{seam} against {harshest}");
                        // They are all but the same picture along the edge,
                        // so what crosses it carries on.
                        for i in [0, 1, SIZE - 2, SIZE - 1] {
                            let apart = step(a, i, b, i);
                            assert!(apart < 1.5, "column {i}: {apart} apart");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn variants_of_a_place_are_different_but_alike() {
        for (walls, floors, _) in PLACES {
            for set in [walls.map(image), floors.map(image)] {
                for i in 0..3 {
                    let (a, b) = (&set[i], &set[(i + 1) % 3]);
                    let middle = (SIZE / 4..3 * SIZE / 4)
                        .map(|x| step(a, x, b, x))
                        .sum::<f32>()
                        / (SIZE / 2) as f32;
                    assert!(middle > 4.0, "only {middle} apart in the middle");
                    let (l, m) = (mean(a), mean(b));
                    assert!((l - m).abs() < 8.0, "variant {l} against {m}");
                }
            }
        }
    }

    #[test]
    fn each_place_is_told_from_the_others() {
        let [cellars, crypt, cave, deep] =
            [CELLARS, PLACES[0], PLACES[1], PLACES[2]].map(|(w, f, _)| (image(w[0]), image(f[0])));
        // By value: the Crypt's walls are the palest and the Deep's the
        // darkest of all.
        let [a, b, c, d] = [&cellars, &crypt, &cave, &deep].map(|p| mean(&p.0));
        assert!(b > a + 6.0 && b > c + 6.0, "crypt {b}, {a} and {c}");
        assert!(d < a - 12.0 && d < c - 12.0, "deep {d}, {a} and {c}");
        // By structure: rock has no courses, and all the others do.
        let [a, b, c, d] = [&cellars, &crypt, &cave, &deep].map(|p| coursed(&p.0));
        for other in [a, b, d] {
            assert!(other > 1.4 * c, "courses {a} {b} {d}, rock {c}");
        }
        // The floors: only the Crypt's has pale bands, only the Deep's a
        // red glow.
        let share = |img: &Image, test: &dyn Fn([u8; 4]) -> bool| {
            img.pixels.iter().filter(|&&p| test(p)).count() as f32 / img.pixels.len() as f32
        };
        let pale = |p: [u8; 4]| luma(p) > 110.0;
        let red = |p: [u8; 4]| p[0] > 110 && p[0] / 2 > p[1];
        let floors = [&cellars, &cave, &deep].map(|p| share(&p.1, &pale));
        let bands = share(&crypt.1, &pale);
        assert!(
            floors.iter().all(|f| bands > 2.0 * f),
            "{bands}: {floors:?}"
        );
        for other in [&cellars, &crypt, &cave] {
            assert_eq!(share(&other.1, &red), 0.0);
        }
    }

    #[test]
    fn the_glow_in_the_deeps_floor_is_there_and_sparing() {
        let shares = layer::DEEP_FLOORS.map(|f| {
            let img = image(f);
            let hot = |p: &&[u8; 4]| p[0] > 110 && p[0] / 2 > p[1];
            img.pixels.iter().filter(hot).count() as f32 / img.pixels.len() as f32
        });
        for share in shares {
            assert!((0.0005..0.02).contains(&share), "{shares:?}");
        }
    }

    #[test]
    fn no_place_is_painted_too_dark_to_see() {
        let near = |index: u32, like: u32, least: f32| {
            let (l, m) = (mean(&image(index)), mean(&image(like)));
            assert!(
                (least * m..1.3 * m).contains(&l),
                "{}: {l} against {m}",
                LAYERS[index as usize].name
            );
        };
        for (place, least) in PLACES.into_iter().zip([0.8, 0.8, 0.6]) {
            for v in 0..3 {
                near(place.0[v], CELLARS.0[v], least);
                near(place.1[v], CELLARS.1[v], least);
            }
            near(place.2, CELLARS.2, least);
        }
    }
}
