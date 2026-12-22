//! The screens' marks, engraved: the sigils of perks and traits, the class
//! emblems and the signs on the info tiles. Each is written out in its
//! source as a small grid of colours ([`crate::pixel_art`],
//! [`crate::inventory_icons::Stroke`]); here the grid is read as shapes,
//! their stairs rounded into curves, raised a little and lit from the upper
//! left by the light the pictures of things are taken by, and kept as a
//! picture in the texture layers after the figure's.

use std::sync::OnceLock;

use engine::{Color, Image, Ui};

use crate::{
    inventory_icons::{self as icons, Icon},
    items::Class,
    pixel_art::Style,
    sigils::Sigil,
    textures::SIZE,
    trim,
};

/// Pixels across one mark, and how many go across a layer.
const TILE: u32 = 128;
const ACROSS: u32 = SIZE / TILE;
const PER_LAYER: u32 = ACROSS * ACROSS;
/// Pixels left clear round a mark.
const MARGIN: f32 = 7.0;
/// How far a cell's colour reaches, in cells: enough to turn a stair into a
/// slope, not so much that a line a cell wide is lost.
const REACH: f32 = 0.52;

/// Something engraved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    Sigil(Sigil),
    Emblem(Class),
    Sign(Icon),
}

/// A mark's grid: so many cells each way, each a colour or nothing.
pub struct Cells {
    pub across: usize,
    pub cells: Vec<Option<[u8; 3]>>,
}

impl Cells {
    fn get(&self, x: i32, y: i32) -> Option<[u8; 3]> {
        let n = self.across as i32;
        if (0..n).contains(&x) && (0..n).contains(&y) {
            self.cells[(y * n + x) as usize]
        } else {
            None
        }
    }
}

fn all() -> &'static [Mark] {
    static ALL: OnceLock<Vec<Mark>> = OnceLock::new();
    ALL.get_or_init(|| {
        let sigils = Sigil::ALL.iter().map(|&s| Mark::Sigil(s));
        let emblems = Class::ALL.iter().map(|&c| Mark::Emblem(c));
        let signs = [Icon::Star, Icon::Heart, Icon::Drop, Icon::Coins].map(Mark::Sign);
        sigils.chain(emblems).chain(signs).collect()
    })
}

fn cells(mark: Mark) -> Cells {
    match mark {
        Mark::Sigil(s) => s.cells(),
        Mark::Emblem(c) => icons::emblem_cells(c),
        Mark::Sign(i) => i.cells().expect("only signs with a grid are listed"),
    }
}

/// How many texture layers the marks fill.
#[cfg(test)]
pub fn layer_count() -> u32 {
    (all().len() as u32).div_ceil(PER_LAYER)
}

/// Every mark engraved, as whole layers.
pub fn layers() -> Vec<Image> {
    let tiles: Vec<Image> = std::thread::scope(|scope| {
        let hands: Vec<_> = all()
            .iter()
            .map(|&mark| scope.spawn(move || engrave(&cells(mark))))
            .collect();
        hands
            .into_iter()
            .map(|h| h.join().expect("engraving a mark panicked"))
            .collect()
    });
    tiles
        .chunks(PER_LAYER as usize)
        .map(|chunk| {
            Image::from_fn(SIZE, SIZE, |x, y| {
                let i = (y / TILE * ACROSS + x / TILE) as usize;
                chunk.get(i).map_or([0; 4], |t| t.get(x % TILE, y % TILE))
            })
        })
        .collect()
}

/// What the shapes are at a point of the grid, in cells: the colour that
/// weighs most there, and how much of what is round it is anything at all.
fn read(grid: &Cells, x: f32, y: f32) -> (Option<[u8; 3]>, f32) {
    let (cx, cy) = (x.floor() as i32, y.floor() as i32);
    let mut found: [(Option<[u8; 3]>, f32); 25] = [(None, 0.0); 25];
    let mut kinds = 0;
    let (mut solid, mut total) = (0.0, 0.0);
    for gy in cy - 2..=cy + 2 {
        for gx in cx - 2..=cx + 2 {
            let (dx, dy) = (gx as f32 + 0.5 - x, gy as f32 + 0.5 - y);
            let w = (-(dx * dx + dy * dy) / (2.0 * REACH * REACH)).exp();
            let c = grid.get(gx, gy);
            total += w;
            if c.is_some() {
                solid += w;
            }
            match found[..kinds].iter_mut().find(|f| f.0 == c) {
                Some(f) => f.1 += w,
                None => {
                    found[kinds] = (c, w);
                    kinds += 1;
                }
            }
        }
    }
    let solid = solid / total;
    // First whether there is anything, then which: so that two colours side
    // by side do not both lose to the gap beside them.
    let best = found[..kinds]
        .iter()
        .filter(|f| f.0.is_some())
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .and_then(|f| f.0);
    (if solid >= 0.5 { best } else { None }, solid)
}

fn engrave(grid: &Cells) -> Image {
    const TAPS: u32 = 3;
    let scale = grid.across as f32 / (TILE as f32 - 2.0 * MARGIN);
    let to_grid = |v: f32| (v - MARGIN) * scale;
    Image::from_fn(TILE, TILE, |px, py| {
        let (mut sum, mut n) = ([0.0f32; 3], 0.0f32);
        for i in 0..TAPS * TAPS {
            let tap = |t: u32| (t as f32 + 0.5) / TAPS as f32;
            let x = to_grid(px as f32 + tap(i % TAPS));
            let y = to_grid(py as f32 + tap(i / TAPS));
            if let (Some(c), _) = read(grid, x, y) {
                for (s, v) in sum.iter_mut().zip(c) {
                    *s += f32::from(v) / 255.0;
                }
                n += 1.0;
            }
        }
        let middle = (to_grid(px as f32 + 0.5), to_grid(py as f32 + 0.5));
        let solid = |dx: f32, dy: f32| read(grid, middle.0 + dx, middle.1 + dy).1;
        // Which way it slopes away: up and to the left takes the light.
        let slope =
            (solid(0.3, 0.0) - solid(-0.3, 0.0)) * 0.6 + (solid(0.0, 0.3) - solid(0.0, -0.3)) * 0.8;
        let here = solid(0.0, 0.0);
        // A dark line close round it, to part it from what is behind.
        let line = ((here - 0.12) / 0.3).clamp(0.0, 1.0) * 0.75;
        let cover = n / (TAPS * TAPS) as f32;
        let all = cover + line * (1.0 - cover);
        if all <= 0.0 {
            return [14, 11, 8, 0];
        }
        let fall = 1.06 - 0.16 * (py as f32 / TILE as f32);
        let lit = fall * (1.0 + 0.75 * slope);
        let mut out = [0u8; 4];
        for i in 0..3 {
            let dark = [0.055, 0.043, 0.031][i];
            let own = if n > 0.0 { sum[i] / n * lit } else { 0.0 };
            let c = (own * cover + dark * line * (1.0 - cover)) / all;
            out[i] = (c.clamp(0.0, 1.0) * 255.0).round() as u8;
        }
        out[3] = (all.min(1.0) * 255.0).round() as u8;
        out
    })
}

/// Draws `mark` with its grid's top-left at (`x`, `y`) and its grid `size`
/// pixels square, its colours multiplied by `tint`; or, in one colour, its
/// shape.
pub fn draw(ui: &mut Ui, mark: Mark, x: f32, y: f32, size: f32, tint: Color, style: Style) {
    let i = all()
        .iter()
        .position(|&m| m == mark)
        .expect("every mark there is is engraved") as u32;
    let layer = trim::mark_layer() + i / PER_LAYER;
    let step = 1.0 / ACROSS as f32;
    let cell = i % PER_LAYER;
    let (u, v) = ((cell % ACROSS) as f32 * step, (cell / ACROSS) as f32 * step);
    // The clear margin goes round the grid.
    let out = size * MARGIN / (TILE as f32 - 2.0 * MARGIN);
    let rect = [x - out, y - out, size + 2.0 * out, size + 2.0 * out];
    let uv = [u, v, u + step, v + step];
    match style {
        Style::Full => ui.picture(rect, layer, uv, tint),
        Style::Mono(color) => ui.picture_shade(rect, layer, uv, color),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_marks_shapes_keep_their_place_and_lose_their_stairs() {
        for &mark in all() {
            let grid = cells(mark);
            let picture = engrave(&grid);
            let scale = (TILE as f32 - 2.0 * MARGIN) / grid.across as f32;
            let at = |c: usize| (MARGIN + (c as f32 + 0.5) * scale) as u32;
            let (mut kept, mut solid) = (0, 0);
            for y in 0..grid.across {
                for x in 0..grid.across {
                    if grid.get(x as i32, y as i32).is_some() {
                        solid += 1;
                        kept += u32::from(picture.get(at(x), at(y))[3] > 128);
                    }
                }
            }
            assert!(solid > 0, "{mark:?} is empty");
            assert!(
                kept as f32 >= 0.93 * solid as f32,
                "{mark:?} kept {kept} of {solid} cells"
            );
            // Clear at its edges, so its neighbours do not show in it.
            for i in 0..TILE {
                assert_eq!(picture.get(i, 0)[3], 0, "{mark:?}");
                assert_eq!(picture.get(0, i)[3], 0, "{mark:?}");
            }
        }
    }
}
