//! Meshes for the things that move or stand in the dungeon, built in code.
//!
//! Model space: the origin is on the ground between the feet, +Y is up, and
//! the model faces -Z (the same way a player with yaw 0 faces: north). One
//! unit is one tile; the ceiling is 1.5 up and the player's eyes are at 0.62.
//! A creature's right hand is on +X.
//!
//! Everything is built from a small kit of solids ([`Art`]): tapered boxes,
//! low-poly lathes (cylinders, cones, balls), two-sided bands and drapes.
//! Face normals are computed from the geometry, so they always agree with
//! the winding, and UVs are projected at a fixed texel density so the
//! chunky texture pixels are the same size all over a model.

use std::f32::consts::{PI, TAU};

use engine::{
    MeshData, Vertex,
    glam::{Affine3A, Mat3, Quat, Vec2, Vec3},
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
    /// A one-handed bearded hatchet.
    Axe,
    /// A one-handed flanged mace.
    Mace,
    /// A two-handed, double-bitted greataxe.
    Greataxe,
    /// A strung longbow.
    Bow,
    /// A mage's staff with a glowing crystal in a claw of roots.
    Staff,
    /// A short bone wand tipped with a glowing crystal.
    Wand,
    /// An arrow in flight.
    Arrow,
    /// A magic bolt in flight, drawn glowing.
    Bolt,
    /// A wall torch without its flame: an iron bracket holding a wooden
    /// stick, hung on the wall plane z = 0 and reaching out along -Z.
    Sconce,
    /// A torch's flame, drawn glowing; its base is at the origin.
    Flame,
}

impl Model {
    pub const ALL: [Model; 16] = [
        Model::Skeleton,
        Model::Ghoul,
        Model::Brute,
        Model::Lord,
        Model::Chest,
        Model::Sword,
        Model::Axe,
        Model::Mace,
        Model::Greataxe,
        Model::Bow,
        Model::Staff,
        Model::Wand,
        Model::Arrow,
        Model::Bolt,
        Model::Sconce,
        Model::Flame,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Model::Skeleton => "skeleton",
            Model::Ghoul => "ghoul",
            Model::Brute => "brute",
            Model::Lord => "lord",
            Model::Chest => "chest",
            Model::Sword => "sword",
            Model::Axe => "axe",
            Model::Mace => "mace",
            Model::Greataxe => "greataxe",
            Model::Bow => "bow",
            Model::Staff => "staff",
            Model::Wand => "wand",
            Model::Arrow => "arrow",
            Model::Bolt => "bolt",
            Model::Sconce => "sconce",
            Model::Flame => "flame",
        }
    }

    /// Seen up close in the player's hands or flying past: built with finer
    /// texture pixels.
    fn close_up(self) -> bool {
        !matches!(
            self,
            Model::Skeleton | Model::Ghoul | Model::Brute | Model::Lord | Model::Chest
        )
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
pub fn build(model: Model) -> MeshData {
    let mut art = Art::new(if model.close_up() {
        SWORD_DENSITY
    } else {
        DENSITY
    });
    match model {
        Model::Skeleton => skeleton(&mut art),
        Model::Ghoul => ghoul(&mut art),
        Model::Brute => brute(&mut art),
        Model::Lord => lord(&mut art),
        Model::Chest => chest(&mut art),
        Model::Sword => sword(&mut art, SWORD_STEEL, SWORD_GUARD, SWORD_GRIP, true),
        Model::Axe => axe(&mut art),
        Model::Mace => mace(&mut art),
        Model::Greataxe => greataxe(&mut art),
        Model::Bow => bow(&mut art),
        Model::Staff => staff(&mut art),
        Model::Wand => wand(&mut art),
        Model::Arrow => arrow(&mut art),
        Model::Bolt => bolt(&mut art),
        Model::Sconce => sconce(&mut art),
        Model::Flame => flame(&mut art),
    }
    art.mesh
}

/// The mesh for an elite of `model`'s kind, if its elites wear more than
/// the ordinary model: the same body plus gear that marks the rank in
/// silhouette (a helm, a pauldron, horns) and in one accent colour.
pub fn build_elite(model: Model) -> Option<MeshData> {
    let gear: fn(&mut Art) = match model {
        Model::Skeleton => skeleton_elite_gear,
        Model::Ghoul => ghoul_elite_gear,
        _ => return None,
    };
    let mut art = Art::new(DENSITY);
    art.mesh = build(model);
    gear(&mut art);
    Some(art.mesh)
}

// ---------------------------------------------------------------------------
// The modelling kit.

/// Texture repeats per unit on creatures and props: 64 texels per unit,
/// twice the walls' density, so small parts still show some grain.
const DENSITY: f32 = 2.0;
/// The sword is seen up close, so it gets finer pixels.
const SWORD_DENSITY: f32 = 4.0;
/// Triangles smaller than this (twice the area) are dropped as degenerate.
const MIN_AREA2: f32 = 1e-7;

/// A surface finish: which texture layer, multiplied by which tint.
#[derive(Debug, Clone, Copy)]
struct Mat {
    tint: Vec3,
    layer: u32,
}

impl Mat {
    const fn new(layer: u32, r: f32, g: f32, b: f32) -> Mat {
        Mat {
            tint: Vec3::new(r, g, b),
            layer,
        }
    }
}

/// Corner order of a hexahedron: index bit 0 is +X, bit 1 the top, bit 2 +Z.
/// Each face lists its corners counter-clockwise as seen from outside.
const HEXA_FACES: [[usize; 4]; 6] = [
    [0, 4, 6, 2], // -X
    [5, 1, 3, 7], // +X
    [4, 5, 7, 6], // +Z
    [1, 0, 2, 3], // -Z
    [6, 7, 3, 2], // +Y
    [0, 1, 5, 4], // -Y
];

/// -1 or +1 by bit `bit` of hexahedron corner `i`.
fn sign(i: usize, bit: usize) -> f32 {
    if (i >> bit) & 1 == 1 { 1.0 } else { -1.0 }
}

/// A frame at `a` whose local +Y runs to `b` (local y 0..1 spans `a..b`),
/// with local X and Z scaled by `sx` and `sz`. Local Z leans towards world
/// +Z (or +Y when the axis itself runs mostly along Z), so a part's faces
/// line up with the model's front.
fn along(a: Vec3, b: Vec3, sx: f32, sz: f32) -> Affine3A {
    let d = b - a;
    let len = d.length();
    let y = d / len;
    let hint = if y.z.abs() > 0.7 { Vec3::Y } else { Vec3::Z };
    let z = (hint - y * y.dot(hint)).normalize();
    let x = y.cross(z);
    Affine3A::from_mat3_translation(Mat3::from_cols(x * sx, y * len, z * sz), a)
}

/// A mesh under construction.
struct Art {
    mesh: MeshData,
    /// Texture repeats per unit of surface.
    density: f32,
    /// If set, textures' U runs along this direction on every face it
    /// crosses: wood grain along a haft rather than round it.
    grain: Option<Vec3>,
}

impl Art {
    fn new(density: f32) -> Art {
        Art {
            mesh: MeshData::default(),
            density,
            grain: None,
        }
    }

    /// Runs `f` with texture U (the wood's grain) laid along `dir`.
    fn with_grain(&mut self, dir: Vec3, f: impl FnOnce(&mut Art)) {
        let before = self.grain.replace(dir.normalize());
        f(self);
        self.grain = before;
    }

    /// Texture axes for a face with normal `n`: V runs down the face (so
    /// textures stand upright) and U across it, to the viewer's right.
    fn uv_axes(n: Vec3) -> (Vec3, Vec3) {
        let down = if n.y.abs() < 0.9 {
            Vec3::NEG_Y
        } else {
            Vec3::Z
        };
        let v = (down - n * n.dot(down)).normalize();
        (n.cross(v), v)
    }

    /// Pushes flat-shaded vertices for one face and returns the first index.
    fn push(&mut self, points: &[Vec3], n: Vec3, m: Mat) -> u32 {
        let along = self
            .grain
            .map(|g| g - n * n.dot(g))
            .filter(|u| u.length() > 0.3);
        let (u, v) = match along {
            Some(u) => {
                let u = u.normalize();
                (u, u.cross(n))
            }
            None => Art::uv_axes(n),
        };
        let base = self.mesh.vertices.len() as u32;
        for &p in points {
            self.mesh.vertices.push(Vertex {
                position: p.to_array(),
                normal: n.to_array(),
                uv: [p.dot(u) * self.density, p.dot(v) * self.density],
                tint: m.tint.to_array(),
                layer: m.layer,
            });
        }
        base
    }

    /// One triangle, counter-clockwise seen from its front. Degenerate
    /// triangles are dropped, which lets solids collapse to points and edges.
    fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, m: Mat) {
        let n = (b - a).cross(c - a);
        if n.length() < MIN_AREA2 {
            return;
        }
        let base = self.push(&[a, b, c], n.normalize(), m);
        self.mesh
            .indices
            .extend_from_slice(&[base, base + 1, base + 2]);
    }

    /// A quad, counter-clockwise seen from its front. Flat quads share four
    /// vertices; bent ones become two triangles with their own normals.
    fn quad(&mut self, [a, b, c, d]: [Vec3; 4], m: Mat) {
        let n1 = (b - a).cross(c - a);
        let n2 = (c - a).cross(d - a);
        if n1.length() >= MIN_AREA2
            && n2.length() >= MIN_AREA2
            && n1.normalize().dot(n2.normalize()) > 0.9995
        {
            let base = self.push(&[a, b, c, d], (n1 + n2).normalize(), m);
            self.mesh.indices.extend_from_slice(&[
                base,
                base + 1,
                base + 2,
                base,
                base + 2,
                base + 3,
            ]);
        } else {
            self.tri(a, b, c, m);
            self.tri(a, c, d, m);
        }
    }

    /// A six-faced solid from eight corners (see [`HEXA_FACES`] for the order).
    fn hexa(&mut self, c: [Vec3; 8], m: Mat) {
        for face in HEXA_FACES {
            self.quad(face.map(|i| c[i]), m);
        }
    }

    /// A box in the local space of `xf` from height `y0` to `y1`, with half
    /// extents `(x, z)` of `h0` at the bottom and `h1` at the top. Tapers,
    /// wedges (a zero extent) and slants all come out of this.
    fn taper(&mut self, xf: Affine3A, y0: f32, h0: Vec2, y1: f32, h1: Vec2, m: Mat) {
        let corners = std::array::from_fn(|i| {
            let (y, h) = if i & 2 != 0 { (y1, h1) } else { (y0, h0) };
            xf.transform_point3(Vec3::new(sign(i, 0) * h.x, y, sign(i, 2) * h.y))
        });
        self.hexa(corners, m);
    }

    /// An axis-aligned box: [`push_box`], with its UVs reprojected at the
    /// model's texel density.
    fn block(&mut self, min: Vec3, max: Vec3, m: Mat) {
        let first = self.mesh.vertices.len();
        push_box(&mut self.mesh, min, max, m.tint, m.layer);
        for v in &mut self.mesh.vertices[first..] {
            let (u, w) = Art::uv_axes(Vec3::from(v.normal));
            let p = Vec3::from(v.position);
            v.uv = [p.dot(u) * self.density, p.dot(w) * self.density];
        }
    }

    /// An axis-aligned box from its centre and half extents.
    fn cuboid(&mut self, centre: Vec3, half: Vec3, m: Mat) {
        self.block(centre - half, centre + half, m);
    }

    /// A tapered square beam from `a` to `b`: half width and depth `h0` at
    /// `a`, `h1` at `b`. Its depth axis leans towards +Z, or +Y when the beam
    /// itself runs along Z (so a foot or hand lies flat).
    fn beam(&mut self, a: Vec3, b: Vec3, h0: Vec2, h1: Vec2, m: Mat) {
        self.taper(along(a, b, 1.0, 1.0), 0.0, h0, 1.0, h1, m);
    }

    /// A low-poly solid of revolution around the local Y axis of `xf`:
    /// `profile` lists `(y, radius)` with `y` increasing; ends with a
    /// non-zero radius are capped. With `phase` 0 a corner points to local
    /// -Z; with `PI / sides` a flat face does.
    fn lathe(&mut self, xf: Affine3A, profile: &[(f32, f32)], sides: usize, phase: f32, m: Mat) {
        self.revolve(xf, profile, sides, phase, true, m);
    }

    /// [`Art::lathe`], capping the ends only if `caps`: an open tube saves
    /// triangles where both ends are buried inside other parts.
    fn revolve(
        &mut self,
        xf: Affine3A,
        profile: &[(f32, f32)],
        sides: usize,
        phase: f32,
        caps: bool,
        m: Mat,
    ) {
        let rings: Vec<Vec<Vec3>> = profile
            .iter()
            .map(|&(y, r)| {
                (0..sides)
                    .map(|k| {
                        let a = phase + TAU * k as f32 / sides as f32;
                        xf.transform_point3(Vec3::new(r * a.sin(), y, -r * a.cos()))
                    })
                    .collect()
            })
            .collect();
        for pair in rings.windows(2) {
            let (lo, hi) = (&pair[0], &pair[1]);
            for k in 0..sides {
                let k1 = (k + 1) % sides;
                self.quad([lo[k1], lo[k], hi[k], hi[k1]], m);
            }
        }
        if caps {
            let (first, last) = (&rings[0], &rings[rings.len() - 1]);
            for k in 1..sides - 1 {
                self.tri(first[0], first[k], first[k + 1], m);
                self.tri(last[0], last[k + 1], last[k], m);
            }
        }
    }

    /// An open-ended round limb, for parts whose ends are hidden inside
    /// others.
    fn tube(&mut self, a: Vec3, b: Vec3, ra: f32, rb: f32, sides: usize, m: Mat) {
        let phase = PI / sides as f32;
        let profile = [(0.0, ra), (1.0, rb)];
        self.revolve(along(a, b, 1.0, 1.0), &profile, sides, phase, false, m);
    }

    /// A round limb from `a` to `b`, radius `ra` at `a` and `rb` at `b`.
    fn limb(&mut self, a: Vec3, b: Vec3, ra: f32, rb: f32, sides: usize, m: Mat) {
        let phase = PI / sides as f32;
        self.lathe(
            along(a, b, 1.0, 1.0),
            &[(0.0, ra), (1.0, rb)],
            sides,
            phase,
            m,
        );
    }

    /// A cone from a base of radius `r` at `a` to a point at `b`.
    fn cone(&mut self, a: Vec3, b: Vec3, r: f32, sides: usize, m: Mat) {
        self.limb(a, b, r, 0.0, sides, m);
    }

    /// A long bone from `a` to `b`, shaft radius `r`, knobbly at both ends.
    fn bone(&mut self, a: Vec3, b: Vec3, r: f32, m: Mat) {
        let profile = [
            (0.0, 1.3 * r),
            (0.17, 0.8 * r),
            (0.83, 0.8 * r),
            (1.0, 1.3 * r),
        ];
        self.lathe(along(a, b, 1.0, 1.0), &profile, 4, PI / 4.0, m);
    }

    /// A low-poly ellipsoid centred on `c` with radii `r`.
    fn ball(&mut self, c: Vec3, r: Vec3, sides: usize, rings: usize, m: Mat) {
        let xf = Affine3A::from_scale_rotation_translation(r, Quat::IDENTITY, c);
        self.ball_xf(xf, sides, rings, m);
    }

    /// A low-poly unit sphere placed by `xf`.
    fn ball_xf(&mut self, xf: Affine3A, sides: usize, rings: usize, m: Mat) {
        let profile: Vec<(f32, f32)> = (0..=rings)
            .map(|j| {
                let phi = PI * j as f32 / rings as f32;
                (-phi.cos(), phi.sin())
            })
            .collect();
        self.lathe(xf, &profile, sides, PI / sides as f32, m);
    }

    /// A two-sided strip standing on the polyline `points`, `height` tall.
    /// Walking along the points (upright), the outside is on the left, as
    /// on a [`Art::lathe`] whose angle increases; it gets `out` and the other
    /// side `inside`.
    fn band(&mut self, points: &[Vec3], height: f32, out: Mat, inside: Mat) {
        let up = Vec3::Y * height;
        for w in points.windows(2) {
            let (p, q) = (w[0], w[1]);
            self.quad([q, p, p + up, q + up], out);
            self.quad([q + up, p + up, p, q], inside);
        }
    }

    /// Cloth hanging around the Y axis through `centre`, from angle `a0` to
    /// `a1` (0 is the front, -Z; PI the back), through `rings` of
    /// `(y, radius x, radius z)` listed bottom to top. `hem` lifts the
    /// bottom edge vertex by vertex for a ragged edge. `out` faces outwards;
    /// the inside is only drawn if `inside` is given.
    #[allow(clippy::too_many_arguments)]
    fn drape(
        &mut self,
        centre: Vec3,
        (a0, a1): (f32, f32),
        segments: usize,
        rings: &[(f32, f32, f32)],
        hem: &[f32],
        out: Mat,
        inside: Option<Mat>,
    ) {
        let grid: Vec<Vec<Vec3>> = rings
            .iter()
            .enumerate()
            .map(|(i, &(y, rx, rz))| {
                (0..=segments)
                    .map(|k| {
                        let a = a0 + (a1 - a0) * k as f32 / segments as f32;
                        let lift = if i == 0 {
                            hem[(k % segments) % hem.len()]
                        } else {
                            0.0
                        };
                        centre + Vec3::new(rx * a.sin(), y + lift, -rz * a.cos())
                    })
                    .collect()
            })
            .collect();
        for pair in grid.windows(2) {
            let (lo, hi) = (&pair[0], &pair[1]);
            for k in 0..segments {
                self.quad([lo[k + 1], lo[k], hi[k], hi[k + 1]], out);
                if let Some(inside) = inside {
                    self.quad([hi[k + 1], hi[k], lo[k], lo[k + 1]], inside);
                }
            }
        }
    }

    /// Runs `f`, then adds a copy of everything it built mirrored across
    /// X = 0 (rewound so it still faces outwards).
    fn mirrored(&mut self, f: impl FnOnce(&mut Art)) {
        let (v0, i0) = (self.mesh.vertices.len(), self.mesh.indices.len());
        f(self);
        let (v1, i1) = (self.mesh.vertices.len(), self.mesh.indices.len());
        let offset = (v1 - v0) as u32;
        for i in v0..v1 {
            let mut v = self.mesh.vertices[i];
            v.position[0] = -v.position[0];
            v.normal[0] = -v.normal[0];
            self.mesh.vertices.push(v);
        }
        for t in (i0..i1).step_by(3) {
            let [a, b, c] = [t, t + 1, t + 2].map(|j| self.mesh.indices[j] + offset);
            self.mesh.indices.extend_from_slice(&[a, c, b]);
        }
    }

    /// Runs `f`, then scales everything it built by `s` about `pivot`: a
    /// head or a fist made heavier without retyping its coordinates. A
    /// uniform scale keeps every normal as it was.
    fn scaled(&mut self, pivot: Vec3, s: f32, f: impl FnOnce(&mut Art)) {
        let first = self.mesh.vertices.len();
        f(self);
        for v in &mut self.mesh.vertices[first..] {
            v.position = (pivot + (Vec3::from(v.position) - pivot) * s).to_array();
        }
    }

    /// Adds `other` placed by `xf`, which must be a rotation, uniform scale
    /// and translation.
    fn append(&mut self, other: &MeshData, xf: Affine3A) {
        let base = self.mesh.vertices.len() as u32;
        for v in &other.vertices {
            let mut v = *v;
            v.position = xf.transform_point3(Vec3::from(v.position)).to_array();
            v.normal = xf
                .transform_vector3(Vec3::from(v.normal))
                .normalize()
                .to_array();
            self.mesh.vertices.push(v);
        }
        self.mesh
            .indices
            .extend(other.indices.iter().map(|i| i + base));
    }

    /// A bent limb along the polyline `path` of `(point, radius x, radius
    /// z)`: [`Art::revolve`]'s rings, each set square to the path at its
    /// node, with its local Z leaning towards `hint` (keep the path from
    /// running along `hint`). A zero radius makes a point.
    fn sweep(
        &mut self,
        path: &[(Vec3, f32, f32)],
        sides: usize,
        phase: f32,
        hint: Vec3,
        caps: bool,
        m: Mat,
    ) {
        let last = path.len() - 1;
        let rings: Vec<Vec<Vec3>> = (0..=last)
            .map(|i| {
                let (p, rx, rz) = path[i];
                let y = (path[(i + 1).min(last)].0 - path[i.saturating_sub(1)].0).normalize();
                let z = (hint - y * y.dot(hint)).normalize();
                let x = y.cross(z);
                (0..sides)
                    .map(|k| {
                        let a = phase + TAU * k as f32 / sides as f32;
                        p + x * (rx * a.sin()) - z * (rz * a.cos())
                    })
                    .collect()
            })
            .collect();
        for pair in rings.windows(2) {
            let (lo, hi) = (&pair[0], &pair[1]);
            for k in 0..sides {
                let k1 = (k + 1) % sides;
                self.quad([lo[k1], lo[k], hi[k], hi[k1]], m);
            }
        }
        if caps {
            let (first, last) = (&rings[0], &rings[last]);
            for k in 1..sides - 1 {
                self.tri(first[0], first[k], first[k + 1], m);
                self.tri(last[0], last[k + 1], last[k], m);
            }
        }
    }

    /// A plate lying in the local YZ plane of `xf`, thick along local X: a
    /// blade, a flange. `rows` run from the top down, each listing points
    /// `(z, y, half thickness)` from local -Z towards +Z, so every cell
    /// between two rows and two columns goes anticlockwise as drawn with +Z
    /// to the right and +Y up. Cells may slant and taper; a column of zero
    /// thickness is a sharp edge. `mats[j]` finishes the cells right of
    /// column `j`. The wall along the last column is left off unless
    /// `back_wall` (where it is buried in something else).
    fn plate<const N: usize>(
        &mut self,
        xf: Affine3A,
        rows: &[[(f32, f32, f32); N]],
        mats: &[Mat],
        back_wall: bool,
    ) {
        debug_assert_eq!(mats.len(), N - 1);
        let bottom = rows.len() - 1;
        for i in 0..bottom {
            for (j, &mat) in mats.iter().enumerate().take(N - 1) {
                let c: [Vec3; 8] = std::array::from_fn(|k| {
                    let row = if k & 2 != 0 { i } else { i + 1 };
                    let col = if k & 4 != 0 { j + 1 } else { j };
                    let (z, y, t) = rows[row][col];
                    xf.transform_point3(Vec3::new(sign(k, 0) * t, y, z))
                });
                for (f, face) in HEXA_FACES.iter().enumerate() {
                    let keep = match f {
                        // The two broad faces.
                        0 | 1 => true,
                        // +Z, -Z, top and bottom: only round the outline.
                        2 => j + 2 == N && back_wall,
                        3 => j == 0,
                        4 => i == 0,
                        _ => i + 1 == bottom,
                    };
                    if keep {
                        self.quad(face.map(|k| c[k]), mat);
                    }
                }
            }
        }
    }

    /// A flat convex polygon seen from both sides: `front` where `points`
    /// go anticlockwise, `back` behind. For feathers and other thin things.
    fn sheet(&mut self, points: &[Vec3], front: Mat, back: Mat) {
        for k in 1..points.len() - 1 {
            self.tri(points[0], points[k], points[k + 1], front);
            self.tri(points[0], points[k + 1], points[k], back);
        }
    }
}

/// A flat convex polygon facing -Z (towards anyone facing the model) at
/// depth `z`. The corners `(x, y)` go anticlockwise as drawn with +X to the
/// right, which is clockwise as seen from the front, so they are reversed.
fn front_poly(art: &mut Art, z: f32, corners: &[(f32, f32)], m: Mat) {
    let p: Vec<Vec3> = corners
        .iter()
        .rev()
        .map(|&(x, y)| Vec3::new(x, y, z))
        .collect();
    for k in 1..p.len() - 1 {
        art.tri(p[0], p[k], p[k + 1], m);
    }
}

// ---------------------------------------------------------------------------
// Materials.

// Tints follow docs/ART.md: earth colours kept low and desaturated, one
// accent per creature, no pure black or white. Layers that carry their own
// colour (bone, iron, wood, steel, leather) get near-neutral tints that only
// shade them; flesh, cloth and plain are neutral, so their tint is the colour.

/// Eye sockets, slits and keyholes: the darkest dark, with a cold tint.
const SOCKET: Mat = Mat::new(layer::PLAIN, 0.016, 0.016, 0.022);
/// Rank cloth: dull blood red, the accent of elites and the boss.
const BLOOD_CLOTH: Mat = Mat::new(layer::CLOTH, 0.4, 0.06, 0.045);
/// Old rust-dark iron on undead gear.
const RUSTED: Mat = Mat::new(layer::IRON, 0.78, 0.66, 0.56);

const SWORD_STEEL: Mat = Mat::new(layer::STEEL, 0.8, 0.83, 0.92);
const SWORD_GUARD: Mat = Mat::new(layer::STEEL, 0.4, 0.37, 0.35);
const SWORD_GRIP: Mat = Mat::new(layer::LEATHER, 0.78, 0.7, 0.62);

// ---------------------------------------------------------------------------
// The models.

/// A walking skeleton, mid-stride: left foot forward, right hand reaching.
fn skeleton(art: &mut Art) {
    // Old tan bone, never white; the shade is the dirtier underside.
    let bone = Mat::new(layer::BONE, 0.9, 0.84, 0.7);
    let shade = Mat::new(layer::BONE, 0.62, 0.57, 0.48);
    let rag = Mat::new(layer::CLOTH, 0.2, 0.17, 0.11);

    // Skull: a rounded cranium, a flat face with dark sockets, and a jaw,
    // built a size up so the head reads from across a room.
    art.scaled(SKULL_PIVOT, SKULL_SCALE, |art| skull(art, bone));

    // Spine, neck and lumbar vertebrae.
    art.limb(
        Vec3::new(0.0, 0.45, 0.045),
        Vec3::new(0.0, 0.82, 0.02),
        0.02,
        0.017,
        4,
        shade,
    );
    for y in [0.53, 0.56] {
        art.cuboid(
            Vec3::new(0.0, y, 0.045),
            Vec3::new(0.03, 0.011, 0.022),
            bone,
        );
    }

    // Ribcage: two-sided hoops, open at the front, dipping towards the
    // breastbone.
    let ribs = [
        (0.745, 0.08, 0.056),
        (0.705, 0.097, 0.066),
        (0.665, 0.103, 0.07),
        (0.625, 0.096, 0.066),
    ];
    for (y, rx, rz) in ribs {
        let points: Vec<Vec3> = (0..=6)
            .map(|k| {
                let a = 0.55 + (TAU - 1.1) * k as f32 / 6.0;
                let dip = 0.025 * (1.0 + a.cos()) * 0.5;
                Vec3::new(rx * a.sin(), y - dip, -0.005 - rz * a.cos())
            })
            .collect();
        art.band(&points, 0.024, bone, shade);
    }
    art.beam(
        Vec3::new(0.0, 0.6, -0.072),
        Vec3::new(0.0, 0.765, -0.062),
        Vec2::new(0.014, 0.007),
        Vec2::new(0.017, 0.007),
        bone,
    );
    // Collarbones, ending in knobbly shoulders.
    art.mirrored(|a| {
        a.limb(
            Vec3::new(0.01, 0.768, -0.056),
            Vec3::new(0.14, 0.776, -0.005),
            0.013,
            0.017,
            4,
            bone,
        );
    });

    // Pelvis: the sacrum, two flaring hip blades and the pubic arch.
    art.taper(
        Affine3A::from_translation(Vec3::new(0.0, 0.0, 0.035)),
        0.43,
        Vec2::new(0.02, 0.016),
        0.51,
        Vec2::new(0.034, 0.018),
        bone,
    );
    art.mirrored(|a| {
        a.taper(
            along(
                Vec3::new(0.028, 0.45, 0.014),
                Vec3::new(0.084, 0.515, 0.0),
                1.0,
                1.0,
            ),
            0.0,
            Vec2::new(0.016, 0.012),
            1.0,
            Vec2::new(0.032, 0.008),
            bone,
        );
        a.limb(
            Vec3::new(0.065, 0.45, -0.008),
            Vec3::new(0.0, 0.425, -0.036),
            0.013,
            0.013,
            4,
            bone,
        );
    });
    // A rotted loincloth hanging from the hips.
    art.beam(
        Vec3::new(0.0, 0.47, -0.05),
        Vec3::new(0.0, 0.33, -0.075),
        Vec2::new(0.05, 0.006),
        Vec2::new(0.036, 0.005),
        rag,
    );

    // Legs: left forward, right pushing off behind. Slightly over-thick, so
    // they read as bones at a distance rather than as wires.
    let legs = [
        (
            Vec3::new(-0.07, 0.46, 0.0),
            Vec3::new(-0.08, 0.265, -0.07),
            Vec3::new(-0.08, 0.05, -0.085),
        ),
        (
            Vec3::new(0.07, 0.46, 0.0),
            Vec3::new(0.08, 0.25, 0.045),
            Vec3::new(0.08, 0.075, 0.13),
        ),
    ];
    for (hip, knee, ankle) in legs {
        art.bone(hip, knee, 0.025, bone);
        art.bone(knee, ankle, 0.02, bone);
    }
    let feet = [
        (
            Vec3::new(-0.08, 0.018, -0.06),
            Vec3::new(-0.085, 0.01, -0.185),
        ),
        (Vec3::new(0.08, 0.062, 0.15), Vec3::new(0.08, 0.01, 0.045)),
    ];
    for (heel, toe) in feet {
        art.beam(
            heel,
            toe,
            Vec2::new(0.022, 0.018),
            Vec2::new(0.032, 0.01),
            bone,
        );
    }

    // Arms: the right reaches for the player, the left swings back.
    for (shoulder, elbow, wrist) in SKELETON_ARMS {
        art.bone(shoulder, elbow, 0.02, bone);
        art.bone(elbow, wrist, 0.016, bone);
        claw_hand(art, elbow, wrist, (0.048, 0.055, 0.009), bone, bone);
    }
}

/// The skeleton's arms: shoulder, elbow and wrist, right then left.
const SKELETON_ARMS: [(Vec3, Vec3, Vec3); 2] = [
    (
        Vec3::new(0.14, 0.765, 0.0),
        Vec3::new(0.168, 0.635, -0.1),
        Vec3::new(0.14, 0.625, -0.27),
    ),
    (
        Vec3::new(-0.14, 0.765, 0.0),
        Vec3::new(-0.168, 0.6, 0.05),
        Vec3::new(-0.16, 0.455, 0.0),
    ),
];
/// The skull is modelled at the old size and scaled up about the top of
/// the neck.
const SKULL_PIVOT: Vec3 = Vec3::new(0.0, 0.82, -0.02);
const SKULL_SCALE: f32 = 1.15;

/// The skull at its modelled size: cranium, face, sockets, teeth and jaw.
fn skull(art: &mut Art, bone: Mat) {
    art.ball(
        Vec3::new(0.0, 0.886, -0.016),
        Vec3::new(0.066, 0.064, 0.076),
        8,
        4,
        bone,
    );
    art.taper(
        Affine3A::from_translation(Vec3::new(0.0, 0.0, -0.058)),
        0.836,
        Vec2::new(0.04, 0.032),
        0.884,
        Vec2::new(0.054, 0.032),
        bone,
    );
    art.taper(
        Affine3A::from_translation(Vec3::new(0.0, 0.0, -0.05)),
        0.8,
        Vec2::new(0.03, 0.035),
        0.832,
        Vec2::new(0.04, 0.035),
        bone,
    );
    let face = -0.0915;
    art.mirrored(|a| {
        front_poly(
            a,
            face,
            &[
                (0.008, 0.861),
                (0.03, 0.854),
                (0.043, 0.865),
                (0.04, 0.88),
                (0.022, 0.885),
                (0.008, 0.876),
            ],
            SOCKET,
        );
    });
    front_poly(
        art,
        face,
        &[(-0.009, 0.839), (0.009, 0.839), (0.0, 0.853)],
        SOCKET,
    );
    // Clenched teeth: the line of the mouth and the gaps between teeth.
    front_poly(
        art,
        -0.0865,
        &[
            (-0.034, 0.829),
            (0.034, 0.829),
            (0.036, 0.834),
            (-0.036, 0.834),
        ],
        SOCKET,
    );
    for x in [-0.022, -0.008, 0.008, 0.022] {
        let w = 0.0022;
        front_poly(
            art,
            face,
            &[
                (x - w, 0.836),
                (x + w, 0.836),
                (x + w, 0.846),
                (x - w, 0.846),
            ],
            SOCKET,
        );
        front_poly(
            art,
            -0.0865,
            &[(x - w, 0.82), (x + w, 0.82), (x + w, 0.829), (x - w, 0.829)],
            SOCKET,
        );
    }
}

/// A hand at `wrist`, continuing the forearm from `elbow`: a palm and three
/// splayed fingers that curl down. `size` is the palm length, finger length
/// and finger radius.
fn claw_hand(art: &mut Art, elbow: Vec3, wrist: Vec3, size: (f32, f32, f32), palm: Mat, nail: Mat) {
    let (length, finger, r) = size;
    let dir = (wrist - elbow).normalize();
    let end = wrist + dir * length;
    let half = length * 0.5;
    art.beam(
        wrist,
        end,
        Vec2::new(half * 0.9, r * 1.2),
        Vec2::new(half * 1.2, r),
        palm,
    );
    let frame = along(wrist, end, 1.0, 1.0);
    let side = frame.transform_vector3(Vec3::X).normalize();
    let curl = frame.transform_vector3(Vec3::Z).normalize();
    for s in [-1.0, 0.0, 1.0] {
        let base = end + side * (s * half * 0.8);
        let tip = base + (dir + side * (s * 0.35) + curl * 0.55).normalize() * finger;
        art.cone(base, tip, r, 3, nail);
    }
}

/// A hunched ghoul loping forward, jaw agape, both claws reaching.
fn ghoul(art: &mut Art) {
    // Pale grey-green dead skin, darker and stained in the creases; its
    // one accent is the blood on its claws and in its mouth.
    let skin = Mat::new(layer::FLESH, 0.62, 0.68, 0.56);
    let dark_skin = Mat::new(layer::FLESH, 0.38, 0.42, 0.33);
    let gore = Mat::new(layer::FLESH, 0.4, 0.12, 0.085);
    let claw = Mat::new(layer::BONE, 0.6, 0.52, 0.4);
    let tooth = Mat::new(layer::BONE, 0.85, 0.78, 0.6);
    let maw = Mat::new(layer::PLAIN, 0.12, 0.014, 0.012);
    // Dull yellow eyes that catch the torch, not lamps.
    let eye = Mat::new(layer::PLAIN, 0.75, 0.64, 0.28);
    let rag = Mat::new(layer::CLOTH, 0.2, 0.16, 0.1);

    // Torso: pitched steeply forward from the hips to the shoulders.
    let pelvis = Vec3::new(0.0, 0.40, 0.10);
    let shoulders = Vec3::new(0.0, 0.65, -0.11);
    art.lathe(
        along(pelvis, shoulders, 1.2, 0.95),
        &[
            (0.0, 0.072),
            (0.35, 0.078),
            (0.7, 0.112),
            (0.92, 0.106),
            (1.0, 0.06),
        ],
        6,
        PI / 6.0,
        skin,
    );
    // The hunch, with knobs of spine standing out along it.
    art.ball(
        Vec3::new(0.0, 0.655, -0.005),
        Vec3::new(0.116, 0.095, 0.108),
        6,
        4,
        skin,
    );
    for (at, dir) in GHOUL_SPINE {
        art.cone(at, at + dir.normalize() * 0.042, 0.019, 3, claw);
    }
    // A rag hanging from the hips.
    art.beam(
        Vec3::new(0.0, 0.42, 0.0),
        Vec3::new(0.0, 0.29, -0.025),
        Vec2::new(0.05, 0.012),
        Vec2::new(0.04, 0.008),
        rag,
    );

    // Neck and head, thrust forward and low, a size up so the face reads.
    art.scaled(GHOUL_NECK, 1.12, |art| {
        ghoul_head(art, skin, dark_skin, tooth, maw, eye)
    });

    // Long arms, both reaching; the right higher and further.
    let arms = [
        (
            Vec3::new(0.11, 0.63, -0.11),
            Vec3::new(0.175, 0.52, -0.22),
            Vec3::new(0.15, 0.46, -0.42),
        ),
        (
            Vec3::new(-0.11, 0.63, -0.11),
            Vec3::new(-0.18, 0.46, -0.17),
            Vec3::new(-0.155, 0.33, -0.33),
        ),
    ];
    for (shoulder, elbow, wrist) in arms {
        art.limb(shoulder, elbow, 0.042, 0.032, 5, skin);
        art.limb(elbow, wrist, 0.034, 0.025, 5, skin);
        claw_hand(art, elbow, wrist, (0.058, 0.095, 0.011), gore, claw);
    }

    // Crouched legs: left forward, right behind on its toes.
    let legs = [
        (
            Vec3::new(-0.075, 0.39, 0.1),
            Vec3::new(-0.12, 0.24, -0.04),
            Vec3::new(-0.11, 0.06, 0.03),
            Vec3::new(-0.11, 0.028, 0.05),
            Vec3::new(-0.12, 0.014, -0.08),
        ),
        (
            Vec3::new(0.075, 0.39, 0.1),
            Vec3::new(0.12, 0.23, 0.04),
            Vec3::new(0.12, 0.08, 0.18),
            Vec3::new(0.12, 0.07, 0.2),
            Vec3::new(0.12, 0.014, 0.09),
        ),
    ];
    for (hip, knee, ankle, heel, toe) in legs {
        art.limb(hip, knee, 0.05, 0.036, 5, skin);
        art.limb(knee, ankle, 0.036, 0.025, 5, skin);
        art.beam(
            heel,
            toe,
            Vec2::new(0.028, 0.028),
            Vec2::new(0.04, 0.013),
            dark_skin,
        );
    }
}

/// Knobs of spine along the ghoul's hunch: where each stands and which way
/// it points.
const GHOUL_SPINE: [(Vec3, Vec3); 5] = [
    (Vec3::new(0.0, 0.742, -0.035), Vec3::new(0.0, 1.0, -0.2)),
    (Vec3::new(0.0, 0.736, 0.035), Vec3::new(0.0, 1.0, 0.4)),
    (Vec3::new(0.0, 0.7, 0.09), Vec3::new(0.0, 0.7, 0.8)),
    (Vec3::new(0.0, 0.628, 0.138), Vec3::new(0.0, 0.5, 1.0)),
    (Vec3::new(0.0, 0.545, 0.155), Vec3::new(0.0, 0.4, 1.0)),
];
/// Where the ghoul's neck leaves its shoulders: the head is scaled up
/// about this point.
const GHOUL_NECK: Vec3 = Vec3::new(0.0, 0.62, -0.12);

/// The ghoul's neck and head at their modelled size: skull, snout, brow,
/// gaping jaw and maw, fangs, eyes and ears.
fn ghoul_head(art: &mut Art, skin: Mat, dark_skin: Mat, tooth: Mat, maw: Mat, eye: Mat) {
    art.limb(
        Vec3::new(0.0, 0.65, -0.09),
        Vec3::new(0.0, 0.595, -0.21),
        0.042,
        0.034,
        5,
        dark_skin,
    );
    art.ball(
        Vec3::new(0.0, 0.6, -0.235),
        Vec3::new(0.06, 0.055, 0.068),
        6,
        4,
        skin,
    );
    // Snout and a heavy brow.
    art.beam(
        Vec3::new(0.0, 0.59, -0.24),
        Vec3::new(0.0, 0.58, -0.335),
        Vec2::new(0.05, 0.024),
        Vec2::new(0.032, 0.016),
        skin,
    );
    art.beam(
        Vec3::new(0.0, 0.623, -0.27),
        Vec3::new(0.0, 0.613, -0.31),
        Vec2::new(0.058, 0.01),
        Vec2::new(0.05, 0.008),
        dark_skin,
    );
    // The lower jaw hangs wide open.
    let hinge = Vec3::new(0.0, 0.563, -0.235);
    let jaw_tip = hinge + Vec3::new(0.0, -0.62, -0.78).normalize() * 0.095;
    art.beam(
        hinge,
        jaw_tip,
        Vec2::new(0.042, 0.012),
        Vec2::new(0.026, 0.009),
        skin,
    );
    // The maw between the jaws.
    let throat = std::array::from_fn(|i| {
        let x = sign(i, 0);
        match (i & 2 != 0, i & 4 != 0) {
            // Front bottom, front top, back bottom, back top.
            (false, false) => Vec3::new(x * 0.022, 0.515, -0.293),
            (true, false) => Vec3::new(x * 0.028, 0.565, -0.322),
            (false, true) => Vec3::new(x * 0.034, 0.551, -0.24),
            (true, true) => Vec3::new(x * 0.038, 0.57, -0.25),
        }
    });
    art.hexa(throat, maw);
    // Fangs, top and bottom.
    for x in [-0.022, -0.008, 0.008, 0.022] {
        let base = Vec3::new(x, 0.567, -0.317 + 0.4 * f32::abs(x));
        art.cone(base, base + Vec3::new(0.0, -0.03, 0.002), 0.0065, 3, tooth);
    }
    for x in [-0.017, 0.017] {
        let base = Vec3::new(x, 0.519, -0.288);
        art.cone(base, base + Vec3::new(0.0, 0.026, -0.004), 0.0065, 3, tooth);
    }
    // Small, mean, yellow eyes under the brow, and ears swept back.
    art.mirrored(|a| {
        a.cuboid(
            Vec3::new(0.026, 0.603, -0.296),
            Vec3::new(0.01, 0.007, 0.008),
            eye,
        );
        a.cone(
            Vec3::new(0.05, 0.61, -0.225),
            Vec3::new(0.105, 0.65, -0.175),
            0.018,
            3,
            dark_skin,
        );
    });
}

/// What an elite skeleton wears over its bones: a rusted crested helm, one
/// heavy pauldron, and rank cloth in dull blood red (a sash and a tabard).
fn skeleton_elite_gear(art: &mut Art) {
    art.scaled(SKULL_PIVOT, SKULL_SCALE, |art| {
        // The helm sits on the cranium down to the brow, as modelled.
        let dome = Affine3A::from_scale_rotation_translation(
            Vec3::new(1.0, 1.0, 1.12),
            Quat::IDENTITY,
            Vec3::new(0.0, 0.0, -0.016),
        );
        art.lathe(
            dome,
            &[(0.884, 0.078), (0.91, 0.074), (0.94, 0.052), (0.962, 0.0)],
            8,
            PI / 8.0,
            RUSTED,
        );
        art.revolve(
            dome,
            &[(0.878, 0.083), (0.892, 0.083)],
            8,
            PI / 8.0,
            true,
            RUSTED,
        );
        // A nasal guard down over the nose, and a crest front to back.
        art.beam(
            Vec3::new(0.0, 0.89, -0.099),
            Vec3::new(0.0, 0.846, -0.098),
            Vec2::new(0.008, 0.004),
            Vec2::new(0.006, 0.004),
            RUSTED,
        );
        art.taper(
            Affine3A::from_translation(Vec3::new(0.0, 0.0, -0.014)),
            0.935,
            Vec2::new(0.008, 0.07),
            0.99,
            Vec2::new(0.0, 0.04),
            RUSTED,
        );
    });
    // One pauldron on the left shoulder, spiked.
    art.ball(
        Vec3::new(-0.155, 0.79, 0.005),
        Vec3::new(0.068, 0.042, 0.072),
        6,
        3,
        RUSTED,
    );
    art.cone(
        Vec3::new(-0.17, 0.82, 0.005),
        Vec3::new(-0.2, 0.89, 0.01),
        0.016,
        4,
        RUSTED,
    );
    // A sash from the right shoulder across the ribs to the left hip, and
    // a tabard over the loincloth.
    art.beam(
        Vec3::new(0.11, 0.775, -0.08),
        Vec3::new(-0.075, 0.48, -0.095),
        Vec2::new(0.024, 0.005),
        Vec2::new(0.022, 0.005),
        BLOOD_CLOTH,
    );
    art.beam(
        Vec3::new(0.0, 0.485, -0.066),
        Vec3::new(0.0, 0.3, -0.095),
        Vec2::new(0.06, 0.006),
        Vec2::new(0.046, 0.005),
        BLOOD_CLOTH,
    );
}

/// What marks an elite ghoul: horns swept back from the brow, taller spines
/// along its hunch, and a rusted, spiked iron collar.
fn ghoul_elite_gear(art: &mut Art) {
    let horn = Mat::new(layer::BONE, 0.5, 0.44, 0.34);
    art.scaled(GHOUL_NECK, 1.12, |art| {
        art.mirrored(|a| {
            let path = [
                (Vec3::new(0.036, 0.632, -0.262), 0.019),
                (Vec3::new(0.068, 0.675, -0.235), 0.015),
                (Vec3::new(0.09, 0.705, -0.18), 0.01),
                (Vec3::new(0.085, 0.712, -0.115), 0.0),
            ];
            for w in path.windows(2) {
                let ((p, rp), (q, rq)) = (w[0], w[1]);
                a.tube(p, q, rp, rq, 5, horn);
            }
        });
    });
    for (at, dir) in GHOUL_SPINE.into_iter().take(4) {
        art.cone(at, at + dir.normalize() * 0.075, 0.024, 4, horn);
    }
    // The collar round the neck, with three spikes standing out of it.
    let (a, b) = (Vec3::new(0.0, 0.65, -0.09), Vec3::new(0.0, 0.595, -0.21));
    let (c0, c1) = (a.lerp(b, 0.2), a.lerp(b, 0.45));
    art.revolve(
        along(c0, c1, 1.0, 1.0),
        &[(0.0, 0.054), (1.0, 0.05)],
        6,
        PI / 6.0,
        false,
        RUSTED,
    );
    let frame = along(c0, c1, 1.0, 1.0);
    let (sx, sz) = (
        frame.transform_vector3(Vec3::X).normalize(),
        frame.transform_vector3(Vec3::Z).normalize(),
    );
    let mid = c0.lerp(c1, 0.5);
    for a in [-1.3, 0.0, 1.3] {
        // Round the top and sides of the neck, where they show.
        let out = sx * f32::sin(a) + sz * f32::cos(a);
        let base = mid + out * 0.048;
        art.cone(base, base + out * 0.04, 0.012, 3, RUSTED);
    }
}

/// An armoured brute in a wide stance, a spiked club raised in its right
/// fist, ready to bring it down.
fn brute(art: &mut Art) {
    // Dull iron and layered leather and hide in earth colours, with
    // tarnished brass as its one accent.
    let iron = Mat::new(layer::IRON, 0.8, 0.75, 0.7);
    let leather = Mat::new(layer::LEATHER, 1.0, 0.95, 0.9);
    let flesh = Mat::new(layer::FLESH, 0.66, 0.52, 0.41);
    let wood = Mat::new(layer::WOOD, 0.8, 0.75, 0.68);
    let brass = Mat::new(layer::STEEL, 0.66, 0.5, 0.26);
    // Eyes catching the torch through the slit: a dull ember, not a lamp.
    let slit_glow = Mat::new(layer::PLAIN, 1.4, 0.42, 0.07);
    let hide = Mat::new(layer::CLOTH, 0.4, 0.3, 0.2);
    let lining = Mat::new(layer::CLOTH, 0.1, 0.075, 0.055);

    // Legs: thick leather thighs, iron greaves and knee cops, heavy boots.
    let legs = [
        (
            Vec3::new(-0.13, 0.52, 0.03),
            Vec3::new(-0.17, 0.29, -0.08),
            Vec3::new(-0.17, 0.07, -0.05),
            Vec3::new(-0.17, 0.045, 0.01),
            Vec3::new(-0.17, 0.03, -0.17),
        ),
        (
            Vec3::new(0.13, 0.52, 0.03),
            Vec3::new(0.17, 0.28, 0.07),
            Vec3::new(0.18, 0.07, 0.12),
            Vec3::new(0.18, 0.045, 0.17),
            Vec3::new(0.18, 0.03, -0.01),
        ),
    ];
    for (hip, knee, ankle, heel, toe) in legs {
        art.tube(hip, knee, 0.08, 0.066, 6, leather);
        art.tube(knee, ankle, 0.07, 0.058, 6, iron);
        art.taper(
            along(
                knee + Vec3::new(0.0, -0.05, -0.03),
                knee + Vec3::new(0.0, 0.05, -0.04),
                1.0,
                1.0,
            ),
            0.0,
            Vec2::new(0.05, 0.04),
            1.0,
            Vec2::new(0.045, 0.03),
            iron,
        );
        art.beam(
            heel,
            toe,
            Vec2::new(0.055, 0.045),
            Vec2::new(0.06, 0.03),
            leather,
        );
    }

    // A kilt of ragged hide over the hips, and a heavy belt.
    art.drape(
        Vec3::new(0.0, 0.0, 0.02),
        (0.0, TAU),
        8,
        &[(0.34, 0.25, 0.2), (0.6, 0.23, 0.17)],
        &[0.0, 0.035, 0.0, 0.05, 0.01, 0.0, 0.04, 0.02],
        hide,
        Some(lining),
    );
    art.revolve(
        Affine3A::from_scale_rotation_translation(
            Vec3::new(1.0, 1.0, 0.78),
            Quat::IDENTITY,
            Vec3::new(0.0, 0.0, 0.02),
        ),
        &[(0.54, 0.25), (0.63, 0.255)],
        8,
        PI / 8.0,
        false,
        leather,
    );
    // A big brass buckle.
    art.cuboid(
        Vec3::new(0.0, 0.585, -0.182),
        Vec3::new(0.055, 0.048, 0.016),
        brass,
    );

    // A barrel chest in an iron breastplate, leaning forward, with a strap
    // round the belly.
    let (waist, neck) = (Vec3::new(0.0, 0.58, 0.03), Vec3::new(0.0, 1.08, -0.01));
    // Open ends: the waist is inside the belt, and the top (under the helm)
    // faces up, out of sight of anyone standing.
    art.revolve(
        along(waist, neck, 1.0, 0.72),
        &[
            (0.0, 0.22),
            (0.3, 0.25),
            (0.65, 0.29),
            (0.88, 0.27),
            (1.0, 0.15),
        ],
        8,
        PI / 8.0,
        false,
        iron,
    );
    let at = |t: f32| waist + (neck - waist) * t;
    art.revolve(
        along(at(0.36), at(0.46), 1.0, 0.72),
        &[(0.0, 0.29), (1.0, 0.3)],
        8,
        PI / 8.0,
        false,
        leather,
    );

    // A small head in a bucket helm, sunk between the shoulders, eyes
    // glinting through the slit.
    art.lathe(
        along(
            Vec3::new(0.0, 1.05, -0.04),
            Vec3::new(0.0, 1.245, -0.05),
            1.0,
            1.0,
        ),
        &[(0.0, 0.08), (0.72, 0.085), (1.0, 0.0)],
        8,
        PI / 8.0,
        iron,
    );
    // A blade of a crest from brow to nape, so the helm is not a bucket.
    art.taper(
        Affine3A::from_translation(Vec3::new(0.0, 0.0, -0.045)),
        1.19,
        Vec2::new(0.012, 0.1),
        1.29,
        Vec2::new(0.0, 0.06),
        iron,
    );
    let (y, w, h) = (1.16, 0.055, 0.009);
    front_poly(
        art,
        -0.1215,
        &[(-w, y - h), (w, y - h), (w, y + h), (-w, y + h)],
        SOCKET,
    );
    art.mirrored(|a| {
        front_poly(
            a,
            -0.1225,
            &[
                (0.016, y - 0.005),
                (0.036, y - 0.005),
                (0.036, y + 0.005),
                (0.016, y + 0.005),
            ],
            slit_glow,
        );
    });

    // Pauldrons, each over a second plate and topped with a spike and a
    // brass boss: the brute's silhouette is all shoulder.
    art.mirrored(|a| {
        a.ball(
            Vec3::new(0.3, 1.02, 0.01),
            Vec3::new(0.15, 0.105, 0.16),
            8,
            4,
            iron,
        );
        a.taper(
            along(
                Vec3::new(0.33, 0.99, 0.01),
                Vec3::new(0.43, 0.86, 0.01),
                1.0,
                1.0,
            ),
            0.0,
            Vec2::new(0.04, 0.15),
            1.0,
            Vec2::new(0.03, 0.13),
            iron,
        );
        a.cuboid(
            Vec3::new(0.31, 1.06, -0.14),
            Vec3::new(0.03, 0.03, 0.012),
            brass,
        );
        a.cone(
            Vec3::new(0.32, 1.09, 0.01),
            Vec3::new(0.37, 1.2, 0.02),
            0.028,
            4,
            iron,
        );
    });

    // Left arm hangs forward, fist clenched; right arm raises the club.
    let arms = [
        (
            Vec3::new(-0.34, 0.97, 0.02),
            Vec3::new(-0.4, 0.74, -0.03),
            Vec3::new(-0.37, 0.53, -0.13),
        ),
        (
            Vec3::new(0.34, 0.97, 0.02),
            Vec3::new(0.42, 0.8, 0.05),
            Vec3::new(0.36, 0.99, -0.08),
        ),
    ];
    for (shoulder, elbow, wrist) in arms {
        art.limb(shoulder, elbow, 0.085, 0.072, 6, flesh);
        art.limb(elbow, wrist, 0.072, 0.06, 6, flesh);
        let d = wrist - elbow;
        art.tube(elbow + d * 0.3, elbow + d * 0.95, 0.08, 0.07, 6, iron);
        let fist = wrist + d.normalize() * 0.045;
        art.ball(fist, Vec3::new(0.07, 0.064, 0.07), 6, 3, leather);
    }

    // The club: a knotted haft swelling to an iron-banded, spiked head.
    let (elbow, wrist) = (arms[1].1, arms[1].2);
    let fist = wrist + (wrist - elbow).normalize() * 0.045;
    let dir = Vec3::new(0.0, 0.93, 0.37).normalize();
    let (butt, top) = (fist - dir * 0.1, fist + dir * 0.45);
    art.lathe(
        along(butt, top, 1.0, 1.0),
        &[(0.0, 0.03), (0.5, 0.045), (0.75, 0.084), (1.0, 0.07)],
        6,
        PI / 6.0,
        wood,
    );
    let at = |t: f32| butt + (top - butt) * t;
    art.revolve(
        along(at(0.62), at(0.7), 1.0, 1.0),
        &[(0.0, 0.08), (1.0, 0.084)],
        6,
        PI / 6.0,
        false,
        iron,
    );
    let frame = along(butt, top, 1.0, 1.0);
    let (sx, sz) = (
        frame.transform_vector3(Vec3::X).normalize(),
        frame.transform_vector3(Vec3::Z).normalize(),
    );
    for (t, a) in [
        (0.8, 0.0),
        (0.8, 2.1),
        (0.8, 4.2),
        (0.92, 1.05),
        (0.92, 3.15),
        (0.92, 5.25),
    ] {
        let out = sx * f32::sin(a) - sz * f32::cos(a);
        let base = at(t) + out * 0.07;
        art.cone(base, base + out * 0.06, 0.018, 3, iron);
    }
}

/// The lord of a layer: crowned and horned, blackened plate over a tattered
/// blood-red robe, a greatsword in the right hand and the left reaching out.
fn lord(art: &mut Art) {
    // Rank cloth in dull blood red is its accent; the crown and trim are
    // tarnished brass, the plate near-black steel.
    let robe = BLOOD_CLOTH;
    let cape = Mat::new(layer::CLOTH, 0.29, 0.045, 0.036);
    let lining = Mat::new(layer::CLOTH, 0.075, 0.03, 0.024);
    let plate = Mat::new(layer::STEEL, 0.25, 0.24, 0.25);
    let gold = Mat::new(layer::STEEL, 0.72, 0.52, 0.25);
    let horn = Mat::new(layer::BONE, 0.46, 0.39, 0.3);
    // Eyes burning like coals in the dark of the helm.
    let glow = Mat::new(layer::PLAIN, 4.0, 1.0, 0.14);

    // Robe skirts down to a ragged hem. Only the lower part shows its
    // lining, through the rags.
    let skirt = Vec3::new(0.0, 0.0, 0.02);
    art.drape(
        skirt,
        (0.0, TAU),
        12,
        &[(0.0, 0.36, 0.32), (0.42, 0.27, 0.22)],
        &[
            0.0, 0.07, 0.02, 0.1, 0.03, 0.0, 0.08, 0.01, 0.06, 0.12, 0.02, 0.05,
        ],
        robe,
        Some(lining),
    );
    art.drape(
        skirt,
        (0.0, TAU),
        12,
        &[(0.42, 0.27, 0.22), (0.8, 0.2, 0.16)],
        &[0.0],
        robe,
        None,
    );
    // Cape behind, from the shoulders to the floor.
    art.drape(
        Vec3::new(0.0, 0.0, 0.02),
        (1.75, TAU - 1.75),
        6,
        &[(0.0, 0.43, 0.43), (0.55, 0.34, 0.33), (1.08, 0.25, 0.21)],
        &[0.04, 0.0, 0.09, 0.02, 0.06, 0.1],
        cape,
        Some(lining),
    );

    // Breastplate, a gold belt and a high collar. The plate's ends are
    // hidden (in the robe below, and facing up out of sight above).
    art.revolve(
        along(
            Vec3::new(0.0, 0.74, 0.02),
            Vec3::new(0.0, 1.1, 0.0),
            1.0,
            0.76,
        ),
        &[(0.0, 0.19), (0.4, 0.21), (0.75, 0.23), (1.0, 0.14)],
        8,
        PI / 8.0,
        false,
        plate,
    );
    art.revolve(
        Affine3A::from_scale_rotation_translation(
            Vec3::new(1.0, 1.0, 0.8),
            Quat::IDENTITY,
            Vec3::new(0.0, 0.0, 0.02),
        ),
        &[(0.73, 0.235), (0.79, 0.24)],
        8,
        PI / 8.0,
        false,
        gold,
    );
    art.revolve(
        Affine3A::IDENTITY,
        &[(1.07, 0.085), (1.17, 0.11)],
        8,
        PI / 8.0,
        false,
        plate,
    );

    // Great pauldrons, spiked.
    art.mirrored(|a| {
        a.ball(
            Vec3::new(0.25, 1.06, 0.01),
            Vec3::new(0.15, 0.1, 0.15),
            8,
            4,
            plate,
        );
        a.taper(
            along(
                Vec3::new(0.27, 1.02, 0.01),
                Vec3::new(0.36, 0.9, 0.01),
                1.0,
                1.0,
            ),
            0.0,
            Vec2::new(0.1, 0.14),
            1.0,
            Vec2::new(0.08, 0.13),
            plate,
        );
        for (base, tip, r) in [
            (
                Vec3::new(0.27, 1.12, 0.01),
                Vec3::new(0.32, 1.27, 0.02),
                0.03,
            ),
            (
                Vec3::new(0.32, 1.1, -0.05),
                Vec3::new(0.39, 1.2, -0.08),
                0.022,
            ),
            (Vec3::new(0.32, 1.1, 0.07), Vec3::new(0.39, 1.2, 0.1), 0.022),
        ] {
            a.cone(base, tip, r, 3, gold);
        }
    });

    // The head: a dark helm with a black void for a face and burning eyes.
    art.ball(
        Vec3::new(0.0, 1.205, -0.01),
        Vec3::new(0.075, 0.085, 0.085),
        8,
        4,
        plate,
    );
    art.cuboid(
        Vec3::new(0.0, 1.19, -0.078),
        Vec3::new(0.05, 0.048, 0.018),
        SOCKET,
    );
    art.mirrored(|a| {
        front_poly(
            a,
            -0.0975,
            &[
                (0.01, 1.194),
                (0.036, 1.196),
                (0.034, 1.206),
                (0.012, 1.204),
            ],
            glow,
        );
    });
    // Crown.
    art.lathe(
        Affine3A::from_translation(Vec3::new(0.0, 0.0, -0.01)),
        &[(1.25, 0.082), (1.3, 0.09)],
        8,
        PI / 8.0,
        gold,
    );
    for k in 0..6 {
        let a = TAU * k as f32 / 6.0;
        let out = Vec3::new(a.sin(), 0.0, -a.cos());
        let base = Vec3::new(0.0, 1.29, -0.01) + out * 0.08;
        let height = if k == 0 { 0.1 } else { 0.07 };
        art.cone(base, base + out * 0.015 + Vec3::Y * height, 0.018, 3, gold);
    }
    // Horns sweeping out and up from the temples.
    art.mirrored(|a| {
        let path = [
            (Vec3::new(0.055, 1.235, 0.0), 0.038),
            (Vec3::new(0.14, 1.26, 0.02), 0.032),
            (Vec3::new(0.2, 1.31, 0.02), 0.022),
            (Vec3::new(0.225, 1.4, -0.03), 0.0),
        ];
        // Open tubes: each joint is buried in the next segment's end.
        for w in path.windows(2) {
            let ((p, rp), (q, rq)) = (w[0], w[1]);
            a.tube(p, q, rp, rq, 5, horn);
        }
    });

    // Arms in plate: the right holds the sword, the left reaches out.
    let arms = [
        (
            Vec3::new(0.24, 1.0, 0.02),
            Vec3::new(0.31, 0.83, -0.05),
            Vec3::new(0.3, 0.74, -0.19),
        ),
        (
            Vec3::new(-0.24, 1.0, 0.02),
            Vec3::new(-0.31, 0.92, -0.15),
            Vec3::new(-0.27, 0.95, -0.32),
        ),
    ];
    for (shoulder, elbow, wrist) in arms {
        art.limb(shoulder, elbow, 0.055, 0.046, 6, plate);
        art.limb(elbow, wrist, 0.046, 0.05, 6, plate);
    }
    let (elbow, wrist) = (arms[1].1, arms[1].2);
    claw_hand(art, elbow, wrist, (0.06, 0.07, 0.01), plate, plate);

    // The greatsword, held point down and forward.
    let (elbow, wrist) = (arms[0].1, arms[0].2);
    let grip = wrist + (wrist - elbow).normalize() * 0.035;
    art.ball(grip, Vec3::new(0.04, 0.045, 0.04), 6, 3, plate);
    let mut blade = Art::new(SWORD_DENSITY);
    sword(
        &mut blade,
        Mat::new(layer::STEEL, 0.5, 0.5, 0.52),
        gold,
        Mat::new(layer::LEATHER, 0.62, 0.48, 0.42),
        false,
    );
    let dir = Vec3::new(-0.03, -0.84, -0.54).normalize();
    let xf = Affine3A::from_scale_rotation_translation(
        Vec3::splat(1.6),
        Quat::from_rotation_arc(Vec3::Y, dir),
        grip,
    );
    art.append(&blade.mesh, xf);
}

/// A banded wooden chest with a rounded lid and a lock on the front.
fn chest(art: &mut Art) {
    let wood = Mat::new(layer::WOOD, 0.85, 0.8, 0.72);
    let iron = Mat::new(layer::IRON, 0.75, 0.72, 0.7);
    let brass = Mat::new(layer::STEEL, 0.66, 0.5, 0.26);

    // The lid's cross-section: heights and half depths, bottom to top.
    const LID: [(f32, f32); 4] = [(0.25, 0.18), (0.31, 0.18), (0.36, 0.145), (0.39, 0.075)];
    // Body and lid.
    let (hx, hz) = (0.28, 0.18);
    art.block(Vec3::new(-hx, 0.0, -hz), Vec3::new(hx, 0.25, hz), wood);
    let lid = |art: &mut Art, x: f32, half_x: f32, grow: f32, m: Mat| {
        for (i, w) in LID.windows(2).enumerate() {
            let ((y0, z0), (y1, z1)) = (w[0], w[1]);
            let top = if i == LID.len() - 2 { grow } else { 0.0 };
            art.taper(
                Affine3A::from_translation(Vec3::new(x, 0.0, 0.0)),
                y0,
                Vec2::new(half_x, z0 + grow),
                y1 + top,
                Vec2::new(half_x, z1 + grow),
                m,
            );
        }
    };
    lid(art, 0.0, hx, 0.0, wood);

    // Iron straps over body and lid, iron corners, rims at the lid seam and
    // the foot.
    let e = 0.007;
    art.mirrored(|a| {
        let (x0, x1) = (0.15, 0.19);
        a.block(
            Vec3::new(x0, 0.0, -hz - e),
            Vec3::new(x1, 0.25, hz + e),
            iron,
        );
        lid(a, (x0 + x1) / 2.0, (x1 - x0) / 2.0, e, iron);
        // Corners, front and back.
        for z in [-1.0, 1.0] {
            let (zn, zf) = (z * (hz + e), z * (hz - 0.03));
            a.block(
                Vec3::new(hx - 0.03, 0.0, zn.min(zf)),
                Vec3::new(hx + e, 0.25, zn.max(zf)),
                iron,
            );
        }
        // A handle on each end.
        a.block(
            Vec3::new(hx + e, 0.165, -0.05),
            Vec3::new(hx + 0.02, 0.19, 0.05),
            iron,
        );
    });
    art.block(
        Vec3::new(-hx - e, 0.24, -hz - e),
        Vec3::new(hx + e, 0.262, hz + e),
        iron,
    );
    art.block(
        Vec3::new(-hx - e, 0.0, -hz - e),
        Vec3::new(hx + e, 0.02, hz + e),
        iron,
    );

    // The lock: a brass plate over the seam with a keyhole.
    art.block(
        Vec3::new(-0.045, 0.16, -hz - 2.0 * e),
        Vec3::new(0.045, 0.3, -hz - e),
        brass,
    );
    let z = -hz - 2.0 * e - 0.0015;
    front_poly(
        art,
        z,
        &[
            (-0.007, 0.19),
            (0.007, 0.19),
            (0.004, 0.215),
            (-0.004, 0.215),
        ],
        SOCKET,
    );
    front_poly(
        art,
        z,
        &[
            (-0.006, 0.213),
            (0.006, 0.213),
            (0.011, 0.222),
            (0.006, 0.232),
            (-0.006, 0.232),
            (-0.011, 0.222),
        ],
        SOCKET,
    );
}

/// A straight arming sword standing on its grip: grip centred on the
/// origin, blade up +Y, edges along Z and flats facing ±X. About 0.59 long.
/// `fine` adds the detail worth having when it fills the player's view.
fn sword(art: &mut Art, steel: Mat, guard: Mat, grip: Mat, fine: bool) {
    // Blade: a flat hexagon in section (flats facing ±X, bevels to the
    // edges), tapering to the point.
    const HALF_THICK: f32 = 0.009;
    const HALF_WIDTH: f32 = 0.034;
    let blade = [(0.072, 0.8), (0.1, 1.0), (0.42, 0.78), (0.5, 0.0)];
    let section = Vec3::new(HALF_THICK / (PI / 3.0).sin(), 1.0, HALF_WIDTH);
    art.lathe(Affine3A::from_scale(section), &blade, 6, 0.0, steel);
    // A darker fuller down each flat.
    let fuller = Mat::new(
        steel.layer,
        steel.tint.x * 0.5,
        steel.tint.y * 0.5,
        steel.tint.z * 0.55,
    );
    let radius = |y: f32| 1.0 + (0.78 - 1.0) * (y - 0.1) / (0.42 - 0.1);
    let (y0, y1) = (0.11, 0.34);
    let (x0, x1) = (
        HALF_THICK * radius(y0) + 4e-4,
        HALF_THICK * radius(y1) + 4e-4,
    );
    let (z0, z1) = (0.006, 0.004);
    art.mirrored(|a| {
        a.quad(
            [
                Vec3::new(x0, y0, z0),
                Vec3::new(x0, y0, -z0),
                Vec3::new(x1, y1, -z1),
                Vec3::new(x1, y1, z1),
            ],
            fuller,
        );
    });
    if !fine {
        // A plain bar of a guard, a round grip and a block of a pommel.
        art.beam(
            Vec3::new(0.0, 0.062, -0.08),
            Vec3::new(0.0, 0.062, 0.08),
            Vec2::new(0.013, 0.01),
            Vec2::new(0.013, 0.01),
            guard,
        );
        art.tube(
            Vec3::new(0.0, -0.06, 0.0),
            Vec3::new(0.0, 0.06, 0.0),
            0.015,
            0.015,
            6,
            grip,
        );
        art.cuboid(Vec3::new(0.0, -0.068, 0.0), Vec3::splat(0.02), guard);
        return;
    }
    // Crossguard, flaring slightly to the tips.
    art.mirrored(|a| {
        a.beam(
            Vec3::new(0.0, 0.062, 0.0),
            Vec3::new(0.0, 0.07, 0.082),
            Vec2::new(0.016, 0.014),
            Vec2::new(0.015, 0.011),
            guard,
        );
    });
    art.cuboid(
        Vec3::new(0.0, 0.062, 0.0),
        Vec3::new(0.019, 0.016, 0.024),
        guard,
    );
    // Grip, wrapped, swelling a little in the middle.
    art.lathe(
        Affine3A::IDENTITY,
        &[
            (-0.052, 0.015),
            (-0.025, 0.0175),
            (0.025, 0.0175),
            (0.05, 0.015),
        ],
        6,
        PI / 6.0,
        grip,
    );
    // Pommel.
    art.ball(
        Vec3::new(0.0, -0.07, 0.0),
        Vec3::new(0.024, 0.023, 0.026),
        6,
        4,
        guard,
    );
}

// ---------------------------------------------------------------------------
// The other weapons, all held like the sword: grip (the lower hand, for
// two-handed ones) on the origin, business end up +Y, striking edge towards
// -Z. And the things they shoot, flying along -Z, centred on the origin.

// Held things are lit by the torch from close by, so their tints lean a
// little cool, enough to keep wood and metal from going orange.

/// Ash hafts, warm and well handled.
const HAFT: Mat = Mat::new(layer::WOOD, 0.75, 0.8, 0.95);
/// Forged heads: dark iron.
const HEAD: Mat = Mat::new(layer::IRON, 0.62, 0.64, 0.72);
/// A honed edge: grey steel along the iron, like the sword's blade.
const EDGE: Mat = Mat::new(layer::STEEL, 0.8, 0.83, 0.92);
/// Tarnished brass fittings.
const GOLD: Mat = Mat::new(layer::STEEL, 0.68, 0.55, 0.32);
/// Arcane crystal, frost blue: its blue runs high enough to stay blue in
/// shadow, as if it glowed, while red and green stay low enough that the
/// torch turns it pale frost rather than white.
const CRYSTAL: Mat = Mat::new(layer::PLAIN, 0.3, 0.9, 5.0);

/// A leather wrap from `y0` to `y1` around a haft lathed with `xf`.
fn grip_wrap(art: &mut Art, xf: Affine3A, y0: f32, y1: f32, r: f32) {
    art.lathe(xf, &[(y0, r), (y1, r)], 6, 0.0, SWORD_GRIP);
}

/// A bearded hatchet: an oval ash haft swelling at the butt, a wrapped
/// grip, and an iron head with a hooked beard and a honed steel edge. About
/// 0.55 long.
fn axe(art: &mut Art) {
    let oval = Affine3A::from_scale(Vec3::new(1.0, 1.0, 1.3));
    art.with_grain(Vec3::Y, |a| {
        a.lathe(
            oval,
            &[
                (-0.105, 0.015),
                (-0.096, 0.0205),
                (-0.078, 0.0172),
                (0.3, 0.0155),
                (0.448, 0.014),
            ],
            6,
            0.0,
            HAFT,
        );
    });
    grip_wrap(art, oval, -0.068, 0.062, 0.0185);

    // The eye round the haft, and a short flat poll behind it.
    art.block(
        Vec3::new(-0.018, 0.335, -0.025),
        Vec3::new(0.018, 0.44, 0.023),
        HEAD,
    );
    art.cuboid(
        Vec3::new(0.0, 0.3875, 0.03),
        Vec3::new(0.015, 0.034, 0.007),
        HEAD,
    );
    // The blade: the edge, the line where the bevel starts, and the cheek
    // at the eye, from the toe down round the beard.
    art.plate(
        Affine3A::IDENTITY,
        &[
            [
                (-0.128, 0.452, 0.0),
                (-0.108, 0.447, 0.0042),
                (-0.022, 0.432, 0.0105),
            ],
            [
                (-0.143, 0.415, 0.0),
                (-0.121, 0.413, 0.0042),
                (-0.022, 0.405, 0.011),
            ],
            [
                (-0.149, 0.375, 0.0),
                (-0.127, 0.375, 0.0042),
                (-0.022, 0.37, 0.011),
            ],
            [
                (-0.146, 0.335, 0.0),
                (-0.124, 0.338, 0.0042),
                (-0.022, 0.342, 0.0105),
            ],
            [
                (-0.132, 0.297, 0.0),
                (-0.111, 0.302, 0.0042),
                (-0.058, 0.315, 0.0085),
            ],
            [
                (-0.108, 0.262, 0.0),
                (-0.094, 0.268, 0.0036),
                (-0.08, 0.278, 0.006),
            ],
        ],
        &[EDGE, HEAD],
        true,
    );
}

/// A flanged mace: a wrapped grip with an iron pommel, a short ash haft
/// and an iron collar under a head of six pointed flanges round a spiked
/// core. About 0.58 long.
fn mace(art: &mut Art) {
    art.ball(
        Vec3::new(0.0, -0.08, 0.0),
        Vec3::new(0.022, 0.019, 0.022),
        6,
        3,
        HEAD,
    );
    art.lathe(
        Affine3A::IDENTITY,
        &[(-0.068, 0.015), (0.0, 0.0165), (0.062, 0.015)],
        6,
        PI / 6.0,
        SWORD_GRIP,
    );
    art.with_grain(Vec3::Y, |a| {
        a.revolve(
            Affine3A::IDENTITY,
            &[(0.06, 0.0145), (0.25, 0.0138)],
            6,
            PI / 6.0,
            false,
            HAFT,
        );
    });
    art.lathe(
        Affine3A::IDENTITY,
        &[(0.242, 0.0165), (0.272, 0.0185)],
        6,
        PI / 6.0,
        HEAD,
    );
    art.lathe(
        Affine3A::IDENTITY,
        &[(0.268, 0.019), (0.42, 0.019), (0.458, 0.0)],
        6,
        0.0,
        HEAD,
    );
    // Flanges on the core's corners, their inner edges buried in it: each
    // a hooked point over a notch and a rounded lower lobe.
    for k in 0..6 {
        art.plate(
            Affine3A::from_rotation_y(TAU * k as f32 / 6.0),
            &[
                [(-0.02, 0.445, 0.0025), (-0.011, 0.43, 0.0075)],
                [(-0.066, 0.41, 0.004), (-0.011, 0.405, 0.01)],
                [(-0.047, 0.385, 0.004), (-0.011, 0.385, 0.01)],
                [(-0.056, 0.335, 0.004), (-0.011, 0.335, 0.01)],
                [(-0.02, 0.282, 0.0025), (-0.011, 0.282, 0.0075)],
            ],
            &[HEAD],
            false,
        );
    }
}

/// A double-bitted greataxe: a long ash haft with an iron butt, a wrapped
/// grip for the lower hand, and two great crescent bits on iron langets
/// under a spike. About 0.9 long.
fn greataxe(art: &mut Art) {
    let oval = Affine3A::from_scale(Vec3::new(1.0, 1.0, 1.25));
    art.lathe(
        oval,
        &[(-0.218, 0.014), (-0.21, 0.02), (-0.17, 0.019)],
        6,
        0.0,
        HEAD,
    );
    art.with_grain(Vec3::Y, |a| {
        a.revolve(oval, &[(-0.18, 0.018), (0.58, 0.0165)], 6, 0.0, false, HAFT);
    });
    grip_wrap(art, oval, -0.075, 0.075, 0.0195);

    // The eye, the langets strapping it to the haft, and the spike on top.
    art.cuboid(
        Vec3::new(0.0, 0.5125, 0.0),
        Vec3::new(0.025, 0.0725, 0.032),
        HEAD,
    );
    art.mirrored(|a| {
        a.block(
            Vec3::new(0.0145, 0.36, -0.007),
            Vec3::new(0.0195, 0.445, 0.007),
            HEAD,
        );
    });
    art.cone(
        Vec3::new(0.0, 0.585, 0.0),
        Vec3::new(0.0, 0.69, 0.0),
        0.02,
        4,
        HEAD,
    );
    // Two crescent bits, front and back: edge, bevel line, and the back of
    // the crescent narrowing to the eye.
    for turn in [0.0, PI] {
        art.plate(
            Affine3A::from_rotation_y(turn),
            &[
                [
                    (-0.168, 0.668, 0.0),
                    (-0.152, 0.655, 0.0035),
                    (-0.138, 0.645, 0.006),
                ],
                [
                    (-0.19, 0.6, 0.0),
                    (-0.166, 0.598, 0.006),
                    (-0.075, 0.592, 0.013),
                ],
                [
                    (-0.2, 0.54, 0.0),
                    (-0.175, 0.54, 0.006),
                    (-0.03, 0.56, 0.015),
                ],
                [
                    (-0.2, 0.48, 0.0),
                    (-0.175, 0.48, 0.006),
                    (-0.03, 0.462, 0.015),
                ],
                [
                    (-0.19, 0.42, 0.0),
                    (-0.166, 0.422, 0.006),
                    (-0.075, 0.428, 0.013),
                ],
                [
                    (-0.168, 0.352, 0.0),
                    (-0.152, 0.365, 0.0035),
                    (-0.138, 0.375, 0.006),
                ],
            ],
            &[EDGE, HEAD],
            true,
        );
    }
}

/// A strung longbow in the YZ plane: the grip on the origin, the limbs
/// sweeping back towards +Z to horn nocks at y = +-0.4, and the string
/// straight between them behind the grip.
fn bow(art: &mut Art) {
    let yew = Mat::new(layer::WOOD, 0.82, 0.8, 0.86);
    let horn = Mat::new(layer::BONE, 0.42, 0.4, 0.42);
    let string = Mat::new(layer::PLAIN, 0.5, 0.45, 0.36);

    // How far each point of the stave is drawn back, and its half width
    // and depth: stout at the grip, slender at the tips.
    let bend = |y: f32| 0.09 * (y / 0.4).powi(2);
    let size = |y: f32| {
        let t = ((y.abs() - 0.05) / 0.345).clamp(0.0, 1.0);
        (0.013 - 0.0065 * t, 0.012 - 0.006 * t)
    };
    let path: Vec<(Vec3, f32, f32)> = [
        -0.395, -0.33, -0.26, -0.19, -0.12, -0.05, 0.05, 0.12, 0.19, 0.26, 0.33, 0.395,
    ]
    .into_iter()
    .map(|y| {
        let (rx, rz) = size(y);
        (Vec3::new(0.0, y, bend(y)), rx, rz)
    })
    .collect();
    art.with_grain(Vec3::Y, |a| a.sweep(&path, 6, PI / 6.0, Vec3::Z, true, yew));

    // The grip, bound in leather and bulging forward.
    art.lathe(
        Affine3A::from_scale_rotation_translation(
            Vec3::new(1.0, 1.0, 1.2),
            Quat::IDENTITY,
            Vec3::new(0.0, 0.0, -0.002),
        ),
        &[
            (-0.058, 0.0145),
            (-0.045, 0.016),
            (0.045, 0.016),
            (0.058, 0.0145),
        ],
        6,
        PI / 6.0,
        SWORD_GRIP,
    );

    // Horn nocks capping the tips, and the string between them.
    for s in [-1.0, 1.0] {
        let at = |y: f32| Vec3::new(0.0, s * y, bend(y));
        let dir = (at(0.4) - at(0.37)).normalize();
        art.cone(at(0.372), at(0.372) + dir * 0.036, 0.0068, 6, horn);
    }
    let z = bend(0.38) + 0.0045;
    art.beam(
        Vec3::new(0.0, -0.382, z),
        Vec3::new(0.0, 0.382, z),
        Vec2::splat(0.0016),
        Vec2::splat(0.0016),
        string,
    );
}

/// A mage's staff: a gnarled, knotted shaft with an iron butt and a
/// wrapped grip for the lower hand, splitting at the top into four roots
/// that clutch a glowing crystal. About 1.05 long.
fn staff(art: &mut Art) {
    let wood = Mat::new(layer::WOOD, 0.5, 0.48, 0.52);
    let root = Mat::new(layer::WOOD, 0.44, 0.42, 0.45);

    // (x, y, z, half width, half depth): straight through the grip, then
    // wandering and knotted.
    let path: Vec<(Vec3, f32, f32)> = [
        (0.0, -0.235, 0.0, 0.0165, 0.0165),
        (0.0, -0.13, 0.0, 0.018, 0.0175),
        (0.0, 0.1, 0.0, 0.018, 0.0175),
        (0.005, 0.17, -0.004, 0.025, 0.022),
        (0.004, 0.22, -0.002, 0.0175, 0.017),
        (-0.007, 0.33, 0.006, 0.017, 0.018),
        (-0.008, 0.41, 0.002, 0.023, 0.021),
        (-0.004, 0.46, -0.003, 0.0165, 0.017),
        (0.003, 0.55, -0.005, 0.017, 0.0165),
        (0.0, 0.6, 0.0, 0.019, 0.02),
        (0.0, 0.645, 0.0, 0.029, 0.029),
    ]
    .into_iter()
    .map(|(x, y, z, rx, rz)| (Vec3::new(x, y, z), rx * 1.1, rz * 1.1))
    .collect();
    art.with_grain(Vec3::Y, |a| a.sweep(&path, 5, 0.0, Vec3::Z, true, wood));
    art.lathe(
        Affine3A::IDENTITY,
        &[(-0.25, 0.016), (-0.2, 0.0228)],
        6,
        PI / 6.0,
        HEAD,
    );
    grip_wrap(art, Affine3A::IDENTITY, -0.07, 0.07, 0.0225);

    // Four roots on the diagonals, curling over the crystal.
    for k in 0..4 {
        let a = PI / 4.0 + k as f32 * PI / 2.0;
        let out = Vec3::new(a.sin(), 0.0, -a.cos());
        let curl = Vec3::new(a.cos(), 0.0, a.sin());
        let p = |r: f32, y: f32, c: f32| out * r + Vec3::Y * y + curl * c;
        art.with_grain(Vec3::Y, |a| {
            a.sweep(
                &[
                    (p(0.014, 0.62, 0.0), 0.012, 0.012),
                    (p(0.038, 0.665, 0.0), 0.0098, 0.0098),
                    (p(0.05, 0.718, 0.005), 0.0078, 0.0078),
                    (p(0.038, 0.772, 0.011), 0.0055, 0.0055),
                    (p(0.014, 0.808, 0.016), 0.0, 0.0),
                ],
                3,
                0.0,
                Vec3::Z,
                true,
                root,
            );
        });
    }
    art.lathe(
        Affine3A::IDENTITY,
        &[(0.652, 0.0), (0.712, 0.037), (0.75, 0.034), (0.855, 0.0)],
        6,
        PI / 6.0,
        CRYSTAL,
    );
}

/// A bone wand: a brass pommel, a leather grip, a tapering carved bone
/// rod and a brass cup holding a small glowing crystal. About 0.38 long.
fn wand(art: &mut Art) {
    let bone = Mat::new(layer::BONE, 0.8, 0.74, 0.62);
    let id = Affine3A::IDENTITY;
    art.lathe(
        id,
        &[
            (-0.076, 0.0),
            (-0.07, 0.0085),
            (-0.058, 0.0095),
            (-0.052, 0.0072),
        ],
        6,
        PI / 6.0,
        GOLD,
    );
    art.lathe(
        id,
        &[(-0.054, 0.0078), (0.0, 0.0088), (0.056, 0.0078)],
        6,
        PI / 6.0,
        SWORD_GRIP,
    );
    art.lathe(id, &[(0.054, 0.0094), (0.066, 0.0094)], 6, PI / 6.0, GOLD);
    art.revolve(
        id,
        &[
            (0.064, 0.0068),
            (0.1, 0.006),
            (0.105, 0.0073),
            (0.11, 0.0058),
            (0.168, 0.0052),
            (0.173, 0.0065),
            (0.178, 0.005),
            (0.25, 0.0044),
        ],
        6,
        PI / 6.0,
        false,
        bone,
    );
    // The cup and three little claws round the crystal.
    art.lathe(id, &[(0.244, 0.0046), (0.257, 0.0075)], 6, PI / 6.0, GOLD);
    for k in 0..3 {
        let a = TAU * k as f32 / 3.0;
        let out = Vec3::new(a.sin(), 0.0, -a.cos());
        art.cone(
            out * 0.0068 + Vec3::Y * 0.255,
            out * 0.0055 + Vec3::Y * 0.281,
            0.0022,
            3,
            GOLD,
        );
    }
    art.lathe(
        id,
        &[(0.252, 0.0), (0.276, 0.0105), (0.315, 0.0)],
        6,
        0.0,
        CRYSTAL,
    );
}

/// An arrow in flight along -Z: an iron broadhead on a socket, a birch
/// shaft, three fletches (the cock feather dyed red), thread bindings and
/// a horn nock. About 0.46 long.
fn arrow(art: &mut Art) {
    let shaft = Mat::new(layer::WOOD, 0.9, 0.88, 0.86);
    let feather = Mat::new(layer::BONE, 0.72, 0.7, 0.66);
    let dyed = Mat::new(layer::CLOTH, 0.42, 0.07, 0.05);
    let thread = Mat::new(layer::CLOTH, 0.2, 0.14, 0.1);
    let horn = Mat::new(layer::BONE, 0.42, 0.4, 0.42);
    let r = 0.0042;

    art.with_grain(Vec3::Z, |a| {
        a.limb(
            Vec3::new(0.0, 0.0, 0.215),
            Vec3::new(0.0, 0.0, -0.172),
            r,
            r,
            5,
            shaft,
        );
    });
    art.limb(
        Vec3::new(0.0, 0.0, -0.15),
        Vec3::new(0.0, 0.0, -0.175),
        0.0056,
        0.0058,
        5,
        HEAD,
    );
    // A flat diamond-section broadhead: broad up and down, thin side to
    // side.
    art.lathe(
        along(
            Vec3::new(0.0, 0.0, -0.172),
            Vec3::new(0.0, 0.0, -0.235),
            0.45,
            1.0,
        ),
        &[(0.0, 0.005), (0.35, 0.0135), (1.0, 0.0)],
        4,
        0.0,
        HEAD,
    );
    // Fletches at 120 degrees, the dyed one standing straight up.
    for k in 0..3 {
        let a = PI / 2.0 + TAU * k as f32 / 3.0;
        let out = Vec3::new(a.cos(), a.sin(), 0.0);
        let p = |z: f32, h: f32| out * h + Vec3::Z * z;
        let m = if k == 0 { dyed } else { feather };
        art.sheet(
            &[p(0.118, r), p(0.202, r), p(0.2, 0.017), p(0.165, 0.0155)],
            m,
            m,
        );
    }
    for (z0, z1) in [(0.11, 0.12), (0.199, 0.208)] {
        art.tube(
            Vec3::new(0.0, 0.0, z1),
            Vec3::new(0.0, 0.0, z0),
            r + 0.0009,
            r + 0.0009,
            5,
            thread,
        );
    }
    art.cuboid(
        Vec3::new(0.0, 0.0, 0.2205),
        Vec3::new(0.0046, 0.0046, 0.0065),
        horn,
    );
}

/// A magic bolt in flight along -Z, drawn glowing (unlit): a cluster of two
/// crossed crystal shards trailing a tapering, fading tail and a few
/// sparks. About 0.16 across and 0.35 long. Its faces carry their own
/// shading, since no light will.
fn bolt(art: &mut Art) {
    let first = art.mesh.vertices.len();
    // Frost blue, drawn glowing: pale at the heart, never white.
    let core = Mat::new(layer::PLAIN, 0.2, 0.34, 0.62);
    let spark = Mat::new(layer::PLAIN, 0.3, 0.45, 0.75);
    let z = |z: f32| Vec3::new(0.0, 0.0, z);

    art.lathe(
        along(z(-0.015), z(-0.175), 1.0, 1.0),
        &[(0.0, 0.0), (0.55, 0.055), (1.0, 0.0)],
        6,
        0.0,
        core,
    );
    art.lathe(
        along(
            Vec3::new(0.01, 0.008, -0.03),
            Vec3::new(-0.01, -0.008, -0.14),
            1.0,
            1.0,
        ),
        &[(0.0, 0.0), (0.5, 0.078), (1.0, 0.0)],
        6,
        PI / 6.0,
        core,
    );
    // The tail, dimming as it thins.
    for (z0, z1, r0, r1, k) in [
        (-0.04, 0.04, 0.04, 0.026, 0.8),
        (0.04, 0.11, 0.026, 0.013, 0.55),
        (0.11, 0.175, 0.013, 0.0, 0.3),
    ] {
        art.revolve(
            along(z(z0), z(z1), 1.0, 1.0),
            &[(0.0, r0), (1.0, r1)],
            5,
            PI / 5.0,
            false,
            Mat::new(layer::PLAIN, 0.16 * k, 0.3 * k, 0.55 * k),
        );
    }
    for (at, r) in [
        (Vec3::new(0.032, 0.022, 0.05), 0.011),
        (Vec3::new(-0.036, -0.01, 0.095), 0.009),
        (Vec3::new(0.014, -0.032, 0.14), 0.007),
    ] {
        art.ball(at, Vec3::splat(r), 4, 2, spark);
    }
    // Baked shading: lighter facing up and to the right, so the facets
    // read without a light.
    for v in &mut art.mesh.vertices[first..] {
        let n = Vec3::from(v.normal);
        let k = 0.85 + 0.3 * n.y + 0.12 * n.x;
        v.tint = (Vec3::from(v.tint) * k).to_array();
    }
}

/// Where a [`Model::Flame`] sits on a [`Model::Sconce`], in the sconce's
/// model space: on top of the stick's charred head.
pub const SCONCE_FLAME_BASE: Vec3 = Vec3::new(0.0, 1.075, -0.196);

/// A wall torch, unlit: a dark iron back plate on the wall, an arm and a
/// brace holding a ring, and through it a rough wooden stick leaning a
/// little out from the wall, its head wrapped in charred rag. Hung on the
/// wall plane z = 0, about a metre up, reaching about 0.2 out along -Z.
fn sconce(art: &mut Art) {
    let iron = Mat::new(layer::IRON, 0.55, 0.5, 0.46);
    let wood = Mat::new(layer::WOOD, 0.72, 0.6, 0.46);
    let rag = Mat::new(layer::CLOTH, 0.24, 0.19, 0.15);
    let at = |y: f32, z: f32| Vec3::new(0.0, y, z);

    // Back plate, flat on the wall.
    art.cuboid(at(0.86, -0.012), Vec3::new(0.045, 0.09, 0.012), iron);
    // Arm out to the ring, and a brace under it.
    let bar = Vec2::splat(0.011);
    art.beam(at(0.93, -0.02), at(0.93, -0.165), bar, bar, iron);
    art.beam(at(0.79, -0.02), at(0.925, -0.16), bar, bar, iron);
    art.lathe(
        along(at(0.905, -0.172), at(0.955, -0.172), 1.0, 1.0),
        &[(0.0, 0.03), (1.0, 0.036)],
        6,
        PI / 6.0,
        iron,
    );
    // The stick, through the ring, and its charred head.
    art.with_grain(Vec3::new(0.0, 1.0, -0.15), |art| {
        art.limb(at(0.82, -0.152), at(1.04, -0.19), 0.017, 0.024, 6, wood);
    });
    art.limb(at(1.0, -0.184), at(1.08, -0.197), 0.033, 0.028, 6, rag);
}

/// A torch's flame, drawn glowing (unlit): a bright yellow heart at its
/// base under two twisted orange tongues. About 0.1 across and 0.26 tall,
/// its base on the origin. Its faces carry their own shading.
fn flame(art: &mut Art) {
    let first = art.mesh.vertices.len();
    let heart = Mat::new(layer::PLAIN, 1.0, 0.82, 0.46);
    let tongue = Mat::new(layer::PLAIN, 1.0, 0.45, 0.12);
    let tip = Mat::new(layer::PLAIN, 0.95, 0.32, 0.07);

    art.lathe(
        along(Vec3::ZERO, Vec3::new(0.0, 0.26, 0.0), 1.0, 1.0),
        &[(0.0, 0.022), (0.22, 0.046), (0.55, 0.036), (1.0, 0.0)],
        5,
        0.0,
        tongue,
    );
    art.lathe(
        along(
            Vec3::new(0.01, 0.03, 0.006),
            Vec3::new(-0.014, 0.21, -0.01),
            1.0,
            1.0,
        ),
        &[(0.0, 0.03), (0.35, 0.04), (1.0, 0.0)],
        5,
        PI / 5.0,
        tip,
    );
    art.ball(
        Vec3::new(0.0, 0.066, 0.0),
        Vec3::new(0.047, 0.06, 0.047),
        6,
        3,
        heart,
    );
    // Baked shading: a touch lighter towards the top of each facet.
    for v in &mut art.mesh.vertices[first..] {
        let k = 0.9 + 0.1 * v.normal[1];
        v.tint = (Vec3::from(v.tint) * k).to_array();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::textures;

    /// The most triangles each model may have.
    fn budget(m: Model) -> usize {
        match m {
            Model::Arrow | Model::Bolt => 120,
            // The sub-boss and the boss get a little more.
            Model::Brute | Model::Lord => 720,
            Model::Skeleton | Model::Ghoul => 640,
            // The chest and the weapons.
            _ => 300,
        }
    }

    /// Weapons held like the sword: grip on the origin, business end up.
    const HELD: [Model; 6] = [
        Model::Sword,
        Model::Axe,
        Model::Mace,
        Model::Greataxe,
        Model::Staff,
        Model::Wand,
    ];

    /// The box each model must fit in, as (min, max).
    fn envelope(m: Model) -> (Vec3, Vec3) {
        match m {
            Model::Sword => (Vec3::new(-0.03, -0.1, -0.1), Vec3::new(0.03, 0.52, 0.1)),
            Model::Axe => (Vec3::new(-0.03, -0.12, -0.16), Vec3::new(0.03, 0.47, 0.05)),
            Model::Mace => (Vec3::new(-0.07, -0.11, -0.07), Vec3::new(0.07, 0.47, 0.07)),
            Model::Greataxe => (Vec3::new(-0.03, -0.23, -0.21), Vec3::new(0.03, 0.7, 0.21)),
            Model::Staff => (Vec3::new(-0.07, -0.26, -0.07), Vec3::new(0.07, 0.87, 0.07)),
            Model::Wand => (
                Vec3::new(-0.015, -0.08, -0.015),
                Vec3::new(0.015, 0.33, 0.015),
            ),
            // Grip on the origin, limbs at +-0.4, string behind.
            Model::Bow => (Vec3::new(-0.02, -0.43, -0.03), Vec3::new(0.02, 0.43, 0.11)),
            // Centred on the origin, flying along -Z.
            Model::Arrow => (Vec3::new(-0.02, -0.02, -0.24), Vec3::new(0.02, 0.02, 0.24)),
            Model::Bolt => (Vec3::new(-0.08, -0.08, -0.18), Vec3::new(0.08, 0.08, 0.18)),
            // Stands on the ground and fits under the ceiling, in one tile.
            _ => (Vec3::new(-0.5, -1e-4, -0.75), Vec3::new(0.5, 1.5, 0.75)),
        }
    }

    fn bounds(mesh: &MeshData) -> (Vec3, Vec3) {
        mesh.vertices.iter().fold(
            (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
            |(lo, hi), v| (lo.min(v.position.into()), hi.max(v.position.into())),
        )
    }

    /// Mean position of the vertices of `mesh` on texture layer `layer`.
    fn centroid(mesh: &MeshData, layer: u32) -> Vec3 {
        let points: Vec<Vec3> = mesh
            .vertices
            .iter()
            .filter(|v| v.layer == layer)
            .map(|v| Vec3::from(v.position))
            .collect();
        assert!(!points.is_empty(), "nothing on layer {layer}");
        points.iter().sum::<Vec3>() / points.len() as f32
    }

    fn triangles(mesh: &MeshData) -> impl Iterator<Item = [Vertex; 3]> + '_ {
        mesh.indices
            .chunks(3)
            .map(|t| [0, 1, 2].map(|i| mesh.vertices[t[i] as usize]))
    }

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
            let (lo, hi) = envelope(m);
            for v in &mesh.vertices {
                let p = Vec3::from(v.position);
                assert!(p.is_finite());
                assert!(
                    p.cmpge(lo).all() && p.cmple(hi).all(),
                    "{} at {p}",
                    m.name()
                );
                let normal = Vec3::from(v.normal);
                assert!((normal.length() - 1.0).abs() < 1e-3);
            }
        }
    }

    #[test]
    fn faces_are_wound_to_match_their_normals() {
        for m in Model::ALL {
            let mesh = build(m);
            for [a, b, c] in triangles(&mesh) {
                let [pa, pb, pc] = [a, b, c].map(|v| Vec3::from(v.position));
                let geometric = (pb - pa).cross(pc - pa).normalize();
                for v in [a, b, c] {
                    let stated = Vec3::from(v.normal);
                    assert!(
                        geometric.dot(stated) > 0.99,
                        "{}: face at {pa} wound {geometric}, says {stated}",
                        m.name()
                    );
                }
            }
        }
    }

    #[test]
    fn no_degenerate_triangles() {
        for m in Model::ALL {
            let mesh = build(m);
            for [a, b, c] in triangles(&mesh) {
                let [pa, pb, pc] = [a, b, c].map(|v| Vec3::from(v.position));
                let area2 = (pb - pa).cross(pc - pa).length();
                assert!(area2 >= MIN_AREA2, "{}: sliver at {pa}", m.name());
            }
        }
    }

    #[test]
    fn triangle_counts_stay_modest() {
        for m in Model::ALL {
            let tris = build(m).indices.len() / 3;
            assert!(tris <= budget(m), "{}: {tris} triangles", m.name());
        }
    }

    #[test]
    fn every_layer_used_exists() {
        let layers = textures::all().len() as u32;
        assert_eq!(layers, textures::layer::COUNT);
        for m in Model::ALL {
            for v in &build(m).vertices {
                assert!(v.layer < layers, "{} uses layer {}", m.name(), v.layer);
                assert!(Vec3::from(v.tint).is_finite() && v.tint.iter().all(|&t| t >= 0.0));
            }
        }
    }

    #[test]
    fn models_are_deterministic() {
        for m in Model::ALL {
            assert_eq!(build(m), build(m), "{}", m.name());
        }
    }

    #[test]
    fn models_are_distinct_and_roughly_their_size() {
        let height = |m: Model| {
            build(m)
                .vertices
                .iter()
                .map(|v| v.position[1])
                .fold(0.0, f32::max)
        };
        // Tallest point, low and high: the brute's club rises over its head.
        for (m, low, high) in [
            (Model::Skeleton, 0.9, 1.0),
            (Model::Ghoul, 0.7, 0.8),
            (Model::Brute, 1.2, 1.48),
            (Model::Lord, 1.35, 1.45),
            (Model::Chest, 0.38, 0.42),
        ] {
            let h = height(m);
            assert!(h >= low && h <= high, "{} is {h} tall", m.name());
        }
    }

    #[test]
    fn elites_wear_more_than_the_ordinary_model() {
        for m in Model::ALL {
            let Some(elite) = build_elite(m) else {
                continue;
            };
            let plain = build(m);
            // The ordinary body, unchanged, with gear on top.
            assert_eq!(elite.vertices[..plain.vertices.len()], plain.vertices[..]);
            let extra = (elite.indices.len() - plain.indices.len()) / 3;
            assert!(extra > 20 && extra <= 160, "{}: {extra} more", m.name());
            // Taller in silhouette, and still a sound mesh in one tile.
            let (lo, hi) = bounds(&elite);
            let (_, plain_hi) = bounds(&plain);
            assert!(hi.y > plain_hi.y, "{}: no taller", m.name());
            let (env_lo, env_hi) = envelope(m);
            assert!(lo.cmpge(env_lo).all() && hi.cmple(env_hi).all());
            for [a, b, c] in triangles(&elite) {
                let [pa, pb, pc] = [a, b, c].map(|v| Vec3::from(v.position));
                let n = (pb - pa).cross(pc - pa);
                assert!(n.length() >= MIN_AREA2, "{}: sliver at {pa}", m.name());
                assert!(n.normalize().dot(Vec3::from(a.normal)) > 0.99);
            }
        }
        // The enemies that can be elite have the gear.
        assert!(build_elite(Model::Skeleton).is_some());
        assert!(build_elite(Model::Ghoul).is_some());
        assert!(build_elite(Model::Sword).is_none());
    }

    #[test]
    fn creatures_face_minus_z() {
        // Each creature's head or reach is in front: more of it lies on -Z
        // above the waist than behind.
        for m in [Model::Skeleton, Model::Ghoul, Model::Lord] {
            let mesh = build(m);
            let min_z = mesh
                .vertices
                .iter()
                .map(|v| v.position[2])
                .fold(0.0, f32::min);
            let max_z = mesh
                .vertices
                .iter()
                .filter(|v| v.position[1] > 0.5)
                .map(|v| v.position[2])
                .fold(0.0, f32::max);
            assert!(-min_z > max_z, "{} faces the wrong way", m.name());
        }
    }

    #[test]
    fn held_weapons_stand_on_their_grips() {
        for m in HELD {
            let mesh = build(m);
            let (lo, hi) = bounds(&mesh);
            let size = hi - lo;
            // Longest along +Y, reaching a little below the hand and most
            // of the way above it.
            assert!(size.y > size.x && size.y > size.z, "{} lies down", m.name());
            assert!(lo.y < 0.0, "{} has nothing below the hand", m.name());
            assert!(hi.y > 3.0 * -lo.y, "{} is mostly below the hand", m.name());
            // The grip runs up the Y axis through the origin.
            for v in &mesh.vertices {
                let p = Vec3::from(v.position);
                if p.y.abs() < 0.04 {
                    assert!(p.x.hypot(p.z) < 0.03, "{}: grip at {p}", m.name());
                }
            }
        }
        // The axe's edge faces -Z: its bright steel is out in front.
        let axe = build(Model::Axe);
        assert!(centroid(&axe, layer::STEEL).z < -0.1);
        // The greataxe is clearly the heavier axe.
        let (alo, ahi) = bounds(&axe);
        let (glo, ghi) = bounds(&build(Model::Greataxe));
        assert!(ghi.y - glo.y > 1.4 * (ahi.y - alo.y));
        assert!(ghi.z - glo.z > 1.8 * (ahi.z - alo.z));
    }

    #[test]
    fn bow_is_strung_behind_its_grip() {
        let bow = build(Model::Bow);
        let (lo, hi) = bounds(&bow);
        assert!((hi.y - 0.4).abs() < 0.03 && (lo.y + 0.4).abs() < 0.03);
        // The string (the only plain part) is behind everything of the grip
        // (its leather), and the grip bulges towards -Z.
        let grip_back = bow
            .vertices
            .iter()
            .filter(|v| v.layer == layer::LEATHER)
            .map(|v| v.position[2])
            .fold(f32::MIN, f32::max);
        let string_front = bow
            .vertices
            .iter()
            .filter(|v| v.layer == layer::PLAIN)
            .map(|v| v.position[2])
            .fold(f32::MAX, f32::min);
        assert!(
            string_front > grip_back + 0.04,
            "{string_front} vs {grip_back}"
        );
        assert!(lo.z < 0.0);
        // The limbs sweep back: the tips are further towards +Z than the grip.
        let tip_z = |sign: f32| {
            bow.vertices
                .iter()
                .filter(|v| v.position[1] * sign > 0.38)
                .map(|v| v.position[2])
                .fold(f32::MAX, f32::min)
        };
        assert!(tip_z(1.0) > 0.05 && tip_z(-1.0) > 0.05);
    }

    #[test]
    fn missiles_fly_along_minus_z() {
        for m in [Model::Arrow, Model::Bolt] {
            let (lo, hi) = bounds(&build(m));
            let centre = (lo + hi) / 2.0;
            assert!(
                centre.length() < 0.01,
                "{} is centred at {centre}",
                m.name()
            );
            let size = hi - lo;
            assert!(
                size.z > size.x && size.z > size.y,
                "{} is not long in Z",
                m.name()
            );
        }
        // The arrow's iron head leads and its feathers trail.
        let arrow = build(Model::Arrow);
        assert!(centroid(&arrow, layer::IRON).z < -0.15);
        assert!(centroid(&arrow, layer::CLOTH).z > 0.1);
        // The bolt is fattest in front and tapers behind.
        let bolt = build(Model::Bolt);
        let reach = |front: bool| {
            bolt.vertices
                .iter()
                .filter(|v| (v.position[2] < 0.0) == front)
                .map(|v| v.position[0].hypot(v.position[1]))
                .fold(0.0, f32::max)
        };
        assert!(reach(true) > 1.25 * reach(false));
    }

    #[test]
    fn weapons_differ_in_silhouette() {
        let shapes: Vec<(Model, Vec3)> = HELD
            .into_iter()
            .chain([Model::Bow])
            .map(|m| {
                let (lo, hi) = bounds(&build(m));
                (m, hi - lo)
            })
            .collect();
        for (i, (a, sa)) in shapes.iter().enumerate() {
            for (b, sb) in &shapes[i + 1..] {
                let diff = (*sa - *sb).abs().max_element();
                assert!(
                    diff > 0.02,
                    "{} and {} are the same size",
                    a.name(),
                    b.name()
                );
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

    /// Every face of a convex solid built around `centre` faces away from it.
    fn assert_outward(art: &Art, centre: Vec3) {
        assert!(!art.mesh.is_empty());
        for [a, b, c] in triangles(&art.mesh) {
            let [pa, pb, pc] = [a, b, c].map(|v| Vec3::from(v.position));
            let mid = (pa + pb + pc) / 3.0;
            let n = (pb - pa).cross(pc - pa);
            assert!(n.dot(mid - centre) > 0.0, "face at {mid} faces inwards");
        }
    }

    #[test]
    fn kit_solids_face_outwards() {
        let m = Mat::new(0, 1.0, 1.0, 1.0);
        let c = Vec3::new(0.1, 0.5, -0.2);

        let mut art = Art::new(1.0);
        art.cuboid(c, Vec3::new(0.1, 0.2, 0.3), m);
        assert_eq!(art.mesh.indices.len(), 36);
        assert_outward(&art, c);

        let mut art = Art::new(1.0);
        art.taper(
            Affine3A::from_translation(c),
            -0.1,
            Vec2::new(0.2, 0.1),
            0.1,
            Vec2::new(0.0, 0.05),
            m,
        );
        assert_outward(&art, c);

        let mut art = Art::new(1.0);
        art.ball(c, Vec3::new(0.1, 0.2, 0.15), 7, 4, m);
        assert_outward(&art, c);

        let a = Vec3::new(0.3, 0.1, 0.2);
        let mut art = Art::new(1.0);
        art.limb(a, a + Vec3::new(0.1, 0.5, -0.3), 0.05, 0.03, 5, m);
        assert_outward(&art, a + Vec3::new(0.05, 0.25, -0.15));

        let mut art = Art::new(1.0);
        art.cone(a, a + Vec3::new(0.0, 0.0, -0.4), 0.05, 3, m);
        assert_outward(&art, a + Vec3::new(0.0, 0.0, -0.1));

        let mut art = Art::new(1.0);
        art.mirrored(|art| art.cuboid(c, Vec3::splat(0.05), m));
        assert_eq!(art.mesh.indices.len(), 72);
        let (left, right) = art.mesh.indices.split_at(36);
        let mut half = Art::new(1.0);
        half.mesh.vertices = art.mesh.vertices.clone();
        half.mesh.indices = left.to_vec();
        assert_outward(&half, c);
        half.mesh.indices = right.to_vec();
        assert_outward(&half, c * Vec3::new(-1.0, 1.0, 1.0));

        // A straight sweep is a prism; a tapering one a frustum.
        let mut art = Art::new(1.0);
        let path = [(a, 0.05, 0.03), (a + Vec3::new(0.1, 0.4, 0.1), 0.04, 0.02)];
        art.sweep(&path, 5, 0.3, Vec3::Z, true, m);
        assert_outward(&art, a + Vec3::new(0.05, 0.2, 0.05));

        // One plate cell, slanted and tapering to an edge, placed by a
        // rotation.
        let mut art = Art::new(1.0);
        let xf = Affine3A::from_rotation_translation(Quat::from_rotation_y(0.7), c);
        art.plate(
            xf,
            &[
                [(-0.12, 0.1, 0.0), (0.1, 0.08, 0.02)],
                [(-0.1, -0.1, 0.0), (0.1, -0.06, 0.02)],
            ],
            &[m],
            true,
        );
        assert_outward(&art, xf.transform_point3(Vec3::new(0.0, 0.0, 0.03)));
    }

    #[test]
    fn grain_runs_along_its_direction() {
        let m = Mat::new(0, 1.0, 1.0, 1.0);
        let mut art = Art::new(1.0);
        art.with_grain(Vec3::Y, |a| {
            a.limb(Vec3::ZERO, Vec3::Y, 0.1, 0.1, 6, m);
        });
        assert!(art.grain.is_none());
        // On every side face, U changes along the limb and V does not.
        for q in art.mesh.indices.chunks(3) {
            let [a, b] = [q[0], q[1]].map(|i| art.mesh.vertices[i as usize]);
            if a.normal[1].abs() > 0.5 {
                continue;
            }
            let dy = b.position[1] - a.position[1];
            if dy.abs() > 0.5 {
                assert!((b.uv[0] - a.uv[0]).abs() > 0.5 * dy.abs());
            }
        }
    }

    #[test]
    fn two_sided_parts_face_both_ways() {
        let m = Mat::new(0, 1.0, 1.0, 1.0);
        let mut art = Art::new(1.0);
        art.band(&[Vec3::ZERO, Vec3::X], 1.0, m, m);
        let normals: Vec<Vec3> = art
            .mesh
            .vertices
            .iter()
            .map(|v| Vec3::from(v.normal))
            .collect();
        assert!(normals.iter().any(|n| n.dot(Vec3::NEG_Z) > 0.99));
        assert!(normals.iter().any(|n| n.dot(Vec3::Z) > 0.99));

        let mut art = Art::new(1.0);
        art.sheet(
            &[Vec3::ZERO, Vec3::X, Vec3::new(1.0, 1.0, 0.0), Vec3::Y],
            m,
            m,
        );
        assert_eq!(art.mesh.indices.len(), 12);
        let normals: Vec<Vec3> = art
            .mesh
            .vertices
            .iter()
            .map(|v| Vec3::from(v.normal))
            .collect();
        assert!(normals.iter().any(|n| n.dot(Vec3::NEG_Z) > 0.99));
        assert!(normals.iter().any(|n| n.dot(Vec3::Z) > 0.99));
    }
}
