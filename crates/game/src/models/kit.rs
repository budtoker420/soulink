//! The modelling kit: the solids every model is built from, and the
//! finishes they share.

use super::*;

// ---------------------------------------------------------------------------
// The modelling kit.

/// Texture repeats per unit on creatures and props: twice the walls'
/// density, so small parts still show some of the painted detail.
pub(super) const DENSITY: f32 = 2.0;
/// The sword is seen up close, so it gets a finer texture.
pub(super) const SWORD_DENSITY: f32 = 4.0;
/// Triangles smaller than this (twice the area) are dropped as degenerate.
pub(super) const MIN_AREA2: f32 = 1e-7;

/// A surface finish: which texture layer, multiplied by which tint.
#[derive(Debug, Clone, Copy)]
pub(super) struct Mat {
    pub(super) tint: Vec3,
    pub(super) layer: u32,
}

impl Mat {
    pub(super) const fn new(layer: u32, r: f32, g: f32, b: f32) -> Mat {
        Mat {
            tint: Vec3::new(r, g, b),
            layer,
        }
    }
}

/// Not a layer but a mark: what a weapon, a piece of armour or a shield
/// has built of it is taken out of the thing and drawn glowing in its
/// rarity's colour ([`Model::ArmGlow`], [`Model::GearGlow`]). A gem in a
/// pommel, the inlay of a blade. It goes through every copy, turn and
/// mirror the kit makes, so it may be built wherever the part it sits on
/// is. Only [`Model::INLAID`] rarities may carry any.
pub(super) const LIT: u32 = u32::MAX;

/// What glows at its full strength (see [`LIT`]).
pub(super) const GLOWS: Mat = glows(1.0);

/// What glows `k` as bright as [`GLOWS`]: the floor of a cut gem, the
/// fainter end of an inlay.
pub(super) const fn glows(k: f32) -> Mat {
    Mat {
        tint: Vec3::new(k, k, k),
        layer: LIT,
    }
}

/// Corner order of a hexahedron: index bit 0 is +X, bit 1 the top, bit 2 +Z.
/// Each face lists its corners counter-clockwise as seen from outside.
pub(super) const HEXA_FACES: [[usize; 4]; 6] = [
    [0, 4, 6, 2], // -X
    [5, 1, 3, 7], // +X
    [4, 5, 7, 6], // +Z
    [1, 0, 2, 3], // -Z
    [6, 7, 3, 2], // +Y
    [0, 1, 5, 4], // -Y
];

/// -1 or +1 by bit `bit` of hexahedron corner `i`.
pub(super) fn sign(i: usize, bit: usize) -> f32 {
    if (i >> bit) & 1 == 1 { 1.0 } else { -1.0 }
}

/// A frame at `a` whose local +Y runs to `b` (local y 0..1 spans `a..b`),
/// with local X and Z scaled by `sx` and `sz`. Local Z leans towards world
/// +Z (or +Y when the axis itself runs mostly along Z), so a part's faces
/// line up with the model's front.
pub(super) fn along(a: Vec3, b: Vec3, sx: f32, sz: f32) -> Affine3A {
    let d = b - a;
    let len = d.length();
    let y = d / len;
    let hint = if y.z.abs() > 0.7 { Vec3::Y } else { Vec3::Z };
    let z = (hint - y * y.dot(hint)).normalize();
    let x = y.cross(z);
    Affine3A::from_mat3_translation(Mat3::from_cols(x * sx, y * len, z * sz), a)
}

/// A mesh under construction.
pub(super) struct Art {
    pub(super) mesh: MeshData,
    /// Texture repeats per unit of surface.
    pub(super) density: f32,
    /// If set, textures' U runs along this direction on every face it
    /// crosses: wood grain along a haft rather than round it.
    pub(super) grain: Option<Vec3>,
    /// Runs of vertices that belong to a part of a creature that moves by
    /// itself, as (first vertex, one past the last, part). Everything
    /// outside them is the torso.
    pub(super) parts: Vec<(usize, usize, usize)>,
    /// The rarity the thing is being made as, for weapons, armour and
    /// shields: common for everything else. A builder may ask it how fine
    /// its fittings are to be ([`Art::fine`]) and build more for the
    /// better ones; what every one of them gets without asking is its
    /// rarity's make of each finish and sheet it wears ([`Art::wrought`]).
    pub(super) rarity: Rarity,
}

impl Art {
    pub(super) fn new(density: f32) -> Art {
        Art {
            mesh: MeshData::default(),
            density,
            grain: None,
            parts: Vec::new(),
            rarity: Rarity::Common,
        }
    }

    /// Whether the thing is being made as one of `rarity` or better.
    pub(super) fn fine(&self, rarity: Rarity) -> bool {
        self.rarity as u32 >= rarity as u32
    }

    /// The finished mesh of a thing made by its rarity: every finish and
    /// sheet it wears turned over to its rarity's make of it
    /// ([`layer::made`]), without what glows on it ([`LIT`]); or, with
    /// `glow`, only what glows, shaded for being drawn with no light on it.
    pub(super) fn wrought(self, glow: bool) -> MeshData {
        let mut out = MeshData::default();
        let mut moved = vec![u32::MAX; self.mesh.vertices.len()];
        for triangle in self.mesh.indices.as_chunks::<3>().0 {
            // Faces never share vertices, so a triangle is all one finish.
            if (self.mesh.vertices[triangle[0] as usize].layer == LIT) != glow {
                continue;
            }
            for &i in triangle {
                let slot = &mut moved[i as usize];
                if *slot == u32::MAX {
                    *slot = out.vertices.len() as u32;
                    let mut v = self.mesh.vertices[i as usize];
                    if glow {
                        let n = Vec3::from(v.normal);
                        let shade = 0.74 + 0.26 * n.y + 0.08 * n.x;
                        v.tint = (Vec3::from(v.tint) * shade).to_array();
                        v.layer = layer::PLAIN;
                    } else {
                        v.layer = layer::made(v.layer, self.rarity);
                    }
                    out.vertices.push(v);
                }
                out.indices.push(*slot);
            }
        }
        out
    }

    /// Runs `f`, and marks everything it builds as belonging to `part` (one
    /// of [`part`]'s). Parts do not nest.
    pub(super) fn part(&mut self, part: usize, f: impl FnOnce(&mut Art)) {
        let first = self.mesh.vertices.len();
        f(self);
        self.parts.push((first, self.mesh.vertices.len(), part));
    }

    /// The mesh cut into its parts, each still where it was modelled.
    pub(super) fn split(&self) -> [MeshData; part::COUNT] {
        let mut owner = vec![part::TORSO; self.mesh.vertices.len()];
        for &(first, end, part) in &self.parts {
            owner[first..end].fill(part);
        }
        let mut out: [MeshData; part::COUNT] = std::array::from_fn(|_| MeshData::default());
        let mut moved = vec![u32::MAX; self.mesh.vertices.len()];
        for triangle in self.mesh.indices.chunks_exact(3) {
            // Faces never share vertices, so a triangle is all one part.
            let mesh = &mut out[owner[triangle[0] as usize]];
            for &i in triangle {
                let slot = &mut moved[i as usize];
                if *slot == u32::MAX {
                    *slot = mesh.vertices.len() as u32;
                    mesh.vertices.push(self.mesh.vertices[i as usize]);
                }
                mesh.indices.push(*slot);
            }
        }
        out
    }

    /// Runs `f` with texture U (the wood's grain) laid along `dir`.
    pub(super) fn with_grain(&mut self, dir: Vec3, f: impl FnOnce(&mut Art)) {
        let before = self.grain.replace(dir.normalize());
        f(self);
        self.grain = before;
    }

    /// Texture axes for a face with normal `n`: V runs down the face (so
    /// textures stand upright) and U across it, to the viewer's right.
    pub(super) fn uv_axes(n: Vec3) -> (Vec3, Vec3) {
        let down = if n.y.abs() < 0.9 {
            Vec3::NEG_Y
        } else {
            Vec3::Z
        };
        let v = (down - n * n.dot(down)).normalize();
        (n.cross(v), v)
    }

    /// Pushes flat-shaded vertices for one face and returns the first index.
    pub(super) fn push(&mut self, points: &[Vec3], n: Vec3, m: Mat) -> u32 {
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
    pub(super) fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, m: Mat) {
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
    pub(super) fn quad(&mut self, [a, b, c, d]: [Vec3; 4], m: Mat) {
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
    pub(super) fn hexa(&mut self, c: [Vec3; 8], m: Mat) {
        for face in HEXA_FACES {
            self.quad(face.map(|i| c[i]), m);
        }
    }

    /// A box in the local space of `xf` from height `y0` to `y1`, with half
    /// extents `(x, z)` of `h0` at the bottom and `h1` at the top. Tapers,
    /// wedges (a zero extent) and slants all come out of this.
    pub(super) fn taper(&mut self, xf: Affine3A, y0: f32, h0: Vec2, y1: f32, h1: Vec2, m: Mat) {
        let corners = std::array::from_fn(|i| {
            let (y, h) = if i & 2 != 0 { (y1, h1) } else { (y0, h0) };
            xf.transform_point3(Vec3::new(sign(i, 0) * h.x, y, sign(i, 2) * h.y))
        });
        self.hexa(corners, m);
    }

    /// An axis-aligned box: [`push_box`], with its UVs reprojected at the
    /// model's texel density.
    pub(super) fn block(&mut self, min: Vec3, max: Vec3, m: Mat) {
        let first = self.mesh.vertices.len();
        push_box(&mut self.mesh, min, max, m.tint, m.layer);
        for v in &mut self.mesh.vertices[first..] {
            let (u, w) = Art::uv_axes(Vec3::from(v.normal));
            let p = Vec3::from(v.position);
            v.uv = [p.dot(u) * self.density, p.dot(w) * self.density];
        }
    }

    /// An axis-aligned box from its centre and half extents.
    pub(super) fn cuboid(&mut self, centre: Vec3, half: Vec3, m: Mat) {
        self.block(centre - half, centre + half, m);
    }

    /// A tapered square beam from `a` to `b`: half width and depth `h0` at
    /// `a`, `h1` at `b`. Its depth axis leans towards +Z, or +Y when the beam
    /// itself runs along Z (so a foot or hand lies flat).
    pub(super) fn beam(&mut self, a: Vec3, b: Vec3, h0: Vec2, h1: Vec2, m: Mat) {
        self.taper(along(a, b, 1.0, 1.0), 0.0, h0, 1.0, h1, m);
    }

    /// A low-poly solid of revolution around the local Y axis of `xf`:
    /// `profile` lists `(y, radius)` with `y` increasing; ends with a
    /// non-zero radius are capped. With `phase` 0 a corner points to local
    /// -Z; with `PI / sides` a flat face does.
    pub(super) fn lathe(
        &mut self,
        xf: Affine3A,
        profile: &[(f32, f32)],
        sides: usize,
        phase: f32,
        m: Mat,
    ) {
        self.revolve(xf, profile, sides, phase, true, m);
    }

    /// [`Art::lathe`], capping the ends only if `caps`: an open tube saves
    /// triangles where both ends are buried inside other parts.
    pub(super) fn revolve(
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
    pub(super) fn tube(&mut self, a: Vec3, b: Vec3, ra: f32, rb: f32, sides: usize, m: Mat) {
        let phase = PI / sides as f32;
        let profile = [(0.0, ra), (1.0, rb)];
        self.revolve(along(a, b, 1.0, 1.0), &profile, sides, phase, false, m);
    }

    /// A round limb from `a` to `b`, radius `ra` at `a` and `rb` at `b`.
    pub(super) fn limb(&mut self, a: Vec3, b: Vec3, ra: f32, rb: f32, sides: usize, m: Mat) {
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
    pub(super) fn cone(&mut self, a: Vec3, b: Vec3, r: f32, sides: usize, m: Mat) {
        self.limb(a, b, r, 0.0, sides, m);
    }

    /// A low-poly ellipsoid centred on `c` with radii `r`.
    pub(super) fn ball(&mut self, c: Vec3, r: Vec3, sides: usize, rings: usize, m: Mat) {
        let xf = Affine3A::from_scale_rotation_translation(r, Quat::IDENTITY, c);
        self.ball_xf(xf, sides, rings, m);
    }

    /// A low-poly unit sphere placed by `xf`.
    pub(super) fn ball_xf(&mut self, xf: Affine3A, sides: usize, rings: usize, m: Mat) {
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
    pub(super) fn band(&mut self, points: &[Vec3], height: f32, out: Mat, inside: Mat) {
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
    pub(super) fn drape(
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
    pub(super) fn mirrored(&mut self, f: impl FnOnce(&mut Art)) {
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
    pub(super) fn scaled(&mut self, pivot: Vec3, s: f32, f: impl FnOnce(&mut Art)) {
        let first = self.mesh.vertices.len();
        f(self);
        for v in &mut self.mesh.vertices[first..] {
            v.position = (pivot + (Vec3::from(v.position) - pivot) * s).to_array();
        }
    }

    /// Adds `other` placed by `xf`, which must be a rotation, uniform scale
    /// and translation.
    pub(super) fn append(&mut self, other: &MeshData, xf: Affine3A) {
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
    pub(super) fn sweep(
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
    pub(super) fn plate<const N: usize>(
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
    pub(super) fn sheet(&mut self, points: &[Vec3], front: Mat, back: Mat) {
        for k in 1..points.len() - 1 {
            self.tri(points[0], points[k], points[k + 1], front);
            self.tri(points[0], points[k + 1], points[k], back);
        }
    }

    /// Runs `f`, then moves everything it built by `xf`, which must be a
    /// rotation, uniform scale and translation: a part modelled upright and
    /// then laid down, or one placed twice.
    pub(super) fn transformed(&mut self, xf: Affine3A, f: impl FnOnce(&mut Art)) {
        let first = self.mesh.vertices.len();
        f(self);
        for v in &mut self.mesh.vertices[first..] {
            v.position = xf.transform_point3(Vec3::from(v.position)).to_array();
            v.normal = xf
                .transform_vector3(Vec3::from(v.normal))
                .normalize()
                .to_array();
        }
    }

    /// Moves the whole mesh so it rests on y = 0, centred on the origin
    /// across X and Z.
    pub(super) fn settle(&mut self) {
        let (lo, hi) = self.mesh.vertices.iter().fold(
            (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
            |(lo, hi), v| (lo.min(v.position.into()), hi.max(v.position.into())),
        );
        let shift = Vec3::new(-(lo.x + hi.x) / 2.0, -lo.y, -(lo.z + hi.z) / 2.0);
        for v in &mut self.mesh.vertices {
            v.position = (Vec3::from(v.position) + shift).to_array();
        }
    }

    /// A closed round tube lying flat around `centre`: an oval hoop with
    /// radii `radii` across X and Z, its section a `sides`-gon of radius
    /// `r`, in `segments` pieces. A ring's band, a chain.
    pub(super) fn hoop(
        &mut self,
        centre: Vec3,
        radii: Vec2,
        r: f32,
        segments: usize,
        sides: usize,
        m: Mat,
    ) {
        let point = |i: usize, j: usize| {
            let a = TAU * i as f32 / segments as f32;
            let b = TAU * j as f32 / sides as f32;
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            centre
                + Vec3::new(radii.x * a.cos(), 0.0, radii.y * a.sin())
                + out * (r * b.cos())
                + Vec3::Y * (r * b.sin())
        };
        for i in 0..segments {
            for j in 0..sides {
                self.quad(
                    [
                        point(i, j),
                        point(i, j + 1),
                        point(i + 1, j + 1),
                        point(i + 1, j),
                    ],
                    m,
                );
            }
        }
    }

    /// A flat-topped solid from `y0` up to `y1` over the convex outline
    /// `points` `(x, z)`, in either winding: a shield, a plinth.
    pub(super) fn prism(&mut self, points: &[(f32, f32)], y0: f32, y1: f32, top: Mat, side: Mat) {
        let mut p: Vec<Vec2> = points.iter().map(|&(x, z)| Vec2::new(x, z)).collect();
        // Wound so the top, fanned from the first point, faces up.
        let area: f32 = (0..p.len())
            .map(|k| {
                let (a, b) = (p[k], p[(k + 1) % p.len()]);
                a.y * b.x - a.x * b.y
            })
            .sum();
        if area < 0.0 {
            p.reverse();
        }
        let at = |q: Vec2, y: f32| Vec3::new(q.x, y, q.y);
        for k in 1..p.len() - 1 {
            self.tri(at(p[0], y1), at(p[k], y1), at(p[k + 1], y1), top);
            self.tri(at(p[0], y0), at(p[k + 1], y0), at(p[k], y0), side);
        }
        for k in 0..p.len() {
            let (a, b) = (p[k], p[(k + 1) % p.len()]);
            self.quad([at(a, y0), at(b, y0), at(b, y1), at(a, y1)], side);
        }
    }

    /// Multiplies the tint of everything built since vertex `first` by
    /// `shade(normal, position)`: shading baked into things drawn glowing,
    /// which no light will shade.
    pub(super) fn bake(&mut self, first: usize, shade: impl Fn(Vec3, Vec3) -> f32) {
        for v in &mut self.mesh.vertices[first..] {
            let k = shade(Vec3::from(v.normal), Vec3::from(v.position));
            v.tint = (Vec3::from(v.tint) * k).to_array();
        }
    }

    /// Runs `f`, then rounds off everything it built: wherever faces meet
    /// at less than `crease_degrees`, their corners share one normal, so
    /// light rolls round the form instead of breaking on every facet.
    /// Edges sharper than that stay sharp. Use it for anything grown or
    /// worn round (limbs, skulls, bellies, cloth) and leave it off what was
    /// cut or forged flat. Faces need not share vertices: corners are
    /// matched by where they are. Wrap [`Art::mirrored`] inside it, not the
    /// other way round, to smooth across the middle of a model.
    // Until the first model is rounded off, nothing calls this.
    #[allow(dead_code)]
    pub(super) fn smooth(&mut self, crease_degrees: f32, f: impl FnOnce(&mut Art)) {
        let (v0, i0) = (self.mesh.vertices.len(), self.mesh.indices.len());
        f(self);
        let cos = crease_degrees.to_radians().cos();
        let vertices = &mut self.mesh.vertices[v0..];
        // What each vertex's own face says, weighted by the corner's angle
        // so that how a face happens to be cut into triangles does not
        // matter.
        let mut own = vec![Vec3::ZERO; vertices.len()];
        for t in self.mesh.indices[i0..].chunks_exact(3) {
            let i = [t[0], t[1], t[2]].map(|i| i as usize - v0);
            let p = i.map(|i| Vec3::from(vertices[i].position));
            let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
            for k in 0..3 {
                let (a, b, c) = (p[k], p[(k + 1) % 3], p[(k + 2) % 3]);
                own[i[k]] += n * (b - a).angle_between(c - a);
            }
        }
        // Corners at the same place, to a tenth of a millimetre or so.
        let mut places: std::collections::HashMap<[i32; 3], Vec<usize>> = Default::default();
        for (i, v) in vertices.iter().enumerate() {
            places
                .entry(v.position.map(|c| (c * 2e4).round() as i32))
                .or_default()
                .push(i);
        }
        let flat: Vec<Vec3> = vertices.iter().map(|v| Vec3::from(v.normal)).collect();
        for group in places.values() {
            for &i in group {
                let sum: Vec3 = group
                    .iter()
                    .filter(|&&j| flat[i].dot(flat[j]) >= cos)
                    .map(|&j| own[j])
                    .sum();
                vertices[i].normal = sum.try_normalize().unwrap_or(flat[i]).to_array();
            }
        }
    }

    /// Runs `f`, then wraps the patch `rect` of the patched texture `layer`
    /// round everything it built, like a label round a bottle whose axis
    /// runs from `a` (the bottom of the patch) to `b` (its top). The
    /// middle of the patch faces `front`, and the patch covers `spread`
    /// radians round the axis: `TAU` wraps it all the way, its left and
    /// right edges meeting at the back, so paint those to match; less
    /// leaves the back with the patch's edge colours. Seen from outside the
    /// picture is the right way round: its left is to the viewer's left.
    /// Points above `b` or below `a` take the patch's top or bottom row.
    /// Vertex tints stay, so a part can still be shaded or dyed.
    // Until the first skin is painted, nothing calls this.
    #[allow(dead_code, clippy::too_many_arguments)]
    pub(super) fn wrapped(
        &mut self,
        layer: u32,
        rect: Rect,
        a: Vec3,
        b: Vec3,
        front: Vec3,
        spread: f32,
        f: impl FnOnce(&mut Art),
    ) {
        let (v0, i0) = (self.mesh.vertices.len(), self.mesh.indices.len());
        f(self);
        let len = (b - a).length();
        let up = (b - a) / len;
        let fore = (front - up * up.dot(front)).normalize();
        let side = up.cross(fore);
        let angle = |p: Vec3| (p - a).dot(side).atan2((p - a).dot(fore));
        // Each triangle decides which side of the seam at the back it is
        // on by its middle; a corner across the seam is pinned to it, and a
        // corner two triangles disagree about is split in two.
        let mut given: Vec<Option<f32>> = vec![None; self.mesh.vertices.len() - v0];
        for t in (i0..self.mesh.indices.len()).step_by(3) {
            let i = [0, 1, 2].map(|k| self.mesh.indices[t + k] as usize);
            let p = i.map(|i| Vec3::from(self.mesh.vertices[i].position));
            let middle = angle((p[0] + p[1] + p[2]) / 3.0);
            for k in 0..3 {
                let mut turn = angle(p[k]);
                if turn - middle > PI {
                    turn = -PI;
                } else if middle - turn > PI {
                    turn = PI;
                }
                let mut at = i[k];
                match given.get(at - v0).copied().flatten() {
                    Some(old) if (old - turn).abs() > 1e-4 => {
                        at = self.mesh.vertices.len();
                        self.mesh.vertices.push(self.mesh.vertices[i[k]]);
                        self.mesh.indices[t + k] = at as u32;
                    }
                    Some(_) => continue,
                    None => given[at - v0] = Some(turn),
                }
                let v = &mut self.mesh.vertices[at];
                let height = (p[k] - a).dot(up) / len;
                v.uv = rect.uv(0.5 + turn / spread, 1.0 - height);
                v.layer = layer;
            }
        }
    }

    /// Runs `f`, then lays the patch `rect` of the patched texture `layer`
    /// flat over everything it built, like a slide projected onto it: the
    /// patch's top left corner falls on `origin`, its top edge runs along
    /// `right` for the length of `right`, and its left edge along `down`
    /// for the length of `down`. Points beyond the patch take its edge
    /// colours. For a front view of a part between `lo` and `hi` (a viewer
    /// facing the model sees +X on their left), `origin` is `(hi.x, hi.y,
    /// z)`, `right` is `(lo.x - hi.x, 0, 0)` and `down` is `(0, lo.y -
    /// hi.y, 0)`; for a back view, start from `lo.x` and run right along
    /// +X. Vertex tints stay.
    // Until the first skin is painted, nothing calls this.
    #[allow(dead_code)]
    pub(super) fn projected(
        &mut self,
        layer: u32,
        rect: Rect,
        origin: Vec3,
        right: Vec3,
        down: Vec3,
        f: impl FnOnce(&mut Art),
    ) {
        let first = self.mesh.vertices.len();
        f(self);
        for v in &mut self.mesh.vertices[first..] {
            let d = Vec3::from(v.position) - origin;
            v.uv = rect.uv(
                d.dot(right) / right.length_squared(),
                d.dot(down) / down.length_squared(),
            );
            v.layer = layer;
        }
    }
}

/// A flat convex polygon facing -Z (towards anyone facing the model) at
/// depth `z`. The corners `(x, y)` go anticlockwise as drawn with +X to the
/// right, which is clockwise as seen from the front, so they are reversed.
pub(super) fn front_poly(art: &mut Art, z: f32, corners: &[(f32, f32)], m: Mat) {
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
pub(super) const SOCKET: Mat = Mat::new(layer::PLAIN, 0.016, 0.016, 0.022);

pub(super) const SWORD_STEEL: Mat = Mat::new(layer::STEEL, 0.8, 0.83, 0.92);
/// The sword's guard and pommel: forged iron, darker than the blade.
pub(super) const SWORD_GUARD: Mat = Mat::new(layer::IRON, 0.8, 0.74, 0.7);
pub(super) const SWORD_GRIP: Mat = Mat::new(layer::LEATHER, 0.78, 0.7, 0.62);
