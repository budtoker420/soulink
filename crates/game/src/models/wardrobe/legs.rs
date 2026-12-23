//! What is worn on the legs, laid out on its back: plates in pairs, and
//! hose and trousers whole.

use super::*;

pub(super) fn build(base: Base, art: &mut Art) {
    match base {
        Base::Cuisses => cuisses(art),
        Base::Chausses => chausses(art),
        Base::Splints => splints(art),
        Base::Leggings => laid(art, leggings),
        Base::Breeches => laid(art, breeches),
        Base::Hose => laid(art, hose),
        Base::Kilt => laid(art, kilt),
        _ => greaves(art),
    }
}

/// A pair of greaves: plates for the shins, keeled down the front and
/// shaped to the calf, each under a domed and winged knee.
fn greaves(art: &mut Art) {
    pair(art, 0.072, 0.07, |a| {
        laid(a, |a| {
            let shin = Tube {
                path: &[
                    Vec3::new(0.0, 0.11, 0.0),
                    Vec3::new(0.002, 0.06, 0.0),
                    Vec3::new(0.004, 0.0, 0.0),
                    Vec3::new(0.002, -0.07, 0.0),
                    Vec3::new(0.0, -0.13, 0.0),
                    Vec3::new(0.0, -0.158, 0.0),
                ],
                wide: &[0.047, 0.055, 0.054, 0.042, 0.034, 0.045],
                thick: &[0.046, 0.05, 0.05, 0.042, 0.036, 0.046],
            };
            a.smooth(45.0, |a| {
                surf(a, [10, 5], Skin::Of(PLATE), |u, v| {
                    let keel = 1.0 - ((u - 0.5).abs() * 5.0).min(1.0);
                    let turned = 1.0 - 0.5 * (2.0 * u - 1.0).powi(4);
                    let side = if u < 0.5 { 0.12 } else { -0.18 };
                    (
                        shin.place(u, v, 0.014 * keel),
                        (turned * (1.05 + side) + 0.7 * keel.powi(3)).max(0.3),
                    )
                });
                let edge = rim(a, Vec3::new(0.75, 0.75, 0.78));
                shin.front(a, [8, 1], (0.93, 1.0), 0.006, edge, flat);
                thread(a, [10, 1], |u, v| {
                    let keel = 1.0 - ((u - 0.5).abs() * 5.0).min(1.0);
                    shin.place(u, lerp(0.856, 0.884, v), 0.0035 + 0.014 * keel)
                });
                knee(a, Vec3::new(0.0, 0.13, 0.0), 0.054);
            });
            gem(
                a,
                6,
                Vec3::new(0.0, 0.132, -0.0625),
                Vec3::new(0.0, 0.05, -1.0),
                0.0145,
            );
            for t in [0.27, 0.7] {
                shin.strapped(a, t, 0.008, 0.0145, false, Skin::Of(HIDE));
            }
            for (u, t) in [(0.14, 0.27), (0.14, 0.7)] {
                let p = shin.place(u, t, 0.016);
                buckle(
                    a,
                    p,
                    Vec3::new(0.7, 0.0, -0.7),
                    Vec3::new(-0.7, 0.0, -0.7),
                    0.024,
                );
            }
        });
    });
}

/// A knee cop about `c`, `r` across: a dome with a ridge over it, and a
/// wing like a shell standing out on the outer side.
fn knee(art: &mut Art, c: Vec3, r: f32) {
    // The foot of the dome is down inside the shin, and is left out where
    // there is a stone to be paid for.
    let (rows, down) = if art.jewelled() { (3, 0.75) } else { (4, 1.0) };
    surf(art, [8, rows], Skin::Of(PLATE), |u, v| {
        let v = down * v;
        let phi = PI * (0.05 + 0.9 * v);
        let theta = PI * u;
        let ridge = 0.007 * (1.0 - ((u - 0.5).abs() * 5.0).min(1.0));
        (
            c + Vec3::new(
                r * phi.sin() * theta.cos(),
                0.86 * r * phi.cos(),
                -(1.05 * r + ridge) * phi.sin() * theta.sin(),
            ),
            1.5 - 0.85 * v,
        )
    });
    surf(art, [6, 2], Skin::Of(PLATE), |u, v| {
        // From the foot of the shell up round its edge, seen from in front.
        let t = PI * (0.96 - 0.92 * u);
        let far = lerp(0.86, 0.08, v) * r;
        let scallop = 1.0 + 0.07 * (u * 6.0 * PI).cos() * (1.0 - v);
        (
            c + Vec3::new(
                0.72 * r + far * t.sin() * scallop,
                far * t.cos(),
                -0.5 * r - 0.012 * (1.0 - v),
            ),
            1.6 - 0.9 * v,
        )
    });
    stud(
        art,
        c + Vec3::new(0.86 * r, 0.0, -0.5 * r - 0.007),
        Vec3::NEG_Z,
        0.009,
        BRASS,
    );
}

/// A pair of cuisses: broad plates for the thighs, brass-edged at the
/// slanted top, closed over the knee by lames, with the points that lace
/// them to a coat.
fn cuisses(art: &mut Art) {
    pair(art, 0.086, 0.1, |a| {
        laid(a, |a| {
            let thigh = Tube {
                path: &[
                    Vec3::new(0.004, 0.13, 0.0),
                    Vec3::new(0.002, 0.07, 0.0),
                    Vec3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, -0.06, 0.0),
                    Vec3::new(0.0, -0.12, 0.0),
                    Vec3::new(0.0, -0.15, 0.0),
                ],
                wide: &[0.068, 0.072, 0.066, 0.055, 0.05, 0.044],
                thick: &[0.05, 0.062, 0.062, 0.054, 0.05, 0.04],
            };
            // The outer side stands higher than the inner.
            let slant = |u: f32, v: f32| (0.03 * (1.0 - 2.0 * u) - 0.012) * (1.0 - v).powi(2);
            // A raised rib across, to stop a point sliding up.
            let rib = |v: f32| 1.0 - ((v - 0.2).abs() * 9.0).min(1.0);
            a.smooth(45.0, |a| {
                surf(a, [8, 5], Skin::Of(PLATE), |u, v| {
                    let mut p = thigh.place(u, 0.66 * v, 0.0);
                    p.y += slant(u, v);
                    let rib = rib(v);
                    p.z -= 0.01 * rib;
                    (
                        p,
                        (1.0 - 0.5 * (2.0 * u - 1.0).powi(4)) * (1.1 + 0.5 * rib - 0.3 * v),
                    )
                });
                let edge: Vec<Vec3> = (0..=6)
                    .map(|k| {
                        let u = k as f32 / 6.0;
                        thigh.place(u, 0.0, 0.002) + Vec3::Y * slant(u, 0.0)
                    })
                    .collect();
                cord(a, 6, &edge, 0.0065, 3, Skin::Of(BRASS));
                // The thread lies along the crown of the rib.
                thread(a, [8, 1], |u, v| {
                    let v = lerp(0.2, 0.235, v);
                    let p = thigh.place(u, 0.66 * v, 0.0015);
                    p + Vec3::new(0.0, slant(u, v), -0.01 * (1.0 - (v - 0.2) * 1.25))
                });
            });
            gem(
                a,
                5,
                thigh.place(0.5, 0.295, 0.0) - Vec3::Y * 0.002,
                Vec3::new(0.0, 0.05, -1.0),
                0.0145,
            );
            a.smooth(32.0, |a| thigh.lames(a, 6, (0.64, 0.94), 3, 0.003, PLATE));
            thigh.strapped(a, 0.45, 0.009, 0.004, true, Skin::Of(TAN));
            for (u, t) in [(0.14, 0.7), (0.86, 0.7), (0.14, 0.88), (0.86, 0.88)] {
                stud(a, thigh.place(u, t, 0.008), Vec3::NEG_Z, 0.006, BRASS);
            }
            // The points, up off its top.
            for (x, lean) in [(0.03, 0.016), (-0.012, -0.012)] {
                strip(
                    a,
                    3,
                    &[
                        Vec3::new(x, 0.116, -0.056),
                        Vec3::new(x + lean * 0.3, 0.146, -0.052),
                        Vec3::new(x + lean, 0.176, -0.022),
                        Vec3::new(x + lean * 2.0, 0.196, -0.004),
                    ],
                    0.0055,
                    Vec3::NEG_Z,
                    Skin::Of(TAN),
                    1.3,
                );
            }
        });
    });
}

/// A pair of splints: hide wrapped round the shin and faced with long
/// strips of steel, buckled at three places, nothing over the knee.
fn splints(art: &mut Art) {
    pair(art, 0.07, 0.12, |a| {
        laid(a, |a| {
            let shin = Tube {
                path: &[
                    Vec3::new(0.0, 0.15, 0.0),
                    Vec3::new(0.0, 0.08, 0.0),
                    Vec3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, -0.08, 0.0),
                    Vec3::new(0.0, -0.15, 0.0),
                ],
                wide: &[0.05, 0.06, 0.057, 0.046, 0.04],
                thick: &[0.044, 0.05, 0.048, 0.042, 0.038],
            };
            a.smooth(60.0, |a| {
                shin.front(
                    a,
                    [10, 6],
                    (0.02, 0.98),
                    0.0,
                    Skin::dyed(cut::SPLINTS, 0.62, 0.62, 0.65),
                    flat,
                );
                let edge = bound(a, Skin::dyed(cut::STITCH, 1.4, 0.7, 0.55));
                for (t0, t1) in [(0.0, 0.055), (0.945, 1.0)] {
                    shin.front(a, [8, 1], (t0, t1), 0.004, edge, flat);
                }
                thread(a, [10, 1], |u, v| {
                    shin.place(u, lerp(0.072, 0.089, v), 0.003)
                });
            });
            gem(a, 6, shin.place(0.5, 0.36, 0.001), Vec3::NEG_Z, 0.0145);
            for t in [0.22, 0.5, 0.78] {
                shin.strapped(a, t, 0.0095, 0.004, true, Skin::Of(RED_HIDE));
                let from = shin.place(0.0, t, 0.004) - Vec3::Z * 0.006;
                strip(
                    a,
                    2,
                    &[
                        from,
                        from + Vec3::new(0.012, -0.004, -0.004),
                        from + Vec3::new(0.026, -0.014, 0.003),
                    ],
                    0.008,
                    Vec3::NEG_Z,
                    Skin::Of(RED_HIDE),
                    1.2,
                );
            }
            shin.mouth(a, 6);
        });
    });
}

/// A pair of chausses: long stockings of mail, foot and all, gartered with
/// thongs below the knee and tied up by a strap at the thigh.
fn chausses(art: &mut Art) {
    pair(art, 0.06, 0.05, |a| {
        laid(a, |a| {
            let leg = Tube {
                path: &[
                    Vec3::new(0.0, 0.215, 0.0),
                    Vec3::new(0.0, 0.13, 0.0),
                    Vec3::new(0.0, 0.04, 0.0),
                    Vec3::new(0.003, -0.03, 0.0),
                    Vec3::new(0.002, -0.11, 0.0),
                    Vec3::new(0.004, -0.17, 0.0),
                    Vec3::new(0.026, -0.205, 0.0),
                    Vec3::new(0.064, -0.232, 0.0),
                    Vec3::new(0.086, -0.243, 0.0),
                ],
                wide: &[0.055, 0.051, 0.039, 0.044, 0.032, 0.03, 0.032, 0.026, 0.007],
                thick: &[
                    0.038, 0.046, 0.042, 0.044, 0.036, 0.036, 0.036, 0.026, 0.008,
                ],
            };
            a.smooth(65.0, |a| {
                leg.front(
                    a,
                    [8, 12],
                    (0.0, 1.0),
                    0.0,
                    mail(0.13, 0.42, 1.0),
                    |u, t| {
                        // Sagging in rings where it is loosest.
                        let slack = ease(0.4, 0.6, t) * (1.0 - ease(0.7, 0.8, t));
                        0.004 * (t * 70.0).sin() * (0.35 + slack) + 0.001 * (u * 9.0).sin()
                    },
                );
                leg.front(a, [8, 1], (0.0, 0.05), 0.004, Skin::cut(cut::STITCH), flat);
                thread(a, [8, 1], |u, v| {
                    leg.place(u, lerp(0.06, 0.0745, v), 0.0055)
                });
            });
            clasp(a, 5, leg.place(0.5, 0.125, 0.0), Vec3::NEG_Z, 0.021);
            leg.strapped(a, 0.285, 0.007, 0.005, true, Skin::Of(TAN));
            for (dx, dy) in [(0.014, -0.05), (-0.014, -0.044)] {
                let knot = leg.place(0.62, 0.29, 0.007);
                strip(
                    a,
                    2,
                    &[
                        knot,
                        knot + Vec3::new(dx, dy * 0.5, 0.0),
                        knot + Vec3::new(dx * 1.2, dy, 0.006),
                    ],
                    0.0042,
                    Vec3::NEG_Z,
                    Skin::Of(TAN),
                    1.3,
                );
            }
            // The strap up to the belt.
            strip(
                a,
                2,
                &[
                    Vec3::new(0.024, 0.2, -0.038),
                    Vec3::new(0.026, 0.232, -0.026),
                    Vec3::new(0.034, 0.262, -0.004),
                ],
                0.0095,
                Vec3::NEG_Z,
                Skin::along(cut::STITCH),
                1.4,
            );
        });
    });
}

/// The seat of a pair of trousers, between the waist and the legs: from
/// the height `top` down to the fork at `fork`, `waist` and `hips` half its
/// width there.
fn seat(
    art: &mut Art,
    (top, fork): (f32, f32),
    (waist, hips): (f32, f32),
    thick: f32,
    skin: Skin,
    fold: impl Fn(f32, f32) -> f32,
) {
    surf(art, [10, 4], skin, |u, v| {
        let s = 1.0 - 2.0 * u;
        let w = lerp(waist, hips, ease(0.0, 0.8, v));
        // It comes down to a fork between two legs, each round.
        let foot = fork - 0.012 * (1.0 - (1.0 - s * s).powi(3));
        let y = lerp(top, foot, v);
        let crease = 0.013 * (1.0 - (s.abs() * 4.0).min(1.0)) * v;
        let round = (1.0 - s.abs().powf(2.6)).powf(0.55);
        let lift = fold(s, v);
        (
            Vec3::new(s * w, y, -(thick * round - crease + lift)),
            (1.0 - 0.45 * s.powi(6)) * (1.0 + 45.0 * lift - 28.0 * crease).clamp(0.4, 1.5),
        )
    });
}

/// The dark of the inside of a waist, seen over its front edge.
fn waist_mouth(art: &mut Art, half: f32, top: f32, thick: f32, rise: f32) {
    // Dark as it is, it can spare two sides of eight for a stone.
    let sides = if art.jewelled() { 6 } else { 8 };
    surf(art, [sides, 1], Skin::Of(INSIDE), |u, v| {
        let s = 1.0 - 2.0 * u;
        let round = (1.0 - s.abs().powf(2.6)).powf(0.55);
        (
            Vec3::new(
                s * half * 0.98,
                top + rise * (1.0 - v) * round,
                -0.92 * thick * round * v,
            ),
            1.3,
        )
    });
}

/// Leggings: close trousers of tan hide, darker patches sewn over the
/// knees, fringed down the outer seams and laced at the fly.
fn leggings(art: &mut Art) {
    let hide = Skin::Of(TAN);
    art.smooth(62.0, |a| {
        seat(a, (0.222, 0.098), (0.088, 0.108), 0.05, hide, |s, v| {
            0.0035 * (s * 8.0 + v * 7.0).sin() * v
        });
        waist_mouth(a, 0.088, 0.222, 0.05, 0.014);
        a.mirrored(|a| {
            let leg = Tube {
                path: &[
                    Vec3::new(0.055, 0.125, 0.0),
                    Vec3::new(0.06, 0.055, 0.0),
                    Vec3::new(0.066, -0.025, 0.0),
                    Vec3::new(0.072, -0.11, 0.0),
                    Vec3::new(0.076, -0.2, 0.0),
                ],
                wide: &[0.051, 0.046, 0.037, 0.035, 0.028],
                thick: &[0.046, 0.046, 0.04, 0.038, 0.03],
            };
            leg.front(a, [8, 7], (0.0, 1.0), 0.0, hide, |u, t| {
                // Creased behind the knee and at the ankle.
                let knee = 1.0 - ((t - 0.5).abs() * 5.0).min(1.0);
                0.003 * (t * 55.0 + u * 2.0).sin() * (knee + ease(0.8, 1.0, t))
            });
            leg.front(a, [6, 3], (0.39, 0.63), 0.0065, Skin::Of(HIDE), |u, t| {
                -0.004 * ((2.0 * u - 1.0).powi(8) + ((t - 0.51) * 8.0).powi(6)).min(1.0)
            });
            leg.front(a, [6, 1], (0.95, 1.0), 0.003, Skin::cut(cut::STITCH), flat);
            thread(a, [8, 1], |u, v| {
                leg.place(u, lerp(0.912, 0.932, v), 0.0045)
            });
            leg.mouth(a, 4);
            // Cut thongs hanging from the outer seam.
            for k in 0..2 {
                let (t0, t1) = (0.1 + 0.4 * k as f32, 0.48 + 0.4 * k as f32);
                surf(
                    a,
                    [4, 1],
                    Skin::dyed(cut::FRINGE, 0.3, 0.2, 0.12),
                    |u, v| {
                        let p = leg.place(0.0, lerp(t0, t1, u), 0.0);
                        (
                            p + Vec3::new(0.02, -0.012, 0.0) * v
                                - Vec3::Z * (0.012 * (1.0 - v) + 0.001),
                            1.2,
                        )
                    },
                );
            }
        });
        surf(a, [8, 1], Skin::along(cut::STRAP), |u, v| {
            let s = 1.0 - 2.0 * u;
            let round = (1.0 - s.abs().powf(2.6)).powf(0.55);
            (
                Vec3::new(s * 0.0915, lerp(0.226, 0.2, v), -0.053 * round - 0.002),
                1.4 - 0.4 * s.powi(4),
            )
        });
        surf(
            a,
            [2, 3],
            Skin::dyed(piece_of(cut::LACING, 0.0, 0.0, 1.0, 0.5), 1.4, 1.15, 0.95),
            |u, v| {
                (
                    Vec3::new(0.015 * (1.0 - 2.0 * u), lerp(0.2, 0.124, v), -0.0535),
                    1.0,
                )
            },
        );
    });
    buckle(
        art,
        Vec3::new(0.0, 0.213, -0.056),
        Vec3::NEG_Z,
        Vec3::NEG_X,
        0.04,
    );
    gem(art, 6, Vec3::new(0.0, 0.213, -0.0635), Vec3::NEG_Z, 0.0165);
}

/// Breeches: full, baggy wool to the knee, gathered into a drawstring at
/// the waist and into buttoned bands below the knee.
fn breeches(art: &mut Art) {
    let wool = Skin::Of(GREY);
    let gathers = |s: f32, v: f32| {
        0.006 * (s * 9.0 * PI).cos() * (1.0 - v) + 0.004 * (s * 5.0 + v * 3.0).sin() * v
    };
    art.smooth(66.0, |a| {
        seat(a, (0.15, 0.022), (0.096, 0.142), 0.062, wool, gathers);
        waist_mouth(a, 0.096, 0.15, 0.062, 0.018);
        a.mirrored(|a| {
            let leg = Tube {
                path: &[
                    Vec3::new(0.066, 0.09, 0.0),
                    Vec3::new(0.079, 0.015, 0.0),
                    Vec3::new(0.09, -0.055, 0.0),
                    Vec3::new(0.095, -0.105, 0.0),
                    Vec3::new(0.096, -0.128, 0.0),
                ],
                wide: &[0.05, 0.071, 0.067, 0.05, 0.036],
                thick: &[0.02, 0.064, 0.062, 0.05, 0.038],
            };
            leg.front(a, [10, 5], (0.0, 1.0), 0.0, wool, |u, t| {
                let low = ease(0.45, 1.0, t);
                0.007 * (u * 7.0 * PI).cos() * low + 0.004 * (u * 5.0 + t * 6.0).sin() * (1.0 - low)
            });
            let band = Tube {
                path: &[Vec3::new(0.096, -0.118, 0.0), Vec3::new(0.097, -0.156, 0.0)],
                wide: &[0.04, 0.037],
                thick: &[0.042, 0.038],
            };
            band.front(a, [7, 1], (0.0, 1.0), 0.0, Skin::Of(BROWN), flat);
            thread(a, [7, 1], |u, v| band.place(u, lerp(0.44, 0.58, v), 0.0015));
            band.mouth(a, 5);
            for t in [0.3, 0.72] {
                stud(
                    a,
                    band.place(0.2, t, 0.001),
                    Vec3::new(0.6, 0.0, -0.8),
                    0.0068,
                    BRASS,
                );
            }
        });
        // The waistband, and the seam down the front.
        surf(a, [10, 1], Skin::Of(BROWN), |u, v| {
            let s = 1.0 - 2.0 * u;
            let round = (1.0 - s.abs().powf(2.6)).powf(0.55);
            (
                Vec3::new(s * 0.1, lerp(0.158, 0.126, v), -0.066 * round - 0.004),
                1.5 - 0.5 * s.powi(4),
            )
        });
        strip(
            a,
            3,
            &[
                Vec3::new(0.0, 0.126, -0.064),
                Vec3::new(0.002, 0.08, -0.0665),
                Vec3::new(0.0, 0.036, -0.053),
            ],
            0.004,
            Vec3::NEG_Z,
            Skin::Of(BROWN),
            0.9,
        );
    });
    // The drawstring's bow and ends.
    let knot = Vec3::new(0.0, 0.142, -0.073);
    for (x, y) in [(0.03, 0.07), (-0.022, 0.056)] {
        art.smooth(80.0, |a| {
            cord(
                a,
                4,
                &[
                    knot,
                    Vec3::new(x * 0.6, 0.11, -0.078),
                    Vec3::new(x, y, -0.072),
                ],
                0.0045,
                4,
                Skin::Of(LINEN),
            );
        });
    }
    art.ball(knot, Vec3::new(0.0095, 0.008, 0.007), 5, 3, LINEN);
    clasp(art, 6, knot - Vec3::Z * 0.0055, Vec3::NEG_Z, 0.0205);
}

/// Hose: long tight legs of wool, foot and all, one madder and one weld as
/// the fashion was, joined at a short seat with points to tie them up by.
fn hose(art: &mut Art) {
    let legs = [(1.0f32, MADDER), (-1.0, WELD)];
    art.smooth(66.0, |a| {
        // Each half of the seat is its own leg's colour.
        for (side, m) in legs {
            surf(a, [5, 3], Skin::Of(m), |u, v| {
                let s = if side > 0.0 { 1.0 - u } else { -u };
                let w = lerp(0.068, 0.088, ease(0.0, 0.9, v));
                let y = lerp(0.236, 0.142 - 0.014 * (1.0 - (1.0 - s * s).powi(3)), v);
                let crease = 0.012 * (1.0 - (s.abs() * 4.0).min(1.0)) * v;
                let round = (1.0 - s.abs().powf(2.6)).powf(0.55);
                (
                    Vec3::new(s * w, y, -(0.044 * round - crease)),
                    (1.0 - 0.45 * s.powi(6)) * (1.1 - 25.0 * crease),
                )
            });
            let x = |v: f32| v * side;
            let leg = Tube {
                path: &[
                    Vec3::new(x(0.044), 0.166, 0.0),
                    Vec3::new(x(0.05), 0.085, 0.0),
                    Vec3::new(x(0.056), 0.0, 0.0),
                    Vec3::new(x(0.062), -0.07, 0.0),
                    Vec3::new(x(0.064), -0.15, 0.0),
                    Vec3::new(x(0.066), -0.2, 0.0),
                    Vec3::new(x(0.084), -0.232, 0.0),
                    Vec3::new(x(0.122), -0.256, 0.0),
                ],
                wide: &[0.043, 0.037, 0.027, 0.032, 0.02, 0.021, 0.024, 0.005],
                thick: &[0.04, 0.038, 0.03, 0.034, 0.024, 0.026, 0.026, 0.006],
            };
            leg.front(a, [8, 10], (0.0, 1.0), 0.0, Skin::Of(m), |u, t| {
                let knee = 1.0 - ((t - 0.3).abs() * 9.0).min(1.0);
                let ankle = 1.0 - ((t - 0.7).abs() * 9.0).min(1.0);
                0.0032 * (t * 80.0 + u * 3.0).sin() * (knee + ankle)
            });
            leg.strapped(a, 0.345, 0.006, 0.0035, false, Skin::Of(LINEN));
            thread(a, [5, 1], |u, v| leg.place(u, lerp(0.338, 0.352, v), 0.005));
        }
        waist_mouth(a, 0.066, 0.236, 0.044, 0.014);
        surf(a, [8, 1], Skin::Of(LINEN), |u, v| {
            let s = 1.0 - 2.0 * u;
            let round = (1.0 - s.abs().powf(2.6)).powf(0.55);
            (
                Vec3::new(s * 0.071, lerp(0.24, 0.219, v), -0.0465 * round - 0.002),
                1.1 - 0.4 * s.powi(4),
            )
        });
    });
    for (x, z) in [
        (0.05, -0.034),
        (0.018, -0.046),
        (-0.018, -0.046),
        (-0.05, -0.034),
    ] {
        for lean in [0.01, -0.006] {
            strip(
                art,
                2,
                &[
                    Vec3::new(x, 0.23, z - 0.004),
                    Vec3::new(x + lean * 0.6, 0.21, z - 0.006),
                    Vec3::new(x + lean, 0.188, z - 0.003),
                ],
                0.0028,
                Vec3::NEG_Z,
                Skin::Of(DARK_HIDE),
                1.0,
            );
        }
        stud(
            art,
            Vec3::new(x, 0.23, z - 0.004),
            Vec3::NEG_Z,
            0.0055,
            BRASS,
        );
    }
    clasp(art, 6, Vec3::new(0.0, 0.228, -0.0495), Vec3::NEG_Z, 0.0225);
}

/// A kilt: a length of checked wool wrapped round and belted, its back in
/// deep pleats, its plain apron pinned at the edge.
fn kilt(art: &mut Art) {
    let half = |v: f32| lerp(0.098, 0.168, v.powf(0.85));
    let thick = |v: f32| lerp(0.05, 0.06, v);
    let place = |s: f32, v: f32, proud: f32| {
        let round = (1.0 - s.abs().min(1.0).powf(2.8)).powf(0.55);
        Vec3::new(
            s * half(v),
            lerp(0.122, -0.128 + 0.012 * s * s, v),
            -(thick(v) * round + proud),
        )
    };
    // Which pleat a line belongs to, and how high it stands there: each
    // rises slowly and falls sharply under the next.
    let pleat = |u: f32| {
        let k = (u * 20.0).round() as i32;
        if k % 2 == 0 { 1.0 } else { -1.0 }
    };
    art.smooth(40.0, |a| {
        surf(a, [20, 4], Skin::cut(cut::PLAID), |u, v| {
            let s = 1.0 - 2.0 * u;
            let up = pleat(u);
            (
                place(s, v, 0.007 * up * (0.25 + 0.75 * v)),
                (0.95 + 0.42 * up) * (1.0 - 0.5 * s.powi(6)) * (0.8 + 0.2 * v),
            )
        });
        // The apron, flat over the pleats, its edge fringed.
        surf(
            a,
            [5, 4],
            Skin::Cut(piece_of(cut::PLAID, 0.1, 0.0, 0.62, 1.0), Vec3::splat(1.2)),
            |u, v| {
                let s = lerp(0.52, -0.42, u);
                (place(s, v * 0.985, 0.0125), 1.05 - 0.15 * v)
            },
        );
        thread(a, [5, 1], |u, v| {
            place(lerp(0.52, -0.42, u), lerp(0.9, 0.922, v), 0.0145)
        });
        surf(
            a,
            [4, 1],
            Skin::Along(cut::FRINGE, Vec3::new(0.36, 0.15, 0.1)),
            |u, v| {
                // Down the apron's edge, the strands lying outwards.
                let p = place(-0.42, u * 0.985, 0.0125);
                (p + Vec3::X * (-0.016 * v) + Vec3::Z * (0.004 * v), 1.3)
            },
        );
        surf(a, [10, 1], Skin::along(cut::STRAP), |u, v| {
            let s = 1.0 - 2.0 * u;
            let round = (1.0 - s.abs().powf(2.8)).powf(0.55);
            (
                Vec3::new(s * 0.103, lerp(0.132, 0.096, v), -0.056 * round - 0.009),
                1.5 - 0.5 * s.powi(4),
            )
        });
        waist_mouth(a, 0.098, 0.128, 0.056, 0.016);
    });
    buckle(
        art,
        Vec3::new(0.0, 0.114, -0.063),
        Vec3::NEG_Z,
        Vec3::NEG_X,
        0.052,
    );
    // The pin, a plain steel spike with a ring.
    let p = place(-0.33, 0.72, 0.014);
    strip(
        art,
        1,
        &[p + Vec3::Y * 0.026, p - Vec3::Y * 0.03],
        0.0034,
        Vec3::NEG_Z,
        Skin::Of(PLATE),
        2.0,
    );
    stud(art, p + Vec3::Y * 0.028, Vec3::NEG_Z, 0.01, BRASS);
}
