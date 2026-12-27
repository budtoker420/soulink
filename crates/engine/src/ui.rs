//! The 2D overlay: an immediate-mode draw list of rectangles, text and
//! texture-array images, drawn over the 3D scene each frame.
//!
//! Coordinates are pixels with the origin at the top-left of the screen, x to
//! the right and y down. Later draws land on top of earlier ones.
//!
//! Colours are sRGB, as a paint program gives them, and opaque colours reach
//! the screen exactly as given. Alpha blends in linear light, as the sRGB
//! render target does in hardware: physically right, but 50% black over white
//! shows as sRGB 188, not the 128 a paint program would show. For fades use
//! [`Ui::fade_to_black`], which corrects for that.

use bytemuck::{Pod, Zeroable};

use crate::font;

pub use crate::font::{ADVANCE, GLYPH_HEIGHT, GLYPH_WIDTH, LINE_HEIGHT};

/// An sRGB colour with straight (not premultiplied) alpha, each 0..1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const WHITE: Self = Self::rgb(1.0, 1.0, 1.0);
    pub const BLACK: Self = Self::rgb(0.0, 0.0, 0.0);
    pub const TRANSPARENT: Self = Self::rgba(0.0, 0.0, 0.0, 0.0);

    /// From sRGB components and alpha, each 0..1.
    pub const fn rgba(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    /// Opaque, from sRGB components 0..1.
    pub const fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self::rgba(r, g, b, 1.0)
    }

    /// From 8-bit sRGB components and alpha, each 0..255.
    pub const fn rgba8(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self::rgba(
            r as f32 / 255.0,
            g as f32 / 255.0,
            b as f32 / 255.0,
            a as f32 / 255.0,
        )
    }

    /// Opaque, from 8-bit sRGB components 0..255.
    pub const fn rgb8(r: u8, g: u8, b: u8) -> Self {
        Self::rgba8(r, g, b, 255)
    }

    /// The same colour with alpha `a` (0..1).
    pub const fn with_alpha(self, a: f32) -> Self {
        Self { a, ..self }
    }

    fn to_array(self) -> [f32; 4] {
        [self.r, self.g, self.b, self.a]
    }
}

impl From<[f32; 4]> for Color {
    fn from([r, g, b, a]: [f32; 4]) -> Self {
        Self::rgba(r, g, b, a)
    }
}

impl From<[f32; 3]> for Color {
    fn from([r, g, b]: [f32; 3]) -> Self {
        Self::rgb(r, g, b)
    }
}

impl From<[u8; 4]> for Color {
    fn from([r, g, b, a]: [u8; 4]) -> Self {
        Self::rgba8(r, g, b, a)
    }
}

impl From<[u8; 3]> for Color {
    fn from([r, g, b]: [u8; 3]) -> Self {
        Self::rgb8(r, g, b)
    }
}

/// How the shader colours a quad.
pub(crate) const MODE_SOLID: u32 = 0;
pub(crate) const MODE_GLYPH: u32 = 1;
pub(crate) const MODE_IMAGE: u32 = 2;
pub(crate) const MODE_PICTURE: u32 = 3;
pub(crate) const MODE_SHADE: u32 = 4;

/// One corner of a UI quad, as uploaded to the GPU.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
pub(crate) struct UiVertex {
    /// Pixels from the top-left of the screen.
    pub position: [f32; 2],
    /// Font atlas texels for glyphs, 0..1 for images, unused for solids.
    pub uv: [f32; 2],
    /// sRGB colour and straight alpha.
    pub color: [f32; 4],
    /// Texture array layer, for images.
    pub layer: u32,
    /// One of the `MODE_*` constants.
    pub mode: u32,
}

impl UiVertex {
    pub const ATTRIBUTES: [wgpu::VertexAttribute; 5] = wgpu::vertex_attr_array![
        0 => Float32x2,
        1 => Float32x2,
        2 => Float32x4,
        3 => Uint32,
        4 => Uint32,
    ];

    pub fn layout() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<UiVertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &Self::ATTRIBUTES,
        }
    }
}

/// Horizontal placement of each line of a text block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Align {
    Left,
    Center,
    Right,
}

/// Width and height in pixels of `text` drawn at integer `scale` (0 counts as
/// 1). Lines split at `\n`; the widest sets the width. The height covers every
/// line, descenders of the last line included, without trailing line spacing.
/// An empty string is one empty line: zero wide, one glyph tall.
pub fn text_size(scale: u32, text: &str) -> (u32, u32) {
    text_size_spaced(scale, 0, text)
}

/// As [`text_size`], for text drawn with `spacing` extra screen pixels
/// between neighbouring characters (see [`Ui::text_spaced`]).
pub fn text_size_spaced(scale: u32, spacing: u32, text: &str) -> (u32, u32) {
    let scale = scale.max(1);
    let lines = text.split('\n');
    let mut width = 0;
    let mut count = 0;
    for line in lines {
        width = width.max(line_width(scale, spacing, line));
        count += 1;
    }
    let height = (count - 1) * LINE_HEIGHT * scale + GLYPH_HEIGHT * scale;
    (width, height)
}

/// Pixel width of one line (no `\n` in it) with `spacing` extra pixels
/// between characters. Carriage returns take no space.
fn line_width(scale: u32, spacing: u32, line: &str) -> u32 {
    let chars = line.chars().filter(|&c| c != '\r').count() as u32;
    if chars == 0 {
        0
    } else {
        (chars * ADVANCE - (ADVANCE - GLYPH_WIDTH)) * scale + (chars - 1) * spacing
    }
}

/// The size to lay a screen out at that needs `least` pixels, on one of
/// `size`, and what it is then to be multiplied by to fit: `size` itself and
/// 1 wherever there is the room (see [`Ui::at_least`]).
pub fn fitted(size: (u32, u32), least: (u32, u32)) -> ((u32, u32), f32) {
    let share = |n: u32, least: u32| n.max(1) as f32 / least.max(1) as f32;
    let k = share(size.0, least.0).min(share(size.1, least.1));
    if k >= 1.0 {
        return (size, 1.0);
    }
    let whole = |n: u32| (n.max(1) as f32 / k).round() as u32;
    ((whole(size.0), whole(size.1)), k)
}

/// Shrinks one quad to `k` of its size. A box keeps to whole pixels, and is
/// never under one, so that no thin line is lost; a glyph takes in half a
/// pixel of its blank margin, for the shader to smooth its edges into.
fn shrink(quad: &mut [UiVertex; 4], k: f32) {
    let [left, top] = quad[0].position;
    let [right, bottom] = quad[2].position;
    let (mut from, mut to) = ([left * k, top * k], [right * k, bottom * k]);
    if quad[0].mode == MODE_GLYPH {
        let (a, b) = (quad[0].uv, quad[2].uv);
        for i in 0..2 {
            let half = 0.5 * (b[i] - a[i]) / (to[i] - from[i]);
            from[i] -= 0.5;
            to[i] += 0.5;
            for (v, corner) in quad.iter_mut().zip(CORNERS) {
                v.uv[i] += (corner[i] * 2.0 - 1.0) * half;
            }
        }
    } else {
        for i in 0..2 {
            from[i] = from[i].round();
            to[i] = to[i].round().max(from[i] + 1.0);
        }
    }
    for (v, [x, y]) in quad.iter_mut().zip(CORNERS) {
        v.position = [
            from[0] + x * (to[0] - from[0]),
            from[1] + y * (to[1] - from[1]),
        ];
    }
}

/// A quad's corners in the order of its vertices: clockwise on screen from
/// the top left.
const CORNERS: [[f32; 2]; 4] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];

/// One frame's overlay, filled by the game and drawn by the renderer.
///
/// Reuse one across frames with [`Ui::reset`] to keep its allocation.
#[derive(Debug, Clone, Default)]
pub struct Ui {
    width: u32,
    height: u32,
    vertices: Vec<UiVertex>,
}

impl Ui {
    /// An empty draw list for a `width` x `height` pixel screen.
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            vertices: Vec::new(),
        }
    }

    /// Empties the list and sets the screen size, keeping the allocation.
    pub fn reset(&mut self, width: u32, height: u32) {
        self.width = width;
        self.height = height;
        self.vertices.clear();
    }

    /// Screen width in pixels.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Screen height in pixels.
    pub fn height(&self) -> u32 {
        self.height
    }

    /// Screen size in pixels, (width, height).
    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// Has `draw` draw as on a screen of at least `least` pixels, whatever
    /// this one is: on a smaller one all of it is shrunk to fit. What is
    /// under the mouse is found by way of [`fitted`].
    pub fn at_least(&mut self, least: (u32, u32), draw: impl FnOnce(&mut Self)) {
        let real = self.size();
        let ((w, h), k) = fitted(real, least);
        let first = self.vertices.len();
        (self.width, self.height) = (w, h);
        draw(self);
        (self.width, self.height) = real;
        if k < 1.0 {
            for quad in self.vertices[first..].as_chunks_mut().0 {
                shrink(quad, k);
            }
        }
    }

    /// Whether nothing has been drawn.
    pub fn is_empty(&self) -> bool {
        self.vertices.is_empty()
    }

    /// Number of quads drawn so far (each rect, glyph or image is one; an
    /// outline is four; spaces and invisible draws are none).
    pub fn quad_count(&self) -> usize {
        self.vertices.len() / 4
    }

    pub(crate) fn vertices(&self) -> &[UiVertex] {
        &self.vertices
    }

    /// Same as the free function [`text_size`].
    pub fn text_size(scale: u32, text: &str) -> (u32, u32) {
        text_size(scale, text)
    }

    /// A filled rectangle with its top-left corner at (`x`, `y`).
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: impl Into<Color>) {
        let color = color.into();
        self.quad(
            [x, y, x + w, y + h],
            [0.0; 4],
            color,
            0,
            MODE_SOLID,
            w > 0.0 && h > 0.0,
        );
    }

    /// Covers the whole screen, e.g. for a fade to black or a damage flash.
    pub fn fill_screen(&mut self, color: impl Into<Color>) {
        self.rect(0.0, 0.0, self.width as f32, self.height as f32, color);
    }

    /// Darkens the whole screen by `amount` (0 nothing, 1 black) so that it
    /// looks evenly spaced to the eye: 0.5 halves the sRGB brightness of every
    /// pixel, as a paint program's 50% black layer would. Ramp `amount`
    /// linearly for a smooth fade.
    pub fn fade_to_black(&mut self, amount: f32) {
        self.fill_screen(Color::BLACK.with_alpha(fade_alpha(amount)));
    }

    /// The border of a rectangle, `thickness` pixels wide, drawn inside the
    /// rectangle's bounds. Corners are covered once, so translucent borders
    /// blend evenly.
    pub fn rect_outline(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        thickness: f32,
        color: impl Into<Color>,
    ) {
        if w <= 0.0 || h <= 0.0 || thickness <= 0.0 {
            return;
        }
        let color = color.into();
        let tx = thickness.min(w / 2.0);
        let ty = thickness.min(h / 2.0);
        self.rect(x, y, w, ty, color);
        self.rect(x, y + h - ty, w, ty, color);
        self.rect(x, y + ty, tx, h - 2.0 * ty, color);
        self.rect(x + w - tx, y + ty, tx, h - 2.0 * ty, color);
    }

    /// Text with its top-left corner at (`x`, `y`), each font pixel
    /// `scale` pixels across (0 counts as 1): pixels at 1, and from 2 up
    /// written smoothly with a pen (see [`crate::font`]). `\n` starts a new line.
    /// Characters outside printable ASCII draw as a hollow box. The position
    /// is rounded to whole pixels so glyphs stay crisp.
    pub fn text(&mut self, x: f32, y: f32, scale: u32, color: impl Into<Color>, text: &str) {
        self.text_block(x, y, scale, 0, color.into(), text, Align::Left);
    }

    /// As [`Ui::text`], with `spacing` extra screen pixels between
    /// neighbouring characters: widely spaced labels. Measure it with
    /// [`text_size_spaced`].
    pub fn text_spaced(
        &mut self,
        x: f32,
        y: f32,
        scale: u32,
        spacing: u32,
        color: impl Into<Color>,
        text: &str,
    ) {
        self.text_block(x, y, scale, spacing, color.into(), text, Align::Left);
    }

    /// As [`Ui::text_centered`], with `spacing` extra pixels between
    /// characters.
    pub fn text_centered_spaced(
        &mut self,
        center_x: f32,
        y: f32,
        scale: u32,
        spacing: u32,
        color: impl Into<Color>,
        text: &str,
    ) {
        self.text_block(
            center_x,
            y,
            scale,
            spacing,
            color.into(),
            text,
            Align::Center,
        );
    }

    /// As [`Ui::text_right`], with `spacing` extra pixels between characters.
    pub fn text_right_spaced(
        &mut self,
        right_x: f32,
        y: f32,
        scale: u32,
        spacing: u32,
        color: impl Into<Color>,
        text: &str,
    ) {
        self.text_block(right_x, y, scale, spacing, color.into(), text, Align::Right);
    }

    /// Text with each line centred horizontally on `center_x`; `y` is the top.
    pub fn text_centered(
        &mut self,
        center_x: f32,
        y: f32,
        scale: u32,
        color: impl Into<Color>,
        text: &str,
    ) {
        self.text_block(center_x, y, scale, 0, color.into(), text, Align::Center);
    }

    /// Text with each line ending at `right_x`; `y` is the top.
    pub fn text_right(
        &mut self,
        right_x: f32,
        y: f32,
        scale: u32,
        color: impl Into<Color>,
        text: &str,
    ) {
        self.text_block(right_x, y, scale, 0, color.into(), text, Align::Right);
    }

    /// The whole of texture array layer `layer` (as set by
    /// [`crate::Renderer::set_texture_layers`]) stretched over a rectangle,
    /// multiplied by `tint` (white leaves it unchanged). Sampled
    /// nearest-neighbour from the full-size level.
    pub fn image(&mut self, x: f32, y: f32, w: f32, h: f32, layer: u32, tint: impl Into<Color>) {
        self.quad(
            [x, y, x + w, y + h],
            [0.0, 0.0, 1.0, 1.0],
            tint.into(),
            layer,
            MODE_IMAGE,
            w > 0.0 && h > 0.0,
        );
    }

    /// Part of texture array layer `layer`, from `uv`'s (left, top) to its
    /// (right, bottom) as fractions of the layer, over the rectangle
    /// `rect` (x, y, width, height), multiplied by `tint`. Smoothed, and
    /// drawn from the mip levels where it is shrunk. A `uv` running past 1
    /// repeats the layer, so a finish that tiles can cover any size.
    pub fn picture(&mut self, rect: [f32; 4], layer: u32, uv: [f32; 4], tint: impl Into<Color>) {
        let [x, y, w, h] = rect;
        let ok = w > 0.0 && h > 0.0;
        self.quad(
            [x, y, x + w, y + h],
            uv,
            tint.into(),
            layer,
            MODE_PICTURE,
            ok,
        );
    }

    /// As [`Ui::picture`], in the one colour `color`: the picture's shape,
    /// with only a little of its light and shade left to tell its parts.
    pub fn picture_shade(
        &mut self,
        rect: [f32; 4],
        layer: u32,
        uv: [f32; 4],
        color: impl Into<Color>,
    ) {
        let [x, y, w, h] = rect;
        let ok = w > 0.0 && h > 0.0;
        self.quad(
            [x, y, x + w, y + h],
            uv,
            color.into(),
            layer,
            MODE_SHADE,
            ok,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn text_block(
        &mut self,
        x: f32,
        y: f32,
        scale: u32,
        spacing: u32,
        color: Color,
        text: &str,
        align: Align,
    ) {
        let scale = scale.max(1);
        let step = (ADVANCE * scale + spacing) as f32;
        let (gw, gh) = ((GLYPH_WIDTH * scale) as f32, (GLYPH_HEIGHT * scale) as f32);
        let top = y.round();
        for (row, line) in text.split('\n').enumerate() {
            let width = line_width(scale, spacing, line) as f32;
            let left = match align {
                Align::Left => x,
                Align::Center => x - width / 2.0,
                Align::Right => x - width,
            }
            .round();
            let line_top = top + (row as u32 * LINE_HEIGHT * scale) as f32;
            let mut pen = left;
            for c in line.chars().filter(|&c| c != '\r') {
                if !font::is_blank(c) {
                    let (u, v, w, h) = font::atlas_rect(font::glyph_index(c), scale);
                    let [u, v, w, h] = [u, v, w, h].map(|t| t as f32);
                    self.quad(
                        [pen, line_top, pen + gw, line_top + gh],
                        [u, v, u + w, v + h],
                        color,
                        0,
                        MODE_GLYPH,
                        true,
                    );
                }
                pen += step;
            }
        }
    }

    /// Appends one quad: `rect` and `uv` are [left, top, right, bottom].
    fn quad(
        &mut self,
        rect: [f32; 4],
        uv: [f32; 4],
        color: Color,
        layer: u32,
        mode: u32,
        ok: bool,
    ) {
        if !ok || color.a <= 0.0 || rect.iter().any(|v| !v.is_finite()) {
            return;
        }
        let [x0, y0, x1, y1] = rect;
        let [u0, v0, u1, v1] = uv;
        let color = color.to_array();
        // Clockwise on screen: top-left, top-right, bottom-right, bottom-left.
        for (position, uv) in [
            ([x0, y0], [u0, v0]),
            ([x1, y0], [u1, v0]),
            ([x1, y1], [u1, v1]),
            ([x0, y1], [u0, v1]),
        ] {
            self.vertices.push(UiVertex {
                position,
                uv,
                color,
                layer,
                mode,
            });
        }
    }
}

/// The alpha for a black overlay that scales sRGB brightness by `1 - amount`
/// under linear-light blending. sRGB is not a pure power curve, so no one
/// alpha is exact for every pixel; the 2.1 power keeps the error within
/// 8/255 for all pixel values, against up to 60/255 for the raw `amount`.
fn fade_alpha(amount: f32) -> f32 {
    let amount = if amount.is_nan() {
        0.0
    } else {
        amount.clamp(0.0, 1.0)
    };
    1.0 - (1.0 - amount).powf(2.1)
}

/// Index list for `quads` quads of four vertices each, two triangles apiece.
pub(crate) fn quad_indices(quads: usize) -> Vec<u32> {
    (0..quads as u32)
        .flat_map(|q| {
            let b = q * 4;
            [b, b + 1, b + 2, b, b + 2, b + 3]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vertex_is_tightly_packed() {
        assert_eq!(std::mem::size_of::<UiVertex>(), 40);
    }

    #[test]
    fn what_needs_more_room_than_there_is_is_shrunk_to_fit() {
        let least = (1280, 720);
        for size in [(1280, 720), (1300, 900), (2560, 1440)] {
            assert_eq!(fitted(size, least), (size, 1.0));
        }
        for size in [
            (1024, 576),
            (800, 600),
            (1279, 1400),
            (300, 900),
            (1, 1),
            (0, 0),
        ] {
            let (laid, k) = fitted(size, least);
            assert!(laid.0 >= least.0 && laid.1 >= least.1, "{size:?}: {laid:?}");
            assert!(k < 1.0 && (laid.0 == 1280 || laid.1 == 720), "{size:?}");
        }

        let mut ui = Ui::new(800, 600);
        ui.rect(3.0, 3.0, 1.5, 1.5, Color::WHITE);
        ui.at_least(least, |ui| {
            assert_eq!(ui.size(), (1280, 960));
            ui.fill_screen(Color::BLACK);
            ui.rect(100.0, 50.0, 1.0, 400.0, Color::WHITE);
            ui.text(160.0, 80.0, 1, Color::WHITE, "A");
        });
        assert_eq!(ui.size(), (800, 600));
        let corners = |i: usize| {
            let q = &ui.vertices()[i * 4..][..4];
            (q[0].position, q[2].position)
        };
        assert_eq!(corners(0), ([3.0, 3.0], [4.5, 4.5]), "drawn outside it");
        assert_eq!(corners(1), ([0.0, 0.0], [800.0, 600.0]));
        // A thin line is still a pixel wide.
        assert_eq!(corners(2), ([63.0, 31.0], [64.0, 281.0]));
        // A glyph has half a pixel all round, and as much of its margin.
        let ([x0, y0], [x1, y1]) = corners(3);
        assert_eq!([x0, y0], [99.5, 49.5]);
        assert!((x1 - x0 - (5.0 * 0.625 + 1.0)).abs() < 1e-3, "{x1}");
        assert!((y1 - y0 - (9.0 * 0.625 + 1.0)).abs() < 1e-3, "{y1}");
        let glyph = &ui.vertices()[12..];
        assert!((glyph[2].uv[0] - glyph[0].uv[0] - (5.0 + 1.6)).abs() < 1e-3);
        assert!((glyph[2].uv[1] - glyph[0].uv[1] - (9.0 + 1.6)).abs() < 1e-3);
    }

    #[test]
    fn measures_single_lines() {
        assert_eq!(text_size(1, "A"), (5, 9));
        assert_eq!(text_size(1, "AB"), (11, 9));
        assert_eq!(text_size(2, "AB"), (22, 18));
        assert_eq!(text_size(3, "Hello"), ((5 * 6 - 1) * 3, 27));
        // Scale 0 is treated as 1.
        assert_eq!(text_size(0, "AB"), text_size(1, "AB"));
        // Spaces and unknown characters take a full cell.
        assert_eq!(text_size(1, "A B"), (17, 9));
        assert_eq!(text_size(1, "Aé"), text_size(1, "AB"));
        assert_eq!(text_size(1, ""), (0, 9));
    }

    #[test]
    fn measures_multiple_lines() {
        assert_eq!(text_size(1, "AB\nABCD"), (23, 11 + 9));
        assert_eq!(text_size(2, "ABCD\nA\n"), (46, (2 * 11 + 9) * 2));
        // Windows line endings measure the same.
        assert_eq!(text_size(1, "AB\r\nABCD"), text_size(1, "AB\nABCD"));
    }

    fn first_x(ui: &Ui) -> f32 {
        ui.vertices()[0].position[0]
    }

    #[test]
    fn left_centre_and_right_alignment() {
        let (w, _) = text_size(2, "Hi");
        assert_eq!(w, 22);

        let mut ui = Ui::new(1280, 720);
        ui.text(100.0, 10.0, 2, Color::WHITE, "Hi");
        assert_eq!(first_x(&ui), 100.0);

        ui.reset(1280, 720);
        ui.text_centered(640.0, 10.0, 2, Color::WHITE, "Hi");
        assert_eq!(first_x(&ui), 640.0 - 11.0);
        let last = ui.vertices()[ui.vertices().len() - 3].position[0];
        assert_eq!(last, 640.0 + 11.0, "right edge of the last glyph");

        ui.reset(1280, 720);
        ui.text_right(1270.0, 10.0, 2, Color::WHITE, "Hi");
        assert_eq!(first_x(&ui), 1270.0 - 22.0);
        let last = ui.vertices()[ui.vertices().len() - 3].position[0];
        assert_eq!(last, 1270.0);
    }

    #[test]
    fn odd_widths_centre_on_whole_pixels() {
        let mut ui = Ui::new(100, 100);
        // "A" at scale 1 is 5 wide: 50 - 2.5 rounds to a whole pixel.
        ui.text_centered(50.0, 0.0, 1, Color::WHITE, "A");
        let x = first_x(&ui);
        assert_eq!(x, x.round());
        assert!((x - 47.5).abs() <= 0.5);
        // Fractional positions snap too.
        ui.reset(100, 100);
        ui.text(10.4, 20.6, 1, Color::WHITE, "A");
        assert_eq!(ui.vertices()[0].position, [10.0, 21.0]);
    }

    #[test]
    fn letter_spacing_widens_text() {
        // Spacing goes between characters only, not after the last one.
        assert_eq!(text_size_spaced(1, 0, "AB"), text_size(1, "AB"));
        assert_eq!(text_size_spaced(1, 3, "AB"), (11 + 3, 9));
        assert_eq!(text_size_spaced(2, 4, "ABC"), (34 + 2 * 4, 18));
        assert_eq!(text_size_spaced(1, 5, "A"), (5, 9));
        assert_eq!(text_size_spaced(1, 5, ""), (0, 9));
        // The widest line sets the width; spaces take a spaced cell too.
        assert_eq!(text_size_spaced(1, 2, "A\nA B"), (17 + 2 * 2, 20));

        let mut ui = Ui::new(1280, 720);
        ui.text_spaced(10.0, 0.0, 2, 4, Color::WHITE, "AB");
        let v = ui.vertices();
        assert_eq!(v[0].position[0], 10.0);
        assert_eq!(v[4].position[0], 10.0 + 12.0 + 4.0);

        // Centred and right-aligned text use the spaced width.
        let (w, _) = text_size_spaced(2, 4, "AB");
        ui.reset(1280, 720);
        ui.text_centered_spaced(640.0, 0.0, 2, 4, Color::WHITE, "AB");
        assert_eq!(first_x(&ui), 640.0 - w as f32 / 2.0);
        ui.reset(1280, 720);
        ui.text_right_spaced(1000.0, 0.0, 2, 4, Color::WHITE, "AB");
        assert_eq!(first_x(&ui), 1000.0 - w as f32);
        let last = ui.vertices()[ui.vertices().len() - 3].position[0];
        assert_eq!(last, 1000.0, "right edge of the last glyph");
    }

    #[test]
    fn newlines_move_down_and_align_per_line() {
        let mut ui = Ui::new(1280, 720);
        ui.text_right(200.0, 50.0, 2, Color::WHITE, "AB\nC");
        assert_eq!(ui.quad_count(), 3);
        let v = ui.vertices();
        // Line one: A, B. Line two: C, flush right and one line lower.
        assert_eq!(v[0].position, [200.0 - 22.0, 50.0]);
        assert_eq!(v[8].position, [200.0 - 10.0, 50.0 + 22.0]);
        assert_eq!(v[10].position, [200.0, 50.0 + 22.0 + 18.0]);
    }

    #[test]
    fn quad_counts() {
        let mut ui = Ui::new(640, 480);
        assert!(ui.is_empty());
        ui.rect(0.0, 0.0, 10.0, 10.0, Color::WHITE);
        assert_eq!(ui.quad_count(), 1);
        ui.rect_outline(0.0, 0.0, 10.0, 10.0, 1.0, Color::WHITE);
        assert_eq!(ui.quad_count(), 5);
        ui.fill_screen(Color::BLACK.with_alpha(0.5));
        assert_eq!(ui.quad_count(), 6);
        // Spaces draw nothing; newlines draw nothing.
        ui.text(0.0, 0.0, 1, Color::WHITE, "a b\nc");
        assert_eq!(ui.quad_count(), 9);
        ui.image(0.0, 0.0, 16.0, 16.0, 3, Color::WHITE);
        assert_eq!(ui.quad_count(), 10);
        assert_eq!(ui.vertices().len(), 40);
        // Nothing for empty, invisible or degenerate draws.
        ui.text(0.0, 0.0, 1, Color::WHITE, "");
        ui.text(0.0, 0.0, 1, Color::WHITE, "   \n ");
        ui.rect(0.0, 0.0, 0.0, 10.0, Color::WHITE);
        ui.rect(0.0, 0.0, -5.0, 10.0, Color::WHITE);
        ui.rect(0.0, 0.0, 5.0, 10.0, Color::TRANSPARENT);
        ui.rect(f32::NAN, 0.0, 5.0, 10.0, Color::WHITE);
        ui.rect_outline(0.0, 0.0, 10.0, 10.0, 0.0, Color::WHITE);
        assert_eq!(ui.quad_count(), 10);

        ui.reset(800, 600);
        assert!(ui.is_empty());
        assert_eq!(ui.size(), (800, 600));
    }

    #[test]
    fn fill_screen_covers_the_screen() {
        let mut ui = Ui::new(1280, 720);
        ui.fill_screen([0u8, 0, 0, 128]);
        let v = ui.vertices();
        assert_eq!(v[0].position, [0.0, 0.0]);
        assert_eq!(v[2].position, [1280.0, 720.0]);
        assert!((v[0].color[3] - 128.0 / 255.0).abs() < 1e-6);
    }

    #[test]
    fn thick_outline_does_not_overlap_itself() {
        let mut ui = Ui::new(100, 100);
        ui.rect_outline(10.0, 10.0, 20.0, 8.0, 3.0, Color::WHITE);
        let area: f32 = ui
            .vertices()
            .chunks(4)
            .map(|q| (q[2].position[0] - q[0].position[0]) * (q[2].position[1] - q[0].position[1]))
            .sum();
        // 20x8 box minus a 14x2 hole.
        assert_eq!(area, 20.0 * 8.0 - 14.0 * 2.0);
    }

    #[test]
    fn unknown_characters_draw_the_placeholder() {
        let mut ui = Ui::new(100, 100);
        ui.text(0.0, 0.0, 1, Color::WHITE, "é\t\u{1F480}\0");
        assert_eq!(ui.quad_count(), 4);
        let (u, v, ..) = font::atlas_rect(font::PLACEHOLDER, 1);
        for q in ui.vertices().chunks(4) {
            assert_eq!(q[0].uv, [u as f32, v as f32]);
            assert_eq!(q[0].mode, MODE_GLYPH);
        }
    }

    #[test]
    fn glyph_quads_map_to_their_atlas_cells() {
        let mut ui = Ui::new(100, 100);
        ui.text(4.0, 6.0, 3, Color::WHITE, "~");
        let v = ui.vertices();
        let (u, t, ..) = font::atlas_rect(font::glyph_index('~'), 3);
        assert_eq!(v[0].uv, [u as f32, t as f32]);
        assert_eq!(v[2].uv, [(u + 15) as f32, (t + 27) as f32]);
        assert_eq!(v[2].position, [4.0 + 15.0, 6.0 + 27.0]);
    }

    #[test]
    fn colour_conversions() {
        assert_eq!(Color::from([255u8, 0, 51]), Color::rgb(1.0, 0.0, 0.2));
        assert_eq!(Color::from([0.5f32, 0.5, 0.5, 0.25]).a, 0.25);
        assert_eq!(Color::WHITE.with_alpha(0.5).a, 0.5);
        assert_eq!(Color::rgba8(0, 0, 0, 255), Color::BLACK);
    }

    #[test]
    fn fade_is_perceptually_even() {
        fn srgb_to_linear(c: f32) -> f32 {
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        }
        fn linear_to_srgb(c: f32) -> f32 {
            if c <= 0.0031308 {
                c * 12.92
            } else {
                1.055 * c.powf(1.0 / 2.4) - 0.055
            }
        }
        assert_eq!(fade_alpha(0.0), 0.0);
        assert_eq!(fade_alpha(1.0), 1.0);
        assert_eq!(fade_alpha(-1.0), 0.0);
        assert_eq!(fade_alpha(2.0), 1.0);
        assert_eq!(fade_alpha(f32::NAN), 0.0);
        // What linear-light blending of black at that alpha does to a pixel,
        // in sRGB, versus the target of scaling it by 1 - amount.
        let mut worst_raw: f32 = 0.0;
        for amount in (0..=20).map(|i| i as f32 / 20.0) {
            let a = fade_alpha(amount);
            for dst in (0..=20).map(|i| i as f32 / 20.0) {
                let blend = |alpha: f32| linear_to_srgb(srgb_to_linear(dst) * (1.0 - alpha));
                let want = dst * (1.0 - amount);
                let out = blend(a);
                assert!(
                    (out - want).abs() <= 8.0 / 255.0,
                    "{amount} over {dst}: {out} vs {want}"
                );
                worst_raw = worst_raw.max((blend(amount) - want).abs());
            }
        }
        // The correction matters: plain alpha is far off.
        assert!(worst_raw > 50.0 / 255.0, "{worst_raw}");
        let mut ui = Ui::new(10, 10);
        ui.fade_to_black(0.0);
        assert!(ui.is_empty());
        ui.fade_to_black(0.5);
        assert_eq!(ui.quad_count(), 1);
    }

    #[test]
    fn quad_index_pattern() {
        assert_eq!(quad_indices(2), [0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7]);
        assert!(quad_indices(0).is_empty());
    }
}
