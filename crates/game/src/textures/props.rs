//! The props sheet: one picture for the woodwork that stands about the
//! dungeon, cut into patches that the models in `models::furniture` lay
//! over their parts. Keep each patch's [`Rect`](super::Rect) here, beside
//! the painter, as the gear sheet does.

use engine::Image;

/// The props sheet. A stand-in until the woodwork is painted.
pub fn props() -> Image {
    super::wood()
}
