//! What goes on the back as it hangs on someone, for the figure in the
//! inventory ([`crate::figure`]). On the floor and in its picture a cloak is
//! laid out flat; on a body it falls from the shoulders to the calves, and
//! from the front only its edges show past the arms and between the legs,
//! and whatever holds it on.
//!
//! So each is two meshes, both in the body's own space (its feet on y = 0,
//! its front to -Z): the cloth hanging behind, and what comes over the
//! shoulders to the front. They are in the cloth and the colours of the
//! same thing in [`super::backs`].

use super::bench::*;
use super::*;
use crate::textures::{
    gear::CLOAK_DYE,
    regalia::{DAMASK, EMBROIDERY, FUR},
};

/// A thing worn on the back, in the space of the body that wears it.
pub struct Hung {
    /// What is behind the body.
    pub behind: MeshData,
    /// What comes over the shoulders to the front of it.
    pub before: MeshData,
}

/// What builds one half of it.
type Make = fn(&mut Art);

/// How `base` hangs, if it is one of those that hang from the shoulders.
pub fn as_worn(base: Base) -> Option<Hung> {
    let (behind, before): (Make, Make) = match base {
        Base::Cloak => (cloak_behind, cloak_before),
        Base::Cape => (cape_behind, cape_before),
        Base::Shroud => (shroud_behind, shroud_before),
        Base::Mantle => (mantle_behind, mantle_before),
        Base::Pelisse => (pelisse_behind, pelisse_before),
        Base::Cope => (cope_behind, cope_before),
        Base::Pelt => (pelt_behind, pelt_before),
        _ => return None,
    };
    let make = |f: Make| {
        let mut art = Art::new(DENSITY);
        f(&mut art);
        polish(&mut art, 0);
        art.mesh
    };
    Some(Hung {
        behind: make(behind),
        before: make(before),
    })
}

/// Cloth of `dye` as it is seen from the front of who wears it: a little
/// darker than laid out, for it is in the body's shade.
fn wool([r, g, b]: [f32; 3]) -> Mat {
    Mat::new(layer::CLOTH, r * 0.85, g * 0.85, b * 0.85)
}

fn red() -> Mat {
    wool(CLOAK_DYE.map(|c| c * 1.25))
}
const MOSS: [f32; 3] = [0.17, 0.23, 0.11];
const LINEN: [f32; 3] = [0.74, 0.68, 0.53];
const UMBER: [f32; 3] = [0.3, 0.19, 0.11];
const GREY: [f32; 3] = [0.2, 0.22, 0.24];
const SEA: Mat = dyed(0.24, 0.33, 0.39);
const PALE_FUR: Mat = dyed(0.95, 0.86, 0.72);
const BROWN_FUR: Mat = dyed(0.62, 0.42, 0.27);
const WOLF: Mat = dyed(0.66, 0.62, 0.57);

/// Cloth coming over both shoulders from behind to a point `deep` below
/// them, its inner edge at the throat.
fn lappets(art: &mut Art, m: Mat, skin: Option<Rect>, deep: f32) {
    art.mirrored(|a| {
        // From the arm in to the throat, and down.
        let top = [
            (0.196f32, 0.79f32),
            (0.165, 0.838),
            (0.12, 0.86),
            (0.075, 0.866),
            (0.04, 0.868),
        ];
        let foot = [
            (0.208f32, 0.7f32),
            (0.168, 0.72),
            (0.118, 0.752),
            (0.07, 0.782),
            (0.03, 0.812),
        ];
        let grid: Vec<Vec<Node>> = (0..=3)
            .map(|i| {
                let v = i as f32 / 3.0;
                top.iter()
                    .zip(foot)
                    .enumerate()
                    .map(|(j, (&(x0, y0), (x1, y1)))| {
                        let fold = if j % 2 == 0 { 0.0 } else { 1.0 };
                        let y = y0 + (y1 - deep - y0) * v;
                        Node {
                            p: Vec3::new(
                                x0 + (x1 - x0) * v,
                                y,
                                -0.02 - 0.02 * (PI * v).sin() - 0.008 * fold,
                            ),
                            s: j as f32 / 4.0,
                            t: v / 2.0,
                            k: 1.0 - 0.35 * (1.0 - fold) * v - 0.25 * (1.0 - v),
                        }
                    })
                    .collect()
            })
            .collect();
        let first = a.mesh.vertices.len();
        a.smooth(80.0, |a| sheet(a, &grid, skin, |_, _| m));
        if skin.is_none() {
            // The weave at the scale a [`garment`] has it.
            for v in &mut a.mesh.vertices[first..] {
                v.uv = v.uv.map(|c| c * 2.0);
            }
        }
    });
}

/// Two clasps at the throat with a chain between them.
fn clasped(art: &mut Art, r: f32) {
    for s in [1.0f32, -1.0] {
        boss(
            art,
            Vec3::new(s * 0.05, 0.806, -0.05),
            &[(0.0, r), (0.006, r), (0.012, 0.5 * r)],
            8,
            BRASS,
        );
    }
    let pts: Vec<Vec3> = (0..=6)
        .map(|i| {
            let u = 1.0 - i as f32 / 3.0;
            Vec3::new(0.05 * u, 0.804 - 0.02 * (1.0 - u * u), -0.056)
        })
        .collect();
    chain(art, &pts, 0.006, BRASS);
}

/// A band of gold work along a hem between two heights.
fn hemmed(art: &mut Art, y0: f32, half0: f32, y1: f32, half1: f32) {
    let n = 14;
    let row = |y: f32, half: f32, s: f32| -> Vec<Node> {
        (0..=n)
            .map(|j| {
                let u = 1.0 - 2.0 * j as f32 / n as f32;
                node(
                    Vec3::new(half * u, y, -0.07 * (1.0 - u * u).sqrt() - 0.004),
                    s,
                    j as f32 / 2.0,
                )
            })
            .collect()
    };
    let grid = [row(y0, half0, 0.0), row(y1, half1, 1.0)];
    art.smooth(70.0, |a| sheet(a, &grid, Some(EMBROIDERY), |_, _| PATCH));
}

/// A collar of fur lying round the neck and over the shoulders, `long` in
/// the hair.
fn furred_collar(art: &mut Art, long: f32, m: Mat) {
    for (rx, ry, y, z, n) in [
        (0.125f32, 0.03f32, 0.835f32, -0.03f32, 13),
        (0.075, 0.03, 0.848, -0.05, 9),
    ] {
        let at: Vec<Vec3> = (0..n)
            .map(|k| {
                let a = PI * (k as f32 / (n - 1) as f32 - 0.5) * 1.1;
                Vec3::new(rx * a.sin(), y - ry * a.cos(), z)
            })
            .collect();
        tufts(
            art,
            &at,
            |p| Vec3::new(p.x * 6.0, -1.0 + p.x.abs() * 3.0, 0.1).normalize() * long,
            0.024,
            0.014,
            m,
        );
    }
}

/// A hood thrown back, lying in a roll round the neck.
fn hood_down(art: &mut Art, m: Mat) {
    let roll: Vec<(Vec3, f32, f32)> = (0..=10)
        .map(|k| {
            let a = PI * (k as f32 / 10.0 - 0.5) * 1.5;
            let r = 0.017 + 0.006 * a.cos();
            (
                Vec3::new(
                    -0.078 * a.sin(),
                    0.85 - 0.034 * a.cos(),
                    -0.03 - 0.014 * a.cos(),
                ),
                r,
                r,
            )
        })
        .collect();
    art.smooth(80.0, |a| a.sweep(&roll, 7, 0.0, Vec3::Z, true, m));
}

fn cloak_behind(art: &mut Art) {
    garment(
        art,
        &[
            (0.862, 0.1),
            (0.8, 0.19),
            (0.62, 0.236),
            (0.42, 0.244),
            (0.24, 0.252),
            (0.09, 0.262),
        ],
        22,
        8.0,
        0.07,
        |u| 0.03 * (0.5 + 0.5 * ((u + 1.0) * 26.0).sin()) * (0.6 + 0.4 * (u * 41.0).cos()),
        None,
        |_, _| red(),
    );
}

fn cloak_before(art: &mut Art) {
    lappets(art, red(), None, 0.0);
    hood_down(art, red());
    clasped(art, 0.0175);
}

fn cape_behind(art: &mut Art) {
    let m = wool(MOSS);
    garment(
        art,
        &[
            (0.862, 0.1),
            (0.8, 0.19),
            (0.66, 0.238),
            (0.54, 0.252),
            (0.4, 0.264),
        ],
        24,
        7.0,
        0.07,
        |u| 0.06 * (2.0 * ((u + 1.0) * 4.0).fract() - 1.0).abs(),
        None,
        |_, _| m,
    );
    // The stiff collar standing up behind the head.
    let row = |y: f32, half: f32, k: f32| -> Vec<Node> {
        (0..=6)
            .map(|j| {
                let u = 1.0 - j as f32 / 3.0;
                Node {
                    p: Vec3::new(half * u, y + 0.03 * u * u, 0.02 - 0.05 * u * u),
                    s: 0.0,
                    t: 0.0,
                    k,
                }
            })
            .collect()
    };
    let grid = [row(0.93, 0.13, 0.9), row(0.84, 0.085, 0.5)];
    art.smooth(70.0, |a| sheet(a, &grid, None, |_, _| m));
}

fn cape_before(art: &mut Art) {
    lappets(art, wool(MOSS), None, 0.02);
    for s in [1.0f32, -1.0] {
        let at = |x: f32, y: f32, u: f32, t: f32| {
            node(
                Vec3::new(s * (x + s * u * 0.012), y, -0.056),
                0.5 - 0.5 * u,
                t,
            )
        };
        let row = |x: f32, y: f32, t: f32| vec![at(x, y, 1.0, t), at(x, y, -1.0, t)];
        sheet(
            art,
            &[
                row(0.042, 0.86, 0.0),
                row(0.046, 0.81, 0.5),
                row(0.056, 0.755, 1.0),
            ],
            Some(EMBROIDERY),
            |_, _| PATCH,
        );
    }
    clasped(art, 0.018);
}

fn shroud_behind(art: &mut Art) {
    let first = art.mesh.vertices.len();
    garment(
        art,
        &[
            (0.862, 0.09),
            (0.8, 0.165),
            (0.62, 0.226),
            (0.42, 0.222),
            (0.24, 0.226),
            (0.05, 0.232),
        ],
        21,
        7.0,
        0.06,
        |u| 0.15 * (0.5 + 0.5 * (((u + 1.0) * 10.5).round() * 2.9).sin()),
        None,
        |_, _| wool(LINEN),
    );
    // Stained from the foot up, as it lay.
    art.bake(first, |_, p| {
        1.0 - 0.5 * ((0.6 - p.y) / 0.5).clamp(0.0, 1.0)
    });
    for (y, tilt) in [(0.56f32, 0.02f32), (0.36, -0.024), (0.2, 0.018)] {
        let pts: Vec<Vec3> = (0..=8)
            .map(|i| {
                let u = 1.0 - i as f32 / 4.0;
                Vec3::new(
                    0.232 * u,
                    y + tilt * u,
                    -0.062 * (1.0 - u * u).sqrt() - 0.01,
                )
            })
            .collect();
        cord(art, &pts, 0.0075, 5, CORD);
    }
}

fn shroud_before(art: &mut Art) {
    let m = wool(LINEN);
    lappets(art, m, None, -0.01);
    hood_down(art, m);
    cord(
        art,
        &[
            Vec3::new(0.062, 0.812, -0.056),
            Vec3::new(0.03, 0.796, -0.062),
            Vec3::new(-0.03, 0.796, -0.062),
            Vec3::new(-0.062, 0.812, -0.056),
        ],
        0.0065,
        5,
        CORD,
    );
    for x in [0.012f32, -0.014] {
        cord(
            art,
            &[
                Vec3::new(0.0, 0.794, -0.066),
                Vec3::new(x, 0.765, -0.064),
                Vec3::new(1.6 * x, 0.735, -0.06),
            ],
            0.005,
            4,
            CORD,
        );
    }
}

fn mantle_behind(art: &mut Art) {
    garment(
        art,
        &[
            (0.862, 0.11),
            (0.8, 0.2),
            (0.62, 0.246),
            (0.44, 0.258),
            (0.27, 0.268),
        ],
        20,
        6.0,
        0.07,
        |_| 0.0,
        None,
        |_, _| wool(UMBER),
    );
    hemmed(art, 0.3, 0.268, 0.25, 0.271);
}

fn mantle_before(art: &mut Art) {
    lappets(art, wool(UMBER), None, 0.03);
    furred_collar(art, 0.078, PALE_FUR);
    boss(
        art,
        Vec3::new(0.0, 0.79, -0.075),
        &[(0.0, 0.021), (0.007, 0.0225), (0.011, 0.016), (0.018, 0.0)],
        10,
        BRASS,
    );
}

fn pelisse_behind(art: &mut Art) {
    let m = wool(GREY);
    garment(
        art,
        &[
            (0.862, 0.1),
            (0.8, 0.19),
            (0.64, 0.232),
            (0.5, 0.236),
            (0.36, 0.244),
        ],
        18,
        6.0,
        0.07,
        |_| 0.0,
        None,
        |_, _| m,
    );
    // Its sleeves, hanging empty beside the arms, and their cuffs.
    art.mirrored(|a| {
        a.smooth(70.0, |a| {
            a.sweep(
                &[
                    (Vec3::new(0.19, 0.8, -0.02), 0.035, 0.03),
                    (Vec3::new(0.234, 0.66, -0.02), 0.032, 0.026),
                    (Vec3::new(0.246, 0.5, -0.02), 0.027, 0.02),
                    (Vec3::new(0.25, 0.4, -0.02), 0.03, 0.02),
                ],
                8,
                0.0,
                Vec3::Z,
                true,
                m,
            );
        });
        let cuff: Vec<Vec3> = (0..3)
            .map(|k| Vec3::new(0.224 + 0.02 * k as f32, 0.402, -0.044))
            .collect();
        tufts(
            a,
            &cuff,
            |_| Vec3::new(0.0, -0.05, 0.004),
            0.016,
            0.012,
            BROWN_FUR,
        );
    });
    let hem: Vec<Vec3> = (0..17)
        .map(|k| {
            let u = 1.0 - k as f32 / 8.0;
            Vec3::new(
                0.24 * u,
                0.37,
                -0.07 * (1.0 - u * u).max(0.0).sqrt() - 0.008,
            )
        })
        .collect();
    tufts(
        art,
        &hem,
        |_| Vec3::new(0.0, -0.055, 0.01),
        0.02,
        0.014,
        BROWN_FUR,
    );
}

fn pelisse_before(art: &mut Art) {
    lappets(art, wool(GREY), None, 0.0);
    furred_collar(art, 0.05, BROWN_FUR);
    // The braided cord that keeps it on, across the breast.
    for (y, sag) in [(0.768f32, 0.03f32), (0.752, 0.05)] {
        let pts: Vec<Vec3> = (0..=6)
            .map(|i| {
                let u = 1.0 - i as f32 / 3.0;
                Vec3::new(0.115 * u, y - sag * (1.0 - u * u), -0.06)
            })
            .collect();
        cord(art, &pts, 0.0055, 5, BRASS);
    }
    for s in [1.0f32, -1.0] {
        bead(art, Vec3::new(s * 0.117, 0.76, -0.062), 0.0135, BRASS);
    }
}

fn cope_behind(art: &mut Art) {
    garment(
        art,
        &[
            (0.862, 0.1),
            (0.8, 0.195),
            (0.62, 0.245),
            (0.42, 0.258),
            (0.24, 0.266),
            (0.08, 0.27),
        ],
        18,
        5.0,
        0.07,
        |u| 0.05 * u * u,
        Some((DAMASK, 4.5)),
        |_, _| SEA,
    );
    // The gold hem follows the cut of it.
    let n = 14;
    let row = |up: f32, s: f32| -> Vec<Node> {
        (0..=n)
            .map(|j| {
                let u = 1.0 - 2.0 * j as f32 / n as f32;
                let z = -0.07 * (1.0 - u * u).sqrt() - 0.005;
                node(
                    Vec3::new(0.271 * u, 0.076 + 0.05 * u * u + up, z),
                    s,
                    j as f32 / 2.0,
                )
            })
            .collect()
    };
    art.smooth(70.0, |a| {
        sheet(
            a,
            &[row(0.045, 0.0), row(0.0, 1.0)],
            Some(EMBROIDERY),
            |_, _| PATCH,
        )
    });
}

fn cope_before(art: &mut Art) {
    lappets(art, SEA, Some(DAMASK), 0.03);
    // The gold bands down its front edges as far as the breast, and the
    // morse between them.
    for s in [1.0f32, -1.0] {
        let row = |x: f32, y: f32, t: f32| -> Vec<Node> {
            [0.017f32, -0.017]
                .map(|d| node(Vec3::new(s * x + d, y, -0.058), 0.5 - d / 0.034, t))
                .to_vec()
        };
        sheet(
            art,
            &[
                row(0.046, 0.868, 0.0),
                row(0.044, 0.8, 0.8),
                row(0.07, 0.73, 1.6),
            ],
            Some(EMBROIDERY),
            |_, _| PATCH,
        );
    }
    art.lathe(
        stem(Vec3::new(0.0, 0.795, -0.06), Vec3::NEG_Z),
        &[(0.0, 0.038), (0.008, 0.038), (0.014, 0.02)],
        4,
        0.0,
        BRASS,
    );
    stud(
        art,
        Vec3::new(0.0, 0.795, -0.074),
        Vec3::NEG_Z,
        0.013,
        SILVER,
    );
}

/// A leg or a tail of hide with the fur running down it.
fn furred(art: &mut Art, path: &[(Vec3, f32, f32)], m: Mat) {
    let first = art.mesh.vertices.len();
    art.smooth(80.0, |a| a.sweep(path, 7, 0.0, Vec3::Z, false, m));
    let (a, b) = (path[0].0, path[path.len() - 1].0);
    let d = b - a;
    for v in &mut art.mesh.vertices[first..] {
        let p = Vec3::from(v.position) - a;
        let side = p.dot(d.cross(Vec3::Z).normalize());
        v.uv = FUR.uv(
            0.5 + (side - 0.6 * p.z) * 5.0,
            p.dot(d) / d.length_squared() * 0.9,
        );
    }
}

fn pelt_behind(art: &mut Art) {
    garment(
        art,
        &[
            (0.862, 0.1),
            (0.8, 0.19),
            (0.66, 0.234),
            (0.5, 0.238),
            (0.36, 0.215),
        ],
        16,
        3.0,
        0.06,
        |u| 0.03 * (u * 31.0).sin(),
        Some((FUR, 8.0)),
        |_, _| WOLF,
    );
    let fringe: Vec<Vec3> = (0..15)
        .map(|k| {
            let u = 1.0 - k as f32 / 7.0;
            Vec3::new(
                0.212 * u,
                0.385,
                -0.05 * (1.0 - u * u).max(0.0).sqrt() - 0.008,
            )
        })
        .collect();
    tufts(
        art,
        &fringe,
        |_| Vec3::new(0.0, -0.07, 0.01),
        0.022,
        0.014,
        WOLF,
    );
    for s in [1.0f32, -1.0] {
        furred(
            art,
            &[
                (Vec3::new(s * 0.18, 0.44, -0.02), 0.045, 0.02),
                (Vec3::new(s * 0.216, 0.29, -0.024), 0.03, 0.016),
                (Vec3::new(s * 0.224, 0.2, -0.024), 0.031, 0.017),
                (Vec3::new(s * 0.226, 0.165, -0.02), 0.0, 0.0),
            ],
            WOLF,
        );
    }
    furred(
        art,
        &[
            (Vec3::new(0.0, 0.42, -0.06), 0.022, 0.018),
            (Vec3::new(0.012, 0.3, -0.066), 0.036, 0.024),
            (Vec3::new(0.004, 0.19, -0.066), 0.03, 0.02),
            (Vec3::new(-0.008, 0.11, -0.06), 0.0, 0.0),
        ],
        dyed(0.42, 0.38, 0.35),
    );
}

fn pelt_before(art: &mut Art) {
    furred_collar(art, 0.07, WOLF);
    // The forelegs, brought over the shoulders and knotted on the breast.
    for s in [1.0f32, -1.0] {
        furred(
            art,
            &[
                (Vec3::new(s * 0.15, 0.838, -0.03), 0.034, 0.02),
                (Vec3::new(s * 0.085, 0.79, -0.062), 0.026, 0.018),
                (Vec3::new(s * 0.012, 0.752, -0.072), 0.02, 0.016),
                (Vec3::new(-s * 0.03, 0.7, -0.07), 0.026, 0.017),
                (Vec3::new(-s * 0.04, 0.664, -0.064), 0.0, 0.0),
            ],
            dyed(0.5, 0.46, 0.41),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_cloak_hangs_from_the_shoulders_and_nothing_else_does() {
        for &base in Base::ALL {
            let cloak = base.def().piece == Piece::Back(BackKind::Cloak);
            let hung = as_worn(base);
            assert_eq!(hung.is_some(), cloak, "{base:?}");
            let Some(Hung { behind, before }) = hung else {
                continue;
            };
            let span = |mesh: &MeshData| {
                mesh.vertices.iter().fold(
                    (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
                    |(lo, hi), v| (lo.min(v.position.into()), hi.max(v.position.into())),
                )
            };
            // From the shoulders to below the belt and clear of the floor,
            // wider than the arms but inside the figure's picture.
            let (lo, hi) = span(&behind);
            assert!(
                hi.y > 0.84 && lo.y > 0.0 && lo.y < 0.45,
                "{base:?} {lo} {hi}"
            );
            assert!(hi.x > 0.22 && hi.x < 0.285 && lo.x > -0.285, "{base:?}");
            // What comes to the front is about the shoulders and the breast.
            let (lo, hi) = span(&before);
            assert!(lo.y > 0.62 && hi.y < 0.95, "{base:?} {lo} {hi}");
            for mesh in [&behind, &before] {
                for t in mesh.indices.as_chunks::<3>().0 {
                    let [a, b, c] = t.map(|i| mesh.vertices[i as usize]);
                    let p = [a, b, c].map(|v| Vec3::from(v.position));
                    let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize();
                    assert!(n.is_finite(), "{base:?} has a sliver at {}", p[0]);
                    for v in [a, b, c] {
                        assert!(n.dot(v.normal.into()) > 0.0, "{base:?} at {}", p[0]);
                        assert!(Vec3::from(v.tint).min_element() >= 0.0, "{base:?}");
                    }
                }
            }
        }
    }
}
