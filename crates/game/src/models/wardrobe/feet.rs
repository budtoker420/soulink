//! What is worn on the feet: pairs standing side by side, toes to -Z.

use super::*;

pub(super) fn build(base: Base, art: &mut Art) {
    match base {
        Base::Sabatons => sabatons(art),
        Base::Sollerets => sollerets(art),
        Base::Treads => treads(art),
        Base::Buskins => buskins(art),
        Base::Clogs => clogs(art),
        Base::Slippers => slippers(art),
        Base::Sandals => sandals(art),
        _ => boots(art),
    }
}

pub(super) fn view(base: Base) -> IconView {
    match base {
        // Low things are seen from further over them.
        Base::Slippers | Base::Sandals | Base::Clogs => IconView::new(34.0, 38.0, 0.0),
        Base::Sollerets => IconView::new(42.0, 26.0, 0.0),
        _ => IconView::new(36.0, 22.0, 0.0),
    }
}

/// The shape of a foot in a shoe, from the heel to the toe: how wide and
/// how high it is, evenly spaced between the two.
struct Last<'a> {
    heel: f32,
    toe: f32,
    wide: &'a [f32],
    high: &'a [f32],
    /// How far its middle line has swung out (+X) at the toe.
    bend: f32,
    /// How thick the sole under it is.
    sole: f32,
    /// How far the toe is turned up.
    curl: f32,
}

impl Last<'_> {
    /// The middle of the sole's top at `t` from heel to toe.
    fn middle(&self, t: f32) -> Vec3 {
        Vec3::new(
            self.bend * t * t,
            self.sole + self.curl * ease(0.72, 1.0, t).powi(2),
            lerp(self.heel, self.toe, t),
        )
    }

    /// Half its width at `t`, rounded off at the heel and the toe.
    fn half(&self, t: f32) -> f32 {
        smooth_along(self.wide, t) * self.end(t).max(0.3)
    }

    /// How far it has closed at either end: 1 along its length, 0 at the
    /// very tips.
    fn end(&self, t: f32) -> f32 {
        let near = (t.min(1.0 - t) * 6.5).clamp(0.0, 1.0);
        (1.0 - (1.0 - near).powi(2)).sqrt()
    }

    /// The place `u` over it from its outer side (+X) to its inner, and `t`
    /// from heel to toe, `proud` out from its upper.
    fn place(&self, u: f32, t: f32, proud: f32) -> Vec3 {
        let (sin, cos) = (PI * u).sin_cos();
        let (w, h) = (
            self.half(t) + proud,
            smooth_along(self.high, t) * self.end(t).max(0.12) + proud,
        );
        self.middle(t) + Vec3::new(w * cos, h * sin.max(0.0).powf(0.8), 0.0)
    }

    /// The upper from `t0` to `t1`.
    fn upper(
        &self,
        art: &mut Art,
        cells: [usize; 2],
        (t0, t1): (f32, f32),
        proud: f32,
        skin: Skin,
        shade: impl Fn(f32, f32) -> f32,
    ) {
        surf(art, cells, skin, |u, v| {
            // Closer rows towards the toe, where it rounds over.
            let v = if t1 > 0.99 {
                1.0 - (1.0 - v).powf(1.7)
            } else {
                v
            };
            let t = lerp(t0, t1, v);
            // Darker down where it meets the sole.
            let low = 1.0 - 0.4 * (2.0 * u - 1.0).powi(4);
            (self.place(u, t, proud), low * shade(u, t))
        });
    }

    /// The sole, standing out by `welt` all round, with a heel under it of
    /// the height `heel` (which the whole last must already stand on).
    fn tread(&self, art: &mut Art, pieces: usize, welt: f32, heel: f32, m: Mat) {
        // Round the outline: down the outer side from the heel to the toe
        // and back up the inner.
        let edge = |k: f32| {
            let (t, side) = if k < 0.5 {
                (2.0 * k, 1.0)
            } else {
                (2.0 - 2.0 * k, -1.0)
            };
            let w = self.half(t) + welt * 0.7 + welt * 0.3 * self.end(t);
            let along = if t < 0.5 { welt } else { -welt };
            let ends = (1.0 - self.end(t)) * along;
            self.middle(t) + Vec3::new(side * w, 0.0, ends)
        };
        // Seen from outside, the viewer's right is on round the outline.
        surf(art, [pieces, 1], Skin::Of(m), |u, v| {
            let p = edge(ends_first(u));
            let t = (p.z - self.heel) / (self.toe - self.heel);
            let foot = if t < 0.3 { 0.0 } else { heel } + (p.y - self.sole);
            (Vec3::new(p.x, lerp(p.y, foot, v), p.z), 1.1 - 0.35 * v)
        });
        // Its top, showing as a lip round the upper.
        surf(art, [1, pieces / 2], Skin::Of(m), |u, v| {
            let k = ends_first(0.5 * v);
            let (a, b) = (edge(k), edge(1.0 - k));
            (a.lerp(b, u), 1.25)
        });
    }
}

/// `u` with its steps drawn in towards 0, a half and 1: the heel and the
/// toe of an outline, which turn sharpest.
fn ends_first(u: f32) -> f32 {
    u - 0.055 * (2.0 * TAU * u).sin()
}

/// The value `t` along `values`, eased from one to the next so that what
/// is drawn by it is round.
fn smooth_along(values: &[f32], t: f32) -> f32 {
    let points: Vec<Vec3> = values.iter().map(|&v| Vec3::X * v).collect();
    curve(&points, t).x.max(0.0005)
}

/// The shaft of a boot: a shell from the foot up, open at the top with the
/// dark showing inside. `rings` are listed from the top down.
fn shaft(art: &mut Art, sides: usize, rings: &[Ring], skin: Skin, shade: impl Fn(f32, f32) -> f32) {
    shell(art, sides, rings, ROUND, skin, shade);
    let top = rings[0];
    let inner = [
        [top[0], top[1], top[2], top[3]],
        [top[0] - 0.036, 0.0, 0.0, top[3]],
    ];
    lining(art, sides, &inner, ROUND, Skin::Of(INSIDE));
}

/// A thread of inlay round the shaft of a boot, which has ten sides.
fn thread_round(art: &mut Art, rings: [Ring; 2]) {
    thread(art, [10, 1], |u, v| {
        on_shell(&rings, lerp(ROUND.0, ROUND.1, u), v)
    });
}

/// A pair of sabatons: broad-toed shoes of plate, lame over lame from the
/// toe cap to the ankle, under a flared cuff that guards the shin.
fn sabatons(art: &mut Art) {
    pair(art, 0.066, -0.12, |a| {
        let foot = Last {
            heel: 0.062,
            toe: -0.13,
            wide: &[0.022, 0.034, 0.037, 0.045, 0.051, 0.034],
            high: &[0.05, 0.07, 0.068, 0.05, 0.04, 0.02],
            bend: 0.008,
            sole: 0.012,
            curl: 0.0,
        };
        a.smooth(38.0, |a| {
            // Lames from the ankle forward, each lit along its fore edge.
            for k in 0..4 {
                let t = 0.36 + 0.115 * k as f32;
                foot.upper(a, [6, 1], (t, t + 0.13), 0.0, Skin::Of(PLATE), |_, x| {
                    lerp(0.5, 1.6, (x - t) / 0.13)
                });
            }
            foot.upper(a, [6, 3], (0.81, 1.0), 0.004, Skin::Of(PLATE), |_, t| {
                1.5 - 2.2 * (t - 0.81)
            });
            foot.upper(a, [6, 2], (0.0, 0.38), 0.0, Skin::Of(PLATE), |_, _| 0.8);
            foot.tread(a, 12, 0.004, 0.0, HIDE);
            let cuff: [Ring; 4] = [
                [0.196, 0.055, 0.058, 0.026],
                [0.165, 0.047, 0.05, 0.026],
                [0.1, 0.041, 0.045, 0.025],
                [0.06, 0.049, 0.062, 0.016],
            ];
            shaft(a, 10, &cuff, Skin::Of(PLATE), |a, v| {
                let keel = 1.0 - (a.abs() * 2.6).min(1.0);
                0.85 + 0.3 * v + 0.5 * keel
            });
            let edge = rim(a, Vec3::new(1.5, 1.1, 0.55));
            for (from, to) in [(PI, 0.0), (0.0, -PI)] {
                shell(
                    a,
                    5,
                    &[
                        [0.198, 0.0575, 0.0605, 0.026],
                        [0.18, 0.0535, 0.0565, 0.026],
                    ],
                    (from, to),
                    edge,
                    plain,
                );
            }
            thread_round(
                a,
                [[0.1735, 0.0515, 0.0545, 0.026], [0.168, 0.05, 0.053, 0.026]],
            );
        });
        gem(
            a,
            6,
            Vec3::new(0.0, 0.142, -0.022),
            Vec3::new(0.0, 0.12, -1.0),
            0.0135,
        );
        // The hinge on the inner side is not seen, and pays for the stone.
        let sides: &[f32] = if a.jewelled() { &[1.0] } else { &[1.0, -1.0] };
        for &s in sides {
            stud(
                a,
                Vec3::new(0.0435 * s, 0.09, 0.024),
                Vec3::X * s,
                0.0105,
                BRASS,
            );
        }
    });
}

/// A pair of sollerets: slender shoes of plate drawn out to a long point,
/// their lames fine as a lobster's, with no more than a collar at the
/// ankle.
fn sollerets(art: &mut Art) {
    pair(art, 0.052, -0.08, |a| {
        let foot = Last {
            heel: 0.09,
            toe: -0.18,
            wide: &[0.02, 0.031, 0.033, 0.036, 0.034, 0.02, 0.009, 0.002],
            high: &[0.046, 0.066, 0.062, 0.046, 0.034, 0.02, 0.011, 0.004],
            bend: 0.014,
            sole: 0.007,
            curl: 0.02,
        };
        a.smooth(38.0, |a| {
            for k in 0..6 {
                let t = 0.28 + 0.07 * k as f32;
                foot.upper(a, [6, 1], (t, t + 0.08), 0.0, Skin::Of(POLISHED), |_, x| {
                    lerp(0.45, 1.6, (x - t) / 0.08)
                });
            }
            // The point, keeled.
            surf(a, [6, 3], Skin::Of(POLISHED), |u, v| {
                let t = lerp(0.7, 1.0, v);
                let keel = 0.006 * (1.0 - ((u - 0.5).abs() * 5.0).min(1.0)) * (1.0 - v);
                let mut p = foot.place(u, t, 0.003 * (1.0 - v));
                p.y += keel;
                (p, 1.45 - 0.4 * v - 0.5 * (2.0 * u - 1.0).powi(4))
            });
            foot.upper(a, [6, 2], (0.0, 0.3), 0.0, Skin::Of(POLISHED), |_, _| 0.85);
            // The thin sole of a jewelled pair is cut a little plainer.
            let round = if a.jewelled() { 10 } else { 12 };
            foot.tread(a, round, 0.002, 0.0, DARK_HIDE);
            let collar: [Ring; 3] = [
                [0.118, 0.041, 0.044, 0.046],
                [0.088, 0.034, 0.04, 0.042],
                [0.056, 0.038, 0.05, 0.034],
            ];
            shaft(a, 10, &collar, Skin::Of(POLISHED), |_, v| 1.35 - 0.7 * v);
        });
        a.smooth(80.0, |a| {
            let rim: [Ring; 2] = [
                [0.121, 0.0445, 0.0475, 0.046],
                [0.109, 0.0425, 0.0455, 0.045],
            ];
            let edge = Skin::Of(BRASS).fitted(a);
            shell(a, 10, &rim, ROUND, edge, |_, v| 1.3 - 0.5 * v);
            thread_round(
                a,
                [
                    [0.1045, 0.0405, 0.0455, 0.0442],
                    [0.0995, 0.0392, 0.0445, 0.0438],
                ],
            );
        });
        // The strap over the instep.
        strip(
            a,
            4,
            &[
                foot.place(0.0, 0.4, 0.004),
                foot.place(0.27, 0.4, 0.008),
                foot.place(0.5, 0.4, 0.01),
                foot.place(0.73, 0.4, 0.008),
                foot.place(1.0, 0.4, 0.004),
            ],
            0.0065,
            Vec3::new(0.0, 0.75, -0.65),
            Skin::Of(TAN),
            1.0,
        );
        gem(
            a,
            5,
            foot.place(0.5, 0.4, 0.0105),
            Vec3::new(0.0, 0.8, -0.6),
            0.0125,
        );
    });
}

/// A pair of treads: marching boots of black hide on thick nailed soles,
/// an iron cap over the toes, iron at the heel and mail round the ankle.
fn treads(art: &mut Art) {
    pair(art, 0.068, -0.14, |a| {
        let foot = Last {
            heel: 0.066,
            toe: -0.12,
            wide: &[0.026, 0.037, 0.037, 0.045, 0.048, 0.03],
            high: &[0.054, 0.072, 0.066, 0.052, 0.046, 0.026],
            bend: 0.007,
            sole: 0.027,
            curl: 0.0,
        };
        a.smooth(55.0, |a| {
            foot.upper(a, [6, 4], (0.0, 0.78), 0.0, Skin::Of(HIDE), |_, t| {
                0.95 + 0.12 * (t * 40.0).sin()
            });
            foot.upper(
                a,
                [6, 3],
                (0.72, 1.0),
                0.004,
                Skin::Of(BLACK_IRON),
                |_, t| 2.3 - 3.0 * (t - 0.72),
            );
            foot.tread(a, 12, 0.006, 0.009, DARK_HIDE);
            let leg: [Ring; 4] = [
                [0.152, 0.05, 0.053, 0.026],
                [0.12, 0.045, 0.049, 0.026],
                [0.092, 0.043, 0.049, 0.024],
                [0.066, 0.045, 0.056, 0.02],
            ];
            let rings = mail(0.3, 0.09, 1.0);
            let shade = |_: f32, v: f32| 1.15 - 0.3 * v;
            if a.jewelled() {
                // Three rings do very nearly as well as four, and leave
                // enough over for a stone.
                let leg = [leg[0], [0.108, 0.0438, 0.0488, 0.0252], leg[3]];
                shaft(a, 10, &leg, rings, shade);
            } else {
                shaft(a, 10, &leg, rings, shade);
            }
            thread_round(
                a,
                [
                    [0.1305, 0.0492, 0.0525, 0.026],
                    [0.125, 0.0482, 0.0517, 0.026],
                ],
            );
            let edge = bound(a, Skin::cut(cut::STITCH));
            for (from, to) in [(PI, 0.0), (0.0, -PI)] {
                shell(
                    a,
                    5,
                    &[[0.158, 0.054, 0.057, 0.026], [0.136, 0.0515, 0.0545, 0.026]],
                    (from, to),
                    edge,
                    plain,
                );
            }
        });
        gem(
            a,
            6,
            Vec3::new(0.0, 0.1455, -0.0295),
            Vec3::new(0.0, 0.1, -1.0),
            0.0135,
        );
        let strap = |t: f32| -> [Vec3; 5] {
            [0.03, 0.28, 0.5, 0.72, 0.97].map(|u| foot.place(u, t, 0.0045))
        };
        a.smooth(60.0, |a| {
            strip(
                a,
                4,
                &strap(0.55),
                0.0105,
                Vec3::new(0.0, 0.8, -0.6),
                Skin::Of(TAN),
                0.9,
            );
        });
        buckle(
            a,
            foot.place(0.34, 0.55, 0.0105),
            Vec3::new(0.35, 0.8, -0.45).normalize(),
            Vec3::new(-0.9, 0.35, 0.0),
            0.03,
        );
        // The nails' heads, round the edge of the sole.
        for (t, s) in [(0.9, 1.0), (0.74, 1.0), (0.56, 1.0), (0.74, -1.0)] {
            let w = foot.half(t) + 0.005;
            let p = foot.middle(t) + Vec3::new(s * w, -0.008, 0.0);
            stud(a, p, Vec3::X * s, 0.0055, PLATE);
        }
    });
}

/// A pair of boots: tall tan leather to the calf, creased at the ankle,
/// with turned-down tops, a strap over the instep and a stacked heel.
fn boots(art: &mut Art) {
    pair(art, 0.064, -0.12, |a| {
        let foot = Last {
            heel: 0.064,
            toe: -0.128,
            wide: &[0.024, 0.034, 0.032, 0.041, 0.042, 0.022],
            high: &[0.052, 0.074, 0.066, 0.045, 0.036, 0.018],
            bend: 0.009,
            sole: 0.021,
            curl: 0.004,
        };
        a.smooth(62.0, |a| {
            foot.upper(a, [6, 7], (0.0, 1.0), 0.0, Skin::Of(TAN), |_, t| {
                // Creases where the toes bend, and scuffs on the cap.
                0.95 + 0.25 * (t * 44.0).sin() * ease(0.45, 0.55, t) * (1.0 - ease(0.66, 0.75, t))
                    - 0.3 * ease(0.8, 1.0, t)
            });
            foot.tread(a, 12, 0.004, 0.011, DARK_HIDE);
            let leg: [Ring; 5] = [
                [0.224, 0.05, 0.054, 0.026],
                [0.165, 0.047, 0.051, 0.026],
                [0.124, 0.037, 0.041, 0.028],
                [0.106, 0.041, 0.046, 0.026],
                [0.066, 0.038, 0.05, 0.02],
            ];
            let shade = |a: f32, v: f32| {
                let slack = 1.0 + 0.25 * (v * 6.0 * PI).cos() * ease(0.35, 0.6, v);
                slack * (1.05 - 0.12 * (a * 2.0).cos())
            };
            if a.fine(Rarity::Rare) {
                // What is hidden by the tops is left out, and leaves enough
                // over for a clasp on them.
                let leg = [[0.19, 0.0484, 0.0523, 0.026], leg[2], leg[3], leg[4]];
                shell(a, 10, &leg, ROUND, Skin::Of(TAN), |a, v| {
                    shade(a, [0.0, 0.5, 0.75, 1.0][(v * 3.0).round() as usize])
                });
                let inner = [[0.224, 0.05, 0.054, 0.026], [0.188, 0.0, 0.0, 0.026]];
                lining(a, 10, &inner, ROUND, Skin::Of(INSIDE));
            } else {
                shaft(a, 10, &leg, Skin::Of(TAN), shade);
            }
            // The tops, turned down, longer behind.
            let top = |u: f32, v: f32, proud: f32| {
                let ang = lerp(PI, -PI, u);
                let long = 0.044 + 0.012 * (0.5 - 0.5 * ang.cos());
                let r = 0.0535 + 0.006 * v + proud;
                Vec3::new(
                    r * ang.sin(),
                    0.225 - long * v,
                    0.026 - (r + 0.004) * ang.cos(),
                )
            };
            surf(a, [10, 1], Skin::Of(HIDE), |u, v| {
                (top(u, v, 0.0), 1.6 - 0.45 * v)
            });
            thread(a, [10, 1], |u, v| top(u, lerp(0.8, 0.92, v), 0.0016));
        });
        clasp(
            a,
            6,
            Vec3::new(0.0, 0.205, -0.0345),
            Vec3::new(0.0, 0.1, -1.0),
            0.019,
        );
        a.smooth(60.0, |a| {
            let line = [0.03, 0.28, 0.5, 0.72, 0.97].map(|u| foot.place(u, 0.42, 0.0045));
            strip(
                a,
                4,
                &line,
                0.0095,
                Vec3::new(0.0, 0.7, -0.7),
                Skin::Of(DARK_HIDE),
                1.5,
            );
        });
        buckle(
            a,
            foot.place(0.36, 0.42, 0.0105),
            Vec3::new(0.32, 0.72, -0.62).normalize(),
            Vec3::new(-0.92, 0.3, 0.0),
            0.03,
        );
    });
}

/// A pair of buskins: soft red boots open at the toe, laced all the way up
/// the front, a cat's-skin fringe at their tops.
fn buskins(art: &mut Art) {
    pair(art, 0.064, -0.14, |a| {
        let foot = Last {
            heel: 0.062,
            toe: -0.118,
            wide: &[0.024, 0.034, 0.032, 0.04, 0.043, 0.036],
            high: &[0.05, 0.072, 0.066, 0.046, 0.034, 0.02],
            bend: 0.007,
            sole: 0.01,
            curl: 0.0,
        };
        a.smooth(62.0, |a| {
            foot.upper(a, [6, 5], (0.0, 0.74), 0.0, Skin::Of(RED_HIDE), |_, t| {
                1.1 - 0.2 * t
            });
            // The open toe: a dark mouth, with the insole running on.
            surf(a, [6, 1], Skin::Of(INSIDE), |u, v| {
                let p = foot.place(u, 0.74, -0.001);
                let c = foot.middle(0.7) + Vec3::Y * 0.002;
                (p.lerp(c, v), 1.2)
            });
            foot.tread(a, 12, 0.003, 0.0, TAN);
            let leg: [Ring; 5] = [
                [0.21, 0.049, 0.052, 0.024],
                [0.16, 0.047, 0.05, 0.024],
                [0.112, 0.037, 0.041, 0.026],
                [0.088, 0.036, 0.042, 0.024],
                [0.064, 0.038, 0.05, 0.02],
            ];
            let shade = |a: f32, _: f32| 1.1 - 0.15 * (a * 2.0).cos();
            if a.fine(Rarity::Rare) {
                // What is under the fur is left out, for a clasp.
                let leg = [[0.18, 0.0474, 0.0504, 0.024], leg[2], leg[3], leg[4]];
                shell(a, 10, &leg, ROUND, Skin::Of(RED_HIDE), shade);
                let inner = [[0.21, 0.049, 0.052, 0.024], [0.174, 0.0, 0.0, 0.024]];
                lining(a, 10, &inner, ROUND, Skin::Of(INSIDE));
            } else {
                shaft(a, 10, &leg, Skin::Of(RED_HIDE), shade);
            }
            thread_round(
                a,
                [
                    [0.149, 0.0462, 0.0502, 0.0247],
                    [0.1435, 0.0454, 0.0494, 0.0249],
                ],
            );
            // The fur, in three lengths round the top.
            for k in 0..3 {
                let at = |k: usize| PI - TAU * k as f32 / 3.0;
                shell(
                    a,
                    3,
                    &[
                        [0.216, 0.049, 0.052, 0.024],
                        [0.202, 0.06, 0.063, 0.024],
                        [0.176, 0.057, 0.06, 0.024],
                    ],
                    (at(k), at(k + 1)),
                    Skin::dyed(cut::FUR, 0.8, 0.72, 0.62),
                    |_, v| 1.25 - 0.4 * v,
                );
            }
            // Laced from the top down over the instep.
            let line = [
                Vec3::new(0.0, 0.178, -0.0285),
                Vec3::new(0.0, 0.14, -0.024),
                Vec3::new(0.0, 0.106, -0.025),
                foot.place(0.5, 0.42, 0.012),
                foot.place(0.5, 0.56, 0.0045),
                foot.place(0.5, 0.7, 0.003),
            ];
            surf(
                a,
                [2, 5],
                Skin::dyed(cut::LACING, 1.6, 1.05, 0.8),
                |u, v| {
                    let p = curve(&line, v);
                    let s = 1.0 - 2.0 * u;
                    (p + Vec3::new(0.0155 * s, 0.0, 0.005 * s * s), 1.0)
                },
            );
        });
        // Over the head of the lacing, under the fur.
        clasp(
            a,
            6,
            Vec3::new(0.0, 0.17, -0.0345),
            Vec3::new(0.0, 0.1, -1.0),
            0.019,
        );
    });
}

/// A pair of clogs: each hollowed from one block of pale wood, blunt and
/// high at the toe, a hide strap nailed over the instep.
fn clogs(art: &mut Art) {
    pair(art, 0.06, -0.12, |a| {
        let wood = Mat::new(layer::WOOD, 1.25, 0.98, 0.7);
        let foot = Last {
            heel: 0.086,
            toe: -0.116,
            wide: &[0.03, 0.042, 0.04, 0.047, 0.05, 0.038, 0.012],
            high: &[0.03, 0.036, 0.036, 0.05, 0.052, 0.046, 0.014],
            bend: 0.008,
            sole: 0.026,
            curl: 0.024,
        };
        a.with_grain(Vec3::Z, |a| {
            a.smooth(55.0, |a| {
                foot.upper(a, [10, 6], (0.46, 1.0), 0.0, Skin::Of(wood), |u, t| {
                    1.25 - 0.35 * ease(0.8, 1.0, t) - 0.1 * (u * 7.0).sin()
                });
                // The walls round the heel, outside, over the edge and
                // down into the hollow for the foot.
                let fore = foot.middle(0.44).z;
                let wall = |k: f32, r: f32, y: f32| {
                    let (sin, cos) = (PI * k).sin_cos();
                    Vec3::new(
                        0.0415 * r * cos,
                        y,
                        fore + (foot.heel + 0.004 - fore) * sin * r,
                    )
                };
                let top = foot.sole + 0.037;
                surf(a, [8, 2], Skin::Of(wood), |u, v| {
                    let y = [top, foot.sole + 0.016, 0.0][(v * 2.0).round() as usize];
                    (wall(1.0 - u, 1.0, y), 1.1 - 0.35 * v)
                });
                surf(a, [8, 1], Skin::Of(wood), |u, v| {
                    (wall(1.0 - u, lerp(0.82, 1.0, v), top), 1.6)
                });
                surf(a, [8, 1], Skin::Of(wood), |u, v| {
                    (
                        wall(u, lerp(0.82, 0.74, v), lerp(top, foot.sole + 0.004, v)),
                        0.6 - 0.35 * v,
                    )
                });
                // Below the toe: the block's own foot, cut in under it.
                surf(a, [10, 1], Skin::Of(wood), |u, v| {
                    let k = if u < 0.5 { 2.0 * u } else { 2.0 - 2.0 * u };
                    let t = lerp(0.44, 1.0, 1.0 - (1.0 - k).powf(1.7));
                    let side = if u < 0.5 { 1.0 } else { -1.0 };
                    let p = foot.middle(t);
                    let w = foot.half(t);
                    let low = 0.62 * (p.y - foot.sole);
                    let inner = lerp(w, w * 0.9, v);
                    let back = 0.02 * v * ease(0.6, 1.0, t);
                    (
                        Vec3::new(p.x + side * inner, lerp(p.y, low, v), p.z + back),
                        0.95 - 0.45 * v,
                    )
                });
            });
        });
        up_quad(
            a,
            [
                Vec3::new(0.036, 0.03, -0.016),
                Vec3::new(-0.036, 0.03, -0.016),
                Vec3::new(-0.028, 0.03, 0.074),
                Vec3::new(0.028, 0.03, 0.074),
            ],
            Mat::new(layer::WOOD, 0.5, 0.4, 0.3),
        );
        // The mouth's edge under the instep, dark inside.
        surf(a, [8, 1], Skin::Of(INSIDE), |u, v| {
            let p = foot.place(1.0 - u, 0.46, -0.002);
            (Vec3::new(p.x, lerp(p.y, 0.03, v), p.z), 1.0)
        });
        a.smooth(60.0, |a| {
            let line = [0.0, 0.26, 0.5, 0.74, 1.0].map(|u| foot.place(u, 0.52, 0.004));
            strip(
                a,
                4,
                &line,
                0.013,
                Vec3::new(0.0, 0.9, 0.3),
                Skin::along(cut::STITCH),
                1.5,
            );
        });
        for u in [0.03, 0.97] {
            let s = if u < 0.5 { 1.0 } else { -1.0 };
            stud(a, foot.place(u, 0.52, 0.006), Vec3::X * s, 0.0075, PLATE);
        }
        let out = Vec3::new(0.0, 1.0, -0.15);
        clasp(a, 5, foot.place(0.5, 0.52, 0.0045), out, 0.0195);
        // Let into the wood across the toe.
        thread(a, [10, 1], |u, v| {
            foot.place(u, lerp(0.7, 0.727, v), 0.0025)
        });
    });
}

/// A pair of slippers: soft plum cloth on a thin sole, cut low, worked in
/// gold round the opening, their toes drawn up into a curl.
fn slippers(art: &mut Art) {
    pair(art, 0.052, -0.14, |a| {
        let foot = Last {
            heel: 0.082,
            toe: -0.112,
            wide: &[0.022, 0.033, 0.033, 0.038, 0.038, 0.026, 0.008],
            high: &[0.03, 0.034, 0.034, 0.04, 0.034, 0.022, 0.008],
            bend: 0.007,
            sole: 0.006,
            curl: 0.03,
        };
        a.smooth(66.0, |a| {
            foot.upper(a, [8, 6], (0.42, 1.0), 0.0, Skin::Of(PLUM), |u, t| {
                1.4 + 0.25 * (u * 4.0 * PI).cos() * ease(0.7, 0.95, t)
            });
            // The low back, round the heel.
            let wall = |k: f32, r: f32, y: f32| {
                let ang = PI * k;
                let z = foot.middle(0.43).z;
                Vec3::new(
                    0.033 * r * ang.cos(),
                    y,
                    z + (foot.heel - z) * ang.sin() * r,
                )
            };
            let top = 0.042;
            // A better pair's back is cut in one, which leaves enough over
            // for a clasp on the vamp.
            let rows = if a.fine(Rarity::Rare) { 1 } else { 2 };
            surf(a, [8, rows], Skin::Of(PLUM), |u, v| {
                (
                    wall(1.0 - u, 1.0 + 0.06 * (PI * v).sin(), lerp(top, 0.004, v)),
                    1.3 - 0.4 * v,
                )
            });
            surf(a, [8, 1], Skin::Of(MADDER), |u, v| {
                (
                    wall(u, lerp(0.98, 0.9, v), lerp(top, 0.008, v)),
                    0.7 - 0.3 * v,
                )
            });
            surf(a, [8, 1], Skin::dyed(cut::HEM, 1.4, 1.3, 1.2), |u, v| {
                (wall(1.0 - u, 1.045, lerp(top + 0.003, top - 0.013, v)), 1.0)
            });
            // Gold work across the vamp.
            surf(a, [8, 1], Skin::dyed(cut::HEM, 1.4, 1.3, 1.2), |u, v| {
                (foot.place(1.0 - u, lerp(0.41, 0.52, v), 0.0025), 1.0)
            });
            thread(a, [8, 1], |u, v| {
                foot.place(1.0 - u, lerp(0.56, 0.535, v), 0.0025)
            });
            surf(a, [8, 1], Skin::Of(INSIDE), |u, v| {
                let p = foot.place(1.0 - u, 0.415, 0.0);
                (Vec3::new(p.x, lerp(p.y, 0.008, v), p.z), 1.0)
            });
            foot.tread(a, 12, 0.0025, 0.0, HIDE);
        });
        up_quad(
            a,
            [
                Vec3::new(0.03, 0.0085, 0.002),
                Vec3::new(-0.03, 0.0085, 0.002),
                Vec3::new(-0.022, 0.0085, 0.074),
                Vec3::new(0.022, 0.0085, 0.074),
            ],
            Mat::new(layer::CLOTH, 0.24, 0.075, 0.05),
        );
        // The curl's end, a tuft of gold thread.
        let tip = foot.middle(1.0) + Vec3::new(0.0, 0.006, 0.004);
        let gold = fitted(a, GOLD);
        a.ball(tip, Vec3::splat(0.0095), 5, 3, gold);
        clasp(
            a,
            6,
            foot.place(0.5, 0.625, 0.0015),
            Vec3::new(0.0, 1.0, -0.35),
            0.016,
        );
    });
}

/// A pair of sandals: a thick stitched sole and nothing over it but
/// straps, two across the toes, one up between them, one round the ankle.
fn sandals(art: &mut Art) {
    pair(art, 0.056, -0.13, |a| {
        let foot = Last {
            heel: 0.088,
            toe: -0.112,
            wide: &[0.028, 0.035, 0.032, 0.041, 0.046, 0.032],
            high: &[0.03, 0.05, 0.056, 0.046, 0.034, 0.02],
            bend: 0.006,
            sole: 0.017,
            curl: 0.0,
        };
        a.smooth(45.0, |a| foot.tread(a, 14, 0.004, 0.0, TAN));
        // The print of a foot, worn dark into it.
        a.smooth(80.0, |a| {
            surf(
                a,
                [2, 6],
                Skin::Of(Mat::new(layer::LEATHER, 0.62, 0.48, 0.36)),
                |u, v| {
                    let t = lerp(0.07, 0.9, v);
                    let w = smooth_along(foot.wide, t) * 0.78 * (1.0 - (2.0 * v - 1.0).powi(8));
                    (
                        foot.middle(t) + Vec3::new(w * (1.0 - 2.0 * u), 0.0012, 0.0),
                        1.0,
                    )
                },
            );
        });
        let strap = |a: &mut Art, line: &[Vec3], half: f32, face: Vec3, m: Mat| {
            let over = |u: f32, v: f32| {
                let p = curve(line, v);
                let d = (curve(line, v + 0.02) - curve(line, v - 0.02)).normalize();
                (
                    p + d.cross(face).normalize() * (half * (1.0 - 2.0 * u)),
                    1.25,
                )
            };
            surf_both(a, [1, 6], Skin::Of(m), Skin::Of(DARK_HIDE), over);
        };
        let arc = |t: f32| -> Vec<Vec3> {
            (0..=6)
                .map(|k| foot.place(k as f32 / 6.0, t, 0.002))
                .collect()
        };
        a.smooth(70.0, |a| {
            strap(a, &arc(0.76), 0.0115, Vec3::new(0.0, 0.94, -0.3), HIDE);
            strap(a, &arc(0.54), 0.0105, Vec3::new(0.0, 0.9, -0.4), HIDE);
            // Up from between the toes to the ankle.
            strap(
                a,
                &[
                    foot.middle(0.88) + Vec3::Y * 0.002,
                    foot.place(0.5, 0.76, 0.005),
                    foot.place(0.5, 0.54, 0.005),
                    foot.place(0.5, 0.36, 0.006) + Vec3::Y * 0.006,
                ],
                0.0075,
                Vec3::Y,
                HIDE,
            );
            // Round the ankle, standing by its own stiffness.
            let ankle = |u: f32, v: f32| {
                let ang = lerp(PI, -PI, u);
                (
                    Vec3::new(
                        0.033 * ang.sin(),
                        lerp(0.088, 0.07, v) - 0.006 * ang.cos(),
                        0.05 - 0.034 * ang.cos(),
                    ),
                    1.2,
                )
            };
            surf_both(a, [12, 1], Skin::Of(HIDE), Skin::Of(DARK_HIDE), ankle);
            thread(a, [12, 1], |u, v| {
                let ang = lerp(PI, -PI, u);
                let out = Vec3::new(ang.sin(), 0.0, -ang.cos());
                ankle(u, lerp(0.32, 0.62, v)).0 + out * 0.0014
            });
            for s in [1.0, -1.0] {
                strap(
                    a,
                    &[
                        Vec3::new(0.034 * s, 0.076, 0.05),
                        Vec3::new(0.037 * s, 0.045, 0.054),
                        Vec3::new(0.034 * s, 0.014, 0.054),
                    ],
                    0.008,
                    Vec3::X * s,
                    HIDE,
                );
            }
        });
        buckle(a, Vec3::new(0.0335, 0.079, 0.05), Vec3::X, Vec3::Z, 0.024);
        // Where the straps cross over the foot.
        clasp(
            a,
            5,
            foot.place(0.5, 0.54, 0.0065),
            Vec3::new(0.0, 0.95, -0.35),
            0.0185,
        );
    });
}
