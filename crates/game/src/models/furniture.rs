//! Old woodwork that stands about the dungeon and can be smashed: the
//! barrel, the crate, the table, the chair and the bookshelf, and the heap
//! of broken boards any of them leaves behind.
//!
//! Each stands on y = 0 about the origin. What [`crate::decor`] relies on:
//! a piece fits inside the circle of its [`crate::decor::PropKind::radius`]
//! about the origin as near as its shape allows, and the shelf has its back
//! on the wall plane z = 0.
//!
//! Everything wears the props sheet (`textures::props`), whose painter
//! keeps the measurements the pictures and these models share. Cut wood is
//! built from hard-edged boards; the barrel, coopered and bound, rolls its
//! light round.

use super::*;
use crate::textures::props::{
    BARREL_BROKEN_HOOP, BARREL_HEIGHT, BARREL_HOOP_PROUD, BARREL_HOOPS, BARREL_LID,
    BARREL_LID_HALF, BARREL_LID_Y, BARREL_PROFILE, BARREL_RIM, BARREL_STAVES, BOARD_DENSITY,
    BOARDS, BREAK, BROKEN, CRATE_BATTEN, CRATE_BRACE, CRATE_BRACE_LINE, CRATE_HALF, CRATE_HEIGHT,
    CRATE_POST, CRATE_PROUD, CRATE_SIDE, CRATE_SPRUNG, CRATE_TOP, CRATE_TOP_BOARDS, END_GRAIN,
    HOOP, PARCHMENT, SHELF_BACK, SHELF_BOARD, SHELF_DEPTH, SHELF_FALLEN, SHELF_HALF, SHELF_HEIGHT,
    SHELF_LEVELS, SHELF_SIDE, SPINES, STAVES,
};

/// The props sheet's patches carry their own colour, untinted.
const PAINTED: Mat = Mat::new(layer::PROPS, 1.0, 1.0, 1.0);

/// Runs `f`, then lays the props sheet over what it built corner by
/// corner: `at` gives each corner, from its place and its face's normal, a
/// patch and where in it (across, down).
fn on_sheet(art: &mut Art, at: impl Fn(Vec3, Vec3) -> (Rect, f32, f32), f: impl FnOnce(&mut Art)) {
    let first = art.mesh.vertices.len();
    f(art);
    for v in &mut art.mesh.vertices[first..] {
        let (rect, s, t) = at(Vec3::from(v.position), Vec3::from(v.normal));
        v.uv = rect.uv(s, t);
        v.layer = layer::PROPS;
    }
}

/// A six-sided block in the right-handed frame `axes` about `origin`,
/// spanning `lo..hi` along them.
fn slab(art: &mut Art, origin: Vec3, axes: [Vec3; 3], lo: Vec3, hi: Vec3, m: Mat) {
    let corners = std::array::from_fn(|i| {
        let pick = |bit: usize, a: f32, b: f32| if (i >> bit) & 1 == 1 { b } else { a };
        origin
            + axes[0] * pick(0, lo.x, hi.x)
            + axes[1] * pick(1, lo.y, hi.y)
            + axes[2] * pick(2, lo.z, hi.z)
    });
    art.hexa(corners, m);
}

/// A rough board from `a` to `b`, its broad face turned towards `up`.
#[derive(Debug, Clone, Copy)]
struct Board {
    a: Vec3,
    b: Vec3,
    up: Vec3,
    /// Half its width and half its thickness.
    half: Vec2,
    /// The strip of the sheet it wears, and from how far along it (0..1).
    /// [`BROKEN`] is stretched over the whole board instead.
    strip: Rect,
    from: f32,
    /// How far the corners of each end (at `a`, at `b`) on the board's
    /// one edge run past those on its other: a slanted, broken end.
    slant: (f32, f32),
    /// Whether each end is a fresh break rather than an old sawn end.
    broken: (bool, bool),
    /// A shade over the sheet's colour.
    shade: f32,
}

impl Board {
    fn new(a: Vec3, b: Vec3, up: Vec3, width: f32, thick: f32) -> Board {
        Board {
            a,
            b,
            up,
            half: Vec2::new(width / 2.0, thick / 2.0),
            strip: BOARDS[0],
            from: 0.0,
            slant: (0.0, 0.0),
            broken: (false, false),
            shade: 1.0,
        }
    }

    /// Wears a length of board strip `k`, from `from` along it.
    fn strip(mut self, k: usize, from: f32) -> Board {
        self.strip = BOARDS[k % BOARDS.len()];
        self.from = from;
        self
    }

    /// Snapped off at its `b` end, the break slanting by `slant`.
    fn snapped(mut self, slant: f32) -> Board {
        self.broken.1 = true;
        self.slant.1 = slant;
        self
    }

    /// A broken piece: snapped at both ends.
    fn wreck(mut self, slant_a: f32, slant_b: f32) -> Board {
        self.strip = BROKEN;
        self.broken = (true, true);
        self.slant = (slant_a, slant_b);
        self
    }

    fn shade(mut self, shade: f32) -> Board {
        self.shade = shade;
        self
    }
}

/// Builds `board`: a hard-edged block wearing its strip along the grain on
/// its faces and edges, an old sawn end or a fresh break on its ends.
fn board(art: &mut Art, board: Board) {
    let axis = board.b - board.a;
    let len = axis.length();
    let l = axis / len;
    let yv = (board.up - l * l.dot(board.up)).normalize();
    let xv = yv.cross(l);
    let half = board.half;
    let corners = std::array::from_fn(|i| {
        let (sx, sy) = (sign(i, 0), sign(i, 1));
        let (end, cut) = if i & 4 != 0 {
            (board.b, board.slant.1)
        } else {
            (board.a, board.slant.0)
        };
        end + l * (0.5 * cut * sx) + xv * (sx * half.x) + yv * (sy * half.y)
    });
    let first = art.mesh.vertices.len();
    let k = board.shade;
    art.hexa(corners, Mat::new(layer::PROPS, k, k, k));
    let fit = board.strip == BROKEN;
    let span = board.strip.width() / BOARD_DENSITY;
    let from = board.from.min((1.0 - len / span).max(0.0));
    for v in &mut art.mesh.vertices[first..] {
        let (p, n) = (Vec3::from(v.position), Vec3::from(v.normal));
        let d = p - board.a;
        let (along, across, rise) = (d.dot(l), d.dot(xv), d.dot(yv));
        let (rect, s, t) = if n.dot(l).abs() > 0.6 {
            let fresh = if along > len / 2.0 {
                board.broken.1
            } else {
                board.broken.0
            };
            (
                if fresh { BREAK } else { END_GRAIN },
                0.5 + across / (2.0 * half.x),
                0.5 - rise / (2.0 * half.y),
            )
        } else {
            let s = if fit {
                along / len
            } else {
                from + along / span
            };
            // Faces across the thickness take a narrow band down the
            // strip's middle, as wide as the board is thick.
            let t = if n.dot(yv).abs() >= n.dot(xv).abs() {
                0.5 + across / (2.0 * half.x)
            } else {
                0.5 - rise / (2.0 * half.x)
            };
            (board.strip, s, t)
        };
        v.uv = rect.uv(s, t);
        v.layer = layer::PROPS;
    }
}

// ---------------------------------------------------------------------------
// The barrel.

/// The barrel's built radius at height `y`: straight between the rings of
/// its profile.
fn barrel_radius(y: f32) -> f32 {
    let p = BARREL_PROFILE;
    let i = p
        .windows(2)
        .position(|w| y <= w[1].0)
        .unwrap_or(p.len() - 2);
    let ((y0, r0), (y1, r1)) = (p[i], p[i + 1]);
    r0 + (r1 - r0) * ((y - y0) / (y1 - y0)).clamp(0.0, 1.0)
}

/// A hoop round the barrel from segment `start` for `segments` of the
/// staves, through the `(y, radius)` of `profile`, each ring pushed out
/// and down by `spring(ring)`; capped at its ends unless it goes all the
/// way round.
fn hoop_band(
    art: &mut Art,
    profile: &[(f32, f32); 3],
    (start, segments): (usize, usize),
    spring: impl Fn(usize) -> (f32, f32),
) {
    let n = BARREL_STAVES;
    let point = |j: usize, k: usize| {
        let a = TAU * (start + k) as f32 / n as f32;
        let (out, down) = spring(k);
        let (y, r) = profile[j];
        Vec3::new((r + out) * a.sin(), y - down, -(r + out) * a.cos())
    };
    for k in 0..segments {
        for j in 0..2 {
            art.quad(
                [
                    point(j, k + 1),
                    point(j, k),
                    point(j + 1, k),
                    point(j + 1, k + 1),
                ],
                PAINTED,
            );
        }
    }
    if segments < n {
        art.tri(point(0, 0), point(2, 0), point(1, 0), PAINTED);
        art.tri(
            point(0, segments),
            point(1, segments),
            point(2, segments),
            PAINTED,
        );
    }
}

/// A banded barrel standing on end: twelve bulging staves under four iron
/// hoops, the top one rusted through and sprung, its lid sunk inside the
/// rim with a board broken through. About 0.34 across and 0.44 tall.
pub(super) fn barrel(art: &mut Art) {
    let n = BARREL_STAVES;
    let h = BARREL_HEIGHT;
    art.wrapped(
        layer::PROPS,
        STAVES,
        Vec3::ZERO,
        Vec3::Y * h,
        Vec3::NEG_Z,
        TAU,
        |art| {
            // The staves: faceted round, the bulge smooth.
            art.smooth(25.0, |art| {
                art.revolve(Affine3A::IDENTITY, &BARREL_PROFILE, n, 0.0, false, PAINTED);
            });
            for (j, &(y0, y1)) in BARREL_HOOPS.iter().enumerate() {
                let ym = (y0 + y1) / 2.0;
                let profile = [
                    (y0, barrel_radius(y0) - 0.002),
                    (ym, barrel_radius(ym) + BARREL_HOOP_PROUD),
                    (y1, barrel_radius(y1) - 0.002),
                ];
                art.smooth(40.0, |art| {
                    if j == BARREL_BROKEN_HOOP {
                        // Two segments rusted away, the ends sprung out.
                        let segments = n - 2;
                        hoop_band(art, &profile, (5, segments), |k| {
                            let from_end = k.min(segments - k);
                            match from_end {
                                0 => (0.013, 0.007),
                                1 => (0.004, 0.002),
                                _ => (0.0, 0.0),
                            }
                        });
                    } else {
                        hoop_band(art, &profile, (0, n), |_| (0.0, 0.0));
                    }
                });
            }
        },
    );
    // The rim, the staves' inside down to the sunken lid, and the bottom,
    // all from the lid's picture seen from above.
    let r = BARREL_LID_HALF;
    let top = BARREL_PROFILE[BARREL_PROFILE.len() - 1].1;
    art.projected(
        layer::PROPS,
        BARREL_LID,
        Vec3::new(-r, 0.0, -r),
        Vec3::new(2.0 * r, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 2.0 * r),
        |art| {
            art.revolve(
                Affine3A::IDENTITY,
                &[
                    (h, top),
                    (h, BARREL_RIM),
                    (BARREL_LID_Y, BARREL_RIM),
                    (BARREL_LID_Y, 0.0),
                ],
                n,
                0.0,
                false,
                PAINTED,
            );
            art.revolve(
                Affine3A::IDENTITY,
                &[(0.0, 0.0), (0.0, BARREL_PROFILE[0].1)],
                n,
                0.0,
                false,
                PAINTED,
            );
        },
    );
}

// ---------------------------------------------------------------------------
// The crate.

/// The crate's four sides, each as (its lower left corner seen from
/// outside, rightwards along it, outwards).
fn crate_sides() -> [(Vec3, Vec3, Vec3); 4] {
    let h = CRATE_HALF;
    [
        (Vec3::new(h, 0.0, -h), Vec3::NEG_X, Vec3::NEG_Z),
        (Vec3::new(h, 0.0, h), Vec3::NEG_Z, Vec3::X),
        (Vec3::new(-h, 0.0, h), Vec3::X, Vec3::Z),
        (Vec3::new(-h, 0.0, -h), Vec3::Z, Vec3::NEG_X),
    ]
}

/// A nailed crate of rough boards: a post up each corner, battens round
/// the top and foot and a brace across every side, standing proud; one
/// board of its top torn up and sprung, snapped at its lifted end. About
/// 0.41 square and 0.36 to the sprung board.
pub(super) fn crate_box(art: &mut Art) {
    let (hw, ht, e) = (CRATE_HALF, CRATE_HEIGHT, CRATE_PROUD);
    let r = hw + e;
    let w = 2.0 * hw;
    let sides = crate_sides();
    let at = move |p: Vec3, n: Vec3| {
        if n.y < -0.7 || (n.y > 0.7 && p.y > ht - 1e-3) {
            return (CRATE_TOP, (p.x + r) / (2.0 * r), (p.z + r) / (2.0 * r));
        }
        let x_side = if n.x.abs() > 0.7 {
            true
        } else if n.z.abs() > 0.7 {
            false
        } else {
            p.x.abs() > p.z.abs()
        };
        let k = match (x_side, p.x > 0.0, p.z > 0.0) {
            (true, true, _) => 1,
            (true, false, _) => 3,
            (false, _, false) => 0,
            (false, _, true) => 2,
        };
        let (o, right, _) = sides[k];
        (CRATE_SIDE, (p - o).dot(right) / w, 1.0 - p.y / ht)
    };
    on_sheet(art, at, |art| {
        art.block(Vec3::new(-hw, 0.0, -hw), Vec3::new(hw, ht, hw), PAINTED);
        // Corner posts, flush with the battens' faces.
        for (sx, sz) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0f32)] {
            let (a, b) = (hw - CRATE_POST, hw + e);
            let span = |s: f32| if s > 0.0 { (a, b) } else { (-b, -a) };
            let ((x0, x1), (z0, z1)) = (span(sx), span(sz));
            art.block(Vec3::new(x0, 0.0, z0), Vec3::new(x1, ht, z1), PAINTED);
        }
        for (o, right, out) in sides {
            let axes = [right, Vec3::Y, out];
            for (h0, h1) in [(0.0, CRATE_BATTEN), (ht - CRATE_BATTEN, ht)] {
                slab(
                    art,
                    o,
                    axes,
                    Vec3::new(CRATE_POST, h0, 0.0),
                    Vec3::new(w - CRATE_POST, h1, e),
                    PAINTED,
                );
            }
            // The brace runs on under the battens and posts at its ends,
            // a little less proud so they cover it.
            let ((u0, h0), (u1, h1)) = CRATE_BRACE_LINE;
            let foot = o + right * u0 + Vec3::Y * h0;
            let head = o + right * u1 + Vec3::Y * h1;
            let dir = (head - foot).normalize();
            let len = (head - foot).length();
            let half = CRATE_BRACE / 2.0;
            slab(
                art,
                foot,
                [dir, out.cross(dir), out],
                Vec3::new(0.0, -half, 0.0),
                Vec3::new(len, half, 0.8 * e),
                PAINTED,
            );
        }
    });
    // The sprung board over the hole in the top, its far end lifted and
    // snapped.
    let bw = w / CRATE_TOP_BOARDS as f32;
    let z = -hw + (CRATE_SPRUNG as f32 + 0.5) * bw;
    let thick = 0.02;
    board(
        art,
        Board::new(
            Vec3::new(-hw + 0.012, ht + thick / 2.0, z - 0.004),
            Vec3::new(hw - 0.028, ht + 0.03, z + 0.01),
            Vec3::Y,
            bw - 0.008,
            thick,
        )
        .strip(2, 0.35)
        .snapped(0.045),
    );
}

// ---------------------------------------------------------------------------
// The table.

/// An old rotten table: three thick uneven boards on aprons and end rails,
/// the middle one snapped and sagging into the break, four heavy legs, an
/// H of stretchers with the long one broken and fallen to the floor. About
/// 0.62 by 0.44 and 0.3 tall.
pub(super) fn table(art: &mut Art) {
    let p = Vec3::new;
    let (top, thick) = (0.3, 0.034);
    let mid = top - thick / 2.0;
    let under = top - thick;
    let (lx, lz, leg) = (0.255, 0.165, 0.05);
    let w = 0.142;
    // The top: front and back boards, a little out of true.
    board(
        art,
        Board::new(
            p(-0.31, mid, -0.147),
            p(0.31, mid - 0.004, -0.151),
            Vec3::Y,
            w,
            thick,
        )
        .strip(0, 0.05),
    );
    board(
        art,
        Board::new(
            p(-0.305, mid + 0.002, 0.149),
            p(0.31, mid, 0.145),
            p(0.0, 1.0, 0.05),
            w,
            thick,
        )
        .strip(1, 0.4),
    );
    // The middle board, snapped and sagging into the break.
    let sag = 0.028;
    board(
        art,
        Board::new(
            p(-0.31, mid, 0.0),
            p(0.035, mid - sag, 0.003),
            Vec3::Y,
            w - 0.004,
            thick,
        )
        .strip(2, 0.1)
        .snapped(0.03)
        .shade(0.92),
    );
    board(
        art,
        Board::new(
            p(0.312, mid + 0.001, 0.002),
            p(0.05, mid - sag + 0.007, -0.003),
            Vec3::Y,
            w - 0.004,
            thick,
        )
        .strip(3, 0.55)
        .snapped(-0.025)
        .shade(0.92),
    );
    // Aprons along the front and back, end rails across the ends.
    for (sz, k) in [(-1.0f32, 1usize), (1.0, 3)] {
        let z = sz * (lz + leg / 2.0 - 0.012);
        board(
            art,
            Board::new(
                p(-lx, under - 0.033, z),
                p(lx, under - 0.033, z),
                Vec3::Z,
                0.066,
                0.022,
            )
            .strip(k, 0.2),
        );
    }
    for sx in [-1.0f32, 1.0] {
        board(
            art,
            Board::new(
                p(sx * lx, under - 0.033, -lz),
                p(sx * lx, under - 0.033, lz),
                Vec3::X,
                0.066,
                0.022,
            )
            .strip(0, 0.6)
            .shade(0.9),
        );
    }
    // Heavy legs.
    for (i, (sx, sz)) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0f32)]
        .into_iter()
        .enumerate()
    {
        board(
            art,
            Board::new(
                p(sx * lx, 0.0, sz * lz),
                p(sx * lx, under, sz * lz),
                Vec3::Z,
                leg,
                leg,
            )
            .strip(i, 0.15 * i as f32)
            .shade(0.95),
        );
    }
    // Stretchers: one along each end, and the long one between them
    // broken, half of it fallen to the floor.
    for sx in [-1.0f32, 1.0] {
        board(
            art,
            Board::new(
                p(sx * lx, 0.065, -lz),
                p(sx * lx, 0.065, lz),
                Vec3::X,
                0.034,
                0.026,
            )
            .strip(2, 0.7)
            .shade(0.85),
        );
    }
    board(
        art,
        Board::new(
            p(-lx, 0.075, 0.0),
            p(-0.03, 0.072, 0.002),
            Vec3::Y,
            0.032,
            0.026,
        )
        .strip(1, 0.8)
        .snapped(0.02)
        .shade(0.85),
    );
    board(
        art,
        Board::new(
            p(lx, 0.075, 0.0),
            p(0.015, 0.02, 0.035),
            Vec3::Y,
            0.032,
            0.026,
        )
        .strip(3, 0.1)
        .snapped(-0.015)
        .shade(0.85),
    );
}

// ---------------------------------------------------------------------------
// The chair.

/// An old rotten chair, its back to +Z: a seat of three boards, the front
/// one snapped short; the back legs going on up as raked posts, between
/// them a top rail and a lower one, one spindle gone and one broken in
/// two; a sliver peeling off a front leg; one side stretcher snapped. Seat
/// 0.2 up, back to 0.44, within 0.13 of the origin across.
pub(super) fn chair(art: &mut Art) {
    let p = Vec3::new;
    let (seat, st) = (0.2, 0.024);
    let (fx, fz, bz) = (0.09, -0.08, 0.072);
    let leg = 0.032;
    // Where the raked back posts are at height y.
    let post_z = |y: f32| bz + 0.036 * y / 0.44;
    for (i, sx) in [-1.0f32, 1.0].into_iter().enumerate() {
        board(
            art,
            Board::new(
                p(sx * fx, 0.0, fz),
                p(sx * fx, seat - st, fz),
                Vec3::Z,
                leg,
                leg,
            )
            .strip(1, 0.1 + 0.4 * i as f32),
        );
        board(
            art,
            Board::new(
                // Lifted by its rake, so its back foot stays on the floor.
                p(sx * fx, 0.0013, bz),
                p(sx * fx, 0.44, post_z(0.44)),
                Vec3::Z,
                leg,
                0.9 * leg,
            )
            .strip(3, 0.2 + 0.4 * i as f32),
        );
        // A rail under the seat each side.
        board(
            art,
            Board::new(
                p(sx * fx, seat - st - 0.016, fz),
                p(sx * fx, seat - st - 0.016, post_z(0.18)),
                Vec3::X,
                0.03,
                0.02,
            )
            .strip(0, 0.3 + 0.3 * i as f32)
            .shade(0.85),
        );
    }
    // The seat: three boards across, the front one snapped short.
    let y = seat - st / 2.0;
    board(
        art,
        Board::new(
            p(-0.112, y, -0.068),
            p(0.045, y - 0.003, -0.069),
            Vec3::Y,
            0.062,
            st,
        )
        .strip(2, 0.3)
        .snapped(0.035),
    );
    board(
        art,
        Board::new(
            p(-0.112, y + 0.002, -0.004),
            p(0.112, y, -0.002),
            Vec3::Y,
            0.062,
            st,
        )
        .strip(0, 0.65),
    );
    board(
        art,
        Board::new(
            p(-0.11, y, 0.06),
            p(0.112, y + 0.001, 0.058),
            Vec3::Y,
            0.06,
            st,
        )
        .strip(1, 0.45),
    );
    // The back: a top rail and a lower one between the posts.
    let rail = |art: &mut Art, y: f32, width: f32, k: usize| {
        let z = post_z(y);
        board(
            art,
            Board::new(p(-fx, y, z), p(fx, y, z), Vec3::Z, width, 0.02).strip(k, 0.5),
        );
    };
    rail(art, 0.41, 0.045, 2);
    rail(art, 0.25, 0.026, 3);
    // Spindles: one whole, one gone, one snapped in two.
    let spindle = |a: f32, b: f32, x: f32| {
        Board::new(
            p(x, a, post_z(a)),
            p(x, b, post_z(b)),
            Vec3::Z,
            0.018,
            0.012,
        )
        .strip(1, 0.7)
    };
    board(art, spindle(0.263, 0.388, -0.045));
    board(art, spindle(0.263, 0.31, 0.045).snapped(0.012));
    board(art, spindle(0.388, 0.352, 0.045).snapped(-0.01));
    // Stretchers: the left side's whole, the right side's snapped, one
    // across the front.
    board(
        art,
        Board::new(p(-fx, 0.06, fz), p(-fx, 0.06, bz), Vec3::X, 0.022, 0.016)
            .strip(2, 0.85)
            .shade(0.85),
    );
    board(
        art,
        Board::new(p(fx, 0.06, bz), p(fx, 0.058, -0.012), Vec3::X, 0.022, 0.016)
            .strip(3, 0.75)
            .snapped(0.012)
            .shade(0.85),
    );
    board(
        art,
        Board::new(p(-fx, 0.085, fz), p(fx, 0.085, fz), Vec3::Z, 0.022, 0.016)
            .strip(0, 0.9)
            .shade(0.85),
    );
    // A long sliver peeling off the right front leg.
    let out = fx + leg / 2.0;
    board(
        art,
        Board::new(
            p(out + 0.002, 0.125, fz + 0.004),
            p(out + 0.018, 0.022, fz - 0.002),
            Vec3::X,
            0.014,
            0.005,
        )
        .wreck(0.0, 0.01),
    );
}

// ---------------------------------------------------------------------------
// The bookshelf.

/// A book whose middle is at `centre`, turned by `turn` from standing
/// upright with its spine to -Z; `half` its half thickness, height and
/// depth. Its spine wears [`SPINES`]`[k]`, its covers the same leather,
/// its top and bottom the page edges.
fn book(art: &mut Art, centre: Vec3, turn: Quat, half: Vec3, k: usize) {
    let corners = std::array::from_fn(|i| {
        centre
            + turn
                * Vec3::new(
                    sign(i, 0) * half.x,
                    sign(i, 1) * half.y,
                    sign(i, 2) * half.z,
                )
    });
    let first = art.mesh.vertices.len();
    art.hexa(corners, PAINTED);
    let back = turn.inverse();
    for v in &mut art.mesh.vertices[first..] {
        let q = back * (Vec3::from(v.position) - centre);
        let n = back * Vec3::from(v.normal);
        let f = q / (2.0 * half) + Vec3::splat(0.5);
        let (rect, s, t) = if n.y.abs() > 0.7 {
            (PARCHMENT, f.z, 0.62 + 0.36 * f.x)
        } else if n.z < -0.7 {
            (SPINES[k], 1.0 - f.y, f.x)
        } else {
            (SPINES[k], 1.0 - f.y, 0.3 + 0.4 * f.z)
        };
        v.uv = rect.uv(s, t);
        v.layer = layer::PROPS;
    }
}

/// Where a book of half size `half` stands on a shelf whose top is at
/// `floor`, its middle at `x` and `z`, leaning over by `lean` radians
/// towards +X (about its foot): its centre and turn.
fn leaning(floor: f32, x: f32, z: f32, half: Vec3, lean: f32) -> (Vec3, Quat) {
    let up = half.y * lean.cos() + half.x * lean.sin().abs();
    (Vec3::new(x, floor + up, z), Quat::from_rotation_z(-lean))
}

/// An old bookshelf against the wall plane z = 0, standing out along -Z:
/// a back of upright boards, sides, a top and a kick board; the bottom
/// shelf and the next whole, the third come off its right-hand cleat and
/// fallen in at a slant onto the one below. The right side's top front
/// corner is broken away. Rotten books stand, lean and lie on what is
/// left, and two scrolls lie on the bottom shelf. About 0.72 wide, 0.2
/// deep and 0.9 tall.
pub(super) fn shelf(art: &mut Art) {
    let p = Vec3::new;
    let inner = SHELF_HALF - SHELF_SIDE;
    let depth = SHELF_DEPTH;
    let zc = -depth / 2.0;
    let half_board = SHELF_BOARD / 2.0;
    // The back, painted with the case's shadows, flat on the wall.
    art.projected(
        layer::PROPS,
        SHELF_BACK,
        p(inner, SHELF_HEIGHT, 0.0),
        p(-2.0 * inner, 0.0, 0.0),
        p(0.0, -SHELF_HEIGHT, 0.0),
        |art| {
            art.block(p(-inner, 0.0, -0.015), p(inner, SHELF_HEIGHT, 0.0), PAINTED);
        },
    );
    // The sides, the right one with its top front corner broken away.
    let sx = SHELF_HALF - SHELF_SIDE / 2.0;
    board(
        art,
        Board::new(
            p(-sx, 0.0, zc),
            p(-sx, SHELF_HEIGHT, zc),
            Vec3::X,
            depth,
            SHELF_SIDE,
        )
        .strip(0, 0.1),
    );
    board(
        art,
        Board::new(
            p(sx, 0.0, zc),
            p(sx, SHELF_HEIGHT - 0.03, zc),
            Vec3::X,
            depth,
            SHELF_SIDE,
        )
        .strip(2, 0.15)
        .snapped(0.06),
    );
    // The top, and the kick board along the foot.
    board(
        art,
        Board::new(
            p(-0.36, SHELF_HEIGHT - half_board, zc),
            p(0.36, SHELF_HEIGHT - half_board - 0.006, zc),
            Vec3::Y,
            depth,
            SHELF_BOARD,
        )
        .strip(1, 0.2),
    );
    board(
        art,
        Board::new(
            p(-inner, 0.035, -depth + 0.012),
            p(inner, 0.035, -depth + 0.012),
            Vec3::Z,
            0.07,
            0.022,
        )
        .strip(3, 0.3)
        .shade(0.85),
    );
    // The shelves still in place, on cleats.
    let shelf_z = zc - 0.002;
    for (i, &level) in SHELF_LEVELS.iter().enumerate() {
        if i == SHELF_FALLEN {
            continue;
        }
        let y = level - half_board;
        board(
            art,
            Board::new(
                p(-inner, y, shelf_z),
                p(inner, y + 0.003 * i as f32, shelf_z),
                Vec3::Y,
                0.19,
                SHELF_BOARD,
            )
            .strip(i + 1, 0.05 + 0.3 * i as f32),
        );
    }
    for &level in &SHELF_LEVELS[1..] {
        for s in [-1.0f32, 1.0] {
            let x = s * (inner - 0.012);
            let y = level - SHELF_BOARD - 0.0125;
            board(
                art,
                Board::new(
                    p(x, y, -depth + 0.015),
                    p(x, y, -0.015),
                    Vec3::Y,
                    0.024,
                    0.025,
                )
                .strip(0, 0.5)
                .shade(0.8),
            );
        }
    }
    // The fallen shelf: still on its left cleat, its right end down on the
    // shelf below.
    let below = SHELF_LEVELS[SHELF_FALLEN - 1];
    let fall_a = p(
        -inner + 0.013,
        SHELF_LEVELS[SHELF_FALLEN] - half_board,
        zc - 0.004,
    );
    let fall_b = p(0.29, below + half_board + 0.002, zc - 0.014);
    board(
        art,
        Board::new(fall_a, fall_b, Vec3::Y, 0.176, SHELF_BOARD).strip(3, 0.4),
    );

    // Books. On the bottom shelf: four standing, one leaning on them, one
    // lying beyond.
    let floor = SHELF_LEVELS[0];
    let mut x = -inner + 0.004;
    for (i, (thick, tall, deep)) in [
        (0.034, 0.145, 0.105),
        (0.042, 0.13, 0.1),
        (0.03, 0.15, 0.11),
        (0.038, 0.122, 0.095),
    ]
    .into_iter()
    .enumerate()
    {
        let half = p(thick / 2.0, tall / 2.0, deep / 2.0);
        x += half.x;
        let (c, q) = leaning(floor, x, -0.07, half, 0.0);
        book(art, c, q, half, i);
        x += half.x + 0.002;
    }
    let half = p(0.019, 0.07, 0.05);
    let lean: f32 = 0.5;
    let foot = x + 0.07 * lean.sin() + 0.02;
    let (c, q) = leaning(floor, foot, -0.075, half, -lean);
    book(art, c, q, half, 1);
    let half = p(0.02, 0.075, 0.052);
    let (c, q) = leaning(floor, 0.005, -0.08, half, PI / 2.0);
    book(art, c, q, half, 3);
    // Two scrolls at the right of the bottom shelf, one on the other.
    for (a, b, r) in [
        (
            p(0.1, floor + 0.018, -0.09),
            p(0.3, floor + 0.018, -0.075),
            0.018,
        ),
        (
            p(0.13, floor + 0.05, -0.08),
            p(0.28, floor + 0.05, -0.096),
            0.016,
        ),
    ] {
        art.wrapped(layer::PROPS, PARCHMENT, a, b, Vec3::NEG_Z, TAU, |art| {
            art.smooth(60.0, |art| {
                art.lathe(
                    along(a, b, 1.0, 1.0),
                    &[(0.0, r), (1.0, r)],
                    7,
                    0.0,
                    PAINTED,
                );
            });
        });
    }
    // On the middle shelf: two standing, one slumped against them, a
    // stack of two lying under the fallen board.
    let floor = SHELF_LEVELS[1];
    let mut x = -inner + 0.004;
    for (i, (thick, tall, deep)) in [(0.04, 0.135, 0.1), (0.032, 0.125, 0.1)]
        .into_iter()
        .enumerate()
    {
        let half = p(thick / 2.0, tall / 2.0, deep / 2.0);
        x += half.x;
        let (c, q) = leaning(floor, x, -0.072, half, 0.0);
        book(art, c, q, half, 2 + i);
        x += half.x + 0.002;
    }
    let half = p(0.02, 0.066, 0.048);
    let lean: f32 = 0.62;
    let (c, q) = leaning(floor, x + 0.066 * lean.sin() + 0.022, -0.074, half, -lean);
    book(art, c, q, half, 0);
    for (j, (thick, k)) in [(0.034, 1usize), (0.028, 2)].into_iter().enumerate() {
        let half = p(thick / 2.0, 0.072 - 0.006 * j as f32, 0.05);
        let base = floor + if j == 0 { 0.0 } else { 0.034 };
        let (c, q) = leaning(base, 0.02 + 0.012 * j as f32, -0.085, half, PI / 2.0);
        book(art, c, q, half, k);
    }
    // One book slid down the fallen board.
    let slope = (fall_b - fall_a).normalize();
    let up = Vec3::Z.cross(slope);
    let half = p(0.017, 0.07, 0.05);
    let rest = fall_a.lerp(fall_b, 0.72) + up * (half_board + half.x);
    let turn = Quat::from_rotation_z(slope.y.atan2(slope.x)) * Quat::from_rotation_z(-PI / 2.0);
    book(art, p(rest.x, rest.y, -0.11), turn, half, 0);
}

// ---------------------------------------------------------------------------
// The broken boards.

/// What smashed woodwork leaves: a low heap of broken boards across each
/// other, splinters about it, and a bent iron hoop lying over them. Within
/// about 0.3 of the origin and under 0.1 tall.
pub(super) fn planks(art: &mut Art) {
    let p = Vec3::new;
    let y = |thick: f32| thick / 2.0;
    for (a, b, width, thick, slants, shade) in [
        (
            p(-0.23, y(0.022), -0.05),
            p(0.17, y(0.022), 0.03),
            0.1,
            0.022,
            (0.03, -0.05),
            1.0,
        ),
        (
            p(-0.07, 0.033, -0.215),
            p(0.02, 0.033, 0.2),
            0.09,
            0.022,
            (-0.04, 0.03),
            0.95,
        ),
        (
            p(0.21, 0.012, -0.13),
            p(-0.06, 0.058, 0.08),
            0.085,
            0.02,
            (0.02, 0.04),
            0.9,
        ),
        (
            p(-0.22, y(0.02), 0.1),
            p(-0.085, y(0.02), 0.2),
            0.08,
            0.02,
            (-0.03, 0.02),
            0.85,
        ),
        (
            p(0.09, y(0.02), 0.13),
            p(0.24, y(0.02), 0.05),
            0.07,
            0.02,
            (0.02, -0.03),
            0.95,
        ),
        (
            p(0.05, y(0.018), -0.22),
            p(0.2, y(0.018), -0.15),
            0.06,
            0.018,
            (0.015, 0.025),
            0.9,
        ),
    ] {
        board(
            art,
            Board::new(a, b, Vec3::Y, width, thick)
                .wreck(slants.0, slants.1)
                .shade(shade),
        );
    }
    // Splinters.
    for (a, b) in [
        (p(-0.25, 0.0035, -0.12), p(-0.13, 0.0035, -0.17)),
        (p(0.13, 0.0035, 0.2), p(0.02, 0.0035, 0.24)),
        (p(0.2, 0.0035, -0.04), p(0.265, 0.0035, 0.06)),
        (p(-0.12, 0.0035, 0.24), p(-0.02, 0.0035, 0.225)),
        (p(-0.27, 0.0035, 0.03), p(-0.2, 0.0035, 0.09)),
    ] {
        board(
            art,
            Board::new(a, b, Vec3::Y, 0.016, 0.007).wreck(0.01, -0.012),
        );
    }
    // The bent hoop, open where it rusted through, one side up on the
    // boards. Its band stands on edge.
    let centre = p(0.03, 0.0, -0.02);
    let radii = Vec2::new(0.14, 0.11);
    let (a0, reach) = (0.3f32, 1.6 * PI);
    let (band, iron) = (0.012, 0.0025);
    let lift = |a: f32| band + 0.004 + 0.026 * (0.5 + 0.5 * (a + 0.8).sin());
    let bend = |a: f32| 1.0 + 0.1 * (3.0 * a + 0.5).sin();
    let segments = 18;
    let path: Vec<(Vec3, f32, f32)> = (0..=segments)
        .map(|i| {
            let a = a0 + reach * i as f32 / segments as f32;
            let k = bend(a);
            (
                centre + p(radii.x * k * a.cos(), lift(a), radii.y * k * a.sin()),
                iron / std::f32::consts::FRAC_1_SQRT_2,
                band / std::f32::consts::FRAC_1_SQRT_2,
            )
        })
        .collect();
    let at = move |q: Vec3, _n: Vec3| {
        let d = q - centre;
        let a = (d.z / radii.y).atan2(d.x / radii.x);
        let mut turn = (a - a0).rem_euclid(TAU);
        // Past the open end: belongs to whichever end is nearer.
        if turn > reach {
            turn = if turn - reach < (TAU - reach) / 2.0 {
                reach
            } else {
                0.0
            };
        }
        let s = turn / reach;
        (HOOP, s, 0.5 - (q.y - lift(a0 + turn)) / (2.0 * band))
    };
    on_sheet(art, at, |art| {
        art.smooth(40.0, |art| {
            art.sweep(
                &path,
                4,
                PI / 4.0,
                Vec3::Y,
                true,
                Mat::new(layer::PROPS, 0.9, 0.9, 0.9),
            );
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const FURNITURE: [Model; 6] = [
        Model::Barrel,
        Model::Crate,
        Model::Table,
        Model::Chair,
        Model::Shelf,
        Model::Planks,
    ];

    fn extent(m: Model) -> (Vec3, Vec3) {
        build(m).vertices.iter().fold(
            (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
            |(lo, hi), v| (lo.min(v.position.into()), hi.max(v.position.into())),
        )
    }

    #[test]
    fn each_piece_is_its_size_and_stands_on_the_floor() {
        // (model, half width across X, half depth across Z, height low
        // and high), for the pieces centred on the origin.
        for (m, hx, hz, low, high) in [
            (Model::Barrel, 0.18, 0.18, 0.43, 0.45),
            (Model::Crate, 0.21, 0.21, 0.33, 0.37),
            (Model::Table, 0.32, 0.23, 0.29, 0.31),
            (Model::Chair, 0.13, 0.13, 0.43, 0.45),
        ] {
            let (lo, hi) = extent(m);
            let name = m.name();
            assert!(lo.y >= -1e-4 && lo.y < 0.003, "{name} floats at {}", lo.y);
            assert!(hi.y >= low && hi.y <= high, "{name} is {} tall", hi.y);
            assert!(lo.x >= -hx && hi.x <= hx, "{name} spans x {lo} to {hi}");
            assert!(lo.z >= -hz && hi.z <= hz, "{name} spans z {lo} to {hi}");
            // Roughly centred.
            assert!(
                (lo.x + hi.x).abs() < 0.03 && (lo.z + hi.z).abs() < 0.03,
                "{name}"
            );
            // Not much smaller than asked for, either.
            assert!(hi.x - lo.x > 1.5 * hx && hi.z - lo.z > 1.5 * hz, "{name}");
        }
        // The barrel is about 0.34 across.
        let (lo, hi) = extent(Model::Barrel);
        assert!(hi.x - lo.x > 0.32 && hi.x - lo.x < 0.36);
    }

    #[test]
    fn the_shelf_stands_against_its_wall() {
        let (lo, hi) = extent(Model::Shelf);
        assert!(hi.z <= 1e-5, "the shelf crosses the wall: {hi}");
        assert!(lo.z >= -0.21, "{lo}");
        assert!(lo.y >= -1e-4 && lo.y < 0.003);
        assert!(hi.y > 0.89 && hi.y < 0.91, "{hi}");
        assert!(lo.x >= -0.37 && hi.x <= 0.37 && hi.x - lo.x > 0.68);
        // Its back lies flat on the wall.
        let on_wall = build(Model::Shelf)
            .vertices
            .iter()
            .filter(|v| v.position[2] > -1e-4 && v.normal[2] > 0.99)
            .count();
        assert!(on_wall >= 4);
    }

    #[test]
    fn the_planks_lie_low_about_the_origin() {
        let mesh = build(Model::Planks);
        for v in &mesh.vertices {
            let [x, y, z] = v.position;
            assert!(x.hypot(z) <= 0.3, "{x}, {z}");
            assert!((-1e-4..=0.1).contains(&y), "{y}");
        }
    }

    #[test]
    fn the_chair_has_its_back_to_plus_z() {
        let high: Vec<Vec3> = build(Model::Chair)
            .vertices
            .iter()
            .filter(|v| v.position[1] > 0.3)
            .map(|v| Vec3::from(v.position))
            .collect();
        assert!(!high.is_empty());
        let mean = high.iter().sum::<Vec3>() / high.len() as f32;
        assert!(mean.z > 0.06, "{mean}");
        let seat = build(Model::Chair)
            .vertices
            .iter()
            .filter(|v| v.normal[1] > 0.99 && v.position[2] < 0.0)
            .map(|v| v.position[1])
            .fold(0.0, f32::max);
        assert!((0.19..=0.21).contains(&seat), "seat at {seat}");
    }

    #[test]
    fn everything_wears_the_props_sheet_inside_its_patches() {
        for m in FURNITURE {
            for v in &build(m).vertices {
                assert_eq!(v.layer, layer::PROPS, "{}", m.name());
                let [u, w] = v.uv;
                assert!((0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&w));
            }
        }
    }

    #[test]
    fn the_barrel_hoops_lie_on_their_painted_bands() {
        // Every corner of a hoop, proud of the staves, takes the band of
        // the staves' picture its height says.
        let mesh = build(Model::Barrel);
        let mut hoops = 0;
        for v in &mesh.vertices {
            let [x, y, z] = v.position;
            let r = x.hypot(z);
            if r > barrel_radius(y) + 0.003 && v.normal[1].abs() < 0.7 {
                hoops += 1;
                let t = (v.uv[1] * 128.0 - STAVES.y0) / STAVES.height();
                let h = (1.0 - t) * BARREL_HEIGHT;
                assert!(
                    BARREL_HOOPS
                        .iter()
                        .any(|&(y0, y1)| h >= y0 - 0.01 && h <= y1 + 0.01),
                    "hoop at {y} painted at {h}"
                );
            }
        }
        assert!(hoops > 50);
    }
}
