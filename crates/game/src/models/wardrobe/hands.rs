//! What is worn on the hands and forearms: pairs lying backs up, fingers
//! away from whoever looks at them, thumbs in.

use super::*;

pub(super) fn build(base: Base, art: &mut Art) {
    match base {
        Base::Vambraces => vambraces(art),
        Base::Bracers => bracers(art),
        Base::Mitts => mitts(art),
        Base::Gloves => gloves(art),
        Base::Wraps => wraps(art),
        Base::Cuffs => cuffs(art),
        _ => gauntlets(art),
    }
}

pub(super) fn view(_: Base) -> IconView {
    IconView::new(0.0, 66.0, 0.0)
}

/// The fingers of a right hand from the knuckles: where each starts, how
/// long it is and how far it leans. The thumb is on the +X side, inward
/// for the hand that lies on the viewer's right once it is mirrored.
const FINGERS: [(f32, f32, f32); 4] = [
    (0.0265, 0.052, 0.006),
    (0.0095, 0.062, 0.001),
    (-0.0085, 0.058, -0.004),
    (-0.026, 0.046, -0.01),
];

/// Four fingers from the height `y` and a thumb, each a round tube, `m`
/// shaded by `shade` down them (0 at the tip).
fn fingers(art: &mut Art, y: f32, [sides, rows]: [usize; 2], m: Mat, shade: impl Fn(f32) -> f32) {
    for (x, long, lean) in FINGERS {
        let path = [
            Vec3::new(x + lean, y + long, -0.001),
            Vec3::new(x + lean * 0.9, y + long * 0.86, -0.005),
            Vec3::new(x + lean * 0.4, y + long * 0.4, -0.012),
            Vec3::new(x, y - 0.006, -0.012),
        ];
        finger(art, &path, [sides, rows], 0.0088, m, &shade);
    }
    let path = [
        Vec3::new(0.059, y + 0.008, -0.002),
        Vec3::new(0.0585, y - 0.001, -0.007),
        Vec3::new(0.05, y - 0.026, -0.012),
        Vec3::new(0.026, y - 0.058, -0.012),
    ];
    finger(art, &path, [sides, rows], 0.0108, m, &shade);
}

fn finger(
    art: &mut Art,
    path: &[Vec3],
    cells: [usize; 2],
    r: f32,
    m: Mat,
    shade: impl Fn(f32) -> f32,
) {
    let tube = Tube {
        path,
        wide: &[r * 0.3, r * 0.92, r, r * 1.05],
        thick: &[r * 0.3, r, r * 1.2, r * 1.2],
    };
    surf(art, cells, Skin::Of(m), |u, v| {
        (
            tube.place(u, v, 0.0),
            shade(v) * (1.0 - 0.45 * (2.0 * u - 1.0).powi(4)),
        )
    });
}

/// A pair of gauntlets: a bell of steel over the wrist, lames across the
/// back of the hand, a spiked ridge at the knuckles and plated fingers.
fn gauntlets(art: &mut Art) {
    pair(art, -0.066, 0.06, |a| {
        laid(a, |a| {
            let hand = Tube {
                path: &[
                    Vec3::new(0.0, 0.05, -0.004),
                    Vec3::new(0.0, 0.022, -0.004),
                    Vec3::new(0.0, -0.012, 0.0),
                    Vec3::new(0.0, -0.05, 0.0),
                    Vec3::new(0.0, -0.105, 0.0),
                ],
                wide: &[0.039, 0.041, 0.032, 0.04, 0.056],
                thick: &[0.016, 0.026, 0.03, 0.036, 0.05],
            };
            // Each joint of a finger laps the next.
            a.smooth(35.0, |a| {
                fingers(a, 0.05, [3, 4], PLATE, |v| {
                    [1.5, 0.75, 1.45, 0.75, 1.3][(v * 4.0).round() as usize]
                });
                hand.front(
                    a,
                    [6, 3],
                    (0.0, 0.5),
                    0.002,
                    Skin::dyed(cut::LAMES, 0.7, 0.7, 0.74),
                    flat,
                );
                // The bell, drawn to a point up the arm.
                let bell = |u: f32, v: f32, proud: f32| {
                    let mut p = hand.place(u, lerp(0.46, 1.0, v), proud);
                    p.y -= 0.018 * (PI * u).sin().powi(3) * v;
                    p
                };
                thread(a, [8, 1], |u, v| bell(u, lerp(0.755, 0.805, v), 0.007));
                surf(a, [8, 3], Skin::Of(PLATE), |u, v| {
                    let p = bell(u, v, 0.004);
                    let turned = 1.0 - 0.45 * (2.0 * u - 1.0).powi(4);
                    let keel = 0.35 * (1.0 - ((u - 0.5).abs() * 9.0).min(1.0));
                    (p, turned * (0.75 + 0.45 * v + keel))
                });
                let edge = rim(a, Vec3::new(1.5, 1.1, 0.55));
                surf(a, [8, 1], edge, |u, v| {
                    let mut p = hand.place(u, lerp(0.99, 0.92, v), 0.007);
                    p.y -= 0.018 * (PI * u).sin().powi(3);
                    (p, 1.0)
                });
            });
            // The stone, on the bell's keel over the wrist.
            gem(
                a,
                5,
                hand.place(0.5, 0.66, 0.005) - Vec3::Y * 0.006,
                Vec3::new(0.0, 0.2, -1.0),
                0.0125,
            );
            for (x, _, _) in FINGERS {
                stud(a, Vec3::new(x, 0.046, -0.019), Vec3::NEG_Z, 0.0088, BRASS);
            }
        });
    });
}

/// A pair of vambraces: tubes of plate for the forearms, hinged and
/// strapped, with a winged cop at each elbow. No hands to them.
fn vambraces(art: &mut Art) {
    pair(art, -0.076, 0.12, |a| {
        laid(a, |a| {
            let arm = Tube {
                path: &[
                    Vec3::new(0.0, 0.1, 0.0),
                    Vec3::new(0.0, 0.04, 0.0),
                    Vec3::new(0.0, -0.03, 0.0),
                    Vec3::new(0.0, -0.095, 0.0),
                    Vec3::new(0.0, -0.12, 0.0),
                ],
                wide: &[0.05, 0.053, 0.046, 0.034, 0.04],
                thick: &[0.046, 0.05, 0.044, 0.034, 0.038],
            };
            a.smooth(50.0, |a| {
                surf(a, [10, 4], Skin::Of(PLATE), |u, v| {
                    let turned = 1.0 - 0.45 * (2.0 * u - 1.0).powi(4);
                    // Fluted down its middle.
                    let k = (((u - 0.5) * 10.0).round() as i32).rem_euclid(2);
                    let flute = if k == 0 { 0.0025 } else { -0.001 };
                    (
                        arm.place(u, v, flute),
                        turned * (if k == 0 { 1.3 } else { 0.8 }),
                    )
                });
                let edge = rim(a, Vec3::ONE);
                arm.front(a, [8, 1], (0.9, 1.0), 0.004, edge, flat);
            });
            thread(a, [10, 1], |u, v| arm.place(u, lerp(0.83, 0.862, v), 0.005));
            arm.strapped(a, 0.42, 0.0085, 0.005, true, Skin::Of(TAN));
            arm.strapped(a, 0.72, 0.0085, 0.005, true, Skin::Of(TAN));
            // The cop at the elbow, and its wing standing out to the side.
            a.smooth(60.0, |a| {
                let centre = Vec3::new(0.0, 0.112, 0.0);
                surf(a, [8, 4], Skin::Of(PLATE), |u, v| {
                    let phi = PI * (0.06 + 0.88 * v);
                    let theta = PI * u;
                    (
                        centre
                            + Vec3::new(
                                0.057 * phi.sin() * theta.cos(),
                                0.05 * phi.cos(),
                                -0.066 * phi.sin() * theta.sin(),
                            ),
                        1.4 - 0.7 * v,
                    )
                });
                surf_both(a, [8, 1], Skin::Of(PLATE), Skin::Of(PLATE_DARK), |u, v| {
                    let t = PI * (0.98 - 0.96 * u);
                    let scallop = 1.0 + 0.07 * (u * 8.0 * PI).cos() * (1.0 - v);
                    let r = lerp(0.046, 0.004, v) * scallop;
                    (
                        Vec3::new(
                            -0.046 - 0.8 * r * t.sin(),
                            0.112 - r * t.cos(),
                            -0.034 - 0.016 * (1.0 - v),
                        ),
                        1.5 - 0.95 * v,
                    )
                });
            });
            let cop = Vec3::new(0.0, 0.112, -0.065);
            if a.jewelled() {
                gem(a, 6, cop, Vec3::NEG_Z, 0.0135);
            } else {
                stud(a, cop, Vec3::NEG_Z, 0.013, BRASS);
            }
        });
    });
}

/// A pair of bracers: stiff leather sheaths for the forearms, faced with
/// steel splints and buckled at either end.
fn bracers(art: &mut Art) {
    pair(art, -0.07, 0.16, |a| {
        laid(a, |a| {
            let arm = Tube {
                path: &[
                    Vec3::new(0.0, 0.105, 0.0),
                    Vec3::new(0.0, 0.05, 0.0),
                    Vec3::new(0.0, -0.03, 0.0),
                    Vec3::new(0.0, -0.105, 0.0),
                ],
                wide: &[0.06, 0.054, 0.045, 0.042],
                thick: &[0.05, 0.05, 0.044, 0.04],
            };
            a.smooth(60.0, |a| {
                surf(
                    a,
                    [10, 5],
                    Skin::dyed(cut::SPLINTS, 0.7, 0.7, 0.72),
                    |u, v| {
                        let mut p = arm.place(u, v, 0.0);
                        // Cut to a point over the elbow.
                        p.y += 0.02 * (PI * u).sin().powi(2) * (1.0 - v);
                        (p, 1.35 - 0.5 * (2.0 * u - 1.0).powi(4))
                    },
                );
                let edge = bound(a, Skin::dyed(cut::STITCH, 1.3, 1.15, 1.0));
                for (t0, t1, lift) in [(0.0, 0.1, 1.0), (0.9, 1.0, 0.0)] {
                    surf(a, [8, 1], edge, |u, v| {
                        let mut p = arm.place(u, lerp(t0, t1, v), 0.004);
                        p.y += 0.02 * (PI * u).sin().powi(2) * lift;
                        (p, 1.2 - 0.4 * (2.0 * u - 1.0).powi(4))
                    });
                }
                thread(a, [10, 1], |u, v| {
                    let t = lerp(0.125, 0.15, v);
                    let up = 0.02 * (PI * u).sin().powi(2) * (1.0 - t);
                    arm.place(u, t, 0.003) + Vec3::Y * up
                });
            });
            clasp(a, 6, arm.place(0.5, 0.505, 0.001), Vec3::NEG_Z, 0.0195);
            for t in [0.27, 0.74] {
                arm.strapped(a, t, 0.011, 0.005, true, Skin::Of(TAN));
                // The strap's end, standing off to the side.
                let from = arm.place(1.0, t, 0.004);
                strip(
                    a,
                    2,
                    &[
                        from - Vec3::Z * 0.008,
                        from + Vec3::new(-0.014, -0.004, -0.008),
                        from + Vec3::new(-0.027, -0.016, -0.002),
                    ],
                    0.009,
                    Vec3::NEG_Z,
                    Skin::Of(TAN),
                    1.2,
                );
            }
            arm.mouth(a, 6);
        });
    });
}

/// A pair of mitts: mail for the whole hand in one bag, only the thumb
/// apart, on a leather cuff drawn in with a thong.
fn mitts(art: &mut Art) {
    pair(art, -0.071, 0.07, |a| {
        laid(a, |a| {
            let hand = Tube {
                path: &[
                    Vec3::new(-0.002, 0.122, 0.0),
                    Vec3::new(-0.002, 0.106, 0.0),
                    Vec3::new(0.0, 0.07, 0.0),
                    Vec3::new(0.0, 0.03, 0.0),
                    Vec3::new(0.0, -0.012, 0.0),
                    Vec3::new(0.0, -0.04, 0.0),
                    Vec3::new(0.0, -0.1, 0.0),
                ],
                wide: &[0.012, 0.034, 0.044, 0.046, 0.036, 0.04, 0.054],
                thick: &[0.006, 0.024, 0.034, 0.038, 0.034, 0.034, 0.038],
            };
            let thumb = Tube {
                path: &[
                    Vec3::new(0.064, 0.068, -0.002),
                    Vec3::new(0.063, 0.056, -0.004),
                    Vec3::new(0.052, 0.022, -0.008),
                    Vec3::new(0.022, -0.012, -0.01),
                ],
                wide: &[0.005, 0.014, 0.018, 0.02],
                thick: &[0.004, 0.016, 0.022, 0.024],
            };
            a.smooth(65.0, |a| {
                hand.front(
                    a,
                    [8, 6],
                    (0.0, 0.68),
                    0.0,
                    mail(0.13, 0.17, 1.0),
                    |u, t| 0.0035 * (t * 20.0 + u * 4.0).sin(),
                );
                thumb.front(a, [6, 4], (0.0, 1.0), 0.0, mail(0.05, 0.08, 1.0), flat);
                hand.front(a, [8, 3], (0.62, 1.0), 0.003, Skin::Of(HIDE), |u, t| {
                    0.005 * (u * 7.0 * PI).cos() * (t - 0.6)
                });
                let edge = bound(a, Skin::cut(cut::STITCH));
                hand.front(a, [8, 1], (0.92, 1.0), 0.005, edge, flat);
            });
            thread(a, [8, 1], |u, v| {
                let t = lerp(0.868, 0.892, v);
                hand.place(u, t, 0.0045 + 0.005 * (u * 7.0 * PI).cos() * (t - 0.6))
            });
            hand.strapped(a, 0.68, 0.006, 0.006, false, Skin::Of(TAN));
            for (dx, dy) in [(0.012, -0.05), (-0.01, -0.056)] {
                let knot = hand.place(0.5, 0.68, 0.008);
                strip(
                    a,
                    2,
                    &[
                        knot,
                        knot + Vec3::new(dx, dy * 0.5, -0.004),
                        knot + Vec3::new(dx * 1.7, dy, 0.0),
                    ],
                    0.0035,
                    Vec3::NEG_Z,
                    Skin::Of(TAN),
                    1.3,
                );
            }
            clasp(a, 6, hand.place(0.5, 0.68, 0.008), Vec3::NEG_Z, 0.0185);
            hand.mouth(a, 6);
        });
    });
}

/// A pair of gloves of thin tan leather, seamed along the backs, their
/// cuffs turned down to show a red lining.
fn gloves(art: &mut Art) {
    pair(art, -0.065, 0.06, |a| {
        laid(a, |a| {
            let hand = Tube {
                path: &[
                    Vec3::new(0.0, 0.052, -0.003),
                    Vec3::new(0.0, 0.022, -0.002),
                    Vec3::new(0.0, -0.016, 0.0),
                    Vec3::new(0.0, -0.05, 0.0),
                    Vec3::new(0.0, -0.09, 0.0),
                ],
                wide: &[0.0355, 0.038, 0.029, 0.033, 0.038],
                thick: &[0.014, 0.025, 0.027, 0.03, 0.032],
            };
            a.smooth(65.0, |a| {
                fingers(a, 0.05, [4, 3], TAN, |v| {
                    1.2 - 0.25 * (v * 3.0 * PI).cos().abs()
                });
                // The last of it is out of sight under the cuff, and is left
                // out to make room for what shuts the cuff of a better pair.
                let (rows, foot) = if a.fine(Rarity::Rare) {
                    (4, 0.736)
                } else {
                    (5, 0.92)
                };
                hand.front(a, [8, rows], (0.0, foot), 0.0, Skin::Of(TAN), |u, t| {
                    // Creased across the wrist.
                    let wrist = 1.0 - ((t - 0.5).abs() * 5.0).min(1.0);
                    0.0035 * (t * 60.0).sin() * wrist + 0.001 * (u * 6.0).sin()
                });
                // The turned cuff, wider than the wrist it folds back over.
                let cuff = |u: f32, v: f32| {
                    let mut p = hand.place(u, lerp(0.7, 1.0, v), 0.011 - 0.005 * v);
                    p.y += 0.008 * (PI * u * 2.0).cos().abs() * (1.0 - v);
                    p
                };
                surf(a, [8, 2], Skin::Of(RED_HIDE), |u, v| {
                    (cuff(u, v), 1.35 - 0.45 * (2.0 * u - 1.0).powi(4))
                });
                thread(a, [8, 1], |u, v| {
                    let p = cuff(u, lerp(0.82, 0.93, v));
                    p + Vec3::new(0.04 * p.x, 0.0, -0.0015)
                });
            });
            clasp(a, 6, hand.place(0.5, 0.815, 0.0095), Vec3::NEG_Z, 0.0175);
            // Three points sewn down the back, from between the knuckles.
            for (x, y) in [(0.017, 0.048), (0.0, 0.052), (-0.017, 0.048)] {
                strip(
                    a,
                    2,
                    &[
                        Vec3::new(x, y, -0.0185),
                        Vec3::new(x * 0.75, 0.02, -0.0288),
                        Vec3::new(x * 0.5, -0.006, -0.0292),
                    ],
                    0.0022,
                    Vec3::NEG_Z,
                    Skin::Of(DARK_HIDE),
                    0.8,
                );
            }
            hand.mouth(a, 6);
        });
    });
}

/// A pair of wraps: linen wound round the palms and wrists of a fighter's
/// hands, still in the shape of them, the loose ends trailing.
fn wraps(art: &mut Art) {
    pair(art, -0.068, 0.06, |a| {
        laid(a, |a| {
            let hand = Tube {
                path: &[
                    Vec3::new(0.0, 0.082, 0.0),
                    Vec3::new(0.0, 0.05, 0.0),
                    Vec3::new(0.0, 0.01, 0.0),
                    Vec3::new(0.0, -0.03, 0.0),
                    Vec3::new(0.0, -0.095, 0.0),
                ],
                wide: &[0.041, 0.045, 0.036, 0.034, 0.041],
                thick: &[0.024, 0.032, 0.032, 0.032, 0.034],
            };
            let linen = Vec3::new(0.32, 0.29, 0.235);
            // Turn over turn, each a little proud of the last.
            a.smooth(40.0, |a| {
                for k in 0..6 {
                    let t = k as f32 / 6.0;
                    let slant = if k % 2 == 0 { 0.045 } else { -0.05 };
                    if k == 4 {
                        // One turn of a better pair is edged with inlay.
                        thread(a, [7, 1], |u, v| {
                            let across = slant * (2.0 * u - 1.0);
                            let v = lerp(0.72, 0.9, v);
                            let t = t + 0.2 * v + across * (0.3 + v);
                            hand.place(u, t, 0.0025 + 0.004 * v)
                        });
                    }
                    let part = piece_of(cut::WINDING, 0.0, 0.25 * (k % 4) as f32, 1.0, 0.25);
                    surf(a, [7, 2], Skin::Cut(part, linen), |u, v| {
                        let across = slant * (2.0 * u - 1.0);
                        let t = (t + 0.2 * v + across * (0.3 + v)).clamp(0.0, 1.0);
                        (
                            hand.place(u, t, 0.001 + 0.004 * v),
                            (0.45 + 0.75 * v) * (1.0 - 0.45 * (2.0 * u - 1.0).powi(4)),
                        )
                    });
                }
                // The turn between finger and thumb.
                let loop_ = Tube {
                    path: &[
                        Vec3::new(0.054, 0.052, -0.002),
                        Vec3::new(0.048, 0.03, -0.006),
                        Vec3::new(0.026, 0.002, -0.012),
                    ],
                    wide: &[0.016, 0.018, 0.02],
                    thick: &[0.018, 0.022, 0.024],
                };
                loop_.front(
                    a,
                    [6, 3],
                    (0.0, 1.0),
                    0.0,
                    Skin::Cut(cut::WINDING, linen),
                    flat,
                );
            });
            // The dark hollows the fingers and thumb came out of.
            // The thumb's is small enough to spare a little for a clasp.
            let round = if a.fine(Rarity::Rare) { 4 } else { 6 };
            for (c, r, up, sides) in [
                (Vec3::new(0.0, 0.083, 0.0), 0.04, 0.022, 6),
                (Vec3::new(0.0545, 0.0535, -0.002), 0.0155, 0.017, round),
            ] {
                surf(a, [sides, 1], Skin::Of(INSIDE), |u, v| {
                    let (sin, cos) = (PI * u).sin_cos();
                    (
                        c + Vec3::new(r * cos, 0.004 * v, -up * sin * (1.0 - v)),
                        1.0,
                    )
                });
            }
            // Pinned at the wrist.
            clasp(a, 6, hand.place(0.5, 0.6, 0.0055), Vec3::NEG_Z, 0.019);
            // The loose end, off across the floor.
            let tail = [
                hand.place(0.3, 0.86, 0.007),
                Vec3::new(0.052, -0.076, -0.018),
                Vec3::new(0.056, -0.112, -0.003),
                Vec3::new(0.034, -0.138, -0.008),
                Vec3::new(0.03, -0.166, -0.003),
            ];
            a.smooth(60.0, |a| {
                strip(
                    a,
                    7,
                    &tail,
                    0.0105,
                    Vec3::NEG_Z,
                    Skin::Of(Mat::new(layer::CLOTH, 0.5, 0.42, 0.3)),
                    1.0,
                );
            });
        });
    });
}

/// A pair of cuffs: broad flared sleeves' ends of plum silk, starched and
/// worked in gold, closed with a row of buttons.
fn cuffs(art: &mut Art) {
    pair(art, -0.08, 0.14, |a| {
        laid(a, |a| {
            let arm = Tube {
                path: &[
                    Vec3::new(0.0, 0.085, 0.0),
                    Vec3::new(0.0, 0.03, 0.0),
                    Vec3::new(0.0, -0.03, 0.0),
                    Vec3::new(0.0, -0.085, 0.0),
                ],
                wide: &[0.037, 0.046, 0.06, 0.077],
                thick: &[0.03, 0.036, 0.042, 0.046],
            };
            a.smooth(65.0, |a| {
                arm.front(a, [12, 5], (0.0, 1.0), 0.0, Skin::Of(PLUM), |u, t| {
                    0.005 * (u * 9.0 * PI).cos() * t
                });
                thread(a, [12, 1], |u, v| {
                    let t = lerp(0.735, 0.765, v);
                    arm.place(u, t, 0.003 + 0.005 * (u * 9.0 * PI).cos() * t)
                });
                arm.front(
                    a,
                    [10, 1],
                    (0.8, 1.0),
                    0.0045,
                    Skin::dyed(cut::HEM, 1.4, 1.3, 1.2),
                    flat,
                );
                arm.front(
                    a,
                    [8, 1],
                    (0.0, 0.12),
                    0.003,
                    Skin::dyed(cut::HEM, 1.4, 1.3, 1.2),
                    flat,
                );
                surf(
                    a,
                    [2, 3],
                    Skin::Cut(cut::BUTTONS, Vec3::new(0.4, 0.2, 0.31)),
                    |u, v| {
                        let t = lerp(0.12, 0.8, v);
                        let c = arm.place(0.5, t, 0.005);
                        (c + Vec3::X * (0.012 * (1.0 - 2.0 * u)), 1.0)
                    },
                );
                // The linen of the shirt, frilled out below the wrist.
                surf(a, [16, 1], Skin::Of(LINEN), |u, v| {
                    let k = (u * 16.0).round() as i32 % 2;
                    let c = arm.place(u, 0.0, 0.002 - 0.001 * k as f32);
                    let out = Vec3::new(c.x * 0.45, 0.024, c.z * 0.35);
                    let frill = if k == 0 { -0.005 } else { 0.002 };
                    (
                        c + out * (1.0 - v) + Vec3::Z * (frill * (1.0 - v)),
                        if k == 0 { 1.3 } else { 0.7 },
                    )
                });
            });
            clasp(a, 6, arm.place(0.5, 0.885, 0.006), Vec3::NEG_Z, 0.021);
            arm.mouth(a, 8);
        });
    });
}
