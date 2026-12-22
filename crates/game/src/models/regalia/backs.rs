//! What goes on the back: cloth and hide laid out flat with their folds in
//! them, each its own cut, and what an archer carries arrows in.

use super::bench::*;
use super::*;
use crate::textures::{
    gear::{CLOAK_DYE, QUIVER},
    regalia::{CASE, DAMASK, EMBROIDERY, FUR},
};

/// A garment laid out, seen from over it.
const SPREAD: IconView = IconView::new(10.0, 72.0, 0.0);
/// A long thing on the slant, its mouth to the upper right.
const SLUNG: IconView = IconView::new(18.0, 66.0, 34.0);

pub(super) fn work(base: Base) -> Work {
    match base {
        Base::Cape => Work::new(cape, Pose::Laid, SPREAD),
        Base::Shroud => Work::new(shroud, Pose::Laid, SPREAD),
        Base::Mantle => Work::new(mantle, Pose::Laid, SPREAD),
        Base::Pelisse => Work::new(pelisse, Pose::Laid, SPREAD),
        Base::Cope => Work::new(cope, Pose::Laid, SPREAD),
        Base::Pelt => Work::new(pelt, Pose::Laid, SPREAD),
        Base::Quiver => Work::new(quiver, Pose::Laid, SLUNG),
        Base::ArrowCase => Work::new(arrow_case, Pose::Laid, SLUNG),
        Base::BoltCase => Work::new(bolt_case, Pose::Laid, SLUNG),
        Base::Sheaf => Work::new(sheaf, Pose::Laid, SLUNG),
        _ => Work::new(cloak, Pose::Laid, SPREAD),
    }
}

/// Dyed wool of `dye`, and its lining, which light hardly reaches.
fn wool([r, g, b]: [f32; 3]) -> (Mat, Mat) {
    (
        Mat::new(layer::CLOTH, r, g, b),
        Mat::new(layer::CLOTH, r * 0.36, g * 0.36, b * 0.36),
    )
}

/// A hem torn and worn: short and long by turns, no two alike.
fn ragged(u: f32, deep: f32) -> f32 {
    let n = ((u + 1.0) * 8.0).round();
    deep * (0.5 + 0.5 * (n * 2.4 + 0.8).sin()) * (0.6 + 0.4 * (n * 5.1).cos())
}

/// A hood lying open on its back over the neck at height `y`.
fn hood(art: &mut Art, y: f32, size: f32, out: Mat, inside: Mat) {
    art.smooth(80.0, |a| {
        a.drape(
            Vec3::new(0.0, y, -0.036 * size),
            (0.95, TAU - 0.95),
            8,
            &[
                (0.0, 0.05 * size, 0.026 * size),
                (0.035 * size, 0.062 * size, 0.036 * size),
                (0.075 * size, 0.054 * size, 0.034 * size),
                (0.105 * size, 0.031 * size, 0.021 * size),
                (0.122 * size, 0.0, 0.0),
            ],
            &[0.0],
            out,
            Some(inside),
        );
    });
}

/// Two round clasps either side of the throat and a chain between them.
fn clasps(art: &mut Art, x: f32, y: f32, z: f32, r: f32) {
    for s in [1.0, -1.0] {
        boss(
            art,
            Vec3::new(s * x, y, z),
            &[(0.0, r), (0.006, r), (0.008, 0.7 * r), (0.013, 0.0)],
            8,
            BRASS,
        );
    }
    let pts: Vec<Vec3> = (0..=6)
        .map(|i| {
            let v = i as f32 / 3.0 - 1.0;
            Vec3::new(x * v, y - 0.014 * (1.0 - v * v), z - 0.01)
        })
        .collect();
    chain(art, &pts, 0.0045, BRASS);
}

/// The plain cloak: dark red wool to the heels, hooded, open down the
/// front on its lining, two brass clasps and a chain at the throat, its hem
/// worn ragged.
fn cloak(art: &mut Art) {
    let (out, inside) = wool(CLOAK_DYE.map(|c| c * 1.25));
    garment(
        art,
        &[
            (0.115, 0.055),
            (0.088, 0.1),
            (0.045, 0.122),
            (-0.03, 0.137),
            (-0.11, 0.152),
            (-0.19, 0.166),
        ],
        16,
        5.0,
        0.032,
        |u| ragged(u, 0.02),
        None,
        |i, j| {
            if (7..9).contains(&j) && i > 0 {
                inside
            } else {
                out
            }
        },
    );
    hood(art, 0.09, 1.05, out, inside);
    clasps(art, 0.03, 0.082, -0.036, 0.0145);
}

/// A half cape for a swordsman: moss green, to the waist only, a high
/// stiff collar, its hem cut in points and bound with gold thread.
fn cape(art: &mut Art) {
    let (out, inside) = wool([0.17, 0.23, 0.11]);
    garment(
        art,
        &[
            (0.085, 0.06),
            (0.06, 0.118),
            (0.01, 0.15),
            (-0.045, 0.17),
            (-0.1, 0.184),
        ],
        18,
        4.5,
        0.03,
        |u| {
            // Points cut in the hem, one to every three columns.
            let v = ((u + 1.0) * 3.0).fract();
            0.052 * (2.0 * v - 1.0).abs()
        },
        None,
        |_, _| out,
    );
    // The collar standing round the neck, its lining to the front.
    art.smooth(70.0, |a| {
        a.drape(
            Vec3::new(0.0, 0.078, -0.034),
            (0.7, TAU - 0.7),
            10,
            &[
                (0.0, 0.052, 0.024),
                (0.03, 0.062, 0.03),
                (0.062, 0.08, 0.036),
            ],
            &[0.0],
            out,
            Some(inside),
        );
    });
    // Gold thread along the shoulders' edge.
    for s in [1.0f32, -1.0] {
        let row = |y: f32, x: f32, half: f32, z: f32, t: f32| {
            let (l, r) = (x + half, x - half);
            vec![
                node(Vec3::new(s * if s > 0.0 { l } else { r }, y, z), 0.0, t),
                node(Vec3::new(s * if s > 0.0 { r } else { l }, y, z), 1.0, t),
            ]
        };
        let grid = vec![
            row(0.085, 0.022, 0.011, -0.04, 0.0),
            row(0.03, 0.026, 0.012, -0.044, 0.5),
            row(-0.066, 0.032, 0.013, -0.045, 1.0),
        ];
        sheet(art, &grid, Some(EMBROIDERY), |_, _| PATCH);
    }
    clasps(art, 0.034, 0.072, -0.042, 0.0155);
}

/// Grave linen: a long narrow winding sheet with a hood sewn in the head of
/// it, bone grey and stained, torn to strips at the foot and still bound
/// round with the cords it was buried in.
fn shroud(art: &mut Art) {
    let out = Mat::new(layer::CLOTH, 0.74, 0.68, 0.53);
    let inside = Mat::new(layer::CLOTH, 0.12, 0.105, 0.085);
    let first = art.mesh.vertices.len();
    garment(
        art,
        &[
            (0.12, 0.052),
            (0.09, 0.083),
            (0.04, 0.092),
            (-0.03, 0.088),
            (-0.1, 0.096),
            (-0.165, 0.108),
            (-0.235, 0.118),
        ],
        15,
        6.0,
        0.036,
        |u| {
            let n = ((u + 1.0) * 7.5).round();
            0.075 * (0.5 + 0.5 * (n * 2.9).sin())
        },
        None,
        |_, _| out,
    );
    hood(art, 0.1, 1.05, out, inside);
    // What soaked up into it from below.
    art.bake(first, |_, p| {
        let damp = ((-0.02 - p.y) / 0.2).clamp(0.0, 1.0);
        1.0 - 0.45 * damp - 0.1 * (40.0 * p.x + 25.0 * p.y).sin().max(0.0)
    });
    for (y, tilt) in [(0.045, 0.012), (-0.035, -0.014), (-0.115, 0.01)] {
        let half = 0.094;
        let pts: Vec<Vec3> = (0..=5)
            .map(|i| {
                let u = 1.0 - i as f32 / 2.5;
                let z = -0.039 * (1.0 - u * u).max(0.0).sqrt() - 0.005;
                Vec3::new(u * half, y + tilt * u, z)
            })
            .collect();
        cord(art, &pts, 0.0052, 4, CORD);
    }
    // The knot of one of them.
    bead(art, Vec3::new(0.012, 0.046, -0.047), 0.0105, CORD);
    for (x, y) in [(0.03, 0.012), (-0.006, 0.004)] {
        cord(
            art,
            &[
                Vec3::new(0.012, 0.044, -0.048),
                Vec3::new((x + 0.012) / 2.0 + 0.004, 0.026, -0.05),
                Vec3::new(x, y, -0.046),
            ],
            0.0036,
            4,
            CORD,
        );
    }
}

/// A great man's mantle: heavy umber wool, short and very full, under a
/// broad collar of pale fur, a gold border round its hem and a gold clasp.
fn mantle(art: &mut Art) {
    let (out, _) = wool([0.3, 0.19, 0.11]);
    let rows = [
        (0.1, 0.07),
        (0.07, 0.13),
        (0.01, 0.158),
        (-0.06, 0.176),
        (-0.105, 0.185),
    ];
    garment(art, &rows, 16, 4.0, 0.04, |_| 0.0, None, |_, _| out);
    // The border: the garment again, a hand deep at the hem.
    garment(
        art,
        &[(-0.112, 0.187), (-0.142, 0.193)],
        16,
        4.0,
        0.034,
        |_| 0.0,
        None,
        |_, _| dyed(0.0, 0.0, 0.0),
    );
    border(art, -0.112, 0.187, -0.146, 0.194);
    // The collar, two rows of fur lying down over the shoulders.
    let ring = |r: f32, y: f32, z: f32, n: usize| -> Vec<Vec3> {
        (0..n)
            .map(|k| {
                let a = (k as f32 + 0.5) / n as f32 * TAU * 0.78 - PI * 0.78;
                Vec3::new(1.32 * r * a.sin(), y - 0.72 * r * a.cos(), z)
            })
            .collect()
    };
    let pale = dyed(0.95, 0.86, 0.72);
    let from = Vec3::new(0.0, 0.098, 0.0);
    for (r, z, n, long) in [(0.07, -0.03, 12, 0.05), (0.046, -0.044, 9, 0.05)] {
        tufts(
            art,
            &ring(r, 0.098, z, n),
            |p| {
                let d = (p - from) * Vec3::new(1.0, 1.0, 0.0);
                (d.normalize() * Vec3::new(1.0, 1.0, 0.0)).normalize() * long + Vec3::Z * 0.012
            },
            0.03,
            0.014,
            pale,
        );
    }
    boss(
        art,
        Vec3::new(0.0, 0.052, -0.052),
        &[(0.0, 0.02), (0.006, 0.0215), (0.009, 0.016), (0.017, 0.0)],
        10,
        BRASS,
    );
}

/// A strip of gold thread along a hem between two heights, following the
/// folds of a [`garment`].
fn border(art: &mut Art, y0: f32, half0: f32, y1: f32, half1: f32) {
    // It replaces the garment's own cells there, painted black till now.
    art.mesh.vertices.iter_mut().for_each(|v| {
        if v.layer == layer::REGALIA && v.tint == [0.0; 3] {
            let [x, y, _] = v.position;
            let half = half0 + (half1 - half0) * ((y0 - y) / (y0 - y1)).clamp(0.0, 1.0);

            let along = (0.5 - x / half / 2.0) * 3.0;
            v.uv = EMBROIDERY.uv(
                ((y0 - y) / (y0 - y1)).clamp(0.0, 1.0),
                along - along.floor(),
            );
            let shade = 1.1 - 0.35 * v.normal[0].abs();
            v.tint = [shade; 3];
        }
    });
}

/// A horseman's pelisse: a short grey coat worn off the shoulders, brown
/// fur at its neck, cuffs and hem, five gold braids across the breast and
/// its sleeves hanging empty.
fn pelisse(art: &mut Art) {
    let (out, _) = wool([0.2, 0.22, 0.24]);
    garment(
        art,
        &[
            (0.12, 0.055),
            (0.1, 0.084),
            (0.04, 0.086),
            (-0.03, 0.08),
            (-0.1, 0.092),
            (-0.15, 0.102),
        ],
        12,
        3.0,
        0.04,
        |_| 0.0,
        None,
        |_, _| out,
    );
    art.mirrored(|a| {
        a.smooth(70.0, |a| {
            a.sweep(
                &[
                    (Vec3::new(0.05, 0.098, -0.022), 0.026, 0.022),
                    (Vec3::new(0.1, 0.07, -0.021), 0.029, 0.021),
                    (Vec3::new(0.134, 0.0, -0.019), 0.026, 0.019),
                    (Vec3::new(0.15, -0.075, -0.018), 0.029, 0.018),
                ],
                6,
                0.0,
                Vec3::Z,
                true,
                out,
            );
            // The cuff.
            a.sweep(
                &[
                    (Vec3::new(0.146, -0.062, -0.019), 0.033, 0.021),
                    (Vec3::new(0.15, -0.08, -0.02), 0.038, 0.023),
                    (Vec3::new(0.153, -0.1, -0.019), 0.033, 0.02),
                ],
                6,
                0.0,
                Vec3::Z,
                true,
                Mat::new(layer::CLOTH, 0.01, 0.0, 0.0),
            );
        });
    });
    let brown = dyed(0.62, 0.42, 0.27);
    for v in &mut art.mesh.vertices {
        if v.tint[0] < 0.011 && v.layer == layer::CLOTH {
            let [x, y, z] = v.position;
            v.layer = layer::REGALIA;
            v.uv = FUR.uv((x.abs() - 0.11) / 0.09 + z * 4.0, (-0.05 - y) / 0.06);
            v.tint = brown.tint.to_array();
        }
    }
    let hem: Vec<Vec3> = (0..11)
        .map(|k| {
            let u = 1.0 - k as f32 / 5.0;
            Vec3::new(
                0.102 * u,
                -0.145,
                -0.005 - 0.032 * (1.0 - u * u).max(0.0).sqrt(),
            )
        })
        .collect();
    tufts(
        art,
        &hem,
        |_| Vec3::new(0.0, -0.036, 0.008),
        0.0145,
        0.01,
        brown,
    );
    let neck: Vec<Vec3> = (0..9)
        .map(|k| {
            let a = (k as f32 - 4.0) / 4.0 * 2.5;
            Vec3::new(0.05 * a.sin(), 0.128 - 0.024 * a.cos(), -0.04)
        })
        .collect();
    tufts(
        art,
        &neck,
        |p| (Vec3::new(p.x, p.y - 0.132, 0.0).normalize() * 0.034) + Vec3::Z * 0.01,
        0.02,
        0.012,
        brown,
    );
    for k in 0..5 {
        let y = 0.066 - 0.04 * k as f32;
        let half = 0.052 - 0.003 * k as f32;
        let pts: Vec<Vec3> = (0..=2)
            .map(|i| {
                let u = 1.0 - i as f32;
                Vec3::new(
                    half * u,
                    y - 0.006 * (1.0 - u.abs()),
                    -0.046 + 0.012 * u * u,
                )
            })
            .collect();
        bar(art, &pts, 0.0048, 0.005, BRASS);
        stud(
            art,
            Vec3::new(0.0, y - 0.006, -0.048),
            Vec3::NEG_Z,
            0.0095,
            BRASS,
        );
    }
}

/// A priest's cope: a half circle of heavy patterned cloth in a dull sea
/// blue, a broad band of gold work down each front edge and round the hem,
/// and a square gold morse to hold it.
fn cope(art: &mut Art) {
    let cloth = dyed(0.26, 0.36, 0.42);
    let rows = [
        (0.13, 0.05),
        (0.095, 0.115),
        (0.03, 0.158),
        (-0.045, 0.174),
        (-0.11, 0.16),
        (-0.15, 0.13),
    ];
    garment(
        art,
        &rows,
        14,
        3.5,
        0.034,
        |u| 0.045 * u * u,
        Some((DAMASK, 3.5)),
        |_, _| cloth,
    );
    // The bands down its two front edges, which hang together.
    for s in [1.0f32, -1.0] {
        let mut grid = Vec::new();
        for (i, y) in [0.126f32, 0.07, 0.0, -0.075, -0.146]
            .into_iter()
            .enumerate()
        {
            let (a, b) = (0.004, 0.042);
            let z = |x: f32| -0.041 * (1.0 - (x / 0.17).powi(2)).sqrt() - 0.005;
            let (l, r) = if s > 0.0 { (b, a) } else { (-a, -b) };
            grid.push(vec![
                node(Vec3::new(l, y, z(l)), 0.0, i as f32 / 2.0),
                node(Vec3::new(r, y, z(r)), 1.0, i as f32 / 2.0),
            ]);
        }
        sheet(art, &grid, Some(EMBROIDERY), |_, _| PATCH);
    }
    // The hem's band.
    let hem: Vec<(Vec2, Vec2)> = (0..=12)
        .map(|k| {
            let u = 1.0 - k as f32 / 6.0;
            let y = -0.15 + 0.045 * u * u;
            (
                Vec2::new(0.145 * u, y + 0.024),
                Vec2::new(0.138 * u, y - 0.004),
            )
        })
        .collect();
    let lift = |x: f32| -0.026 * (1.0 - (x / 0.16).powi(2)).max(0.0).sqrt() - 0.012;
    let row = |top: bool| -> Vec<Node> {
        hem.iter()
            .enumerate()
            .map(|(k, &(a, b))| {
                let p = if top { a } else { b };
                node(
                    Vec3::new(p.x, p.y, lift(p.x)),
                    if top { 0.0 } else { 1.0 },
                    k as f32 / 4.0,
                )
            })
            .collect()
    };
    art.smooth(70.0, |a| {
        sheet(a, &[row(true), row(false)], Some(EMBROIDERY), |_, _| PATCH)
    });
    // The collar's fold and the morse.
    bar(
        art,
        &[
            Vec3::new(0.056, 0.136, -0.02),
            Vec3::new(0.0, 0.122, -0.046),
            Vec3::new(-0.056, 0.136, -0.02),
        ],
        0.012,
        0.014,
        cloth_edge(),
    );
    art.lathe(
        stem(Vec3::new(0.0, 0.074, -0.044), Vec3::NEG_Z),
        &[(0.0, 0.034), (0.007, 0.034), (0.013, 0.018)],
        4,
        0.0,
        BRASS,
    );
    stud(
        art,
        Vec3::new(0.0, 0.074, -0.057),
        Vec3::NEG_Z,
        0.011,
        SILVER,
    );
}

fn cloth_edge() -> Mat {
    Mat::new(layer::CLOTH, 0.12, 0.16, 0.19)
}

/// A wolf's pelt to throw over the shoulders, its mask and paws left on.
fn pelt(art: &mut Art) {
    let grey = dyed(0.8, 0.76, 0.7);
    let dark = dyed(0.42, 0.38, 0.35);
    let pale = dyed(1.0, 0.94, 0.82);
    // The body, a dark saddle down its spine.
    let rows = [
        (0.115f32, 0.036f32),
        (0.085, 0.07),
        (0.045, 0.082),
        (-0.01, 0.07),
        (-0.07, 0.074),
        (-0.115, 0.07),
        (-0.15, 0.03),
    ];
    let us = [1.0f32, 0.74, 0.4, 0.0, -0.4, -0.74, -1.0];
    let grid: Vec<Vec<Node>> = rows
        .iter()
        .enumerate()
        .map(|(i, &(y, half))| {
            us.iter()
                .enumerate()
                .map(|(j, &u)| {
                    let z =
                        0.026 * (1.0 - u * u).sqrt() + 0.004 * ((i * 3 + j * 5) % 4) as f32 / 3.0;
                    let rag = if u.abs() > 0.99 {
                        0.006 * ((i * 7 % 3) as f32 - 1.0)
                    } else {
                        0.0
                    };
                    node(
                        Vec3::new(u * half + u * rag, y, if u.abs() > 0.99 { 0.0 } else { -z }),
                        j as f32 * 0.5,
                        i as f32 * 0.5,
                    )
                })
                .collect()
        })
        .collect();
    art.smooth(80.0, |a| {
        sheet(a, &grid, Some(FUR), |_, j| match j {
            2 | 3 => dark,
            0 | 5 => pale,
            _ => grey,
        });
    });
    let furred = |art: &mut Art, path: &[(Vec3, f32, f32)], m: Mat| {
        let first = art.mesh.vertices.len();
        art.smooth(80.0, |a| a.sweep(path, 6, 0.0, Vec3::Z, false, m));
        let (a, b) = (path[0].0, path[path.len() - 1].0);
        let d = b - a;
        for v in &mut art.mesh.vertices[first..] {
            let p = Vec3::from(v.position) - a;
            let t = p.dot(d) / d.length_squared();
            let side = p.dot(d.cross(Vec3::Z).normalize());
            v.uv = FUR.uv(0.5 + (side - p.z * 0.6) * 9.0, t * 0.9);
        }
    };
    // Four legs flung out, darker at the paw, and the tail.
    for s in [1.0f32, -1.0] {
        for (a, b, c, r) in [
            ((0.05, 0.085), (0.115, 0.098), (0.165, 0.07), 0.026),
            ((0.05, -0.105), (0.1, -0.135), (0.13, -0.19), 0.027),
        ] {
            let at = |(x, y): (f32, f32), z: f32| Vec3::new(s * x, y, z);
            furred(
                art,
                &[
                    (at(a, -0.012), r, 0.012),
                    (at(b, -0.011), 0.8 * r, 0.011),
                    (at(c, -0.008), 0.55 * r, 0.008),
                ],
                grey,
            );
            let end = at(c, -0.0085);
            let way = (end - at(b, -0.0085)).normalize();
            furred(
                art,
                &[
                    (end - way * 0.008, 0.5 * r, 0.0085),
                    (end + way * 0.012, 0.75 * r, 0.0095),
                    (end + way * 0.03, 0.0, 0.0),
                ],
                dark,
            );
        }
    }
    furred(
        art,
        &[
            (Vec3::new(0.0, -0.14, -0.013), 0.014, 0.012),
            (Vec3::new(0.012, -0.18, -0.017), 0.024, 0.016),
            (Vec3::new(0.026, -0.22, -0.015), 0.02, 0.014),
            (Vec3::new(0.032, -0.242, -0.008), 0.0, 0.0),
        ],
        dark,
    );
    // The mask: a broad brow, a long muzzle towards the viewer's top, ears.
    furred(
        art,
        &[
            (Vec3::new(0.0, 0.095, -0.024), 0.036, 0.022),
            (Vec3::new(0.0, 0.135, -0.032), 0.04, 0.026),
            (Vec3::new(0.0, 0.168, -0.028), 0.026, 0.02),
            (Vec3::new(0.0, 0.205, -0.02), 0.0145, 0.013),
            (Vec3::new(0.0, 0.216, -0.015), 0.0, 0.0),
        ],
        grey,
    );
    bead(art, Vec3::new(0.0, 0.208, -0.028), 0.0085, HOLLOW);
    art.mirrored(|a| {
        a.sheet(
            &[
                Vec3::new(0.016, 0.118, -0.05),
                Vec3::new(0.05, 0.118, -0.03),
                Vec3::new(0.052, 0.086, -0.056),
            ],
            dyed(0.3, 0.26, 0.24),
            dyed(0.3, 0.26, 0.24),
        );
        bead(a, Vec3::new(0.0185, 0.156, -0.0455), 0.0062, SOCKET);
    });
}

// ---------------------------------------------------------------------------
// Arrows and what they go in.

const SHAFT: Mat = Mat::new(layer::WOOD, 1.0, 0.86, 0.66);
const GOOSE: Mat = dyed(0.95, 0.9, 0.8);
const DYED_RED: Mat = dyed(0.85, 0.22, 0.14);

/// The nocked end of an arrow standing out of something: its shaft from
/// `foot` up to its nock, flighted.
fn nocked(art: &mut Art, foot: Vec3, nock: Vec3, vane: Mat) {
    art.with_grain(nock - foot, |a| {
        a.limb(foot, nock, 0.0045, 0.0045, 4, SHAFT)
    });
    flights(art, nock, foot, 0.062, 0.0165, vane);
}

/// The plain quiver: a stitched leather tube bound in brass, a strap to
/// sling it by, half a dozen arrows in it.
fn quiver(art: &mut Art) {
    let (foot, mouth) = (Vec3::new(0.0, -0.17, 0.0), Vec3::new(0.0, 0.1, 0.0));
    let tube = along(foot, mouth, 1.0, 1.0);
    art.wrapped(
        layer::GEAR,
        QUIVER,
        foot,
        mouth,
        Vec3::new(0.6, 0.0, -0.8),
        TAU,
        |art| {
            art.smooth(60.0, |a| {
                a.lathe(
                    tube,
                    &[(0.0, 0.026), (0.05, 0.033), (0.5, 0.039), (1.0, 0.045)],
                    10,
                    0.0,
                    PAINTED,
                );
            });
        },
    );
    for (y0, y1, r) in [
        (-0.155, -0.135, 0.0362),
        (-0.02, 0.0, 0.0425),
        (0.082, 0.102, 0.0482),
    ] {
        upright(art, 0.0, 0.0, &[(y0, r), (y1, r + 0.001)], 10, BRASS);
    }
    upright(art, 0.0, 0.0, &[(0.1, 0.038), (0.1025, 0.038)], 8, HOLLOW);
    // The strap, slack along one side of it.
    let strap: Vec<Vec3> = [
        (-0.041, 0.075, -0.012),
        (-0.074, 0.05, -0.008),
        (-0.092, -0.01, 0.002),
        (-0.084, -0.075, 0.002),
        (-0.052, -0.125, -0.004),
        (-0.034, -0.14, -0.01),
    ]
    .map(|(x, y, z)| Vec3::new(x, y, z))
    .to_vec();
    bar(art, &strap, 0.0095, 0.004, HIDE);
    for (i, (x, z, high)) in [
        (0.018f32, -0.014f32, 0.215f32),
        (-0.012, -0.02, 0.228),
        (0.0, 0.004, 0.24),
        (-0.024, 0.004, 0.208),
        (0.026, 0.01, 0.205),
        (-0.002, 0.022, 0.222),
    ]
    .into_iter()
    .enumerate()
    {
        nocked(
            art,
            Vec3::new(x, 0.09, z),
            Vec3::new(1.9 * x, high, 1.7 * z),
            if i % 3 == 1 { DYED_RED } else { GOOSE },
        );
    }
}

/// A hard case for arrows: a flat box of tooled leather over wood, wider at
/// the head than the foot, brass at its corners, its lid thrown back on the
/// ends of the arrows in it.
fn arrow_case(art: &mut Art) {
    let (top, foot) = (0.105, -0.185);
    let (w1, w0, d) = (0.062, 0.044, 0.028);
    let dark = Mat::new(layer::LEATHER, 1.05, 0.86, 0.7);
    let corner = |s: f32, y: f32, w: f32, z: f32| Vec3::new(s * w, y, z);
    art.hexa(
        [
            corner(-1.0, foot, w0, -d),
            corner(1.0, foot, w0, -d),
            corner(-1.0, top, w1, -d),
            corner(1.0, top, w1, -d),
            corner(-1.0, foot, w0, d),
            corner(1.0, foot, w0, d),
            corner(-1.0, top, w1, d),
            corner(1.0, top, w1, d),
        ],
        dark,
    );
    // The tooled front, split across its middle so that it keeps its shape.
    let row = |y: f32| {
        let v = (top - y) / (top - foot);
        let w = w1 + (w0 - w1) * v;
        vec![
            node(Vec3::new(w, y, -d - 0.0006), 0.0, v),
            node(Vec3::new(0.0, y, -d - 0.0006), 0.5, v),
            node(Vec3::new(-w, y, -d - 0.0006), 1.0, v),
        ]
    };
    let grid: Vec<Vec<Node>> = (0..=4)
        .map(|i| row(top + (foot - top) * i as f32 / 4.0))
        .collect();
    sheet(art, &grid, Some(CASE), |_, _| dyed(0.9, 0.72, 0.56));
    // Brass round the mouth and the foot, and a strap with its buckle.
    let hoop = |art: &mut Art, y0: f32, y1: f32, w: f32, m: Mat| {
        art.block(
            Vec3::new(-w - 0.003, y0, -d - 0.0035),
            Vec3::new(w + 0.003, y1, d + 0.003),
            m,
        );
    };
    hoop(art, top - 0.014, top + 0.001, w1, BRASS);
    hoop(art, foot - 0.002, foot + 0.018, w0 + 0.001, BRASS);
    hoop(art, -0.052, -0.03, 0.053, DARK_HIDE);
    art.block(
        Vec3::new(-0.014, -0.057, -d - 0.008),
        Vec3::new(0.014, -0.025, -d - 0.003),
        BRASS,
    );
    art.block(
        Vec3::new(-0.007, -0.05, -d - 0.009),
        Vec3::new(0.007, -0.032, -d - 0.0075),
        DARK_HIDE,
    );
    art.block(
        Vec3::new(-w1 + 0.006, top, -d + 0.005),
        Vec3::new(w1 - 0.006, top + 0.0025, d - 0.005),
        HOLLOW,
    );
    // The lid, hinged at the viewer's left and swung right over.
    let hinge = Vec3::new(w1 + 0.002, top, 0.0);
    let lid = Affine3A::from_translation(hinge) * Affine3A::from_rotation_z(-1.9);
    art.transformed(lid, |a| {
        a.taper(
            Affine3A::from_translation(Vec3::new(-w1, 0.0, 0.0)),
            0.0,
            Vec2::new(w1 + 0.002, d + 0.003),
            0.036,
            Vec2::new(w1 - 0.012, d - 0.006),
            dark,
        );
    });
    for (i, (x, z)) in [
        (-0.04f32, -0.012f32),
        (-0.02, 0.008),
        (0.0, -0.01),
        (0.02, 0.01),
        (0.036, -0.012),
    ]
    .into_iter()
    .enumerate()
    {
        nocked(
            art,
            Vec3::new(x, top - 0.004, z),
            Vec3::new(x * 1.12, top + 0.085 + 0.012 * (i % 3) as f32, z),
            if i % 2 == 0 { GOOSE } else { DYED_RED },
        );
    }
}

/// A crossbowman's case: short, spreading to the foot and covered in
/// boar's hide with the bristle on, a wooden mouth, an iron hook for the
/// belt, and the bolts in it head up.
fn bolt_case(art: &mut Art) {
    let first = art.mesh.vertices.len();
    let squashed = Affine3A::from_scale(Vec3::new(1.0, 1.0, 0.52));
    art.smooth(60.0, |a| {
        a.lathe(
            squashed,
            &[
                (-0.15, 0.082),
                (-0.142, 0.088),
                (-0.1, 0.082),
                (-0.03, 0.06),
                (0.05, 0.05),
            ],
            12,
            0.0,
            dyed(0.56, 0.4, 0.28),
        );
    });
    for v in &mut art.mesh.vertices[first..] {
        let [x, y, z] = v.position;
        let a = x.atan2(-z / 0.52) / TAU + 0.5;
        // Twice round; the seam falls at the back, which lies on the floor.
        v.uv = FUR.uv((a * 2.0).fract(), ((0.05 - y) / 0.2).clamp(0.0, 1.0));
    }
    art.smooth(60.0, |a| {
        a.lathe(
            squashed,
            &[
                (0.044, 0.054),
                (0.05, 0.057),
                (0.064, 0.057),
                (0.068, 0.054),
            ],
            12,
            0.0,
            OAK,
        );
        a.lathe(
            squashed,
            &[(0.066, 0.046), (0.0695, 0.046)],
            12,
            0.0,
            HOLLOW,
        );
        a.lathe(
            squashed,
            &[(-0.128, 0.089), (-0.112, 0.0865)],
            12,
            0.0,
            DARK_HIDE,
        );
    });
    // The hook on its plate.
    art.block(
        Vec3::new(0.046, -0.03, -0.022),
        Vec3::new(0.062, 0.046, -0.006),
        IRON,
    );
    cord(
        art,
        &[
            Vec3::new(0.056, 0.03, -0.014),
            Vec3::new(0.078, 0.034, -0.014),
            Vec3::new(0.088, 0.014, -0.014),
            Vec3::new(0.082, -0.03, -0.014),
        ],
        0.005,
        5,
        IRON,
    );
    for (x, z, high, lean) in [
        (0.03f32, -0.01f32, 0.13f32, 0.25f32),
        (0.012, 0.008, 0.148, 0.1),
        (-0.006, -0.012, 0.138, -0.05),
        (-0.022, 0.006, 0.146, -0.2),
        (-0.036, -0.008, 0.122, -0.3),
    ] {
        let foot = Vec3::new(x, 0.06, z);
        let neck = Vec3::new(x + lean * 0.05, high, z);
        let d = (neck - foot).normalize();
        art.limb(foot, neck, 0.0062, 0.0062, 5, SHAFT);
        art.lathe(
            stem(neck - d * 0.004, d),
            &[(0.0, 0.0065), (0.016, 0.0125), (0.052, 0.0)],
            4,
            0.0,
            STEEL,
        );
    }
}

/// A sheaf of arrows with no quiver at all: ten of them tied in two places
/// with tarred cord, their heads spread at one end and their flights at the
/// other.
fn sheaf(art: &mut Art) {
    for k in 0..9 {
        let a = TAU * k as f32 / 8.0;
        let (r, long) = if k == 8 {
            (0.0, 0.012)
        } else {
            (0.013, 0.006 * ((k * 5 % 4) as f32 - 1.5))
        };
        let mid = Vec3::new(r * a.sin(), 0.0, r * a.cos());
        // Laid a little across each other, so that both ends spread.
        let twist = Vec3::new((a + 0.7).sin(), 0.0, (a + 0.7).cos() * 0.6)
            * if k == 8 { 0.0 } else { 0.031 };
        let head = mid + twist + Vec3::Y * (0.2 + long);
        let nock = mid - twist * 1.15 + Vec3::Y * (-0.21 + long);
        let d = (head - nock).normalize();
        art.with_grain(d, |a| a.tube(nock, head, 0.0045, 0.0045, 4, SHAFT));
        art.lathe(
            along(head - d * 0.002, head + d * 0.038, 0.0115, 0.0045),
            &[(0.0, 0.35), (0.3, 1.0), (1.0, 0.0)],
            4,
            0.0,
            STEEL,
        );
        flights(
            art,
            nock,
            head,
            0.066,
            0.0165,
            if k % 3 == 0 { DYED_RED } else { GOOSE },
        );
    }
    for y in [0.055f32, -0.075] {
        for (dy, r) in [(-0.0045, 0.0), (0.0045, 0.001)] {
            art.smooth(70.0, |a| {
                a.hoop(
                    Vec3::Y * (y + dy),
                    Vec2::splat(0.0225 + 0.06 * y.abs() * 0.4 + r),
                    0.005,
                    9,
                    3,
                    CORD,
                );
            });
        }
    }
}
