//! The paper doll: a hooded, cloaked figure carved like the marks
//! ([`crate::relief`]), one arm held out, that the inventory's equipment
//! cells are laid over. It is the same whoever the hero is and whatever they
//! wear. [`figure`] holds the drawing.

mod figure;

use engine::{Color, Image, Ui};

use crate::{inventory_ui::Rect, relief, textures::SIZE, trim};

/// How many texture layers it fills: two across and two down.
pub const LAYERS: u32 = 4;
/// Texels round each layer that repeat its neighbour's, so that smoothing
/// across the joins has what it needs on both sides.
const SHARED: u32 = 4;
/// Texels of the picture itself across one layer.
const INNER: u32 = SIZE - 2 * SHARED;
/// The side of the square the figure is drawn in: a unit is a pixel of the
/// 1280 x 720 design.
const SIDE: f32 = 372.0;
/// Units to a texel.
const TEXEL: f32 = SIDE / (2 * INNER) as f32;

/// The picture, as whole layers, row by row.
pub fn layers() -> Vec<Image> {
    let pieces = &figure::pieces();
    std::thread::scope(|scope| {
        let hands: Vec<_> = (0..LAYERS)
            .map(|i| {
                let from = [i % 2, i / 2].map(|tile| (tile * INNER) as i32 - SHARED as i32);
                scope.spawn(move || relief::carve_part(pieces, SIDE, TEXEL, SIZE, from))
            })
            .collect();
        hands
            .into_iter()
            .map(|h| h.join().expect("carving the doll panicked"))
            .collect()
    })
}

/// The doll over `r`, which should be square.
pub fn draw(ui: &mut Ui, r: Rect) {
    let (w, h) = (r.w / 2.0, r.h / 2.0);
    let (lo, hi) = (
        SHARED as f32 / SIZE as f32,
        (SIZE - SHARED) as f32 / SIZE as f32,
    );
    for i in 0..LAYERS {
        let (x, y) = (r.x + (i % 2) as f32 * w, r.y + (i / 2) as f32 * h);
        let uv = [lo, lo, hi, hi];
        ui.picture([x, y, w, h], trim::doll_layer() + i, uv, Color::WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How solid the picture is at a point of the outlines' square.
    fn alpha(layers: &[Image], x: f32, y: f32) -> u8 {
        let (tx, ty) = ((x / TEXEL) as u32, (y / TEXEL) as u32);
        let (col, row) = (tx / INNER, ty / INNER);
        layers[(row * 2 + col) as usize].get(tx % INNER + SHARED, ty % INNER + SHARED)[3]
    }

    #[test]
    fn it_is_a_whole_figure_clear_of_the_picture_s_edge() {
        let layers = layers();
        assert_eq!(layers.len(), LAYERS as usize);
        for i in 0..SIDE as u32 {
            let i = i as f32 + 0.5;
            for (x, y) in [(i, 0.4), (i, SIDE - 0.4), (0.4, i), (SIDE - 0.4, i)] {
                assert_eq!(alpha(&layers, x, y), 0, "cut off at {x}, {y}");
            }
        }
        // One piece, with nothing missing in the middle of it.
        for y in 10..240 {
            assert_eq!(alpha(&layers, 187.0, y as f32), 255, "a hole at {y}");
        }
    }

    #[test]
    fn its_layers_agree_where_they_meet() {
        let layers = layers();
        for t in 0..SIZE {
            for s in 0..2 * SHARED {
                let (near, far) = (INNER + s, s);
                for (a, b) in [(0, 1), (2, 3)] {
                    assert_eq!(layers[a].get(near, t), layers[b].get(far, t));
                }
                for (a, b) in [(0, 2), (1, 3)] {
                    assert_eq!(layers[a].get(t, near), layers[b].get(t, far));
                }
            }
        }
    }

    #[test]
    fn it_has_a_part_under_every_cell_worn_on_the_body() {
        use crate::{
            inventory_ui::{DESIGN_H, DESIGN_W, DOLL_PICTURE, Layout},
            items::Slot,
        };
        let layers = layers();
        let l = Layout::new(DESIGN_W, DESIGN_H);
        for slot in Slot::ALL {
            let cell = l.equipment[slot.index()];
            let steps = 0..cell.w as u32;
            let solid = steps
                .clone()
                .flat_map(|x| steps.clone().map(move |y| (x, y)))
                .filter(|&(x, y)| {
                    let (x, y) = (
                        cell.x - DOLL_PICTURE.x + x as f32,
                        cell.y - DOLL_PICTURE.y + y as f32,
                    );
                    let inside = (0.0..SIDE).contains(&x) && (0.0..SIDE).contains(&y);
                    inside && alpha(&layers, x, y) == 255
                })
                .count() as f32
                / (cell.w * cell.w);
            let on_the_body = !matches!(
                slot,
                Slot::Neck | Slot::RingLeft | Slot::RingRight | Slot::Trinket | Slot::OffHand
            );
            if on_the_body {
                assert!(solid > 0.2, "{slot:?} is over {solid} of the doll");
            }
        }
    }
}
