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
//! - **An epic or a legendary thing carries one cut stone** ([`stone`]),
//!   where the eye goes: a pommel, the middle of a guard, the eye of an
//!   axe, a helm's brow, a shield's boss. It glows in the rarity's colour.
//! - **A legendary thing is inlaid** ([`inlay`], [`runes`]): a line down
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
const BRIGHT: Mat = Mat::new(layer::STEEL, 0.84, 0.86, 0.94);
/// Brass fittings: an epic thing's.
const BRASS: Mat = Mat::new(layer::STEEL, 0.7, 0.5, 0.25);
/// Gold fittings: a legendary thing's. Old gold, deep and warm, never
/// yellow paint.
const GILT: Mat = Mat::new(layer::STEEL, 0.92, 0.62, 0.2);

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
