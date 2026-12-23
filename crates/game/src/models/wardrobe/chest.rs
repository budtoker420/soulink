//! What is worn on the body, laid out on its back with its arms at its
//! sides. Modelled standing, a man's own height below the neck shortened a
//! little so that a long robe still fits where it lies.

use super::*;

pub(super) fn build(base: Base, art: &mut Art) {
    laid(art, |a| match base {
        Base::Breastplate => breastplate(a),
        Base::Hauberk => hauberk(a),
        Base::Haubergeon => haubergeon(a),
        Base::Brigandine => brigandine(a),
        Base::Gambeson => gambeson(a),
        Base::Vestment => vestment(a),
        Base::Jerkin => jerkin(a),
        Base::Doublet => doublet(a),
        Base::Robe => robe(a),
        Base::Habit => habit(a),
        _ => cuirass(a),
    });
}

/// The front of a garment for the body: what every coat, shirt and robe is
/// cut from.
struct Coat<'a> {
    /// The neck: half its width, how high its sides are, and how far below
    /// them its front is cut.
    neck: (f32, f32, f32),
    /// The point of the shoulder, (x, y).
    tip: (f32, f32),
    /// Down the sides from there: (y, half the width, how thick it lies).
    sides: &'a [(f32, f32, f32)],
    /// Where its hem is, in the middle and at the sides.
    hem: (f32, f32),
}

impl Coat<'_> {
    /// The place at `u` across it (0 on the viewer's left) and `v` down it,
    /// standing `proud` of the cloth.
    fn place(&self, u: f32, v: f32, proud: f32) -> Vec3 {
        let s = 1.0 - 2.0 * u;
        let a = s.abs();
        let (half, high, dip) = self.neck;
        let n = half / self.tip.0;
        let top = if a < n {
            high - dip * (1.0 - (a / n).powi(2))
        } else {
            lerp(high, self.tip.1, (a - n) / (1.0 - n))
        };
        let y = lerp(top, lerp(self.hem.0, self.hem.1, a * a), v);
        self.at_height(s, y, proud)
    }

    /// The place `s` across it (1 at the viewer's left edge, -1 at the
    /// right) at the height `y`.
    fn at_height(&self, s: f32, y: f32, proud: f32) -> Vec3 {
        let half: Vec<(f32, f32)> = self.sides.iter().map(|&(y, w, _)| (y, w)).collect();
        let thick: Vec<(f32, f32)> = self.sides.iter().map(|&(y, _, d)| (y, d)).collect();
        let (w, d) = (at(&half, y), at(&thick, y));
        let round = (1.0 - s.abs().min(1.0).powf(2.4)).powf(0.55);
        Vec3::new(s * w, y, -(d * round + proud))
    }

    /// The whole front. `fold` gives how far the stuff is lifted at (`s`,
    /// `y`), and it is shaded for that and for turning under at the sides.
    fn front(&self, art: &mut Art, cells: [usize; 2], skin: Skin, fold: impl Fn(f32, f32) -> f32) {
        self.front_by(art, cells, |_| skin, fold);
    }

    /// [`Coat::front`], each row of it in what `skin` gives.
    fn front_by(
        &self,
        art: &mut Art,
        cells: [usize; 2],
        skin: impl Fn(usize) -> Skin,
        fold: impl Fn(f32, f32) -> f32,
    ) {
        surf_by(art, cells, skin, |u, v| {
            let p = self.place(u, v, 0.0);
            let s = 1.0 - 2.0 * u;
            let lift = fold(s, p.y);
            let shade = (1.0 - 0.45 * s.powi(6)) * (1.0 + 50.0 * lift).clamp(0.4, 1.5);
            (p - Vec3::Z * lift, shade)
        });
    }

    /// A strip up and down it from the height `y0` to `y1`, `half` wide
    /// about the line `s`, as a share of the width there.
    fn upright(
        &self,
        art: &mut Art,
        pieces: usize,
        (y0, y1): (f32, f32),
        (s, half): (f32, f32),
        proud: f32,
        skin: Skin,
    ) {
        surf(art, [2, pieces], skin, |u, v| {
            let y = lerp(y0, y1, v);
            let p = self.at_height(s, y, proud);
            // Of one width all the way, however wide the cloth is.
            (p + Vec3::X * (half * (1.0 - 2.0 * u)), 1.0)
        });
    }

    /// A band right across it from the height `y0` down to `y1`.
    fn girdled(&self, art: &mut Art, sides: usize, (y0, y1): (f32, f32), proud: f32, skin: Skin) {
        surf(art, [sides, 1], skin, |u, v| {
            let s = 1.0 - 2.0 * u;
            let p = self.at_height(s, lerp(y0, y1, v), proud);
            (p * Vec3::new(1.02, 1.0, 1.0), 1.0 - 0.35 * s.powi(4))
        });
    }

    /// The inside of its back, seen in the neck.
    fn nape(&self, art: &mut Art, skin: Skin) {
        let (half, high, dip) = self.neck;
        surf(art, [6, 1], skin, |u, v| {
            let s = 1.0 - 2.0 * u;
            let top = high - 0.012 * (1.0 - s * s);
            let foot = high - (dip + 0.012) * (1.0 - s * s);
            (
                Vec3::new(s * half, lerp(top, foot, v), -0.012 + 0.008 * v),
                1.5 - 0.9 * v,
            )
        });
    }

    /// A thread of inlay right across it from `v0` to `v1` of the way
    /// down, `proud` of the cloth and of its folds, in as many `cells` as
    /// the cloth is.
    fn threaded(
        &self,
        art: &mut Art,
        cells: usize,
        (v0, v1): (f32, f32),
        proud: f32,
        fold: impl Fn(f32, f32) -> f32,
    ) {
        thread(art, [cells, 1], |u, v| {
            let p = self.place(u, lerp(v0, v1, v), proud);
            p - Vec3::Z * fold(1.0 - 2.0 * u, p.y)
        });
    }

    /// A round edge along the neck, in front and behind.
    fn collar(&self, art: &mut Art, r: f32, skin: Skin) {
        let (half, high, dip) = self.neck;
        let d = self.at_height(half / self.tip.0, high, 0.0).z;
        let ring: Vec<Vec3> = (0..=10)
            .map(|k| {
                let a = TAU * k as f32 / 10.0;
                let (sin, cos) = a.sin_cos();
                if cos > 0.0 {
                    let y = high - dip * cos.powf(0.9);
                    let s = half * sin / self.tip.0;
                    let mut p = self.at_height(s, y, 0.0);
                    p.x = half * sin;
                    p
                } else {
                    Vec3::new(half * sin, high + 0.012 * cos, d * (1.0 + 0.4 * cos))
                }
            })
            .collect();
        cord(art, 10, &ring, r, 3, skin);
    }
}

/// Folds falling from the waist at `waist` to the hem, deeper as they go:
/// `count` of them across, lifting the cloth by up to `deep`.
fn skirts(waist: f32, foot: f32, count: f32, deep: f32) -> impl Fn(f32, f32) -> f32 {
    move |s, y| deep * (s * count * PI).cos() * ease(waist, foot, y) + 0.0006 * (y * 70.0).sin()
}

// ---------------------------------------------------------------------------
// Plate.

/// A cuirass: a globed breastplate, keeled and etched, its rims turned and
/// brassed, over the edge of its backplate; straps at the shoulders and
/// three hoops of fauld below the waist.
fn cuirass(art: &mut Art) {
    let coat = Coat {
        neck: (0.058, 0.176, 0.034),
        tip: (0.116, 0.158),
        sides: &[
            (0.158, 0.116, 0.034),
            (0.112, 0.1, 0.07),
            (0.066, 0.128, 0.09),
            (0.0, 0.134, 0.1),
            (-0.06, 0.112, 0.08),
        ],
        hem: (-0.062, -0.052),
    };
    art.smooth(50.0, |a| {
        coat.front(a, [14, 8], Skin::dyed(cut::BREAST, 0.6, 0.6, 0.64), flat);
        coat.nape(a, Skin::Of(PLATE_DARK));
        coat.collar(a, 0.0065, Skin::Of(BRASS));
        // The arm holes' turned edges.
        a.mirrored(|a| {
            let edge: Vec<Vec3> = [0.156, 0.134, 0.112, 0.088, 0.066, 0.05]
                .iter()
                .map(|&y| coat.at_height(0.985, y, 0.004))
                .collect();
            cord(a, 5, &edge, 0.0055, 3, Skin::Of(BRASS));
        });
    });
    art.smooth(35.0, |a| {
        for k in 0..3 {
            let k = k as f32;
            let (y0, w, d) = (-0.05 - 0.032 * k, 0.113 + 0.016 * k, 0.081 + 0.004 * k);
            surf(a, [8, 2], Skin::Of(PLATE), |u, v| {
                let s = 1.0 - 2.0 * u;
                let round = (1.0 - s.abs().powf(2.4)).powf(0.55);
                let (w, d) = (w + 0.017 * v, d + 0.008 * v);
                let y = y0 - 0.038 * v - 0.014 * (1.0 - s * s) * (k + v) / 3.0;
                let shade = [0.45, 0.95, 1.6][(v * 2.0).round() as usize];
                (
                    Vec3::new(s * w, y, -d * round),
                    shade * (1.0 - 0.4 * s.powi(6)),
                )
            });
        }
    });
    // Under the neck, clear of its turned edge, and the stone below that on
    // the keel.
    thread(art, [8, 1], |u, v| {
        coat.place(lerp(3.0, 11.0, u) / 14.0, lerp(0.071, 0.1, v), 0.004)
    });
    gem(
        art,
        6,
        coat.at_height(0.0, 0.086, 0.0015),
        Vec3::new(0.0, 0.15, -1.0),
        0.0165,
    );
    // Straps over the shoulders, buckled in front.
    art.mirrored(|a| {
        strip(
            a,
            3,
            &[
                Vec3::new(0.088, 0.182, -0.018),
                Vec3::new(0.086, 0.162, -0.044),
                coat.at_height(0.78, 0.118, 0.007),
            ],
            0.013,
            Vec3::NEG_Z,
            Skin::Of(TAN),
            1.0,
        );
        buckle(
            a,
            coat.at_height(0.76, 0.124, 0.005),
            Vec3::NEG_Z,
            Vec3::NEG_Y,
            0.034,
        );
    });
}

/// A breastplate alone: a black iron plate for the front of a body, drawn
/// to a hard ridge, its loose straps lying out round it.
fn breastplate(art: &mut Art) {
    let coat = Coat {
        neck: (0.066, 0.14, 0.03),
        tip: (0.104, 0.146),
        sides: &[
            (0.146, 0.104, 0.03),
            (0.1, 0.096, 0.062),
            (0.046, 0.126, 0.08),
            (-0.03, 0.128, 0.084),
            (-0.096, 0.098, 0.06),
        ],
        hem: (-0.108, -0.092),
    };
    art.smooth(48.0, |a| {
        surf(a, [14, 8], Skin::Of(BLACK_IRON), |u, v| {
            let mut p = coat.place(u, v, 0.0);
            let s = 1.0 - 2.0 * u;
            // Drawn out to an edge down the middle, lit along it.
            let ridge = (1.0 - s.abs() * 1.6).max(0.0);
            p.z -= 0.03 * ridge;
            (p, 1.9 + 1.5 * ridge.powi(4) - 0.7 * s.powi(4) - 0.5 * v)
        });
    });
    let turned = |a: &mut Art, points: &[Vec3], n: usize| {
        cord(a, n, points, 0.007, 4, Skin::Of(PLATE));
    };
    art.smooth(80.0, |a| {
        let across = |v: f32, n: usize| -> Vec<Vec3> {
            (0..=n)
                .map(|k| {
                    let u = lerp(0.18, 0.82, k as f32 / n as f32);
                    let ridge = (1.0 - (1.0 - 2.0 * u).abs() * 1.6).max(0.0);
                    coat.place(u, v, 0.03 * ridge + 0.003)
                })
                .collect()
        };
        turned(a, &across(0.0, 8), 8);
        a.mirrored(|a| {
            let edge: Vec<Vec3> = [0.146, 0.122, 0.1, 0.072, 0.046]
                .iter()
                .map(|&y| coat.at_height(0.985, y, 0.004))
                .collect();
            turned(a, &edge, 6);
        });
    });
    // The flange at the waist.
    art.smooth(40.0, |a| {
        let flange = rim(a, Vec3::ONE);
        surf(a, [12, 1], flange, |u, v| {
            let s = 1.0 - 2.0 * u;
            let p = coat.place(u, 0.97, 0.0);
            let ridge = (1.0 - s.abs() * 1.6).max(0.0);
            (
                p + Vec3::new(s * 0.022, -0.026, 0.0) * v - Vec3::Z * (0.03 * ridge + 0.012 * v),
                1.3,
            )
        });
    });
    // The stone sits on the ridge, and the thread runs down the edge of it.
    gem(
        art,
        6,
        coat.at_height(0.0, 0.062, 0.028),
        Vec3::new(0.0, 0.1, -1.0),
        0.0165,
    );
    thread(art, [1, 6], |u, v| {
        let y = lerp(0.034, -0.082, v);
        coat.at_height(0.0, y, 0.0315) + Vec3::X * (0.0036 * (1.0 - 2.0 * u))
    });
    // Its straps: two up from the shoulders, two out from the waist.
    art.mirrored(|a| {
        let shoulder = [
            coat.at_height(0.84, 0.124, 0.006),
            Vec3::new(0.09, 0.16, -0.03),
            Vec3::new(0.104, 0.192, -0.008),
            Vec3::new(0.128, 0.218, -0.003),
        ];
        strip(
            a,
            5,
            &shoulder,
            0.012,
            Vec3::NEG_Z,
            Skin::along(cut::STITCH),
            1.5,
        );
        buckle(
            a,
            coat.at_height(0.84, 0.112, 0.003),
            Vec3::NEG_Z,
            Vec3::NEG_Y,
            0.034,
        );
        let waist = [
            coat.at_height(0.93, -0.05, 0.004),
            Vec3::new(0.146, -0.052, -0.012),
            Vec3::new(0.174, -0.07, -0.004),
            Vec3::new(0.19, -0.11, -0.003),
        ];
        strip(
            a,
            5,
            &waist,
            0.011,
            Vec3::NEG_Z,
            Skin::along(cut::STITCH),
            1.5,
        );
        stud(
            a,
            coat.at_height(0.84, -0.049, 0.006),
            Vec3::NEG_Z,
            0.0075,
            BRASS,
        );
    });
}

// ---------------------------------------------------------------------------
// Mail, and what is as stout as mail.

/// A mail shirt's sleeve, its mouth dark, hanging out from the shoulder.
fn mail_sleeve(art: &mut Art, sleeve: &Tube<'_>, rows: usize, length: f32) {
    art.smooth(60.0, |a| {
        let rings = mail(0.13, length, 1.0);
        let hem = gilded(a, rings);
        surf_by(
            a,
            [6, rows],
            |i| if i + 1 == rows { hem } else { rings },
            |u, t| {
                let lift = 0.004 * (t * 9.0 + u * 2.0).sin() * t;
                (sleeve.place(u, t, lift), sleeve.shade(u, lift))
            },
        );
    });
    sleeve.mouth(art, 5);
}

/// A hauberk: a long shirt of mail to the knee with wide sleeves to the
/// elbow, slit at the neck and split up the front of its skirts to ride.
fn hauberk(art: &mut Art) {
    let coat = Coat {
        neck: (0.046, 0.214, 0.03),
        tip: (0.112, 0.19),
        sides: &[
            (0.19, 0.112, 0.036),
            (0.12, 0.106, 0.054),
            (0.02, 0.1, 0.056),
            (-0.1, 0.126, 0.054),
            (-0.21, 0.15, 0.044),
        ],
        hem: (-0.2, -0.214),
    };
    art.smooth(62.0, |a| {
        let rings = mail(0.3, 0.42, 1.0);
        let hem = gilded(a, rings);
        let folds = skirts(0.04, -0.2, 5.0, 0.008);
        coat.front_by(a, [16, 8], |i| if i == 7 { hem } else { rings }, &folds);
        coat.threaded(a, 16, (0.845, 0.863), 0.0035, &folds);
        coat.nape(a, Skin::Of(INSIDE));
        coat.collar(a, 0.0065, Skin::Of(TAN));
    });
    slit(art, &coat, (-0.03, -0.206), 0.02);
    slit(art, &coat, (0.19, 0.13), 0.008);
    clasp(
        art,
        6,
        coat.at_height(0.0, 0.128, 0.0075),
        Vec3::new(0.0, 0.1, -1.0),
        0.0265,
    );
    art.mirrored(|a| {
        let sleeve = Tube {
            path: &[
                Vec3::new(0.082, 0.178, 0.0),
                Vec3::new(0.128, 0.13, 0.0),
                Vec3::new(0.162, 0.07, 0.0),
                Vec3::new(0.184, 0.012, 0.0),
            ],
            wide: &[0.038, 0.042, 0.043, 0.048],
            thick: &[0.034, 0.042, 0.038, 0.034],
        };
        mail_sleeve(a, &sleeve, 5, 0.2);
    });
}

/// A dark split in a coat's front from the height `y0` to `y1`, `half`
/// wide at its open end.
fn slit(art: &mut Art, coat: &Coat<'_>, (y0, y1): (f32, f32), half: f32) {
    surf(art, [2, 3], Skin::Of(INSIDE), |u, v| {
        let open = if y1 < 0.0 { v } else { 1.0 - v };
        let p = coat.at_height(0.0, lerp(y0, y1, v), 0.0085);
        (p + Vec3::X * (half * open * (1.0 - 2.0 * u)), 1.0)
    });
}

/// A haubergeon: the short mail shirt, to the hip and no more, with caps
/// for sleeves, its hem cut into points and a broad belt over it.
fn haubergeon(art: &mut Art) {
    let coat = Coat {
        neck: (0.054, 0.152, 0.044),
        tip: (0.118, 0.13),
        sides: &[
            (0.13, 0.118, 0.04),
            (0.07, 0.116, 0.06),
            (-0.02, 0.104, 0.062),
            (-0.05, 0.106, 0.06),
            (-0.13, 0.142, 0.05),
        ],
        hem: (-0.126, -0.12),
    };
    const ACROSS: usize = 18;
    art.smooth(62.0, |a| {
        let rings = mail(0.29, 0.29, 1.05);
        let hem = gilded(a, rings);
        let folds = |s: f32, y: f32| 0.005 * (s * 5.0 * PI).cos() * ease(-0.04, -0.13, y);
        surf_by(
            a,
            [ACROSS, 7],
            |i| if i == 6 { hem } else { rings },
            |u, v| {
                let k = (u * ACROSS as f32).round() as usize;
                let mut p = coat.place(u, v, 0.0);
                if v > 0.999 && k % 2 == 1 {
                    p.y -= 0.026;
                }
                let s = 1.0 - 2.0 * u;
                let fold = folds(s, p.y);
                p.z -= fold;
                (p, (1.0 - 0.45 * s.powi(6)) * (1.0 + 50.0 * fold))
            },
        );
        coat.threaded(a, ACROSS, (0.824, 0.848), 0.0035, folds);
        coat.nape(a, Skin::Of(INSIDE));
        coat.collar(a, 0.007, Skin::Of(RED_HIDE));
        coat.girdled(a, 10, (-0.022, -0.054), 0.006, Skin::Of(HIDE));
    });
    let at_belt = coat.at_height(0.0, -0.038, 0.007);
    // A jewelled one's is the bigger for its stone.
    let size = if art.jewelled() { 0.062 } else { 0.05 };
    buckle(art, at_belt, Vec3::NEG_Z, Vec3::NEG_X, size);
    for s in [0.72, 0.5, -0.5, -0.72] {
        stud(
            art,
            coat.at_height(s, -0.038, 0.006),
            Vec3::NEG_Z,
            0.0085,
            BRASS,
        );
    }
    art.mirrored(|a| {
        let sleeve = Tube {
            path: &[
                Vec3::new(0.09, 0.118, 0.0),
                Vec3::new(0.138, 0.084, 0.0),
                Vec3::new(0.168, 0.034, 0.0),
            ],
            wide: &[0.04, 0.05, 0.054],
            thick: &[0.036, 0.048, 0.042],
        };
        mail_sleeve(a, &sleeve, 3, 0.12);
    });
}

/// A brigandine: a sleeveless coat of madder cloth riveted over rows of
/// hidden plates, buckled down the front, with four skirts of the same.
fn brigandine(art: &mut Art) {
    let coat = Coat {
        neck: (0.05, 0.172, 0.04),
        tip: (0.12, 0.158),
        sides: &[
            (0.158, 0.12, 0.034),
            (0.104, 0.104, 0.066),
            (0.05, 0.126, 0.078),
            (-0.04, 0.116, 0.074),
            (-0.07, 0.116, 0.068),
        ],
        hem: (-0.07, -0.066),
    };
    let dyed = Vec3::new(0.62, 0.2, 0.14);
    art.smooth(55.0, |a| {
        coat.front(a, [14, 8], Skin::Cut(cut::STUDDED, dyed * 0.72), flat);
        coat.nape(a, Skin::Of(INSIDE));
        coat.collar(a, 0.006, Skin::Of(HIDE));
        a.mirrored(|a| {
            let edge: Vec<Vec3> = [0.157, 0.13, 0.104, 0.076, 0.05]
                .iter()
                .map(|&y| coat.at_height(0.985, y, 0.003))
                .collect();
            cord(a, 5, &edge, 0.0055, 3, Skin::Of(HIDE));
        });
        // The skirts, each a plate or two, spread from the waist.
        for k in 0..4 {
            let s0 = 1.0 - 0.5 * k as f32;
            surf(
                a,
                [3, 2],
                Skin::Cut(piece_of(cut::STUDDED, 0.2, 0.0, 0.4, 0.43), dyed * 0.66),
                |u, v| {
                    let s = lerp(s0 - 0.02, s0 - 0.46, u);
                    let p = coat.at_height(s, -0.066, 0.002);
                    let out = Vec3::new(s * 0.034, -0.082 - 0.008 * (1.0 - s * s), 0.012);
                    let belly = 0.012 * (PI * u).sin() * v;
                    (
                        p + out * v - Vec3::Z * belly,
                        1.0 - 0.3 * s.powi(4) + 0.1 * v,
                    )
                },
            );
        }
        // The front edge that laps over the other.
        coat.upright(a, 5, (0.128, -0.066), (0.03, 0.007), 0.004, Skin::Of(HIDE));
        thread(a, [14, 1], |u, v| {
            let p = coat.at_height(1.0 - 2.0 * u, lerp(-0.0545, -0.0605, v), 0.0035);
            p * Vec3::new(1.01, 1.0, 1.0)
        });
    });
    // The stone holds the topmost shut in its buckle's stead.
    gem(
        art,
        6,
        coat.at_height(-0.02, 0.092, 0.0115),
        Vec3::new(0.0, 0.1, -1.0),
        0.0155,
    );
    for y in [0.092, 0.036, -0.02] {
        let p = coat.at_height(-0.02, y, 0.008);
        let line = [
            p + Vec3::X * 0.052,
            p + Vec3::X * 0.02 - Vec3::Z * 0.002,
            p - Vec3::X * 0.02 - Vec3::Z * 0.002,
            p - Vec3::X * 0.052,
        ];
        strip(art, 3, &line, 0.0105, Vec3::NEG_Z, Skin::Of(HIDE), 1.2);
        if y < 0.09 || !art.jewelled() {
            buckle(art, p, Vec3::NEG_Z, Vec3::NEG_X, 0.032);
        }
    }
}

/// A gambeson: a long padded coat of unbleached linen, quilted in upright
/// channels from its high collar to its skirts, buttoned to the waist.
fn gambeson(art: &mut Art) {
    let coat = Coat {
        neck: (0.042, 0.2, 0.014),
        tip: (0.108, 0.178),
        sides: &[
            (0.178, 0.108, 0.044),
            (0.11, 0.112, 0.062),
            (-0.01, 0.102, 0.062),
            (-0.1, 0.13, 0.062),
            (-0.18, 0.146, 0.054),
        ],
        hem: (-0.178, -0.186),
    };
    let linen = Vec3::new(0.3, 0.262, 0.2);
    art.smooth(60.0, |a| {
        coat.front(a, [18, 6], Skin::Cut(cut::QUILT, linen), |s, y| {
            0.004 * (s * 9.0 * PI).cos().abs()
                + 0.004 * ease(-0.06, -0.17, y) * (s * 4.0 * PI).cos()
        });
        // The collar stands, in the same channels.
        let collar: [Ring; 2] = [[0.232, 0.05, 0.034, -0.012], [0.186, 0.05, 0.05, -0.006]];
        shell(
            a,
            10,
            &collar,
            (PI / 2.0, -PI / 2.0),
            Skin::Cut(piece_of(cut::QUILT, 0.0, 0.0, 1.0, 0.25), linen * 1.1),
            |_, v| 1.2 - 0.55 * v,
        );
        lining(
            a,
            6,
            &[[0.234, 0.05, 0.004, -0.012], [0.19, 0.046, 0.012, -0.012]],
            (PI / 2.0, -PI / 2.0),
            Skin::Of(INSIDE),
        );
        coat.upright(
            a,
            6,
            (0.184, -0.03),
            (0.0, 0.014),
            0.0065,
            Skin::Cut(cut::BUTTONS, linen),
        );
        a.mirrored(|a| {
            let sleeve = Tube {
                path: &[
                    Vec3::new(0.076, 0.168, 0.0),
                    Vec3::new(0.128, 0.118, 0.0),
                    Vec3::new(0.158, 0.046, 0.0),
                    Vec3::new(0.17, -0.03, 0.0),
                    Vec3::new(0.168, -0.09, 0.0),
                ],
                wide: &[0.036, 0.042, 0.037, 0.033, 0.028],
                thick: &[0.036, 0.048, 0.042, 0.036, 0.03],
            };
            sleeve.front(
                a,
                [8, 5],
                (0.0, 1.0),
                0.0,
                Skin::Cut(piece_of(cut::QUILT, 0.0, 0.0, 0.45, 1.0), linen),
                |u, t| {
                    0.003 * (u * 8.0 * PI).cos()
                        - 0.004 * (1.0 - ((t - 0.52).abs() * 12.0).min(1.0))
                },
            );
            sleeve.strapped(a, 0.965, 0.008, 0.003, false, Skin::Of(HIDE));
            sleeve.mouth(a, 4);
        });
        // The skirts' hem, bound in hide.
        surf(a, [14, 1], Skin::Of(HIDE), |u, v| {
            let p = coat.place(u, lerp(0.955, 1.0, v), 0.0125);
            (p, 1.0 - 0.4 * (1.0 - 2.0 * u).powi(6))
        });
        coat.threaded(a, 14, (0.932, 0.947), 0.0125, flat);
    });
    clasp(
        art,
        6,
        Vec3::new(0.0, 0.176, -0.0565),
        Vec3::new(0.0, 0.2, -1.0),
        0.022,
    );
}

/// A monk's vestment: a padded ochre coat crossed over the breast and
/// bound with a broad dark sash, its skirts hanging in two long tails.
fn vestment(art: &mut Art) {
    let coat = Coat {
        neck: (0.04, 0.2, 0.062),
        tip: (0.112, 0.18),
        sides: &[
            (0.18, 0.112, 0.036),
            (0.11, 0.11, 0.056),
            (0.0, 0.1, 0.058),
            (-0.1, 0.124, 0.05),
            (-0.2, 0.14, 0.04),
        ],
        hem: (-0.196, -0.18),
    };
    art.smooth(60.0, |a| {
        coat.front(a, [12, 7], Skin::Of(WELD), |s, y| {
            // Drawn towards the sash above it, falling in folds below.
            let above = 0.004 * ((s - 0.4) * 7.0 + y * 40.0).sin() * ease(0.12, 0.03, y);
            above + 0.009 * (s * 4.0 * PI + 0.6).cos() * ease(-0.03, -0.19, y)
        });
        coat.nape(a, Skin::Of(Mat::new(layer::CLOTH, 0.1, 0.05, 0.03)));
        // The crossed edges: the under one first, the other over it down to
        // the sash and on to the hem.
        for (from, to, proud) in [
            (
                Vec3::new(-0.044, 0.202, 0.0),
                Vec3::new(0.052, 0.03, 0.0),
                0.006,
            ),
            (
                Vec3::new(0.044, 0.202, 0.0),
                Vec3::new(-0.058, 0.02, 0.0),
                0.0095,
            ),
        ] {
            let border = |across: f32, v: f32, proud: f32| {
                let c = from.lerp(to, v) - Vec3::Y * (0.022 * (PI * v).sin());
                let right = Vec3::new(-0.9, -0.42 * from.x.signum(), 0.0);
                let q = c + right * (0.013 * across);
                let s = q.x / coat.at_height(1.0, q.y, 0.0).x;
                let mut p = coat.at_height(s, q.y, proud);
                p.x = q.x;
                p
            };
            surf(a, [2, 5], Skin::Of(MADDER), |u, v| {
                let across = 2.0 * u - 1.0;
                (border(across, v, proud), 1.35 - 0.5 * across.abs())
            });
            // Down the middle of either, as far as they are seen.
            thread(a, [2, 5], |u, v| {
                border(0.3 * (2.0 * u - 1.0), v, proud + 0.0015)
            });
        }
        // Shoulders quilted for the staff to lie on.
        a.mirrored(|a| {
            surf(
                a,
                [3, 3],
                Skin::Cut(
                    piece_of(cut::QUILT, 0.0, 0.0, 0.5, 0.4),
                    Vec3::new(0.62, 0.36, 0.14),
                ),
                |u, v| {
                    (
                        coat.place(lerp(0.03, 0.24, u), lerp(0.02, 0.26, v), 0.008),
                        1.1,
                    )
                },
            );
            let sleeve = Tube {
                path: &[
                    Vec3::new(0.08, 0.17, 0.0),
                    Vec3::new(0.128, 0.126, 0.0),
                    Vec3::new(0.166, 0.068, 0.0),
                    Vec3::new(0.19, 0.006, 0.0),
                ],
                wide: &[0.034, 0.042, 0.048, 0.056],
                thick: &[0.032, 0.042, 0.036, 0.03],
            };
            sleeve.front(a, [6, 5], (0.0, 1.0), 0.0, Skin::Of(WELD), |u, t| {
                0.006 * (u * 9.0 - t * 5.0).sin() * t
            });
            sleeve.strapped(a, 0.95, 0.011, 0.003, false, Skin::Of(MADDER));
            sleeve.mouth(a, 5);
        });
        // The sash, wound twice.
        for (y, proud) in [(0.036, 0.009), (0.012, 0.0115)] {
            coat.girdled(
                a,
                10,
                (y, y - 0.03),
                proud,
                Skin::Of(Mat::new(layer::CLOTH, 0.12, 0.075, 0.06)),
            );
        }
    });
    // What pins the sash, beside its knot.
    clasp(
        art,
        6,
        coat.at_height(-0.14, 0.013, 0.013),
        Vec3::NEG_Z,
        0.0265,
    );
    let knot = coat.at_height(0.3, 0.006, 0.016);
    art.ball(
        knot,
        Vec3::new(0.017, 0.015, 0.011),
        5,
        3,
        Mat::new(layer::CLOTH, 0.15, 0.09, 0.07),
    );
    for (x, y) in [(0.008, -0.13), (-0.024, -0.112)] {
        let tail = [
            knot,
            knot + Vec3::new(x * 0.4, -0.06, 0.004),
            Vec3::new(knot.x + x, y, -0.056),
        ];
        strip(
            art,
            4,
            &tail,
            0.0125,
            Vec3::NEG_Z,
            Skin::Of(Mat::new(layer::CLOTH, 0.17, 0.1, 0.08)),
            1.0,
        );
    }
}

// ---------------------------------------------------------------------------
// Leather.

/// A jerkin: a sleeveless coat of tan hide laced up the breast, its edges
/// sewn, with wings at the shoulders and a skirt in square tabs.
fn jerkin(art: &mut Art) {
    let coat = Coat {
        neck: (0.05, 0.18, 0.05),
        tip: (0.116, 0.164),
        sides: &[
            (0.164, 0.116, 0.034),
            (0.112, 0.1, 0.058),
            (0.054, 0.118, 0.066),
            (-0.05, 0.1, 0.06),
            (-0.08, 0.104, 0.056),
        ],
        hem: (-0.076, -0.07),
    };
    art.smooth(55.0, |a| {
        coat.front(a, [14, 8], Skin::Of(TAN), |s, y| {
            0.0035 * (s * 6.0 + y * 24.0).sin() * (y * 14.0).cos()
        });
        coat.nape(a, Skin::Of(Mat::new(layer::LEATHER, 0.3, 0.24, 0.2)));
        // A turned collar, open at the throat.
        a.mirrored(|a| {
            let (n0, n1, n2) = (
                Vec3::new(0.0535, 0.186, -0.018),
                Vec3::new(0.05, 0.166, -0.05),
                Vec3::new(0.018, 0.128, -0.063),
            );
            surf(a, [1, 4], Skin::Of(HIDE), |u, v| {
                let p = curve(&[n0, n1, n2], v);
                let wide = 0.028 * (1.0 - 0.35 * v);
                (
                    p + Vec3::new(0.95, -0.2, 0.18) * (wide * (1.0 - u)) - Vec3::Z * 0.006,
                    1.55,
                )
            });
        });
        for s in [1.0, -1.0f32] {
            let edge: Vec<Vec3> = [0.163, 0.138, 0.112, 0.084, 0.054]
                .iter()
                .map(|&y| coat.at_height(0.985 * s, y, 0.003))
                .collect();
            cord(a, 5, &edge, 0.005, 4, Skin::Of(HIDE));
        }
        // The tabs of its skirt.
        for k in 0..6 {
            let s0 = 1.0 - k as f32 / 3.0;
            surf(a, [2, 2], Skin::Of(TAN), |u, v| {
                let s = lerp(s0 - 0.015, s0 - 0.32, u);
                let p = coat.at_height(s, -0.066, 0.001);
                let out = Vec3::new(s * 0.03, -0.074, 0.01);
                (
                    p + out * v - Vec3::Z * (0.006 * (PI * u).sin() * v),
                    [0.6, 1.1, 1.0][(v * 2.0).round() as usize] * (1.0 - 0.3 * s.powi(4)),
                )
            });
        }
        coat.girdled(a, 10, (-0.052, -0.076), 0.004, Skin::cut(cut::STITCH));
        thread(a, [14, 1], |u, v| {
            let p = coat.at_height(1.0 - 2.0 * u, lerp(-0.043, -0.0485, v), 0.0055);
            p * Vec3::new(1.01, 1.0, 1.0)
        });
        // The wings.
        a.mirrored(|a| {
            surf(a, [1, 4], Skin::along(cut::STITCH), |u, v| {
                let y = lerp(0.17, 0.072, v);
                let p = coat.at_height(0.96, y, 0.006);
                let wide = 0.03 * (PI * (0.15 + 0.8 * v)).sin();
                (
                    p + Vec3::new(wide, -wide * 0.2, 0.012) * (1.0 - u) - Vec3::Z * 0.004 * u,
                    1.35,
                )
            });
        });
    });
    art.smooth(50.0, |a| {
        coat.upright(
            a,
            5,
            (0.128, -0.056),
            (0.0, 0.019),
            0.0045,
            Skin::dyed(cut::LACING, 1.4, 1.2, 1.0),
        );
    });
    // A plain one has not a scrap of metal on it. A better one is clasped
    // at the throat, over the lacing, and studded along its girdle.
    clasp(
        art,
        6,
        coat.at_height(0.0, 0.119, 0.006),
        Vec3::new(0.0, 0.1, -1.0),
        0.022,
    );
    if art.fine(Rarity::Rare) {
        for s in [0.78, 0.47, -0.47, -0.78] {
            let p = coat.at_height(s, -0.064, 0.004);
            stud(
                art,
                p,
                Vec3::new(0.5 * s, 0.0, -1.0).normalize(),
                0.0085,
                PLATE,
            );
        }
    }
}

/// A doublet: a close coat of fine green-dyed hide, buttoned from throat
/// to waist, with full slashed sleeves showing the linen through and a
/// short flared skirt.
fn doublet(art: &mut Art) {
    let coat = Coat {
        neck: (0.04, 0.184, 0.016),
        tip: (0.1, 0.166),
        sides: &[
            (0.166, 0.1, 0.038),
            (0.1, 0.108, 0.064),
            (0.03, 0.098, 0.064),
            (-0.05, 0.076, 0.052),
            (-0.062, 0.078, 0.052),
        ],
        hem: (-0.074, -0.056),
    };
    let green = Mat::new(layer::LEATHER, 0.72, 0.78, 0.34);
    art.smooth(58.0, |a| {
        coat.front(a, [12, 5], Skin::Of(green), |s, y| {
            // Seams running in to the waist.
            -0.0035 * (1.0 - ((s.abs() - 0.45 - 0.8 * y).abs() * 12.0).min(1.0))
        });
        // The skirt.
        surf(a, [12, 1], Skin::Of(green), |u, v| {
            let s = 1.0 - 2.0 * u;
            let p = coat.at_height(s, -0.058 - 0.012 * (1.0 - s * s), 0.002);
            let flute = 0.007 * (s * 6.0 * PI).cos() * v;
            (
                p + Vec3::new(s * 0.052, -0.058, 0.014) * v - Vec3::Z * flute,
                (1.1 + 40.0 * flute) * (0.65 + 0.4 * v),
            )
        });
        thread(a, [12, 1], |u, v| {
            let (s, v) = (1.0 - 2.0 * u, lerp(0.8, 0.9, v));
            let p = coat.at_height(s, -0.058 - 0.012 * (1.0 - s * s), 0.005);
            let flute = 0.007 * (s * 6.0 * PI).cos() * v;
            p + Vec3::new(s * 0.052, -0.058, 0.014) * v - Vec3::Z * flute
        });
        coat.girdled(a, 6, (-0.05, -0.068), 0.005, Skin::cut(cut::STITCH));
        coat.upright(
            a,
            5,
            (0.166, -0.052),
            (0.0, 0.0115),
            0.004,
            Skin::Cut(cut::BUTTONS, Vec3::new(0.42, 0.44, 0.22)),
        );
        // A stiff collar with a frill of linen in it.
        let collar: [Ring; 2] = [[0.208, 0.046, 0.034, -0.012], [0.172, 0.044, 0.044, -0.008]];
        shell(a, 6, &collar, (1.45, -1.45), Skin::Of(green), |_, v| {
            1.5 - 0.6 * v
        });
        let frill = |u: f32, v: f32| {
            let a = lerp(1.5, -1.5, u);
            let k = (u * 14.0).round() as i32 % 2;
            let r = 0.046 + if k == 0 { 0.008 } else { 0.0 } + 0.004 * (1.0 - v);
            (
                Vec3::new(
                    r * a.sin(),
                    0.206 + 0.014 * (1.0 - v),
                    -0.012 - 0.8 * r * a.cos(),
                ),
                if k == 0 { 1.4 } else { 0.7 },
            )
        };
        surf(a, [14, 1], Skin::Of(LINEN), frill);
        // In the dark in there two pieces do as well as six, and a clasp
        // has to be found room for.
        let sides = if a.fine(Rarity::Rare) { 2 } else { 6 };
        lining(
            a,
            sides,
            &[[0.212, 0.044, 0.004, -0.012], [0.176, 0.04, 0.012, -0.012]],
            (PI / 2.0, -PI / 2.0),
            Skin::Of(INSIDE),
        );
        a.mirrored(|a| {
            // A full puff at the shoulder, slashed, then close to the wrist.
            let sleeve = Tube {
                path: &[
                    Vec3::new(0.088, 0.156, 0.0),
                    Vec3::new(0.122, 0.124, 0.0),
                    Vec3::new(0.144, 0.076, 0.0),
                    Vec3::new(0.158, 0.022, 0.0),
                    Vec3::new(0.16, -0.034, 0.0),
                    Vec3::new(0.152, -0.086, 0.0),
                ],
                wide: &[0.03, 0.05, 0.052, 0.034, 0.03, 0.026],
                thick: &[0.03, 0.054, 0.056, 0.036, 0.032, 0.028],
            };
            sleeve.front(a, [8, 6], (0.0, 0.965), 0.0, Skin::Of(green), |u, t| {
                0.004 * (u * 8.0 * PI).cos() * (1.0 - ease(0.4, 0.55, t))
            });
            for u in [0.25, 0.5, 0.75] {
                surf(a, [1, 3], Skin::Of(LINEN), |s, v| {
                    let half = 0.055 * (PI * v).sin();
                    let u = u + half * (2.0 * s - 1.0);
                    (
                        sleeve.place(u, lerp(0.1, 0.46, v), 0.0065),
                        1.25 - 0.4 * (2.0 * s - 1.0).abs(),
                    )
                });
            }
            sleeve.strapped(a, 0.51, 0.007, 0.003, false, Skin::Of(HIDE));
            sleeve.front(a, [6, 1], (0.93, 1.0), 0.005, Skin::Of(LINEN), flat);
            sleeve.mouth(a, 4);
        });
    });
    clasp(
        art,
        6,
        Vec3::new(0.0, 0.171, -0.0535),
        Vec3::new(0.0, 0.2, -1.0),
        0.023,
    );
}

// ---------------------------------------------------------------------------
// Cloth.

/// A mage's robe: a long gown of deep blue, gold work in two bands down
/// its front and all round its hem, tied at the waist, its great sleeves
/// lined in madder.
fn robe(art: &mut Art) {
    let coat = Coat {
        neck: (0.042, 0.238, 0.05),
        tip: (0.1, 0.216),
        sides: &[
            (0.216, 0.1, 0.034),
            (0.15, 0.096, 0.05),
            (0.05, 0.08, 0.05),
            (-0.08, 0.108, 0.046),
            (-0.24, 0.144, 0.036),
        ],
        hem: (-0.24, -0.226),
    };
    let folds = skirts(0.05, -0.2, 4.0, 0.009);
    art.smooth(62.0, |a| {
        coat.front(a, [12, 8], Skin::Of(WOAD), &folds);
        coat.nape(a, Skin::Of(INSIDE));
        for s in [0.17, -0.17] {
            surf(a, [1, 8], Skin::cut(cut::ORPHREY), |u, v| {
                let y = lerp(0.196, -0.216, v);
                let p = coat.at_height(s, y, 0.0045 + folds(s, y));
                (p + Vec3::X * (0.0105 * (1.0 - 2.0 * u)), 1.2)
            });
        }
        for k in 0..2 {
            surf(a, [8, 1], Skin::cut(cut::HEM), |u, v| {
                let u = 0.5 * (k as f32 + u);
                let s = 1.0 - 2.0 * u;
                let p = coat.place(u, lerp(0.945, 1.0, v), 0.006);
                (
                    p - Vec3::Z * folds(s, p.y),
                    1.1 - 0.5 * s.powi(6) + 25.0 * folds(s, p.y),
                )
            });
        }
        coat.threaded(a, 12, (0.916, 0.931), 0.006, &folds);
        coat.collar(a, 0.006, Skin::Of(BRASS));
        coat.girdled(a, 6, (0.062, 0.036), 0.007, Skin::Of(MADDER));
        a.mirrored(|a| {
            let sleeve = Tube {
                path: &[
                    Vec3::new(0.072, 0.204, 0.0),
                    Vec3::new(0.114, 0.152, 0.0),
                    Vec3::new(0.142, 0.08, 0.0),
                    Vec3::new(0.158, 0.0, 0.0),
                    Vec3::new(0.162, -0.066, 0.0),
                ],
                wide: &[0.034, 0.038, 0.044, 0.056, 0.074],
                thick: &[0.032, 0.04, 0.038, 0.034, 0.03],
            };
            sleeve.front(a, [6, 4], (0.0, 1.0), 0.0, Skin::Of(WOAD), |u, t| {
                0.008 * (u * 3.0 * PI + 0.6).cos() * t
            });
            sleeve.front(
                a,
                [6, 1],
                (0.92, 1.0),
                0.003,
                Skin::cut(cut::HEM),
                |u, t| 0.008 * (u * 3.0 * PI + 0.6).cos() * t,
            );
            // The lining, showing where the mouth falls open.
            surf(a, [4, 1], Skin::Of(MADDER), |u, v| {
                let p = sleeve.place(lerp(0.0, 1.0, u), 1.0, 0.0);
                let droop = 0.024 * (PI * u).sin();
                (
                    Vec3::new(p.x, p.y - droop * v, lerp(p.z * 0.9, -0.002, v)),
                    0.75,
                )
            });
        });
    });
    // The girdle's tails.
    for (x, y) in [(0.012, -0.09), (-0.01, -0.07)] {
        let top = coat.at_height(0.02, 0.046, 0.011);
        strip(
            art,
            3,
            &[
                top,
                top + Vec3::new(x * 0.7, -0.05, 0.0),
                Vec3::new(x * 1.3, y, -0.062),
            ],
            0.008,
            Vec3::NEG_Z,
            Skin::Of(MADDER),
            1.2,
        );
    }
    // The knot of it, which is a clasp on a better one.
    let knot = coat.at_height(0.02, 0.048, 0.009);
    if art.fine(Rarity::Rare) {
        clasp(art, 6, knot, Vec3::NEG_Z, 0.0265);
    } else {
        stud(art, knot, Vec3::NEG_Z, 0.016, MADDER);
    }
}

/// A habit: a friar's plain brown gown, its hood thrown back round the
/// neck, its sleeves folded across the front and a knotted rope for a
/// girdle.
fn habit(art: &mut Art) {
    let coat = Coat {
        neck: (0.04, 0.216, 0.036),
        tip: (0.106, 0.186),
        sides: &[
            (0.186, 0.106, 0.036),
            (0.12, 0.112, 0.05),
            (0.03, 0.106, 0.05),
            (-0.1, 0.122, 0.044),
            (-0.24, 0.14, 0.036),
        ],
        hem: (-0.236, -0.23),
    };
    art.smooth(64.0, |a| {
        let folds = skirts(0.06, -0.2, 5.0, 0.01);
        coat.front(a, [12, 7], Skin::Of(BROWN), &folds);
        coat.threaded(a, 12, (0.922, 0.938), 0.0035, &folds);
        coat.nape(a, Skin::Of(INSIDE));
        // The hood, a heavy roll round the neck, its point behind.
        let roll: Vec<Vec3> = [
            (0.0, 0.156, -0.062),
            (0.038, 0.172, -0.058),
            (0.066, 0.206, -0.042),
            (0.05, 0.244, -0.026),
            (0.0, 0.258, -0.022),
            (-0.05, 0.244, -0.026),
            (-0.066, 0.206, -0.042),
            (-0.038, 0.172, -0.058),
            (0.0, 0.156, -0.062),
        ]
        .iter()
        .map(|&(x, y, z)| Vec3::new(x, y, z))
        .collect();
        cord(
            a,
            10,
            &roll,
            0.021,
            5,
            Skin::Of(Mat::new(layer::CLOTH, 0.3, 0.19, 0.11)),
        );
        coat.girdled(a, 6, (0.022, 0.008), 0.009, Skin::cut(cut::ROPE));
        a.mirrored(|a| {
            // Down to the elbow and back in over the belly.
            let sleeve = Tube {
                path: &[
                    Vec3::new(0.082, 0.172, 0.0),
                    Vec3::new(0.128, 0.122, 0.0),
                    Vec3::new(0.146, 0.058, -0.012),
                    Vec3::new(0.108, 0.034, -0.042),
                    Vec3::new(0.054, 0.05, -0.058),
                ],
                wide: &[0.034, 0.042, 0.042, 0.044, 0.046],
                thick: &[0.032, 0.042, 0.042, 0.032, 0.026],
            };
            sleeve.front(a, [6, 5], (0.0, 1.0), 0.0, Skin::Of(BROWN), |u, t| {
                0.006 * (t * 17.0 + u * 3.0).sin() * ease(0.1, 0.4, t)
            });
            sleeve.mouth(a, 4);
        });
    });
    // A better one's hood is pinned at the throat.
    clasp(
        art,
        6,
        Vec3::new(0.0, 0.158, -0.0815),
        Vec3::new(0.0, 0.15, -1.0),
        0.027,
    );
    // The rope's ends, a knot for each vow.
    let top = coat.at_height(0.26, 0.012, 0.014);
    for (x, y) in [(0.03, -0.14), (0.052, -0.116)] {
        let end = Vec3::new(x, y, -0.058);
        art.smooth(80.0, |a| {
            cord(
                a,
                3,
                &[top, top.lerp(end, 0.5) - Vec3::Z * 0.008, end],
                0.0055,
                3,
                Skin::along(cut::ROPE),
            );
            a.ball(
                end,
                Vec3::new(0.0085, 0.011, 0.0085),
                4,
                3,
                Mat::new(layer::CLOTH, 0.6, 0.47, 0.27),
            );
        });
    }
}
