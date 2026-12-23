//! What is worn on the head, standing on its rim as it would on a block.

use super::*;

pub(super) fn build(base: Base, art: &mut Art) {
    match base {
        Base::GreatHelm => great_helm(art),
        Base::KettleHat => kettle_hat(art),
        Base::Bascinet => bascinet(art),
        Base::Sallet => sallet(art),
        Base::Coif => coif(art),
        Base::Hood => hood(art),
        Base::Skullcap => skullcap(art),
        Base::Cowl => cowl(art),
        Base::Crown => crown(art),
        _ => helm(art),
    }
}

pub(super) fn view(base: Base) -> IconView {
    match base {
        // A visor and a tail are drawn from the side.
        Base::Bascinet => IconView::new(40.0, 14.0, 0.0),
        Base::Sallet => IconView::new(58.0, 14.0, 0.0),
        Base::Crown => IconView::new(12.0, 26.0, 0.0),
        Base::Cowl | Base::Coif | Base::Hood => IconView::new(16.0, 12.0, 0.0),
        _ => IconView::new(24.0, 16.0, 0.0),
    }
}

/// A turned or rolled edge right round a shell at one height, `r` thick: a
/// fitting.
fn hoop_round(art: &mut Art, sides: usize, ring: Ring, r: f32, m: Mat) {
    let m = fitted(art, m);
    let points = |k: usize| {
        let a = PI - TAU * k as f32 / sides as f32;
        on_shell(&[ring, ring], a, 0.0)
    };
    let centre = Vec3::new(0.0, ring[0], ring[3]);
    surf(art, [sides, 3], Skin::Of(m), |u, v| {
        let p = points((u * sides as f32).round() as usize);
        let out = (p - centre).normalize_or(Vec3::X);
        let (sin, cos) = (PI * (0.5 - v) * 1.3).sin_cos();
        (p + out * (r * cos) + Vec3::Y * (r * sin), 1.0)
    });
}

/// A riveted band round a shell between two rings, its patch laid `times`
/// round it.
fn banded(art: &mut Art, times: usize, sides: usize, rings: [Ring; 2], patch: Skin) {
    for k in 0..times {
        let at = |k: usize| PI - TAU * k as f32 / times as f32;
        shell(art, sides, &rings, (at(k), at(k + 1)), patch, plain);
    }
}

/// A thread of inlay all the way round a shell, between two rings.
fn thread_round(art: &mut Art, sides: usize, rings: [Ring; 2]) {
    thread(art, [sides, 1], |u, v| {
        on_shell(&rings, lerp(ROUND.0, ROUND.1, u), v)
    });
}

/// A helm: a pointed skull of four plates held by brassed ribs, a riveted
/// brow band with a nasal down from it, plates over the cheeks and a
/// curtain of mail behind.
fn helm(art: &mut Art) {
    let skull: [Ring; 6] = [
        [0.232, 0.0, 0.0, 0.0],
        [0.21, 0.024, 0.027, 0.0],
        [0.182, 0.05, 0.057, 0.0],
        [0.15, 0.07, 0.081, 0.0],
        [0.118, 0.08, 0.093, 0.0],
        [0.092, 0.082, 0.096, 0.0],
    ];
    art.smooth(50.0, |a| {
        shell(a, 16, &skull, ROUND, Skin::Of(PLATE), |a, v| {
            // Each plate is bellied between the ribs.
            1.25 - 0.4 * v - 0.4 * (2.0 * a).cos().abs().powi(4)
        });
        // The ribs: up the brow, over each ear and up the nape.
        let ribs = Skin::Of(BRASS).fitted(a);
        for k in 0..4 {
            let turn = k as f32 * PI / 2.0;
            let side = Vec3::new(-turn.cos(), 0.0, -turn.sin());
            surf(a, [1, 5], ribs, |u, v| {
                let p = on_shell(&skull, turn, v);
                let out = Vec3::new(turn.sin(), 0.6, -turn.cos());
                let wide = 0.006 + 0.008 * v;
                (
                    p + side * (wide * (2.0 * u - 1.0)) + out * 0.004,
                    1.15 - 0.3 * v,
                )
            });
        }
        // The curtain of mail, from ear to ear behind.
        surf(a, [10, 2], mail(0.3, 0.11, 1.0), |u, v| {
            let a = lerp(-1.75, 1.75 - TAU, u);
            let k = (u * 10.0).round() as usize % 2;
            let r = 0.08 + 0.024 * v * v;
            let y = lerp(0.096, 0.004, v) + if v > 0.99 && k == 1 { 0.014 } else { 0.0 };
            (
                Vec3::new(r * a.sin(), y, -(r + 0.014) * a.cos()),
                0.85 + 0.2 * v,
            )
        });
        lining(
            a,
            8,
            &[[0.1, 0.076, 0.09, 0.0], [0.012, 0.088, 0.102, 0.0]],
            (TAU - 1.75, 1.75),
            Skin::Of(INSIDE),
        );
        // The cheeks.
        a.mirrored(|a| {
            let cheek = |u: f32, v: f32| {
                let fore = lerp(0.62, 1.02, (2.0 * v - 0.9).max(0.0));
                let turn = lerp(lerp(1.8, 1.55, v), fore, u);
                let r = 0.0855 - 0.007 * v;
                Vec3::new(
                    r * turn.sin(),
                    lerp(0.096, 0.008, v),
                    -(r + 0.013) * turn.cos(),
                )
            };
            surf_both(a, [3, 4], Skin::Of(PLATE), Skin::Of(PLATE_DARK), |u, v| {
                (cheek(1.0 - u, v), 1.2 - 0.45 * v)
            });
            let edge: Vec<Vec3> = [0.0, 0.25, 0.5, 0.75, 1.0]
                .iter()
                .map(|&v| cheek(1.0, v))
                .chain([cheek(0.5, 1.0), cheek(0.0, 1.0)])
                .collect();
            cord(a, 8, &edge, 0.0035, 3, Skin::Of(BRASS));
        });
        let brow = rim(a, Vec3::new(0.95, 0.7, 0.34));
        banded(
            a,
            3,
            6,
            [[0.112, 0.0865, 0.1, 0.0], [0.088, 0.0875, 0.101, 0.0]],
            brow,
        );
        // The thread runs under the ribs, over the brow band.
        thread_round(
            a,
            16,
            [[0.1225, 0.081, 0.094, 0.0], [0.116, 0.0828, 0.096, 0.0]],
        );
    });
    gem(
        art,
        6,
        Vec3::new(0.0, 0.106, -0.109),
        Vec3::new(0.0, 0.12, -1.0),
        0.0135,
    );
    // The nasal, spread a little at its foot.
    let nasal = Skin::Of(PLATE).fitted(art);
    art.smooth(30.0, |a| {
        surf(a, [2, 4], nasal, |u, v| {
            let s = 1.0 - 2.0 * u;
            let half = 0.011 + 0.006 * v * v;
            (
                Vec3::new(
                    half * s,
                    lerp(0.116, 0.03, v),
                    -0.102 - 0.007 * (1.0 - s.abs()) - 0.004 * v,
                ),
                1.4 - 0.45 * s.abs(),
            )
        });
    });
}

/// A knight's great helm: a flat-topped bucket of riveted plates that
/// hides the whole head, a brass cross on its face with the eyes cut
/// through its arms, and breaths punched below them.
fn great_helm(art: &mut Art) {
    let rings: [Ring; 5] = [
        [0.2, 0.074, 0.088, 0.0],
        [0.15, 0.084, 0.1, 0.0],
        [0.1, 0.089, 0.106, -0.002],
        [0.05, 0.088, 0.106, -0.004],
        [0.0, 0.083, 0.1, -0.006],
    ];
    art.smooth(38.0, |a| {
        shell(a, 18, &rings, ROUND, Skin::cut(cut::GREAT_HELM), plain);
    });
    // The top plate, all but flat, let down inside the walls.
    art.smooth(30.0, |a| {
        let top: [Ring; 3] = [
            [0.211, 0.0, 0.0, 0.004],
            [0.209, 0.045, 0.053, 0.002],
            [0.2, 0.075, 0.089, 0.0],
        ];
        shell(a, 18, &top, ROUND, Skin::Of(PLATE), |_, v| 1.0 - 0.3 * v);
    });
    art.smooth(80.0, |a| {
        hoop_round(a, 18, [0.004, 0.084, 0.101, -0.006], 0.0045, PLATE);
        // A better one's top is turned over its walls as its foot is.
        if a.fine(Rarity::Rare) {
            hoop_round(a, 18, [0.199, 0.0745, 0.0885, 0.0], 0.0042, PLATE);
        }
    });
    let wall = |y: f32| -> Ring {
        let t = (0.2 - y) / 0.05;
        [y, lerp(0.0762, 0.0862, t), lerp(0.0902, 0.1022, t), 0.0]
    };
    thread_round(art, 18, [wall(0.188), wall(0.182)]);
    gem(
        art,
        6,
        Vec3::new(0.0, 0.163, -0.0985),
        Vec3::new(0.0, 0.2, -1.0),
        0.0135,
    );
}

/// A kettle hat: an iron skull with a broad sloping brim all round, like a
/// pot turned over, riveted where the two meet.
fn kettle_hat(art: &mut Art) {
    art.smooth(45.0, |a| {
        let skull: [Ring; 6] = [
            [0.142, 0.0, 0.0, 0.0],
            [0.139, 0.028, 0.032, 0.0],
            [0.126, 0.055, 0.062, 0.0],
            [0.104, 0.073, 0.083, 0.0],
            [0.078, 0.08, 0.091, 0.0],
            [0.056, 0.082, 0.093, 0.0],
        ];
        shell(a, 16, &skull, ROUND, Skin::Of(PLATE), |a, v| {
            // Two plates joined by a comb from front to back.
            let comb = (a.sin().abs() * 6.0).min(1.0);
            (1.25 - 0.55 * v) * (0.75 + 0.25 * comb)
        });
        let brim: [Ring; 4] = [
            [0.058, 0.082, 0.093, 0.0],
            [0.046, 0.105, 0.116, 0.0],
            [0.022, 0.14, 0.152, 0.0],
            [0.006, 0.152, 0.164, 0.0],
        ];
        shell(a, 16, &brim, ROUND, Skin::Of(PLATE), |_, v| 0.6 + 0.6 * v);
    });
    art.smooth(80.0, |a| {
        hoop_round(a, 16, [0.006, 0.152, 0.164, 0.0], 0.004, PLATE);
        cord(
            a,
            12,
            &[
                Vec3::new(0.0, 0.078, -0.092),
                Vec3::new(0.0, 0.104, -0.085),
                Vec3::new(0.0, 0.127, -0.064),
                Vec3::new(0.0, 0.1395, -0.034),
                Vec3::new(0.0, 0.1435, 0.0),
                Vec3::new(0.0, 0.1395, 0.034),
                Vec3::new(0.0, 0.127, 0.064),
            ],
            0.0055,
            4,
            Skin::Of(PLATE),
        );
    });
    art.smooth(30.0, |a| {
        let band = rim(a, Vec3::ONE);
        banded(
            a,
            3,
            6,
            [[0.082, 0.083, 0.094, 0.0], [0.058, 0.0855, 0.0965, 0.0]],
            band,
        );
    });
    // The thread lies on the brim, inside its turned edge.
    thread_round(
        art,
        16,
        [[0.0215, 0.1428, 0.1548, 0.0], [0.0158, 0.147, 0.159, 0.0]],
    );
    gem(
        art,
        6,
        Vec3::new(0.0, 0.074, -0.0985),
        Vec3::new(0.0, 0.25, -1.0),
        0.0145,
    );
}

/// A bascinet: a tall skull drawn up to a point behind, a snouted visor
/// like a hound's muzzle hinged at the temples, and a curtain of mail from
/// its rim to the shoulders.
fn bascinet(art: &mut Art) {
    let skull: [Ring; 6] = [
        [0.256, 0.0, 0.0, 0.042],
        [0.236, 0.026, 0.028, 0.034],
        [0.206, 0.05, 0.056, 0.02],
        [0.168, 0.068, 0.078, 0.008],
        [0.128, 0.076, 0.088, 0.002],
        [0.092, 0.076, 0.088, 0.0],
    ];
    art.smooth(45.0, |a| {
        shell(a, 14, &skull, ROUND, Skin::Of(POLISHED), |_, v| {
            1.2 - 0.45 * v
        });
        // The mail: gathered to the rim, spread over the shoulders.
        let curtain: [Ring; 4] = [
            [0.098, 0.079, 0.09, 0.0],
            [0.062, 0.088, 0.096, 0.0],
            [0.026, 0.116, 0.118, 0.0],
            [0.0, 0.142, 0.138, 0.0],
        ];
        let rings = mail(0.4, 0.13, 1.0);
        let hem = gilded(a, rings);
        surf_by(
            a,
            [14, 3],
            |i| if i == 2 { hem } else { rings },
            |u, v| {
                let a = lerp(ROUND.0, ROUND.1, u);
                (
                    on_shell(&curtain, a, v),
                    (0.75 + 0.35 * v) * (1.0 + 0.16 * (a * 7.0).cos() * v),
                )
            },
        );
        // A better one's mail hangs from a band of the fitting metal.
        if a.fine(Rarity::Rare) {
            let band = [[0.107, 0.0785, 0.0905, 0.0], [0.09, 0.0815, 0.0935, 0.0]];
            let metal = rim(a, Vec3::ONE);
            shell(a, 14, &band, ROUND, metal, plain);
        }
    });
    // The visor, drawn out to a muzzle.
    let visor = |u: f32, v: f32, proud: f32| {
        let a = lerp(1.35, -1.35, u);
        let muzzle = a.cos().max(0.0).powi(3) * (PI * (v * 0.92 + 0.04)).sin().powf(0.8);
        let y = lerp(0.176, 0.07, v) - 0.012 * muzzle;
        let side = 0.08 + proud - 0.012 * (2.0 * v - 1.0).abs();
        let fore = 0.092 + proud + 0.075 * muzzle;
        Vec3::new(side * a.sin(), y, -fore * a.cos())
    };
    art.smooth(35.0, |a| {
        surf(a, [10, 5], Skin::Of(POLISHED), |u, v| {
            (visor(u, v, 0.004), 1.25 - 0.5 * v)
        });
    });
    // Its upper edge, turned on a better one, and the thread under that.
    if art.fine(Rarity::Rare) {
        let edge: Vec<Vec3> = (0..=10)
            .map(|k| visor(k as f32 / 10.0, 0.0, 0.004))
            .collect();
        art.smooth(80.0, |a| cord(a, 10, &edge, 0.0036, 3, Skin::Of(PLATE)));
        // With an edge to it, it has to close on the skull.
        surf(art, [10, 1], Skin::Of(POLISHED), |u, v| {
            let a = lerp(1.35, -1.35, u);
            (
                on_shell(&skull, a, 0.52).lerp(visor(u, 0.0, 0.004), v),
                0.6 + 0.4 * v,
            )
        });
    }
    thread(art, [10, 1], |u, v| visor(u, lerp(0.075, 0.135, v), 0.0062));
    gem(
        art,
        6,
        Vec3::new(0.0, 0.196, -0.0465),
        Vec3::new(0.0, 0.5, -1.0),
        0.0145,
    );
    // The sight, and breaths down the right cheek only, as they were made.
    art.mirrored(|a| {
        surf(a, [2, 1], Skin::Of(SOCKET), |u, v| {
            (
                visor(lerp(0.27, 0.45, u), lerp(0.19, 0.255, v), 0.0085),
                1.0,
            )
        });
        for (s, t) in [(0.34, 0.5), (0.4, 0.46), (0.36, 0.64), (0.42, 0.6)] {
            surf(a, [1, 1], Skin::Of(SOCKET), |u, v| {
                (
                    visor(s + 0.018 * (u - 0.5), t + 0.05 * (v - 0.5), 0.008),
                    1.0,
                )
            });
        }
        stud(a, Vec3::new(0.084, 0.135, -0.018), Vec3::X, 0.013, BRASS);
    });
}

/// A sallet: a low sleek skull in one sweep from the brow to a long tail
/// over the neck, a sight cut across it, and a pointed bevor below that
/// for the chin.
fn sallet(art: &mut Art) {
    let body = |a: f32, v: f32, proud: f32| {
        let top: [Ring; 5] = [
            [0.182, 0.0, 0.0, 0.004],
            [0.175, 0.038, 0.047, 0.004],
            [0.152, 0.069, 0.084, 0.004],
            [0.114, 0.087, 0.104, 0.004],
            [0.078, 0.092, 0.11, 0.004],
        ];
        let mut p = on_shell(&top, a, (v / 0.7).min(1.0));
        // Below the temples it runs on, straight in front and swept out
        // and down to a tail behind.
        let low = ((v - 0.7) / 0.3).max(0.0);
        let behind = (0.5 - 0.5 * a.cos()).powi(4);
        p.y -= low * lerp(0.026, 0.05, behind);
        p.z += low * 0.1 * behind;
        p.z -= 0.012 * a.cos().max(0.0).powi(8) * (v * PI).sin().max(0.0);
        p + Vec3::new(a.sin(), 0.0, -a.cos()) * (proud + 0.007 * low * low)
    };
    art.smooth(50.0, |a| {
        surf(a, [16, 8], Skin::Of(POLISHED), |u, v| {
            let a = lerp(PI, -PI, u);
            let comb = 1.0 - (a.sin().abs() * 5.0).min(1.0);
            (body(a, v, 0.0), 1.35 - 0.6 * v + 0.3 * comb)
        });
        // The bevor, in under the skull's rim and out to a keel.
        surf(a, [12, 3], Skin::Of(POLISHED), |u, v| {
            let t = lerp(1.75, -1.75, u);
            let keel = t.cos().max(0.0).powi(6) * 0.02 * (PI * (0.25 + 0.6 * v)).sin();
            let r = [0.088, 0.09, 0.08, 0.084][(v * 3.0).round() as usize];
            (
                Vec3::new(
                    r * 0.94 * t.sin(),
                    lerp(0.066, 0.0, v),
                    -(r + 0.014 + keel) * t.cos(),
                ),
                [0.35, 0.95, 0.75, 1.3][(v * 3.0).round() as usize],
            )
        });
    });
    // The sight: a black slit across the brow, a lip standing out below.
    surf(art, [10, 1], Skin::Of(SOCKET), |u, v| {
        (body(lerp(0.95, -0.95, u), lerp(0.7, 0.8, v), 0.0025), 1.0)
    });
    art.smooth(80.0, |a| {
        let lip: Vec<Vec3> = (0..=8)
            .map(|k| body(lerp(1.05, -1.05, k as f32 / 8.0), 0.83, 0.003))
            .collect();
        cord(a, 8, &lip, 0.0035, 3, Skin::Of(POLISHED));
        // The rim's turned edge, right round.
        let edge: Vec<Vec3> = (0..=16)
            .map(|k| body(PI - TAU * k as f32 / 16.0, 1.0, 0.0))
            .collect();
        cord(a, 16, &edge, 0.0042, 3, Skin::Of(BRASS));
    });
    // The rivets it is hung by are at the temples, where a face-on brow is
    // not seen from the side; so a better one's stones are there.
    art.mirrored(|a| {
        let temple = body(PI / 2.0 + 0.15, 0.82, 0.0);
        if a.jewelled() {
            gem(a, 6, temple, Vec3::X, 0.0135);
        } else {
            stud(a, temple, Vec3::X, 0.0105, BRASS);
        }
    });
    // The thread sweeps from brow to tail over the sight.
    thread(art, [16, 1], |u, v| {
        body(lerp(PI, -PI, u), lerp(0.585, 0.622, v), 0.003)
    });
}

// ---------------------------------------------------------------------------
// Hoods: a shell round the head with the face left open.

/// How a hood goes, from its crown down: its rings, and at each how far
/// round to either side of the front it is open (0 where it is closed).
struct Hood<'a> {
    rings: &'a [Ring],
    open: &'a [f32],
    /// How far every other corner of its hem is lifted.
    dag: f32,
}

impl Hood<'_> {
    /// The place at `u` round it, from the edge of the opening on the
    /// viewer's right behind the head to the other edge.
    fn place(&self, u: f32, v: f32, sides: usize) -> Vec3 {
        let open = along_values(self.open, v);
        let mut p = on_shell(self.rings, -lerp(open, TAU - open, u), v);
        if v > 0.999 && (u * sides as f32).round() as usize % 2 == 1 {
            p.y += self.dag;
        }
        p
    }

    /// Its outside.
    fn cover(&self, art: &mut Art, sides: usize, skin: Skin, shade: impl Fn(f32, f32) -> f32) {
        surf(art, [sides, self.rings.len() - 1], skin, |u, v| {
            (self.place(u, v, sides), shade(u, v))
        });
    }

    /// Its inside from ring `i` to ring `j`, seen through the opening.
    fn lining(&self, art: &mut Art, sides: usize, (i, j): (usize, usize), skin: Skin) {
        let last = (self.rings.len() - 1) as f32;
        surf(art, [sides, j - i], skin, |u, v| {
            let v = lerp(i as f32, j as f32, v) / last;
            // Dark, and darkest at the back of the head.
            let back = 1.0 - (2.0 * u - 1.0).abs();
            (self.place(1.0 - u, v, sides), 1.4 - 0.9 * back)
        });
    }

    /// The edge of the opening, from its top down the viewer's right and up
    /// the left to the top again.
    fn edge(&self) -> Vec<Vec3> {
        let last = (self.rings.len() - 1) as f32;
        let at = |i: usize, side: f32| on_shell(self.rings, -side * self.open[i], i as f32 / last);
        let wide: Vec<usize> = (0..self.open.len())
            .filter(|&i| self.open[i] > 0.0)
            .collect();
        let (top, foot) = (wide[0] - 1, wide[wide.len() - 1] + 1);
        let mut out = vec![at(top, 0.0)];
        out.extend(wide.iter().map(|&i| at(i, 1.0)));
        out.push(at(foot, 0.0));
        out.extend(wide.iter().rev().map(|&i| at(i, -1.0)));
        out.push(at(top, 0.0));
        out
    }

    /// The place on it at the angle `a` and the height `y`, `proud` of it.
    fn at_height(&self, a: f32, y: f32, proud: f32) -> Vec3 {
        // Up from the hem, since a hood's peak may droop below its crown.
        let last = self.rings.len() - 1;
        let i = (1..last)
            .rev()
            .find(|&i| self.rings[i][0] >= y)
            .unwrap_or(1);
        let (hi, lo) = (self.rings[i], self.rings[i + 1]);
        let t = ((hi[0] - y) / (hi[0] - lo[0])).clamp(0.0, 1.0);
        let p = on_shell(self.rings, a, (i as f32 + t) / last as f32);
        p + Vec3::new(a.sin(), 0.0, -a.cos()) * proud
    }

    /// A thread of inlay round the opening, `away` from its edge and
    /// `proud` of the stuff there.
    fn threaded(&self, art: &mut Art, away: f32, proud: f32) {
        let edge = self.edge();
        let middle = edge.iter().sum::<Vec3>() / edge.len() as f32;
        // About how far it is from the middle of the head to the stuff.
        const HEAD: f32 = 0.08;
        thread(art, [20, 1], |u, v| {
            let p = curve(&edge, 1.0 - u);
            let from = Vec3::new(p.x, p.y - middle.y, 0.0).normalize_or(Vec3::Y);
            let off = from * (away + 0.0055 * (v - 0.5));
            let a = (p.x / HEAD).clamp(-1.0, 1.0).asin() + off.x / HEAD;
            self.at_height(a, p.y + off.y, proud)
        });
    }
}

/// A coif: a close hood of mail, only the face showing, spread over the
/// shoulders below; the edge round the face bound in leather and tied
/// under the chin.
fn coif(art: &mut Art) {
    let hood = Hood {
        rings: &[
            [0.222, 0.0, 0.0, 0.006],
            [0.214, 0.034, 0.038, 0.006],
            [0.194, 0.06, 0.068, 0.004],
            [0.172, 0.072, 0.082, 0.002],
            [0.142, 0.078, 0.088, 0.0],
            [0.108, 0.076, 0.086, 0.0],
            [0.08, 0.07, 0.078, 0.002],
            [0.058, 0.074, 0.08, 0.004],
            [0.03, 0.104, 0.1, 0.006],
            [0.0, 0.136, 0.124, 0.008],
        ],
        open: &[0.0, 0.0, 0.0, 0.42, 0.66, 0.7, 0.5, 0.0, 0.0, 0.0],
        dag: 0.012,
    };
    art.smooth(60.0, |a| {
        let rings = mail(0.42, 0.26, 1.0);
        let hem = gilded(a, rings);
        surf_by(
            a,
            [16, 9],
            |i| if i == 8 { hem } else { rings },
            |u, v| {
                // Drawn into soft folds where it spreads.
                let folds = 1.0 + 0.3 * (u * 5.0 * TAU).cos() * smooth_from(0.72, v);
                (hood.place(u, v, 16), folds * (1.12 - 0.3 * v))
            },
        );
        hood.lining(a, 8, (2, 7), Skin::Of(INSIDE));
        cord(a, 14, &hood.edge(), 0.0055, 4, Skin::Of(TAN));
    });
    hood.threaded(art, 0.0115, 0.0035);
    // The thong it is tied by.
    let knot = Vec3::new(0.0, 0.066, -0.084);
    for (x, y) in [(0.02, 0.028), (-0.012, 0.022)] {
        strip(
            art,
            2,
            &[
                knot,
                knot + Vec3::new(x * 0.6, -0.018, -0.014),
                Vec3::new(x, y, -0.108),
            ],
            0.0032,
            Vec3::NEG_Z,
            Skin::Of(TAN),
            1.0,
        );
    }
    if art.jewelled() {
        gem(art, 6, knot, Vec3::new(0.0, 0.1, -1.0), 0.0115);
    } else if art.fine(Rarity::Rare) {
        stud(art, knot, Vec3::NEG_Z, 0.0135, PLATE);
    } else {
        stud(art, knot, Vec3::NEG_Z, 0.007, TAN);
    }
}

/// 0 up to `from`, rising to 1 at 1.
fn smooth_from(from: f32, v: f32) -> f32 {
    ((v - from) / (1.0 - from)).clamp(0.0, 1.0)
}

/// A hood of supple hide, drawn up to a drooping peak behind, laced at the
/// throat over a short cape cut into points.
fn hood(art: &mut Art) {
    let hood = Hood {
        rings: &[
            [0.236, 0.0, 0.0, 0.118],
            [0.244, 0.016, 0.022, 0.086],
            [0.232, 0.042, 0.052, 0.042],
            [0.206, 0.066, 0.082, 0.01],
            [0.166, 0.08, 0.098, -0.002],
            [0.122, 0.08, 0.094, 0.0],
            [0.086, 0.07, 0.076, 0.004],
            [0.058, 0.09, 0.088, 0.006],
            [0.024, 0.128, 0.116, 0.008],
            [0.0, 0.142, 0.128, 0.01],
        ],
        open: &[0.0, 0.0, 0.0, 0.0, 0.62, 0.72, 0.34, 0.0, 0.0, 0.0],
        dag: 0.024,
    };
    art.smooth(60.0, |a| {
        hood.cover(a, 16, Skin::Of(HIDE), |u, v| {
            let folds = 1.0 + 0.35 * (u * 6.0 * TAU).cos() * smooth_from(0.6, v);
            let crease = 1.0 - 0.3 * (1.0 - ((v - 0.66).abs() * 9.0).min(1.0));
            folds * crease * (1.25 - 0.4 * v)
        });
        hood.lining(a, 8, (3, 7), Skin::Of(INSIDE));
    });
    let edge = hood.edge();
    art.smooth(60.0, |a| {
        // The opening's edge turned back on itself and sewn.
        surf(a, [12, 1], Skin::cut(cut::STITCH), |u, v| {
            let p = curve(&edge, 1.0 - u);
            let out = Vec3::new(p.x, 0.0, p.z - 0.03).normalize();
            let middle = Vec3::new(0.0, 0.142, p.z);
            let away = (p - middle).normalize_or(Vec3::Y);
            (p + out * 0.004 + away * (0.013 - 0.016 * v), 1.0)
        });
    });
    hood.threaded(art, 0.0185, 0.0035);
    // Laced down the throat.
    strip(
        art,
        3,
        &[
            Vec3::new(0.0, 0.088, -0.077),
            Vec3::new(0.0, 0.056, -0.088),
            Vec3::new(0.0, 0.016, -0.118),
        ],
        0.013,
        Vec3::NEG_Z,
        Skin::cut(piece_of(cut::LACING, 0.0, 0.0, 1.0, 0.5)),
        1.0,
    );
    clasp(
        art,
        6,
        Vec3::new(0.0, 0.074, -0.0835),
        Vec3::new(0.0, 0.2, -1.0),
        0.0195,
    );
}

/// A cowl: a scholar's deep hood of heavy wool, its brow standing out over
/// the face, lying in thick rolls round the neck, a worked band along its
/// edge.
fn cowl(art: &mut Art) {
    let hood = Hood {
        rings: &[
            [0.226, 0.0, 0.0, 0.03],
            [0.222, 0.038, 0.05, 0.02],
            [0.204, 0.068, 0.09, 0.0],
            [0.172, 0.086, 0.122, -0.012],
            [0.13, 0.09, 0.124, -0.008],
            [0.094, 0.088, 0.108, 0.0],
            [0.068, 0.112, 0.116, 0.004],
            [0.044, 0.108, 0.11, 0.004],
            [0.022, 0.134, 0.13, 0.004],
            [0.0, 0.126, 0.122, 0.004],
        ],
        open: &[0.0, 0.0, 0.34, 0.52, 0.6, 0.56, 0.0, 0.0, 0.0, 0.0],
        dag: 0.0,
    };
    art.smooth(70.0, |a| {
        hood.cover(a, 16, Skin::Of(PLUM), |u, v| {
            // The rolls at the neck lie in each other's shadow.
            let roll = 1.0 + 0.42 * (v * 9.0 * PI).cos() * smooth_from(0.5, v) * 1.6;
            let folds = 1.0 + 0.2 * (u * 4.0 * TAU + v * 5.0).cos();
            (roll * folds * 1.15).max(0.3)
        });
        hood.lining(a, 10, (1, 6), Skin::Of(INSIDE));
        // The band, worked along the wool either side of the face.
        for right in [true, false] {
            surf(
                a,
                [1, 6],
                Skin::Along(cut::HEM, Vec3::splat(0.95)),
                |u, v| {
                    let u = if right {
                        0.06 * u
                    } else {
                        1.0 - 0.06 * (1.0 - u)
                    };
                    let p = hood.place(u, lerp(1.0, 6.0, v) / 9.0, 16);
                    let out = Vec3::new(p.x, 0.4 * (p.y - 0.12), p.z).normalize();
                    (p + out * 0.0035, 1.0)
                },
            );
            // The thread follows the band on the side away from the face.
            thread(a, [1, 6], |u, v| {
                let u = if right {
                    lerp(0.066, 0.079, u)
                } else {
                    1.0 - lerp(0.079, 0.066, u)
                };
                let p = hood.place(u, lerp(1.0, 6.0, v) / 9.0, 16);
                p + Vec3::new(p.x, 0.4 * (p.y - 0.12), p.z).normalize() * 0.0035
            });
        }
    });
    // It is held shut at the throat.
    clasp(
        art,
        6,
        Vec3::new(0.0, 0.066, -0.1125),
        Vec3::new(0.0, 0.12, -1.0),
        0.021,
    );
}

/// An arming cap of boiled leather: a close skull sewn from gores, a
/// stitched band round it and flaps to tie down over the ears.
fn skullcap(art: &mut Art) {
    let skull: [Ring; 6] = [
        [0.166, 0.0, 0.0, 0.0],
        [0.161, 0.034, 0.04, 0.0],
        [0.142, 0.062, 0.072, 0.0],
        [0.114, 0.08, 0.092, 0.0],
        [0.084, 0.086, 0.099, 0.0],
        [0.062, 0.086, 0.099, 0.0],
    ];
    art.smooth(60.0, |a| {
        shell(a, 16, &skull, ROUND, Skin::Of(TAN), |a, v| {
            // Hollowed a little to each seam.
            let gore = (a * 2.0).cos().abs();
            (1.2 - 0.4 * v) * (0.72 + 0.3 * gore)
        });
        lining(
            a,
            8,
            &[[0.09, 0.08, 0.092, 0.0], [0.062, 0.084, 0.097, 0.0]],
            (4.6, 1.7),
            Skin::Of(INSIDE),
        );
        let band = bound(a, Skin::cut(cut::STITCH));
        banded(
            a,
            2,
            8,
            [[0.08, 0.0885, 0.1015, 0.0], [0.06, 0.0885, 0.1015, 0.0]],
            band,
        );
        thread_round(
            a,
            16,
            [[0.0915, 0.0872, 0.1003, 0.0], [0.0858, 0.0883, 0.1014, 0.0]],
        );
        // The seams, taped over: from brow to nape and from ear to ear.
        for across in [false, true] {
            let r = if across { 0.088 } else { 0.101 };
            let path: Vec<Vec3> = (0..=8)
                .map(|k| {
                    let t = PI * (0.09 + 0.82 * k as f32 / 8.0);
                    let (o, y) = (-r * t.cos(), 0.062 + 0.107 * t.sin().powf(0.9));
                    if across {
                        Vec3::new(o, y, 0.0)
                    } else {
                        Vec3::new(0.0, y, o)
                    }
                })
                .collect();
            surf(a, [1, 8], Skin::along(cut::STITCH), |u, v| {
                let p = curve(&path, v);
                let w = 0.008 * (1.0 - 2.0 * u);
                let side = if across { Vec3::Z } else { Vec3::NEG_X };
                (p - side * w, 1.0)
            });
        }
    });
    stud(art, Vec3::new(0.0, 0.166, 0.0), Vec3::Y, 0.011, PLATE);
    clasp(
        art,
        6,
        Vec3::new(0.0, 0.0735, -0.1025),
        Vec3::new(0.0, 0.1, -1.0),
        0.019,
    );
    // The flaps, and the thongs hanging from them.
    art.mirrored(|a| {
        a.smooth(60.0, |a| {
            surf_both(a, [3, 3], Skin::Of(TAN), Skin::Of(DARK_HIDE), |u, v| {
                let half = 0.42 * (1.0 - 0.75 * v * v);
                let a = PI / 2.0 + half * (1.0 - 2.0 * u);
                let r = 0.0895 - 0.004 * v;
                (
                    Vec3::new(r * a.sin(), lerp(0.066, 0.006, v), -(r + 0.012) * a.cos()),
                    1.05 - 0.3 * v,
                )
            });
        });
        strip(
            a,
            2,
            &[
                Vec3::new(0.0855, 0.02, -0.004),
                Vec3::new(0.09, 0.006, -0.012),
                Vec3::new(0.106, 0.001, -0.036),
            ],
            0.0035,
            Vec3::new(0.8, 0.6, 0.0),
            Skin::Of(DARK_HIDE),
            1.6,
        );
        stud(a, Vec3::new(0.0865, 0.024, -0.004), Vec3::X, 0.006, BRASS);
    });
}

/// A petty king's crown: a band of old gold set with dull stones, eight
/// points each with a pearl of it, and a cap of madder velvet inside.
fn crown(art: &mut Art) {
    const POINTS: usize = 8;
    // The band flares as it rises; every other corner of its top is a
    // point.
    let place = |u: f32, v: f32| {
        let k = (u * 16.0).round() as usize;
        let top = if k % 2 == 1 { 0.142 } else { 0.082 };
        let y = lerp(top, 0.0, v);
        let a = lerp(PI, -PI, u);
        let r = 0.09 + 0.16 * y * y / 0.14;
        Vec3::new(r * a.sin(), y, -r * a.cos())
    };
    // It is all fitting: the best of them are of better gold.
    let band = Skin::Of(Mat::new(layer::STEEL, 0.8, 0.55, 0.22)).fitted(art);
    art.smooth(30.0, |a| {
        surf_both(
            a,
            [16, 3],
            band,
            Skin::Of(Mat::new(layer::STEEL, 0.3, 0.2, 0.1)),
            |u, v| (place(u, v), 1.15 - 0.45 * (1.0 - (2.0 * v - 1.0).abs())),
        );
    });
    art.smooth(80.0, |a| {
        hoop_round(a, 16, [0.005, 0.091, 0.091, 0.0], 0.005, GOLD);
        let cap: [Ring; 4] = [
            [0.098, 0.0, 0.0, 0.0],
            [0.094, 0.048, 0.048, 0.0],
            [0.078, 0.08, 0.08, 0.0],
            [0.05, 0.088, 0.088, 0.0],
        ];
        shell(a, 12, &cap, ROUND, Skin::Of(MADDER), |a, v| {
            (1.15 - 0.5 * v) * (0.82 + 0.25 * (a * 6.0).cos())
        });
    });
    for k in 0..POINTS {
        let a = TAU * (k as f32 + 0.5) / POINTS as f32;
        let out = Vec3::new(a.sin(), 0.0, -a.cos());
        // A pearl on each point: low, so a few faces do.
        stud(art, out * 0.1125 + Vec3::Y * 0.139, Vec3::Y, 0.009, GOLD);
        let stone = if k % 2 == 0 {
            Mat::new(layer::PLAIN, 0.16, 0.014, 0.012)
        } else {
            Mat::new(layer::PLAIN, 0.025, 0.05, 0.11)
        };
        stud(art, out * 0.0915 + Vec3::Y * 0.034, out, 0.013, stone);
    }
    // The one stone that is not dull, over the brow, and the thread above
    // them all.
    gem(
        art,
        6,
        Vec3::new(0.0, 0.037, -0.0935),
        Vec3::new(0.0, 0.05, -1.0),
        0.0155,
    );
    thread(art, [16, 1], |u, v| {
        let (y, a) = (lerp(0.067, 0.061, v), lerp(PI, -PI, u));
        let r = 0.0925 + 0.16 * y * y / 0.14;
        Vec3::new(r * a.sin(), y, -r * a.cos())
    });
}
