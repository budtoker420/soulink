//! Meshes for the things that move or stand in the dungeon, built in code.
//!
//! Model space: the origin is on the ground between the feet, +Y is up, and
//! the model faces -Z (the same way a player with yaw 0 faces: north). One
//! unit is one tile; the ceiling is 1.5 up and the player's eyes are at 0.62.

use engine::{
    MeshData,
    glam::{Vec2, Vec3},
};

use crate::textures::layer;

/// Everything that has a model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Model {
    /// The common enemy: a walking skeleton.
    Skeleton,
    /// A faster, hunched enemy.
    Ghoul,
    /// A sub-boss: big and heavy.
    Brute,
    /// A layer's boss.
    Lord,
    /// A treasure chest.
    Chest,
    /// The player's sword, as held in first person.
    Sword,
}

impl Model {
    pub const ALL: [Model; 6] = [
        Model::Skeleton,
        Model::Ghoul,
        Model::Brute,
        Model::Lord,
        Model::Chest,
        Model::Sword,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Model::Skeleton => "skeleton",
            Model::Ghoul => "ghoul",
            Model::Brute => "brute",
            Model::Lord => "lord",
            Model::Chest => "chest",
            Model::Sword => "sword",
        }
    }

    pub fn from_name(name: &str) -> Option<Model> {
        Model::ALL.into_iter().find(|m| m.name() == name)
    }
}

/// Adds an axis-aligned box spanning `min`..`max`, every face textured with
/// `layer` and multiplied by `tint`.
pub fn push_box(mesh: &mut MeshData, min: Vec3, max: Vec3, tint: Vec3, layer: u32) {
    let (a, b) = (min, max);
    let uvs = [
        Vec2::new(0.0, 1.0),
        Vec2::new(1.0, 1.0),
        Vec2::new(1.0, 0.0),
        Vec2::new(0.0, 0.0),
    ];
    // Each face: four corners counter-clockwise seen from outside, and its normal.
    let faces = [
        // +Z
        (
            [
                Vec3::new(a.x, a.y, b.z),
                Vec3::new(b.x, a.y, b.z),
                Vec3::new(b.x, b.y, b.z),
                Vec3::new(a.x, b.y, b.z),
            ],
            Vec3::Z,
        ),
        // -Z
        (
            [
                Vec3::new(b.x, a.y, a.z),
                Vec3::new(a.x, a.y, a.z),
                Vec3::new(a.x, b.y, a.z),
                Vec3::new(b.x, b.y, a.z),
            ],
            Vec3::NEG_Z,
        ),
        // +X
        (
            [
                Vec3::new(b.x, a.y, b.z),
                Vec3::new(b.x, a.y, a.z),
                Vec3::new(b.x, b.y, a.z),
                Vec3::new(b.x, b.y, b.z),
            ],
            Vec3::X,
        ),
        // -X
        (
            [
                Vec3::new(a.x, a.y, a.z),
                Vec3::new(a.x, a.y, b.z),
                Vec3::new(a.x, b.y, b.z),
                Vec3::new(a.x, b.y, a.z),
            ],
            Vec3::NEG_X,
        ),
        // +Y
        (
            [
                Vec3::new(a.x, b.y, b.z),
                Vec3::new(b.x, b.y, b.z),
                Vec3::new(b.x, b.y, a.z),
                Vec3::new(a.x, b.y, a.z),
            ],
            Vec3::Y,
        ),
        // -Y
        (
            [
                Vec3::new(a.x, a.y, a.z),
                Vec3::new(b.x, a.y, a.z),
                Vec3::new(b.x, a.y, b.z),
                Vec3::new(a.x, a.y, b.z),
            ],
            Vec3::NEG_Y,
        ),
    ];
    for (corners, normal) in faces {
        mesh.push_quad(corners, uvs, normal, tint, layer);
    }
}

/// Builds the mesh for `model`.
///
/// Placeholder: a plain box of roughly the right size for each.
pub fn build(model: Model) -> MeshData {
    let (half_width, height) = match model {
        Model::Skeleton => (0.18, 0.95),
        Model::Ghoul => (0.22, 0.75),
        Model::Brute => (0.34, 1.25),
        Model::Lord => (0.38, 1.4),
        Model::Chest => (0.3, 0.4),
        Model::Sword => (0.03, 0.6),
    };
    let mut mesh = MeshData::default();
    push_box(
        &mut mesh,
        Vec3::new(-half_width, 0.0, -half_width),
        Vec3::new(half_width, height, half_width),
        Vec3::new(0.8, 0.8, 0.75),
        layer::WALL,
    );
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip() {
        for m in Model::ALL {
            assert_eq!(Model::from_name(m.name()), Some(m));
        }
        assert_eq!(Model::from_name("dragon"), None);
    }

    #[test]
    fn every_model_builds_a_sane_mesh() {
        for m in Model::ALL {
            let mesh = build(m);
            assert!(!mesh.is_empty(), "{} is empty", m.name());
            assert_eq!(mesh.indices.len() % 3, 0);
            let n = mesh.vertices.len() as u32;
            assert!(mesh.indices.iter().all(|&i| i < n));
            for v in &mesh.vertices {
                let p = Vec3::from(v.position);
                assert!(p.is_finite());
                // Stands on the ground and fits under the ceiling, in one tile.
                assert!(p.y >= -1e-4 && p.y <= 1.5, "{} y {}", m.name(), p.y);
                assert!(p.x.abs() <= 0.5 && p.z.abs() <= 0.75, "{} at {p}", m.name());
                let normal = Vec3::from(v.normal);
                assert!((normal.length() - 1.0).abs() < 1e-3);
            }
        }
    }

    #[test]
    fn box_faces_point_outwards() {
        let mut mesh = MeshData::default();
        push_box(&mut mesh, Vec3::splat(-1.0), Vec3::ONE, Vec3::ONE, 0);
        assert_eq!(mesh.quad_count(), 6);
        for q in mesh.vertices.chunks(4) {
            let n = Vec3::from(q[0].normal);
            let [a, b, c] = [q[0], q[1], q[2]].map(|v| Vec3::from(v.position));
            // The face sits on the side its normal names, wound to match.
            assert!(a.dot(n) > 0.99);
            assert!((b - a).cross(c - a).normalize().dot(n) > 0.99);
        }
    }
}
