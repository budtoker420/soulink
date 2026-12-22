//! Armour as it lies on the floor and is pictured in the inventory, a
//! model for each base ([`crate::gear`]) that goes on the head, shoulders,
//! chest, hands, waist, legs or feet.
//!
//! Each rests on y = 0 about the origin, its front (or its foot, if it
//! lies on its back) to -Z.

use super::*;
use crate::items::Slot;

/// Builds `base`, which is a piece of armour.
pub(super) fn build(base: Base, art: &mut Art) {
    match base.def().piece {
        Piece::Armour(Slot::Head) => helm(art),
        Piece::Armour(Slot::Hands) => gauntlets(art),
        Piece::Armour(Slot::Waist) => belt(art),
        Piece::Armour(Slot::Legs | Slot::Feet) => boots(art),
        _ => cuirass(art),
    }
}

/// How `base` is shown.
pub(super) fn look(base: Base) -> Look {
    Look::plain(match base.def().piece {
        Piece::Armour(Slot::Head | Slot::Legs | Slot::Feet) => IconView::STOOD,
        _ => IconView::LAID,
    })
}
