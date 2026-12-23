//! Moving mesh instances: enemies, chests, the weapon in the player's hand;
//! plus this frame's extra point lights (magic bolts, wall torches).
//!
//! The game uploads a mesh once with [`Renderer::add_mesh`](crate::Renderer::add_mesh)
//! and gets a [`MeshId`]; every frame it fills a [`Scene`] with the instances
//! to draw. The renderer groups instances by mesh and draws each group with
//! one instanced draw call.
//!
//! Lights added with [`Scene::light`] are shaded exactly like the torch in
//! [`Lighting`](crate::Lighting) (same falloff, same wrapped diffuse, no
//! shadows) and added on top of it, for the static world and every instance.
//! Lights added with [`Scene::wall_light`] also stop at the wall they hang
//! on, so a torch does not shine through into the next corridor.
//! Instances added with [`Scene::draw_glow`] ignore all light and show their
//! own colours, still fogged with distance. Those added with
//! [`Scene::draw_fire`] are see-through light: a picture painted on black,
//! laid over whatever is behind it. Those added with
//! [`Scene::draw_shimmer`] are light on a thing already drawn: a band of
//! colour lying across it, or a wash over the whole of it, for what is
//! magic.
//!
//! Supported transforms: any finite affine transform (rotation, translation,
//! uniform or non-uniform scale, shear, mirroring). Normals use the
//! inverse-transpose, so they stay correct under non-uniform scale, and
//! mirrored transforms are drawn with the opposite winding so they are not
//! inside-out. Projective transforms (a bottom row other than 0, 0, 0, 1) are
//! not supported: they are drawn as if the bottom row were 0, 0, 0, 1.

use std::sync::atomic::{AtomicU32, Ordering};

use bytemuck::{Pod, Zeroable};
use glam::{Mat3, Mat4, Vec3, Vec4};

/// Largest tint channel accepted. Tints above 1 brighten (a hit flash, say);
/// anything beyond this is clamped to it.
pub const MAX_TINT: f32 = 8.0;

/// A mesh uploaded with [`Renderer::add_mesh`](crate::Renderer::add_mesh).
///
/// Ids stay valid until [`Renderer::clear_dynamic_meshes`](crate::Renderer::clear_dynamic_meshes)
/// is called or the renderer is dropped; drawing a stale id, or one from a
/// different renderer, draws nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MeshId(u32, u32);

impl MeshId {
    /// An id that never refers to a mesh, for "nothing loaded yet" slots.
    pub const INVALID: MeshId = MeshId(u32::MAX, 0);

    pub(crate) fn new(slot: u32, generation: u32) -> Self {
        Self(slot, generation)
    }

    pub(crate) fn slot(self) -> u32 {
        self.0
    }

    pub(crate) fn generation(self) -> u32 {
        self.1
    }
}

/// Hands out mesh-id generations unique across every renderer in the
/// process, so an id from one renderer (or from before a clear) never
/// matches another. Zero is never handed out.
pub(crate) fn next_generation() -> u32 {
    static NEXT: AtomicU32 = AtomicU32::new(1);
    loop {
        let g = NEXT.fetch_add(1, Ordering::Relaxed);
        if g != 0 {
            return g;
        }
    }
}

/// Most extra lights applied in one frame. If more are submitted, the ones
/// nearest the camera are used.
pub const MAX_LIGHTS: usize = 16;

/// Largest light colour channel accepted; brighter channels are clamped to it.
/// (The torch in a typical frame is around 14.)
pub const MAX_LIGHT_INTENSITY: f32 = 1000.0;

/// One instance in a [`Scene`], as accepted (tint already clamped).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Instance {
    pub mesh: MeshId,
    /// Model to world, or model to view space if `held`.
    pub transform: Mat4,
    pub tint: Vec3,
    /// Added with [`Scene::draw_held`]: fixed to the camera.
    pub held: bool,
    /// Added with [`Scene::draw_glow`]: unlit, shows its own colours.
    pub glow: bool,
    /// Added with [`Scene::draw_fire`]: unlit, and its colours are added to
    /// what is behind it. Always `glow` as well.
    pub fire: bool,
    /// Added with [`Scene::draw_shimmer`]: unlit light laid over the same
    /// mesh drawn solid at the same place. Always `glow` as well.
    pub shimmer: bool,
    /// A shimmer's band (see [`Scene::draw_shimmer`]); zero for anything
    /// else.
    pub band: Vec4,
}

/// How an instance takes the light: not at all but for `Lit`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shine {
    Lit,
    Glow,
    Fire,
    Shimmer,
}

/// An extra point light in a [`Scene`], as accepted (see [`Scene::light`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointLight {
    /// World-space position.
    pub position: Vec3,
    /// Linear RGB colour times intensity, each channel in `0..=MAX_LIGHT_INTENSITY`.
    pub color: Vec3,
    /// Distance at which the light fades to nothing; always positive.
    pub radius: f32,
    /// For a light hung on a wall ([`Scene::wall_light`]): the horizontal
    /// unit direction out of the wall into the room. Zero for a light that
    /// shines all round.
    pub facing: Vec3,
}

/// How far behind its own position, against its facing, a wall light
/// still reaches: enough to light the wall it hangs on, not enough to leak
/// through that wall onto whatever is on the far side. Must match
/// `WALL_LIGHT_BEHIND` in `shader.wgsl`.
pub const WALL_LIGHT_BEHIND: f32 = 0.5;

/// The moving things to draw this frame, and the extra lights. Filled by the
/// game every frame.
///
/// Instances with a non-finite transform or a NaN tint are dropped when
/// added; tint channels are clamped to `0..=MAX_TINT`. Invalid lights are
/// dropped too (see [`Scene::light`]).
#[derive(Debug, Clone, Default)]
pub struct Scene {
    instances: Vec<Instance>,
    lights: Vec<PointLight>,
    refused: usize,
}

impl Scene {
    pub fn new() -> Self {
        Self::default()
    }

    /// Removes every instance and light, keeping the memory for the next frame.
    pub fn clear(&mut self) {
        self.instances.clear();
        self.lights.clear();
        self.refused = 0;
    }

    /// True if there are no instances and no lights.
    pub fn is_empty(&self) -> bool {
        self.instances.is_empty() && self.lights.is_empty()
    }

    /// Number of instances accepted so far (world, glowing and held
    /// together). Lights are not counted; see [`Scene::light_count`].
    pub fn len(&self) -> usize {
        self.instances.len()
    }

    /// An extra point light for this frame, besides the torch in
    /// [`FrameParams`](crate::FrameParams): `color` is linear RGB intensity
    /// (values above 1 are brighter), `radius` is where it fades to nothing.
    /// Lights everything: the static world, world instances and held
    /// instances, with the same falloff and shading as the torch and no
    /// shadows. Glowing instances ignore it.
    ///
    /// Dropped without complaint: a non-finite position, colour or radius, a
    /// radius of zero or less, and a colour that is black once negative
    /// channels are clamped to zero. Channels above [`MAX_LIGHT_INTENSITY`]
    /// are clamped to it. At most [`MAX_LIGHTS`] are used per frame, the ones
    /// nearest the camera (earlier-submitted first on ties).
    ///
    /// A light's cost is per pixel, within the whole frame, so a few is cheap
    /// and sixteen everywhere is not free.
    pub fn light(&mut self, position: Vec3, color: Vec3, radius: f32) {
        self.push_light(position, color, radius, Vec3::ZERO);
    }

    /// A light hung on a wall, such as a torch: as [`Scene::light`], but it
    /// lights only what is in front of the wall. `facing` points out of the
    /// wall into the room; only its horizontal part counts. Surfaces more
    /// than [`WALL_LIGHT_BEHIND`] behind `position` along `facing` get none
    /// of it, so it never shows through the wall it hangs on (there are no
    /// shadows otherwise). A `facing` with no usable horizontal part (zero,
    /// straight up or down, non-finite) gives an ordinary all-round light.
    pub fn wall_light(&mut self, position: Vec3, color: Vec3, radius: f32, facing: Vec3) {
        let flat = Vec3::new(facing.x, 0.0, facing.z);
        let facing = if flat.is_finite() && flat.length_squared() > 1e-8 {
            flat.normalize()
        } else {
            Vec3::ZERO
        };
        self.push_light(position, color, radius, facing);
    }

    fn push_light(&mut self, position: Vec3, color: Vec3, radius: f32, facing: Vec3) {
        if !position.is_finite() || !color.is_finite() || !radius.is_finite() {
            self.refused += 1;
            return;
        }
        if radius <= 0.0 {
            return;
        }
        let color = color.clamp(Vec3::ZERO, Vec3::splat(MAX_LIGHT_INTENSITY));
        if color.max_element() <= 0.0 {
            return;
        }
        self.lights.push(PointLight {
            position,
            color,
            radius,
            facing,
        });
    }

    /// How many instances and lights were dropped this frame because their
    /// numbers were not finite. Always the sign of a fault in whoever added
    /// them: something that should be seen is not.
    pub fn refused(&self) -> usize {
        self.refused
    }

    /// How many lights were submitted this frame (before the [`MAX_LIGHTS`]
    /// cut). Lights dropped as invalid are not counted.
    pub fn light_count(&self) -> usize {
        self.lights.len()
    }

    /// Every accepted light, in the order added (before the [`MAX_LIGHTS`] cut).
    pub fn lights(&self) -> &[PointLight] {
        &self.lights
    }

    /// Draw `mesh` in the world with `transform` (model to world), its colours multiplied by `tint`.
    pub fn draw(&mut self, mesh: MeshId, transform: Mat4, tint: Vec3) {
        self.push(mesh, transform, tint, false, Shine::Lit, Vec4::ZERO);
    }

    /// Draw `mesh` fixed to the camera: `transform` is model to VIEW space
    /// (camera at the origin looking down -Z, +X right, +Y up). Drawn after
    /// the world and never hidden by it, so a held weapon cannot poke into walls.
    ///
    /// Held meshes are lit by the same light and fog as the world (the light
    /// stays where it is in the world, so turning moves the shading across
    /// the weapon). They use a near plane of [`HELD_NEAR`] and are clipped
    /// beyond [`HELD_FAR`].
    pub fn draw_held(&mut self, mesh: MeshId, transform: Mat4, tint: Vec3) {
        self.push(mesh, transform, tint, true, Shine::Lit, Vec4::ZERO);
    }

    /// Draw `mesh` glowing: its colour is the mesh's own colours (texture
    /// times vertex tint) times `tint` (which may exceed 1), regardless of
    /// any light, as if it emitted light itself. Still depth tested like
    /// other world instances and still faded by fog with distance. It does
    /// not light anything else: pair it with [`Scene::light`] for that.
    /// `transform` is model to world, as for [`Scene::draw`].
    pub fn draw_glow(&mut self, mesh: MeshId, transform: Mat4, tint: Vec3) {
        self.push(mesh, transform, tint, false, Shine::Glow, Vec4::ZERO);
    }

    /// Draw `mesh` fixed to the camera and glowing: placed as by
    /// [`Scene::draw_held`] (`transform` is model to view space, drawn after
    /// the world and never hidden by it) and coloured as by
    /// [`Scene::draw_glow`] (its own colours times `tint`, whatever the
    /// light).
    pub fn draw_held_glow(&mut self, mesh: MeshId, transform: Mat4, tint: Vec3) {
        self.push(mesh, transform, tint, true, Shine::Glow, Vec4::ZERO);
    }

    /// Draw `mesh` as fire: a picture of light painted on black, whose
    /// colours (times `tint`) are added to whatever is behind it, so black
    /// shows nothing, edges are as soft as they are painted, and where
    /// flames overlap they burn hotter. The brighter the picture the more it
    /// hides, so a flame keeps its colour before a lit wall. Drawn after
    /// everything solid, hidden by what stands before it and hiding nothing
    /// itself; seen from both sides; takes no light, and dims with distance.
    /// `transform` is model to world, as for [`Scene::draw`]: a flat card
    /// should be turned to the eye by whoever draws it.
    pub fn draw_fire(&mut self, mesh: MeshId, transform: Mat4, tint: Vec3) {
        self.push(mesh, transform, tint, false, Shine::Fire, Vec4::ZERO);
    }

    /// Draw `mesh` as fire fixed to the camera: placed as by
    /// [`Scene::draw_held`] and shown as by [`Scene::draw_fire`]. The flame
    /// of a torch in the player's hand.
    pub fn draw_held_fire(&mut self, mesh: MeshId, transform: Mat4, tint: Vec3) {
        self.push(mesh, transform, tint, true, Shine::Fire, Vec4::ZERO);
    }

    /// Draw a shimmer on `mesh`: coloured light laid over a thing already
    /// drawn solid with the same mesh at the same `transform` (by
    /// [`Scene::draw`]), and seen only on that thing's own surface, never
    /// round it or through it. `tint` is its colour times how strong it
    /// is, 0 to 1: at 1 the thing shows all but wholly in the light's
    /// colour, at a tenth it is only tinted. It is laid over rather than
    /// added, so it shows on pale steel in torchlight as on iron in the
    /// dark and never burns out to white. It takes no light and throws
    /// none; it is strongest on what shines of the thing (its steel, see
    /// [`Renderer::set_sheen_layers`](crate::Renderer::set_sheen_layers))
    /// and a little stronger on faces turned from the eye. The thing's own
    /// colours do not tint it.
    ///
    /// `band` says where on the mesh the light lies, as a plane in the
    /// mesh's own space: `band.xyz` dotted with a point of the mesh, plus
    /// `band.w`, is how many widths that point is from the middle of the
    /// band. The light is whole at 0, a third at 1 and gone by 2.5. So a
    /// band `w` wide across +Y at height `h` is `(0, 1/w, 0, -h/w)`, and
    /// moving `h` slides it along the thing. A `band` of zero puts every
    /// point at its middle: an even wash over the whole mesh.
    ///
    /// Dropped like any instance if `band` is not finite.
    pub fn draw_shimmer(&mut self, mesh: MeshId, transform: Mat4, tint: Vec3, band: Vec4) {
        self.push(mesh, transform, tint, false, Shine::Shimmer, band);
    }

    /// Draw a shimmer on a mesh fixed to the camera: as
    /// [`Scene::draw_shimmer`], over a thing drawn with
    /// [`Scene::draw_held`]. The light on an enchanted weapon in the hand.
    pub fn draw_held_shimmer(&mut self, mesh: MeshId, transform: Mat4, tint: Vec3, band: Vec4) {
        self.push(mesh, transform, tint, true, Shine::Shimmer, band);
    }

    fn push(
        &mut self,
        mesh: MeshId,
        transform: Mat4,
        tint: Vec3,
        held: bool,
        shine: Shine,
        band: Vec4,
    ) {
        if !transform.is_finite() || tint.is_nan() || !band.is_finite() {
            self.refused += 1;
            return;
        }
        self.instances.push(Instance {
            mesh,
            transform,
            tint: tint.clamp(Vec3::ZERO, Vec3::splat(MAX_TINT)),
            held,
            glow: shine != Shine::Lit,
            fire: shine == Shine::Fire,
            shimmer: shine == Shine::Shimmer,
            band,
        });
    }

    /// Every accepted instance, in the order added.
    pub fn instances(&self) -> &[Instance] {
        &self.instances
    }
}

/// Near plane of the projection held meshes are drawn with, in units in
/// front of the eye.
pub const HELD_NEAR: f32 = 0.01;
/// Far plane for held meshes.
pub const HELD_FAR: f32 = 16.0;

/// Per-instance data as the vertex shader reads it.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
pub(crate) struct InstanceRaw {
    /// Model to world, column-major.
    pub model: [[f32; 4]; 4],
    /// Normal matrix columns (inverse-transpose of the model's 3x3, up to a
    /// positive scale; the shader normalises).
    pub normal: [[f32; 3]; 3],
    pub tint: [f32; 3],
    /// A shimmer's band, as a plane in the mesh's own space (see
    /// [`Scene::draw_shimmer`]). Read by the shimmer's stage alone.
    pub band: [f32; 4],
}

impl InstanceRaw {
    pub const ATTRIBUTES: [wgpu::VertexAttribute; 9] = wgpu::vertex_attr_array![
        5 => Float32x4,
        6 => Float32x4,
        7 => Float32x4,
        8 => Float32x4,
        9 => Float32x3,
        10 => Float32x3,
        11 => Float32x3,
        12 => Float32x3,
        13 => Float32x4,
    ];

    pub fn layout() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<InstanceRaw>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &Self::ATTRIBUTES,
        }
    }
}

/// Matrix for transforming normals by `model`: the cofactor matrix of its
/// upper 3x3 (the inverse-transpose times the determinant), with the sign
/// fixed so normals keep pointing outwards under mirroring and rescaled so
/// its largest entry is 1. Unlike the plain inverse-transpose it is defined
/// for singular matrices too. Also returns whether `model` mirrors (negative
/// determinant), which flips triangle winding.
pub(crate) fn normal_matrix(model: &Mat4) -> (Mat3, bool) {
    let m = Mat3::from_mat4(*model);
    let (a, b, c) = (m.x_axis, m.y_axis, m.z_axis);
    let cof = Mat3::from_cols(b.cross(c), c.cross(a), a.cross(b));
    let det = a.dot(b.cross(c));
    let mirrored = det < 0.0;
    let sign = if mirrored { -1.0 } else { 1.0 };
    let largest = cof
        .to_cols_array()
        .iter()
        .fold(0.0f32, |acc, v| acc.max(v.abs()));
    let scale = if largest > 0.0 && largest.is_finite() {
        sign / largest
    } else {
        sign
    };
    (cof * scale, mirrored)
}

/// One instanced draw: `mesh_slot` drawn for `instances` (a range into the
/// instance buffer).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Batch {
    pub mesh_slot: u32,
    pub held: bool,
    /// Drawn unlit (with the glow pipeline).
    pub glow: bool,
    /// Drawn unlit and added to what is behind (with the fire pipeline),
    /// after every batch that is not.
    pub fire: bool,
    /// Drawn unlit and laid over the same mesh drawn solid (with a shimmer
    /// pipeline), after everything lit and glowing and before fire.
    pub shimmer: bool,
    pub mirrored: bool,
    pub instances: std::ops::Range<u32>,
}

/// Sort key for an instance: held, fire, shimmer, glow, mirrored, mesh
/// slot, order added.
type BatchKey = (bool, bool, bool, bool, bool, u32, u32);

/// Reusable memory for [`build_batches`].
#[derive(Debug, Default)]
pub(crate) struct BatchScratch {
    sorted: Vec<(BatchKey, InstanceRaw)>,
    pub instances: Vec<InstanceRaw>,
    pub batches: Vec<Batch>,
}

/// Turns `scene` into instance data and draw batches, world batches first
/// (lit, then glowing, then shimmers, then fire), then held ones. `resolve` maps an id to a drawable
/// mesh slot, or `None` for stale or empty meshes (those instances are
/// dropped). `view_to_world` places held instances in the world (the inverse
/// of the camera's view). Within a batch, instances keep the order they were
/// added in.
pub(crate) fn build_batches(
    scene: &Scene,
    resolve: impl Fn(MeshId) -> Option<u32>,
    view_to_world: Mat4,
    scratch: &mut BatchScratch,
) {
    scratch.sorted.clear();
    scratch.instances.clear();
    scratch.batches.clear();
    for (seq, item) in scene.instances().iter().enumerate() {
        let Some(slot) = resolve(item.mesh) else {
            continue;
        };
        let model = if item.held {
            view_to_world * item.transform
        } else {
            item.transform
        };
        if !model.is_finite() {
            continue;
        }
        let (normal, mirrored) = normal_matrix(&model);
        if !normal.is_finite() {
            continue;
        }
        let raw = InstanceRaw {
            model: model.to_cols_array_2d(),
            normal: normal.to_cols_array_2d(),
            tint: item.tint.to_array(),
            band: item.band.to_array(),
        };
        let key = (
            item.held,
            item.fire,
            item.shimmer,
            item.glow,
            mirrored,
            slot,
            seq as u32,
        );
        scratch.sorted.push((key, raw));
    }
    scratch.sorted.sort_unstable_by_key(|(key, _)| *key);

    for (i, &((held, fire, shimmer, glow, mirrored, slot, _), raw)) in
        scratch.sorted.iter().enumerate()
    {
        let i = i as u32;
        scratch.instances.push(raw);
        match scratch.batches.last_mut() {
            Some(b)
                if b.held == held
                    && b.fire == fire
                    && b.shimmer == shimmer
                    && b.glow == glow
                    && b.mirrored == mirrored
                    && b.mesh_slot == slot =>
            {
                b.instances.end = i + 1;
            }
            _ => scratch.batches.push(Batch {
                mesh_slot: slot,
                held,
                glow,
                fire,
                shimmer,
                mirrored,
                instances: i..i + 1,
            }),
        }
    }
}

/// One extra light as the shader reads it (`PointLight` in `shader.wgsl`).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
pub(crate) struct LightRaw {
    /// xyz world position, w radius.
    pub pos_radius: [f32; 4],
    /// rgb colour times intensity; w the facing of a wall light (see
    /// [`encode_facing`]), 0 for an all-round light.
    pub color: [f32; 4],
}

/// Packs a wall light's horizontal unit facing into one float: 0 for none,
/// otherwise `1 + PI + atan2(z, x)`, which is always at least 1. The shader
/// undoes it.
pub(crate) fn encode_facing(facing: Vec3) -> f32 {
    if facing == Vec3::ZERO {
        0.0
    } else {
        1.0 + std::f32::consts::PI + facing.z.atan2(facing.x)
    }
}

impl From<&PointLight> for LightRaw {
    fn from(l: &PointLight) -> Self {
        Self {
            pos_radius: l.position.extend(l.radius).to_array(),
            color: l.color.extend(encode_facing(l.facing)).to_array(),
        }
    }
}

/// Picks the lights to use this frame: all of them if there are at most
/// [`MAX_LIGHTS`], otherwise the [`MAX_LIGHTS`] whose centres are nearest
/// `camera` (on equal distance the one submitted first wins). The chosen
/// lights are written to `out` in the order they were submitted. `order` is
/// scratch memory.
pub(crate) fn select_lights(
    lights: &[PointLight],
    camera: Vec3,
    order: &mut Vec<(f32, u32)>,
    out: &mut Vec<LightRaw>,
) {
    out.clear();
    if lights.len() <= MAX_LIGHTS {
        out.extend(lights.iter().map(LightRaw::from));
        return;
    }
    order.clear();
    order.extend(
        lights
            .iter()
            .enumerate()
            .map(|(i, l)| (l.position.distance_squared(camera), i as u32)),
    );
    // Distances are finite (positions are checked when added, and the
    // camera is assumed finite); total_cmp keeps it a total order anyway.
    order.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    order.truncate(MAX_LIGHTS);
    order.sort_unstable_by_key(|&(_, i)| i);
    out.extend(
        order
            .iter()
            .map(|&(_, i)| LightRaw::from(&lights[i as usize])),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::{Quat, Vec4};

    const ID_A: MeshId = MeshId(0, 7);
    const ID_B: MeshId = MeshId(1, 7);

    fn resolve_gen7(id: MeshId) -> Option<u32> {
        (id.generation() == 7 && id.slot() < 2).then_some(id.slot())
    }

    #[test]
    fn scene_bookkeeping() {
        let mut s = Scene::new();
        assert!(s.is_empty());
        s.draw(ID_A, Mat4::IDENTITY, Vec3::ONE);
        s.draw_held(ID_B, Mat4::IDENTITY, Vec3::ONE);
        assert_eq!(s.len(), 2);
        assert!(!s.is_empty());
        assert!(!s.instances()[0].held);
        assert!(s.instances()[1].held);
        s.clear();
        assert!(s.is_empty());
        assert_eq!(s.len(), 0);
    }

    #[test]
    fn non_finite_transforms_and_nan_tints_are_skipped() {
        let mut s = Scene::new();
        let mut bad = Mat4::IDENTITY;
        bad.w_axis.x = f32::NAN;
        s.draw(ID_A, bad, Vec3::ONE);
        bad.w_axis.x = f32::INFINITY;
        s.draw_held(ID_A, bad, Vec3::ONE);
        s.draw(ID_A, Mat4::IDENTITY, Vec3::new(1.0, f32::NAN, 1.0));
        assert!(s.is_empty());
        // And it is known that they were.
        assert_eq!(s.refused(), 3);
        s.light(Vec3::ZERO, Vec3::ONE, f32::NAN);
        s.light(Vec3::ZERO, Vec3::ONE, 0.0);
        assert_eq!(s.refused(), 4, "a light with no reach is no fault");
        s.clear();
        assert_eq!(s.refused(), 0);
    }

    #[test]
    fn tints_are_clamped() {
        let mut s = Scene::new();
        s.draw(ID_A, Mat4::IDENTITY, Vec3::new(-1.0, 2.0, f32::INFINITY));
        assert_eq!(s.instances()[0].tint, Vec3::new(0.0, 2.0, MAX_TINT));
    }

    #[test]
    fn invalid_id_never_resolves() {
        assert_ne!(MeshId::INVALID, ID_A);
        assert_eq!(MeshId::INVALID.generation(), 0);
        let a = next_generation();
        let b = next_generation();
        assert!(a != 0 && b != 0 && a != b);
    }

    #[test]
    fn normal_matrix_of_rotation_is_the_rotation() {
        let q = Quat::from_euler(glam::EulerRot::YXZ, 0.7, -0.3, 1.1);
        let m = Mat4::from_rotation_translation(q, Vec3::new(3.0, -2.0, 5.0));
        let (n, mirrored) = normal_matrix(&m);
        assert!(!mirrored);
        let want = Mat3::from_quat(q);
        // Same up to a positive scale: compare normalised images of an axis.
        for v in [Vec3::X, Vec3::Y, Vec3::Z, Vec3::new(1.0, 2.0, -3.0)] {
            assert!(((n * v).normalize() - (want * v).normalize()).length() < 1e-5);
        }
    }

    #[test]
    fn normal_matrix_handles_non_uniform_scale() {
        // Squash a 45-degree slope: the normal must stay perpendicular to the
        // transformed surface.
        let m = Mat4::from_scale(Vec3::new(4.0, 1.0, 1.0));
        let (n, _) = normal_matrix(&m);
        let tangent = Vec3::new(1.0, -1.0, 0.0);
        let normal = Vec3::new(1.0, 1.0, 0.0);
        let t = Mat3::from_mat4(m) * tangent;
        let nn = n * normal;
        assert!(t.dot(nn).abs() < 1e-5, "normal not perpendicular");
        assert!(nn.x > 0.0 && nn.y > 0.0);
    }

    #[test]
    fn normal_matrix_mirroring_keeps_normals_outward() {
        let m = Mat4::from_scale(Vec3::new(-2.0, 2.0, 2.0));
        let (n, mirrored) = normal_matrix(&m);
        assert!(mirrored);
        // The +X face of a box ends up on the -X side; its normal must too.
        assert!((n * Vec3::X).x < 0.0);
        assert!((n * Vec3::Y).y > 0.0);
    }

    #[test]
    fn normal_matrix_of_tiny_and_zero_scale_is_finite() {
        let (n, _) = normal_matrix(&Mat4::from_scale(Vec3::splat(1e-4)));
        assert!(n.is_finite());
        assert!(((n * Vec3::Y).normalize() - Vec3::Y).length() < 1e-5);
        let (z, mirrored) = normal_matrix(&Mat4::from_scale(Vec3::ZERO));
        assert!(z.is_finite() && !mirrored);
    }

    #[test]
    fn fire_is_drawn_after_everything_solid_and_the_world_before_the_hand() {
        let mut s = Scene::new();
        s.draw_held_fire(ID_A, Mat4::IDENTITY, Vec3::ONE);
        s.draw_held(ID_A, Mat4::IDENTITY, Vec3::ONE);
        s.draw_fire(ID_A, Mat4::IDENTITY, Vec3::ONE);
        s.draw_glow(ID_B, Mat4::IDENTITY, Vec3::ONE);
        s.draw(ID_B, Mat4::IDENTITY, Vec3::ONE);
        let mut out = BatchScratch::default();
        build_batches(&s, resolve_gen7, Mat4::IDENTITY, &mut out);
        let order: Vec<_> = out
            .batches
            .iter()
            .map(|b| (b.held, b.glow, b.fire))
            .collect();
        assert_eq!(
            order,
            [
                (false, false, false),
                (false, true, false),
                (false, true, true),
                (true, false, false),
                (true, true, true),
            ]
        );
    }

    #[test]
    fn a_shimmer_is_drawn_after_the_thing_it_lies_on_and_before_fire() {
        let band = Vec4::new(0.0, 4.0, 0.0, -2.0);
        let mut s = Scene::new();
        s.draw_held_fire(ID_A, Mat4::IDENTITY, Vec3::ONE);
        s.draw_held_shimmer(ID_A, Mat4::IDENTITY, Vec3::ONE, band);
        s.draw_held_glow(ID_A, Mat4::IDENTITY, Vec3::ONE);
        s.draw_held(ID_A, Mat4::IDENTITY, Vec3::ONE);
        s.draw_shimmer(ID_B, Mat4::IDENTITY, Vec3::ONE, Vec4::ZERO);
        s.draw(ID_B, Mat4::IDENTITY, Vec3::ONE);
        let mut out = BatchScratch::default();
        build_batches(&s, resolve_gen7, Mat4::IDENTITY, &mut out);
        let order: Vec<_> = out
            .batches
            .iter()
            .map(|b| (b.held, b.glow, b.shimmer, b.fire))
            .collect();
        assert_eq!(
            order,
            [
                (false, false, false, false),
                (false, true, true, false),
                (true, false, false, false),
                (true, true, false, false),
                (true, true, true, false),
                (true, true, false, true),
            ]
        );
        // The band rides with its instance, and nothing else has one.
        let bands: Vec<_> = out.instances.iter().map(|r| r.band).collect();
        assert_eq!(bands[1], [0.0; 4]);
        assert_eq!(bands[4], band.to_array());
        assert!(bands.iter().filter(|b| **b != [0.0; 4]).count() == 1);
        // One that is not a number is refused, as a transform is.
        let mut bad = Scene::new();
        bad.draw_shimmer(ID_A, Mat4::IDENTITY, Vec3::ONE, Vec4::splat(f32::NAN));
        assert_eq!((bad.len(), bad.refused()), (0, 1));
    }

    #[test]
    fn batches_group_by_mesh_with_world_before_held() {
        let mut s = Scene::new();
        let at = |x: f32| Mat4::from_translation(Vec3::new(x, 0.0, 0.0));
        s.draw_held(ID_A, at(9.0), Vec3::ONE);
        s.draw(ID_B, at(1.0), Vec3::ONE);
        s.draw(ID_A, at(2.0), Vec3::ONE);
        s.draw(ID_B, at(3.0), Vec3::ONE);
        s.draw(ID_A, at(4.0), Vec3::ONE);
        let mut out = BatchScratch::default();
        build_batches(&s, resolve_gen7, Mat4::IDENTITY, &mut out);
        let summary: Vec<_> = out
            .batches
            .iter()
            .map(|b| (b.mesh_slot, b.held, b.instances.clone()))
            .collect();
        assert_eq!(
            summary,
            vec![(0, false, 0..2), (1, false, 2..4), (0, true, 4..5)]
        );
        // Order within a batch is the order of drawing.
        let xs: Vec<f32> = out.instances.iter().map(|r| r.model[3][0]).collect();
        assert_eq!(xs, vec![2.0, 4.0, 1.0, 3.0, 9.0]);
    }

    #[test]
    fn stale_ids_are_dropped() {
        let mut s = Scene::new();
        s.draw(MeshId(0, 6), Mat4::IDENTITY, Vec3::ONE);
        s.draw(MeshId(5, 7), Mat4::IDENTITY, Vec3::ONE);
        s.draw(MeshId::INVALID, Mat4::IDENTITY, Vec3::ONE);
        s.draw(ID_B, Mat4::IDENTITY, Vec3::ONE);
        let mut out = BatchScratch::default();
        build_batches(&s, resolve_gen7, Mat4::IDENTITY, &mut out);
        assert_eq!(out.instances.len(), 1);
        assert_eq!(out.batches.len(), 1);
        assert_eq!(out.batches[0].mesh_slot, 1);
    }

    #[test]
    fn mirrored_instances_get_their_own_batch() {
        let mut s = Scene::new();
        s.draw(ID_A, Mat4::IDENTITY, Vec3::ONE);
        s.draw(ID_A, Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0)), Vec3::ONE);
        s.draw(ID_A, Mat4::IDENTITY, Vec3::ONE);
        let mut out = BatchScratch::default();
        build_batches(&s, resolve_gen7, Mat4::IDENTITY, &mut out);
        assert_eq!(out.batches.len(), 2);
        assert!(!out.batches[0].mirrored && out.batches[0].instances == (0..2));
        assert!(out.batches[1].mirrored && out.batches[1].instances == (2..3));
    }

    #[test]
    fn held_instances_are_placed_by_the_camera() {
        let cam = crate::Camera {
            position: Vec3::new(10.0, 1.0, 4.0),
            yaw: 90f32.to_radians(),
            ..Default::default()
        };
        let mut s = Scene::new();
        // Half a unit straight ahead in view space.
        s.draw_held(
            ID_A,
            Mat4::from_translation(Vec3::new(0.0, 0.0, -0.5)),
            Vec3::ONE,
        );
        let mut out = BatchScratch::default();
        build_batches(&s, resolve_gen7, cam.view().inverse(), &mut out);
        let p = Mat4::from_cols_array_2d(&out.instances[0].model) * Vec4::W;
        // Yaw 90 degrees looks east (+X).
        assert!((p.truncate() - Vec3::new(10.5, 1.0, 4.0)).length() < 1e-5);
    }

    #[test]
    fn rebuilding_reuses_and_resets_scratch() {
        let mut s = Scene::new();
        s.draw(ID_A, Mat4::IDENTITY, Vec3::ONE);
        let mut out = BatchScratch::default();
        build_batches(&s, resolve_gen7, Mat4::IDENTITY, &mut out);
        build_batches(&s, resolve_gen7, Mat4::IDENTITY, &mut out);
        assert_eq!(out.instances.len(), 1);
        assert_eq!(out.batches.len(), 1);
        s.clear();
        build_batches(&s, resolve_gen7, Mat4::IDENTITY, &mut out);
        assert!(out.instances.is_empty() && out.batches.is_empty());
    }

    #[test]
    fn instance_layout_matches_struct() {
        assert_eq!(std::mem::size_of::<InstanceRaw>(), 128);
    }

    #[test]
    fn light_bookkeeping_and_clearing() {
        let mut s = Scene::new();
        assert_eq!(s.light_count(), 0);
        s.light(Vec3::new(1.0, 2.0, 3.0), Vec3::new(0.5, 1.0, 4.0), 6.0);
        assert_eq!(s.light_count(), 1);
        // A frame with only lights still needs the scene path.
        assert!(!s.is_empty());
        // Lights are not instances.
        assert_eq!(s.len(), 0);
        assert_eq!(
            s.lights()[0],
            PointLight {
                position: Vec3::new(1.0, 2.0, 3.0),
                color: Vec3::new(0.5, 1.0, 4.0),
                radius: 6.0,
                facing: Vec3::ZERO,
            }
        );
        s.draw(ID_A, Mat4::IDENTITY, Vec3::ONE);
        assert_eq!((s.len(), s.light_count()), (1, 1));
        s.clear();
        assert!(s.is_empty());
        assert_eq!(s.light_count(), 0);
        assert!(s.lights().is_empty());
    }

    #[test]
    fn invalid_lights_are_dropped() {
        let mut s = Scene::new();
        let (p, c) = (Vec3::ONE, Vec3::ONE);
        s.light(Vec3::new(f32::NAN, 0.0, 0.0), c, 3.0);
        s.light(Vec3::new(0.0, f32::INFINITY, 0.0), c, 3.0);
        s.light(p, Vec3::new(1.0, f32::NAN, 1.0), 3.0);
        s.light(p, Vec3::new(f32::INFINITY, 1.0, 1.0), 3.0);
        s.light(p, c, f32::NAN);
        s.light(p, c, f32::INFINITY);
        s.light(p, c, 0.0);
        s.light(p, c, -2.0);
        s.light(p, Vec3::ZERO, 3.0);
        s.light(p, Vec3::new(-1.0, -5.0, 0.0), 3.0);
        assert_eq!(s.light_count(), 0);
        assert!(s.is_empty());
        // Negative channels clamp to zero; huge ones to the maximum.
        s.light(p, Vec3::new(-1.0, 2.0, 1e9), 3.0);
        assert_eq!(
            s.lights()[0].color,
            Vec3::new(0.0, 2.0, MAX_LIGHT_INTENSITY)
        );
        // A tiny positive radius is still a light.
        s.light(p, c, 1e-6);
        assert_eq!(s.light_count(), 2);
    }

    fn lit(x: f32) -> PointLight {
        PointLight {
            position: Vec3::new(x, 0.0, 0.0),
            color: Vec3::new(x + 1.0, 0.0, 0.0),
            radius: 4.0,
            facing: Vec3::ZERO,
        }
    }

    #[test]
    fn wall_lights_keep_a_flat_unit_facing() {
        let mut s = Scene::new();
        let (p, c) = (Vec3::ONE, Vec3::ONE);
        s.wall_light(p, c, 3.0, Vec3::new(0.0, 0.5, -2.0));
        assert!((s.lights()[0].facing - Vec3::NEG_Z).length() < 1e-6);
        // No usable direction: an ordinary light.
        s.wall_light(p, c, 3.0, Vec3::Y);
        s.wall_light(p, c, 3.0, Vec3::new(f32::NAN, 0.0, 1.0));
        assert_eq!(s.lights()[1].facing, Vec3::ZERO);
        assert_eq!(s.lights()[2].facing, Vec3::ZERO);
        // Still checked like any other light.
        s.wall_light(p, c, -1.0, Vec3::X);
        assert_eq!(s.light_count(), 3);
        // Ordinary lights face nowhere.
        s.light(p, c, 3.0);
        assert_eq!(s.lights()[3].facing, Vec3::ZERO);
    }

    #[test]
    fn facing_survives_packing() {
        assert_eq!(encode_facing(Vec3::ZERO), 0.0);
        for deg in (0..360).step_by(15) {
            let a = (deg as f32).to_radians();
            let facing = Vec3::new(a.cos(), 0.0, a.sin());
            let w = encode_facing(facing);
            assert!(w >= 1.0, "{deg}: {w}");
            // What the shader does with it.
            let b = w - 1.0 - std::f32::consts::PI;
            assert!((Vec3::new(b.cos(), 0.0, b.sin()) - facing).length() < 1e-5);
        }
        let raw = LightRaw::from(&PointLight {
            facing: Vec3::X,
            ..lit(1.0)
        });
        assert_eq!(raw.color[3], 1.0 + std::f32::consts::PI);
    }

    fn xs(out: &[LightRaw]) -> Vec<f32> {
        out.iter().map(|l| l.pos_radius[0]).collect()
    }

    #[test]
    fn few_lights_are_all_kept_in_order() {
        let lights: Vec<_> = [5.0, -3.0, 9.0].map(lit).to_vec();
        let (mut order, mut out) = (Vec::new(), Vec::new());
        select_lights(&lights, Vec3::ZERO, &mut order, &mut out);
        assert_eq!(xs(&out), vec![5.0, -3.0, 9.0]);
        assert_eq!(out[0].color, [6.0, 0.0, 0.0, 0.0]);
        assert_eq!(out[0].pos_radius[3], 4.0);
        select_lights(&[], Vec3::ZERO, &mut order, &mut out);
        assert!(out.is_empty());
    }

    #[test]
    fn too_many_lights_keep_the_nearest() {
        // 40 lights at x = 40, 39, ... 1 from a camera at the origin: the
        // nearest MAX_LIGHTS are x = 1..=16, reported in submission order.
        let lights: Vec<_> = (0..40).map(|i| lit(40.0 - i as f32)).collect();
        let (mut order, mut out) = (Vec::new(), Vec::new());
        select_lights(&lights, Vec3::ZERO, &mut order, &mut out);
        assert_eq!(out.len(), MAX_LIGHTS);
        let want: Vec<f32> = (1..=MAX_LIGHTS).rev().map(|x| x as f32).collect();
        assert_eq!(xs(&out), want);
        // Same again from scratch that already holds data: same answer.
        let first = out.clone();
        select_lights(&lights, Vec3::ZERO, &mut order, &mut out);
        assert_eq!(out, first);
    }

    #[test]
    fn ties_keep_the_earliest_submitted() {
        // 20 lights all 2 from the camera (at +x and -x alternately, so the
        // positions differ) plus one nearer light submitted last.
        let mut lights: Vec<_> = (0..20)
            .map(|i| {
                let mut l = lit(if i % 2 == 0 { 2.0 } else { -2.0 });
                l.color.y = i as f32;
                l
            })
            .collect();
        lights.push(lit(0.5));
        let (mut order, mut out) = (Vec::new(), Vec::new());
        select_lights(&lights, Vec3::ZERO, &mut order, &mut out);
        assert_eq!(out.len(), MAX_LIGHTS);
        // The near one, plus the first 15 of the tied ones, in order.
        let ids: Vec<f32> = out[..MAX_LIGHTS - 1].iter().map(|l| l.color[1]).collect();
        let want: Vec<f32> = (0..MAX_LIGHTS - 1).map(|i| i as f32).collect();
        assert_eq!(ids, want);
        assert_eq!(out[MAX_LIGHTS - 1].pos_radius[0], 0.5);
    }

    #[test]
    fn light_selection_survives_a_bad_camera() {
        let lights: Vec<_> = (0..30).map(|i| lit(i as f32)).collect();
        let (mut order, mut out) = (Vec::new(), Vec::new());
        select_lights(&lights, Vec3::splat(f32::NAN), &mut order, &mut out);
        assert_eq!(out.len(), MAX_LIGHTS);
    }

    #[test]
    fn light_raw_layout() {
        assert_eq!(std::mem::size_of::<LightRaw>(), 32);
    }

    #[test]
    fn glow_instances_get_their_own_batches() {
        let mut s = Scene::new();
        let at = |x: f32| Mat4::from_translation(Vec3::new(x, 0.0, 0.0));
        s.draw_glow(ID_A, at(1.0), Vec3::new(9.0, 2.0, -1.0));
        s.draw(ID_A, at(2.0), Vec3::ONE);
        s.draw_held(ID_A, at(3.0), Vec3::ONE);
        s.draw_glow(ID_A, at(4.0), Vec3::ONE);
        s.draw(ID_A, at(5.0), Vec3::ONE);
        s.draw_glow(ID_A, Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0)), Vec3::ONE);
        assert!(s.instances()[0].glow && !s.instances()[0].held);
        assert_eq!(s.instances()[0].tint, Vec3::new(MAX_TINT, 2.0, 0.0));
        assert!(!s.instances()[1].glow && !s.instances()[2].glow);
        let mut out = BatchScratch::default();
        build_batches(&s, resolve_gen7, Mat4::IDENTITY, &mut out);
        let summary: Vec<_> = out
            .batches
            .iter()
            .map(|b| (b.held, b.glow, b.mirrored, b.instances.clone()))
            .collect();
        assert_eq!(
            summary,
            vec![
                (false, false, false, 0..2),
                (false, true, false, 2..4),
                (false, true, true, 4..5),
                (true, false, false, 5..6),
            ]
        );
        let xs: Vec<f32> = out.instances.iter().map(|r| r.model[3][0]).collect();
        assert_eq!(xs, vec![2.0, 5.0, 1.0, 4.0, 0.0, 3.0]);
        // Each instance keeps its own tint through the sort.
        assert_eq!(out.instances[2].tint, [MAX_TINT, 2.0, 0.0]);
    }

    #[test]
    fn a_held_glowing_instance_is_drawn_with_the_held_and_glowing_last() {
        let mut s = Scene::new();
        let at = |x: f32| Mat4::from_translation(Vec3::new(x, 0.0, 0.0));
        s.draw_held_glow(ID_A, at(1.0), Vec3::new(1.5, 1.2, 1.0));
        s.draw_held(ID_A, at(2.0), Vec3::ONE);
        s.draw_glow(ID_A, at(3.0), Vec3::ONE);
        let first = s.instances()[0];
        assert!(first.held && first.glow);
        assert_eq!(first.tint, Vec3::new(1.5, 1.2, 1.0));
        let mut out = BatchScratch::default();
        build_batches(&s, resolve_gen7, Mat4::IDENTITY, &mut out);
        let summary: Vec<_> = out
            .batches
            .iter()
            .map(|b| (b.held, b.glow, b.instances.clone()))
            .collect();
        assert_eq!(
            summary,
            vec![(false, true, 0..1), (true, false, 1..2), (true, true, 2..3)]
        );
    }
}
