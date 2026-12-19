//! Painted detail for props, weapons and loot: one picture, cut into
//! patches that the models lay over their parts (see `models::kit::Patch`).

use super::*;

/// Painted detail for props, weapons and loot. Not painted yet: plain wood
/// stands in.
pub fn gear() -> Image {
    wood()
}
