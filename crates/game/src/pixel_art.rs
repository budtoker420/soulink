//! Pictures written out row by row, a letter a pixel, and drawn as flat
//! rectangles (spec 4.8: no painted art). The item icons
//! ([`crate::inventory_icons`]) and the sigils ([`crate::sigils`]) are both
//! made this way, so a picture can be seen in the source that draws it.
//!
//! [`ink`] says which colour a letter is. Four letters have no colour of
//! their own and take what the caller gives ([`Inks`]): an item's accent
//! (its rarity) and a potion's liquid, each lit and in shade.

use engine::{Color, Ui};

/// The letter for an outline: the dark line round a shape and between its
/// parts. A silhouette leaves it out, so the parts still show.
pub const OUTLINE: u8 = b'o';
/// The letter for a hole: a dark pixel inside a shape (an eye socket, an
/// open mouth). A silhouette leaves it out too.
pub const HOLE: u8 = b'd';

/// The accent, lit and in shade.
const ACCENT: u8 = b'A';
const ACCENT_SHADE: u8 = b'a';
/// A liquid: its body, its shade, and its surface where the light catches.
const LIQUID: u8 = b'Q';
const LIQUID_SHADE: u8 = b'q';
const LIQUID_LIT: u8 = b'U';

/// How much of a colour is left in its shade.
const SHADE: f32 = 0.62;
/// How far a liquid's surface is lifted towards the light.
const LIT: f32 = 0.35;

/// The colour a letter stands for, as 8-bit sRGB; none for `.`, which is
/// nothing at all, and for the letters the caller colours. The palette is
/// the art direction's (2.3, 2.5): dull steel, worn wood and leather,
/// tarnished brass, old bone, blood, the cold blue of magic and a portal's
/// sea-green (`town_art::PORTAL_LIGHT`). A capital
/// is the lit colour and its small letter the same in shade.
pub fn ink(letter: u8) -> Option<[u8; 3]> {
    Some(match letter {
        b'S' => [156, 156, 148], // steel
        b's' => [100, 100, 96],
        b'i' => [62, 60, 58],  // iron
        b'W' => [116, 84, 54], // wood
        b'w' => [78, 57, 38],
        b'K' => [142, 108, 70], // hide
        b'L' => [108, 78, 54],  // leather
        b'l' => [72, 52, 38],
        b'G' => [172, 140, 80], // brass
        b'g' => [116, 90, 50],
        b'B' => [198, 186, 152], // bone
        b'b' => [138, 124, 92],
        b'R' => [154, 32, 26], // blood
        b'r' => [102, 24, 18],
        b'P' => [190, 98, 82],  // blood, lit: a tongue, a sheen
        b'M' => [68, 108, 172], // magic
        b'm' => [44, 64, 108],
        b'F' => [152, 178, 206], // frost
        b'T' => [110, 106, 96],  // stone
        b't' => [70, 68, 62],
        b'E' => [214, 124, 44], // ember
        b'e' => [164, 76, 40],
        b'Y' => [240, 204, 130], // the heart of a flame, brass in the light
        b'H' => [212, 210, 196], // a sheen, never pure white
        b'C' => [176, 184, 182], // glass
        b'c' => [112, 122, 124],
        b'V' => [124, 160, 80], // a sickly green
        b'v' => [76, 102, 52],
        b'N' => [150, 230, 208], // a portal's light: cold, pale sea-green
        b'n' => [86, 146, 130],
        OUTLINE | HOLE => [20, 17, 14],
        _ => return None,
    })
}

/// Whether `letter` is one the caller colours ([`Inks`]).
fn is_given(letter: u8) -> bool {
    matches!(
        letter,
        ACCENT | ACCENT_SHADE | LIQUID | LIQUID_SHADE | LIQUID_LIT
    )
}

/// Whether `letter` draws anything: a colour of the palette or one given.
pub fn is_letter(letter: u8) -> bool {
    ink(letter).is_some() || is_given(letter)
}

/// The colours a picture takes from the caller.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inks {
    /// Gems, glows and runes: an item's rarity.
    pub accent: Color,
    /// What is in a flask.
    pub liquid: Color,
}

impl Inks {
    /// For a picture that uses neither.
    pub const NONE: Inks = Inks {
        accent: Color::TRANSPARENT,
        liquid: Color::TRANSPARENT,
    };

    fn of(&self, letter: u8) -> Option<Color> {
        let scaled = |c: Color, by: f32| Color::rgba(c.r * by, c.g * by, c.b * by, c.a);
        let lit = |c: Color| {
            let up = |v: f32| v + (1.0 - v) * LIT;
            Color::rgba(up(c.r), up(c.g), up(c.b), c.a)
        };
        Some(match letter {
            ACCENT => self.accent,
            ACCENT_SHADE => scaled(self.accent, SHADE),
            LIQUID => self.liquid,
            LIQUID_SHADE => scaled(self.liquid, SHADE),
            LIQUID_LIT => lit(self.liquid),
            _ => {
                let [r, g, b] = ink(letter)?;
                Color::rgb8(r, g, b)
            }
        })
    }
}

/// How to colour a picture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Style {
    /// Its own colours.
    Full,
    /// One flat colour: a silhouette, for empty-slot glyphs and ghosts.
    Mono(Color),
}

/// One rectangle of a picture, in its own pixels: where it starts, how
/// wide and tall it is, and its letter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Block {
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
    pub letter: u8,
}

/// `art` as rectangles of one letter each: every run along a row, joined
/// to the same run on the rows under it, so a picture costs far fewer
/// rectangles than it has pixels.
pub fn blocks(art: &[&str]) -> Vec<Block> {
    let mut done: Vec<Block> = Vec::new();
    // The blocks still growing: those that reached the row above.
    let mut open: Vec<Block> = Vec::new();
    for (y, row) in art.iter().enumerate() {
        let row = row.as_bytes();
        let mut next: Vec<Block> = Vec::new();
        let mut x = 0;
        while x < row.len() {
            let letter = row[x];
            let start = x;
            while x < row.len() && row[x] == letter {
                x += 1;
            }
            if !is_letter(letter) {
                continue;
            }
            let w = x - start;
            let same = |b: &Block| b.x == start && b.w == w && b.letter == letter;
            match open.iter().position(same) {
                Some(i) => {
                    let mut b = open.swap_remove(i);
                    b.h += 1;
                    next.push(b);
                }
                None => next.push(Block {
                    x: start,
                    y,
                    w,
                    h: 1,
                    letter,
                }),
            }
        }
        done.append(&mut open);
        open = next;
    }
    done.append(&mut open);
    done
}

/// Draws `art` with its top-left at (`x`, `y`), `px` screen pixels to each
/// of its own; a whole number keeps the edges crisp.
pub fn draw(ui: &mut Ui, art: &[&str], x: f32, y: f32, px: f32, style: Style, inks: &Inks) {
    for b in blocks(art) {
        let color = match style {
            Style::Full => inks.of(b.letter),
            Style::Mono(_) if b.letter == HOLE || b.letter == OUTLINE => None,
            Style::Mono(c) => Some(c),
        };
        if let Some(color) = color {
            ui.rect(
                x + b.x as f32 * px,
                y + b.y as f32 * px,
                b.w as f32 * px,
                b.h as f32 * px,
                color,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ART: [&str; 4] = ["oSS.", "oSS.", "Add.", "..QU"];

    #[test]
    fn runs_join_down_the_rows_and_cover_every_pixel_once() {
        let blocks = blocks(&ART);
        let mut seen = [[0u8; 4]; 4];
        for b in &blocks {
            for (y, row) in seen.iter_mut().enumerate().skip(b.y).take(b.h) {
                for (x, times) in row.iter_mut().enumerate().skip(b.x).take(b.w) {
                    assert_eq!(ART[y].as_bytes()[x], b.letter);
                    *times += 1;
                }
            }
        }
        for (y, row) in ART.iter().enumerate() {
            for (x, &letter) in row.as_bytes().iter().enumerate() {
                assert_eq!(seen[y][x], u8::from(letter != b'.'), "({x}, {y})");
            }
        }
        // The outline and the steel are one block each over two rows.
        assert_eq!(blocks.len(), 6);
        assert!(
            blocks
                .iter()
                .any(|b| b.letter == b'S' && (b.w, b.h) == (2, 2))
        );
        assert!(
            blocks
                .iter()
                .any(|b| b.letter == OUTLINE && (b.w, b.h) == (1, 2))
        );
    }

    #[test]
    fn a_silhouette_leaves_out_outlines_and_holes() {
        let inks = Inks {
            accent: Color::WHITE,
            liquid: Color::WHITE,
        };
        let quads = |style| {
            let mut ui = Ui::new(16, 16);
            draw(&mut ui, &ART, 0.0, 0.0, 2.0, style, &inks);
            ui.quad_count()
        };
        assert_eq!(quads(Style::Full), 6);
        assert_eq!(quads(Style::Mono(Color::WHITE)), 4);
    }

    #[test]
    fn the_given_inks_are_lit_and_shaded_from_what_is_given() {
        let inks = Inks {
            accent: Color::rgb(0.5, 1.0, 0.0),
            liquid: Color::rgb(0.2, 0.4, 0.6),
        };
        assert_eq!(inks.of(ACCENT), Some(inks.accent));
        let shade = inks.of(ACCENT_SHADE).unwrap();
        assert!(shade.g < inks.accent.g && shade.r < inks.accent.r && shade.a == 1.0);
        let lit = inks.of(LIQUID_LIT).unwrap();
        assert!(lit.r > inks.liquid.r && lit.b > inks.liquid.b && lit.b <= 1.0);
        assert!(inks.of(LIQUID_SHADE).unwrap().b < inks.liquid.b);
        assert_eq!(inks.of(b'.'), None);
        assert_eq!(inks.of(b'S'), Some(Color::rgb8(156, 156, 148)));
        for letter in [ACCENT, ACCENT_SHADE, LIQUID, LIQUID_SHADE, LIQUID_LIT] {
            assert!(is_letter(letter) && ink(letter).is_none());
        }
        assert!(!is_letter(b'.') && !is_letter(b'z'));
    }
}
