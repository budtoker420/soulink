//! What gathers in a dungeon nobody keeps: cobwebs, dust, fallen stone and
//! old bones, and the clay urn with the shards it leaves when smashed.
//!
//! The cobwebs and the dust are built against walls: see each one's place
//! on [`Model`]. The rest lie or stand on y = 0 about the origin.

use super::*;

/// Rough stand-in finishes, until each piece is modelled.
const CLAY: Mat = Mat::new(layer::PLAIN, 0.45, 0.3, 0.2);
const STONE: Mat = Mat::new(layer::WALL, 0.8, 0.8, 0.8);
const WEB: Mat = Mat::new(layer::PLAIN, 0.5, 0.5, 0.48);

/// A tall urn: about 0.26 across and 0.36 tall.
pub(super) fn urn(art: &mut Art) {
    art.block(
        Vec3::new(-0.13, 0.0, -0.13),
        Vec3::new(0.13, 0.36, 0.13),
        CLAY,
    );
}

/// Clay shards: within about 0.25 of the origin, lying flat.
pub(super) fn shards(art: &mut Art) {
    art.block(
        Vec3::new(-0.08, 0.0, -0.05),
        Vec3::new(0.08, 0.02, 0.05),
        CLAY,
    );
}

/// A web across a top corner: see [`Model::CobwebCorner`]. It reaches
/// about 0.5 along each wall and 0.5 down from the ceiling.
pub(super) fn cobweb_corner(art: &mut Art) {
    let p = Vec3::new;
    art.sheet(
        &[p(0.5, 1.5, 0.0), p(0.0, 1.5, -0.5), p(0.0, 1.0, 0.0)],
        WEB,
        WEB,
    );
}

/// A web under the ceiling along a wall: see [`Model::CobwebSpan`]. About
/// 0.9 wide, hanging 0.35 down the wall and reaching 0.35 out.
pub(super) fn cobweb_span(art: &mut Art) {
    let p = Vec3::new;
    art.sheet(
        &[
            p(-0.45, 1.5, -0.35),
            p(0.45, 1.5, -0.35),
            p(0.45, 1.15, 0.0),
            p(-0.45, 1.15, 0.0),
        ],
        WEB,
        WEB,
    );
}

/// Fallen stones: within about 0.3 of the origin and 0.15 tall.
pub(super) fn rubble(art: &mut Art) {
    art.block(
        Vec3::new(-0.15, 0.0, -0.12),
        Vec3::new(0.15, 0.1, 0.12),
        STONE,
    );
}

/// Old bones: within about 0.3 of the origin and 0.12 tall.
pub(super) fn bones(art: &mut Art) {
    art.block(
        Vec3::new(-0.2, 0.0, -0.03),
        Vec3::new(0.2, 0.04, 0.03),
        Mat::new(layer::BONE, 0.8, 0.76, 0.66),
    );
}

/// A drift of dust against a wall: see [`Model::Dust`]. About 0.9 wide,
/// 0.08 up the wall and thinning to nothing 0.3 out.
pub(super) fn dust(art: &mut Art) {
    let p = Vec3::new;
    art.quad(
        [
            p(0.45, 0.0, -0.3),
            p(-0.45, 0.0, -0.3),
            p(-0.45, 0.08, 0.0),
            p(0.45, 0.08, 0.0),
        ],
        STONE,
    );
}
