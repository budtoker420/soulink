//! Old woodwork that stands about the dungeon and can be smashed: the
//! barrel, the crate, the table, the chair and the bookshelf, and the heap
//! of broken boards any of them leaves behind.
//!
//! Each stands on y = 0 about the origin. What [`crate::decor`] relies on:
//! a piece fits inside the circle of its [`crate::decor::PropKind::radius`]
//! about the origin as near as its shape allows, and the shelf has its back
//! on the wall plane z = 0.

use super::*;

/// Rough stand-in timber, until each piece is modelled.
const TIMBER: Mat = Mat::new(layer::WOOD, 0.8, 0.72, 0.62);

/// A banded barrel standing on end: about 0.34 across and 0.44 tall.
pub(super) fn barrel(art: &mut Art) {
    art.block(
        Vec3::new(-0.17, 0.0, -0.17),
        Vec3::new(0.17, 0.44, 0.17),
        TIMBER,
    );
}

/// A nailed crate: about 0.4 across and 0.34 tall.
pub(super) fn crate_box(art: &mut Art) {
    art.block(
        Vec3::new(-0.2, 0.0, -0.2),
        Vec3::new(0.2, 0.34, 0.2),
        TIMBER,
    );
}

/// A table: about 0.62 by 0.44 and 0.3 tall.
pub(super) fn table(art: &mut Art) {
    art.block(
        Vec3::new(-0.31, 0.26, -0.22),
        Vec3::new(0.31, 0.3, 0.22),
        TIMBER,
    );
}

/// A chair, its back to +Z: seat about 0.2 up, back to 0.44.
pub(super) fn chair(art: &mut Art) {
    art.block(
        Vec3::new(-0.11, 0.0, -0.11),
        Vec3::new(0.11, 0.2, 0.11),
        TIMBER,
    );
    art.block(
        Vec3::new(-0.11, 0.2, 0.08),
        Vec3::new(0.11, 0.44, 0.11),
        TIMBER,
    );
}

/// A bookshelf against the wall plane z = 0: about 0.7 wide, 0.2 deep and
/// 0.9 tall.
pub(super) fn shelf(art: &mut Art) {
    art.block(
        Vec3::new(-0.35, 0.0, -0.2),
        Vec3::new(0.35, 0.9, 0.0),
        TIMBER,
    );
}

/// Broken boards in a low heap: within about 0.3 of the origin and 0.1
/// tall.
pub(super) fn planks(art: &mut Art) {
    art.block(
        Vec3::new(-0.25, 0.0, -0.06),
        Vec3::new(0.25, 0.03, 0.06),
        TIMBER,
    );
}
