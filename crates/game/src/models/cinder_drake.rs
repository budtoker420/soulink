//! The cinder drake: the Burning Deep's boss.
//!
//! A wyvern, very old and burnt through: two heavy hind legs, and two wings
//! it goes on the knuckles of, folded so that their fingers stand up beside
//! it like the piers of a ruined church with the skin between them in rags.
//! Between those hangs the rest of it: a gaunt ribbed trunk humped over its
//! shoulders, a long neck bent back on itself, a skull that is bare bone down
//! one side with a horn gone, and a tail curled round its feet. Somebody has
//! had it in irons and somebody has put a harpoon in it, and it has broken
//! both. It wears a patch of its own skin ([`crate::textures::cinder_drake`])
//! on every part.
//!
//! It has more that moves than the joints of the rest have room for: a neck
//! in two lengths, a jaw, a tail in three, and the four sheets of skin in
//! each wing, which are drawn out between the bones wherever those go
//! ([`Wyvern`]). What shows in the cracks of it, and burns in its mouth and
//! eyes, is a mesh of its own ([`cinder_drake_glow`]).

use super::{imp::light, *};
use crate::textures::cinder_drake as skin;

/// The drake's skin, untinted: its colour is all painted.
const SKIN: Mat = Mat::new(layer::SKIN_CINDER_DRAKE, 1.0, 1.0, 1.0);
const L: u32 = layer::SKIN_CINDER_DRAKE;
/// Where faces meet at less than this, the hide is rounded off.
const ROUND: f32 = 75.0;

/// The drake standing over its knuckles, its wings folded and its neck drawn
/// back.
pub(super) fn cinder_drake(art: &mut Art) {
    trunk(art);
    harpoon(art);
    neck(art);
    art.part(part::HEAD, |art| in_skull(art, head));
    art.part(part::JAW, |art| in_skull(art, |art| agape(art, jaw)));
    tail(art);
    for side in [part::RIGHT, part::LEFT] {
        arm(art, side);
        leg(art, side);
        wing(art, side);
    }
}

/// The joints of a wyvern that nothing else has.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wyvern {
    /// Where the neck leaves the trunk and where it bends; the head turns on
    /// the end of it, at [`Joints::neck`].
    pub neck: [Vec3; 2],
    /// Where the jaw is hinged.
    pub jaw: Vec3,
    /// Where each length of the tail begins.
    pub tail: [Vec3; 3],
    /// The tips of the wings' fingers as they are folded, the leading one
    /// first: the right wing's and then the left's. They turn on the wrist.
    pub fingers: [[Vec3; 3]; 2],
    /// Where the skin of each wing is rooted in the flank.
    pub flank: [Vec3; 2],
}

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// The drake's joints, as modelled: standing. The ankle is the ball of the
/// foot, as it goes on its toes; the hock is a bend in its shin.
pub(super) const CINDER_DRAKE: Joints = Joints {
    neck: v(0.0, 1.2, -0.45),
    waist: v(0.0, 0.62, 0.24),
    arms: [
        [v(0.16, 0.97, -0.1), v(0.38, 1.07, 0.06), WRIST],
        [v(-0.16, 0.97, -0.1), v(-0.38, 1.07, 0.06), across(WRIST)],
    ],
    legs: Some([
        [v(0.13, 0.62, 0.24), v(0.21, 0.4, 0.02), v(0.2, 0.055, 0.15)],
        [
            v(-0.13, 0.62, 0.24),
            v(-0.21, 0.4, 0.02),
            v(-0.2, 0.055, 0.15),
        ],
    ]),
};

const WRIST: Vec3 = v(0.4, 0.085, -0.22);

pub(super) const WYVERN: Wyvern = Wyvern {
    neck: [v(0.0, 0.94, -0.24), v(0.0, 1.02, -0.47)],
    jaw: v(0.0, 1.165, -0.465),
    tail: [
        v(0.0, 0.6, 0.36),
        v(-0.05, 0.29, 0.69),
        v(-0.3, 0.075, 0.76),
    ],
    fingers: [
        FINGERS,
        [across(FINGERS[0]), across(FINGERS[1]), across(FINGERS[2])],
    ],
    flank: [FLANK, across(FLANK)],
};

const FINGERS: [Vec3; 3] = [v(0.64, 1.0, 0.56), v(0.6, 1.4, 0.3), v(0.37, 1.4, 0.08)];
const FLANK: Vec3 = v(0.1, 0.62, 0.28);

/// `p` on the other side of the body.
const fn across(p: Vec3) -> Vec3 {
    v(-p.x, p.y, p.z)
}

/// How far the skull is tipped down as modelled, and how far its jaw hangs
/// open.
const SKULL_TIP: f32 = 0.35;
const AJAR: f32 = 0.13;

/// Where the fire comes out, in the drake's own model space as it is
/// modelled: between the jaws, near the front of them. The head carries it.
pub const DRAKE_MOUTH: Vec3 = v(0.0, 1.03, -0.76);

/// Runs `f`, which builds in the skull's own space (its neck at the origin,
/// its snout along -Z and its crown up), and sets what it built on the neck.
fn in_skull(art: &mut Art, f: impl FnOnce(&mut Art)) {
    art.transformed(skull_at(), f);
}

fn skull_at() -> Affine3A {
    Affine3A::from_rotation_translation(Quat::from_rotation_x(-SKULL_TIP), CINDER_DRAKE.neck)
}

/// Runs `f`, which builds the jaw as if it were shut, and lets it hang.
fn agape(art: &mut Art, f: impl FnOnce(&mut Art)) {
    let hinge = skull_at().inverse().transform_point3(WYVERN.jaw);
    let drop = Affine3A::from_translation(hinge)
        * Affine3A::from_rotation_x(-AJAR)
        * Affine3A::from_translation(-hinge);
    art.transformed(drop, f);
}

// ---------------------------------------------------------------------------
// Bodies.

/// One ring of a body: where its middle is, half its width, and how far it
/// stands out to the side the middle of its patch is on and to the other.
#[derive(Clone, Copy)]
struct Ring {
    at: Vec3,
    half: f32,
    near: f32,
    far: f32,
}

const fn ring(at: Vec3, half: f32, near: f32, far: f32) -> Ring {
    Ring {
        at,
        half,
        near,
        far,
    }
}

/// The same all round.
const fn round(at: Vec3, r: f32) -> Ring {
    ring(at, r, r, r)
}

/// A long body through its rings, wearing a patch wrapped round it: the
/// middle of the patch towards `face`, its seam on the far side, its top edge
/// at the first ring and its bottom one at the last. `square` is 1 for an
/// oval and less for something with corners.
struct Body<'a> {
    rings: &'a [Ring],
    face: Vec3,
    square: f32,
}

impl Body<'_> {
    /// The point `a` radians round from the middle of the patch on ring `i`.
    fn corner(&self, i: usize, a: f32) -> Vec3 {
        let last = self.rings.len() - 1;
        let way =
            (self.rings[(i + 1).min(last)].at - self.rings[i.saturating_sub(1)].at).normalize();
        let mid = (self.face - way * way.dot(self.face)).normalize();
        let side = mid.cross(way);
        let r = self.rings[i];
        let (s, c) = a.sin_cos();
        let blunt = |k: f32| k.signum() * k.abs().powf(self.square);
        let out = if c >= 0.0 { r.near } else { r.far };
        r.at + mid * (out * blunt(c)) + side * (r.half * blunt(s))
    }

    /// How far along each ring is, from 0 to 1.
    fn stations(&self) -> Vec<f32> {
        let mut gone = vec![0.0];
        for w in self.rings.windows(2) {
            gone.push(gone[gone.len() - 1] + w[0].at.distance(w[1].at));
        }
        let long = gone[gone.len() - 1];
        gone.iter().map(|g| g / long).collect()
    }

    /// The point of its surface `deg` round from the middle of the patch
    /// and `f` along it, and the way out of it there.
    fn at(&self, deg: f32, f: f32) -> (Vec3, Vec3) {
        let stations = self.stations();
        let i = stations
            .windows(2)
            .position(|w| f <= w[1])
            .unwrap_or(stations.len() - 2);
        let k = ((f - stations[i]) / (stations[i + 1] - stations[i])).clamp(0.0, 1.0);
        let p = |deg: f32| {
            let a = deg.to_radians();
            self.corner(i, a).lerp(self.corner(i + 1, a), k)
        };
        let middle = self.rings[i].at.lerp(self.rings[i + 1].at, k);
        let along = self.rings[i + 1].at - self.rings[i].at;
        let out = along.cross(p(deg + 8.0) - p(deg - 8.0)).normalize();
        let at = p(deg);
        (
            at,
            if out.dot(at - middle) < 0.0 {
                -out
            } else {
                out
            },
        )
    }

    /// The same on it as it is built with `columns` faces round, which are
    /// flat: what lies along it goes from corner to corner as they do.
    fn on(&self, columns: usize, deg: f32, f: f32) -> (Vec3, Vec3) {
        let wide = 360.0 / columns as f32;
        let k = (deg / wide).floor();
        let [a, b] = [k, k + 1.0].map(|k| self.at(k * wide, f));
        let t = deg / wide - k;
        (a.0.lerp(b.0, t), a.1.lerp(b.1, t).normalize())
    }

    /// Builds it, `columns` faces round.
    fn build(&self, art: &mut Art, rect: Rect, columns: usize) {
        let stations = self.stations();
        let angle = |k: usize| TAU * k as f32 / columns as f32 - PI;
        let place = |i: usize, k: usize| {
            (
                self.corner(i, angle(k)),
                [k as f32 / columns as f32, stations[i]],
            )
        };
        art.smooth(ROUND, |art| {
            for i in 0..self.rings.len() - 1 {
                let heart = self.rings[i].at.lerp(self.rings[i + 1].at, 0.5);
                for k in 0..columns {
                    let [a, b] = [place(i, k), place(i, k + 1)];
                    let [c, d] = [place(i + 1, k), place(i + 1, k + 1)];
                    for corners in [[a, b, d], [a, d, c]] {
                        papered(art, rect, corners, |middle| middle - heart);
                    }
                }
            }
        });
    }
}

/// One triangle with each corner's place on `rect`, turned to face the way
/// `out` gives for its middle.
fn papered(
    art: &mut Art,
    rect: Rect,
    [a, b, c]: [(Vec3, [f32; 2]); 3],
    out: impl Fn(Vec3) -> Vec3,
) {
    let n = (b.0 - a.0).cross(c.0 - a.0);
    let middle = (a.0 + b.0 + c.0) / 3.0;
    let (b, c) = if n.dot(out(middle)) < 0.0 {
        (c, b)
    } else {
        (b, c)
    };
    let first = art.mesh.vertices.len();
    art.tri(a.0, b.0, c.0, SKIN);
    for (vertex, (_, [s, t])) in art.mesh.vertices[first..].iter_mut().zip([a, b, c]) {
        vertex.uv = rect.uv(s, t);
    }
}

/// A thing bent along `path` and thinning to nothing, wearing `rect` along
/// it.
fn bent(art: &mut Art, path: &[(Vec3, f32)], sides: usize, rect: Rect) {
    let line: Vec<Vec3> = path.iter().map(|p| p.0).collect();
    let rings: Vec<(Vec3, f32, f32)> = path.iter().map(|&(p, r)| (p, r, r)).collect();
    // Off any axis it might run along.
    let hint = v(0.31, 0.2, 0.93);
    art.smooth(ROUND, |art| {
        along_path(art, L, rect, &line, Vec3::Y, |art| {
            art.sweep(&rings, sides, 0.4, hint, false, SKIN);
        });
    });
}

/// A spike from `base` along `way`, `r` thick at its root and open there, as
/// it is buried: a tooth, a claw, a shard of crust.
fn spike(art: &mut Art, base: Vec3, way: Vec3, r: f32, sides: usize, rect: Rect) {
    along_path(art, L, rect, &[base, base + way], v(0.3, 0.9, 0.3), |art| {
        art.tube(base, base + way, r, 0.0, sides, SKIN);
    });
}

// ---------------------------------------------------------------------------
// The trunk.

/// The trunk's rings, from under the tail to the root of the neck: the belly
/// is the middle of the patch.
const TRUNK: [Ring; 9] = [
    ring(v(0.0, 0.58, 0.44), 0.045, 0.045, 0.05),
    ring(v(0.0, 0.62, 0.33), 0.115, 0.1, 0.1),
    ring(v(0.0, 0.67, 0.2), 0.135, 0.11, 0.115),
    // Starved in at the loins.
    ring(v(0.0, 0.74, 0.1), 0.122, 0.09, 0.11),
    // The ribs, deep and narrow, with a keel to them.
    ring(v(0.0, 0.81, 0.01), 0.18, 0.18, 0.13),
    ring(v(0.0, 0.875, -0.08), 0.212, 0.25, 0.155),
    ring(v(0.0, 0.92, -0.16), 0.198, 0.24, 0.155),
    ring(v(0.0, 0.94, -0.23), 0.145, 0.16, 0.12),
    ring(v(0.0, 0.94, -0.29), 0.08, 0.09, 0.08),
];

/// How many faces round the trunk and the neck are.
const TRUNK_SIDES: usize = 10;
const NECK_SIDES: usize = 8;

/// The way its belly looks: down.
const BELLY: Vec3 = Vec3::NEG_Y;

fn trunk_body() -> Body<'static> {
    Body {
        rings: &TRUNK,
        face: BELLY,
        square: 0.9,
    }
}

/// The trunk, the humps of its shoulders, and the crest of broken crust
/// down its spine.
fn trunk(art: &mut Art) {
    trunk_body().build(art, skin::TORSO, TRUNK_SIDES);
    // No two alike, and one gone.
    for (f, long, lean) in [
        (0.16, 0.06, 0.02),
        (0.28, 0.085, -0.02),
        (0.4, 0.075, 0.025),
        (0.52, 0.12, -0.01),
        (0.63, 0.15, 0.03),
        (0.73, 0.1, -0.035),
        (0.84, 0.12, 0.015),
    ] {
        let (at, out) = trunk_body().at(180.0, f);
        shard(art, at - out * 0.02, out, long + 0.02, lean);
    }
    for (deg, f, long) in [
        (142.0, 0.56, 0.08),
        (-146.0, 0.66, 0.09),
        (138.0, 0.76, 0.06),
    ] {
        let (at, out) = trunk_body().at(deg, f);
        shard(art, at - out * 0.02, out, long + 0.02, 0.0);
    }
}

/// A shard of crust standing out of the hide along `out` and laid back
/// towards the tail, `lean` over to one side.
fn shard(art: &mut Art, at: Vec3, out: Vec3, long: f32, lean: f32) {
    let way = (out + v(lean * 6.0, 0.0, 0.75)).normalize() * long;
    spike(art, at, way, 0.012 + 0.17 * long, 4, skin::HORN);
}

/// A harpoon broken off in its left shoulder: the socket of the iron still
/// showing, and the stump of the shaft.
fn harpoon(art: &mut Art) {
    let (at, _) = trunk_body().at(-150.0, 0.6);
    let way = v(-0.32, 0.86, 0.4).normalize();
    let lay = |art: &mut Art, rect, a: Vec3, b: Vec3, f: &dyn Fn(&mut Art)| {
        along_path(art, L, rect, &[a, b], Vec3::X, f);
    };
    let (sunk, mouth) = (at - way * 0.05, at + way * 0.085);
    lay(art, skin::IRON, sunk, mouth, &|art| {
        art.tube(sunk, mouth, 0.012, 0.021, 6, SKIN);
    });
    let stump = mouth + way * 0.17;
    lay(art, skin::WOOD, mouth, stump, &|art| {
        art.tube(mouth - way * 0.01, stump, 0.0155, 0.014, 5, SKIN);
    });
    // Splintered where it went.
    for (x, z, long) in [(0.006, 0.0, 0.07), (-0.005, 0.005, 0.045)] {
        spike(
            art,
            stump + v(x, -0.004, z),
            (way + v(4.0 * x, 0.0, 0.0)) * long,
            0.0085,
            3,
            skin::WOOD,
        );
    }
    // A barb of the head come out again through the hide.
    let (barb, out) = trunk_body().at(-118.0, 0.56);
    spike(
        art,
        barb - out * 0.01,
        (out + v(0.0, 0.7, 0.5)).normalize() * 0.075,
        0.014,
        3,
        skin::IRON,
    );
}

// ---------------------------------------------------------------------------
// The neck and the tail.

/// The neck's two lengths, the throat the middle of the patch: each goes on
/// a little into the next, so that no gap opens where it bends.
const NECK: [[Ring; 5]; 2] = [
    [
        ring(v(0.0, 0.935, -0.2), 0.05, 0.06, 0.05),
        ring(v(0.0, 0.935, -0.26), 0.102, 0.128, 0.094),
        ring(v(0.0, 0.965, -0.36), 0.088, 0.106, 0.084),
        ring(v(0.0, 1.01, -0.455), 0.077, 0.086, 0.078),
        ring(v(0.0, 1.06, -0.51), 0.03, 0.03, 0.03),
    ],
    [
        ring(v(0.0, 0.975, -0.45), 0.03, 0.03, 0.03),
        ring(v(0.0, 1.02, -0.485), 0.074, 0.075, 0.077),
        ring(v(0.0, 1.1, -0.495), 0.067, 0.069, 0.073),
        ring(v(0.0, 1.17, -0.475), 0.063, 0.07, 0.067),
        ring(v(0.0, 1.225, -0.44), 0.04, 0.03, 0.045),
    ],
];

fn neck_body(n: usize) -> Body<'static> {
    Body {
        rings: &NECK[n],
        // The throat: under the first length and in front of the second.
        face: v(0.0, -0.6, -0.8),
        square: 1.0,
    }
}

/// The neck, its crest, and the collar it was chained by with what is left
/// of the chain.
fn neck(art: &mut Art) {
    for (n, spines) in [
        [(0.3, 0.1, 0.02), (0.52, 0.075, -0.03), (0.72, 0.09, 0.01)],
        [(0.3, 0.085, -0.02), (0.55, 0.06, 0.03), (0.78, 0.07, 0.0)],
    ]
    .into_iter()
    .enumerate()
    {
        art.part(part::NECK + n, |art| {
            neck_body(n).build(art, skin::NECK, NECK_SIDES);
            for (f, long, lean) in spines {
                let (at, out) = neck_body(n).at(180.0, f);
                shard(art, at - out * 0.015, out, long, lean);
            }
            if n == 0 {
                collar(art);
            }
        });
    }
}

/// An iron collar, worked down loose to the root of the neck, and three
/// links hanging off it.
fn collar(art: &mut Art) {
    let (at, way) = (v(0.0, 0.94, -0.305), v(0.0, 0.42, -0.9).normalize());
    let edge =
        |along: f32, more: f32| ring(at + way * along, 0.108 + more, 0.126 + more, 0.1 + more);
    let rings = [
        edge(-0.021, -0.012),
        edge(-0.02, 0.008),
        edge(0.02, 0.012),
        edge(0.021, -0.012),
    ];
    let hoop = Body {
        rings: &rings,
        face: BELLY,
        square: 1.0,
    };
    let corner = |i: usize, k: usize| {
        let a = TAU * k as f32 / 8.0;
        (hoop.corner(i, a), [k as f32 / 8.0, i as f32 / 3.0])
    };
    for i in 0..3 {
        let heart = at + way * [-0.04, 0.0, 0.04][i];
        for k in 0..8 {
            let [a, b] = [corner(i, k), corner(i, k + 1)];
            let [c, d] = [corner(i + 1, k), corner(i + 1, k + 1)];
            for corners in [[a, b, d], [a, d, c]] {
                // Its two rims face along the neck and not out from it.
                papered(art, skin::IRON, corners, |middle| match i {
                    1 => middle - heart,
                    _ => heart - at,
                });
            }
        }
    }
    // The links, every other one edge on, the last of them torn open.
    let mut y = 0.82;
    for (i, (r, drift)) in [(0.03, 0.0), (0.031, 0.006), (0.032, -0.004)]
        .into_iter()
        .enumerate()
    {
        let centre = v(0.02 + drift, y, -0.338);
        let turn = Quat::from_rotation_y(if i % 2 == 0 { 0.25 } else { 1.7 })
            * Quat::from_rotation_x(PI / 2.0);
        let set = Affine3A::from_rotation_translation(turn, centre);
        art.transformed(set, |art| {
            fill(art, skin::IRON, |art| {
                art.hoop(Vec3::ZERO, Vec2::new(0.62 * r, r), 0.0085, 5, 3, SKIN);
            });
        });
        y -= 1.45 * r;
    }
}

/// Runs `f` and lays `rect` flat over whatever it built, for small things
/// all of one stuff.
fn fill(art: &mut Art, rect: Rect, f: impl FnOnce(&mut Art)) {
    let r = 0.05;
    art.projected(
        L,
        rect,
        v(-r, r, r),
        v(2.0 * r, 0.0, 0.0),
        v(0.0, -r, -2.0 * r),
        f,
    );
}

/// The tail's three lengths, the top of it the middle of the patch: down
/// from the hips, along the floor behind it and round to its left, with a
/// blade of slag at the end.
const TAIL: [[Ring; 5]; 3] = [
    [
        round(v(0.0, 0.64, 0.3), 0.04),
        ring(v(0.0, 0.585, 0.4), 0.096, 0.09, 0.084),
        ring(v(-0.01, 0.48, 0.53), 0.078, 0.076, 0.07),
        ring(v(-0.035, 0.36, 0.63), 0.063, 0.063, 0.058),
        round(v(-0.07, 0.235, 0.725), 0.025),
    ],
    [
        round(v(-0.03, 0.34, 0.65), 0.025),
        ring(v(-0.06, 0.265, 0.7), 0.056, 0.056, 0.053),
        ring(v(-0.13, 0.155, 0.755), 0.044, 0.044, 0.042),
        ring(v(-0.23, 0.087, 0.78), 0.039, 0.039, 0.037),
        round(v(-0.345, 0.055, 0.755), 0.018),
    ],
    [
        round(v(-0.24, 0.085, 0.775), 0.018),
        ring(v(-0.32, 0.06, 0.755), 0.034, 0.034, 0.034),
        ring(v(-0.44, 0.042, 0.655), 0.027, 0.027, 0.026),
        ring(v(-0.505, 0.035, 0.5), 0.02, 0.02, 0.02),
        round(v(-0.5, 0.035, 0.33), 0.004),
    ],
];

fn tail(art: &mut Art) {
    let ridge = [
        [(0.3, 0.09), (0.55, 0.075), (0.8, 0.06)],
        [(0.32, 0.06), (0.58, 0.055), (0.8, 0.04)],
        [(0.25, 0.045), (0.45, 0.035), (0.62, 0.03)],
    ];
    for (n, rings) in TAIL.iter().enumerate() {
        art.part(part::TAIL + n, |art| {
            let body = Body {
                rings,
                face: v(0.0, 0.9, 0.45),
                square: 1.0,
            };
            body.build(art, skin::TAIL, 6);
            for (f, long) in ridge[n] {
                let (at, out) = body.at(0.0, f);
                let i = (f * 4.0) as usize;
                let back = (rings[i + 1].at - rings[i].at).normalize();
                let way = (out + back * 0.8).normalize() * (long + 0.015);
                spike(
                    art,
                    at - out * 0.012,
                    way,
                    0.01 + 0.16 * long,
                    4,
                    skin::HORN,
                );
            }
            if n == 2 {
                // The blade: a long flake and a broken one across it.
                let tip = v(-0.5, 0.035, 0.38);
                for (way, r) in [
                    (v(0.035, 0.05, -0.19), 0.026),
                    (v(-0.055, 0.06, -0.07), 0.017),
                    (v(0.075, 0.025, -0.05), 0.019),
                ] {
                    spike(art, tip, way, r, 4, skin::HORN);
                }
            }
        });
    }
}

// ---------------------------------------------------------------------------
// The head, in the skull's own space.

/// The skull's rings, nape to nose: the crown is the middle of the patch.
const SKULL: [Ring; 10] = [
    round(v(0.0, 0.01, 0.06), 0.02),
    ring(v(0.0, 0.01, 0.03), 0.052, 0.045, 0.04),
    // The hinges of the jaw.
    ring(v(0.0, 0.012, -0.03), 0.086, 0.066, 0.04),
    // The brow, over the eyes.
    ring(v(0.0, 0.012, -0.09), 0.083, 0.076, 0.038),
    ring(v(0.0, 0.01, -0.15), 0.066, 0.056, 0.034),
    ring(v(0.0, 0.006, -0.215), 0.051, 0.038, 0.029),
    ring(v(0.0, 0.004, -0.3), 0.043, 0.031, 0.027),
    // The nose, swollen round its holes.
    ring(v(0.0, 0.004, -0.38), 0.048, 0.039, 0.03),
    ring(v(0.0, 0.0, -0.43), 0.038, 0.03, 0.03),
    ring(v(0.0, -0.008, -0.462), 0.012, 0.01, 0.014),
];

/// The jaw's rings, hinge to chin, shut: its underside is the middle of the
/// patch.
const JAW: [Ring; 6] = [
    ring(v(0.0, -0.045, 0.0), 0.05, 0.02, 0.012),
    ring(v(0.0, -0.052, -0.05), 0.079, 0.036, 0.016),
    ring(v(0.0, -0.05, -0.15), 0.06, 0.036, 0.013),
    ring(v(0.0, -0.046, -0.28), 0.04, 0.026, 0.01),
    ring(v(0.0, -0.045, -0.39), 0.038, 0.032, 0.011),
    ring(v(0.0, -0.046, -0.435), 0.014, 0.018, 0.006),
];

fn skull_body() -> Body<'static> {
    Body {
        rings: &SKULL,
        face: Vec3::Y,
        square: 0.72,
    }
}

/// Half the width of `rings` at `z`, and the height of the biting edge.
fn rim(rings: &[Ring], z: f32) -> (f32, f32) {
    let i = rings
        .windows(2)
        .position(|w| z >= w[1].at.z)
        .unwrap_or(rings.len() - 2);
    let (a, b) = (rings[i], rings[i + 1]);
    let f = ((z - a.at.z) / (b.at.z - a.at.z)).clamp(0.0, 1.0);
    let edge = |r: Ring| r.at.y - 0.5 * r.far;
    (
        a.half + (b.half - a.half) * f,
        edge(a) + (edge(b) - edge(a)) * f,
    )
}

/// The skull: long, flat and narrow in the snout, heavy behind the eyes. Two
/// great horns sweep back from it, the left one snapped short, with lesser
/// ones at the cheeks, and its teeth are what a hundred years have left.
fn head(art: &mut Art) {
    skull_body().build(art, skin::SKULL, 10);
    // The horns: this one whole.
    bent(
        art,
        &[
            (v(0.048, 0.05, -0.015), 0.034),
            (v(0.085, 0.092, 0.07), 0.029),
            (v(0.118, 0.1, 0.17), 0.0215),
            (v(0.122, 0.084, 0.27), 0.0135),
            (v(0.096, 0.09, 0.355), 0.0),
        ],
        6,
        skin::HORN,
    );
    // This one gone at the second ring, a splinter of it standing.
    let stump = [
        (v(-0.048, 0.05, -0.015), 0.034),
        (v(-0.088, 0.092, 0.07), 0.029),
        (v(-0.108, 0.1, 0.115), 0.0245),
        (v(-0.112, 0.097, 0.117), 0.0),
    ];
    bent(art, &stump, 6, skin::HORN);
    spike(
        art,
        v(-0.117, 0.105, 0.105),
        v(-0.012, 0.008, 0.06),
        0.0125,
        3,
        skin::HORN,
    );
    for (base, way, r) in [
        // Out of the corners of the cheeks, back and down.
        (v(0.076, 0.0, -0.01), v(0.06, -0.012, 0.11), 0.018),
        (v(-0.076, 0.0, -0.01), v(-0.075, 0.0, 0.085), 0.018),
        (v(0.07, 0.038, 0.0), v(0.07, 0.03, 0.08), 0.013),
        (v(-0.066, 0.04, 0.0), v(-0.045, 0.03, 0.095), 0.013),
        // Knobs along the snout.
        (v(0.004, 0.035, -0.2), v(-0.004, 0.036, 0.018), 0.013),
        (v(-0.003, 0.036, -0.375), v(0.004, 0.04, 0.016), 0.014),
    ] {
        spike(art, base, way, r, 4, skin::HORN);
    }
    // The brow: a ledge of crust over each eye, hooked at its front.
    art.mirrored(|art| {
        bent(
            art,
            &[
                (v(0.034, 0.055, -0.178), 0.006),
                (v(0.064, 0.064, -0.142), 0.0155),
                (v(0.084, 0.058, -0.085), 0.0165),
                (v(0.092, 0.052, -0.015), 0.0),
            ],
            4,
            skin::HORN,
        );
    });
    // The back of the throat.
    let gullet = [
        v(0.062, -0.012, -0.05),
        v(-0.062, -0.012, -0.05),
        v(-0.05, -0.1, -0.02),
        v(0.05, -0.1, -0.02),
    ];
    for [a, b, c] in [[0, 1, 2], [0, 2, 3]] {
        let corner = |i: usize| {
            let p: Vec3 = gullet[i];
            (p, [0.5 - p.x / 0.13, -(p.y + 0.012) / 0.09])
        };
        papered(art, skin::MOUTH, [corner(a), corner(b), corner(c)], |_| {
            Vec3::NEG_Z
        });
    }
    // Teeth: where along the jaw, how long, how far they lean forward. The
    // gaps are teeth it has lost.
    for (side, row) in [
        (
            1.0,
            [
                (-0.442, 0.034, 0.2),
                (-0.41, 0.055, 0.1),
                (-0.372, 0.03, -0.1),
                (-0.345, 0.044, 0.05),
                (-0.29, 0.024, 0.1),
                (-0.255, 0.04, -0.15),
                (-0.2, 0.034, -0.2),
                (-0.16, 0.02, 0.0),
            ],
        ),
        (
            -1.0,
            [
                (-0.436, 0.044, 0.1),
                (-0.405, 0.03, 0.2),
                (-0.36, 0.057, 0.0),
                (-0.32, 0.026, -0.15),
                (-0.292, 0.042, 0.1),
                (-0.235, 0.036, 0.0),
                (-0.21, 0.02, 0.15),
                (-0.165, 0.032, -0.1),
            ],
        ),
    ] {
        for (z, long, lean) in row {
            let (half, edge) = rim(&SKULL, z);
            let base = v(side * 0.86 * half, edge + 0.004, z);
            let way = v(side * 0.12, -1.0, -lean) * long;
            spike(art, base, way, 0.0052 + 0.075 * long, 3, skin::CLAW);
        }
    }
}

/// The lower jaw, with its own teeth standing up outside the lip and a beard
/// of spikes at the corners.
fn jaw(art: &mut Art) {
    Body {
        rings: &JAW,
        face: Vec3::NEG_Y,
        square: 0.8,
    }
    .build(art, skin::JAW, 7);
    for (side, row) in [
        (
            1.0,
            [
                (-0.425, 0.05),
                (-0.385, 0.028),
                (-0.33, 0.04),
                (-0.27, 0.036),
                (-0.225, 0.022),
                (-0.18, 0.034),
            ],
        ),
        (
            -1.0,
            [
                (-0.42, 0.03),
                (-0.39, 0.052),
                (-0.345, 0.026),
                (-0.305, 0.03),
                (-0.25, 0.042),
                (-0.19, 0.024),
            ],
        ),
    ] {
        for (z, long) in row {
            let (half, edge) = rim(&JAW, z);
            let base = v(side * 0.9 * half, edge + 0.004, z);
            let way = v(side * 0.16, 1.0, 0.05) * long;
            spike(art, base, way, 0.0052 + 0.07 * long, 3, skin::CLAW);
        }
    }
    for (base, way, r) in [
        (v(0.066, -0.066, -0.045), v(0.045, -0.055, 0.07), 0.016),
        (v(-0.066, -0.066, -0.045), v(-0.03, -0.06, 0.05), 0.016),
        (v(0.012, -0.075, -0.385), v(0.01, -0.05, 0.03), 0.014),
        (v(-0.02, -0.075, -0.33), v(-0.012, -0.034, 0.03), 0.011),
    ] {
        spike(art, base, way, r, 4, skin::HORN);
    }
}

// ---------------------------------------------------------------------------
// The limbs.

/// The wing's arm on `side`: a great knot of shoulder, a short upper arm and
/// a very long forearm down to the knuckles it goes on.
fn arm(art: &mut Art, side: usize) {
    let [shoulder, elbow, wrist] = CINDER_DRAKE.arms[side];
    let sx = if side == part::RIGHT { 1.0 } else { -1.0 };
    let out = v(sx, 0.0, 0.0);
    art.part(part::arm(side), |art| {
        let way = (elbow - shoulder).normalize();
        let rings = [
            round(shoulder - v(sx * 0.1, 0.03, 0.02), 0.03),
            ring(shoulder - way * 0.05, 0.128, 0.108, 0.118),
            ring(shoulder.lerp(elbow, 0.3), 0.118, 0.098, 0.104),
            ring(shoulder.lerp(elbow, 0.75), 0.08, 0.07, 0.072),
            round(elbow + way * 0.055, 0.02),
        ];
        Body {
            rings: &rings,
            face: v(sx * 0.2, 1.0, -0.4),
            square: 1.0,
        }
        .build(art, skin::HIDE, 7);
    });
    art.part(part::forearm(side), |art| {
        let way = (wrist - elbow).normalize();
        let rings = [
            round(elbow - way * 0.045, 0.02),
            ring(elbow, 0.066, 0.066, 0.06),
            ring(elbow.lerp(wrist, 0.18), 0.07, 0.06, 0.074),
            ring(elbow.lerp(wrist, 0.5), 0.047, 0.043, 0.054),
            ring(elbow.lerp(wrist, 0.84), 0.037, 0.035, 0.038),
            ring(wrist, 0.05, 0.046, 0.044),
            round(v(wrist.x, 0.006, wrist.z - 0.01), 0.03),
        ];
        Body {
            rings: &rings,
            face: out,
            square: 1.0,
        }
        .build(art, skin::HIDE, 6);
        // The point of the elbow, and crust broken out of the forearm.
        for (f, dir, long, r) in [
            (0.0, v(sx * 0.25, 0.85, 0.5), 0.15, 0.036),
            (0.2, v(sx * 0.7, 0.35, -0.5), 0.075, 0.022),
            (0.36, v(sx * 0.4, 0.5, -0.8), 0.06, 0.018),
        ] {
            let at = elbow.lerp(wrist, f) + dir * 0.02;
            spike(art, at, dir.normalize() * long, r, 4, skin::HORN);
        }
        // Three fingers it has left to walk on, hooked into the floor.
        for (turn, long) in [(-0.75, 0.11), (0.05, 0.135), (0.85, 0.115)] {
            let ahead = v(sx * f32::sin(turn), 0.0, -f32::cos(turn));
            let base = v(wrist.x, 0.06, wrist.z) + ahead * 0.02;
            claw(art, base, ahead, long, 0.027);
        }
    });
}

/// A toe from `base` going `ahead` along the floor, `long` to the knuckle
/// its claw is on: arched up, and the claw hooked down to the stone.
fn claw(art: &mut Art, base: Vec3, ahead: Vec3, long: f32, r: f32) {
    let knuckle = base + ahead * (0.62 * long) + Vec3::Y * 0.018;
    let end = v(0.0, 0.036, 0.0) + (base + ahead * long) * v(1.0, 0.0, 1.0);
    bent(
        art,
        &[
            (base, 0.95 * r),
            (knuckle, r),
            (end, 0.72 * r),
            (end + ahead * 0.012, 0.0),
        ],
        4,
        skin::TOE,
    );
    let root = end - ahead * 0.012 + Vec3::Y * 0.006;
    let tip = (end + ahead * 0.085) * v(1.0, 0.0, 1.0);
    spike(art, root, tip - root, 0.68 * r, 4, skin::CLAW);
}

/// The leg on `side`: a haunch like a bull's, a shin that goes back to the
/// hock and comes forward again, and four clawed toes.
fn leg(art: &mut Art, side: usize) {
    let [hip, knee, ball] = CINDER_DRAKE.legs.expect("the drake has legs")[side];
    let sx = if side == part::RIGHT { 1.0 } else { -1.0 };
    let out = v(sx, 0.0, 0.0);
    art.part(part::thigh(side), |art| {
        let way = (knee - hip).normalize();
        let rings = [
            round(hip - way * 0.12 - out * 0.03, 0.03),
            ring(hip - way * 0.04, 0.13, 0.09, 0.085),
            ring(hip.lerp(knee, 0.3), 0.142, 0.1, 0.085),
            ring(hip.lerp(knee, 0.7), 0.102, 0.075, 0.066),
            ring(knee, 0.066, 0.056, 0.052),
            round(knee + way * 0.045, 0.012),
        ];
        Body {
            rings: &rings,
            face: out,
            square: 1.0,
        }
        .build(art, skin::HIDE, 7);
    });
    art.part(part::shin(side), |art| {
        let hock = v(knee.x - 0.004 * sx, 0.2, 0.262);
        let rings = [
            round(knee + v(0.0, 0.03, -0.03), 0.02),
            ring(knee, 0.062, 0.054, 0.052),
            ring(knee.lerp(hock, 0.4), 0.066, 0.053, 0.048),
            ring(knee.lerp(hock, 0.85), 0.038, 0.036, 0.034),
            ring(hock + v(0.0, -0.035, 0.0), 0.034, 0.032, 0.03),
            ring(hock.lerp(ball, 0.6), 0.032, 0.036, 0.034),
            ring(ball, 0.034, 0.05, 0.046),
            round(ball + v(0.0, -0.035, -0.03), 0.02),
        ];
        Body {
            rings: &rings,
            face: out,
            square: 1.0,
        }
        .build(art, skin::HIDE, 6);
        spike(
            art,
            hock + v(0.0, -0.01, 0.015),
            v(0.02 * sx, 0.07, 0.075),
            0.022,
            4,
            skin::HORN,
        );
        spike(
            art,
            knee + v(0.0, 0.0, -0.025),
            v(0.02 * sx, 0.05, -0.065),
            0.026,
            4,
            skin::HORN,
        );
        for (turn, long) in [(-0.55, 0.1), (0.05, 0.125), (0.65, 0.105)] {
            let ahead = v(sx * f32::sin(turn), 0.0, -f32::cos(turn));
            claw(art, ball + ahead * 0.015, ahead, long, 0.031);
        }
        claw(art, ball + v(0.0, -0.01, 0.02), Vec3::Z, 0.045, 0.024);
    });
}

// ---------------------------------------------------------------------------
// The wings.

/// The wing on `side`: a finger's bone down one edge of each of three
/// sheets of skin, and a fourth under the arm. Every sheet is a part that
/// is drawn out between its corners by the pose, so they are modelled folded
/// and the bones are drawn thin the way that they will be widened.
fn wing(art: &mut Art, side: usize) {
    let [shoulder, _, wrist] = CINDER_DRAKE.arms[side];
    let [first, second, third] = WYVERN.fingers[side];
    let flank = WYVERN.flank[side];
    let right = side == part::RIGHT;
    // The two wings are not torn alike.
    let sheets = [
        (first, second, 0.42, 0.4),
        (second, third, 0.3, 0.33),
        (third, flank, 0.75, 0.55),
        (shoulder, flank, 0.0, 0.42),
    ];
    for (n, (near, far, thin, sag)) in sheets.into_iter().enumerate() {
        let rect = match (n, right) {
            (3, _) => skin::FLANK_WEB,
            (0 | 2, true) | (1, false) => skin::WEBS[0],
            _ => skin::WEBS[1],
        };
        art.part(part::web(n, side), |art| {
            sheet_of(art, [wrist, near, far], sag, rect);
            if n < 3 {
                finger(art, wrist, near, far, thin);
            }
        });
    }
}

/// A sheet of wing skin from the corner `wrist` between its edges to `near`
/// and `far`: slack, its free edge cut `sag` of the way in between them.
/// Its holes are painted.
fn sheet_of(art: &mut Art, [wrist, near, far]: [Vec3; 3], sag: f32, rect: Rect) {
    const ALONG: usize = 3;
    const ACROSS: usize = 3;
    let (a, b) = (near - wrist, far - wrist);
    let n = a.cross(b).normalize();
    let place = |i: usize, k: usize| {
        let (t, u) = (
            0.04 + 0.96 * i as f32 / ALONG as f32,
            k as f32 / ACROSS as f32,
        );
        let cut = 1.0 - sag * (PI * u).sin();
        // It hangs slack: more the further out, and pleated.
        let slack = 0.05 * t * (PI * u).sin() * if k % 2 == 1 { 1.0 } else { -0.4 };
        (wrist + a.lerp(b, u) * (t * cut) + n * slack, [t, u])
    };
    for face in [n, -n] {
        art.smooth(60.0, |art| {
            for i in 0..ALONG {
                for k in 0..ACROSS {
                    let [p, q] = [place(i, k), place(i, k + 1)];
                    let [r, s] = [place(i + 1, k), place(i + 1, k + 1)];
                    for corners in [[p, q, s], [p, s, r]] {
                        papered(art, rect, corners, |_| face);
                    }
                }
            }
        });
    }
}

/// A finger's long bone from the wrist to its `tip`, bowed a little and
/// knuckled twice, ending in a hook past the skin. `thin` is how much of its
/// thickness it has the way the sheet beside it is drawn out.
fn finger(art: &mut Art, wrist: Vec3, tip: Vec3, far: Vec3, thin: f32) {
    let (along, n) = (tip - wrist, (tip - wrist).cross(far - wrist).normalize());
    let bow = n.cross(along).normalize() * -0.012;
    let node = |f: f32, r: f32| {
        let at = wrist + along * f + bow * (PI * f).sin();
        (at, r * thin, r)
    };
    let path = [
        node(0.0, 0.03),
        node(0.34, 0.017),
        node(0.38, 0.023),
        node(0.7, 0.012),
        node(0.73, 0.017),
        node(1.03, 0.0),
    ];
    let line: Vec<Vec3> = path.iter().map(|p| p.0).collect();
    art.smooth(ROUND, |art| {
        along_path(art, L, skin::FINGER, &line, n, |art| {
            art.sweep(&path, 3, PI / 4.0, n, false, SKIN);
        });
    });
}

// ---------------------------------------------------------------------------
// What glows.

/// How bright the heart of a crack is, and its edge, which is all but gone
/// out. In linear light, for a glow at its full: dull orange, never a lamp's.
const HEART: Vec3 = v(0.66, 0.15, 0.022);
const EDGE: Vec3 = v(0.17, 0.02, 0.004);
const EYE_HEART: Vec3 = v(0.98, 0.33, 0.045);
const EYE_RIM: Vec3 = v(0.45, 0.07, 0.01);

/// The glow down in a crack along `line`, whose points are each on the hide
/// with the way out of it there: `wide` at its widest, `hot` at its brightest, which is
/// along its middle, and running out to nothing at either end.
fn crack(art: &mut Art, line: &[(Vec3, Vec3)], wide: f32, hot: f32) {
    let last = line.len() - 1;
    let rows: Vec<[(Vec3, Vec3); 3]> = (0..=last)
        .map(|i| {
            let (at, out) = line[i];
            let way = line[(i + 1).min(last)].0 - line[i.saturating_sub(1)].0;
            let side = way.cross(out).normalize();
            let ends = i == 0 || i == last;
            let half = 0.5
                * wide
                * if ends {
                    0.12
                } else {
                    [1.0, 0.45, 0.75, 0.3][i / 2 % 4]
                };
            let hot = hot * if ends { 0.25 } else { 1.0 };
            let at = at + out * 0.004;
            [
                (at + side * half, EDGE * hot),
                (at + out * 0.001, HEART * hot),
                (at - side * half, EDGE * hot),
            ]
        })
        .collect();
    for (i, w) in rows.windows(2).enumerate() {
        let out = line[i].1 + line[i + 1].1;
        for k in 0..2 {
            light(art, [w[0][k], w[1][k], w[1][k + 1]], out);
            light(art, [w[0][k], w[1][k + 1], w[0][k + 1]], out);
        }
    }
}

/// The cracks of `splits` over `body`, with corners between every two so
/// that they lie to its faces, of which there are `sides` round it.
fn cracks(art: &mut Art, body: &Body, sides: usize, splits: &[skin::Split], wide: f32) {
    for (n, split) in splits.iter().enumerate() {
        let mut line = vec![body.on(sides, split[0][0], split[0][1])];
        for w in split.windows(2) {
            for i in 1..=4 {
                let t = i as f32 / 4.0;
                let [deg, f] = [0, 1].map(|n| w[0][n] + (w[1][n] - w[0][n]) * t);
                line.push(body.on(sides, deg, f));
            }
        }
        // Some are burnt out already, and some are all but open.
        let hot = [1.0, 0.55, 0.85, 0.4, 0.7][n % 5];
        crack(art, &line, wide * (0.55 + 0.45 * hot), hot);
    }
}

/// What glows in the drake: the fire it carries, seen between its ribs and
/// down its throat, in the back of its mouth and in its eyes. Cut into the
/// same parts as the body, so that the fire can be seen to climb.
pub(super) fn cinder_drake_glow(art: &mut Art) {
    cracks(art, &trunk_body(), TRUNK_SIDES, &skin::TORSO_SPLITS, 0.019);
    for n in 0..2 {
        art.part(part::NECK + n, |art| {
            cracks(art, &neck_body(n), NECK_SIDES, skin::NECK_SPLITS[n], 0.016);
        });
    }
    art.part(part::HEAD, |art| {
        in_skull(art, |art| {
            for sx in [1.0, -1.0] {
                eye(art, sx);
            }
            // Down its gullet, hottest in the middle.
            let ring = |k: usize| {
                let (s, c) = (TAU * k as f32 / 8.0).sin_cos();
                (v(0.042 * s, -0.05 + 0.032 * c, -0.05 - 0.01 * c), EDGE)
            };
            for k in 0..8 {
                let heart = (v(0.0, -0.052, -0.052), EYE_HEART);
                light(art, [heart, ring(k), ring(k + 1)], Vec3::NEG_Z);
            }
        });
    });
}

/// An eye on the side `sx`: a slit of ember far back under the brow.
fn eye(art: &mut Art, sx: f32) {
    let body = skull_body();
    let [deg, f, half, high] = skin::EYE;
    // The patch counts from the crown towards its left.
    let (at, out) = body.at(-sx * deg, f);
    let ahead = (v(0.0, -0.12, -1.0) - out * out.dot(v(0.0, -0.12, -1.0))).normalize();
    let up = v(0.0, 1.0, 0.0);
    let up = (up - out * out.dot(up) - ahead * ahead.dot(up)).normalize();
    let corner = |x: f32, y: f32| at + out * 0.0045 + ahead * (x * half) + up * (y * high);
    let rim = [
        (1.0, -0.3),
        (0.3, 0.75),
        (-0.6, 0.9),
        (-1.0, 0.2),
        (-0.4, -0.8),
        (0.4, -0.9),
    ];
    let heart = (corner(0.0, 0.0) + out * 0.003, EYE_HEART);
    for k in 0..6 {
        let [a, b] = [rim[k], rim[(k + 1) % 6]].map(|(x, y)| (corner(x, y), EYE_RIM));
        light(art, [heart, a, b], out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds(mesh: &MeshData) -> (Vec3, Vec3) {
        mesh.vertices.iter().fold(
            (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
            |(lo, hi), v| (lo.min(v.position.into()), hi.max(v.position.into())),
        )
    }

    #[test]
    fn the_drake_wears_its_painted_skin_and_counts_its_triangles() {
        let parts = build_parts(Model::CinderDrake, false).unwrap();
        for (i, mesh) in parts.iter().enumerate() {
            assert!(!mesh.indices.is_empty(), "part {i}");
            assert!(mesh.vertices.iter().all(|v| v.layer == L));
        }
        let n: usize = parts.iter().map(|p| p.indices.len() / 3).sum();
        assert!((2000..=2600).contains(&n), "{n}");
    }

    #[test]
    fn it_stands_between_its_wings_with_its_head_out_before_it_and_one_horn_gone() {
        let parts = build_parts(Model::CinderDrake, false).unwrap();
        let (lo, hi) = bounds(&build(Model::CinderDrake));
        assert!((1.35..=1.5).contains(&hi.y), "{hi}");
        // The folded wings stand over everything else, either side of it.
        for side in [part::RIGHT, part::LEFT] {
            let (_, top) = bounds(&parts[part::web(1, side)]);
            assert!(top.y > bounds(&parts[part::TORSO]).1.y + 0.1);
            // Knuckles and toes are on the floor and not in it.
            for limb in [part::forearm(side), part::shin(side)] {
                assert!(bounds(&parts[limb]).0.y.abs() < 0.01);
            }
        }
        // The skull is the foremost thing about it, and longer than broad.
        let (near, far) = bounds(&parts[part::HEAD]);
        assert!(near.z < lo.z + 1e-4 && near.z < -0.75);
        assert!(far.z - near.z > 1.5 * (far.x - near.x));
        // One horn goes back as far again as the other.
        let horn = |sx: f32| {
            parts[part::HEAD]
                .vertices
                .iter()
                .filter(|v| v.position[0] * sx > 0.05)
                .map(|v| v.position[2])
                .fold(f32::MIN, f32::max)
        };
        assert!(horn(1.0) > horn(-1.0) + 0.08);
    }

    #[test]
    fn the_fire_is_a_dull_orange_light_from_chest_to_mouth() {
        let glow = CINDER_DRAKE_RIG.glow_parts().unwrap();
        for part in [part::TORSO, part::NECK, part::NECK + 1, part::HEAD] {
            assert!(!glow[part].indices.is_empty(), "part {part}");
        }
        for v in glow.iter().flat_map(|p| &p.vertices) {
            let [r, g, b] = v.tint;
            assert!(v.layer == layer::PLAIN && r <= 1.0);
            assert!(g < 0.45 * r && b < 0.25 * g, "{r} {g} {b}");
        }
        // Out of the mouth is ahead of the throat and under the nose.
        let at = skull_at().inverse().transform_point3(DRAKE_MOUTH);
        assert!(at.z < -0.25 && at.y < 0.0 && at.y > -0.1, "{at}");
    }
}
