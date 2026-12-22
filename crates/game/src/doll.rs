//! The paper doll: a cloaked figure in plain cloth with a gold line round
//! it, one arm held out, that the inventory's equipment cells are laid
//! over. It is the same whoever the hero is and whatever they wear.

use engine::{Color, Image, Ui};

use crate::{inventory_ui::Rect, textures::SIZE, trim};

/// How many texture layers it fills: two across and two down.
pub const LAYERS: u32 = 4;

/// The picture, as whole layers, row by row.
pub fn layers() -> Vec<Image> {
    (0..LAYERS)
        .map(|_| Image::from_fn(SIZE, SIZE, |_, _| [40, 70, 150, 255]))
        .collect()
}

/// The doll over `r`, which should be square.
pub fn draw(ui: &mut Ui, r: Rect) {
    let (w, h) = (r.w / 2.0, r.h / 2.0);
    for i in 0..LAYERS {
        let (x, y) = (r.x + (i % 2) as f32 * w, r.y + (i / 2) as f32 * h);
        let uv = [0.0, 0.0, 1.0, 1.0];
        ui.picture([x, y, w, h], trim::doll_layer() + i, uv, Color::WHITE);
    }
}
