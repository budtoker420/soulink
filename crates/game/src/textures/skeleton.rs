//! The skeleton's skin: one picture, cut into patches that the model lays over its
//! parts (see `models::kit::Patch`).

use super::*;

/// The skeleton's skin. Not painted yet: plain bone stands in.
pub fn skeleton_skin() -> Image {
    bone()
}
