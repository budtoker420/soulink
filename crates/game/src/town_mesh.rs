//! Builds [Town] as it is seen (spec 4.1b): the ground of the square, the
//! fronts of the houses round it, the town's wall and its gate, all as one
//! static mesh, and the lit windows that glow in the house fronts. What
//! stands where is [`dungeon::town`]; what stands on the square (people,
//! stalls, lanterns) is drawn by [`crate::town_art`].
//!
//! World layout as everywhere: tile `(x, y)` covers `x..x+1` along world X
//! and `y..y+1` along world Z, +Y up. There is no ceiling: the town is
//! under the open sky.

use dungeon::TownPlan;
use engine::{
    MeshData, Scene,
    glam::{Vec2, Vec3},
};

use crate::{actors::ModelSet, textures::layer};

/// A lit window in a house front, glowing from inside.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Window {
    /// The middle of its pane, in world space, on the face of the house.
    pub pos: Vec3,
    /// Out of the house, into the square: a unit vector on the ground.
    pub facing: Vec2,
    /// Its width and height.
    pub size: Vec2,
}

/// The whole of the town that does not move, as one mesh.
pub fn build(plan: &TownPlan) -> MeshData {
    // Seam: bare ground and blank walls, until the town is built.
    const HEIGHT: f32 = 2.4;
    let mut mesh = MeshData::default();
    let floor = &plan.floor;
    let uv = [
        Vec2::new(0.0, 1.0),
        Vec2::new(1.0, 1.0),
        Vec2::new(1.0, 0.0),
        Vec2::new(0.0, 0.0),
    ];
    for y in 0..floor.height as i32 {
        for x in 0..floor.width as i32 {
            if plan.front(x, y).is_some() {
                continue;
            }
            let (fx, fz) = (x as f32, y as f32);
            mesh.push_quad(
                [
                    Vec3::new(fx, 0.0, fz + 1.0),
                    Vec3::new(fx + 1.0, 0.0, fz + 1.0),
                    Vec3::new(fx + 1.0, 0.0, fz),
                    Vec3::new(fx, 0.0, fz),
                ],
                uv,
                Vec3::Y,
                Vec3::ONE,
                layer::FLOOR,
            );
            // A blank wall on each side that is built on, facing in.
            let sides = [
                (
                    (0, -1),
                    Vec3::new(fx, 0.0, fz),
                    Vec3::new(fx + 1.0, 0.0, fz),
                ),
                (
                    (1, 0),
                    Vec3::new(fx + 1.0, 0.0, fz),
                    Vec3::new(fx + 1.0, 0.0, fz + 1.0),
                ),
                (
                    (0, 1),
                    Vec3::new(fx + 1.0, 0.0, fz + 1.0),
                    Vec3::new(fx, 0.0, fz + 1.0),
                ),
                (
                    (-1, 0),
                    Vec3::new(fx, 0.0, fz + 1.0),
                    Vec3::new(fx, 0.0, fz),
                ),
            ];
            for ((dx, dy), left, right) in sides {
                if plan.front(x + dx, y + dy).is_none() {
                    continue;
                }
                let along = right - left;
                let normal = Vec3::new(-along.z, 0.0, along.x).normalize();
                let up = Vec3::Y * HEIGHT;
                let uv = [
                    Vec2::new(0.0, HEIGHT),
                    Vec2::new(1.0, HEIGHT),
                    Vec2::new(1.0, 0.0),
                    Vec2::new(0.0, 0.0),
                ];
                mesh.push_quad(
                    [left, right, right + up, left + up],
                    uv,
                    normal,
                    Vec3::ONE,
                    layer::WALL,
                );
            }
        }
    }
    mesh
}

/// The lit windows of the houses round the square. Always the same.
pub fn windows(plan: &TownPlan) -> Vec<Window> {
    // Seam: none, until the town is built.
    let _ = plan;
    Vec::new()
}

/// Draws the glow of each lit window. `brightness` (0 to 1) scales it, for
/// fades.
pub fn draw_windows(
    scene: &mut Scene,
    models: &ModelSet,
    windows: &[Window],
    time: f32,
    brightness: f32,
) {
    // Seam: nothing, until the town is built.
    let _ = (scene, models, windows, time, brightness);
}
