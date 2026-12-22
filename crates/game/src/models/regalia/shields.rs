//! Shields, each lying on its back with its foot to -Z. No two have the
//! same outline, and each has its own making: boards, plate, hide.

use super::bench::*;
use super::*;
use crate::textures::regalia::{COWHIDE, PAINTWORK, TARGE};

/// From well over it, turned a little so that the light finds its relief.
const FACE_ON: IconView = IconView::new(14.0, 64.0, -10.0);

pub(super) fn work(base: Base) -> Work {
    let body: fn(&mut Art) = match base {
        Base::Buckler => buckler,
        Base::TowerShield => tower,
        Base::Heater => heater,
        Base::KiteShield => kite,
        Base::Targe => targe,
        Base::Pavise => pavise,
        Base::RoundShield => round,
        Base::HideShield => hide,
        _ => shield,
    };
    Work::new(body, Pose::Laid, FACE_ON)
}

/// Old paint: madder red, bone, ochre, a dull green, a slate blue.
const MADDER: Mat = dyed(0.42, 0.085, 0.055);
const LIME: Mat = dyed(0.66, 0.59, 0.44);
const OCHRE: Mat = dyed(0.58, 0.36, 0.115);
const GREEN: Mat = dyed(0.2, 0.26, 0.13);
const SLATE: Mat = dyed(0.18, 0.245, 0.31);

/// A shield's shape: rows of (height, half width) from the top down, the
/// places across it (-1 to 1, the viewer's left first is +1) where it is cut
/// into columns, and how far its middle stands before its edges.
struct Shape<'a> {
    rows: &'a [(f32, f32)],
    cols: &'a [f32],
    bow: f32,
}

impl Shape<'_> {
    /// How far the face stands towards the viewer, `u` of the way across
    /// (-1 to 1) where it is `half` wide.
    fn proud(&self, u: f32, half: f32) -> f32 {
        let widest = self.rows.iter().map(|r| r.1).fold(0.0, f32::max);
        self.bow * (1.0 - (u * half / widest).powi(2))
    }

    /// The point `u` across the row at height `y`.
    fn at(&self, u: f32, y: f32) -> Vec3 {
        let i = self
            .rows
            .windows(2)
            .position(|w| y <= w[0].0 && y >= w[1].0);
        let half = i.map_or(0.0, |i| {
            let (a, b) = (self.rows[i], self.rows[i + 1]);
            a.1 + (b.1 - a.1) * (a.0 - y) / (a.0 - b.0)
        });
        Vec3::new(u * half, y, -self.proud(u, half))
    }

    /// Its face, `thick` boards deep, each cell in the finish `mat` gives.
    /// With a `skin`, the patch is laid over the whole of it.
    fn face(&self, art: &mut Art, skin: Option<Rect>, mat: impl Fn(usize, usize) -> Mat) {
        let (top, foot) = (self.rows[0].0, self.rows[self.rows.len() - 1].0);
        let widest = self.rows.iter().map(|r| r.1).fold(0.0, f32::max);
        let grid = |back: bool| -> Vec<Vec<Node>> {
            self.rows
                .iter()
                .map(|&(y, half)| {
                    let mut row: Vec<Node> = self
                        .cols
                        .iter()
                        .map(|&u| {
                            let z = if back { 0.012 } else { 0.0 };
                            node(
                                Vec3::new(u * half, y, z - self.proud(u, half)),
                                0.5 - u * half / widest / 2.0,
                                (top - y) / (top - foot),
                            )
                        })
                        .collect();
                    if back {
                        row.reverse();
                    }
                    row
                })
                .collect()
        };
        art.smooth(50.0, |a| sheet(a, &grid(false), skin, mat));
        // Only its boards behind, which nobody sees.
        let behind: Vec<Vec<Node>> = grid(true)
            .into_iter()
            .map(|row| vec![row[0], row[row.len() / 2], row[row.len() - 1]])
            .collect();
        sheet(art, &behind, None, |_, _| DARK_WOOD);
    }

    /// The way round its edge.
    fn edge(&self) -> Vec<Vec3> {
        let last = self.rows.len() - 1;
        let point = |u: f32, i: usize| {
            let (y, half) = self.rows[i];
            Vec3::new(u * half, y, 0.006 - self.proud(u, half))
        };
        let mut out: Vec<Vec3> = Vec::new();
        let across = |i: usize| self.cols.iter().map(move |&u| (u, i));
        let round = across(0)
            .chain((1..last).map(|i| (self.cols[self.cols.len() - 1], i)))
            .chain(across(last).rev())
            .chain((1..last).rev().map(|i| (self.cols[0], i)));
        for (u, i) in round {
            let p = point(u, i);
            let fresh = out.iter().all(|q| q.distance(p) > 0.004);
            if fresh {
                out.push(p);
            }
        }
        out
    }

    /// A rim round it, `r` thick.
    fn rim(&self, art: &mut Art, r: f32, m: Mat) {
        let path: Vec<(Vec3, f32, f32)> =
            self.edge().into_iter().map(|p| (p, r, 1.25 * r)).collect();
        art.smooth(50.0, |a| hoop_of(a, &path, 4, 0.0, Vec3::Z, m));
    }

    /// Nails round it, `inset` in from the edge towards (0, `y`), one to
    /// every `every` points of it.
    fn nails(&self, art: &mut Art, every: usize, r: f32, m: Mat) {
        for p in self.edge().into_iter().step_by(every) {
            stud(art, p + Vec3::NEG_Z * 0.009, Vec3::NEG_Z, r, m);
        }
    }
}

const SEVEN: [f32; 7] = [1.0, 0.66, 0.33, 0.0, -0.33, -0.66, -1.0];
const FIVE: [f32; 5] = [1.0, 0.5, 0.0, -0.5, -1.0];

/// A round iron boss standing off a shield's face.
fn umbo(art: &mut Art, at: Vec3, r: f32, high: f32, m: Mat) {
    boss(
        art,
        at,
        &[
            (-0.004, 1.35 * r),
            (0.004, 1.32 * r),
            (0.006, 1.02 * r),
            (0.55 * high, 0.88 * r),
            (0.88 * high, 0.5 * r),
            (high, 0.0),
        ],
        10,
        m,
    );
}

/// A small round fist shield, all steel: a dished plate with a rolled rim,
/// eight ribs beaten out of it and a boss with a point on it as deep as the
/// hand behind it.
fn buckler(art: &mut Art) {
    const R: f32 = 0.125;
    boss(
        art,
        Vec3::ZERO,
        &[
            (-0.006, 0.5 * R),
            (0.004, R - 0.006),
            (0.009, R),
            (0.017, R),
            (0.02, R - 0.007),
            (0.012, R - 0.014),
        ],
        13,
        STEEL,
    );
    // The plate rises from the rim to the boss.
    let plate = Mat::new(layer::STEEL, 0.4, 0.4, 0.42);
    boss(
        art,
        Vec3::ZERO,
        &[
            (0.0, R - 0.01),
            (0.013, R - 0.012),
            (0.024, 0.052),
            (0.026, 0.03),
        ],
        14,
        plate,
    );
    for k in 0..8 {
        let a = TAU * (k as f32 + 0.5) / 8.0;
        let out = Vec3::new(a.sin(), a.cos(), 0.0);
        bar(
            art,
            &[
                out * 0.05 + Vec3::NEG_Z * 0.025,
                out * (R - 0.012) + Vec3::NEG_Z * 0.014,
            ],
            0.0042,
            0.007,
            STEEL,
        );
        let b = TAU * k as f32 / 8.0;
        let at = Vec3::new(b.sin(), b.cos(), 0.0) * 0.086 + Vec3::NEG_Z * 0.018;
        stud(art, at, Vec3::NEG_Z, 0.0065, BRASS);
    }
    boss(
        art,
        Vec3::NEG_Z * 0.02,
        &[
            (0.0, 0.056),
            (0.008, 0.042),
            (0.026, 0.037),
            (0.04, 0.022),
            (0.046, 0.009),
            (0.066, 0.0),
        ],
        10,
        SILVER,
    );
}

/// The plain shield: bare oak boards round at the foot, an iron rim, a band
/// up it and one across, nailed, and a round boss where they cross.
fn shield(art: &mut Art) {
    let shape = Shape {
        rows: &[
            (0.165, 0.118),
            (0.14, 0.13),
            (0.05, 0.136),
            (-0.04, 0.124),
            (-0.11, 0.088),
            (-0.155, 0.044),
            (-0.17, 0.012),
        ],
        cols: &SEVEN,
        bow: 0.03,
    };
    shape.face(art, Some(PAINTWORK), |_, _| dyed(0.5, 0.33, 0.2));
    shape.rim(art, 0.0095, IRON);
    let up: Vec<Vec3> = [0.165, 0.0, -0.1, -0.165]
        .map(|y| shape.at(0.0, y) + Vec3::NEG_Z * 0.002)
        .to_vec();
    bar(art, &up, 0.013, 0.008, IRON);
    let across: Vec<Vec3> = SEVEN
        .iter()
        .step_by(2)
        .map(|&u| shape.at(u, 0.045) + Vec3::NEG_Z * 0.002)
        .collect();
    bar(art, &across, 0.013, 0.008, IRON);
    for (u, y) in [
        (0.0, 0.135),
        (0.0, -0.05),
        (0.0, -0.12),
        (0.72, 0.045),
        (-0.72, 0.045),
    ] {
        stud(
            art,
            shape.at(u, y) + Vec3::NEG_Z * 0.006,
            Vec3::NEG_Z,
            0.0075,
            STEEL,
        );
    }
    umbo(art, shape.at(0.0, 0.045), 0.034, 0.036, STEEL);
}

/// A wall of a shield, square and bent round its bearer: iron plates on a
/// frame, a rib down the middle, two bands across and nails all round.
fn tower(art: &mut Art) {
    let shape = Shape {
        rows: &[
            (0.225, 0.128),
            (0.1, 0.132),
            (0.09, 0.132),
            (-0.07, 0.13),
            (-0.08, 0.13),
            (-0.225, 0.122),
        ],
        cols: &SEVEN,
        bow: 0.055,
    };
    shape.face(art, None, |i, j| {
        // The plates between the bands, no two of one heat.
        let k = 0.85 + 0.12 * ((i * 3 + j / 3 * 5) % 4) as f32 / 3.0;
        Mat::new(layer::IRON, 1.35 * k, 1.32 * k, 1.3 * k)
    });
    shape.rim(art, 0.012, STEEL);
    for y in [0.095, -0.075] {
        let across: Vec<Vec3> = SEVEN
            .iter()
            .map(|&u| shape.at(u, y) + Vec3::NEG_Z * 0.002)
            .collect();
        bar(art, &across, 0.016, 0.009, BLACK_IRON);
        for u in [0.78, 0.4, -0.4, -0.78] {
            stud(
                art,
                shape.at(u, y) + Vec3::NEG_Z * 0.006,
                Vec3::NEG_Z,
                0.008,
                STEEL,
            );
        }
    }
    let up = [0.225, 0.0, -0.225].map(|y| shape.at(0.0, y) + Vec3::NEG_Z * 0.004);
    bar(art, &up, 0.02, 0.014, STEEL);
    for y in [0.19, -0.19] {
        for u in [0.6, -0.6] {
            stud(art, shape.at(u, y), Vec3::NEG_Z, 0.008, STEEL);
        }
    }
    // A square plate over the grip.
    let at = shape.at(0.0, 0.01) + Vec3::NEG_Z * 0.01;
    art.lathe(
        stem(at, Vec3::NEG_Z),
        &[(0.0, 0.058), (0.012, 0.052), (0.032, 0.0)],
        4,
        PI / 4.0,
        BRASS,
    );
}

/// A knight's shield, square at the head and pointed at the foot, painted
/// in quarters of madder and lime and long out of its best days.
fn heater(art: &mut Art) {
    let shape = Shape {
        rows: &[
            (0.165, 0.136),
            (0.09, 0.138),
            (0.02, 0.13),
            (-0.055, 0.102),
            (-0.115, 0.062),
            (-0.155, 0.026),
            (-0.18, 0.0),
        ],
        cols: &SEVEN,
        bow: 0.034,
    };
    shape.face(art, Some(PAINTWORK), |i, j| {
        if (i < 2) == (j < 3) { MADDER } else { LIME }
    });
    shape.rim(art, 0.0085, BLACK_IRON);
    shape.nails(art, 2, 0.0062, IRON);
}

/// A rider's shield, round at the head and drawn out to a long point: slate
/// blue with a pale stripe down it, a boss at the breast and four iron ribs
/// spreading from it.
fn kite(art: &mut Art) {
    let shape = Shape {
        rows: &[
            (0.225, 0.034),
            (0.21, 0.07),
            (0.175, 0.103),
            (0.115, 0.122),
            (0.04, 0.116),
            (-0.04, 0.094),
            (-0.125, 0.056),
            (-0.195, 0.02),
            (-0.225, 0.0),
        ],
        cols: &[1.0, 0.62, 0.24, -0.24, -0.62, -1.0],
        bow: 0.036,
    };
    shape.face(
        art,
        Some(PAINTWORK),
        |_, j| if j == 2 { LIME } else { SLATE },
    );
    shape.rim(art, 0.0085, IRON);
    let heart = shape.at(0.0, 0.09);
    for (u, y) in [(0.86, 0.165), (-0.86, 0.165), (0.82, -0.02), (-0.82, -0.02)] {
        let end = shape.at(u, y) + Vec3::NEG_Z * 0.002;
        let mid = shape.at(u * 0.5, (y + 0.09) / 2.0) + Vec3::NEG_Z * 0.003;
        bar(art, &[heart, mid, end], 0.0075, 0.007, IRON);
        stud(art, end + Vec3::NEG_Z * 0.002, Vec3::NEG_Z, 0.0085, IRON);
    }
    umbo(art, heart, 0.03, 0.034, STEEL);
}

/// A round face cut in rings and wedges: `rings` of (radius, how proud)
/// from the rim in, each point laid on its patch by `st`.
fn wheel(
    art: &mut Art,
    rings: &[(f32, f32)],
    wedges: usize,
    skin: Rect,
    st: impl Fn(f32, f32) -> (f32, f32),
    mat: impl Fn(usize, usize) -> Mat,
) {
    let grid: Vec<Vec<Node>> = rings
        .iter()
        .map(|&(r, proud)| {
            (0..=wedges)
                .map(|k| {
                    let a = TAU * k as f32 / wedges as f32;
                    let (x, y) = (-r * a.sin(), r * a.cos());
                    let (s, t) = st(x, y);
                    node(Vec3::new(x, y, -proud), s, t)
                })
                .collect()
        })
        .collect();
    art.smooth(50.0, |a| sheet(a, &grid, Some(skin), mat));
}

/// A rim round a wheel of radius `r`, and the back of its boards.
fn wheel_rim(art: &mut Art, r: f32, thick: f32, sides: usize, m: Mat) {
    let path: Vec<(Vec3, f32, f32)> = (0..sides)
        .map(|k| {
            let a = TAU * k as f32 / sides as f32;
            (Vec3::new(r * a.sin(), r * a.cos(), 0.0), thick, 1.2 * thick)
        })
        .collect();
    art.smooth(50.0, |a| hoop_of(a, &path, 4, 0.0, Vec3::Z, m));
    art.lathe(
        stem(Vec3::Z * 0.006, Vec3::Z),
        &[(0.0, r)],
        sides,
        0.0,
        DARK_WOOD,
    );
}

/// A hillman's targe: boards under a red-brown hide tooled in knots, rows
/// of brass nails in rings, and a brass boss with a spike screwed into it.
fn targe(art: &mut Art) {
    const R: f32 = 0.142;
    wheel(
        art,
        &[
            (R, 0.004),
            (0.66 * R, 0.013),
            (0.3 * R, 0.018),
            (0.0, 0.019),
        ],
        16,
        TARGE,
        |x, y| (x.abs() / R, y.abs() / R),
        |_, _| PATCH,
    );
    wheel_rim(art, R, 0.0085, 16, DARK_HIDE);
    boss(
        art,
        Vec3::NEG_Z * 0.014,
        &[
            (0.0, 0.043),
            (0.006, 0.041),
            (0.009, 0.03),
            (0.02, 0.024),
            (0.027, 0.012),
            (0.03, 0.0075),
            (0.075, 0.0),
        ],
        10,
        BRASS,
    );
    // The nails that will stand out at any size.
    for (ring, n, r) in [(0.65f32, 8, 0.0062f32), (0.94, 12, 0.007)] {
        for k in 0..n {
            let a = TAU * (k as f32 + 0.5) / n as f32;
            let at = Vec3::new(a.sin(), a.cos(), 0.0) * ring * R;
            let proud = if ring > 0.9 { 0.0055 } else { 0.0125 };
            stud(art, at + Vec3::NEG_Z * proud, Vec3::NEG_Z, r, BRASS);
        }
    }
}

/// A big round shield of boards, painted in eight wedges of ochre and
/// madder, bound in rawhide laced round the rim, an iron boss in the
/// middle and the iron of its grip riveted through.
fn round(art: &mut Art) {
    const R: f32 = 0.17;
    wheel(
        art,
        &[
            (R, 0.0),
            (0.72 * R, 0.01),
            (0.34 * R, 0.016),
            (0.16 * R, 0.017),
        ],
        16,
        PAINTWORK,
        |x, y| (0.5 - x / R / 2.0, 0.5 - y / R / 2.0),
        |_, k| {
            if k.div_ceil(2) % 2 == 0 {
                OCHRE
            } else {
                MADDER
            }
        },
    );
    wheel_rim(art, R, 0.0095, 16, HIDE);
    // The lacing that holds the rawhide on.
    for k in 0..11 {
        let a = TAU * k as f32 / 11.0;
        let out = Vec3::new(a.sin(), a.cos(), 0.0);
        bar(
            art,
            &[
                out * (R - 0.018) + Vec3::NEG_Z * 0.006,
                out * (R + 0.002) + Vec3::NEG_Z * 0.011,
            ],
            0.004,
            0.004,
            OLD_BONE,
        );
    }
    umbo(art, Vec3::NEG_Z * 0.014, 0.036, 0.042, IRON);
    for x in [0.075, -0.075] {
        stud(art, Vec3::new(x, 0.0, -0.013), Vec3::NEG_Z, 0.009, IRON);
    }
}

/// A crossbowman's pavise: as tall as a tower shield but all wood, a
/// hollow rib standing down the middle of it, round-shouldered, painted
/// green with a pale rib and a red foot and bound in leather.
fn pavise(art: &mut Art) {
    let shape = Shape {
        rows: &[
            (0.23, 0.06),
            (0.222, 0.092),
            (0.195, 0.114),
            (0.14, 0.12),
            (-0.09, 0.128),
            (-0.215, 0.13),
        ],
        cols: &[1.0, 0.65, 0.3, 0.2, -0.2, -0.3, -0.65, -1.0],
        bow: 0.014,
    };
    // The rib stands proud of the board between its two inner pairs of
    // columns.
    let first = art.mesh.vertices.len();
    shape.face(art, Some(PAINTWORK), |i, j| match (i, j) {
        (4, 0 | 1 | 5 | 6) => MADDER,
        (_, 2..=4) => LIME,
        _ => GREEN,
    });
    for v in &mut art.mesh.vertices[first..] {
        let [x, y, _] = v.position;
        let widest = 0.12f32.min(0.06 + (0.23 - y) * 3.0);
        if x.abs() < 0.24 * widest.max(0.09) && v.layer == layer::REGALIA {
            v.position[2] -= 0.026;
        }
    }
    shape.rim(art, 0.0095, HIDE);
    for y in [0.15, 0.02, -0.11] {
        for x in [0.082, -0.082] {
            stud(art, Vec3::new(x, y, -0.011), Vec3::NEG_Z, 0.0085, IRON);
        }
    }
    let foot = Vec3::new(0.0, -0.09, -0.012);
    for s in [1.0, -1.0] {
        bar(
            art,
            &[
                foot + Vec3::X * s * 0.045,
                foot + Vec3::X * s * 0.122 + Vec3::Z * 0.004,
            ],
            0.01,
            0.007,
            IRON,
        );
    }
}

/// A herdsman's shield: a hide with the hair on, laced over a long oval
/// frame of bent wood, its stave showing at both ends.
fn hide(art: &mut Art) {
    let shape = Shape {
        rows: &[
            (0.2, 0.0),
            (0.172, 0.046),
            (0.115, 0.088),
            (0.04, 0.11),
            (-0.04, 0.11),
            (-0.115, 0.088),
            (-0.172, 0.046),
            (-0.2, 0.0),
        ],
        cols: &FIVE,
        bow: 0.034,
    };
    // Half a hide either side of the spine of it.
    let first = art.mesh.vertices.len();
    shape.face(art, Some(COWHIDE), |_, _| PATCH);
    for v in &mut art.mesh.vertices[first..] {
        if v.layer == layer::REGALIA {
            let [x, y, _] = v.position;
            // One side lower on the hide than the other, so that the two
            // are not each other's likeness.
            let t = 0.5 - y / 0.4;
            let t = if x > 0.0 { t * 0.75 } else { 0.25 + 0.75 * t };
            v.uv = COWHIDE.uv(x.abs() / 0.115, t);
        }
    }
    shape.rim(art, 0.0088, OAK);
    let stave = [
        Vec3::new(0.0, 0.25, -0.004),
        shape.at(0.0, 0.17) + Vec3::NEG_Z * 0.004,
        shape.at(0.0, 0.0) + Vec3::NEG_Z * 0.006,
        shape.at(0.0, -0.17) + Vec3::NEG_Z * 0.004,
        Vec3::new(0.0, -0.25, -0.004),
    ];
    art.with_grain(Vec3::Y, |a| cord(a, &stave, 0.0085, 6, OAK));
    // The thongs over the frame, and those that hold the stave.
    for p in shape.edge() {
        if p.x.abs() < 0.03 {
            continue;
        }
        let inward = Vec3::new(-p.x, -p.y * 0.4, 0.0).normalize();
        bar(
            art,
            &[
                p + Vec3::NEG_Z * 0.012,
                p + inward * 0.022 + Vec3::NEG_Z * 0.012,
            ],
            0.0045,
            0.004,
            IVORY,
        );
    }
    for y in [0.1, 0.0, -0.1] {
        let at = shape.at(0.0, y) + Vec3::NEG_Z * 0.012;
        bar(
            art,
            &[at + Vec3::X * 0.018, at - Vec3::X * 0.018],
            0.007,
            0.007,
            IVORY,
        );
    }
    // A cut that was stitched up.
}
