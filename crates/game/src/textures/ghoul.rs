//! The ghoul's skin: one picture, cut into patches that the model lays over its
//! parts (see `models::kit::Patch`).

use super::*;

/// The ghoul's skin. Not painted yet: plain flesh stands in.
pub fn ghoul_skin() -> Image {
    flesh()
}
