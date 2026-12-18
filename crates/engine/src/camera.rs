//! First-person perspective camera.
//!
//! World axes: +X east, +Y up, +Z south. Yaw 0 looks north (-Z) and yaw
//! grows clockwise seen from above, so yaw +90 degrees looks east (+X).

use glam::{Mat4, Vec3};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    pub position: Vec3,
    /// Radians, 0 = north (-Z), positive turns right.
    pub yaw: f32,
    /// Radians, positive looks up.
    pub pitch: f32,
    /// Vertical field of view in radians.
    pub fov_y: f32,
    pub near: f32,
    pub far: f32,
}

impl Camera {
    /// Unit vector the camera looks along.
    pub fn forward(&self) -> Vec3 {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        Vec3::new(sy * cp, sp, -cy * cp)
    }

    /// Unit vector to the camera's right, level with the ground.
    pub fn right(&self) -> Vec3 {
        let (sy, cy) = self.yaw.sin_cos();
        Vec3::new(cy, 0.0, sy)
    }

    pub fn view(&self) -> Mat4 {
        glam::camera::rh::view::look_to_mat4(self.position, self.forward(), Vec3::Y)
    }

    /// wgpu-style projection (depth 0..1).
    pub fn projection(&self, aspect: f32) -> Mat4 {
        // wgpu clip space matches the DirectX convention: depth 0..1, Y up.
        glam::camera::rh::proj::directx::perspective(
            self.fov_y,
            aspect.max(1e-3),
            self.near,
            self.far,
        )
    }

    pub fn view_proj(&self, aspect: f32) -> Mat4 {
        self.projection(aspect) * self.view()
    }
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            position: Vec3::ZERO,
            yaw: 0.0,
            pitch: 0.0,
            fov_y: 70f32.to_radians(),
            near: 0.05,
            far: 64.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn axes() {
        let mut c = Camera::default();
        assert!((c.forward() - Vec3::NEG_Z).length() < 1e-6);
        assert!((c.right() - Vec3::X).length() < 1e-6);
        c.yaw = 90f32.to_radians();
        assert!((c.forward() - Vec3::X).length() < 1e-6);
        assert!((c.right() - Vec3::Z).length() < 1e-6);
    }

    #[test]
    fn point_ahead_projects_to_centre() {
        let c = Camera {
            position: Vec3::new(1.0, 0.5, 1.0),
            ..Default::default()
        };
        let p = c
            .view_proj(16.0 / 9.0)
            .project_point3(Vec3::new(1.0, 0.5, -3.0));
        assert!(p.x.abs() < 1e-5 && p.y.abs() < 1e-5);
        assert!(p.z > 0.0 && p.z < 1.0);
    }
}
