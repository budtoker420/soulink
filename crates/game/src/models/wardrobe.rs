//! Armour as it lies on the floor and is pictured in the inventory, a
//! model for each base ([`crate::gear`]) that goes on the head, shoulders,
//! chest, hands, waist, legs or feet.
//!
//! Each rests on y = 0 about the origin, its front (or its foot, if it
//! lies on its back) to -Z. What lies on its back is modelled standing, as
//! it is worn, and laid down at the end ([`laid`]): its back is never seen,
//! so it has none, and what is saved goes into the front.
//!
//! This file is the tailor's bench: the finishes, and the few cuts every
//! piece is made from ([`surf`], a surface drawn by a function, does most
//! of it). Each slot's pieces are in a file of their own.
//!
//! Every piece is made once for each rarity ([`super::finery`]), and most
//! of what a better one has comes from here: [`stud`], [`cord`], [`strip`]
//! and [`buckle`] turn whatever bare metal they are given into the metal
//! of its fittings ([`fitted`]), and so do [`rim`] and [`gilded`] for what
//! is painted. A piece adds where its stone is set ([`gem`], [`clasp`])
//! and where its thread of inlay runs ([`thread`]); those build nothing on
//! a piece that has none, so they are asked for without a thought.

use super::*;
use crate::items::Slot;
use crate::textures::wardrobe as cut;

mod chest;
mod feet;
mod hands;
mod head;
mod legs;
mod shoulders;
mod waist;

/// Builds `base`, which is a piece of armour.
pub(super) fn build(base: Base, art: &mut Art) {
    let Piece::Armour(slot) = base.def().piece else {
        unreachable!("{base:?} is not armour")
    };
    match slot {
        Slot::Head => head::build(base, art),
        Slot::Shoulders => shoulders::build(base, art),
        Slot::Chest => chest::build(base, art),
        Slot::Hands => hands::build(base, art),
        Slot::Waist => waist::build(base, art),
        Slot::Legs => legs::build(base, art),
        _ => feet::build(base, art),
    }
    settle_within(art, 0.292);
}

/// How `base` is shown.
pub(super) fn look(base: Base) -> Look {
    let Piece::Armour(slot) = base.def().piece else {
        unreachable!("{base:?} is not armour")
    };
    Look::plain(match slot {
        Slot::Head => head::view(base),
        Slot::Shoulders => shoulders::view(base),
        Slot::Hands => hands::view(base),
        Slot::Waist => waist::view(base),
        Slot::Feet => feet::view(base),
        _ => IconView::LAID,
    })
}

/// Rests the whole piece on the floor about the origin, and takes it in,
/// if it reaches further than `reach` from there, until it does not.
fn settle_within(art: &mut Art, reach: f32) {
    art.settle();
    let half = art.mesh.vertices.iter().fold(Vec2::ZERO, |m, v| {
        m.max(Vec2::new(v.position[0].abs(), v.position[2].abs()))
    });
    let over = half.length() / reach;
    if over > 1.0 {
        for v in &mut art.mesh.vertices {
            v.position = (Vec3::from(v.position) / over).to_array();
        }
    }
}

// ---------------------------------------------------------------------------
// Finishes.

/// Plate as a soldier keeps it, scoured but pitted; and as it is in the
/// shadow of more.
const PLATE: Mat = Mat::new(layer::IRON, 1.75, 1.78, 1.86);
const PLATE_DARK: Mat = Mat::new(layer::IRON, 0.7, 0.68, 0.66);
/// Plate polished for a knight.
const POLISHED: Mat = Mat::new(layer::STEEL, 0.33, 0.335, 0.36);
/// Plate left black from the forge.
const BLACK_IRON: Mat = Mat::new(layer::IRON, 0.85, 0.82, 0.79);
const BRASS: Mat = Mat::new(layer::STEEL, 0.6, 0.41, 0.16);
/// Hides: a tanner's brown, an old dark one, and a red-dyed one.
const TAN: Mat = Mat::new(layer::LEATHER, 1.1, 0.88, 0.67);
const HIDE: Mat = Mat::new(layer::LEATHER, 0.8, 0.68, 0.56);
const DARK_HIDE: Mat = Mat::new(layer::LEATHER, 0.45, 0.38, 0.33);
const RED_HIDE: Mat = Mat::new(layer::LEATHER, 1.2, 0.48, 0.34);
/// The inside of anything: dark, with a little of its stuff showing.
const INSIDE: Mat = Mat::new(layer::CLOTH, 0.05, 0.04, 0.033);
/// Undyed linen and wool, and the dyer's few colours.
const LINEN: Mat = Mat::new(layer::CLOTH, 0.5, 0.42, 0.3);
const BROWN: Mat = Mat::new(layer::CLOTH, 0.26, 0.165, 0.095);
const GREY: Mat = Mat::new(layer::CLOTH, 0.27, 0.25, 0.22);
const MADDER: Mat = Mat::new(layer::CLOTH, 0.32, 0.08, 0.05);
const WOAD: Mat = Mat::new(layer::CLOTH, 0.09, 0.125, 0.225);
const PLUM: Mat = Mat::new(layer::CLOTH, 0.15, 0.06, 0.115);
const WELD: Mat = Mat::new(layer::CLOTH, 0.42, 0.255, 0.08);
const LINCOLN: Mat = Mat::new(layer::CLOTH, 0.15, 0.2, 0.085);

/// What a surface is covered with.
#[derive(Clone, Copy)]
enum Skin {
    /// A finish that repeats, laid at the model's own scale.
    Of(Mat),
    /// A patch of the wardrobe's sheet stretched once over the surface, its
    /// top left where the surface begins, with a dye.
    Cut(Rect, Vec3),
    /// The same turned a quarter: the patch's length runs down the surface.
    Along(Rect, Vec3),
}

impl Skin {
    /// The patch `rect` as it is painted.
    const fn cut(rect: Rect) -> Skin {
        Skin::Cut(rect, Vec3::ONE)
    }

    const fn along(rect: Rect) -> Skin {
        Skin::Along(rect, Vec3::ONE)
    }

    const fn dyed(rect: Rect, r: f32, g: f32, b: f32) -> Skin {
        Skin::Cut(rect, Vec3::new(r, g, b))
    }

    fn mat(self) -> Mat {
        match self {
            Skin::Of(m) => m,
            Skin::Cut(_, tint) | Skin::Along(_, tint) => Mat {
                tint,
                layer: layer::WARDROBE,
            },
        }
    }

    /// The same, but if it is bare metal the metal of the piece's fittings.
    fn fitted(self, art: &Art) -> Skin {
        match self {
            Skin::Of(m) => Skin::Of(fitted(art, m)),
            painted => painted,
        }
    }

    fn uv(self, u: f32, v: f32) -> Option<[f32; 2]> {
        match self {
            Skin::Of(_) => None,
            Skin::Cut(r, _) => Some(r.uv(u, v)),
            Skin::Along(r, _) => Some(r.uv(v, u)),
        }
    }
}

/// `width` by `height` of the patch `rect`, as fractions, from (`s`, `t`):
/// so that a small thing is cut from as much of a bolt as it is big.
fn piece_of(rect: Rect, s: f32, t: f32, width: f32, height: f32) -> Rect {
    Rect::new(
        lerp(rect.x0, rect.x1, s),
        lerp(rect.y0, rect.y1, t),
        lerp(rect.x0, rect.x1, s + width),
        lerp(rect.y0, rect.y1, t + height),
    )
}

/// Mail enough to cover `width` by `height` of a thing (in metres), with
/// its rings the size they are on everything else.
fn mail(width: f32, height: f32, tint: f32) -> Skin {
    // The bolt is about this wide, laid out.
    const BOLT: f32 = 0.42;
    let (w, h) = ((width / BOLT).min(1.0), (height / BOLT / 0.93).min(1.0));
    Skin::Cut(
        piece_of(cut::MAIL, 0.0, 0.0, w, h),
        Vec3::new(0.6, 0.6, 0.62) * tint,
    )
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// 0 at `a` easing to 1 at `b`.
fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

// ---------------------------------------------------------------------------
// What a better piece is finished with.

/// What brass and gold are deepened by on armour. A broad band lying face
/// up to the light would else come out pale, and be taken for cream paint;
/// a weapon's fittings are small and round and need none of it.
const OLD: Vec3 = Vec3::new(0.93, 0.84, 0.67);

/// `m` in the metal of the piece's fittings, if it is a metal at all: hide,
/// cloth and wood are the same on every rarity, but for their paint. No
/// fitting comes out duller than it was.
pub(super) fn fitted(art: &Art, m: Mat) -> Mat {
    if !matches!(m.layer, layer::STEEL | layer::IRON) {
        return m;
    }
    let mut fine = art.fitting(m);
    if art.fine(Rarity::Epic) {
        fine.tint *= OLD;
    }
    if m.layer == layer::STEEL {
        let up = m.tint.max_element() / fine.tint.max_element();
        fine.tint *= up.max(1.0);
    }
    fine
}

/// The metal of the fittings for a flat plate of it, darker again: the
/// whole of it meets the light at once, with no round to carry a shade.
fn laid_metal(art: &Art) -> Mat {
    let m = fitted(art, BRASS);
    Mat {
        tint: m.tint * 0.68,
        ..m
    }
}

/// The picture of a riveted rim ([`cut::RIM`]) in the metal of the piece's
/// fittings, dyed `plain` where they are plain. From the rare up, a
/// leather piece may have this where a plain one has a sewn edge
/// ([`bound`]).
fn rim(art: &Art, plain: Vec3) -> Skin {
    let was = Mat {
        tint: plain,
        layer: layer::WARDROBE,
    };
    let now = art.fitting(was);
    let dye = if now.layer == was.layer {
        plain
    } else {
        // The rim is painted as grey plate, a good deal darker than steel.
        fitted(art, PLATE).tint * 1.95
    };
    Skin::Cut(cut::RIM, dye)
}

/// The edge of a leather piece: `sewn`, or bound in metal from the rare up.
fn bound(art: &Art, sewn: Skin) -> Skin {
    if art.fine(Rarity::Rare) {
        rim(art, Vec3::ONE)
    } else {
        sewn
    }
}

/// The last rows of a piece of mail, `plain` like the rest of it: from the
/// rare up their rings are of the metal of the fittings, as a rich man's
/// were.
fn gilded(art: &Art, plain: Skin) -> Skin {
    match plain {
        Skin::Cut(rect, dye) if art.fine(Rarity::Rare) => {
            Skin::Cut(rect, fitted(art, PLATE).tint * (2.2 * dye.x))
        }
        _ => plain,
    }
}

/// The piece's cut stone, as [`stone`] sets one, at `at`, standing out
/// along `out`, `r` across at its girdle, of `sides` sides: but its collar
/// is one slope of metal, two triangles to a side, since a pair needs two
/// and most pieces have few to spare. Nothing on a piece that has none.
pub(super) fn gem(art: &mut Art, sides: usize, at: Vec3, out: Vec3, r: f32) {
    if !art.jewelled() {
        return;
    }
    let out = out.normalize();
    let xf = along(at - out * 0.3 * r, at + out * 0.7 * r, r, r);
    let collar = fitted(art, GOLD);
    art.revolve(xf, &[(0.0, 1.45), (0.46, 1.02)], sides, 0.0, false, collar);
    // The crown, lit from its table down to a darker girdle.
    for (lo, hi, m) in [
        ((0.36, 1.0), (0.82, 0.58), glows(0.7)),
        ((0.82, 0.58), (0.82, 0.0), GLOWS),
    ] {
        art.revolve(xf, &[lo, hi], sides, 0.0, false, m);
    }
}

/// A clasp for what has none on a plain piece, `r` across: a low round
/// button of the fitting metal on a rare one, and the piece's stone in its
/// place on what is better.
fn clasp(art: &mut Art, sides: usize, at: Vec3, out: Vec3, r: f32) {
    if art.jewelled() {
        gem(art, sides, at, out, 0.72 * r);
    } else if art.fine(Rarity::Rare) {
        let xf = along(at, at + out.normalize() * r, r, r);
        let m = fitted(art, PLATE);
        art.revolve(xf, &[(0.0, 0.95), (0.42, 0.0)], 6, 0.0, false, m);
    }
}

/// How brightly a thread of inlay glows, against the stone.
const THREAD: f32 = 0.8;

/// A thread of inlay on a legendary piece, drawn as [`surf`] draws a
/// surface: a narrow band lying just proud of the cloth or the plate. Cut
/// it into the cells the stuff under it is cut into, or it will sink.
fn thread(art: &mut Art, cells: [usize; 2], f: impl Fn(f32, f32) -> Vec3) {
    if art.inlaid() {
        surf(art, cells, Skin::Of(glows(THREAD)), |u, v| (f(u, v), 1.0));
    }
}

// ---------------------------------------------------------------------------
// The cuts.

/// A surface of `nu` by `nv` cells drawn by `f`, which gives the place and
/// the shade (1 for none) at the fractions `u` across it, to the right of
/// whoever looks at its face, and `v` down it.
fn surf(art: &mut Art, cells: [usize; 2], skin: Skin, f: impl Fn(f32, f32) -> (Vec3, f32)) {
    surf_by(art, cells, |_| skin, f);
}

/// [`surf`], each row of cells down it covered with what `skin` gives for
/// it. A patch still goes once over the whole.
fn surf_by(
    art: &mut Art,
    [nu, nv]: [usize; 2],
    skin: impl Fn(usize) -> Skin,
    f: impl Fn(f32, f32) -> (Vec3, f32),
) {
    let grid: Vec<Vec<(Vec3, f32, f32, f32)>> = (0..=nv)
        .map(|i| {
            (0..=nu)
                .map(|j| {
                    let (u, v) = (j as f32 / nu as f32, i as f32 / nv as f32);
                    let (p, shade) = f(u, v);
                    (p, shade, u, v)
                })
                .collect()
        })
        .collect();
    for i in 0..nv {
        let skin = skin(i);
        let m = skin.mat();
        for j in 0..nu {
            let c = [
                grid[i + 1][j],
                grid[i + 1][j + 1],
                grid[i][j + 1],
                grid[i][j],
            ];
            let first = art.mesh.vertices.len();
            art.quad(c.map(|c| c.0), m);
            for v in &mut art.mesh.vertices[first..] {
                let (_, shade, s, t) = *c
                    .iter()
                    .find(|c| c.0.to_array() == v.position)
                    .expect("a face has only the corners it was given");
                v.tint = (Vec3::from(v.tint) * shade).to_array();
                if let Some(uv) = skin.uv(s, t) {
                    v.uv = uv;
                }
            }
        }
    }
}

/// [`surf`] and its other side, which is finished as `inside`.
fn surf_both(
    art: &mut Art,
    cells: [usize; 2],
    skin: Skin,
    inside: Skin,
    f: impl Fn(f32, f32) -> (Vec3, f32),
) {
    surf(art, cells, skin, &f);
    surf(art, cells, inside, |u, v| f(1.0 - u, v));
}

/// A point `t` (0..1) along the smooth curve through `points`, evenly by
/// their number.
fn curve(points: &[Vec3], t: f32) -> Vec3 {
    let last = points.len() - 1;
    let x = t.clamp(0.0, 1.0) * last as f32;
    let i = (x as usize).min(last - 1);
    let f = x - i as f32;
    let (b, c) = (points[i], points[i + 1]);
    let a = if i > 0 { points[i - 1] } else { b * 2.0 - c };
    let d = if i + 2 <= last {
        points[i + 2]
    } else {
        c * 2.0 - b
    };
    0.5 * (2.0 * b
        + (c - a) * f
        + (2.0 * a - 5.0 * b + 4.0 * c - d) * f * f
        + (3.0 * b - a - 3.0 * c + d) * f * f * f)
}

/// The value `t` along `values`, evenly by their number.
fn along_values(values: &[f32], t: f32) -> f32 {
    let last = values.len() - 1;
    let x = t.clamp(0.0, 1.0) * last as f32;
    let i = (x as usize).min(last - 1);
    lerp(values[i], values[i + 1], x - i as f32)
}

/// The value at `x` of a line through `points` `(x, value)`, `x` rising or
/// falling.
fn at(points: &[(f32, f32)], x: f32) -> f32 {
    for w in points.windows(2) {
        let (a, b) = (w[0], w[1]);
        let t = (x - a.0) / (b.0 - a.0);
        if t <= 1.0 {
            return lerp(a.1, b.1, t.max(0.0));
        }
    }
    points[points.len() - 1].1
}

/// A flat strip lying along the curve through `path`, `half` wide either
/// side of it, its face to `face`. A patch runs its length along it; bare
/// metal is a fitting.
fn strip(
    art: &mut Art,
    pieces: usize,
    path: &[Vec3],
    half: f32,
    face: Vec3,
    skin: Skin,
    shade: f32,
) {
    let skin = skin.fitted(art);
    surf(art, [1, pieces], skin, |u, v| {
        let p = curve(path, v);
        let d = (curve(path, v + 0.02) - curve(path, v - 0.02)).normalize();
        (
            p + d.cross(face).normalize() * (half * (1.0 - 2.0 * u)),
            shade,
        )
    });
}

/// A round cord along the curve through `path`, `r` thick. One of bare
/// metal is a turned edge, and so a fitting.
fn cord(art: &mut Art, pieces: usize, path: &[Vec3], r: f32, sides: usize, skin: Skin) {
    let skin = skin.fitted(art);
    let hint = Vec3::new(0.31, 0.43, 0.85);
    surf(art, [sides, pieces], skin, |u, v| {
        let p = curve(path, v);
        let d = (curve(path, v + 0.02) - curve(path, v - 0.02)).normalize();
        let x = d.cross(hint).normalize();
        let y = d.cross(x);
        let (sin, cos) = (-TAU * u).sin_cos();
        (p + (x * cos + y * sin) * r, 1.0)
    });
}

/// The head of a rivet or a stud standing on `p`, out along `n`: a
/// fitting, if it is of metal.
fn stud(art: &mut Art, p: Vec3, n: Vec3, r: f32, m: Mat) {
    let m = fitted(art, m);
    let x = n.any_orthonormal_vector();
    let z = n.cross(x);
    let ring = |k: usize| {
        let (sin, cos) = (TAU * k as f32 / 5.0).sin_cos();
        p + (x * cos - z * sin) * r
    };
    for k in 0..5 {
        art.tri(p + n * r * 0.8, ring(k + 1), ring(k), m);
    }
}

/// A buckle on its strap at `p`, facing `n`, the strap running along
/// `run`, `size` the length of its picture. The small ones are no more than
/// painted, and the paint is as fine as the rarity. On an epic piece and
/// better, one big enough to be seen is a plate of the fitting metal with
/// the stone set in the middle of it.
fn buckle(art: &mut Art, p: Vec3, n: Vec3, run: Vec3, size: f32) {
    let down = run.cross(n).normalize();
    let (a, b) = (run.normalize() * size * 0.5, down * size * 0.43);
    let lift = n.normalize() * size * 0.14;
    // A tablet, its face the picture and its edges in the strap's shade.
    let c = [p - a + b, p + a + b, p + a - b, p - a - b];
    let edge = Mat::new(layer::LEATHER, 0.4, 0.33, 0.28);
    for k in 0..4 {
        let (p, q) = (c[k], c[(k + 1) % 4]);
        art.quad([p, q, q + lift, p + lift], edge);
    }
    surf(art, [1, 1], Skin::cut(cut::BUCKLE), |u, v| {
        (p + lift + a * (2.0 * u - 1.0) + b * (2.0 * v - 1.0), 1.0)
    });
    if size < 0.045 || !art.jewelled() {
        return;
    }
    // It lies over the painted one, its four sides sloped up to the stone so
    // that each takes the light its own way.
    let m = laid_metal(art);
    let n = n.normalize();
    let ring = |s: f32, t: f32, high: f32| {
        [(-1.0, 1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)]
            .map(|(x, y)| p + lift + a * (s * x - 0.1) + b * (t * y) + n * (high * size))
    };
    let (outer, inner) = (ring(0.68, 0.94, 0.012), ring(0.3, 0.42, 0.05));
    for k in 0..4 {
        let l = (k + 1) % 4;
        art.quad([outer[k], outer[l], inner[l], inner[k]], m);
    }
    let middle = p + lift - a * 0.1 + n * (0.02 * size);
    gem(art, 5, middle, n, 0.25 * size);
}

/// Runs `f`, which models a thing standing and facing -Z, and lays it down
/// on its back: its foot to -Z, what faced -Z facing up.
fn laid(art: &mut Art, f: impl FnOnce(&mut Art)) {
    art.transformed(Affine3A::from_rotation_x(PI / 2.0), f);
}

/// Runs `f` twice, for the two of a pair: as it is built, for the wearer's
/// right, at +X, and mirrored. Moved `apart` from the middle and turned by
/// `turn` about the upright, out if it is more than 0.
fn pair(art: &mut Art, apart: f32, turn: f32, f: impl FnOnce(&mut Art)) {
    art.mirrored(|a| {
        a.transformed(
            Affine3A::from_rotation_translation(Quat::from_rotation_y(turn), Vec3::X * apart),
            f,
        );
    });
}

/// One ring of a [`shell`]: how high it is, how far it reaches to the
/// sides and to front and back, and how far back its middle stands.
type Ring = [f32; 4];

/// The place at the angle `a` (0 in front, rising towards +X) round a
/// shell of `rings`, listed from the top down, `v` down it.
fn on_shell(rings: &[Ring], a: f32, v: f32) -> Vec3 {
    let last = rings.len() - 1;
    let x = v.clamp(0.0, 1.0) * last as f32;
    let i = (x as usize).min(last - 1);
    let r: Ring = std::array::from_fn(|k| lerp(rings[i][k], rings[i + 1][k], x - i as f32));
    Vec3::new(r[1] * a.sin(), r[0], r[3] - r[2] * a.cos())
}

/// A round shell about the upright through `rings`, from the angle `from`
/// on the viewer's left to `to` on the right ([`on_shell`]): all the way
/// round from PI to -PI, its seam behind. `shade` is asked for each angle
/// and place down it.
fn shell(
    art: &mut Art,
    sides: usize,
    rings: &[Ring],
    (from, to): (f32, f32),
    skin: Skin,
    shade: impl Fn(f32, f32) -> f32,
) {
    surf(art, [sides, rings.len() - 1], skin, |u, v| {
        let a = lerp(from, to, u);
        (on_shell(rings, a, v), shade(a, v))
    });
}

/// The inside of a [`shell`], seen where it is open.
fn lining(art: &mut Art, sides: usize, rings: &[Ring], (from, to): (f32, f32), skin: Skin) {
    surf(art, [sides, rings.len() - 1], skin, |u, v| {
        (on_shell(rings, lerp(to, from, u), v), 1.0)
    });
}

/// All the way round a [`shell`].
const ROUND: (f32, f32) = (PI, -PI);

/// No shade: for what the light alone models well enough.
fn plain(_: f32, _: f32) -> f32 {
    1.0
}

/// How a tube of cloth or plate that lies on its back goes, from its top
/// down: the line it follows, how wide it is and how thick, all evenly
/// spaced. For sleeves, legs, and what is strapped round them.
struct Tube<'a> {
    path: &'a [Vec3],
    wide: &'a [f32],
    thick: &'a [f32],
}

impl Tube<'_> {
    /// Its middle at `t`, and the way across it to the viewer's right.
    fn middle(&self, t: f32) -> (Vec3, Vec3) {
        let p = curve(self.path, t);
        let d = (curve(self.path, t + 0.02) - curve(self.path, t - 0.02)).normalize();
        (p, d.cross(Vec3::Z).normalize())
    }

    /// The place at `u` across its front, and `t` down it, `proud` out from
    /// its face.
    fn place(&self, u: f32, t: f32, proud: f32) -> Vec3 {
        let (p, right) = self.middle(t);
        let (sin, cos) = (PI * u).sin_cos();
        let (w, d) = (
            along_values(self.wide, t) + proud,
            along_values(self.thick, t) + proud,
        );
        p - right * (w * cos) - Vec3::Z * (d * sin)
    }

    /// Its front, from `t0` to `t1` down it, standing `proud`. `fold` gives
    /// how far the stuff is lifted at (`u`, `t`), and is shaded for it.
    fn front(
        &self,
        art: &mut Art,
        cells: [usize; 2],
        (t0, t1): (f32, f32),
        proud: f32,
        skin: Skin,
        fold: impl Fn(f32, f32) -> f32,
    ) {
        surf(art, cells, skin, |u, v| {
            let t = lerp(t0, t1, v);
            let lift = fold(u, t);
            (self.place(u, t, proud + lift), self.shade(u, lift))
        });
    }

    /// How light its front is at `u` across it, where it is lifted by
    /// `lift`.
    fn shade(&self, u: f32, lift: f32) -> f32 {
        // The sides turn away into their own shadow on the floor.
        let turned = 1.0 - 0.5 * (2.0 * u - 1.0).abs().powi(4);
        turned * (1.0 + 55.0 * lift).clamp(0.45, 1.5)
    }

    /// `count` steel lames down it from `t0` to `t1`, each standing out
    /// over the one below it at its foot and lit along that edge.
    fn lames(
        &self,
        art: &mut Art,
        sides: usize,
        (t0, t1): (f32, f32),
        count: usize,
        proud: f32,
        m: Mat,
    ) {
        let step = (t1 - t0) / count as f32;
        for k in 0..count {
            let top = t0 + step * k as f32;
            surf(art, [sides, 2], Skin::Of(m), |u, v| {
                let t = top + step * 1.12 * v;
                let turned = 1.0 - 0.45 * (2.0 * u - 1.0).abs().powi(4);
                let shade = [0.5, 1.0, 1.55][(v * 2.0).round() as usize];
                (self.place(u, t, proud + 0.007 * v), turned * shade)
            });
        }
    }

    /// A strap round its front at `t`, `half` wide either side, with a
    /// buckle on it if `buckled`.
    fn strapped(&self, art: &mut Art, t: f32, half: f32, proud: f32, buckled: bool, skin: Skin) {
        let length = self
            .path
            .windows(2)
            .map(|w| w[0].distance(w[1]))
            .sum::<f32>();
        let dt = half / length;
        let skin = skin.fitted(art);
        surf(art, [5, 1], skin, |u, v| {
            let turned = 1.0 - 0.4 * (2.0 * u - 1.0).abs().powi(4);
            (self.place(u, lerp(t - dt, t + dt, v), proud), turned)
        });
        if buckled {
            let (_, right) = self.middle(t);
            let p = self.place(0.5, t, proud);
            buckle(art, p, Vec3::NEG_Z, right, half * 2.9);
        }
    }

    /// The dark mouth of it at its foot.
    fn mouth(&self, art: &mut Art, n: usize) {
        let (p, _) = self.middle(1.0);
        let d = (curve(self.path, 1.0) - curve(self.path, 0.97)).normalize() * 0.0015;
        for k in 0..n {
            let (a, b) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
            art.tri(
                p + d,
                self.place(a, 1.0, -0.002) + d,
                self.place(b, 1.0, -0.002) + d,
                INSIDE,
            );
        }
    }
}

/// Nothing lifted: for what lies smooth.
fn flat(_: f32, _: f32) -> f32 {
    0.0
}
