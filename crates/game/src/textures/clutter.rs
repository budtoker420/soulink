//! The clutter sheet: one picture for what gathers in the dungeon (the
//! cobwebs, the dust, the rubble, the urn), cut into patches that the
//! models in `models::clutter` lay over their parts. Keep each patch's
//! [`Rect`](super::Rect) here, beside the painter, as the gear sheet does.
//!
//! This is the one layer whose alpha matters: where it is low, the
//! renderer draws nothing, which is how a cobweb is seen through.

use engine::Image;

/// The clutter sheet. A stand-in until the clutter is painted.
pub fn clutter() -> Image {
    super::plain()
}
