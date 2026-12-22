//! Dressing the menus: boards, leather, iron and bronze laid from the
//! painted pieces of [`crate::textures::panels`], so that a panel, a plate,
//! a cell and a button look the same on every screen.
//!
//! Everything takes a pixel scale `k`: a pixel of the 1280 x 720 design is
//! `k` of the window's.

use engine::{Color, Ui};

use crate::{
    icon_sheet,
    inventory_ui::Rect,
    textures::{
        SIZE, layer,
        panels::{self, PLANKS, Piece},
    },
};

/// Texels of the trim sheet to a pixel of the design.
const FINE: f32 = 2.0;
/// The tint that takes the leather finish down to the dark of a plate.
const LEATHER_TINT: Color = Color::rgb8(116, 112, 118);
/// How tall one board stands, in pixels of the design.
const BOARD: f32 = 26.0;

/// The menus' layers follow the pictures of things.
fn first_layer() -> u32 {
    layer::COUNT + icon_sheet::layer_count() as u32
}

/// The first of the figure's layers ([`crate::figure`]), which follow.
pub(crate) fn figure_layer() -> u32 {
    first_layer() + panels::LAYERS
}

/// The first of the doll's layers ([`crate::doll`]), after those.
pub(crate) fn doll_layer() -> u32 {
    figure_layer() + crate::figure::LAYERS
}

/// The first of the marks' layers ([`crate::etching`]), after those.
pub(crate) fn mark_layer() -> u32 {
    doll_layer() + crate::doll::LAYERS
}

/// How many layers there are in all.
#[cfg(test)]
fn layer_count() -> u32 {
    mark_layer() + crate::etching::layer_count()
}

/// A part of the trim sheet, in texels, over `r`.
fn cut(ui: &mut Ui, r: Rect, x: f32, y: f32, w: f32, h: f32, tint: Color) {
    let s = SIZE as f32;
    ui.picture(
        [r.x, r.y, r.w, r.h],
        first_layer() + 1,
        [x / s, y / s, (x + w) / s, (y + h) / s],
        tint,
    );
}

/// The whole of `p` stretched over `r`.
pub(crate) fn whole(ui: &mut Ui, p: Piece, r: Rect, tint: Color) {
    cut(ui, r, p.x as f32, p.y as f32, p.w as f32, p.h as f32, tint);
}

/// `p` centred on (`x`, `y`) at its own size.
pub(crate) fn at(ui: &mut Ui, p: Piece, x: f32, y: f32, k: f32, tint: Color) {
    let (w, h) = (p.w as f32 / FINE * k, p.h as f32 / FINE * k);
    whole(ui, p, Rect::new(x - w / 2.0, y - h / 2.0, w, h), tint);
}

/// `p` laid round `r`: its corners as they are, its edges repeated between
/// them, and its middle stretched if `filled`. A rectangle too small for
/// the corners squeezes them.
pub(crate) fn laid(ui: &mut Ui, p: Piece, r: Rect, k: f32, tint: Color, filled: bool) {
    if r.w <= 0.0 || r.h <= 0.0 {
        return;
    }
    let (px, py, c) = (p.x as f32, p.y as f32, p.cut as f32);
    let (pw, ph) = (p.w as f32, p.h as f32);
    let (mw, mh) = (pw - 2.0 * c, ph - 2.0 * c);
    let size = c / FINE * k;
    let (cw, ch) = (size.min(r.w / 2.0), size.min(r.h / 2.0));
    let (x0, y0, x1, y1) = (r.x, r.y, r.right() - cw, r.bottom() - ch);
    for (x, u) in [(x0, 0.0), (x1, pw - c)] {
        for (y, v) in [(y0, 0.0), (y1, ph - c)] {
            cut(ui, Rect::new(x, y, cw, ch), px + u, py + v, c, c, tint);
        }
    }
    let (left, top) = (x0 + cw, y0 + ch);
    // The repeats are stretched a touch so that a whole number of them fit.
    let fit = |room: f32, one: f32| {
        let n = (room / one).round().max(1.0);
        (n as u32, room / n)
    };
    if x1 > left {
        let (n, step) = fit(x1 - left, mw / FINE * k);
        for i in 0..n {
            let x = left + i as f32 * step;
            for (y, v) in [(y0, 0.0), (y1, ph - c)] {
                cut(ui, Rect::new(x, y, step, ch), px + c, py + v, mw, c, tint);
            }
        }
    }
    if y1 > top {
        let (n, step) = fit(y1 - top, mh / FINE * k);
        for i in 0..n {
            let y = top + i as f32 * step;
            for (x, u) in [(x0, 0.0), (x1, pw - c)] {
                cut(ui, Rect::new(x, y, cw, step), px + u, py + c, c, mh, tint);
            }
        }
    }
    if filled && x1 > left && y1 > top {
        let r = Rect::new(left, top, x1 - left, y1 - top);
        cut(ui, r, px + c, py + c, mw, mh, tint);
    }
}

/// `r` covered in a finish that tiles, at a texel to a pixel of the design.
/// Where it starts depends on where `r` is, so no two plates match.
fn covered(ui: &mut Ui, r: Rect, finish: u32, k: f32, tint: Color) {
    let s = SIZE as f32 * k;
    let (u, v) = (r.x * 1.37 / s, r.y * 1.61 / s);
    ui.picture(
        [r.x, r.y, r.w, r.h],
        finish,
        [u, v, u + r.w / s, v + r.h / s],
        tint,
    );
}

/// A soft shadow round `r`, reaching `out` pixels of the design past it.
pub(crate) fn shadow(ui: &mut Ui, r: Rect, out: f32, k: f32, dark: f32) {
    let tint = Color::rgb8(255, 255, 255).with_alpha(dark);
    laid(ui, panels::SHADOW, r.inset(-out * k), k, tint, true);
}

/// A pool of light of `color` filling `r`.
pub(crate) fn pool(ui: &mut Ui, r: Rect, color: Color) {
    whole(ui, panels::POOL, r, color);
}

/// A cheap, stable hash, for which board goes where.
fn hash(a: u32, b: u32) -> u32 {
    let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0xC2B2_AE3D);
    h ^ (h >> 13)
}

/// Old boards nailed edge to edge over `r`: lengths of plank with staggered
/// joints, each cut from its own place and a little lighter or darker.
pub(crate) fn boards(ui: &mut Ui, r: Rect, k: f32) {
    let planks = first_layer();
    let tall = BOARD * k;
    let rows = (r.h / tall).ceil() as u32;
    let dark = Color::rgb8(9, 7, 5);
    for row in 0..rows {
        let y = r.y + row as f32 * tall;
        let h = tall.min(r.bottom() - y);
        let mut x = r.x - (hash(row, 99) % 220) as f32 * k;
        let mut col = 0;
        while x < r.right() {
            let cut = hash(row, col);
            let len = (230 + cut % 190) as f32 * k;
            let (x0, x1) = (x.max(r.x), (x + len).min(r.right()));
            let starts = x;
            x += len;
            col += 1;
            if x1 <= x0 {
                continue;
            }
            // Stay clear of the plank's neighbours, a texel each side.
            let plank = (cut >> 8) % PLANKS;
            let v = |t: f32| (plank as f32 + t) / PLANKS as f32;
            let along = |x: f32| (cut >> 16) as f32 / 65536.0 + (x - starts) / (230.0 * k);
            let tone = 122 + (cut >> 5) % 34;
            ui.picture(
                [x0, y, x1 - x0, h],
                planks,
                [along(x0), v(0.03), along(x1), v(0.03 + 0.94 * h / tall)],
                Color::rgb8(tone as u8, tone as u8, (tone - 4) as u8),
            );
            // The joint, and the nail each side of it.
            if starts > r.x && starts < r.right() {
                ui.rect(starts, y, k, h, dark.with_alpha(0.8));
                if h == tall {
                    for nail in [starts - 7.0 * k, starts + 8.0 * k] {
                        ui.rect(nail, y + 12.0 * k, 2.0 * k, 2.0 * k, dark);
                    }
                }
            }
        }
    }
}

/// A plate of dark leather bound in worn bronze.
pub(crate) fn plate(ui: &mut Ui, r: Rect, k: f32) {
    shadow(ui, r, 5.0, k, 0.5);
    covered(ui, r, layer::LEATHER, k, LEATHER_TINT);
    laid(ui, panels::PLATE, r, k, Color::rgb8(255, 255, 255), false);
}

/// The worked-iron frame laid round `r`, standing a little proud of it.
pub(crate) fn frame(ui: &mut Ui, r: Rect, k: f32) {
    let r = r.inset(-3.0 * k);
    laid(ui, panels::FRAME, r, k, Color::rgb8(255, 255, 255), false);
}

/// A sunken well filling `r`.
pub(crate) fn well(ui: &mut Ui, r: Rect, k: f32) {
    laid(ui, panels::WELL, r, k, Color::rgb8(255, 255, 255), true);
}

/// A metal rim of `color` just inside `r`, with a breath of its light.
pub(crate) fn rim(ui: &mut Ui, r: Rect, k: f32, color: Color) {
    laid(ui, panels::RIM, r, k, color, false);
}

/// A raised bronze button filling `r`, brighter when `lit`.
pub(crate) fn button(ui: &mut Ui, r: Rect, k: f32, lit: bool) {
    let tint = if lit {
        Color::rgb8(255, 250, 235)
    } else {
        Color::rgb8(166, 160, 152)
    };
    laid(ui, panels::BUTTON, r, k, tint, true);
}

/// A small sunken box edged in `edge`, for a number or a word.
pub(crate) fn slot(ui: &mut Ui, r: Rect, k: f32, edge: Color) {
    well(ui, r, k);
    ui.rect_outline(r.x, r.y, r.w, r.h, k, edge);
}

/// The lit frame round what is chosen: `r` is what it goes round.
pub(crate) fn chosen(ui: &mut Ui, r: Rect, k: f32, color: Color) {
    laid(ui, panels::CHOSEN, r.inset(-4.0 * k), k, color, false);
}

/// A rule `w` wide centred on (`cx`, `y`), thinning away to its ends.
pub(crate) fn rule(ui: &mut Ui, cx: f32, y: f32, w: f32, k: f32, color: Color) {
    let p = panels::RULE;
    let (px, py, pw, ph) = (p.x as f32, p.y as f32, p.w as f32, p.h as f32);
    let h = ph / FINE * k;
    let top = y - h / 2.0;
    // The lozenge as it is; the lines stretched to either side of it.
    let middle = 24.0;
    let line = (pw - middle) / 2.0;
    let mw = middle / FINE * k;
    let side = (w - mw) / 2.0;
    let (x0, x1) = (cx - w / 2.0, cx + mw / 2.0);
    cut(ui, Rect::new(x0, top, side, h), px, py, line, ph, color);
    let r = Rect::new(cx - mw / 2.0, top, mw, h);
    cut(ui, r, px + line, py, middle, ph, color);
    let from = px + line + middle;
    cut(ui, Rect::new(x1, top, side, h), from, py, line, ph, color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_layers_are_where_the_screens_look_for_them() {
        let all = crate::textures::all_with_pictures();
        assert_eq!(all.len() as u32, layer_count());
        // The most a texture array may hold everywhere the game runs.
        assert!(all.len() <= 256, "{} layers", all.len());
        let sheet = &all[first_layer() as usize + 1];
        assert_eq!(sheet.pixels, panels::trim().pixels);
    }

    #[test]
    fn a_frame_fits_any_size() {
        let k = 1.0;
        for (w, h) in [(300.0, 200.0), (40.0, 40.0), (9.0, 5.0), (0.0, 4.0)] {
            let mut ui = Ui::new(1280, 720);
            laid(
                &mut ui,
                panels::FRAME,
                Rect::new(20.0, 20.0, w, h),
                k,
                Color::rgb8(255, 255, 255),
                true,
            );
            assert_eq!(ui.is_empty(), w == 0.0, "{w} x {h}");
        }
    }
}
