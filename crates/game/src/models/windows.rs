//! The glazing of a lit window in one of the Town's houses: one flat pane,
//! drawn glowing over the window in the house front (see
//! `town_mesh::draw_windows`).

use super::*;

/// A pane one unit wide and one high, standing on y = 0 about the Y axis in
/// the plane z = 0 and facing -Z, the whole of the window picture over it.
/// Its colour is all the glow's.
pub(super) fn window_pane(art: &mut Art) {
    art.mesh.push_quad(
        [
            Vec3::new(0.5, 0.0, 0.0),
            Vec3::new(-0.5, 0.0, 0.0),
            Vec3::new(-0.5, 1.0, 0.0),
            Vec3::new(0.5, 1.0, 0.0),
        ],
        [
            Vec2::new(0.0, 1.0),
            Vec2::new(1.0, 1.0),
            Vec2::new(1.0, 0.0),
            Vec2::new(0.0, 0.0),
        ],
        Vec3::NEG_Z,
        Vec3::ONE,
        layer::WINDOW,
    );
}
