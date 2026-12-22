//! The tools the regalia is made with: painted sheets, cords and chains,
//! studs, stones, turned work and hanging cloth.
//!
//! Everything here works in the space a thing is modelled in: upright, its
//! front to -Z. A viewer before it sees +X on their left.

use super::*;

// ---------------------------------------------------------------------------
// Finishes.

pub(super) const BRASS: Mat = Mat::new(layer::STEEL, 0.98, 0.64, 0.22);
/// Brass gone brown, for what lies under or behind.
pub(super) const OLD_BRASS: Mat = Mat::new(layer::STEEL, 0.56, 0.35, 0.13);
pub(super) const BRONZE: Mat = Mat::new(layer::STEEL, 0.66, 0.38, 0.17);
pub(super) const SILVER: Mat = Mat::new(layer::STEEL, 0.8, 0.81, 0.84);
pub(super) const TARNISHED: Mat = Mat::new(layer::STEEL, 0.4, 0.4, 0.42);
pub(super) const STEEL: Mat = Mat::new(layer::STEEL, 0.52, 0.52, 0.55);
pub(super) const IRON: Mat = Mat::new(layer::IRON, 1.05, 1.0, 0.96);
pub(super) const BLACK_IRON: Mat = Mat::new(layer::IRON, 0.7, 0.66, 0.63);
pub(super) const IVORY: Mat = Mat::new(layer::BONE, 0.9, 0.84, 0.7);
pub(super) const OLD_BONE: Mat = Mat::new(layer::BONE, 0.62, 0.54, 0.4);
pub(super) const OAK: Mat = Mat::new(layer::WOOD, 0.8, 0.66, 0.5);
pub(super) const DARK_WOOD: Mat = Mat::new(layer::WOOD, 0.5, 0.38, 0.29);
pub(super) const HIDE: Mat = Mat::new(layer::LEATHER, 1.0, 0.84, 0.68);
pub(super) const DARK_HIDE: Mat = Mat::new(layer::LEATHER, 0.6, 0.5, 0.43);
pub(super) const CORD: Mat = Mat::new(layer::CLOTH, 0.34, 0.25, 0.16);
pub(super) const GLASS_DARK: Mat = Mat::new(layer::GEAR, 0.24, 0.29, 0.3);
/// What glows: white, for the item's colour.
pub(super) const LIGHT: Mat = Mat::new(layer::PLAIN, 1.0, 1.0, 1.0);

/// A painted patch untinted, and one under a tint.
pub(super) const PATCH: Mat = Mat::new(layer::REGALIA, 1.0, 1.0, 1.0);
pub(super) const fn dyed(r: f32, g: f32, b: f32) -> Mat {
    Mat::new(layer::REGALIA, r, g, b)
}

// ---------------------------------------------------------------------------
// Painted sheets.

/// A corner of a sheet: where it is, where on its patch it falls (past 1
/// for a patch that repeats), and how light it is, for shading painted in.
#[derive(Debug, Clone, Copy)]
pub(super) struct Node {
    pub p: Vec3,
    pub s: f32,
    pub t: f32,
    pub k: f32,
}

pub(super) fn node(p: Vec3, s: f32, t: f32) -> Node {
    Node { p, s, t, k: 1.0 }
}

/// A sheet through `grid`, rows from the top down and each from the
/// viewer's left (+X) to their right, facing the viewer. Each cell takes
/// the finish `mat` gives for its row and column; with a `skin`, that patch
/// is laid over it by its corners' `s` and `t`.
pub(super) fn sheet(
    art: &mut Art,
    grid: &[Vec<Node>],
    skin: Option<Rect>,
    mat: impl Fn(usize, usize) -> Mat,
) {
    for (i, pair) in grid.windows(2).enumerate() {
        for j in 0..pair[0].len() - 1 {
            let c = [pair[0][j], pair[1][j], pair[1][j + 1], pair[0][j + 1]];
            let first = art.mesh.vertices.len();
            art.quad(c.map(|n| n.p), mat(i, j));
            let least = |f: fn(&Node) -> f32| c.iter().map(f).fold(f32::MAX, f32::min);
            let (s0, t0) = (
                (least(|n| n.s) + 1e-3).floor(),
                (least(|n| n.t) + 1e-3).floor(),
            );
            for v in &mut art.mesh.vertices[first..] {
                let Some(n) = c.iter().find(|n| n.p.to_array() == v.position) else {
                    continue;
                };
                v.tint = v.tint.map(|c| c * n.k);
                if let Some(rect) = skin {
                    v.uv = rect.uv(n.s - s0, n.t - t0);
                }
            }
        }
    }
}

/// A face of `points` (x, y) at depth `z`, anticlockwise or clockwise,
/// facing the viewer, `skin` laid over the box round it.
pub(super) fn plaque(art: &mut Art, z: f32, points: &[(f32, f32)], skin: Rect, m: Mat) {
    let (lo, hi) = spans(points);
    art.projected(
        m.layer,
        skin,
        Vec3::new(hi.x, hi.y, z),
        Vec3::new(lo.x - hi.x, 0.0, 0.0),
        Vec3::new(0.0, lo.y - hi.y, 0.0),
        |a| front_poly(a, z, &anticlockwise(points), m),
    );
}

fn spans(points: &[(f32, f32)]) -> (Vec2, Vec2) {
    points.iter().fold(
        (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)),
        |(lo, hi), &(x, y)| (lo.min(Vec2::new(x, y)), hi.max(Vec2::new(x, y))),
    )
}

fn anticlockwise(points: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let n = points.len();
    let area: f32 = (0..n)
        .map(|k| {
            let (a, b) = (points[k], points[(k + 1) % n]);
            a.0 * b.1 - b.0 * a.1
        })
        .sum();
    let mut p = points.to_vec();
    if area < 0.0 {
        p.reverse();
    }
    p
}

/// A flat thing cut to the outline `points`, from depth `back` (the
/// further) to `front` (the nearer to the viewer).
pub(super) fn cutout(
    art: &mut Art,
    points: &[(f32, f32)],
    front: f32,
    back: f32,
    m: Mat,
    edge: Mat,
) {
    let p = anticlockwise(points);
    front_poly(art, front, &p, m);
    let n = p.len();
    for k in 0..n {
        let (a, b) = (p[k], p[(k + 1) % n]);
        let at = |q: (f32, f32), z: f32| Vec3::new(q.0, q.1, z);
        art.quad([at(a, front), at(a, back), at(b, back), at(b, front)], edge);
    }
    let behind: Vec<Vec3> = p.iter().map(|&(x, y)| Vec3::new(x, y, back)).collect();
    for k in 1..n - 1 {
        art.tri(behind[0], behind[k], behind[k + 1], edge);
    }
}

/// `n` points round an oval, anticlockwise with +X to the right, from its
/// right-hand end.
pub(super) fn oval(n: usize, centre: (f32, f32), rx: f32, ry: f32) -> Vec<(f32, f32)> {
    (0..n)
        .map(|k| {
            let a = TAU * k as f32 / n as f32;
            (centre.0 + rx * a.cos(), centre.1 + ry * a.sin())
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Turned work, studs and stones.

/// A frame at `at` whose local +Y runs along `n`, unscaled: for turned
/// things standing off a surface.
pub(super) fn stem(at: Vec3, n: Vec3) -> Affine3A {
    along(at, at + n.normalize(), 1.0, 1.0)
}

/// A thing turned about the line towards the viewer from `at`: `profile`
/// lists (how far towards the viewer, radius), its far end first.
pub(super) fn boss(art: &mut Art, at: Vec3, profile: &[(f32, f32)], sides: usize, m: Mat) {
    art.smooth(48.0, |a| {
        a.lathe(stem(at, Vec3::NEG_Z), profile, sides, PI / sides as f32, m);
    });
}

/// A thing turned about the upright through (`x`, 0, `z`).
pub(super) fn upright(art: &mut Art, x: f32, z: f32, profile: &[(f32, f32)], sides: usize, m: Mat) {
    art.smooth(48.0, |a| {
        a.lathe(
            Affine3A::from_translation(Vec3::new(x, 0.0, z)),
            profile,
            sides,
            PI / sides as f32,
            m,
        );
    });
}

/// A nail's head standing off a surface at `at` along `n`.
pub(super) fn stud(art: &mut Art, at: Vec3, n: Vec3, r: f32, m: Mat) {
    art.smooth(80.0, |a| {
        a.revolve(stem(at, n), &[(0.0, r), (0.75 * r, 0.0)], 5, 0.0, false, m);
    });
}

/// A round bead.
pub(super) fn bead(art: &mut Art, at: Vec3, r: f32, m: Mat) {
    art.smooth(80.0, |a| a.ball(at, Vec3::splat(r), 5, 3, m));
}

/// A cut stone towards the viewer from `at`: a girdle `r` round under a
/// flat table, `h` proud.
pub(super) fn cut(art: &mut Art, at: Vec3, n: Vec3, r: f32, h: f32, sides: usize, m: Mat) {
    art.lathe(
        stem(at, n),
        &[(0.0, 0.92 * r), (0.4 * h, r), (h, 0.58 * r)],
        sides,
        PI / sides as f32,
        m,
    );
}

/// A smooth domed stone, `rx` by `ry`, standing `h` proud of `at` towards
/// the viewer.
pub(super) fn cabochon(art: &mut Art, at: Vec3, rx: f32, ry: f32, h: f32, m: Mat) {
    let xf = Affine3A::from_mat3_translation(
        Mat3::from_cols(Vec3::X * rx, Vec3::NEG_Z * h, Vec3::Y * ry),
        at,
    );
    art.smooth(85.0, |a| {
        a.revolve(
            xf,
            &[(0.0, 1.0), (0.45, 0.88), (0.85, 0.5), (1.0, 0.0)],
            8,
            PI / 8.0,
            false,
            m,
        );
    });
}

/// A flat round face at `at`, looking along `n`: the end of something cut
/// through, or a hole in it.
pub(super) fn disc(art: &mut Art, at: Vec3, n: Vec3, r: f32, sides: usize, m: Mat) {
    let xf = stem(at, n);
    let p: Vec<Vec3> = (0..sides)
        .map(|k| {
            let a = TAU * k as f32 / sides as f32;
            xf.transform_point3(Vec3::new(r * a.sin(), 0.0, r * a.cos()))
        })
        .collect();
    let out = (p[1] - p[0]).cross(p[2] - p[0]).dot(n) > 0.0;
    for k in 1..sides - 1 {
        let (a, b) = if out { (k, k + 1) } else { (k + 1, k) };
        art.tri(p[0], p[a], p[b], m);
    }
}

/// The metal a round stone of radius `r` is set in, on `at` and `h` proud:
/// a collar whose lip stands a little over the stone's girdle.
pub(super) fn collet(art: &mut Art, at: Vec3, n: Vec3, r: f32, h: f32, m: Mat) {
    art.smooth(40.0, |a| {
        a.lathe(
            stem(at, n),
            &[(0.0, 1.5 * r), (0.55 * h, 1.42 * r), (h, 1.16 * r)],
            8,
            PI / 8.0,
            m,
        );
    });
}

// ---------------------------------------------------------------------------
// Bars, cords and chains.

/// A flat bar along `points`, `half` its width either side and `thick`
/// through, its flat to the viewer: a band of iron laid over a shield.
pub(super) fn bar(art: &mut Art, points: &[Vec3], half: f32, thick: f32, m: Mat) {
    let k = std::f32::consts::SQRT_2;
    let path: Vec<(Vec3, f32, f32)> = points
        .iter()
        .map(|&p| (p, half * k, thick / 2.0 * k))
        .collect();
    art.sweep(&path, 4, PI / 4.0, Vec3::Z, true, m);
}

/// A round cord along `points`.
pub(super) fn cord(art: &mut Art, points: &[Vec3], r: f32, sides: usize, m: Mat) {
    let path: Vec<(Vec3, f32, f32)> = points.iter().map(|&p| (p, r, r)).collect();
    art.smooth(75.0, |a| a.sweep(&path, sides, 0.0, Vec3::Z, true, m));
}

/// A closed loop swept through `path` of (point, radius across, radius
/// along `hint`), as [`Art::sweep`] does an open one.
pub(super) fn hoop_of(
    art: &mut Art,
    path: &[(Vec3, f32, f32)],
    sides: usize,
    phase: f32,
    hint: Vec3,
    m: Mat,
) {
    let n = path.len();
    let ring = |i: usize| -> Vec<Vec3> {
        let (p, rx, rz) = path[i % n];
        let y = (path[(i + 1) % n].0 - path[(i + n - 1) % n].0).normalize();
        let z = (hint - y * y.dot(hint)).normalize();
        let x = y.cross(z);
        (0..sides)
            .map(|k| {
                let a = phase + TAU * k as f32 / sides as f32;
                p + x * (rx * a.sin()) - z * (rz * a.cos())
            })
            .collect()
    };
    for i in 0..n {
        let (lo, hi) = (ring(i), ring(i + 1));
        for k in 0..sides {
            let k1 = (k + 1) % sides;
            art.quad([lo[k1], lo[k], hi[k], hi[k1]], m);
        }
    }
}

/// A chain through `points`, a link to each stretch between two, laid flat
/// and on edge by turns.
pub(super) fn chain(art: &mut Art, points: &[Vec3], r: f32, m: Mat) {
    art.smooth(70.0, |art| {
        for (i, w) in points.windows(2).enumerate() {
            let (a, b) = (w[0], w[1]);
            let (sx, sz) = if i % 2 == 0 {
                (1.25 * r, 0.6 * r)
            } else {
                (0.55 * r, r)
            };
            art.revolve(
                along(a, b, sx, sz),
                &[(-0.16, 0.0), (0.5, 1.0), (1.16, 0.0)],
                4,
                0.0,
                false,
                m,
            );
        }
    });
}

/// The way a necklace lies when it is put down: `n` points round a loop
/// `half` wide either side and from y = 0 up to `high`, drawn in towards its
/// foot at the front, where what hangs on it is, and a little out of true.
/// Starts and ends at the foot.
pub(super) fn necklace(n: usize, half: f32, high: f32) -> Vec<Vec3> {
    (0..=n)
        .map(|k| {
            let a = TAU * k as f32 / n as f32;
            let draw = 1.0 - 0.34 * (0.5 + 0.5 * a.cos()).powi(2);
            let wander = 0.02 * (3.0 * a + 0.7).sin() * (1.0 - a.cos()) / 2.0;
            Vec3::new(
                half * a.sin() * (draw + 1.6 * wander),
                high * (0.5 - 0.5 * a.cos()) * (1.0 + wander),
                0.0,
            )
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Cloth.

/// A garment laid out flat with its folds in it, seen from its outside:
/// `rows` of (height, half width) from the neck down, `cols` across. Its
/// folds run down it, deeper towards the hem, `folds` of them; `body` is how
/// high it stands off the floor in the middle. `hem` lifts the bottom edge
/// at each place across (-1 to 1) for a cut or a ragged one.
///
/// The shading down in the folds is painted in, as light will not reach it.
#[allow(clippy::too_many_arguments)]
pub(super) fn garment(
    art: &mut Art,
    rows: &[(f32, f32)],
    cols: usize,
    folds: f32,
    body: f32,
    hem: impl Fn(f32) -> f32,
    skin: Option<(Rect, f32)>,
    m: impl Fn(usize, usize) -> Mat,
) {
    let last = rows.len() - 1;
    let grid: Vec<Vec<Node>> = rows
        .iter()
        .enumerate()
        .map(|(i, &(y, half))| {
            let down = i as f32 / last as f32;
            (0..=cols)
                .map(|j| {
                    let u = 1.0 - 2.0 * j as f32 / cols as f32;
                    let y = if i == last { y + hem(u) } else { y };
                    // The folds wander a little on their way down.
                    let phase = folds * PI * u + 0.5 * (3.0 * down + 2.0 * u).sin();
                    let fold = 0.5 + 0.5 * phase.cos();
                    let deep = 0.25 + 0.75 * down;
                    let round = (1.0 - u * u).max(0.0).sqrt();
                    let lift = body * round * (1.0 - 0.45 * deep * (1.0 - fold))
                        + 0.012 * deep * fold * round.sqrt();
                    let x = half * (u + 0.02 * deep * (phase * 1.0).sin());
                    let (s, t) = skin.map_or((0.0, 0.0), |(_, size)| {
                        // Whole cells of the patch, so that none is cut.
                        (
                            (j as f32 / cols as f32 * size).max(0.0),
                            down * size * last as f32 / cols as f32,
                        )
                    });
                    Node {
                        p: Vec3::new(x, y, -lift),
                        s,
                        t,
                        k: 1.0 - 0.62 * deep * (1.0 - fold),
                    }
                })
                .collect()
        })
        .collect();
    let first = art.mesh.vertices.len();
    art.smooth(80.0, |a| sheet(a, &grid, skin.map(|s| s.0), m));
    for v in &mut art.mesh.vertices[first..] {
        if v.layer == layer::CLOTH {
            // The weave at the cloth's own scale.
            v.uv = v.uv.map(|c| c * 2.0);
        }
    }
}

/// A row of locks of fur or fringe along `points`, each hanging `long` the
/// way `down` points and `half` wide: a collar's or a hem's ragged edge.
pub(super) fn tufts(
    art: &mut Art,
    points: &[Vec3],
    down: impl Fn(Vec3) -> Vec3,
    half: f32,
    proud: f32,
    m: Mat,
) {
    use crate::textures::regalia::FUR;
    art.smooth(70.0, |art| {
        for (i, &p) in points.iter().enumerate() {
            let d = down(p);
            let long = d.length();
            let y = d / long;
            let x = y.cross(Vec3::NEG_Z).normalize() * half;
            let k = 0.8 + 0.2 * ((i * 7 % 5) as f32 / 4.0);
            let tint = Mat {
                tint: m.tint * k,
                ..m
            };
            let up = Vec3::NEG_Z * proud;
            let (a, b, top, tip) = (p + x, p - x, p + d * 0.35 + up, p + d);

            let s0 = (i as f32 * 0.37).fract() * 0.6;
            for (q, uv) in [
                (
                    [p - y * long * 0.25 + up * 0.7, a, top],
                    [(0.2, 0.0), (0.0, 0.3), (0.2, 0.4)],
                ),
                (
                    [p - y * long * 0.25 + up * 0.7, top, b],
                    [(0.2, 0.0), (0.2, 0.4), (0.4, 0.3)],
                ),
                ([a, tip, top], [(0.0, 0.3), (0.2, 1.0), (0.2, 0.4)]),
                ([b, top, tip], [(0.4, 0.3), (0.2, 0.4), (0.2, 1.0)]),
            ] {
                let at = art.mesh.vertices.len();
                let n = (q[1] - q[0]).cross(q[2] - q[0]);
                let (q, uv) = if n.z > 0.0 {
                    ([q[0], q[2], q[1]], [uv[0], uv[2], uv[1]])
                } else {
                    (q, uv)
                };
                art.tri(q[0], q[1], q[2], tint);
                for (v, (s, t)) in art.mesh.vertices[at..].iter_mut().zip(uv) {
                    v.uv = FUR.uv(s0 + s, t);
                }
            }
        }
    });
}

// ---------------------------------------------------------------------------
// Odds and ends more than one file wants.

/// A flat thing with a patch on both its sides, from its corners at the
/// patch's top left, bottom left, bottom right and top right: a feather.
pub(super) fn leaf(art: &mut Art, [a, b, c, d]: [Vec3; 4], skin: Rect, m: Mat) {
    let st = [(0.0, 0.0), (0.0, 1.0), (1.0, 1.0), (1.0, 0.0)];
    let at = [a, b, c, d];
    for order in [[0, 1, 2, 3], [3, 2, 1, 0]] {
        let n = order.map(|i: usize| node(at[i], st[i].0, st[i].1));
        sheet(
            art,
            &[vec![n[0], n[3]], vec![n[1], n[2]]],
            Some(skin),
            |_, _| m,
        );
    }
}

/// A feather from its quill at `foot` to its `tip`, `half` wide either side
/// the way `side` points.
pub(super) fn feather(art: &mut Art, foot: Vec3, tip: Vec3, side: Vec3, half: f32, m: Mat) {
    let w = side.normalize() * half;
    let shoulder = foot.lerp(tip, 0.12);
    leaf(
        art,
        [tip + w * 0.55, shoulder + w, shoulder - w, tip - w * 0.55],
        crate::textures::regalia::FEATHER,
        m,
    );
}

/// Two flights of an arrow, crossed, along its shaft from `nock` towards
/// `head`.
pub(super) fn flights(art: &mut Art, nock: Vec3, head: Vec3, long: f32, half: f32, m: Mat) {
    let d = (head - nock).normalize();
    let u = d.any_orthonormal_vector();
    let v = d.cross(u);
    let (tip, foot) = (nock + d * (0.12 * long), nock + d * long);
    for w in [(u + v) * 0.7, (u - v) * 0.7] {
        leaf(
            art,
            [
                tip + w * half * 0.75,
                foot + w * half * 0.5,
                foot - w * half * 0.5,
                tip - w * half * 0.75,
            ],
            crate::textures::regalia::FEATHER,
            m,
        );
    }
}

/// A square bar twisted about its own length, along `points`, `turn`
/// radians a stretch: rope work in metal.
pub(super) fn twisted(art: &mut Art, points: &[(Vec3, f32)], turn: f32, closed: bool, m: Mat) {
    let n = points.len();
    let ring = |i: usize| -> [Vec3; 4] {
        let i = i % n;
        let (p, r) = points[i];
        let (a, b) = if closed {
            (points[(i + n - 1) % n].0, points[(i + 1) % n].0)
        } else {
            (points[i.saturating_sub(1)].0, points[(i + 1).min(n - 1)].0)
        };
        let y = (b - a).normalize();
        let z = (Vec3::Z - y * y.z).normalize();
        let x = y.cross(z);
        std::array::from_fn(|k| {
            let a = turn * i as f32 + TAU * k as f32 / 4.0;
            p + x * (r * a.sin()) - z * (r * a.cos())
        })
    };
    let last = if closed { n } else { n - 1 };
    for i in 0..last {
        // Round the join of a closed one, the turn starts over: whichever
        // corner is nearest is the one it carries on from.
        let (lo, hi) = (ring(i), ring(i + 1));
        let slip = (0..4)
            .min_by(|&a, &b| {
                let far = |s: usize| lo[0].distance(hi[s]);
                far(a).total_cmp(&far(b))
            })
            .filter(|_| closed && i + 1 == n)
            .unwrap_or(0);
        for k in 0..4 {
            let k1 = (k + 1) % 4;
            art.quad([lo[k1], lo[k], hi[(k + slip) % 4], hi[(k1 + slip) % 4]], m);
        }
    }
}

/// The hoop of a ring, modelled as it is drawn: `r` round, `half` its width
/// front to back either side, `thick` through.
pub(super) fn finger_hoop(art: &mut Art, r: f32, half: f32, thick: f32, sides: usize, m: Mat) {
    let path: Vec<(Vec3, f32, f32)> = (0..20)
        .map(|k| {
            let a = TAU * k as f32 / 20.0;
            (Vec3::new(r * a.sin(), r * a.cos(), 0.0), thick, half)
        })
        .collect();
    art.smooth(60.0, |a| hoop_of(a, &path, sides, 0.0, Vec3::Z, m));
}

/// Strokes of light laid on a face towards the viewer: each from point to
/// point (x, y) at depth `z`, `half` wide either side of its line.
pub(super) fn strokes(
    art: &mut Art,
    z: f32,
    half: f32,
    lines: &[crate::textures::regalia::Stroke],
    m: Mat,
) {
    for &(a, b) in lines {
        let (a, b) = (Vec2::from(a), Vec2::from(b));
        let d = (b - a).normalize() * half;
        let n = d.perp();
        let c = [a - d - n, b + d - n, b + d + n, a - d + n].map(|p| (p.x, p.y));
        front_poly(art, z, &anticlockwise(&c), m);
    }
}
