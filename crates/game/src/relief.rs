//! Small things carved and lit: what the sigils are made with
//! ([`crate::etching`]). A picture is a list of pieces laid one over
//! another, each a shape with a finish and a way of standing up out of the
//! ground: a dome, a blade's two slopes, a flat plate with its edges taken
//! off, a cut into what is under it, or a light. They are lit by the fire
//! the pictures of things are taken by ([`crate::icon_sheet`]), so that the
//! two sit together on a screen.
//!
//! Shapes are drawn in a square a hundred units a side, x to the right and
//! y down.

use engine::{
    Image,
    glam::{Vec2, Vec3},
};

use crate::icon_sheet::{EDGE, FILL, FILL_DIR, KEY, KEY_DIR, SHADE, linear, srgb8};

/// Units across the square everything is drawn in.
pub const SIDE: f32 = 100.0;
/// Samples across a pixel, each way.
const FINE: u32 = 2;
/// How far outside a shape it still does anything: its shadow and its glow.
const REACH: f32 = 14.0;
const FAR: f32 = 1e3;
/// How far towards the fire a thing stands that shades a point, each way.
const SHADE_OFF: f32 = 2.4;

/// How the surface of a finish is broken up.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Grain {
    /// Beaten: broad shallow dents.
    Beaten,
    /// Fibres that run along the shape.
    Along,
    /// Pits and grit.
    Pitted,
    /// Next to none.
    Fine,
}

/// What a piece is made of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Finish {
    colour: [u8; 3],
    /// How bright and how tight a sheen it takes.
    gloss: f32,
    grain: Grain,
    /// How deep the grain is.
    rough: f32,
    /// For a light, the colour of its heart; `colour` is what it throws.
    heart: Option<[u8; 3]>,
}

const fn finish(colour: [u8; 3], gloss: f32, grain: Grain, rough: f32) -> Finish {
    Finish {
        colour,
        gloss,
        grain,
        rough,
        heart: None,
    }
}

/// A light that throws `colour`, pale at its heart.
pub const fn light(colour: [u8; 3], heart: [u8; 3]) -> Finish {
    Finish {
        colour,
        gloss: 0.0,
        grain: Grain::Fine,
        rough: 0.0,
        heart: Some(heart),
    }
}

/// What settles on anything that has been down here a while.
const GRIME: [u8; 3] = [40, 29, 19];

pub const STEEL: Finish = finish([118, 119, 117], 0.6, Grain::Beaten, 0.5);
pub const IRON: Finish = finish([64, 61, 58], 0.4, Grain::Beaten, 1.0);
pub const BRASS: Finish = finish([116, 90, 45], 0.5, Grain::Beaten, 0.9);
pub const BONE: Finish = finish([160, 143, 106], 0.08, Grain::Pitted, 0.8);
pub const HIDE: Finish = finish([112, 76, 45], 0.08, Grain::Pitted, 1.0);
pub const LEATHER: Finish = finish([78, 50, 31], 0.14, Grain::Pitted, 0.6);
pub const WOOD: Finish = finish([98, 66, 38], 0.08, Grain::Along, 1.0);
pub const STONE: Finish = finish([104, 98, 88], 0.05, Grain::Pitted, 1.0);
pub const CLOTH: Finish = finish([44, 66, 116], 0.04, Grain::Along, 0.5);
pub const PAPER: Finish = finish([150, 132, 94], 0.03, Grain::Along, 0.5);
pub const HAIR: Finish = finish([88, 74, 56], 0.10, Grain::Along, 1.0);
pub const ICE: Finish = finish([104, 134, 158], 0.8, Grain::Beaten, 0.5);
pub const SKIN: Finish = finish([156, 108, 76], 0.10, Grain::Fine, 0.3);
/// Wet, and dark.
pub const BLOOD: Finish = finish([118, 16, 12], 0.6, Grain::Fine, 0.2);
/// The inside of an eye socket or a mouth.
pub const DARK: Finish = finish([16, 12, 10], 0.0, Grain::Fine, 0.0);

pub const EMBER: Finish = light([188, 70, 20], [246, 190, 104]);
pub const RAGE: Finish = light([160, 24, 15], [236, 104, 70]);
pub const FROST: Finish = light([48, 92, 160], [172, 206, 232]);
pub const VENOM: Finish = light([82, 128, 40], [190, 212, 118]);
pub const SOUL: Finish = light([40, 134, 114], [164, 226, 206]);

type Within = Box<dyn Fn(Vec2) -> f32 + Send + Sync>;

/// A shape: how far a point is outside it, in units; inside is below 0.
pub struct Shape(Within);

fn v(p: (f32, f32)) -> Vec2 {
    Vec2::new(p.0, p.1)
}

/// The outline through `knots`, as short straight lines. A knot
/// marked turns a corner.
fn outline(knots: &[(f32, f32, bool)]) -> Vec<Vec2> {
    const STEPS: usize = 6;
    let n = knots.len();
    let knot = |i: usize| {
        let (x, y, corner) = knots[i % n];
        (Vec2::new(x, y), corner)
    };
    let mut points = Vec::with_capacity(n * STEPS);
    for i in 0..n {
        let ((before, _), (a, a_corner)) = (knot(i + n - 1), knot(i));
        let ((b, b_corner), (after, _)) = (knot(i + 1), knot(i + 2));
        // Straight away from a corner; elsewhere the way its neighbours lie.
        let straight = (b - a) * 0.8;
        let out = if a_corner {
            straight
        } else {
            (b - before) / 2.0
        };
        let into = if b_corner {
            straight
        } else {
            (after - a) / 2.0
        };
        points.extend((0..STEPS).map(|s| {
            let t = s as f32 / STEPS as f32;
            let (t2, t3) = (t * t, t * t * t);
            a * (2.0 * t3 - 3.0 * t2 + 1.0)
                + out * (t3 - 2.0 * t2 + t)
                + b * (3.0 * t2 - 2.0 * t3)
                + into * (t3 - t2)
        }));
    }
    points
}

/// How far `p` is outside `outline`, in units; inside it is below 0.
fn outside(outline: &[Vec2], p: Vec2) -> f32 {
    let mut nearest = f32::MAX;
    let mut inside = false;
    let mut a = outline[outline.len() - 1];
    for &b in outline {
        let (side, to) = (b - a, p - a);
        let along = (to.dot(side) / side.length_squared().max(1e-9)).clamp(0.0, 1.0);
        nearest = nearest.min((to - side * along).length_squared());
        if (a.y <= p.y) != (b.y <= p.y) && p.x < a.x + to.y / side.y * side.x {
            inside = !inside;
        }
        a = b;
    }
    let d = nearest.sqrt();
    if inside { -d } else { d }
}

/// A round of radius `r`.
pub fn disc(x: f32, y: f32, r: f32) -> Shape {
    Shape(Box::new(move |p| p.distance(Vec2::new(x, y)) - r))
}

/// An oval, `rx` by `ry` from its middle.
pub fn oval(x: f32, y: f32, rx: f32, ry: f32) -> Shape {
    let r = Vec2::new(rx, ry);
    Shape(Box::new(move |p| {
        let q = p - Vec2::new(x, y);
        let (near, steep) = ((q / r).length(), (q / (r * r)).length());
        if steep < 1e-6 {
            -rx.min(ry)
        } else {
            near * (near - 1.0) / steep
        }
    }))
}

/// A shape with straight sides and sharp corners.
pub fn plate(points: &[(f32, f32)]) -> Shape {
    let line: Vec<Vec2> = points.iter().copied().map(v).collect();
    Shape(Box::new(move |p| outside(&line, p)))
}

/// A shape with a soft edge through every point.
pub fn soft(points: &[(f32, f32)]) -> Shape {
    let knots: Vec<_> = points.iter().map(|&(x, y)| (x, y, false)).collect();
    mixed(&knots)
}

/// A shape through every point, turning a sharp corner at those marked.
pub fn mixed(knots: &[(f32, f32, bool)]) -> Shape {
    let line = outline(knots);
    Shape(Box::new(move |p| outside(&line, p)))
}

/// A stroke through every point, each with half the stroke's width there,
/// bending smoothly from one to the next. Its ends are round, or run out to
/// nothing where the width does.
pub fn stroke(knots: &[(f32, f32, f32)]) -> Shape {
    const STEPS: usize = 8;
    let at = |i: isize| Vec3::from(knots[i.clamp(0, knots.len() as isize - 1) as usize]);
    let mut line = vec![at(0)];
    for i in 0..knots.len() as isize - 1 {
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        line.extend((1..=STEPS).map(|s| {
            let t = s as f32 / STEPS as f32;
            let bend = 2.0 * b
                + (c - a) * t
                + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
                + (3.0 * b - a - 3.0 * c + d) * t * t * t;
            bend * 0.5
        }));
    }
    Shape(Box::new(move |p| {
        line.windows(2).fold(FAR, |near, ends| {
            let (a, b) = (ends[0], ends[1]);
            let (side, to) = (b.truncate() - a.truncate(), p - a.truncate());
            let along = (to.dot(side) / side.length_squared().max(1e-9)).clamp(0.0, 1.0);
            let wide = a.z + (b.z - a.z) * along;
            near.min((to - side * along).length() - wide.max(0.0))
        })
    }))
}

/// Part of a round, `r` from its middle, from one angle to another in
/// degrees (0 to the right, 90 down), its half width going from `from.1`
/// through `middle` to `to.1`.
pub fn arc(x: f32, y: f32, r: f32, from: (f32, f32), middle: f32, to: (f32, f32)) -> Shape {
    const KNOTS: usize = 12;
    let knots: Vec<_> = (0..=KNOTS)
        .map(|i| {
            let t = i as f32 / KNOTS as f32;
            let a = (from.0 + (to.0 - from.0) * t).to_radians();
            let wide = if t < 0.5 {
                from.1 + (middle - from.1) * (t * 2.0)
            } else {
                middle + (to.1 - middle) * (t * 2.0 - 1.0)
            };
            (x + r * a.cos(), y + r * a.sin(), wide)
        })
        .collect();
    stroke(&knots)
}

/// A line of straight runs that turns a sharp corner at every point, each
/// with half its width there: a crack.
pub fn jag(knots: &[(f32, f32, f32)]) -> Shape {
    knots
        .windows(2)
        .map(stroke)
        .reduce(Shape::and)
        .expect("there are two points or more")
}

/// A ring lying flat, `wide` across its band at the sides.
pub fn hoop(x: f32, y: f32, rx: f32, ry: f32, wide: f32) -> Shape {
    let thin = wide * (0.35 + 0.65 * ry / rx);
    oval(x, y, rx, ry).less(oval(x, y, rx - wide, ry - thin))
}

/// `shape`, drawn about the corner of the square, turned and put at `at`.
pub fn put(shape: Shape, degrees: f32, at: (f32, f32)) -> Shape {
    shape.turned(degrees, 0.0, 0.0).moved(at.0, at.1)
}

/// How far outside a fire a point is, in units, for each part its heat is
/// short of none.
const HEAT: f32 = 18.0;

/// A fire burning up from (`x`, `foot`), `tall` units to its tip and `wide`
/// from its middle to its side. It is noise that climbs: swayed more the
/// higher it goes, drawn out in streaks, and torn through towards the top.
/// Each `seed` is another moment of it.
pub fn fire(x: f32, foot: f32, tall: f32, wide: f32, seed: u32) -> Piece {
    let at = Vec2::new(seed as f32 * 17.3, seed as f32 * 31.7);
    // The noise was fitted to a fire of this size.
    let (scale_x, scale_y) = (15.0 / wide, 55.0 / tall);
    let burn = move |p: Vec2| {
        let (px, py) = ((p.x - x) * scale_x, (p.y - foot) * scale_y);
        let climb = |across: f32, wide: f32, long: f32, more: Vec2| {
            noise(Vec2::new(across / wide, (py + 62.0) / long) + at + more)
        };
        let h = -py / 55.0;
        if h < -0.02 {
            return FAR;
        }
        let up = h.clamp(0.0, 1.2);
        let side = px + 50.5;
        let u = px
            + climb(side, 30.0, 17.0, Vec2::ZERO) * 9.0 * up
            + climb(side, 11.0, 10.0, Vec2::ZERO) * 4.2 * up.powf(0.8)
            + climb(side, 5.0, 6.0, Vec2::ZERO) * 1.3 * up;
        // Fullest a little way up, and drawn out to nothing.
        let belly = 15.0 + 5.5 * ((up / 0.62).min(1.0) * std::f32::consts::PI).sin();
        let half = belly * (1.0 - up).max(0.0).powf(0.55);
        let core = 1.0 - u.abs() / half.max(2.2);
        let streak = |n: f32| 1.0 - n.abs() * 1.6;
        let broad = streak(climb(u, 4.2, 19.0, Vec2::new(0.0, 3.0)));
        let fine = streak(climb(u, 2.1, 12.0, Vec2::new(9.0, 0.0)));
        let torn = ease(-0.1, 0.75, climb(u, 6.2, 15.0, Vec2::new(40.0, 0.0)));
        let heat = 0.92 * core + 0.3 * broad * (0.3 + up) + 0.08 * fine + 0.05
            - (1.2 * torn + 0.16) * up
            - 1.6 * ease(0.86, 1.04, h);
        -heat * HEAT
    };
    Shape(Box::new(burn)).piece(Rise::Fire, EMBER)
}

/// The colour of fire at `heat`: dull red at its torn edge, orange, gold,
/// and a pale heart at 1.
fn burning(heat: f32) -> Vec3 {
    const RAMP: [(f32, [f32; 3]); 7] = [
        (0.0, [70.0, 8.0, 2.0]),
        (0.18, [150.0, 24.0, 5.0]),
        (0.36, [214.0, 66.0, 10.0]),
        (0.55, [244.0, 124.0, 24.0]),
        (0.74, [252.0, 184.0, 66.0]),
        (0.9, [255.0, 226.0, 140.0]),
        (1.0, [255.0, 244.0, 200.0]),
    ];
    let heat = heat.clamp(0.0, 1.0);
    let next = RAMP
        .iter()
        .position(|&(at, _)| at >= heat)
        .unwrap_or(0)
        .max(1);
    let ((from, a), (to, b)) = (RAMP[next - 1], RAMP[next]);
    let colour = Vec3::from(a).lerp(Vec3::from(b), (heat - from) / (to - from));
    Vec3::from(colour.to_array().map(|c| linear(c / 255.0)))
}

impl Shape {
    /// This and `other` as one.
    pub fn and(self, other: Shape) -> Shape {
        Shape(Box::new(move |p| (self.0)(p).min((other.0)(p))))
    }

    /// This with `other` taken out of it.
    pub fn less(self, other: Shape) -> Shape {
        Shape(Box::new(move |p| (self.0)(p).max(-(other.0)(p))))
    }

    /// Only what this and `other` share.
    pub fn within(self, other: Shape) -> Shape {
        Shape(Box::new(move |p| (self.0)(p).max((other.0)(p))))
    }

    /// This and the same again in a glass down the middle.
    pub fn mirrored(self) -> Shape {
        Shape(Box::new(move |p| {
            (self.0)(p).min((self.0)(Vec2::new(SIDE - p.x, p.y)))
        }))
    }

    /// Turned by `degrees` with the clock about (`x`, `y`).
    pub fn turned(self, degrees: f32, x: f32, y: f32) -> Shape {
        let (middle, back) = (Vec2::new(x, y), Vec2::from_angle(-degrees.to_radians()));
        Shape(Box::new(move |p| {
            (self.0)(middle + back.rotate(p - middle))
        }))
    }

    /// `n` of it, evenly round (`x`, `y`).
    pub fn round(self, n: u32, x: f32, y: f32) -> Shape {
        let middle = Vec2::new(x, y);
        let turns: Vec<Vec2> = (0..n)
            .map(|i| Vec2::from_angle(std::f32::consts::TAU * i as f32 / n as f32))
            .collect();
        Shape(Box::new(move |p| {
            turns.iter().fold(FAR, |near, turn| {
                near.min((self.0)(middle + turn.rotate(p - middle)))
            })
        }))
    }

    /// Moved by (`x`, `y`).
    pub fn moved(self, x: f32, y: f32) -> Shape {
        Shape(Box::new(move |p| (self.0)(p - Vec2::new(x, y))))
    }

    /// Rounded over its edge, and flat on top beyond `bevel` units in.
    pub fn domed(self, bevel: f32, of: Finish) -> Piece {
        self.piece(Rise::Dome(bevel), of)
    }

    /// Two slopes that meet in a ridge along its middle: a blade.
    pub fn ridged(self, of: Finish) -> Piece {
        self.piece(Rise::Ridge, of)
    }

    /// Flat, its edge taken off at a slant `bevel` units wide.
    pub fn flat(self, bevel: f32, of: Finish) -> Piece {
        self.piece(Rise::Flat(bevel), of)
    }

    /// Cut down into what is under it. Where there is nothing it does
    /// nothing, so a cut may run over an edge.
    pub fn cut(self) -> Piece {
        self.piece(Rise::Cut, DARK)
    }

    /// A hole into what is under it: dark inside, its lip catching the
    /// fire. An eye socket, a mouth, the bore of a gun.
    pub fn hole(self) -> Piece {
        self.piece(Rise::Hole, DARK)
    }

    /// A shade on what is under it, and no edge to it: it deepens from
    /// nothing at the shape's edge to its full dark `fade` units in.
    pub fn shadow(self, fade: f32) -> Piece {
        self.piece(Rise::Shadow(fade), DARK)
    }

    /// A light: a pale heart, its colour round that, and its glow on
    /// whatever is near.
    pub fn lit(self, of: Finish) -> Piece {
        debug_assert!(of.heart.is_some(), "only a light can be lit");
        self.piece(Rise::Light, of)
    }

    fn piece(self, rise: Rise, of: Finish) -> Piece {
        Piece {
            shape: self,
            rise,
            of,
            inlaid: false,
            shade: 1.0,
        }
    }
}

/// How a piece stands up out of the ground.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Rise {
    Dome(f32),
    Ridge,
    Flat(f32),
    Cut,
    Hole,
    Shadow(f32),
    Light,
    Fire,
}

/// One piece of a picture.
pub struct Piece {
    shape: Shape,
    rise: Rise,
    of: Finish,
    inlaid: bool,
    shade: f32,
}

impl Piece {
    /// Only where there is something under it already.
    pub fn inlaid(mut self) -> Piece {
        self.inlaid = true;
        self
    }

    /// Its finish made lighter or darker.
    pub fn shaded(mut self, by: f32) -> Piece {
        self.shade = by;
        self
    }

    /// Its finish in another colour: a red cloth, a green skin.
    pub fn dyed(mut self, colour: [u8; 3]) -> Piece {
        self.of.colour = colour;
        self
    }

    /// Whether it is a light.
    pub fn is_light(&self) -> bool {
        matches!(self.rise, Rise::Light | Rise::Fire)
    }

    /// The colour of its finish, or that a light throws.
    pub fn colour(&self) -> [u8; 3] {
        self.of.colour
    }
}

/// What has been laid at one sample so far.
#[derive(Clone, Copy)]
struct Laid {
    colour: Vec3,
    /// The way it slopes: how fast it rises, across and down.
    slope: Vec2,
    gloss: f32,
    /// How much light reaches it.
    open: f32,
    /// Light of its own, and light thrown on it.
    glow: Vec3,
    thrown: Vec3,
    cover: f32,
    /// How far it is from anything solid.
    clear: f32,
}

fn rgb(c: [u8; 3]) -> Vec3 {
    Vec3::from(c.map(|v| linear(f32::from(v) / 255.0)))
}

fn ease(from: f32, to: f32, at: f32) -> f32 {
    let t = ((at - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Smooth noise, -1 to 1, a hill or a hollow to a unit.
fn noise(p: Vec2) -> f32 {
    let cell = p.floor();
    let t = p - cell;
    let t = t * t * (3.0 - 2.0 * t);
    let at = |dx: i32, dy: i32| {
        let (x, y) = (cell.x as i32 + dx, cell.y as i32 + dy);
        let mut h = (x as u32).wrapping_mul(0x9E37_79B9) ^ (y as u32).wrapping_mul(0x85EB_CA6B);
        h ^= h >> 15;
        h = h.wrapping_mul(0xC2B2_AE35);
        h ^= h >> 13;
        (h & 0xffff) as f32 / 32767.5 - 1.0
    };
    let (top, foot) = (
        at(0, 0) + (at(1, 0) - at(0, 0)) * t.x,
        at(0, 1) + (at(1, 1) - at(0, 1)) * t.x,
    );
    top + (foot - top) * t.y
}

impl Grain {
    /// How high the grain stands at `p`, `d` outside the shape's edge.
    fn at(self, p: Vec2, d: f32) -> f32 {
        match self {
            Grain::Beaten => noise(p / 7.0) + 0.35 * noise(p / 2.2 + 40.0),
            // Along lines that keep the same way in from the edge.
            Grain::Along => {
                let run = noise(Vec2::new(d * 1.1, (p.x + p.y) * 0.05));
                run + 0.5 * noise(Vec2::new(d * 2.7, (p.x + p.y) * 0.09 + 9.0))
            }
            Grain::Pitted => 0.7 * noise(p / 3.4) + 0.6 * noise(p / 1.5 + 17.0),
            Grain::Fine => noise(p / 5.0),
        }
    }
}

/// `pieces` as a picture `size` pixels square, `margin` of them left clear
/// round the square they are drawn in.
pub fn carve(pieces: &[Piece], size: u32, margin: f32) -> Image {
    let unit = SIDE / ((size as f32 - 2.0 * margin) * FINE as f32);
    let ground = lay(
        pieces,
        (size * FINE) as usize,
        unit,
        [-margin * FINE as f32; 2],
    );
    develop(&ground, size, FINE, |x, y| {
        // How near the end of the tile.
        let end = x.min(y).min(size - 1 - x).min(size - 1 - y) as f32;
        (y as f32 / size as f32, ease(0.5, margin.max(1.0), end))
    })
}

/// One tile, `size` pixels square, of a picture too big to be one: the
/// picture is `side` units a side at `unit` units to a pixel, and the tile
/// begins at pixel `from` of it. Tiles that overlap agree where they do.
pub fn carve_part(pieces: &[Piece], side: f32, unit: f32, size: u32, from: [i32; 2]) -> Image {
    // Carved with some of its neighbours, whose shade falls on it.
    let more = (SHADE_OFF / unit) as u32 + 2;
    let whole = size + 2 * more;
    let first = from.map(|v| (v - more as i32) as f32);
    let ground = lay(pieces, whole as usize, unit, first);
    let picture = develop(&ground, whole, 1, |_, y| {
        ((first[1] + y as f32) * unit / side, 1.0)
    });
    Image::from_fn(size, size, |x, y| picture.get(x + more, y + more))
}

/// `pieces` laid one over another, on `n` samples each way `unit` units
/// apart, the first of them at `from`.
fn lay(pieces: &[Piece], n: usize, unit: f32, from: [f32; 2]) -> Vec<Laid> {
    let at = |x: usize, y: usize| (Vec2::new(x as f32, y as f32) + 0.5 + Vec2::from(from)) * unit;
    let mut ground = vec![
        Laid {
            colour: Vec3::ZERO,
            slope: Vec2::ZERO,
            gloss: 0.0,
            open: 1.0,
            glow: Vec3::ZERO,
            thrown: Vec3::ZERO,
            cover: 0.0,
            clear: FAR,
        };
        n * n
    ];
    let mut far = vec![FAR; n * n];
    for piece in pieces {
        measure(piece, &mut far, n, at, unit);
        for y in 0..n {
            for x in 0..n {
                let d = far[y * n + x];
                if d < REACH {
                    let side = |x: usize, y: usize| far[y * n + x];
                    let uphill = Vec2::new(
                        side((x + 1).min(n - 1), y) - side(x.saturating_sub(1), y),
                        side(x, (y + 1).min(n - 1)) - side(x, y.saturating_sub(1)),
                    ) / (2.0 * unit);
                    // What stands towards the fire throws its shade here.
                    let off = (SHADE_OFF / unit) as usize;
                    let shaded = side(x.saturating_sub(off), y.saturating_sub(off));
                    piece.lay(&mut ground[y * n + x], at(x, y), d, uphill, shaded, unit);
                }
            }
        }
    }
    ground
}

/// How far every sample is outside `piece`, whole blocks well clear of it
/// passed over.
fn measure(piece: &Piece, far: &mut [f32], n: usize, at: impl Fn(usize, usize) -> Vec2, unit: f32) {
    const BLOCK: usize = 8;
    let clear = REACH + BLOCK as f32 * unit;
    for by in (0..n).step_by(BLOCK) {
        for bx in (0..n).step_by(BLOCK) {
            let middle = at(bx + BLOCK / 2, by + BLOCK / 2);
            let skip = (piece.shape.0)(middle) > clear;
            for y in by..(by + BLOCK).min(n) {
                for x in bx..(bx + BLOCK).min(n) {
                    far[y * n + x] = if skip { FAR } else { (piece.shape.0)(at(x, y)) };
                }
            }
        }
    }
}

impl Piece {
    /// Lays it over `under` at `p`, `d` outside its edge, the way out being
    /// `out`; `shaded` is how far outside it the point is that stands
    /// between here and the fire.
    fn lay(&self, under: &mut Laid, p: Vec2, d: f32, out: Vec2, shaded: f32, unit: f32) {
        let cover = (0.5 - d / unit).clamp(0.0, 1.0);
        match self.rise {
            Rise::Cut | Rise::Hole => {
                let deep = ease(0.6, -1.6, d);
                let dark = if self.rise == Rise::Hole { 0.97 } else { 0.72 };
                under.open *= 1.0 - dark * deep;
                under.glow *= 1.0 - deep;
                // Its far lip catches the fire; its near one is in shade.
                under.slope += out * ease(2.4, 0.2, d.abs()) * 1.1;
                under.gloss *= 1.0 - 0.8 * deep;
                return;
            }
            Rise::Shadow(fade) => {
                under.open *= 1.0 - 0.9 * ease(0.0, -fade, d);
                return;
            }
            Rise::Light | Rise::Fire => {
                let (own, heart) = (rgb(self.of.colour), rgb(self.of.heart.unwrap_or_default()));
                let near = (1.0 - d.max(0.0) / REACH).clamp(0.0, 1.0);
                under.thrown += own * near.powi(3) * 0.42 * self.shade * (1.0 - cover);
                let (hot, cover) = if self.rise == Rise::Fire {
                    let heat = -d / HEAT;
                    (burning(heat), ease(0.0, 0.05, heat))
                } else {
                    (own.lerp(heart, ease(0.0, -4.5, d)) * self.shade, cover)
                };
                let cover = if self.inlaid {
                    cover * under.cover.min(1.0)
                } else {
                    cover
                };
                under.glow = under.glow.lerp(hot, cover);
                under.colour = under.colour.lerp(Vec3::ZERO, cover);
                under.gloss *= 1.0 - cover;
                under.cover += (1.0 - under.cover) * cover;
                return;
            }
            _ => {}
        }
        // Its shade, on what is under it.
        let shadow = ease(1.5, -2.5, shaded) * 0.6 + ease(2.6, 0.0, d) * 0.35;
        under.open *= 1.0 - shadow.min(0.8) * (1.0 - cover);
        let cover = if self.inlaid {
            cover * under.cover
        } else {
            under.clear = under.clear.min(d);
            cover
        };
        if cover <= 0.0 {
            return;
        }
        let deep = (-d).max(0.0);
        let steep = match self.rise {
            Rise::Dome(bevel) => {
                let t = (deep / bevel).min(1.0);
                1.5 * (1.0 - t) / (1.0 - (1.0 - t) * (1.0 - t)).max(0.12).sqrt()
            }
            Rise::Ridge => 0.85,
            Rise::Flat(bevel) => 1.1 * ease(bevel + 0.6, bevel - 0.6, deep),
            Rise::Cut | Rise::Hole | Rise::Shadow(_) | Rise::Light | Rise::Fire => 0.0,
        };
        // The slope runs up away from the edge.
        let grain = self.of.grain.at(p, d);
        const STEP: f32 = 0.7;
        let across = self.of.grain.at(p + Vec2::X * STEP, d + out.x * STEP) - grain;
        let down = self.of.grain.at(p + Vec2::Y * STEP, d + out.y * STEP) - grain;
        let slope = -out * steep + Vec2::new(across, down) / STEP * self.of.rough * 0.45;
        // Metal is rubbed bright along its edges and tarnished between.
        let worn = if self.of.gloss > 0.3 {
            0.6 * ease(3.0, 0.4, deep)
        } else {
            0.0
        };
        let tone = self.shade * (1.0 + worn + 0.3 * self.of.rough * grain);
        // Long use: dirt that has settled in patches, and scratches.
        let dirt = ease(
            -0.25,
            0.9,
            noise(p / 11.0 + 7.0) + 0.6 * noise(p / 3.1 + 70.0),
        ) * 0.62;
        let across = Vec2::new((p.x + p.y) * 0.055, (p.x - p.y) * 0.62);
        let scratch = ease(0.62, 0.95, noise(across + 31.0)) * if worn > 0.0 { 0.4 } else { 0.15 };
        let colour = rgb(self.of.colour) * (tone * (1.0 + scratch)).max(0.1);
        let colour = colour.lerp(rgb(GRIME), dirt * self.of.rough.min(1.0));
        under.colour = under.colour.lerp(colour, cover);
        under.slope = under.slope.lerp(slope, cover);
        under.gloss += (self.of.gloss * (1.0 - dirt) - under.gloss) * cover;
        under.open += (1.0 - under.open) * cover;
        under.glow *= 1.0 - cover;
        under.thrown *= 1.0 - cover;
        under.cover += (1.0 - under.cover) * cover;
    }
}

/// The finished picture: every sample lit, then averaged, with a soft dark
/// edge round what is solid and the glow of what is lit outside that. There
/// are `fine` samples across a pixel. `place` tells of a pixel how far down
/// the picture it is, and how much of that edge it may have.
fn develop(ground: &[Laid], size: u32, fine: u32, place: impl Fn(u32, u32) -> (f32, f32)) -> Image {
    let n = size * fine;
    let key_dir = Vec3::new(KEY_DIR.x, -KEY_DIR.y, KEY_DIR.z).normalize();
    let fill_dir = Vec3::new(FILL_DIR.x, -FILL_DIR.y, FILL_DIR.z).normalize();
    let half = (key_dir + Vec3::Z).normalize();
    let dark = rgb(EDGE);
    Image::from_fn(size, size, |px, py| {
        let (mut sum, mut total) = (Vec3::ZERO, 0.0f32);
        let (down, inside) = place(px, py);
        let fall = 0.98 - 0.4 * down;
        for i in 0..fine * fine {
            let s = &ground[((py * fine + i / fine) * n + px * fine + i % fine) as usize];
            let normal = Vec3::new(-s.slope.x, -s.slope.y, 1.0).normalize();
            let key = normal.dot(key_dir).max(0.0);
            let fill = normal.dot(fill_dir).max(0.0);
            let sheen = normal.dot(half).max(0.0).powi(22) * s.gloss;
            let light = (SHADE * 0.75 + KEY * key + FILL * fill) * s.open * fall;
            let metal = s.colour.lerp(Vec3::splat(0.5), 0.35);
            let solid =
                s.colour * (light + s.thrown * 9.0) + KEY * metal * sheen * s.open * fall + s.glow;
            let rim = ease(4.2, 0.3, s.clear) * 0.8 * inside;
            // Thrown light shows on the dark round a thing as well.
            let halo = (s.thrown.max_element() * 1.5).min(0.7) * inside;
            let hue = s.thrown / s.thrown.max_element().max(1e-4) * 0.75;
            let round = halo + rim * (1.0 - halo);
            let behind = (hue * halo + dark * rim * (1.0 - halo)) / round.max(1e-4);
            let all = s.cover + round * (1.0 - s.cover);
            sum += solid * s.cover + behind * round * (1.0 - s.cover);
            total += all;
        }
        if total <= 1e-3 {
            return [EDGE[0], EDGE[1], EDGE[2], 0];
        }
        let c = sum / total;
        let alpha = (total / (fine * fine) as f32 * 255.0).round() as u8;
        [srgb8(c.x), srgb8(c.y), srgb8(c.z), alpha]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: u32 = 64;

    fn at(picture: &Image, x: f32, y: f32) -> [u8; 4] {
        let texel = |v: f32| (v / SIDE * SIZE as f32) as u32;
        picture.get(texel(x), texel(y))
    }

    fn brightness(c: [u8; 4]) -> u32 {
        c[..3].iter().map(|&v| u32::from(v)).sum()
    }

    #[test]
    fn a_dome_is_lit_from_the_upper_left_and_solid_only_where_it_is() {
        let picture = carve(&[disc(50.0, 50.0, 30.0).domed(30.0, BONE)], SIZE, 0.0);
        let (lit, shaded) = (at(&picture, 36.0, 36.0), at(&picture, 66.0, 66.0));
        assert!(
            brightness(lit) > brightness(shaded) * 3 / 2,
            "{lit:?} {shaded:?}"
        );
        assert_eq!((lit[3], shaded[3]), (255, 255));
        assert_eq!(at(&picture, 6.0, 6.0)[3], 0);
    }

    #[test]
    fn a_cut_darkens_what_is_there_and_draws_nothing_where_there_is_nothing() {
        let slab =
            || plate(&[(20.0, 20.0), (80.0, 20.0), (80.0, 80.0), (20.0, 80.0)]).flat(2.0, STONE);
        let cut = stroke(&[(0.0, 50.0, 3.0), (100.0, 50.0, 3.0)]).cut();
        let whole = carve(&[slab()], SIZE, 0.0);
        let split = carve(&[slab(), cut], SIZE, 0.0);
        assert!(brightness(at(&split, 50.0, 50.0)) < brightness(at(&whole, 50.0, 50.0)) * 3 / 4);
        assert_eq!(at(&split, 4.0, 50.0)[3], 0);
    }

    #[test]
    fn a_light_glows_past_its_edge_in_its_own_colour() {
        let picture = carve(&[disc(50.0, 50.0, 12.0).lit(FROST)], SIZE, 0.0);
        let glow = at(&picture, 66.0, 50.0);
        assert!(
            glow[3] > 0 && glow[3] < 255 && glow[2] > glow[0],
            "{glow:?}"
        );
    }

    #[test]
    fn a_fire_is_hottest_at_its_foot_and_burns_out_by_its_tip() {
        let picture = carve(&[fire(50.0, 90.0, 80.0, 20.0, 8)], SIZE, 0.0);
        let row = |y: f32| -> u32 {
            (0..50)
                .map(|x| brightness(at(&picture, x as f32 * 2.0, y)))
                .sum()
        };
        let solid = |y: f32| (0..SIZE).any(|x| picture.get(x, (y * 0.64) as u32)[3] > 200);
        assert!(row(80.0) > row(30.0));
        assert!(solid(80.0) && solid(40.0) && !solid(4.0) && !solid(96.0));
    }

    #[test]
    fn shapes_join_part_and_turn() {
        let near = |shape: &Shape, x, y| (shape.0)(Vec2::new(x, y));
        let moon = disc(50.0, 50.0, 20.0).less(disc(60.0, 50.0, 20.0));
        assert!(near(&moon, 34.0, 50.0) < 0.0 && near(&moon, 55.0, 50.0) > 0.0);
        let pair = disc(20.0, 50.0, 5.0).mirrored();
        assert!(near(&pair, 80.0, 50.0) < 0.0 && near(&pair, 50.0, 50.0) > 0.0);
        // With the clock: from the top to the right.
        let turned = disc(50.0, 20.0, 5.0).turned(90.0, 50.0, 50.0);
        assert!(near(&turned, 80.0, 50.0) < 0.0 && near(&turned, 50.0, 20.0) > 0.0);
        let ring = disc(50.0, 20.0, 5.0).round(4, 50.0, 50.0);
        assert!(near(&ring, 20.0, 50.0) < 0.0 && near(&ring, 50.0, 80.0) < 0.0);
    }
}
