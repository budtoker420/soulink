//! The built-in bitmap font: chunky 5x9 pixel glyphs for printable ASCII,
//! drawn in source so no font file is needed.
//!
//! Each glyph is 5 pixels wide and 9 tall. Capitals and digits use rows 0..=6
//! (the baseline sits under row 6); lowercase bodies use rows 2..=6 and
//! descenders reach rows 7..=8. Characters advance 6 pixels and lines 11.
//!
//! At its own size (scale 1) a glyph is those pixels. Larger than that,
//! blown up, they would be blocks; so from scale 2 the same picture is read
//! as pen strokes from pixel to pixel ([`written`]), its corners rounded
//! and its ends a little flared, and written out afresh at the size asked
//! for. Every measure stays the same.

/// Width of a glyph in font pixels.
pub const GLYPH_WIDTH: u32 = 5;
/// Height of a glyph cell in font pixels, descenders included.
pub const GLYPH_HEIGHT: u32 = 9;
/// Horizontal distance from one character to the next, in font pixels.
pub const ADVANCE: u32 = GLYPH_WIDTH + 1;
/// Vertical distance from one line to the next, in font pixels.
pub const LINE_HEIGHT: u32 = GLYPH_HEIGHT + 2;

/// Lowest and highest character with a glyph of its own.
pub const FIRST_CHAR: char = ' ';
pub const LAST_CHAR: char = '~';

/// Number of glyphs in the atlas: printable ASCII plus the placeholder box.
pub(crate) const GLYPH_COUNT: usize = 96;
/// Atlas slot of the box drawn for characters the font does not have.
pub(crate) const PLACEHOLDER: usize = GLYPH_COUNT - 1;

/// Atlas layout: glyphs sit in cells this much larger than the glyph each way,
/// so the blank margin stops a neighbour bleeding in, even to a pixel of text
/// shrunk to a quarter, which reaches this far past its glyph.
const MARGIN: u32 = 4;
pub(crate) const ATLAS_COLUMNS: u32 = 16;
const ATLAS_ROWS: u32 = (GLYPH_COUNT as u32).div_ceil(ATLAS_COLUMNS);
/// The largest scale the atlas has written glyphs for. Anything bigger is
/// drawn as the pixels blown up.
pub(crate) const WRITTEN_MAX: u32 = 9;
/// Wide enough for a row of the largest, and tall enough for every scale's
/// glyphs, one scale under another from 1 up.
pub(crate) const ATLAS_WIDTH: u32 = ATLAS_COLUMNS * cell(WRITTEN_MAX).0;
pub(crate) const ATLAS_HEIGHT: u32 = band_top(WRITTEN_MAX + 1);

/// The size of a cell of the atlas at `scale`: the glyph and a margin.
const fn cell(scale: u32) -> (u32, u32) {
    (GLYPH_WIDTH * scale + MARGIN, GLYPH_HEIGHT * scale + MARGIN)
}

/// The atlas row where the glyphs of `scale` begin.
const fn band_top(scale: u32) -> u32 {
    let (mut top, mut s) = (0, 1);
    while s < scale {
        top += ATLAS_ROWS * cell(s).1;
        s += 1;
    }
    top
}

type Glyph = (char, [&'static str; GLYPH_HEIGHT as usize]);

/// Glyph pictures, `#` lit and `.` blank, in ASCII order from space to `~`.
#[rustfmt::skip]
const GLYPHS: [Glyph; GLYPH_COUNT - 1] = [
    (' ', [".....", ".....", ".....", ".....", ".....", ".....", ".....", ".....", "....."]),
    ('!', [
        "..#..",
        "..#..",
        "..#..",
        "..#..",
        "..#..",
        ".....",
        "..#..",
        ".....",
        ".....",
    ]),
    ('"', [
        ".#.#.",
        ".#.#.",
        ".#.#.",
        ".....",
        ".....",
        ".....",
        ".....",
        ".....",
        ".....",
    ]),
    ('#', [
        ".#.#.",
        ".#.#.",
        "#####",
        ".#.#.",
        "#####",
        ".#.#.",
        ".#.#.",
        ".....",
        ".....",
    ]),
    ('$', [
        "..#..",
        ".####",
        "#.#..",
        ".###.",
        "..#.#",
        "####.",
        "..#..",
        ".....",
        ".....",
    ]),
    ('%', [
        "##...",
        "##..#",
        "...#.",
        "..#..",
        ".#...",
        "#..##",
        "...##",
        ".....",
        ".....",
    ]),
    ('&', [
        ".##..",
        "#..#.",
        "#.#..",
        ".#...",
        "#.#.#",
        "#..#.",
        ".##.#",
        ".....",
        ".....",
    ]),
    ('\'', [
        "..#..",
        "..#..",
        "..#..",
        ".....",
        ".....",
        ".....",
        ".....",
        ".....",
        ".....",
    ]),
    ('(', [
        "...#.",
        "..#..",
        ".#...",
        ".#...",
        ".#...",
        "..#..",
        "...#.",
        ".....",
        ".....",
    ]),
    (')', [
        ".#...",
        "..#..",
        "...#.",
        "...#.",
        "...#.",
        "..#..",
        ".#...",
        ".....",
        ".....",
    ]),
    ('*', [
        ".....",
        "..#..",
        "#.#.#",
        ".###.",
        "#.#.#",
        "..#..",
        ".....",
        ".....",
        ".....",
    ]),
    ('+', [
        ".....",
        "..#..",
        "..#..",
        "#####",
        "..#..",
        "..#..",
        ".....",
        ".....",
        ".....",
    ]),
    (',', [
        ".....",
        ".....",
        ".....",
        ".....",
        ".....",
        ".....",
        "..#..",
        "..#..",
        ".#...",
    ]),
    ('-', [
        ".....",
        ".....",
        ".....",
        ".###.",
        ".....",
        ".....",
        ".....",
        ".....",
        ".....",
    ]),
    ('.', [
        ".....",
        ".....",
        ".....",
        ".....",
        ".....",
        ".....",
        "..#..",
        ".....",
        ".....",
    ]),
    ('/', [
        "....#",
        "....#",
        "...#.",
        "..#..",
        ".#...",
        "#....",
        "#....",
        ".....",
        ".....",
    ]),
    ('0', [
        ".###.",
        "#...#",
        "#..##",
        "#.#.#",
        "##..#",
        "#...#",
        ".###.",
        ".....",
        ".....",
    ]),
    ('1', [
        "..#..",
        ".##..",
        "#.#..",
        "..#..",
        "..#..",
        "..#..",
        "#####",
        ".....",
        ".....",
    ]),
    ('2', [
        ".###.",
        "#...#",
        "....#",
        "...#.",
        "..#..",
        ".#...",
        "#####",
        ".....",
        ".....",
    ]),
    ('3', [
        "#####",
        "...#.",
        "..#..",
        "...#.",
        "....#",
        "#...#",
        ".###.",
        ".....",
        ".....",
    ]),
    ('4', [
        "...#.",
        "..##.",
        ".#.#.",
        "#..#.",
        "#####",
        "...#.",
        "...#.",
        ".....",
        ".....",
    ]),
    ('5', [
        "#####",
        "#....",
        "####.",
        "....#",
        "....#",
        "#...#",
        ".###.",
        ".....",
        ".....",
    ]),
    ('6', [
        "..##.",
        ".#...",
        "#....",
        "####.",
        "#...#",
        "#...#",
        ".###.",
        ".....",
        ".....",
    ]),
    ('7', [
        "#####",
        "....#",
        "...#.",
        "..#..",
        ".#...",
        ".#...",
        ".#...",
        ".....",
        ".....",
    ]),
    ('8', [
        ".###.",
        "#...#",
        "#...#",
        ".###.",
        "#...#",
        "#...#",
        ".###.",
        ".....",
        ".....",
    ]),
    ('9', [
        ".###.",
        "#...#",
        "#...#",
        ".####",
        "....#",
        "...#.",
        ".##..",
        ".....",
        ".....",
    ]),
    (':', [
        ".....",
        ".....",
        "..#..",
        ".....",
        ".....",
        ".....",
        "..#..",
        ".....",
        ".....",
    ]),
    (';', [
        ".....",
        ".....",
        "..#..",
        ".....",
        ".....",
        ".....",
        "..#..",
        "..#..",
        ".#...",
    ]),
    ('<', [
        ".....",
        "....#",
        "..##.",
        "##...",
        "..##.",
        "....#",
        ".....",
        ".....",
        ".....",
    ]),
    ('=', [
        ".....",
        ".....",
        "#####",
        ".....",
        "#####",
        ".....",
        ".....",
        ".....",
        ".....",
    ]),
    ('>', [
        ".....",
        "#....",
        ".##..",
        "...##",
        ".##..",
        "#....",
        ".....",
        ".....",
        ".....",
    ]),
    ('?', [
        ".###.",
        "#...#",
        "....#",
        "...#.",
        "..#..",
        ".....",
        "..#..",
        ".....",
        ".....",
    ]),
    ('@', [
        ".###.",
        "#...#",
        "#.###",
        "#.#.#",
        "#.###",
        "#....",
        ".###.",
        ".....",
        ".....",
    ]),
    ('A', [
        ".###.",
        "#...#",
        "#...#",
        "#####",
        "#...#",
        "#...#",
        "#...#",
        ".....",
        ".....",
    ]),
    ('B', [
        "####.",
        "#...#",
        "#...#",
        "####.",
        "#...#",
        "#...#",
        "####.",
        ".....",
        ".....",
    ]),
    ('C', [
        ".###.",
        "#...#",
        "#....",
        "#....",
        "#....",
        "#...#",
        ".###.",
        ".....",
        ".....",
    ]),
    ('D', [
        "####.",
        "#...#",
        "#...#",
        "#...#",
        "#...#",
        "#...#",
        "####.",
        ".....",
        ".....",
    ]),
    ('E', [
        "#####",
        "#....",
        "#....",
        "####.",
        "#....",
        "#....",
        "#####",
        ".....",
        ".....",
    ]),
    ('F', [
        "#####",
        "#....",
        "#....",
        "####.",
        "#....",
        "#....",
        "#....",
        ".....",
        ".....",
    ]),
    ('G', [
        ".###.",
        "#...#",
        "#....",
        "#.###",
        "#...#",
        "#...#",
        ".####",
        ".....",
        ".....",
    ]),
    ('H', [
        "#...#",
        "#...#",
        "#...#",
        "#####",
        "#...#",
        "#...#",
        "#...#",
        ".....",
        ".....",
    ]),
    ('I', [
        ".###.",
        "..#..",
        "..#..",
        "..#..",
        "..#..",
        "..#..",
        ".###.",
        ".....",
        ".....",
    ]),
    ('J', [
        "..###",
        "...#.",
        "...#.",
        "...#.",
        "...#.",
        "#..#.",
        ".##..",
        ".....",
        ".....",
    ]),
    ('K', [
        "#...#",
        "#..#.",
        "#.#..",
        "##...",
        "#.#..",
        "#..#.",
        "#...#",
        ".....",
        ".....",
    ]),
    ('L', [
        "#....",
        "#....",
        "#....",
        "#....",
        "#....",
        "#....",
        "#####",
        ".....",
        ".....",
    ]),
    ('M', [
        "#...#",
        "##.##",
        "#.#.#",
        "#.#.#",
        "#...#",
        "#...#",
        "#...#",
        ".....",
        ".....",
    ]),
    ('N', [
        "#...#",
        "#...#",
        "##..#",
        "#.#.#",
        "#..##",
        "#...#",
        "#...#",
        ".....",
        ".....",
    ]),
    ('O', [
        ".###.",
        "#...#",
        "#...#",
        "#...#",
        "#...#",
        "#...#",
        ".###.",
        ".....",
        ".....",
    ]),
    ('P', [
        "####.",
        "#...#",
        "#...#",
        "####.",
        "#....",
        "#....",
        "#....",
        ".....",
        ".....",
    ]),
    ('Q', [
        ".###.",
        "#...#",
        "#...#",
        "#...#",
        "#.#.#",
        "#..#.",
        ".##.#",
        ".....",
        ".....",
    ]),
    ('R', [
        "####.",
        "#...#",
        "#...#",
        "####.",
        "#.#..",
        "#..#.",
        "#...#",
        ".....",
        ".....",
    ]),
    ('S', [
        ".####",
        "#....",
        "#....",
        ".###.",
        "....#",
        "....#",
        "####.",
        ".....",
        ".....",
    ]),
    ('T', [
        "#####",
        "..#..",
        "..#..",
        "..#..",
        "..#..",
        "..#..",
        "..#..",
        ".....",
        ".....",
    ]),
    ('U', [
        "#...#",
        "#...#",
        "#...#",
        "#...#",
        "#...#",
        "#...#",
        ".###.",
        ".....",
        ".....",
    ]),
    ('V', [
        "#...#",
        "#...#",
        "#...#",
        "#...#",
        "#...#",
        ".#.#.",
        "..#..",
        ".....",
        ".....",
    ]),
    ('W', [
        "#...#",
        "#...#",
        "#...#",
        "#.#.#",
        "#.#.#",
        "#.#.#",
        ".#.#.",
        ".....",
        ".....",
    ]),
    ('X', [
        "#...#",
        "#...#",
        ".#.#.",
        "..#..",
        ".#.#.",
        "#...#",
        "#...#",
        ".....",
        ".....",
    ]),
    ('Y', [
        "#...#",
        "#...#",
        ".#.#.",
        "..#..",
        "..#..",
        "..#..",
        "..#..",
        ".....",
        ".....",
    ]),
    ('Z', [
        "#####",
        "....#",
        "...#.",
        "..#..",
        ".#...",
        "#....",
        "#####",
        ".....",
        ".....",
    ]),
    ('[', [
        ".###.",
        ".#...",
        ".#...",
        ".#...",
        ".#...",
        ".#...",
        ".###.",
        ".....",
        ".....",
    ]),
    ('\\', [
        "#....",
        "#....",
        ".#...",
        "..#..",
        "...#.",
        "....#",
        "....#",
        ".....",
        ".....",
    ]),
    (']', [
        ".###.",
        "...#.",
        "...#.",
        "...#.",
        "...#.",
        "...#.",
        ".###.",
        ".....",
        ".....",
    ]),
    ('^', [
        "..#..",
        ".#.#.",
        "#...#",
        ".....",
        ".....",
        ".....",
        ".....",
        ".....",
        ".....",
    ]),
    ('_', [
        ".....",
        ".....",
        ".....",
        ".....",
        ".....",
        ".....",
        ".....",
        "#####",
        ".....",
    ]),
    ('`', [
        ".#...",
        "..#..",
        ".....",
        ".....",
        ".....",
        ".....",
        ".....",
        ".....",
        ".....",
    ]),
    ('a', [
        ".....",
        ".....",
        ".###.",
        "....#",
        ".####",
        "#...#",
        ".####",
        ".....",
        ".....",
    ]),
    ('b', [
        "#....",
        "#....",
        "####.",
        "#...#",
        "#...#",
        "#...#",
        "####.",
        ".....",
        ".....",
    ]),
    ('c', [
        ".....",
        ".....",
        ".####",
        "#....",
        "#....",
        "#....",
        ".####",
        ".....",
        ".....",
    ]),
    ('d', [
        "....#",
        "....#",
        ".####",
        "#...#",
        "#...#",
        "#...#",
        ".####",
        ".....",
        ".....",
    ]),
    ('e', [
        ".....",
        ".....",
        ".###.",
        "#...#",
        "#####",
        "#....",
        ".####",
        ".....",
        ".....",
    ]),
    ('f', [
        "..##.",
        ".#...",
        "####.",
        ".#...",
        ".#...",
        ".#...",
        ".#...",
        ".....",
        ".....",
    ]),
    ('g', [
        ".....",
        ".....",
        ".####",
        "#...#",
        "#...#",
        "#...#",
        ".####",
        "....#",
        ".###.",
    ]),
    ('h', [
        "#....",
        "#....",
        "#.##.",
        "##..#",
        "#...#",
        "#...#",
        "#...#",
        ".....",
        ".....",
    ]),
    ('i', [
        "..#..",
        ".....",
        ".##..",
        "..#..",
        "..#..",
        "..#..",
        ".###.",
        ".....",
        ".....",
    ]),
    ('j', [
        "...#.",
        ".....",
        "..##.",
        "...#.",
        "...#.",
        "...#.",
        "...#.",
        "#..#.",
        ".##..",
    ]),
    ('k', [
        "#....",
        "#....",
        "#..#.",
        "#.#..",
        "##...",
        "#.#..",
        "#..#.",
        ".....",
        ".....",
    ]),
    ('l', [
        ".##..",
        "..#..",
        "..#..",
        "..#..",
        "..#..",
        "..#..",
        "...##",
        ".....",
        ".....",
    ]),
    ('m', [
        ".....",
        ".....",
        "##.#.",
        "#.#.#",
        "#.#.#",
        "#...#",
        "#...#",
        ".....",
        ".....",
    ]),
    ('n', [
        ".....",
        ".....",
        "#.##.",
        "##..#",
        "#...#",
        "#...#",
        "#...#",
        ".....",
        ".....",
    ]),
    ('o', [
        ".....",
        ".....",
        ".###.",
        "#...#",
        "#...#",
        "#...#",
        ".###.",
        ".....",
        ".....",
    ]),
    ('p', [
        ".....",
        ".....",
        "####.",
        "#...#",
        "#...#",
        "#...#",
        "####.",
        "#....",
        "#....",
    ]),
    ('q', [
        ".....",
        ".....",
        ".####",
        "#...#",
        "#...#",
        "#...#",
        ".####",
        "....#",
        "....#",
    ]),
    ('r', [
        ".....",
        ".....",
        "#.##.",
        "##..#",
        "#....",
        "#....",
        "#....",
        ".....",
        ".....",
    ]),
    ('s', [
        ".....",
        ".....",
        ".####",
        "#....",
        ".###.",
        "....#",
        "####.",
        ".....",
        ".....",
    ]),
    ('t', [
        ".#...",
        ".#...",
        "####.",
        ".#...",
        ".#...",
        ".#..#",
        "..##.",
        ".....",
        ".....",
    ]),
    ('u', [
        ".....",
        ".....",
        "#...#",
        "#...#",
        "#...#",
        "#..##",
        ".##.#",
        ".....",
        ".....",
    ]),
    ('v', [
        ".....",
        ".....",
        "#...#",
        "#...#",
        "#...#",
        ".#.#.",
        "..#..",
        ".....",
        ".....",
    ]),
    ('w', [
        ".....",
        ".....",
        "#...#",
        "#...#",
        "#.#.#",
        "#.#.#",
        ".#.#.",
        ".....",
        ".....",
    ]),
    ('x', [
        ".....",
        ".....",
        "#...#",
        ".#.#.",
        "..#..",
        ".#.#.",
        "#...#",
        ".....",
        ".....",
    ]),
    ('y', [
        ".....",
        ".....",
        "#...#",
        "#...#",
        "#...#",
        "#...#",
        ".####",
        "....#",
        ".###.",
    ]),
    ('z', [
        ".....",
        ".....",
        "#####",
        "...#.",
        "..#..",
        ".#...",
        "#####",
        ".....",
        ".....",
    ]),
    ('{', [
        "...##",
        "..#..",
        "..#..",
        ".#...",
        "..#..",
        "..#..",
        "...##",
        ".....",
        ".....",
    ]),
    ('|', [
        "..#..",
        "..#..",
        "..#..",
        "..#..",
        "..#..",
        "..#..",
        "..#..",
        "..#..",
        "..#..",
    ]),
    ('}', [
        "##...",
        "..#..",
        "..#..",
        "...#.",
        "..#..",
        "..#..",
        "##...",
        ".....",
        ".....",
    ]),
    ('~', [
        ".....",
        ".....",
        ".#...",
        "#.#.#",
        "...#.",
        ".....",
        ".....",
        ".....",
        ".....",
    ]),
];

/// Drawn for any character the font does not cover: a hollow box filling the
/// whole cell, descender rows included, so it stands out.
#[rustfmt::skip]
const PLACEHOLDER_GLYPH: [&str; GLYPH_HEIGHT as usize] = [
    "#####",
    "#...#",
    "#...#",
    "#...#",
    "#...#",
    "#...#",
    "#...#",
    "#...#",
    "#####",
];

/// Atlas slot for `c`: its own glyph for printable ASCII, else the placeholder.
pub(crate) fn glyph_index(c: char) -> usize {
    if (FIRST_CHAR..=LAST_CHAR).contains(&c) {
        c as usize - FIRST_CHAR as usize
    } else {
        PLACEHOLDER
    }
}

/// Whether `c` draws nothing (a space), so no quad is needed for it.
pub(crate) fn is_blank(c: char) -> bool {
    c == ' '
}

/// The picture rows of atlas slot `index`.
fn glyph_rows(index: usize) -> &'static [&'static str; GLYPH_HEIGHT as usize] {
    if index < GLYPHS.len() {
        &GLYPHS[index].1
    } else {
        &PLACEHOLDER_GLYPH
    }
}

/// Whether pixel (`x`, `y`) of atlas slot `index` is lit.
pub(crate) fn pixel(index: usize, x: u32, y: u32) -> bool {
    glyph_rows(index)[y as usize].as_bytes()[x as usize] == b'#'
}

/// Where atlas slot `index` is for text at `scale`: its top-left texel and
/// its size in texels, as (x, y, width, height).
pub(crate) fn atlas_rect(index: usize, scale: u32) -> (u32, u32, u32, u32) {
    // What is too big to have been written is the pixels, stretched.
    let s = if scale > WRITTEN_MAX { 1 } else { scale.max(1) };
    let i = index as u32;
    let (w, h) = cell(s);
    (
        (i % ATLAS_COLUMNS) * w,
        band_top(s) + (i / ATLAS_COLUMNS) * h,
        w - MARGIN,
        h - MARGIN,
    )
}

/// The whole font as a one-byte-per-texel coverage map (255 lit, 0 blank),
/// `ATLAS_WIDTH` x `ATLAS_HEIGHT`, rows top to bottom.
pub(crate) fn atlas() -> Vec<u8> {
    let mut texels = vec![0u8; (ATLAS_WIDTH * ATLAS_HEIGHT) as usize];
    for index in 0..GLYPH_COUNT {
        let strokes = strokes(index);
        for scale in 1..=WRITTEN_MAX {
            let (ox, oy, w, h) = atlas_rect(index, scale);
            for y in 0..h {
                for x in 0..w {
                    let lit = if scale == 1 {
                        255 * u8::from(pixel(index, x, y))
                    } else {
                        written(&strokes, x, y, scale)
                    };
                    texels[((oy + y) * ATLAS_WIDTH + ox + x) as usize] = lit;
                }
            }
        }
    }
    texels
}

/// Half the pen's width in font pixels, and how much wider it is pressed at
/// the end of a stroke.
const PEN: f32 = 0.37;
const FLARE: f32 = 0.1;
/// The pen is a little wider than it is tall, so uprights are the heavier
/// strokes, as a broad nib makes them.
const NIB: (f32, f32) = (1.12, 0.92);

/// A short straight piece of a pen stroke: from, to, and the pen's half
/// width at either end.
type Stroke = ([f32; 2], [f32; 2], f32, f32);

/// The strokes that write atlas slot `index`: from each lit pixel to those
/// beside it, a corner between two of them turned as a curve.
fn strokes(index: usize) -> Vec<Stroke> {
    let lit = |x: i32, y: i32| {
        (0..GLYPH_WIDTH as i32).contains(&x)
            && (0..GLYPH_HEIGHT as i32).contains(&y)
            && pixel(index, x as u32, y as u32)
    };
    let mut out = Vec::new();
    for y in 0..GLYPH_HEIGHT as i32 {
        for x in 0..GLYPH_WIDTH as i32 {
            if !lit(x, y) {
                continue;
            }
            let at = [x as f32 + 0.5, y as f32 + 0.5];
            // Half way to each pixel it joins: those beside it, and those
            // across a corner that nothing beside it already leads to.
            let mut ways = Vec::new();
            for (dx, dy) in [
                (1, 0),
                (0, 1),
                (-1, 0),
                (0, -1),
                (1, 1),
                (-1, 1),
                (-1, -1),
                (1, -1),
            ] {
                let round = dx != 0 && dy != 0 && (lit(x + dx, y) || lit(x, y + dy));
                if lit(x + dx, y + dy) && !round {
                    ways.push([at[0] + dx as f32 / 2.0, at[1] + dy as f32 / 2.0]);
                }
            }
            match ways[..] {
                // A dot.
                [] => out.push((at, at, PEN + FLARE, PEN + FLARE)),
                // The end of a stroke, where the pen is pressed.
                [way] => out.push((at, way, PEN + FLARE, PEN)),
                // On through, straight or round a corner.
                [from, to] => {
                    const STEPS: usize = 6;
                    let curve = |t: f32| {
                        let bend = |i: usize| {
                            (1.0 - t) * (1.0 - t) * from[i]
                                + 2.0 * t * (1.0 - t) * at[i]
                                + t * t * to[i]
                        };
                        [bend(0), bend(1)]
                    };
                    for i in 0..STEPS {
                        let t = |i: usize| i as f32 / STEPS as f32;
                        out.push((curve(t(i)), curve(t(i + 1)), PEN, PEN));
                    }
                }
                // A joint.
                _ => out.extend(ways.iter().map(|&way| (at, way, PEN, PEN))),
            }
        }
    }
    out
}

/// How much of texel (`x`, `y`) of a glyph at `scale` its `strokes` cover,
/// 0 to 255.
fn written(strokes: &[Stroke], x: u32, y: u32, scale: u32) -> u8 {
    let k = scale as f32;
    let p = [(x as f32 + 0.5) / k, (y as f32 + 0.5) / k];
    let nib = |v: [f32; 2]| [v[0] / NIB.0, v[1] / NIB.1];
    let p = nib(p);
    // The furthest the texel lies inside any stroke's edge.
    let inside = strokes
        .iter()
        .map(|&(a, b, ra, rb)| {
            let (a, b) = (nib(a), nib(b));
            let along = [b[0] - a[0], b[1] - a[1]];
            let to = [p[0] - a[0], p[1] - a[1]];
            let len = along[0] * along[0] + along[1] * along[1];
            let t = if len > 0.0 {
                ((to[0] * along[0] + to[1] * along[1]) / len).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let off = [to[0] - along[0] * t, to[1] - along[1] * t];
            ra + (rb - ra) * t - (off[0] * off[0] + off[1] * off[1]).sqrt()
        })
        .fold(f32::MIN, f32::max);
    // At small sizes the pen is never thinner than a texel or so.
    let least = (0.62 / k - PEN).max(0.0);
    (((inside + least) * k + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_is_in_ascii_order_and_well_formed() {
        for (i, (c, rows)) in GLYPHS.iter().enumerate() {
            assert_eq!(*c as usize, 32 + i, "glyph {i} is {c:?}, out of order");
            for row in rows {
                assert_eq!(row.len(), GLYPH_WIDTH as usize, "{c:?} row {row:?}");
                assert!(
                    row.bytes().all(|b| b == b'#' || b == b'.'),
                    "{c:?} row {row:?} has stray characters"
                );
            }
        }
        for row in PLACEHOLDER_GLYPH {
            assert_eq!(row.len(), GLYPH_WIDTH as usize);
        }
    }

    #[test]
    fn every_printable_ascii_glyph_exists_and_is_lit() {
        for code in 32u8..=126 {
            let c = code as char;
            let index = glyph_index(c);
            assert_ne!(index, PLACEHOLDER, "{c:?} has no glyph");
            let lit = (0..GLYPH_HEIGHT)
                .flat_map(|y| (0..GLYPH_WIDTH).map(move |x| (x, y)))
                .filter(|&(x, y)| pixel(index, x, y))
                .count();
            if c == ' ' {
                assert_eq!(lit, 0, "space must be blank");
            } else {
                assert!(lit > 0, "{c:?} has no lit pixels");
            }
        }
    }

    #[test]
    fn glyphs_are_all_different() {
        for a in 0..GLYPH_COUNT {
            for b in a + 1..GLYPH_COUNT {
                assert_ne!(
                    glyph_rows(a),
                    glyph_rows(b),
                    "slots {a} and {b} share a picture"
                );
            }
        }
    }

    #[test]
    fn unknown_characters_map_to_the_placeholder() {
        for c in ['\t', '\u{7f}', 'é', '€', '\u{1F600}', '\0'] {
            assert_eq!(glyph_index(c), PLACEHOLDER);
        }
    }

    #[test]
    fn atlas_holds_every_glyph_with_blank_margins() {
        let texels = atlas();
        assert_eq!(texels.len(), (ATLAS_WIDTH * ATLAS_HEIGHT) as usize);
        let at = |x: u32, y: u32| texels[(y * ATLAS_WIDTH + x) as usize];
        let (ox, oy, ..) = atlas_rect(glyph_index('A'), 1);
        // 'A' starts ".###." so its top-left texel is blank and the next lit.
        assert_eq!((at(ox, oy), at(ox + 1, oy)), (0, 255));
        // The margin of every cell stays blank.
        for scale in 1..=WRITTEN_MAX {
            for index in 0..GLYPH_COUNT {
                let (x, y, w, h) = atlas_rect(index, scale);
                for past in 0..MARGIN {
                    assert!(x + w + past < ATLAS_WIDTH && y + h + past < ATLAS_HEIGHT);
                    assert!((0..=h).all(|dy| at(x + w + past, y + dy) == 0));
                    assert!((0..=w).all(|dx| at(x + dx, y + h + past) == 0));
                }
            }
        }
    }

    #[test]
    fn a_written_glyph_keeps_to_its_pixels() {
        // Every lit pixel is inked at its heart and no blank one is, so a
        // letter reads the same however big, and none runs into another.
        let texels = atlas();
        for scale in [3, 5, 7, 9] {
            for index in 0..GLYPH_COUNT {
                let (ox, oy, ..) = atlas_rect(index, scale);
                for y in 0..GLYPH_HEIGHT {
                    for x in 0..GLYPH_WIDTH {
                        let (tx, ty) = (ox + x * scale + scale / 2, oy + y * scale + scale / 2);
                        let ink = texels[(ty * ATLAS_WIDTH + tx) as usize];
                        if pixel(index, x, y) {
                            assert!(ink > 120, "glyph {index} {x},{y} at {scale}: {ink}");
                        } else {
                            assert!(ink < 90, "glyph {index} {x},{y} at {scale}: {ink}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn what_is_too_big_to_be_written_is_its_pixels() {
        assert_eq!(atlas_rect(7, WRITTEN_MAX + 1), atlas_rect(7, 1));
        assert_eq!(atlas_rect(7, 0), atlas_rect(7, 1));
    }
}
