//! What a better thing has that a plain one does not: finer metal in its
//! fittings, a cut stone, a line of inlay (`docs/ART.md`, 2.5).
//!
//! Every weapon, piece of armour and shield is built once for each rarity
//! ([`Art::rarity`]). Its rarity's make of every finish and sheet it wears
//! comes without asking ([`Art::wrought`]): a common blade is rusted and a
//! legendary one ground bright by the paint alone. What is here is what a
//! builder adds to that, and the whole of the rule is:
//!
//! - **Fittings** (guards, pommels, ferrules, bands, bosses, buckles, rims)
//!   are of [`Art::fitting`]: iron on the plain, bright steel on the rare,
//!   brass on the epic, gold on the legendary.
//! - **An epic or a legendary thing carries one cut stone** ([`stone`], or
//!   [`gems`], which seats one on each face of a weapon),
//!   where the eye goes: a pommel, the middle of a guard, the eye of an
//!   axe, a helm's brow, a shield's boss. It glows in the rarity's colour.
//! - **A legendary thing is inlaid** ([`inlay`], [`runes`], or
//!   [`written`], which lays both on whatever surface is there): a line down
//!   its fuller, a few letters on its haft, a thread round a rim, glowing
//!   as the stone does and fainter.
//! - A better thing may also be a little more of a thing, in the fitting
//!   metal: a finial, a collar, a second band. Never so much that it is
//!   taken for another form, nor that it leaves the form's envelope.
//!
//! What glows is built of [`GLOWS`] or [`glows`] and nothing else: it is
//! taken out of the thing and drawn on its own, unlit, in the rarity's
//! colour.

use super::*;

/// Bright steel fittings: a rare thing's, ground and kept.
const BRIGHT: Mat = Mat::new(layer::STEEL, 0.64, 0.66, 0.73);
/// Brass fittings: an epic thing's.
const BRASS: Mat = Mat::new(layer::STEEL, 0.62, 0.42, 0.16);
/// Gold fittings: a legendary thing's. Old gold, deep and warm, never
/// yellow paint.
const GILT: Mat = Mat::new(layer::STEEL, 0.86, 0.5, 0.11);

/// How far what lies on a flat is lifted off it, so that the two never
/// flicker against each other.
const PROUD: f32 = 0.0009;

impl Art {
    /// The metal of the thing's fittings, where a plain one's are `plain`:
    /// that on the common and the uncommon, bright steel on the rare,
    /// brass on the epic and gold on the legendary. What is brass already
    /// on the plain thing stays brass on the rare one: nothing is made
    /// better by its brass being taken off.
    pub(super) fn fitting(&self, plain: Mat) -> Mat {
        let brass = plain.tint.x > 1.3 * plain.tint.z;
        match self.rarity {
            Rarity::Common | Rarity::Uncommon => plain,
            Rarity::Rare if brass => plain,
            Rarity::Rare => BRIGHT,
            Rarity::Epic => BRASS,
            Rarity::Legendary => GILT,
        }
    }

    /// Whether the thing carries a cut stone: the epic and the legendary.
    pub(super) fn jewelled(&self) -> bool {
        self.fine(Rarity::Epic)
    }

    /// Whether the thing is inlaid: the legendary alone.
    pub(super) fn inlaid(&self) -> bool {
        self.fine(Rarity::Legendary)
    }
}

/// A cut stone set at `at`, standing out along `out`, `r` across at its
/// girdle: a collar of the fitting metal with the stone in it, table up,
/// glowing. Six sides, some thirty triangles. Does nothing on a thing that
/// carries none ([`Art::jewelled`]), so a builder may call it unasked.
pub(super) fn stone(art: &mut Art, at: Vec3, out: Vec3, r: f32) {
    if !art.jewelled() {
        return;
    }
    let out = out.normalize();
    let xf = along(at - out * 0.3 * r, at + out * 0.7 * r, r, r);
    let collar = art.fitting(GOLD);
    art.revolve(
        xf,
        &[(0.0, 1.38), (0.34, 1.3), (0.46, 1.02)],
        6,
        0.0,
        false,
        collar,
    );
    // The crown, lit from its table down to a darker girdle.
    for (lo, hi, k) in [
        ((0.36, 1.0), (0.82, 0.58), 0.7),
        ((0.82, 0.58), (0.82, 0.0), 1.0),
    ] {
        art.revolve(
            xf,
            &[lo, hi],
            6,
            0.0,
            false,
            if k < 1.0 { glows(k) } else { GLOWS },
        );
    }
}

/// A stone on each face of a flat thing whose faces are to ±X: [`stone`]
/// at `at` and again across from it.
pub(super) fn stones(art: &mut Art, at: Vec3, r: f32) {
    for side in [-1.0, 1.0] {
        stone(
            art,
            Vec3::new(side * at.x.abs(), at.y, at.z),
            Vec3::X * side,
            r,
        );
    }
}

/// A line of inlay lying on a flat that faces `out`, through `path`,
/// `wide` across and `k` as bright as a stone ([`glows`]): two triangles a
/// step. It is seen from the side `out` only. Does nothing on a thing that
/// is not inlaid ([`Art::inlaid`]).
pub(super) fn inlay(art: &mut Art, path: &[Vec3], out: Vec3, wide: f32, k: f32) {
    if !art.inlaid() {
        return;
    }
    let out = out.normalize();
    let side = |i: usize| {
        let (a, b) = (path[i.saturating_sub(1)], path[(i + 1).min(path.len() - 1)]);
        (b - a).cross(out).normalize_or_zero() * (wide / 2.0)
    };
    for i in 0..path.len().saturating_sub(1) {
        let (a, b) = (path[i] + out * PROUD, path[i + 1] + out * PROUD);
        let (sa, sb) = (side(i), side(i + 1));
        art.quad([a - sa, a + sa, b + sb, b - sb], glows(k));
    }
}

/// The strokes of the letters [`runes`] cuts, each in a box one across and
/// one and a half up: angular, as letters cut with a chisel are.
const LETTERS: [&[[(f32, f32); 2]]; 5] = [
    &[
        [(0.2, 0.0), (0.2, 1.5)],
        [(0.2, 1.5), (0.8, 1.05)],
        [(0.8, 1.05), (0.2, 0.7)],
    ],
    &[
        [(0.5, 0.0), (0.5, 1.5)],
        [(0.1, 1.0), (0.5, 1.5)],
        [(0.9, 1.0), (0.5, 1.5)],
    ],
    &[[(0.15, 0.0), (0.85, 1.5)], [(0.85, 0.0), (0.15, 1.5)]],
    &[
        [(0.2, 0.0), (0.2, 1.5)],
        [(0.8, 0.0), (0.8, 1.5)],
        [(0.2, 1.1), (0.8, 0.5)],
    ],
    &[
        [(0.5, 0.0), (0.5, 1.5)],
        [(0.5, 0.95), (0.9, 1.4)],
        [(0.5, 0.55), (0.9, 1.0)],
    ],
];

/// A row of `count` letters inlaid on a flat that faces `out`, the first
/// standing on `from` and the row running along `run`, each `size` across
/// and half as tall again along `run`: a maker's line down a blade or up a
/// haft, `k` as bright as a stone. Two triangles a stroke, some five to a
/// letter. Does nothing on a thing that is not inlaid.
pub(super) fn runes(
    art: &mut Art,
    from: Vec3,
    run: Vec3,
    out: Vec3,
    size: f32,
    count: usize,
    k: f32,
) {
    if !art.inlaid() {
        return;
    }
    let (run, out) = (run.normalize(), out.normalize());
    let across = run.cross(out).normalize_or_zero();
    for i in 0..count {
        // Which letter is which is the row's own business, and the same
        // every time.
        let letter = LETTERS[(i * 3 + count) % LETTERS.len()];
        let foot = from + run * (i as f32 * size * 1.9) - across * (size / 2.0);
        let at = |(u, v): (f32, f32)| foot + across * (u * size) + run * (v * size);
        for &[a, b] in letter {
            inlay(art, &[at(a), at(b)], out, size * 0.2, k);
        }
    }
}

// ---------------------------------------------------------------------------
// Stones and letters that find their own seat: for a thing whose faces
// are to +-X, as every weapon's are.

/// The faces of all that is built so far, but for what glows.
pub(super) fn solid(art: &Art) -> Vec<[Vec3; 3]> {
    let corner = |i: u32| &art.mesh.vertices[i as usize];
    let faces = art.mesh.indices.as_chunks::<3>().0;
    faces
        .iter()
        .filter(|t| corner(t[0]).layer != LIT)
        .map(|t| t.map(|i| corner(i).position.into()))
        .collect()
}

/// How far out to the `side`, -X or +X, the outermost of `faces` is over
/// `at` `(z, y)`; none if there is nothing there.
pub(super) fn reach(faces: &[[Vec3; 3]], side: f32, at: Vec2) -> Option<f32> {
    faces
        .iter()
        .filter_map(|face| {
            let [a, b, c] = face.map(|p| Vec2::new(p.z, p.y) - at);
            let whole = (b - a).perp_dot(c - a);
            if whole.abs() < 1e-9 {
                return None;
            }
            let shares = [b.perp_dot(c), c.perp_dot(a), a.perp_dot(b)].map(|s| s / whole);
            let over = shares.iter().all(|&s| s > -1e-3);
            over.then(|| side * (0..3).map(|i| shares[i] * face[i].x).sum::<f32>())
        })
        .reduce(f32::max)
}

/// The one cut stone of an epic or a legendary weapon, on both its sides
/// ([`stones`]): over `(z, y)`, seated on whatever is outermost there, so
/// it is called for when that is built.
pub(super) fn gems(art: &mut Art, z: f32, y: f32, r: f32) {
    if !art.jewelled() {
        return;
    }
    let seat = reach(&solid(art), 1.0, Vec2::new(z, y));
    debug_assert!(seat.is_some(), "a stone set in the air at {z}, {y}");
    stones(art, Vec3::new(seat.unwrap_or(0.0), y, z), r);
}

/// The inlay of a legendary weapon, on both its sides: a thread along
/// `path` of `(z, y)`, from the hand up, broken in its middle by `count`
/// letters ([`runes`]), each `size` across. It bends as the path does and
/// lies on whatever is outermost under it, flat or not, so it is called
/// for when that is built.
pub(super) fn written(art: &mut Art, path: &[(f32, f32)], size: f32, count: usize) {
    if !art.inlaid() {
        return;
    }
    let path: Vec<Vec2> = path.iter().map(|&(z, y)| Vec2::new(z, y)).collect();
    let mut far = vec![0.0f32];
    for w in path.windows(2) {
        far.push(far[far.len() - 1] + (w[1] - w[0]).length());
    }
    let long = far[far.len() - 1];
    let on = |d: f32| {
        let i = far[1..far.len() - 1].iter().filter(|&&f| f < d).count();
        path[i].lerp(path[i + 1], (d - far[i]) / (far[i + 1] - far[i]))
    };
    let letters = ((1.9 * count as f32 - 0.4) * size).max(0.0);
    let foot = (long - letters) / 2.0;
    debug_assert!(foot >= 0.0, "no room for {count} letters in {long}");
    let threads = if count == 0 {
        vec![(0.0, long)]
    } else {
        vec![(0.0, foot - size), (foot + letters + size, long)]
    };
    let faces = solid(art);
    for side in [-1.0f32, 1.0] {
        // Laid out straight up +Y first, then bent to the path.
        let first = art.mesh.vertices.len();
        let out = Vec3::X * side;
        for &(a, b) in &threads {
            // One too short to be seen as a thread is left out.
            if b - a > 1.5 * size {
                let steps = ((b - a) / 0.015).ceil() as usize;
                let line: Vec<Vec3> = (0..=steps)
                    .map(|i| Vec3::Y * (a + (b - a) * i as f32 / steps as f32))
                    .collect();
                inlay(art, &line, out, 0.19 * size, 0.55);
            }
        }
        runes(art, Vec3::Y * foot, Vec3::Y, out, size, count, 0.8);
        for v in &mut art.mesh.vertices[first..] {
            let [_, d, w] = v.position;
            let run = (on(d + size / 2.0) - on(d - size / 2.0)).normalize();
            let at = on(d) + Vec2::new(run.y, -run.x) * w;
            // Over a ridge it is as high as the ridge all across, or the
            // middle of a stroke would sink into it.
            let face =
                reach(&faces, side, at).map(|x| x.max(reach(&faces, side, on(d)).unwrap_or(x)));
            debug_assert!(face.is_some(), "inlay off its face at {at}");
            v.position = [side * (face.unwrap_or(0.0) + PROUD), at.y, at.x];
        }
    }
}
