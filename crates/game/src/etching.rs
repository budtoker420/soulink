//! The screens' marks: the sigils of perks and traits, the class emblems,
//! the signs on the info tiles and those of the two rests. Each is carved at
//! startup from its pieces ([`crate::sigils`], [`crate::relief`]) and kept as
//! a picture in the texture layers after the doll's.

use std::sync::OnceLock;

use engine::{Color, Image, Ui};

use crate::{
    inventory_icons::Icon,
    items::Class,
    pixel_art::Style,
    relief::{self, Piece},
    rest,
    sigils::{self, Sigil, signs},
    textures::SIZE,
    trim,
};

/// Pixels across one mark, and how many go across a layer.
const TILE: u32 = 128;
const ACROSS: u32 = SIZE / TILE;
const PER_LAYER: u32 = ACROSS * ACROSS;
/// Pixels left clear round a mark.
const MARGIN: f32 = 7.0;

/// Something carved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    Sigil(Sigil),
    Emblem(Class),
    Sign(Icon),
    Rest(rest::Kind),
}

fn all() -> &'static [Mark] {
    static ALL: OnceLock<Vec<Mark>> = OnceLock::new();
    ALL.get_or_init(|| {
        let sigils = Sigil::ALL.iter().map(|&s| Mark::Sigil(s));
        let emblems = Class::ALL.iter().map(|&c| Mark::Emblem(c));
        let signs = [Icon::Star, Icon::Heart, Icon::Drop, Icon::Coins].map(Mark::Sign);
        let rests = rest::Kind::ALL.map(Mark::Rest);
        sigils.chain(emblems).chain(signs).chain(rests).collect()
    })
}

fn pieces(mark: Mark) -> Vec<Piece> {
    match mark {
        Mark::Sigil(s) => s.pieces(),
        Mark::Emblem(c) => sigils::emblem(c),
        Mark::Sign(i) => i.pieces().expect("only signs that are drawn are listed"),
        Mark::Rest(rest::Kind::Short) => signs::low_fire(),
        Mark::Rest(rest::Kind::Long) => signs::night(),
    }
}

fn picture(mark: Mark) -> Image {
    relief::carve(&pieces(mark), TILE, MARGIN)
}

/// How many texture layers the marks fill.
#[cfg(test)]
pub fn layer_count() -> u32 {
    (all().len() as u32).div_ceil(PER_LAYER)
}

/// Every mark carved, as whole layers.
pub fn layers() -> Vec<Image> {
    let tiles: Vec<Image> = std::thread::scope(|scope| {
        let hands: Vec<_> = all()
            .iter()
            .map(|&mark| scope.spawn(move || picture(mark)))
            .collect();
        hands
            .into_iter()
            .map(|h| h.join().expect("carving a mark panicked"))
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

/// Draws `mark` with its top-left at (`x`, `y`) and `size`
/// pixels square, its colours multiplied by `tint`; or, in one colour, its
/// shape.
pub fn draw(ui: &mut Ui, mark: Mark, x: f32, y: f32, size: f32, tint: Color, style: Style) {
    let i = all()
        .iter()
        .position(|&m| m == mark)
        .expect("every mark there is is carved") as u32;
    let layer = trim::mark_layer() + i / PER_LAYER;
    let step = 1.0 / ACROSS as f32;
    let cell = i % PER_LAYER;
    let (u, v) = ((cell % ACROSS) as f32 * step, (cell / ACROSS) as f32 * step);
    // The clear margin goes round it.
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
    fn every_mark_fills_its_square_is_clear_at_the_edges_and_is_its_own() {
        let pictures: Vec<Image> = std::thread::scope(|scope| {
            let carve = |&mark: &Mark| {
                scope.spawn(move || {
                    let picture = picture(mark);
                    let solid = picture.pixels.iter().filter(|p| p[3] > 200).count();
                    let share = solid as f32 / picture.pixels.len() as f32;
                    assert!(share > 0.12, "{mark:?} is too faint to read: {share}");
                    // Or its neighbours would show in it.
                    for i in 0..TILE {
                        for (x, y) in [(i, 0), (0, i), (i, TILE - 1), (TILE - 1, i)] {
                            assert_eq!(picture.get(x, y)[3], 0, "{mark:?} at {x}, {y}");
                        }
                    }
                    picture
                })
            };
            let hands: Vec<_> = all().iter().map(carve).collect();
            hands.into_iter().map(|h| h.join().unwrap()).collect()
        });
        for (i, a) in pictures.iter().enumerate() {
            for (j, b) in pictures.iter().enumerate().skip(i + 1) {
                assert!(a != b, "{:?} and {:?} are alike", all()[i], all()[j]);
            }
        }
    }
}
