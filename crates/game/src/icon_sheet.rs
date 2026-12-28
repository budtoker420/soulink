//! The inventory's pictures of things: every model a person can pick up,
//! drawn once at startup by a small renderer of our own and packed into
//! texture layers after the painted ones.
//!
//! So a thing in the pack is the very thing that lay on the floor and that
//! is held in the hand: there is no second drawing of it to keep in step,
//! and a new model has its picture the moment it is built. The look is that
//! of a thing held up to a fire in a dark room (`docs/ART.md`, 2.7): lit
//! warm from the upper left, falling to brown shade, with a soft dark edge
//! that parts it from the leather behind.
//!
//! What glows on a model ([`models::Model::accent`]) is kept as a picture of its
//! own in white, so the screen can lay it over in the item's rarity colour.

use std::sync::{
    OnceLock,
    atomic::{AtomicUsize, Ordering},
};

use engine::{
    Color, Image, MeshData, Ui, Vertex,
    glam::{Mat3, Vec2, Vec3},
};

use crate::{
    models::{self, IconView, Model},
    pixel_art::Style,
    textures::{SIZE, layer, makes},
};

/// Pixels across one picture, and how many go across a layer.
const TILE: u32 = 128;
const ACROSS: u32 = SIZE / TILE;
/// Pictures to a layer.
const PER_LAYER: usize = (ACROSS * ACROSS) as usize;
/// Samples across a pixel, each way.
const FINE: usize = 3;
/// Pixels left clear round a picture, so its smaller mip levels do not run
/// into the next one's.
const MARGIN: f32 = 7.0;
/// How much of what a picture shows of a thing cut short
/// ([`IconView::from`]) goes to its fading away.
const FADE: f32 = 0.16;

/// The light a picture is taken by, linear: a fire up to the left and
/// towards the eye, a cool faint fill from the right, and what is left in
/// the shade. In the picture's own space: +X right, +Y up, +Z to the eye.
pub(crate) const KEY_DIR: Vec3 = Vec3::new(-0.52, 0.62, 0.59);
pub(crate) const KEY: Vec3 = Vec3::new(3.3, 2.85, 2.2);
pub(crate) const FILL_DIR: Vec3 = Vec3::new(0.85, -0.1, 0.5);
pub(crate) const FILL: Vec3 = Vec3::new(0.32, 0.36, 0.42);
pub(crate) const SHADE: Vec3 = Vec3::new(0.62, 0.56, 0.48);
/// The dark edge round a thing, sRGB.
pub(crate) const EDGE: [u8; 3] = [14, 11, 8];

/// Which models have pictures: everything that can be an item.
pub fn pictured() -> &'static [Model] {
    static PICTURED: OnceLock<Vec<Model>> = OnceLock::new();
    PICTURED.get_or_init(|| {
        Model::every()
            .iter()
            .copied()
            .filter(|&m| m.is_ground_item() || matches!(m, Model::Arm(..) | Model::HandTorch))
            .collect()
    })
}

/// Where a model's pictures are in the packing: the thing, and its glow.
type Place = Option<(usize, Option<usize>)>;

/// Where a model's pictures are, in the order they are packed: the thing
/// itself, and what glows on it if anything does.
fn places() -> &'static [Place] {
    static PLACES: OnceLock<Vec<Place>> = OnceLock::new();
    PLACES.get_or_init(|| {
        let mut out = vec![None; Model::every().len()];
        let mut next = 0;
        let mut take = || {
            next += 1;
            next - 1
        };
        for m in pictured() {
            let body = take();
            out[m.index()] = Some((body, m.accent().map(|_| take())));
        }
        out
    })
}

/// How many texture layers the pictures fill.
pub fn layer_count() -> usize {
    static COUNT: OnceLock<usize> = OnceLock::new();
    *COUNT.get_or_init(|| tiles().len().div_ceil(PER_LAYER))
}

/// Every picture to take, in packing order: the model, and whether it is
/// what glows on it that is wanted.
fn tiles() -> Vec<(Model, bool)> {
    let mut out = Vec::new();
    for &m in pictured() {
        out.push((m, false));
        if m.accent().is_some() {
            out.push((m, true));
        }
    }
    out
}

/// Takes every picture, given the painted `textures`, and gives them back
/// as whole layers, to follow those.
pub fn layers(textures: &[Image]) -> Vec<Image> {
    let tiles = tiles();
    let next = AtomicUsize::new(0);
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
    let mut taken: Vec<(usize, Image)> = std::thread::scope(|scope| {
        let hands: Vec<_> = (0..workers.min(tiles.len()))
            .map(|_| {
                scope.spawn(|| {
                    let mut done = Vec::new();
                    while let Some((i, &(model, glow))) = {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        tiles.get(i).map(|t| (i, t))
                    } {
                        done.push((i, take(model, glow, textures, TILE)));
                    }
                    done
                })
            })
            .collect();
        hands
            .into_iter()
            .flat_map(|h| h.join().expect("taking a picture panicked"))
            .collect()
    });
    taken.sort_by_key(|&(i, _)| i);
    taken
        .chunks(PER_LAYER)
        .map(|chunk| {
            Image::from_fn(SIZE, SIZE, |x, y| {
                let i = (y / TILE * ACROSS + x / TILE) as usize;
                chunk
                    .get(i)
                    .map_or([EDGE[0], EDGE[1], EDGE[2], 0], |(_, t)| {
                        t.get(x % TILE, y % TILE)
                    })
            })
        })
        .collect()
}

/// Every picture in one, named in the order of [`pictured`], on the dark of
/// a cell, `columns` across: to look them all over at once. What glows is
/// laid over in brass.
pub fn contact_sheet(columns: u32, only: Option<&str>) -> (Image, Vec<&'static str>) {
    let textures = crate::textures::all();
    let models: Vec<Model> = pictured()
        .iter()
        .copied()
        .filter(|m| only.is_none_or(|part| m.name().contains(part)))
        .collect();
    let size = 160;
    let pictures: Vec<(Image, Option<Image>)> = models
        .iter()
        .map(|&m| {
            let glow = m.accent().map(|_| take(m, true, &textures, size));
            (take(m, false, &textures, size), glow)
        })
        .collect();
    let rows = (models.len() as u32).div_ceil(columns).max(1);
    let sheet = Image::from_fn(columns * size, rows * size, |x, y| {
        let i = (y / size * columns + x / size) as usize;
        let edge = x % size == 0 || y % size == 0;
        let mut c = if edge { [60, 48, 36] } else { [24, 20, 16] };
        let mut over = |p: [u8; 4], tint: [f32; 3]| {
            let a = f32::from(p[3]) / 255.0;
            for k in 0..3 {
                let lit = f32::from(p[k]) * tint[k];
                c[k] = (f32::from(c[k]) * (1.0 - a) + lit * a) as u8;
            }
        };
        if let Some((body, glow)) = pictures.get(i) {
            over(body.get(x % size, y % size), [1.0; 3]);
            if let Some(glow) = glow {
                over(glow.get(x % size, y % size), [0.9, 0.6, 0.25]);
            }
        }
        [c[0], c[1], c[2], 255]
    });
    (sheet, models.iter().map(|m| m.name()).collect())
}

/// Draws the picture of `model` over the square of `size` pixels at (`x`,
/// `y`), what glows on it in `accent`. A model without a picture draws
/// nothing.
pub fn draw(ui: &mut Ui, model: Model, x: f32, y: f32, size: f32, accent: Color, style: Style) {
    let Some((body, glow)) = places()[model.index()] else {
        return;
    };
    let at = |i: usize| {
        let (col, row) = (
            (i % PER_LAYER) as u32 % ACROSS,
            (i % PER_LAYER) as u32 / ACROSS,
        );
        let step = 1.0 / ACROSS as f32;
        let (u, v) = (col as f32 * step, row as f32 * step);
        (
            layer::COUNT + (i / PER_LAYER) as u32,
            [u, v, u + step, v + step],
        )
    };
    let rect = [x, y, size, size];
    let (layer, uv) = at(body);
    match style {
        Style::Full => {
            ui.picture(rect, layer, uv, Color::WHITE);
            if let Some(glow) = glow {
                let (layer, uv) = at(glow);
                let own = model.accent().is_some_and(|(m, _)| m.accent_is_its_own());
                ui.picture(rect, layer, uv, if own { Color::WHITE } else { accent });
            }
        }
        Style::Mono(color) => ui.picture_shade(rect, layer, uv, color),
    }
}

/// The picture of `model`, or of what glows on it, `size` pixels square.
fn take(model: Model, glow: bool, textures: &[Image], size: u32) -> Image {
    let body = models::build(model);
    let accent = model.accent().map(|(part, at)| (models::build(part), at));
    let turn = eye(model.view());
    // Framed on the thing and its glow together either way, so that the two
    // lie together and a flame that stands over a candle is not cut off.
    let frame = Frame::round(
        std::iter::once((&body, Vec3::ZERO)).chain(accent.as_ref().map(|(m, at)| (m, *at))),
        turn,
        model.view().from,
        size,
    );
    let mut plate = Plate::new(size);
    if glow {
        let (mesh, at) = accent.expect("only asked of what glows");
        // What stands before it hides it, and is not drawn.
        plate.mesh(&body, Vec3::ZERO, turn, &frame, |_, _, _| None);
        let own = model.accent().is_some_and(|(m, _)| m.accent_is_its_own());
        plate.mesh(&mesh, at, turn, &frame, |v, uv, n| {
            let c = sample(&textures[v.layer as usize], uv)?;
            let tint = Vec3::from(v.tint);
            // A rarity's colour is laid on white, lit a little by its facets.
            Some(if own {
                c * tint * 1.2
            } else {
                Vec3::splat(0.45 + 0.75 * n.dot(KEY_DIR.normalize()).max(0.0))
            })
        });
        return plate.develop(&frame, false);
    }
    plate.mesh(&body, Vec3::ZERO, turn, &frame, |v, uv, n| {
        lamplit(textures, v, uv, n)
    });
    plate.develop(&frame, true)
}

/// What a point on a thing looks like by the light a picture is taken by:
/// its finish at `uv` and its normal `n` in the picture's space. `None`
/// where the finish is cut out.
fn lamplit(textures: &[Image], v: &Vertex, uv: Vec2, n: Vec3) -> Option<Vec3> {
    let (c, alpha) = sample_with_alpha(&textures[v.layer as usize], uv)?;
    // Two-sided things (cloth) are lit on the side that is seen.
    let n = if n.z < 0.0 { -n } else { n };
    let key = n.dot(KEY_DIR.normalize()).max(0.0);
    let fill = n.dot(FILL_DIR.normalize()).max(0.0);
    // A soft sheen where the fire is met half way: enough to tell steel
    // from cloth, never a mirror.
    let half = (KEY_DIR.normalize() + Vec3::Z).normalize();
    let gloss = match v.layer {
        layer::STEEL | layer::IRON | layer::GEAR | layer::ARSENAL => 0.22,
        // What a thing is made of by its rarity says how much each texel
        // of it shines: nothing on a common piece, and on the best a good
        // deal more than plain steel, broad and soft as it is in the hand.
        made if layer::is_made(made) => {
            let shines = makes::shone((alpha * 255.0).round() as u8);
            let broad = n.dot(half).max(0.0).powi(6) * shines;
            let albedo = c * Vec3::from(v.tint);
            let hue = albedo / albedo.max_element().max(1e-3);
            let light = SHADE + KEY * key + FILL * fill;
            return Some(albedo * light + KEY * broad * 0.13 * Vec3::ONE.lerp(hue, 0.7));
        }
        _ => 0.05,
    };
    let sheen = n.dot(half).max(0.0).powi(18) * gloss;
    let light = SHADE + KEY * key + FILL * fill;
    Some(c * Vec3::from(v.tint) * light + KEY * sheen * 0.4)
}

/// The turn from a model's space to the picture's: +X right, +Y up, +Z
/// towards the eye.
fn eye(view: IconView) -> Mat3 {
    // From the front, at -Z looking to +Z: the model's +X is on the left.
    let front = Mat3::from_rotation_y(std::f32::consts::PI);
    Mat3::from_rotation_z(-view.roll.to_radians())
        * Mat3::from_rotation_x(view.pitch.to_radians())
        * front
        * Mat3::from_rotation_y(view.yaw.to_radians())
}

/// Where a thing falls on the picture: scaled to fill it, and centred.
struct Frame {
    scale: f32,
    centre: Vec2,
    middle: f32,
    /// For a thing cut short: which way up it runs on the picture, and how
    /// far along that it begins to be there and is there in full.
    fade: Option<(Vec2, f32, f32)>,
}

impl Frame {
    /// Round what stands above the height `from` of `meshes`, each moved to
    /// its own place.
    fn round<'a>(
        meshes: impl Iterator<Item = (&'a MeshData, Vec3)>,
        turn: Mat3,
        from: f32,
        size: u32,
    ) -> Frame {
        let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
        let mut top = f32::MIN;
        for (mesh, at) in meshes {
            for t in mesh.indices.as_chunks::<3>().0 {
                let p =
                    [t[0], t[1], t[2]].map(|i| at + Vec3::from(mesh.vertices[i as usize].position));
                for k in 0..3 {
                    let (a, b) = (p[k], p[(k + 1) % 3]);
                    top = top.max(a.y);
                    // Its corners, and where its sides cross the cut.
                    let cross = (a.y < from) != (b.y < from);
                    let at = [
                        (a.y >= from).then_some(a),
                        cross.then(|| a.lerp(b, (from - a.y) / (b.y - a.y))),
                    ];
                    for q in at.into_iter().flatten() {
                        let q = (turn * q).truncate();
                        (lo, hi) = (lo.min(q), hi.max(q));
                    }
                }
            }
        }
        let clear = size as f32 - 2.0 * MARGIN * size as f32 / TILE as f32;
        let span = (hi - lo).max_element().max(1e-5);
        let up = (turn * Vec3::Y).truncate();
        // Along the way up, a height of 1 covers the square of its length.
        let far = |y: f32| y * up.length_squared();
        let cut = from > f32::MIN;
        Frame {
            scale: clear / span * FINE as f32,
            centre: (lo + hi) / 2.0,
            middle: size as f32 / 2.0 * FINE as f32,
            fade: cut.then(|| (up, far(from), far(from + FADE * (top - from)))),
        }
    }

    /// How much of the thing is to be seen at the middle of the pixel
    /// (`x`, `y`) of the finished picture: all of it, but where one cut
    /// short fades away.
    fn there(&self, x: u32, y: u32) -> f32 {
        let Some((up, none, all)) = self.fade else {
            return 1.0;
        };
        let sample = |v: u32| (v as f32 + 0.5) * FINE as f32 - self.middle;
        let p = self.centre + Vec2::new(sample(x), -sample(y)) / self.scale;
        let t = ((p.dot(up) - none) / (all - none)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    fn place(&self, p: Vec3) -> Vec3 {
        Vec3::new(
            self.middle + (p.x - self.centre.x) * self.scale,
            self.middle - (p.y - self.centre.y) * self.scale,
            p.z,
        )
    }
}

/// A picture being taken: colour and depth at every sample.
struct Plate {
    size: usize,
    colour: Vec<Option<Vec3>>,
    depth: Vec<f32>,
}

impl Plate {
    fn new(size: u32) -> Plate {
        let n = size as usize * FINE;
        Plate {
            size: n,
            colour: vec![None; n * n],
            depth: vec![f32::MIN; n * n],
        }
    }

    /// Draws `mesh`, moved by `at`, with the colour `shade` gives for a
    /// vertex's finish, a place on the texture and a normal in the
    /// picture's space. Where it gives none, the sample is hidden if the
    /// texture is there and seen through if it is not.
    fn mesh(
        &mut self,
        mesh: &MeshData,
        at: Vec3,
        turn: Mat3,
        frame: &Frame,
        shade: impl Fn(&Vertex, Vec2, Vec3) -> Option<Vec3>,
    ) {
        for t in mesh.indices.chunks_exact(3) {
            let v = [t[0], t[1], t[2]].map(|i| &mesh.vertices[i as usize]);
            let p = v.map(|v| frame.place(turn * (Vec3::from(v.position) + at)));
            let n = v.map(|v| turn * Vec3::from(v.normal));
            let edge =
                |a: Vec3, b: Vec3, c: Vec2| (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
            let area = edge(p[0], p[1], p[2].truncate());
            // Faces turned away are not seen, as in the game.
            if area.abs() < 1e-6 || area > 0.0 {
                continue;
            }
            let lo = p[0].min(p[1]).min(p[2]).max(Vec3::ZERO);
            let hi = p[0].max(p[1]).max(p[2]);
            let last = self.size - 1;
            for y in lo.y as usize..=(hi.y as usize).min(last) {
                for x in lo.x as usize..=(hi.x as usize).min(last) {
                    let c = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                    let w = [
                        edge(p[1], p[2], c) / area,
                        edge(p[2], p[0], c) / area,
                        edge(p[0], p[1], c) / area,
                    ];
                    if w.iter().any(|&w| w < 0.0) {
                        continue;
                    }
                    let z = w[0] * p[0].z + w[1] * p[1].z + w[2] * p[2].z;
                    let i = y * self.size + x;
                    if z <= self.depth[i] {
                        continue;
                    }
                    let uv = (0..3).fold(Vec2::ZERO, |s, k| s + Vec2::from(v[k].uv) * w[k]);
                    let normal = (0..3)
                        .fold(Vec3::ZERO, |s, k| s + n[k] * w[k])
                        .normalize_or(Vec3::Z);
                    let mut lit = *v[0];
                    lit.tint = (0..3)
                        .fold(Vec3::ZERO, |s, k| s + Vec3::from(v[k].tint) * w[k])
                        .to_array();
                    self.depth[i] = z;
                    self.colour[i] = shade(&lit, uv, normal);
                }
            }
        }
    }

    /// The finished picture, its samples averaged, with a soft dark edge
    /// round the thing if `edged`, and faded where `frame` cuts it short.
    fn develop(&self, frame: &Frame, edged: bool) -> Image {
        let size = self.size / FINE;
        let cover: Vec<(Vec3, f32)> = (0..size * size)
            .map(|i| {
                let (x, y) = (i % size * FINE, i / size * FINE);
                let mut sum = Vec3::ZERO;
                let mut n = 0.0;
                for dy in 0..FINE {
                    for dx in 0..FINE {
                        if let Some(c) = self.colour[(y + dy) * self.size + x + dx] {
                            sum += c;
                            n += 1.0;
                        }
                    }
                }
                (sum / f32::max(n, 1.0), n / (FINE * FINE) as f32)
            })
            .collect();
        let near = |x: usize, y: usize| {
            // How much of the thing lies within a pixel and a half or so.
            let mut most = 0.0f32;
            for dy in -2i32..=2 {
                for dx in -2i32..=2 {
                    let (sx, sy) = (x as i32 + dx, y as i32 + dy);
                    let inside = |v: i32| (0..size as i32).contains(&v);
                    if inside(sx) && inside(sy) {
                        let far = ((dx * dx + dy * dy) as f32).sqrt();
                        let fall = (1.0 - far / 2.9).max(0.0);
                        most = most.max(cover[sy as usize * size + sx as usize].1 * fall);
                    }
                }
            }
            (1.5 * most).min(1.0)
        };
        Image::from_fn(size as u32, size as u32, |x, y| {
            let (c, a) = cover[y as usize * size + x as usize];
            let rim = if edged {
                near(x as usize, y as usize)
            } else {
                0.0
            };
            let edge = Vec3::from(EDGE.map(|v| linear(f32::from(v) / 255.0)));
            // The thing over its edge.
            let all = a + rim * (1.0 - a);
            let blend = if all > 0.0 {
                (c * a + edge * rim * (1.0 - a)) / all
            } else {
                edge
            };
            let [r, g, b] = blend.to_array().map(srgb8);
            // Clear pixels keep the edge's dark, so nothing pale bleeds in
            // when the picture is shrunk; what glows keeps its own white.
            if all <= 0.0 && !edged {
                return [255, 255, 255, 0];
            }
            [r, g, b, (all * frame.there(x, y) * 255.0).round() as u8]
        })
    }
}

/// The colour of `image` at `uv`, linear, smoothed between its pixels;
/// `None` where it is cut out.
fn sample(image: &Image, uv: Vec2) -> Option<Vec3> {
    sample_with_alpha(image, uv).map(|(c, _)| c)
}

/// [`sample`], with how opaque `image` is there, 0 to 1: on a layer made
/// by a rarity that is how much it shines ([`makes::shone`]).
fn sample_with_alpha(image: &Image, uv: Vec2) -> Option<(Vec3, f32)> {
    let (w, h) = (image.width as f32, image.height as f32);
    let (x, y) = (uv.x * w - 0.5, uv.y * h - 0.5);
    let (fx, fy) = (x - x.floor(), y - y.floor());
    let texel = |dx: f32, dy: f32| {
        let p = image.get(
            (x.floor() + dx).rem_euclid(w) as u32 % image.width,
            (y.floor() + dy).rem_euclid(h) as u32 % image.height,
        );
        let c = Vec3::new(
            linear(f32::from(p[0]) / 255.0),
            linear(f32::from(p[1]) / 255.0),
            linear(f32::from(p[2]) / 255.0),
        );
        (c, f32::from(p[3]) / 255.0)
    };
    let corners = [
        (texel(0.0, 0.0), (1.0 - fx) * (1.0 - fy)),
        (texel(1.0, 0.0), fx * (1.0 - fy)),
        (texel(0.0, 1.0), (1.0 - fx) * fy),
        (texel(1.0, 1.0), fx * fy),
    ];
    let mut colour = Vec3::ZERO;
    let mut alpha = 0.0;
    for ((c, a), w) in corners {
        colour += c * w;
        alpha += a * w;
    }
    (alpha >= 0.5).then_some((colour, alpha))
}

pub(crate) fn linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

pub(crate) fn srgb8(l: f32) -> u8 {
    // A soft shoulder: a lit edge pales, it does not burn out to white.
    let l = l.max(0.0);
    let l = if l > 0.6 {
        0.6 + 0.3 * (1.0 - (-(l - 0.6) / 0.3).exp())
    } else {
        l
    };
    let c = if l <= 0.003_130_8 {
        l * 12.92
    } else {
        1.055 * l.powf(1.0 / 2.4) - 0.055
    };
    (c * 255.0).round().clamp(0.0, 255.0) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_thing_has_a_picture_that_fills_its_square() {
        let textures = crate::textures::all();
        let layers = layers(&textures);
        assert_eq!(layers.len(), layer_count());
        for m in pictured() {
            let (body, _) = places()[m.index()].unwrap();
            let sheet = &layers[body / PER_LAYER];
            let i = (body % PER_LAYER) as u32;
            let (x0, y0) = (i % ACROSS * TILE, i / ACROSS * TILE);
            let (mut lo, mut hi, mut solid) = ((TILE, TILE), (0, 0), 0);
            for y in 0..TILE {
                for x in 0..TILE {
                    let a = sheet.get(x0 + x, y0 + y)[3];
                    let edge = x < 3 || y < 3 || x >= TILE - 3 || y >= TILE - 3;
                    assert!(!edge || a == 0, "{} runs off its picture", m.name());
                    if a > 200 {
                        solid += 1;
                        (lo, hi) = ((lo.0.min(x), lo.1.min(y)), (hi.0.max(x), hi.1.max(y)));
                    }
                }
            }
            assert!(solid > 300, "{} is hardly there: {solid}", m.name());
            let span = (hi.0 - lo.0).max(hi.1 - lo.1);
            assert!(span > TILE * 3 / 4, "{} is small: {span}", m.name());
        }
    }

    #[test]
    fn a_long_thing_shows_its_head_and_fades_out_below_it() {
        // A pole from the ground to 1 with a knob on it, cut at a half.
        let mut mesh = MeshData::default();
        let mut slab = |lo: Vec3, hi: Vec3| {
            models::push_box(&mut mesh, lo, hi, Vec3::ONE, layer::PLAIN);
        };
        slab(Vec3::new(-0.01, 0.0, -0.01), Vec3::new(0.01, 1.0, 0.01));
        slab(Vec3::new(-0.05, 0.9, -0.05), Vec3::new(0.05, 1.0, 0.05));
        let turn = eye(IconView::SLANT);
        let frame = Frame::round(std::iter::once((&mesh, Vec3::ZERO)), turn, 0.5, TILE);
        let whole = Frame::round(std::iter::once((&mesh, Vec3::ZERO)), turn, f32::MIN, TILE);
        assert!(frame.scale > 1.7 * whole.scale);
        let pixel = |y: f32| {
            let p = frame.place(turn * Vec3::Y * y) / FINE as f32;
            frame.there(p.x as u32, p.y as u32)
        };
        assert!(pixel(0.95) == 1.0 && pixel(0.7) == 1.0);
        let half = 0.5 + 0.5 * FADE / 2.0;
        assert!(pixel(half) > 0.2 && pixel(half) < 0.8);
        assert!(pixel(0.5) < 0.05 && pixel(0.4) == 0.0);
        // Seen whole, nothing fades.
        assert_eq!(whole.there(0, TILE - 1), 1.0);
    }

    #[test]
    fn there_is_room_for_the_layers() {
        // What every graphics card this runs on can hold in one array.
        let most = engine::MAX_TEXTURE_LAYERS as usize;
        assert!(layer::COUNT as usize + layer_count() <= most);
    }
}
