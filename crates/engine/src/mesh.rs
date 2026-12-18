//! CPU-side mesh data in the renderer's vertex format.

use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3};

/// One vertex of a static, textured, lit mesh.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    /// Colour multiplied into the texture (linear RGB).
    pub tint: [f32; 3],
    /// Which layer of the texture array to sample.
    pub layer: u32,
}

impl Vertex {
    pub const ATTRIBUTES: [wgpu::VertexAttribute; 5] = wgpu::vertex_attr_array![
        0 => Float32x3,
        1 => Float32x3,
        2 => Float32x2,
        3 => Float32x3,
        4 => Uint32,
    ];

    pub fn layout() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &Self::ATTRIBUTES,
        }
    }
}

/// An indexed triangle list.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MeshData {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

impl MeshData {
    /// Adds a quad from four corners in counter-clockwise order as seen from
    /// the side it faces, with UVs `uvs` matching the corners.
    pub fn push_quad(
        &mut self,
        corners: [Vec3; 4],
        uvs: [Vec2; 4],
        normal: Vec3,
        tint: Vec3,
        layer: u32,
    ) {
        let base = self.vertices.len() as u32;
        for (p, uv) in corners.iter().zip(uvs) {
            self.vertices.push(Vertex {
                position: p.to_array(),
                normal: normal.to_array(),
                uv: uv.to_array(),
                tint: tint.to_array(),
                layer,
            });
        }
        self.indices
            .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    pub fn quad_count(&self) -> usize {
        self.indices.len() / 6
    }

    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quad_adds_four_vertices_two_triangles() {
        let mut m = MeshData::default();
        m.push_quad(
            [Vec3::ZERO, Vec3::X, Vec3::ONE, Vec3::Y],
            [Vec2::ZERO; 4],
            Vec3::Z,
            Vec3::ONE,
            2,
        );
        m.push_quad(
            [Vec3::ZERO, Vec3::X, Vec3::ONE, Vec3::Y],
            [Vec2::ZERO; 4],
            Vec3::Z,
            Vec3::ONE,
            2,
        );
        assert_eq!(m.vertices.len(), 8);
        assert_eq!(m.indices[6..], [4, 5, 6, 4, 6, 7]);
        assert_eq!(m.quad_count(), 2);
    }

    #[test]
    fn vertex_is_tightly_packed() {
        assert_eq!(std::mem::size_of::<Vertex>(), 48);
    }
}
