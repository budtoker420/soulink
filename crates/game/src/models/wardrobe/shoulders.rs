//! What is worn on the shoulders: pairs of plates lying side by side as
//! they were taken off, and what goes round the neck standing on its hem.

use super::*;

pub(super) fn build(base: Base, art: &mut Art) {
    match base {
        Base::Gorget => gorget(art),
        Base::Spaulders => spaulders(art),
        Base::Aventail => aventail(art),
        Base::Epaulettes => epaulettes(art),
        Base::Ailettes => ailettes(art),
        Base::Mantlet => mantlet(art),
        Base::Shawl => shawl(art),
        _ => pauldrons(art),
    }
}

pub(super) fn view(base: Base) -> IconView {
    match base {
        Base::Gorget => IconView::new(14.0, 24.0, 0.0),
        Base::Aventail | Base::Mantlet => IconView::new(12.0, 34.0, 0.0),
        _ => IconView::LAID,
    }
}

/// A pair of pauldrons: great domed plates, a haute-piece standing up at
/// the neck to turn a blade, brass along their edges and lames down the
/// arm.
fn pauldrons(art: &mut Art) {
    pair(art, 0.098, 0.2, |a| {
        laid(a, |a| {
            let cap = Tube {
                path: &[
                    Vec3::new(-0.024, 0.104, 0.0),
                    Vec3::new(-0.012, 0.072, 0.0),
                    Vec3::new(0.0, 0.034, 0.0),
                    Vec3::new(0.008, -0.008, 0.0),
                    Vec3::new(0.012, -0.05, 0.0),
                    Vec3::new(0.014, -0.096, 0.0),
                ],
                wide: &[0.02, 0.068, 0.086, 0.086, 0.074, 0.06],
                thick: &[0.02, 0.058, 0.082, 0.082, 0.066, 0.052],
            };
            let edge = rim(a, Vec3::new(0.75, 0.75, 0.78));
            a.smooth(50.0, |a| {
                cap.front(a, [9, 4], (0.0, 0.55), 0.004, Skin::Of(PLATE), flat);
                cap.front(a, [8, 1], (0.5, 0.585), 0.007, edge, flat);
            });
            thread(a, [9, 1], |u, v| {
                cap.place(u, lerp(0.455, 0.482, v), 0.0065)
            });
            a.smooth(35.0, |a| cap.lames(a, 7, (0.58, 0.96), 3, 0.0, PLATE));
            // The haute-piece, up on its edge along the neck.
            let foot = [
                Vec3::new(-0.074, -0.012, -0.05),
                Vec3::new(-0.062, 0.05, -0.062),
                Vec3::new(-0.02, 0.09, -0.052),
                Vec3::new(0.03, 0.08, -0.05),
            ];
            a.smooth(50.0, |a| {
                surf_both(a, [6, 2], Skin::Of(PLATE), Skin::Of(PLATE_DARK), |u, v| {
                    let up = (PI * u).sin().max(0.0).powf(0.7) * 0.052 * (1.0 - v);
                    let p = curve(&foot, 1.0 - u);
                    (p + Vec3::new(-0.35, 0.35, -1.0) * up, 1.5 - 0.75 * v)
                });
                // Its top edge, bound on a better pair.
                if a.fine(Rarity::Rare) {
                    let metal = Skin::Of(PLATE).fitted(a);
                    surf(a, [6, 1], metal, |u, v| {
                        let up = (PI * u).sin().max(0.0).powf(0.7) * (0.053 - 0.008 * v);
                        let p = curve(&foot, 1.0 - u);
                        (
                            p + Vec3::new(-0.35, 0.35, -1.0) * up
                                + Vec3::new(0.3, -0.9, 0.0) * 0.0025,
                            1.3 - 0.3 * v,
                        )
                    });
                }
            });
            for (u, t) in [(0.3, 0.2), (0.62, 0.17)] {
                stud(a, cap.place(u, t, 0.004), Vec3::NEG_Z, 0.007, BRASS);
            }
            // The rivet in the middle of the plate is where the stone goes.
            if a.jewelled() {
                let out = Vec3::new(0.0, 0.1, -1.0);
                gem(a, 6, cap.place(0.5, 0.35, 0.004), out, 0.0145);
            } else {
                stud(a, cap.place(0.5, 0.42, 0.004), Vec3::NEG_Z, 0.007, BRASS);
            }
        });
    });
}

/// A pair of spaulders: a small round cap of steel over the point of the
/// shoulder and a run of narrow lames down the arm, on a backing of mail
/// that shows below.
fn spaulders(art: &mut Art) {
    pair(art, 0.074, 0.12, |a| {
        laid(a, |a| {
            let arm = Tube {
                path: &[
                    Vec3::new(0.0, 0.128, 0.0),
                    Vec3::new(0.0, 0.092, 0.0),
                    Vec3::new(0.003, 0.05, 0.0),
                    Vec3::new(0.008, 0.0, 0.0),
                    Vec3::new(0.014, -0.05, 0.0),
                    Vec3::new(0.02, -0.1, 0.0),
                    Vec3::new(0.026, -0.14, 0.0),
                ],
                wide: &[0.012, 0.05, 0.062, 0.057, 0.052, 0.05, 0.058],
                thick: &[0.01, 0.046, 0.06, 0.05, 0.046, 0.042, 0.034],
            };
            a.smooth(50.0, |a| {
                arm.front(a, [8, 3], (0.0, 0.38), 0.004, Skin::Of(PLATE), flat);
                // Fluted out from the point of the shoulder.
                let backing = gilded(a, mail(0.14, 0.06, 1.0));
                arm.front(a, [8, 2], (0.8, 1.0), 0.0, backing, |u, t| {
                    0.006 * (u * 5.0 * PI).sin() * ((t - 0.8) * 5.0)
                });
            });
            thread(a, [8, 1], |u, v| {
                arm.place(u, lerp(0.315, 0.337, v), 0.0065)
            });
            a.smooth(35.0, |a| arm.lames(a, 6, (0.36, 0.84), 6, 0.0, PLATE));
            arm.strapped(a, 0.62, 0.008, 0.0125, false, Skin::Of(HIDE));
            if a.jewelled() {
                gem(a, 6, arm.place(0.5, 0.2, 0.004), Vec3::NEG_Z, 0.0135);
            } else {
                stud(a, arm.place(0.5, 0.2, 0.004), Vec3::NEG_Z, 0.014, BRASS);
            }
            // The point it is laced to the coat by.
            strip(
                a,
                2,
                &[
                    Vec3::new(0.0, 0.112, -0.022),
                    Vec3::new(-0.004, 0.142, -0.016),
                    Vec3::new(-0.018, 0.166, -0.003),
                ],
                0.011,
                Vec3::NEG_Z,
                Skin::along(cut::STITCH),
                1.0,
            );
        });
    });
}

/// A pair of epaulettes: three leaves of stout red hide, one over the
/// next, studded along their edges, with a fringe of thongs.
fn epaulettes(art: &mut Art) {
    pair(art, 0.09, 0.16, |a| {
        laid(a, |a| {
            // From the lowest leaf up, each shorter and higher.
            for (k, (foot, half, high)) in [
                (-0.098, 0.07, 0.022),
                (-0.046, 0.074, 0.036),
                (0.006, 0.068, 0.05),
            ]
            .into_iter()
            .enumerate()
            {
                let top = 0.1;
                let leaf = |u: f32, v: f32| {
                    let s = 1.0 - 2.0 * u;
                    // A leaf's outline: narrow at the neck, a round foot.
                    let w = half * (0.55 + 0.45 * (v * 1.9).min(1.0));
                    let end = foot + 0.03 * s * s;
                    let y = lerp(top - 0.012 * s * s, end, v);
                    let z = high * (1.0 - 0.62 * s * s) * (0.55 + 0.45 * (PI * v * 0.8).sin());
                    Vec3::new(s * w, y, -z)
                };
                a.smooth(60.0, |a| {
                    let skin = Skin::Of(if k == 1 { HIDE } else { RED_HIDE });
                    surf(a, [6, 3], skin, |u, v| {
                        (
                            leaf(u, v),
                            (0.7 + 0.5 * v) * (1.0 - 0.25 * (2.0 * u - 1.0).powi(4)),
                        )
                    });
                    surf(a, [6, 1], Skin::cut(cut::STITCH), |u, v| {
                        (leaf(u, lerp(0.88, 1.0, v)) - Vec3::Z * 0.0015, 1.15)
                    });
                });
                if k == 0 {
                    a.smooth(60.0, |a| {
                        surf(
                            a,
                            [6, 1],
                            Skin::dyed(cut::FRINGE, 0.36, 0.23, 0.14),
                            |u, v| {
                                let p = leaf(u, 1.0);
                                (p + Vec3::new(p.x * 0.12, -0.045, 0.008) * v, 1.0)
                            },
                        );
                    });
                }
                if k == 2 {
                    for (u, v) in [(0.5, 0.24), (0.28, 0.72), (0.5, 0.78), (0.72, 0.72)] {
                        stud(a, leaf(u, v), Vec3::NEG_Z, 0.0085, BRASS);
                    }
                    let out = Vec3::new(0.0, 0.1, -1.0);
                    clasp(a, 6, leaf(0.5, 0.5), out, 0.02);
                    // Inside the sewing of the topmost.
                    thread(a, [6, 1], |u, v| {
                        leaf(u, lerp(0.825, 0.862, v)) - Vec3::Z * 0.0025
                    });
                }
            }
        });
    });
}

/// A pair of ailettes: small upright boards of hide on canvas that stand
/// at the shoulders, painted with their owner's arms and laced on.
fn ailettes(art: &mut Art) {
    pair(art, 0.083, 0.14, |a| {
        laid(a, |a| {
            let board = |u: f32, v: f32, z: f32| {
                let s = 1.0 - 2.0 * u;
                // A shield's outline, a little dished.
                let w = 0.066 * (1.0 - 0.55 * ease(0.55, 1.0, v));
                let dish = 0.018 * (1.0 - s * s) * (1.0 - 0.4 * v);
                let y = lerp(0.115, -0.105 + 0.03 * s * s, v);
                Vec3::new(s * w, y, -(z + dish))
            };
            a.smooth(40.0, |a| {
                surf(a, [6, 5], Skin::cut(cut::BLAZON), |u, v| {
                    (board(u, v, 0.02), 0.85)
                });
            });
            // The edge, bound in hide, right round it.
            let rim: Vec<Vec3> = (0..=6)
                .map(|k| board(0.0, k as f32 / 6.0, 0.02))
                .chain((1..=2).map(|k| board(k as f32 / 2.0, 1.0, 0.02)))
                .chain((0..6).rev().map(|k| board(1.0, k as f32 / 6.0, 0.02)))
                .chain([board(0.5, 0.0, 0.02), board(0.0, 0.0, 0.02)])
                .collect();
            // Or in metal, on a better pair.
            let binding = if a.fine(Rarity::Rare) { PLATE } else { TAN };
            a.smooth(80.0, |a| cord(a, 20, &rim, 0.0075, 3, Skin::Of(binding)));
            // The thread goes down one side, round the foot and up the other.
            let line = |k: f32| match k {
                k if k < 6.0 => board(0.13, 0.09 + 0.8 * k / 6.0, 0.024),
                k if k < 8.0 => board(0.13 + 0.37 * (k - 6.0), 0.89, 0.024),
                k => board(0.87, 0.89 - 0.8 * (k - 8.0) / 6.0, 0.024),
            };
            thread(a, [1, 14], |u, v| {
                let k = (v * 14.0).round();
                let way = line((k + 1.0).min(14.0)) - line((k - 1.0).max(0.0));
                let across = way.cross(Vec3::NEG_Z).normalize();
                line(k) + across * (0.0027 * (1.0 - 2.0 * u))
            });
            clasp(a, 6, board(0.5, 0.41, 0.0215), Vec3::NEG_Z, 0.0195);
            for v in [0.2, 0.62] {
                let p = board(0.5, v, 0.0215);
                for s in [-1.0, 1.0] {
                    stud(a, p + Vec3::X * (0.011 * s), Vec3::NEG_Z, 0.0055, BRASS);
                }
            }
            // The points, their ends lying out to the side.
            for (y, s) in [(0.066, 1.0), (0.05, 1.0)] {
                strip(
                    a,
                    3,
                    &[
                        Vec3::new(0.06 * s, y, -0.024),
                        Vec3::new(0.082 * s, y - 0.014, -0.012),
                        Vec3::new(0.088 * s, y - 0.05, -0.003),
                    ],
                    0.004,
                    Vec3::NEG_Z,
                    Skin::Of(TAN),
                    1.2,
                );
            }
        });
    });
}

/// A gorget: a steel collar in lames to the chin, flaring to a broad plate
/// over the breastbone and the tops of the shoulders.
fn gorget(art: &mut Art) {
    let neck: [Ring; 2] = [[0.158, 0.071, 0.076, 0.004], [0.086, 0.06, 0.064, 0.004]];
    art.smooth(30.0, |a| {
        // Two halves of the lames' picture, each with its rivets.
        for (from, to) in [(PI / 2.0, -PI / 2.0), (-PI / 2.0, -1.5 * PI)] {
            shell(
                a,
                9,
                &neck,
                (from, to),
                Skin::dyed(cut::LAMES, 0.7, 0.7, 0.74),
                |_, _| 1.0,
            );
        }
        lining(
            a,
            10,
            &[[0.158, 0.07, 0.075, 0.004], [0.11, 0.058, 0.062, 0.004]],
            ROUND,
            Skin::Of(INSIDE),
        );
    });
    // The skirt of it: longest in front, drawn to a point there.
    let skirt = |a: f32, v: f32| {
        let ring: [Ring; 4] = [
            [0.09, 0.0615, 0.0655, 0.004],
            [0.068, 0.08, 0.078, 0.004],
            [0.046, 0.118, 0.094, 0.002],
            [0.03, 0.148, 0.106, 0.0],
        ];
        let mut p = on_shell(&ring, a, v);
        let front = a.cos().max(0.0).powi(2);
        p.y -= 0.03 * front * v;
        p.z -= 0.036 * front * v;
        p
    };
    art.smooth(45.0, |a| {
        surf(a, [18, 3], Skin::Of(PLATE), |u, v| {
            let a = lerp(PI, -PI, u);
            let keel = 1.0 + 0.25 * (1.0 - (a.abs() * 4.0).min(1.0));
            (skirt(a, v), (0.65 + 0.6 * v) * keel)
        });
        let foot = rim(a, Vec3::new(0.75, 0.75, 0.78));
        for (from, to) in [(PI, PI / 3.0), (PI / 3.0, -PI / 3.0), (-PI / 3.0, -PI)] {
            surf(a, [6, 1], foot, |u, v| {
                let p = skirt(lerp(from, to, u), 1.0 - 0.17 * (1.0 - v));
                (
                    p * Vec3::new(1.02, 1.0, 1.02) + Vec3::Y * (0.006 - 0.001 * v),
                    0.8,
                )
            });
        }
        let edge: Vec<Vec3> = (0..=16).map(neck_edge).collect();
        cord(a, 16, &edge, 0.0045, 4, Skin::Of(BRASS));
        thread(a, [18, 1], |u, v| {
            skirt(lerp(PI, -PI, u), lerp(0.755, 0.795, v)) + Vec3::Y * 0.0035
        });
    });
    // The stone is over the breastbone, in place of the rivet there.
    gem(
        art,
        6,
        skirt(0.0, 0.47) + Vec3::Y * 0.002,
        Vec3::new(0.0, 0.8, -0.75),
        0.015,
    );
    let rivets: &[f32] = if art.jewelled() {
        &[-0.75, 0.75]
    } else {
        &[-0.75, 0.0, 0.75]
    };
    for &a in rivets {
        let p = skirt(a, 0.62);
        stud(
            art,
            p + Vec3::Y * 0.002,
            Vec3::new(a.sin() * 0.6, 0.75, -a.cos() * 0.6).normalize(),
            0.0095,
            BRASS,
        );
    }
}

/// The top edge of the gorget's collar, `k` sixteenths round.
fn neck_edge(k: usize) -> Vec3 {
    let a = TAU * k as f32 / 16.0;
    Vec3::new(0.071 * a.sin(), 0.158, 0.004 - 0.076 * a.cos())
}

/// An aventail: a deep cape of mail that hangs from a helm's rim over neck
/// and shoulders, by a laced leather band, its hem cut into points.
fn aventail(art: &mut Art) {
    let rings: [Ring; 6] = [
        [0.15, 0.07, 0.078, 0.0],
        [0.12, 0.068, 0.074, 0.0],
        [0.092, 0.076, 0.078, 0.0],
        [0.066, 0.108, 0.1, 0.0],
        [0.034, 0.142, 0.124, 0.0],
        [0.0, 0.158, 0.138, 0.0],
    ];
    art.smooth(60.0, |a| {
        let links = mail(0.42, 0.22, 1.0);
        let hem = gilded(a, links);
        surf_by(
            a,
            [20, 5],
            |i| if i == 4 { hem } else { links },
            |u, v| {
                let k = (u * 20.0).round() as usize;
                let mut p = on_shell(&rings, lerp(PI, -PI, u), v);
                if v > 0.999 && k % 2 == 1 {
                    p.y += 0.022;
                }
                let fold = if k % 2 == 1 { 1.0 } else { -1.0 };
                (
                    p,
                    (0.8 + 0.25 * v) * (1.0 + 0.22 * fold * ease(0.3, 1.0, v)),
                )
            },
        );
        thread(a, [20, 1], |u, v| {
            on_shell(&rings, lerp(PI, -PI, u), lerp(0.755, 0.788, v)) + Vec3::Y * 0.003
        });
        banded(
            a,
            3,
            6,
            [[0.162, 0.073, 0.081, 0.0], [0.138, 0.0725, 0.08, 0.0]],
        );
        lining(
            a,
            10,
            &[[0.162, 0.072, 0.08, 0.0], [0.115, 0.066, 0.072, 0.0]],
            ROUND,
            Skin::Of(INSIDE),
        );
    });
    gem(
        art,
        6,
        Vec3::new(0.0, 0.151, -0.0805),
        Vec3::new(0.0, 0.25, -1.0),
        0.014,
    );
    // The staples along the band that the cord runs through.
    for k in 0..9 {
        let a = TAU * (k as f32 - 4.0) / 14.0;
        let out = Vec3::new(a.sin(), 0.0, -a.cos());
        stud(
            art,
            on_shell(&[[0.15, 0.0735, 0.0815, 0.0]; 2], a, 0.0),
            out,
            0.0062,
            BRASS,
        );
    }
}

/// A leather band round a shell between two rings, laid `times` round.
fn banded(art: &mut Art, times: usize, sides: usize, rings: [Ring; 2]) {
    for k in 0..times {
        let at = |k: usize| PI - TAU * k as f32 / times as f32;
        shell(
            art,
            sides,
            &rings,
            (at(k), at(k + 1)),
            Skin::cut(cut::STITCH),
            plain,
        );
    }
}

/// A mantlet: a short cape of thick blue wool to the elbows, open down the
/// front under a brass clasp, a standing collar and a worked hem.
fn mantlet(art: &mut Art) {
    let rings: [Ring; 6] = [
        [0.15, 0.054, 0.056, 0.004],
        [0.13, 0.066, 0.066, 0.004],
        [0.112, 0.104, 0.09, 0.004],
        [0.08, 0.136, 0.112, 0.002],
        [0.04, 0.152, 0.126, 0.0],
        [0.0, 0.162, 0.136, 0.0],
    ];
    const SIDES: usize = 24;
    // From one edge of the front, round behind, to the other.
    let place = |u: f32, v: f32, proud: f32| {
        let gap = 0.03 + 0.2 * v;
        let a = -lerp(gap, TAU - gap, u);
        let p = on_shell(&rings, a, v);
        // The wool stands in deep pleats that widen as they fall.
        let pleat = (u * 8.0 * TAU).cos() * 0.014 * ease(0.3, 1.0, v) + proud;
        p + Vec3::new(a.sin(), 0.0, -a.cos()) * pleat
    };
    let shade = |u: f32, v: f32| 1.0 + 0.55 * (u * 8.0 * TAU).cos() * ease(0.25, 1.0, v);
    art.smooth(75.0, |a| {
        surf(a, [SIDES, 5], Skin::Of(WOAD), |u, v| {
            (place(u, v, 0.0), shade(u, v) * (1.3 - 0.2 * v))
        });
        // The hem, worked in gold, in four lengths.
        for k in 0..4 {
            surf(a, [SIDES / 4, 1], Skin::cut(cut::HEM), |u, v| {
                let u = (k as f32 + u) / 4.0;
                (
                    place(u, lerp(0.86, 1.0, v), 0.002),
                    0.85 + 0.35 * (u * 8.0 * TAU).cos(),
                )
            });
        }
        thread(a, [SIDES, 1], |u, v| place(u, lerp(0.825, 0.85, v), 0.0025));
        // The collar, open at the throat, and its lining.
        let collar: [Ring; 2] = [[0.172, 0.062, 0.066, 0.006], [0.142, 0.056, 0.058, 0.004]];
        shell(a, 12, &collar, (-0.3, 0.3 - TAU), Skin::Of(WOAD), |_, v| {
            1.5 - 0.6 * v
        });
        lining(
            a,
            12,
            &[[0.172, 0.061, 0.065, 0.006], [0.12, 0.054, 0.056, 0.004]],
            (-0.3, 0.3 - TAU),
            Skin::Of(Mat::new(layer::CLOTH, 0.12, 0.05, 0.04)),
        );
    });
    art.mirrored(|a| {
        stud(
            a,
            Vec3::new(0.021, 0.126, -0.068),
            Vec3::new(0.15, 0.5, -0.85).normalize(),
            0.014,
            GOLD,
        );
    });
    let bar = fitted(art, GOLD);
    art.block(
        Vec3::new(-0.014, 0.123, -0.075),
        Vec3::new(0.014, 0.13, -0.069),
        bar,
    );
    gem(
        art,
        6,
        Vec3::new(0.0, 0.128, -0.0765),
        Vec3::new(0.0, 0.5, -0.85),
        0.0135,
    );
}

/// A shawl: a square of homespun folded corner to corner, laid flat with
/// its point down, its ends crossed and a long fringe along the edges.
fn shawl(art: &mut Art) {
    laid(art, |a| {
        let place = |u: f32, v: f32| {
            let s = 1.0 - 2.0 * u;
            let w = 0.2 * (1.0 - v).powf(0.92);
            // The top edge hollowed where it goes round the neck.
            let y = lerp(0.11 - 0.05 * (1.0 - s * s).powi(2), -0.13, v) - 0.05 * s * s * (1.0 - v);
            let fold = 0.008 * (s * 9.0 + v * 4.0).sin() * (1.0 - v * 0.5);
            let thick = 0.016 * (1.0 - s.abs().powi(3)) + 0.03 * (1.0 - v).powi(6);
            (Vec3::new(s * w, y, -(0.012 + thick + fold)), fold)
        };
        a.smooth(70.0, |a| {
            surf(a, [12, 8], Skin::Of(LINCOLN), |u, v| {
                let (p, fold) = place(u, v);
                (p, (1.0 + 45.0 * fold).clamp(0.5, 1.4) * 0.95)
            });
            // The fringe, down both edges, and the darker border it is
            // knotted into.
            for (edge, sign) in [(0.0, 1.0), (1.0, -1.0)] {
                let at = |t: f32| place(edge, t).0;
                let out = Vec3::new(0.75 * sign, -0.66, 0.0);
                let flip = |u: f32| if sign > 0.0 { u } else { 1.0 - u };
                surf(
                    a,
                    [6, 1],
                    Skin::dyed(cut::FRINGE, 0.4, 0.36, 0.2),
                    |u, v| {
                        let p = at(flip(u) * 0.96);
                        (p + out * (0.036 * v) + Vec3::Z * (0.011 * v), 1.0)
                    },
                );
                surf(a, [6, 1], Skin::Of(MADDER), |u, v| {
                    let p = at(flip(u) * 0.96);
                    (p - out * (0.018 * (1.0 - v)) - Vec3::Z * 0.004, 1.1)
                });
                // The thread is worked down the middle of it.
                thread(a, [6, 1], |u, v| {
                    let p = at(flip(u) * 0.96);
                    p - out * (0.0062 + 0.0056 * (1.0 - v)) - Vec3::Z * 0.0062
                });
            }
        });
        // The ends, brought round and crossed below the neck.
        for (sign, z) in [(1.0, -0.05), (-1.0, -0.058)] {
            let path = [
                Vec3::new(0.12 * sign, 0.092, -0.036),
                Vec3::new(0.05 * sign, 0.052, z),
                Vec3::new(-0.03 * sign, 0.0, z),
                Vec3::new(-0.066 * sign, -0.05, -0.034),
            ];
            a.smooth(70.0, |a| {
                surf(a, [4, 5], Skin::Of(LINCOLN), |u, v| {
                    let p = curve(&path, v);
                    let d = (curve(&path, v + 0.02) - curve(&path, v - 0.02)).normalize();
                    let across = d.cross(Vec3::Z).normalize();
                    let s = 2.0 * u - 1.0;
                    let round = 0.014 * (1.0 - s * s);
                    (
                        p + across * (0.024 * s) - Vec3::Z * round,
                        1.25 - 0.55 * s * s,
                    )
                });
                let end = path[3];
                surf(
                    a,
                    [2, 1],
                    Skin::dyed(cut::FRINGE, 0.4, 0.36, 0.2),
                    |u, v| {
                        let x = Vec3::new(-0.72, -0.38 * sign, 0.0) * (0.026 * (2.0 * u - 1.0));
                        (
                            end + x + Vec3::new(-0.3 * sign, -0.8, 0.4) * (0.034 * v)
                                - Vec3::Z * 0.002,
                            1.1,
                        )
                    },
                );
            });
        }
        // Pinned where they cross.
        clasp(a, 6, Vec3::new(0.0, 0.021, -0.0725), Vec3::NEG_Z, 0.027);
    });
}
