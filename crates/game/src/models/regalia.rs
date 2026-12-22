//! Everything worn or carried that is neither a weapon nor armour, as it
//! lies on the floor and is pictured in the inventory: shields, foci, what
//! goes on the back, and jewellery, a model for each base
//! ([`crate::gear`]).
//!
//! Each rests on y = 0 about the origin, its front (or its foot, if it
//! lies on its back) to -Z.

use super::*;
use crate::items::{BackKind, OffHandKind};

/// Builds `base`, which is not a piece of armour.
pub(super) fn build(base: Base, art: &mut Art) {
    match base.def().piece {
        Piece::OffHand(OffHandKind::Focus) => focus(art),
        Piece::OffHand(_) => shield(art),
        Piece::Back(BackKind::Cloak) => cloak(art),
        Piece::Back(BackKind::Quiver) => quiver(art),
        Piece::Amulet => amulet(art),
        Piece::Ring => ring(art),
        Piece::Trinket | Piece::Armour(_) => trinket(art),
    }
}

/// How `base` is shown.
pub(super) fn look(base: Base) -> Look {
    match base.def().piece {
        Piece::OffHand(OffHandKind::Focus) => {
            Look::lit(Model::FocusEyes, Vec3::ZERO, IconView::STOOD)
        }
        Piece::Amulet => Look::lit(Model::Gem, AMULET_GEM, IconView::LAID),
        Piece::Ring => Look::lit(Model::Gem, RING_GEM, IconView::LAID),
        Piece::Trinket => Look::lit(Model::Gem, TRINKET_GEM, IconView::LAID),
        _ => Look::plain(IconView::LAID),
    }
}
