//! The portal between the dungeon and the Town: a ring of old standing
//! stone, runes cut round its face, on a rough plinth; and the sheet of
//! light that turns inside it ([`Model::PortalVeil`]), drawn glowing.

use super::*;
use crate::textures::town as sheet;

/// The middle of the ring, its stones' inner and outer radii (before each
/// is roughened), and half its thickness.
pub const PORTAL_CENTRE: Vec3 = Vec3::new(0.0, 0.6, 0.0);
const INNER: f32 = 0.37;
const OUTER: f32 = 0.475;
const DEPTH: f32 = 0.075;
/// The veil's colour, baked in: a cold, pale sea-green, the portal's own
/// (see `town_art::PORTAL_LIGHT`). Its glow sets only how bright it is.
pub const VEIL: Mat = Mat::new(layer::TOWN, 0.42, 1.0, 0.9);
/// How many stones make the ring.
const STONES: usize = 10;
/// The veil's radius: a little past the stones' inner edge, so its rim is
/// always hidden in them.
pub const VEIL_RADIUS: f32 = 0.385;

/// A number from 0 to 1 for stone `i`, `salt` naming what it is for.
fn jitter(i: usize, salt: u32) -> f32 {
    let h = (i as u32 + 1)
        .wrapping_mul(0x9e37_79b9)
        .wrapping_add(salt.wrapping_mul(0x85eb_ca6b));
    let h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
    ((h ^ (h >> 12)) & 0xffff) as f32 / 65535.0
}

/// A point on the ring at `angle` (0 at the bottom, rising to the
/// model's right first), `r` from the middle, at depth `z`.
fn on_ring(angle: f32, r: f32, z: f32) -> Vec3 {
    PORTAL_CENTRE + Vec3::new(r * angle.sin(), -r * angle.cos(), z)
}

/// The portal's ring of stone: ten rough-cut stones set edge to edge in a
/// circle, each a little out of true and its own shade, runes cut round
/// the face on both sides; the lowest bedded in a plinth of rough slabs,
/// with a wedge stone either side holding it upright. About a tile wide
/// and a little taller than a man.
pub(super) fn portal(art: &mut Art) {
    let gap = 0.012;
    for i in 0..STONES {
        let a0 = TAU * i as f32 / STONES as f32 + gap;
        let a1 = TAU * (i + 1) as f32 / STONES as f32 - gap;
        let rin = INNER + 0.016 * (jitter(i, 1) - 0.5);
        let rout = OUTER + 0.04 * (jitter(i, 2) - 0.5);
        let depth = DEPTH + 0.012 * (jitter(i, 3) - 0.5);
        let lean = 0.012 * (jitter(i, 4) - 0.5);
        let shade = 0.78 + 0.22 * jitter(i, 5);
        let stone = Mat::new(layer::WALLS[i % 3], shade, shade * 0.97, shade * 0.92);
        let first = art.mesh.vertices.len();
        // Two pieces, so the stone follows the curve; corner bits are the
        // radius (inner, outer), the angle and the depth (front, back).
        let am = (a0 + a1) / 2.0;
        for (b0, b1) in [(a0, am), (am, a1)] {
            let corners = std::array::from_fn(|k| {
                let r = if k & 1 != 0 { rout } else { rin };
                let a = if k & 2 != 0 { b1 } else { b0 };
                let z = if k & 4 != 0 {
                    depth + lean
                } else {
                    -depth + lean
                };
                // The outer edge bevelled a little front and back.
                let r = if k & 1 != 0 { r - 0.008 } else { r };
                on_ring(a, r, z)
            });
            art.hexa(corners, stone);
        }
        // Its two faces carry a run of runes, read from the front.
        let cell = (i % sheet::RUNE_CELLS) as f32;
        for v in &mut art.mesh.vertices[first..] {
            let n = Vec3::from(v.normal);
            if n.z.abs() < 0.9 {
                continue;
            }
            let p = Vec3::from(v.position) - PORTAL_CENTRE;
            let angle = p.x.atan2(-p.y).rem_euclid(TAU);
            let along = ((angle - a0) / (a1 - a0)).clamp(0.0, 1.0);
            let along = if n.z < 0.0 { along } else { 1.0 - along };
            let r = Vec2::new(p.x, p.y).length();
            let s = (cell + along) / sheet::RUNE_CELLS as f32;
            v.uv = sheet::RUNES.uv(s, (r - rin) / (rout - rin));
            v.layer = layer::TOWN;
        }
    }
    // The plinth: two rough slabs, the upper set back.
    let slab = |art: &mut Art, y0: f32, y1: f32, half: Vec2, k: usize| {
        let shade = 0.7 + 0.15 * jitter(k, 9);
        art.taper(
            Affine3A::from_rotation_translation(
                Quat::from_rotation_y(0.03 * (jitter(k, 10) - 0.5)),
                Vec3::ZERO,
            ),
            y0,
            half,
            y1,
            half - Vec2::splat(0.012),
            Mat::new(layer::WALLS[k % 3], shade, shade * 0.97, shade * 0.92),
        );
    };
    slab(art, 0.0, 0.07, Vec2::new(0.4, 0.16), 20);
    slab(art, 0.07, 0.14, Vec2::new(0.3, 0.12), 21);
    // A wedge stone either side, leaning in on the ring.
    for side in [1.0f32, -1.0] {
        let shade = 0.72 + 0.1 * side;
        let m = Mat::new(layer::WALLS[1], shade, shade * 0.97, shade * 0.93);
        art.taper(
            Affine3A::from_translation(Vec3::new(0.4 * side, 0.0, 0.0)),
            0.0,
            Vec2::new(0.085, 0.12),
            0.3,
            Vec2::new(0.035, 0.08),
            m,
        );
    }
}

/// The light inside the ring, drawn glowing: a disc filling the opening,
/// seen from either side, the town sheet's swirl laid over it. Its
/// colour is all the glow's. Turned about [`PORTAL_CENTRE`] (round Z) it
/// turns; scaled about it, it opens.
pub(super) fn portal_veil(art: &mut Art) {
    let r = VEIL_RADIUS;
    let points: Vec<Vec3> = (0..24)
        .map(|k| {
            let a = TAU * k as f32 / 24.0;
            PORTAL_CENTRE + Vec3::new(r * a.sin(), r * a.cos(), 0.0)
        })
        .collect();
    art.projected(
        layer::TOWN,
        sheet::SWIRL,
        PORTAL_CENTRE + Vec3::new(r, r, 0.0),
        Vec3::new(-2.0 * r, 0.0, 0.0),
        Vec3::new(0.0, -2.0 * r, 0.0),
        |a| {
            let m = VEIL;
            a.sheet(&points, m, m);
        },
    );
}
