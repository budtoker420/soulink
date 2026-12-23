//! What is worn round the waist: belts and their like standing on edge in
//! a loop, as they fall when they are let go.

use super::*;

pub(super) fn build(base: Base, art: &mut Art) {
    match base {
        Base::Tassets => laid(art, tassets),
        Base::Fauld => fauld(art),
        Base::WarBelt => war_belt(art),
        Base::Belt => belt(art),
        Base::Baldric => laid(art, baldric),
        Base::Sash => sash(art),
        Base::Cincture => cincture(art),
        _ => girdle(art),
    }
}

pub(super) fn view(base: Base) -> IconView {
    match base {
        Base::Tassets | Base::Baldric => IconView::LAID,
        Base::Fauld => IconView::new(16.0, 24.0, 0.0),
        Base::Cincture => IconView::new(0.0, 56.0, 0.0),
        _ => IconView::new(8.0, 40.0, 0.0),
    }
}

/// A band standing on edge round the ellipse `rx` by `rz`, from the height
/// `y0` up to `y1`, `skin` laid `times` round its outside.
#[allow(clippy::too_many_arguments)]
fn looped(
    art: &mut Art,
    (rx, rz): (f32, f32),
    (y0, y1): (f32, f32),
    times: usize,
    sides: usize,
    skin: Skin,
    inside: Skin,
    shade: impl Fn(f32, f32) -> f32,
) {
    let rings: [Ring; 3] = [
        [y1, rx, rz, 0.0],
        [(y0 + y1) / 2.0, rx + 0.002, rz + 0.002, 0.0],
        [y0, rx, rz, 0.0],
    ];
    for k in 0..times {
        let at = |k: usize| PI - TAU * k as f32 / times as f32;
        shell(art, sides, &rings, (at(k), at(k + 1)), skin, &shade);
    }
    lining(art, times * sides, &[rings[0], rings[2]], ROUND, inside);
}

/// The place on the front of an ellipse at the angle `a` from the middle,
/// and the way out from it.
fn round_at((rx, rz): (f32, f32), a: f32, y: f32, proud: f32) -> (Vec3, Vec3) {
    let out = Vec3::new(a.sin() / rx, 0.0, -a.cos() / rz).normalize();
    (Vec3::new(rx * a.sin(), y, -rz * a.cos()) + out * proud, out)
}

/// A flat plate standing against a band at the angle `a`: `half` its width
/// and height, `skin` on its face, edged all round.
fn tablet(
    art: &mut Art,
    round: (f32, f32),
    (a, y): (f32, f32),
    half: Vec2,
    thick: f32,
    skin: Skin,
    edge: Mat,
) {
    let edge = fitted(art, edge);
    let (p, out) = round_at(round, a, y, 0.001);
    let right = Vec3::Y.cross(out);
    let corner =
        |s: f32, t: f32, d: f32| p + right * (half.x * s) + Vec3::Y * (half.y * t) + out * d;
    surf(art, [1, 1], skin, |u, v| {
        (corner(2.0 * u - 1.0, 1.0 - 2.0 * v, thick), 1.0)
    });
    let c = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    for k in 0..4 {
        let ((s0, t0), (s1, t1)) = (c[k], c[(k + 1) % 4]);
        art.quad(
            [
                corner(s0, t0, 0.0),
                corner(s1, t1, 0.0),
                corner(s1, t1, thick),
                corner(s0, t0, thick),
            ],
            edge,
        );
    }
}

/// A girdle of plate: brass plaques linked edge to edge round the body, on
/// a lining of hide, with a great round clasp.
fn girdle(art: &mut Art) {
    const ROUND_OF: (f32, f32) = (0.142, 0.108);
    art.smooth(40.0, |a| {
        looped(
            a,
            ROUND_OF,
            (0.004, 0.056),
            1,
            16,
            Skin::Of(DARK_HIDE),
            Skin::Of(DARK_HIDE),
            plain,
        );
    });
    // The plaques, evenly along the band rather than by angle.
    for k in 1..12 {
        let a = TAU * k as f32 / 12.0;
        let a = a - 0.12 * (2.0 * a).sin();
        let front = 1.0 + 0.12 * a.cos();
        tablet(
            art,
            ROUND_OF,
            (a, 0.03),
            Vec2::new(0.029, 0.029 * front),
            0.007,
            Skin::cut(cut::PLAQUE),
            BRASS,
        );
    }
    // The clasp: a boss in a ring, steel in brass.
    let brass = fitted(art, BRASS);
    art.smooth(50.0, |a| {
        a.lathe(
            Affine3A::from_rotation_translation(
                Quat::from_rotation_x(-PI / 2.0),
                Vec3::new(0.0, 0.036, -0.107),
            ),
            &[(0.0, 0.042), (0.01, 0.042), (0.013, 0.034)],
            14,
            0.0,
            brass,
        );
        a.lathe(
            Affine3A::from_rotation_translation(
                Quat::from_rotation_x(-PI / 2.0),
                Vec3::new(0.0, 0.036, -0.119),
            ),
            &[(0.0, 0.026), (0.008, 0.021), (0.013, 0.01), (0.014, 0.0)],
            10,
            0.0,
            PLATE,
        );
    });
    let middle = Vec3::new(0.0, 0.036, -0.107);
    // The thread lies in the ring, round the boss.
    thread(art, [14, 1], |u, v| {
        let (sin, cos) = (TAU * u).sin_cos();
        let r = lerp(0.0335, 0.028, v);
        middle + Vec3::new(-r * sin, r * cos, -0.0142)
    });
    gem(art, 6, middle - Vec3::Z * 0.0245, Vec3::NEG_Z, 0.0165);
}

/// A pair of tassets: lamed plates for the tops of the thighs, hung by
/// straps from a length of belt.
fn tassets(art: &mut Art) {
    art.mirrored(|a| {
        let plate = Tube {
            path: &[
                Vec3::new(0.074, 0.07, 0.0),
                Vec3::new(0.08, 0.02, 0.0),
                Vec3::new(0.088, -0.04, 0.0),
                Vec3::new(0.094, -0.1, 0.0),
                Vec3::new(0.096, -0.138, 0.0),
            ],
            wide: &[0.056, 0.066, 0.068, 0.058, 0.026],
            thick: &[0.03, 0.04, 0.044, 0.038, 0.022],
        };
        a.smooth(35.0, |a| {
            plate.lames(a, 9, (0.0, 0.82), 4, 0.0, PLATE);
            surf(a, [9, 2], Skin::Of(PLATE), |u, v| {
                (
                    plate.place(u, lerp(0.8, 1.0, v), 0.0),
                    [0.5, 1.1, 1.5][(v * 2.0).round() as usize],
                )
            });
        });
        thread(a, [9, 1], |u, v| {
            plate.place(u, lerp(0.872, 0.9, v), 0.0025)
        });
        for (u, t) in [(0.14, 0.13), (0.86, 0.13), (0.13, 0.53), (0.87, 0.53)] {
            stud(a, plate.place(u, t, 0.004), Vec3::NEG_Z, 0.0062, BRASS);
        }
        // The straps it hangs by.
        for (u, x) in [(0.3, 0.1), (0.7, 0.046)] {
            let foot = plate.place(u, 0.1, 0.004);
            strip(
                a,
                2,
                &[
                    Vec3::new(x, 0.118, -0.02),
                    Vec3::new(x, 0.092, -0.034),
                    foot,
                ],
                0.0095,
                Vec3::NEG_Z,
                Skin::Of(TAN),
                1.2,
            );
            buckle(
                a,
                Vec3::new(x, 0.082, -0.034),
                Vec3::NEG_Z,
                Vec3::NEG_Y,
                0.026,
            );
        }
    });
    art.smooth(60.0, |a| {
        surf(a, [8, 1], Skin::along(cut::STRAP), |u, v| {
            let s = 1.0 - 2.0 * u;
            (
                Vec3::new(
                    0.146 * s,
                    lerp(0.136, 0.102, v) - 0.012 * s * s,
                    -0.022 - 0.006 * (1.0 - s * s),
                ),
                1.35,
            )
        });
    });
    buckle(
        art,
        Vec3::new(0.0, 0.119, -0.028),
        Vec3::NEG_Z,
        Vec3::NEG_X,
        0.052,
    );
}

/// A fauld: a skirt of steel hoops hung one below the other on leathers,
/// spreading to the hips, a fringe of mail below the last.
fn fauld(art: &mut Art) {
    let ring = |y: f32, r: f32| -> Ring { [y, r, r * 0.8, 0.0] };
    art.smooth(35.0, |a| {
        let fringe = gilded(a, mail(0.42, 0.06, 1.1));
        surf(a, [20, 1], fringe, |u, v| {
            let k = (u * 20.0).round() as usize;
            let mut p = on_shell(&[ring(0.05, 0.162), ring(0.0, 0.172)], lerp(PI, -PI, u), v);
            if v > 0.5 && k % 2 == 1 {
                p.y += 0.018;
            }
            (p, 1.0)
        });
        for k in 0..4 {
            let k = k as f32;
            let (y, r) = (0.152 - 0.034 * k, 0.118 + 0.013 * k);
            let hoop = [
                ring(y, r),
                ring(y - 0.02, r + 0.009),
                ring(y - 0.041, r + 0.0165),
            ];
            shell(a, 16, &hoop, ROUND, Skin::Of(PLATE), |_, v| {
                [0.4, 0.95, 1.55][(v * 2.0).round() as usize]
            });
        }
        // The thread runs round the last hoop, over its foot.
        thread(a, [16, 1], |u, v| {
            let foot = [ring(0.0245, 0.1715), ring(0.0185, 0.1735)];
            on_shell(&foot, lerp(PI, -PI, u), v)
        });
        for k in 0..4 {
            let at = |k: usize| PI - TAU * k as f32 / 4.0;
            shell(
                a,
                4,
                &[ring(0.176, 0.117), ring(0.144, 0.122)],
                (at(k), at(k + 1)),
                Skin::along(cut::STRAP),
                |_, _| 1.2,
            );
        }
        lining(
            a,
            12,
            &[ring(0.176, 0.116), ring(0.1, 0.12)],
            ROUND,
            Skin::Of(INSIDE),
        );
    });
    // The leathers the hoops are riveted to.
    for a in [-0.62f32, 0.62] {
        for k in 0..4 {
            let k = k as f32;
            let r = 0.118 + 0.013 * k + 0.008;
            let (p, out) = round_at((r, r * 0.8), a, 0.136 - 0.034 * k, 0.001);
            stud(art, p, out, 0.0075, BRASS);
        }
    }
    let (p, out) = round_at((0.119, 0.0952), 0.0, 0.16, 0.002);
    buckle(art, p, out, Vec3::NEG_X, 0.052);
}

/// A war belt: a broad band of black hide edged with stitching and set
/// with plaques, a pouch at the hip and an apron of studded straps.
fn war_belt(art: &mut Art) {
    const ROUND_OF: (f32, f32) = (0.13, 0.092);
    art.smooth(45.0, |a| {
        looped(
            a,
            ROUND_OF,
            (0.0, 0.066),
            1,
            16,
            Skin::Of(HIDE),
            Skin::Of(DARK_HIDE),
            |_, _| 0.9,
        );
        for (y0, y1) in [(0.066, 0.053), (0.013, 0.0)] {
            for k in 0..3 {
                let at = |k: usize| 1.9 - 3.8 * k as f32 / 3.0;
                let ring = |y: f32| -> Ring { [y, 0.1335, 0.0955, 0.0] };
                shell(
                    a,
                    4,
                    &[ring(y0), ring(y1)],
                    (at(k), at(k + 1)),
                    Skin::dyed(cut::STITCH, 1.4, 1.3, 1.2),
                    plain,
                );
            }
        }
    });
    // The thread runs between the upper stitching and the plaques.
    const SIXTEENTH: f32 = TAU / 16.0;
    thread(art, [10, 1], |u, v| {
        let band = [[0.0515, 0.1345, 0.0965, 0.0], [0.0465, 0.1355, 0.0975, 0.0]];
        on_shell(&band, lerp(5.0, -5.0, u) * SIXTEENTH, v)
    });
    for a in [-1.35f32, -0.85, 0.85, 1.35] {
        tablet(
            art,
            ROUND_OF,
            (a, 0.033),
            Vec2::splat(0.019),
            0.006,
            Skin::cut(cut::PLAQUE),
            BRASS,
        );
    }
    let (p, out) = round_at(ROUND_OF, 0.0, 0.034, 0.003);
    buckle(art, p, out, Vec3::NEG_X, 0.074);
    // The apron, fallen forward on the floor.
    for k in 0..4 {
        let s = 1.5 - k as f32;
        let path = [
            Vec3::new(s * 0.03, 0.012, -0.098),
            Vec3::new(s * 0.034, 0.013, -0.12),
            Vec3::new(s * 0.041, 0.005, -0.15),
            Vec3::new(s * 0.047, 0.004, -0.2 + 0.006 * s * s),
        ];
        art.smooth(60.0, |a| {
            strip(a, 4, &path, 0.013, Vec3::Y, Skin::cut(cut::STRAP), 1.3);
        });
        stud(art, path[3] + Vec3::Y * 0.001, Vec3::Y, 0.013, BRASS);
    }
    // The pouch, its flap down over it.
    let (p, out) = round_at((0.13, 0.092), 1.95, 0.03, 0.0);
    let right = Vec3::Y.cross(out);
    art.smooth(60.0, |a| {
        surf(a, [5, 4], Skin::Of(TAN), |u, v| {
            let s = 2.0 * u - 1.0;
            let bag = (1.0 - s.powi(4)) * (0.35 + 0.65 * (PI * (0.1 + 0.75 * v)).sin());
            (
                p + right * (0.034 * s * (0.86 + 0.14 * v))
                    + Vec3::Y * lerp(0.034, -0.029, v)
                    + out * (0.004 + 0.034 * bag),
                (1.25 - 0.5 * v) * if v > 0.4 && v < 0.6 { 0.55 } else { 1.0 },
            )
        });
    });
    stud(art, p + out * 0.038 + Vec3::Y * 0.004, out, 0.007, BRASS);
}

/// A plain belt: one strap of tooled tan leather in a loop, a big brass
/// buckle in front and its holed tail lying out from it.
fn belt(art: &mut Art) {
    const ROUND_OF: (f32, f32) = (0.128, 0.098);
    art.smooth(45.0, |a| {
        looped(
            a,
            ROUND_OF,
            (0.0, 0.036),
            5,
            4,
            Skin::Along(cut::STRAP, Vec3::new(1.35, 1.1, 0.88)),
            Skin::Of(HIDE),
            plain,
        );
        let tail = [
            Vec3::new(-0.02, 0.018, -0.1035),
            Vec3::new(-0.06, 0.018, -0.107),
            Vec3::new(-0.104, 0.018, -0.118),
            Vec3::new(-0.15, 0.018, -0.106),
        ];
        // It stands on its edge as the loop does.
        surf_both(a, [5, 1], Skin::Of(TAN), Skin::Of(HIDE), |u, v| {
            let p = curve(&tail, u);
            let tip = if u > 0.99 { 0.45 } else { 1.0 };
            (p + Vec3::Y * (0.0165 * tip * (1.0 - 2.0 * v)), 1.2)
        });
        // The thread, along the top of the loop.
        thread(a, [20, 1], |u, v| {
            let band = [[0.0335, 0.1305, 0.1005, 0.0], [0.0285, 0.1315, 0.1015, 0.0]];
            on_shell(&band, lerp(PI, -PI, u), v)
        });
        // A better one's tail is tipped with metal.
        if a.fine(Rarity::Rare) {
            let tip = Skin::Of(BRASS).fitted(a);
            surf(a, [1, 1], tip, |u, v| {
                let p = curve(&tail, lerp(0.79, 1.0, u)) - Vec3::Z * 0.0025;
                let high = lerp(0.0172, 0.009, u);
                (p + Vec3::Y * (high * (1.0 - 2.0 * v)), 1.0)
            });
        }
    });
    let (p, out) = round_at(ROUND_OF, 0.0, 0.019, 0.003);
    buckle(art, p, out, Vec3::NEG_X, 0.062);
    let (p, out) = round_at(ROUND_OF, -0.36, 0.018, 0.001);
    let right = Vec3::Y.cross(out);
    // The keeper the tail goes through.
    let keeper = fitted(art, BRASS);
    art.quad(
        [
            p - right * 0.006 - Vec3::Y * 0.018 + out * 0.012,
            p + right * 0.006 - Vec3::Y * 0.018 + out * 0.012,
            p + right * 0.006 + Vec3::Y * 0.022 + out * 0.012,
            p - right * 0.006 + Vec3::Y * 0.022 + out * 0.012,
        ],
        keeper,
    );
}

/// A baldric: a long broad strap to go over one shoulder, lying in a long
/// loop, buckled at the breast, with a frog at its foot to hang a blade.
fn baldric(art: &mut Art) {
    // Round from the frog up one side, over, and down the other.
    let path: Vec<Vec3> = [
        (0.03, -0.125, -0.004),
        (0.088, -0.062, -0.006),
        (0.112, 0.03, -0.012),
        (0.088, 0.12, -0.016),
        (0.022, 0.166, -0.012),
        (-0.05, 0.142, -0.008),
        (-0.094, 0.07, -0.006),
        (-0.096, -0.02, -0.01),
        (-0.056, -0.094, -0.012),
        (0.012, -0.14, -0.01),
    ]
    .iter()
    .map(|&(x, y, z)| Vec3::new(x, y, z))
    .collect();
    // The strap leans, so one edge stands off the floor.
    let strap = |edge: f32, t: f32| {
        let p = curve(&path, t);
        let d = (curve(&path, t + 0.01) - curve(&path, t - 0.01)).normalize();
        let right = d.cross(Vec3::Z).normalize();
        p + right * (0.0185 * edge) + Vec3::Z * (0.007 * edge)
    };
    art.smooth(60.0, |a| {
        for k in 0..5 {
            let k = k as f32;
            surf(
                a,
                [1, 6],
                Skin::dyed(cut::STRAP, 1.55, 1.2, 0.95),
                |u, v| {
                    let edge = 2.0 * u - 1.0;
                    (strap(edge, (k + v) / 5.0), 1.1 - 0.2 * edge)
                },
            );
        }
        // The thread, between its studs and its outer edge.
        thread(a, [1, 30], |u, v| {
            strap(lerp(-0.84, -0.54, u), v) - Vec3::Z * 0.0015
        });
    });
    let p = curve(&path, 0.72);
    let d = (curve(&path, 0.74) - curve(&path, 0.7)).normalize();
    buckle(art, p - Vec3::Z * 0.004, Vec3::NEG_Z, d, 0.058);
    // The frog: a sheath of hide laced up its face, slung by two tabs.
    let frog = Tube {
        path: &[
            Vec3::new(0.016, -0.118, -0.008),
            Vec3::new(0.026, -0.15, -0.008),
            Vec3::new(0.036, -0.19, -0.006),
            Vec3::new(0.044, -0.224, -0.004),
        ],
        wide: &[0.034, 0.033, 0.028, 0.022],
        thick: &[0.012, 0.018, 0.018, 0.014],
    };
    art.smooth(60.0, |a| {
        frog.front(a, [6, 4], (0.0, 1.0), 0.0, Skin::Of(HIDE), flat);
        surf(
            a,
            [2, 3],
            Skin::dyed(piece_of(cut::LACING, 0.0, 0.0, 1.0, 0.5), 1.6, 1.35, 1.1),
            |u, v| {
                let t = lerp(0.08, 0.96, v);
                let (_, right) = frog.middle(t);
                (
                    frog.place(0.5, t, 0.003) + right * (0.0125 * (2.0 * u - 1.0)),
                    1.0,
                )
            },
        );
        frog.strapped(a, 0.05, 0.006, 0.004, false, Skin::Of(BRASS));
        // A better one's sheath is shod at its foot.
        if a.fine(Rarity::Rare) {
            let shoe = Skin::Of(laid_metal(a));
            frog.front(a, [6, 1], (0.86, 1.0), 0.0035, shoe, flat);
        }
    });
    frog.mouth(art, 5);
}

/// A sash: a long length of madder silk wound round twice in soft folds
/// and tied at the hip, its fringed ends lying out over the floor.
fn sash(art: &mut Art) {
    const RADII: (f32, f32) = (0.122, 0.092);
    let turn = |a: f32, v: f32| {
        // Folds that run round it and cross, thicker towards its middle.
        let y = lerp(0.064, 0.0, v) + 0.005 * (a * 2.0 + 0.6).sin() * (1.0 - v);
        let puff = 0.009 * (PI * v).sin() + 0.0035 * (v * 3.0 * TAU + a * 1.5).cos();
        let (p, _) = round_at(RADII, a, y, puff);
        (p, 1.0 + 0.42 * (v * 3.0 * TAU + a * 1.5).cos())
    };
    art.smooth(65.0, |a| {
        surf(a, [18, 6], Skin::Of(MADDER), |u, v| {
            turn(lerp(PI, -PI, u), v)
        });
        surf(a, [16, 1], Skin::Of(MADDER), |u, v| {
            let a = lerp(-PI, PI, u);
            let mut p = turn(a, v).0;
            p.x *= 0.96;
            p.z *= 0.96;
            (p, 0.5)
        });
        // The thread is worked into it along the middle.
        thread(a, [18, 1], |u, v| {
            let a = lerp(PI, -PI, u);
            let p = turn(a, lerp(0.5, 0.585, v)).0;
            p + Vec3::new(a.sin(), 0.0, -a.cos()) * 0.003
        });
        let knot = Vec3::new(-0.04, 0.034, -0.1);
        a.ball(knot, Vec3::new(0.026, 0.023, 0.02), 7, 5, MADDER);
        // The ends: down from the knot and out.
        for (path, half) in [
            (
                [
                    knot + Vec3::new(-0.004, -0.004, -0.012),
                    Vec3::new(-0.05, 0.014, -0.128),
                    Vec3::new(-0.044, 0.007, -0.16),
                    Vec3::new(-0.066, 0.006, -0.196),
                ],
                0.022,
            ),
            (
                [
                    knot + Vec3::new(0.008, -0.004, -0.012),
                    Vec3::new(0.012, 0.016, -0.124),
                    Vec3::new(0.042, 0.007, -0.146),
                    Vec3::new(0.058, 0.006, -0.18),
                ],
                0.02,
            ),
        ] {
            surf(a, [4, 6], Skin::Of(MADDER), |u, v| {
                let p = curve(&path, v);
                let d = (curve(&path, v + 0.02) - curve(&path, v - 0.02)).normalize();
                let right = d.cross(Vec3::NEG_Y).normalize();
                let s = 2.0 * u - 1.0;
                let wide = half * (0.45 + 0.55 * (v * 2.0).min(1.0));
                let fold = 0.0035 * (s * 5.0 + v * 4.0).cos();
                (p + right * (wide * s) + Vec3::Y * fold, 1.05 + 120.0 * fold)
            });
            let end = path[3];
            let d = (path[3] - path[2]).normalize();
            let right = d.cross(Vec3::NEG_Y).normalize();
            surf(
                a,
                [2, 1],
                Skin::dyed(cut::FRINGE, 0.6, 0.42, 0.18),
                |u, v| {
                    (
                        end + right * (half * (2.0 * u - 1.0))
                            + d * (0.028 * v)
                            + Vec3::Y * (0.0015 - 0.004 * v),
                        1.1,
                    )
                },
            );
        }
    });
    // A better one is pinned through the knot.
    clasp(
        art,
        6,
        Vec3::new(-0.04, 0.042, -0.1175),
        Vec3::new(0.0, 0.5, -1.0),
        0.0215,
    );
}

/// A cincture: a friar's rope girdle in two loose coils, knotted, with a
/// tassel at each end.
fn cincture(art: &mut Art) {
    let rope = |a: &mut Art, path: &[Vec3], lengths: usize, pieces: usize| {
        for k in 0..lengths {
            let part: Vec<Vec3> = (0..=pieces)
                .map(|i| curve(path, (k as f32 + i as f32 / pieces as f32) / lengths as f32))
                .collect();
            cord(
                a,
                pieces,
                &part,
                0.0088,
                5,
                Skin::Along(cut::ROPE, Vec3::new(0.72, 0.6, 0.46)),
            );
        }
    };
    // One and a half times round, the second coil askew on the first.
    let coil: Vec<Vec3> = (0..=18)
        .map(|k| {
            let t = k as f32 / 18.0;
            let a = 0.35 + t * 1.62 * TAU;
            let r = 0.122 - 0.026 * t;
            Vec3::new(
                r * a.sin() * 1.04 + 0.012 * t,
                0.0088 + 0.015 * ease(0.45, 0.62, t),
                -r * a.cos() * 0.86 + 0.01 * t,
            )
        })
        .collect();
    let knot = Vec3::new(0.036, 0.014, -0.103);
    art.smooth(80.0, |a| {
        rope(a, &coil, 3, 9);
        rope(
            a,
            &[
                knot,
                Vec3::new(0.05, 0.01, -0.135),
                Vec3::new(0.03, 0.009, -0.165),
                Vec3::new(0.046, 0.009, -0.196),
            ],
            1,
            4,
        );
        rope(
            a,
            &[
                knot,
                Vec3::new(0.012, 0.01, -0.13),
                Vec3::new(-0.026, 0.009, -0.142),
                Vec3::new(-0.044, 0.009, -0.172),
            ],
            1,
            4,
        );
        let hemp = Mat::new(layer::CLOTH, 0.4, 0.3, 0.17);
        // A better one's knot is under a clasp, and a side less round for it.
        let fine = a.fine(Rarity::Rare);
        let sides = if fine { 5 } else { 6 };
        a.ball(knot, Vec3::new(0.017, 0.013, 0.015), sides, 4, hemp);
        // Whipped with bright thread, at four places round the coils.
        for t in [0.115, 0.3, 0.5, 0.82] {
            let (p, d) = (
                curve(&coil, t),
                curve(&coil, t + 0.01) - curve(&coil, t - 0.01),
            );
            let d = d.normalize() * 0.0042;
            thread(a, [6, 1], |u, v| {
                let x = d.cross(Vec3::Y).normalize();
                let y = d.cross(x).normalize();
                let (sin, cos) = (-TAU * u).sin_cos();
                p + d * (2.0 * v - 1.0) + (x * cos + y * sin) * 0.0104
            });
        }
        // Its ends are bound in metal, where a friar's are only knotted.
        let ends = if fine { fitted(a, BRASS) } else { hemp };
        for (end, to) in [
            (
                Vec3::new(0.046, 0.009, -0.196),
                Vec3::new(0.056, 0.008, -0.236),
            ),
            (
                Vec3::new(-0.044, 0.009, -0.172),
                Vec3::new(-0.06, 0.008, -0.208),
            ),
        ] {
            a.ball(end, Vec3::splat(0.0115), 5, 4, ends);
            // The tassel: a bell of loose strands.
            let d = (to - end).normalize();
            let x = d.cross(Vec3::Y).normalize();
            let y = d.cross(x);
            surf(
                a,
                [6, 2],
                Skin::dyed(cut::FRINGE, 0.55, 0.42, 0.24),
                |u, v| {
                    let (sin, cos) = (-TAU * u).sin_cos();
                    let r = lerp(0.007, 0.0165, v);
                    let p = end + (to - end) * v + (x * cos + y * sin) * r;
                    (
                        Vec3::new(p.x, p.y.max(0.0005 + 0.002 * (u - 0.5).abs()), p.z),
                        1.1,
                    )
                },
            );
        }
    });
    let out = Vec3::new(0.0, 1.0, -0.6);
    clasp(art, 6, knot + Vec3::new(0.0, 0.0105, -0.005), out, 0.0195);
}
