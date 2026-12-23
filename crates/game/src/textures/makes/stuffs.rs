//! The stuffs that made things are of, each painted as a thing of some
//! rarity has it: steel, iron, brass, timber, hide, linen and bone, with
//! the rust, dirt and cracks of a common piece and the finish of a fine
//! one put on by hand rather than laid over the plain layer. The patch
//! painters (`gear::made`, `arsenal::made` and the rest) work with these,
//! and here too are the finishes that tile.
//!
//! Each gives a [`Texel`]: its colour, and how much it shines. Where a
//! painter knows that water sits (a fuller, the foot of a blade, round a
//! rivet) it says so with `low`, 0 to 1, and rust, pits and tarnish gather
//! there first.

use std::f32::consts::PI;

use super::super::{
    materials::{Timber, cells, contour, grit, patches, strokes, timber_by},
    *,
};
use super::{Make, shine};
use crate::items::Rarity;

/// A texel of a make: its colour (sRGB, 0 to 1), and how much it shines, 0
/// to 1.
pub(in crate::textures) type Texel = ([f32; 3], f32);

/// Rust at the heart of a bloom, and at its thin edge: a dull dark brown.
const RUST: [f32; 3] = [0.17, 0.108, 0.075];
const RUST_PALE: [f32; 3] = [0.285, 0.195, 0.135];
/// Wet dirt trodden and handled in.
pub(in crate::textures) const GRIME: [f32; 3] = [0.12, 0.105, 0.085];

// ---------------------------------------------------------------------------
// Working on a texel.

/// `texel` lit or shaded by `k`; what is in shadow does not shine.
pub(in crate::textures) fn lit((col, shine): Texel, k: f32) -> Texel {
    (scale(col, k), shine * k.clamp(0.0, 1.0))
}

/// `under` where `t` is 0 and `over` where it is 1.
pub(in crate::textures) fn over(under: Texel, over: Texel, t: f32) -> Texel {
    let t = t.clamp(0.0, 1.0);
    (mix(under.0, over.0, t), lerp(under.1, over.1, t))
}

/// `texel` covered in `col`, which does not shine, as far as `t`.
pub(in crate::textures) fn covered(texel: Texel, col: [f32; 3], t: f32) -> Texel {
    over(texel, (col, 0.0), t)
}

/// One colour multiplied by another.
fn times(c: [f32; 3], t: [f32; 3]) -> [f32; 3] {
    [c[0] * t[0], c[1] * t[1], c[2] * t[2]]
}

/// A colour with more (over 1) or less of its colour in it.
fn richer(c: [f32; 3], by: f32) -> [f32; 3] {
    let grey = 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2];
    c.map(|v| (grey + (v - grey) * by).max(0.0))
}

/// Brass and gold go redder as they turn from the light: `texel` shaded by
/// `k`, its shadows warm.
pub(in crate::textures) fn warmly_lit((col, shine): Texel, k: f32) -> Texel {
    let k = k.max(0.0);
    if k >= 1.0 {
        // Its lights are the pale of the metal, never white.
        return ([col[0] * k, col[1] * k, col[2] * (1.2 * k - 0.2)], shine);
    }
    (
        [
            col[0] * k,
            col[1] * k * (0.8 + 0.2 * k),
            col[2] * k * (0.45 + 0.55 * k),
        ],
        shine * k,
    )
}

/// 1 on a line of half width `w` at distance `d` from here, its edge soft
/// over half a unit, which is a pixel: everything drawn on a patch, in
/// units.
pub(in crate::textures) fn rule(d: f32, w: f32) -> f32 {
    1.0 - smoothstep(w, w + 0.5, d.abs())
}

/// Two cords plaited along a band, crossing once in every 1 of `a` along
/// it, `b` across it from -1 to 1: how much of a cord is here. Where they
/// cross, the one beneath is broken off either side of the one above.
pub(in crate::textures) fn plait(a: f32, b: f32) -> f32 {
    let wave = 0.62 * (a * PI).sin();
    let cord = |c: f32| 1.0 - smoothstep(0.16, 0.42, (b - c).abs());
    let clear = |c: f32| smoothstep(0.4, 0.62, (b - c).abs());
    let one = cord(wave);
    let two = cord(-wave);
    // The crossings are at the whole numbers; every other is over.
    if (a + 0.5).rem_euclid(2.0) < 1.0 {
        one.max(two * clear(wave))
    } else {
        two.max(one * clear(-wave))
    }
}

/// `mark` (how much of a drawn line is here, soft at its edges) worked into
/// metal as a thing of its rarity has it: nothing under an epic one, cut and
/// blackened on that, and laid in gold with a dark line round it on a
/// legendary one.
pub(in crate::textures) fn chased(
    texel: Texel,
    mark: f32,
    (x, y): (f32, f32),
    seed: u32,
    m: Make,
) -> Texel {
    if mark <= 0.0 || !m.fine(Rarity::Epic) {
        return texel;
    }
    if !m.fine(Rarity::Legendary) {
        return (
            scale(texel.0, 1.0 - 0.5 * mark),
            texel.1 * (1.0 - 0.7 * mark),
        );
    }
    let cut = smoothstep(0.0, 0.35, mark);
    let gold = smoothstep(0.4, 0.75, mark);
    let bed = (scale(texel.0, 1.0 - 0.6 * cut), texel.1 * (1.0 - cut));
    // Held to the fire a broad piece of gold goes orange as paint, so it is
    // laid on a shade under what a fitting of it is, and a little greyer.
    let k = 0.77 + 0.2 * mark + 0.2 * grit(x * 2.0, y * 2.0, seed);
    let (laid, shine) = warmly_lit(brass_by(x, y, seed, 0.0, m), k);
    over(bed, (richer(laid, 0.88), shine), gold)
}

/// Notches knocked in an edge, `v` units along it: how deep the notch here
/// is, 0 to 1. One at most in every `pitch`, with chance `chance`.
pub(in crate::textures) fn notch(v: f32, pitch: f32, chance: f32, seed: u32) -> f32 {
    let cell = (v / pitch).floor();
    let id = cell as i32 as u32;
    if rand(id, 0, seed) >= chance {
        return 0.0;
    }
    let at = (cell + 0.25 + 0.5 * rand(id, 1, seed)) * pitch;
    let wide = 0.7 + 1.1 * rand(id, 2, seed);
    (1.0 - (v - at).abs() / wide).max(0.0) * (0.55 + 0.45 * rand(id, 3, seed))
}

// ---------------------------------------------------------------------------
// Metals.

/// Rust over bare metal: a brown breath creeping out ahead of blooms with
/// ragged edges, dark at their hearts, over some fifth of a common piece
/// and most of it where it is `low`; the low places only of an uncommon
/// one; a stain at the bottom of a rare one's; and nothing finer.
fn rusted(texel: Texel, x: f32, y: f32, seed: u32, low: f32, m: Make) -> Texel {
    let level = m.by([0.6, 0.82, 0.93, 9.0, 9.0]) - 0.2 * low;
    if level > 0.88 {
        return texel;
    }
    let fine = 0.5 * noise(x, y, 64, seed ^ 0x61) + 0.5 * noise(x, y, 128, seed ^ 0x62);
    let n = fbm(x, y, 6, 3, seed ^ 0x60) + 0.24 * (fine - 0.5);
    let breath = smoothstep(level - 0.08, level, n);
    if breath <= 0.0 {
        return texel;
    }
    let bloom = smoothstep(level - 0.012, level + 0.012, n);
    let heart = smoothstep(level + 0.01, level + 0.1, n);
    let rust = scale(
        mix(RUST_PALE, RUST, heart),
        0.62 + 0.76 * noise(x, y, 200, seed ^ 0x63),
    );
    let stained = (times(texel.0, [0.82, 0.68, 0.54]), 0.0);
    let col = over(texel, stained, breath);
    covered(col, rust, m.by([0.9, 0.78, 0.6, 0.0, 0.0]) * bloom)
}

/// Pits eaten into metal, `chance` of each cell of a fine scatter holding
/// one: dark, with the far lip catching the light.
fn pitted((col, shine): Texel, x: f32, y: f32, seed: u32, chance: f32) -> Texel {
    let p = cells(x, y, 40, seed ^ 0x71);
    if rand(p.id, 2, seed) >= chance {
        return (col, shine);
    }
    let size = 0.13 + 0.2 * rand(p.id, 1, seed);
    let pit = 1.0 - smoothstep(size * 0.55, size, p.f1);
    let towards = (0.6 * p.off.0 + 0.8 * p.off.1) / p.f1.max(1e-3);
    let rim = smoothstep(size * 0.7, size, p.f1)
        * (1.0 - smoothstep(size, size * 1.5, p.f1))
        * towards.max(0.0);
    let col = mix(col, GRIME, 0.62 * pit);
    (scale(col, 1.0 + 0.3 * rim), shine * (1.0 - pit))
}

/// Steel (see [`steel_at`](super::super::materials::steel_at)) at (`x`,
/// `y`), ground in fine streaks along U: dull, brown and pitted on a common
/// thing, and cleaner, cooler and more evenly ground on every better one,
/// until nothing is left on it but the grain of the stone.
pub(in crate::textures) fn steel_by(x: f32, y: f32, seed: u32, low: f32, m: Make) -> Texel {
    let col = m.by([
        [0.425, 0.416, 0.398],
        [0.465, 0.468, 0.47],
        [0.52, 0.532, 0.555],
        [0.548, 0.565, 0.595],
        [0.582, 0.6, 0.632],
    ]);
    let ground = 0.6 * noise2(x, y, 3, 220, seed ^ 1) + 0.4 * noise2(x, y, 7, 128, seed ^ 2);
    let drift = fbm(x, y, 2, 3, seed ^ 3);
    let mut k = 0.95
        * (1.0 + m.by([0.2, 0.2, 0.22, 0.2, 0.18]) * (ground - 0.5))
        * (1.0 + m.by([0.36, 0.28, 0.24, 0.22, 0.22]) * (drift - 0.5))
        + m.by([0.22, 0.15, 0.085, 0.055, 0.04]) * grit(x, y, seed);
    // What use has scored in it.
    let scored = m.by([0.6, 0.5, 0.16, 0.0, 0.0]);
    if scored > 0.0 {
        for (n, salt, w) in [(9u32, 4u32, 0.3f32), (15, 5, 0.22)] {
            let (line, id) = strokes(x, y, n, seed ^ salt, scored, 0.42, w, (0.0, PI));
            k += if rand(id, 5, seed) < 0.6 { 0.12 } else { -0.13 } * line;
        }
    }
    let steel = (scale(col, k), m.sheen * (0.88 + 0.24 * ground).min(1.0));
    let steel = rusted(steel, x, y, seed, low, m);
    pitted(
        steel,
        x,
        y,
        seed,
        m.by([0.42 + 0.3 * low, 0.03 + 0.08 * low, 0.0, 0.0, 0.0]),
    )
}

/// Forged iron (see [`iron_at`](super::super::materials::iron_at)) at (`x`,
/// `y`): scaled, pitted and rusted through on a common thing; on a better
/// one its hammer marks are planished out, and it is blacked and oiled, a
/// deep cool grey that takes a duller shine than steel's.
pub(in crate::textures) fn iron_by(x: f32, y: f32, seed: u32, low: f32, m: Make) -> Texel {
    let col = m.by([
        [0.232, 0.212, 0.19],
        [0.238, 0.226, 0.21],
        [0.244, 0.242, 0.238],
        [0.258, 0.261, 0.265],
        [0.278, 0.284, 0.294],
    ]);
    // Facets, each tilted its own way, less and less as it is worked over.
    let f = cells(x, y, 9, seed ^ 1);
    let tilt = rand(f.id, 0, seed) * TAU;
    let steep = m.by([0.28, 0.22, 0.17, 0.13, 0.11]);
    let lean = steep * (f.off.0 * tilt.cos() + f.off.1 * tilt.sin());
    let ridge = 1.0 - smoothstep(0.0, 0.06, f.f2 - f.f1);
    let mut k = 0.98 + 0.1 * (rand(f.id, 1, seed) - 0.5) + lean + 0.07 * ridge;
    k *= 0.84 + 0.32 * fbm(x, y, 3, 3, seed ^ 2);
    k += m.by([0.42, 0.3, 0.2, 0.14, 0.1]) * grit(x, y, seed);
    let shine = m.by([0.0, 0.4, 0.5, 0.55, 0.6]) * m.sheen;
    let iron = (
        scale(col, k),
        shine * (0.85 + 0.6 * lean.abs() + 0.1 * ridge),
    );
    // Damp lies on the low side of a facet.
    let low = (low + (-lean * 2.5).clamp(0.0, 0.5)).min(1.0);
    let iron = rusted(iron, x, y, seed, low, m);
    pitted(iron, x, y, seed, m.by([0.75, 0.3, 0.08, 0.0, 0.0]))
}

/// Brass at (`x`, `y`): gone brown and green on a common thing, and rubbed
/// brighter on every better one, until on a legendary one it is old gold,
/// deep and warm. `low` is where polish does not reach.
pub(in crate::textures) fn brass_by(x: f32, y: f32, seed: u32, low: f32, m: Make) -> Texel {
    let col = m.by([
        [0.4, 0.335, 0.2],
        [0.53, 0.42, 0.235],
        [0.61, 0.47, 0.245],
        [0.625, 0.51, 0.31],
        [0.72, 0.53, 0.258],
    ]);
    let ground = noise2(x * 2.0, y * 2.0, 5, 180, seed ^ 1);
    let k = 1.0
        + m.by([0.24, 0.2, 0.15, 0.12, 0.1]) * (ground - 0.5)
        + 0.26 * (fbm(x, y, 7, 2, seed ^ 2) - 0.5)
        + m.by([0.3, 0.2, 0.12, 0.08, 0.06]) * grit(x, y, seed);
    let gone = m.by([0.42, 0.52, 0.66, 0.9, 0.95]) - m.by([0.24, 0.2, 0.2, 0.2, 0.15]) * low;
    let dull = patches(x, y, 11, gone, seed ^ 3);
    let shine = m.by([0.0, 0.8, 0.9, 1.0, 1.1]) * m.sheen * (0.9 + 0.2 * ground);
    let brass = (scale(col, k), shine);
    if dull <= 0.0 {
        return brass;
    }
    // Brown, with the green of old damp in the worst of it.
    let green = smoothstep(0.5, 0.62, noise(x, y, 26, seed ^ 4));
    let tarnish = mix([0.23, 0.185, 0.12], [0.225, 0.25, 0.18], green * m.wear);
    covered(brass, scale(tarnish, 0.7 + 0.6 * k), 0.68 * dull)
}

/// What the fittings painted on a patch (rivets, bands, corners, ribs) are
/// of, as the models' own fittings are: iron, then bright steel on the
/// rare, brass on the epic and gold on the legendary, all much of a
/// brightness.
pub(in crate::textures) fn fitting_by(x: f32, y: f32, seed: u32, low: f32, m: Make) -> Texel {
    match m.rarity {
        Rarity::Common | Rarity::Uncommon => {
            let (col, shine) = iron_by(x, y, seed, low, m);
            (scale(col, 1.25), shine)
        }
        Rarity::Rare => {
            let (col, shine) = steel_by(x, y, seed, low, m);
            (scale(col, 0.8), shine)
        }
        Rarity::Epic | Rarity::Legendary => {
            let (col, shine) = brass_by(x, y, seed, low, m);
            (scale(col, 0.78), shine)
        }
    }
}

// ---------------------------------------------------------------------------
// Timber, hide, linen, bone.

/// Timber (see [`timber_at`](super::super::materials::timber_at)): grey,
/// split and grimed on a common thing; sound on an uncommon; and planed,
/// oiled and close in the grain on what is better, its figure coming up
/// warm and dark.
pub(in crate::textures) fn timber_made(
    a: f32,
    b: f32,
    across: f32,
    half: f32,
    (id, seed): (u32, u32),
    m: Make,
) -> Texel {
    const SOUND: Timber = Timber {
        late: 0.9,
        grit: 0.36,
        pore: 0.42,
        split: 0.5,
        lip: 0.12,
        open: (0.6, 0.78),
        width: (0.008, 0.03),
        grey: 0.3,
        grime: 0.3,
    };
    const OILED: Timber = Timber {
        late: 0.9,
        grit: 0.24,
        pore: 0.34,
        split: 0.3,
        lip: 0.0,
        open: (0.72, 0.86),
        width: (0.006, 0.02),
        grey: 0.06,
        grime: 0.08,
    };
    const FINE: Timber = Timber {
        late: 0.92,
        grit: 0.17,
        pore: 0.26,
        split: 0.0,
        open: (0.9, 1.0),
        grey: 0.0,
        grime: 0.0,
        ..OILED
    };
    const FLAWLESS: Timber = Timber {
        late: 0.96,
        grit: 0.12,
        pore: 0.2,
        ..FINE
    };
    const ROTTEN: Timber = Timber {
        late: 0.86,
        grit: 0.55,
        pore: 0.6,
        split: 0.88,
        lip: 0.26,
        open: (0.34, 0.5),
        width: (0.012, 0.045),
        grey: 0.95,
        grime: 0.66,
    };
    let how = m.by([ROTTEN, SOUND, OILED, FINE, FLAWLESS]);
    let (col, sound) = timber_by(a, b, across, half, id, seed, &how);
    let col = times(
        richer(col, m.by([0.45, 0.95, 1.02, 1.06, 1.1])),
        m.by([
            [0.86, 0.87, 0.88],
            [0.98, 0.98, 0.98],
            [1.05, 0.99, 0.9],
            [1.08, 1.0, 0.89],
            [1.13, 1.04, 0.92],
        ]),
    );
    (col, 0.33 * m.sheen * sound)
}

/// Hide (see [`leather_at`](super::super::materials::leather_at)): dried
/// out on a common thing, dark, stiff and cracked right across; sound on an
/// uncommon; and supple, close and evenly curried on the better, a deeper
/// brown for every step.
pub(in crate::textures) fn hide_by(x: f32, y: f32, seed: u32, m: Make) -> Texel {
    let g = grit(x, y, seed);
    let (dark, pale) = m.by([
        ([0.15, 0.13, 0.108], [0.215, 0.185, 0.15]),
        ([0.225, 0.18, 0.137], [0.315, 0.245, 0.175]),
        ([0.245, 0.185, 0.13], [0.335, 0.25, 0.168]),
        ([0.265, 0.19, 0.126], [0.35, 0.252, 0.163]),
        ([0.29, 0.202, 0.13], [0.375, 0.262, 0.165]),
    ]);
    let mut col = mix(dark, pale, 0.15 + 0.7 * fbm(x, y, 3, 3, seed ^ 1));
    // Pebbles, lit from the upper left, with dark creased valleys.
    let c = cells(x, y, 46, seed ^ 2);
    let valley = 1.0 - smoothstep(0.0, 0.14, c.f2 - c.f1);
    let dome = -0.14 * (0.6 * c.off.0 + 0.8 * c.off.1);
    let mut k = 1.0 - m.by([0.4, 0.3, 0.26, 0.23, 0.21]) * valley
        + dome
        + m.by([0.3, 0.22, 0.14, 0.1, 0.08]) * g;
    let creased = m.by([0.8, 0.4, 0.15, 0.0, 0.0]);
    if creased > 0.0 {
        let (crease, _) = strokes(x, y, 10, seed ^ 3, creased, 0.42, 0.5, (0.3, 0.6));
        k *= 1.0 - 0.35 * crease;
    }
    if m.rarity == Rarity::Common {
        // Cracks right across it, their lips dry and pale.
        let crack = fbm(x, y, 11, 3, seed ^ 4) + 0.06 * g;
        let run = smoothstep(0.4, 0.55, noise(x, y, 7, seed ^ 5));
        let open = run * contour(crack, 0.006, 0.032);
        k += 0.2 * run * contour(crack - 0.045, 0.0, 0.03);
        k *= 1.0 - 0.72 * open;
        let dry = patches(x, y, 6, 0.56, seed ^ 8);
        col = mix(col, scale(ASH, 0.5), 0.4 * dry);
    } else {
        let rubbed = patches(x, y, 5, m.by([0.6, 0.62, 0.74, 0.9, 0.95]), seed ^ 8);
        col = mix(col, scale(OCHRE, 0.72), 0.16 * rubbed);
    }
    (scale(col, k), 0.1 * m.sheen * (1.0 - valley))
}

/// Plain weave too fine to count, near grey, for a tint to dye: threadbare,
/// slubbed and soiled brown on a common thing, close and even on a fine
/// one.
pub(in crate::textures) fn linen_by(x: f32, y: f32, seed: u32, m: Make) -> Texel {
    let col = m.by([
        [0.7, 0.655, 0.585],
        [0.7, 0.675, 0.63],
        [0.665, 0.645, 0.605],
        [0.675, 0.655, 0.615],
        [0.69, 0.67, 0.63],
    ]);
    let thread = 0.5 * noise2(x, y, 128, 12, seed) + 0.5 * noise2(x, y, 12, 128, seed ^ 1);
    let mut k = 0.8
        + m.by([0.72, 0.5, 0.44, 0.38, 0.34]) * (thread - 0.5)
        + 0.2 * fbm(x, y, 5, 3, seed ^ 2)
        + m.by([0.26, 0.16, 0.12, 0.09, 0.07]) * grit(x, y, seed);
    let mut col = col;
    let foul = m.by([0.54, 0.66, 9.0, 9.0, 9.0]);
    if foul < 1.0 {
        let stain = patches(x, y, 6, foul, seed ^ 3);
        col = times(col, mix([1.0; 3], [0.72, 0.6, 0.45], 0.7 * stain));
        // Worn so thin that the dark shows between the threads.
        let bare = m.wear * smoothstep(0.56, 0.64, fbm(x, y, 9, 3, seed ^ 4));
        k -= bare * 0.34 * (1.0 - smoothstep(0.35, 0.6, thread));
    }
    (scale(col, k.max(0.2)), 0.0)
}

/// How soiled a place is: `much` of it on an uncommon thing, more on a
/// common one, and next to nothing on anything better.
pub(in crate::textures) fn soiled(
    texel: Texel,
    x: f32,
    y: f32,
    f: u32,
    seed: u32,
    m: Make,
) -> Texel {
    let level = m.by([0.55, 0.71, 0.82, 9.0, 9.0]);
    if level > 1.0 {
        return texel;
    }
    let much = patches(x, y, f, level, seed);
    covered(
        texel,
        times(texel.0, [0.6, 0.52, 0.41]),
        m.by([0.85, 0.6, 0.35, 0.0, 0.0]) * much,
    )
}

// ---------------------------------------------------------------------------
// The finishes that tile.

/// A finish painted by `texel` (see [`paint`]), then brightened or darkened
/// as a whole until its mean brightness is `luma` (0 to 255): the tints on
/// the models assume a finish's, so what a make may add to the plain one's
/// is settled here and not left to its detail.
fn finished(luma: f32, texel: impl Fn(f32, f32) -> Texel) -> Image {
    let n = (SIZE * SIZE) as usize;
    let mut px: Vec<Texel> = Vec::with_capacity(n);
    let mut sum = 0.0;
    for py in 0..SIZE {
        for pxx in 0..SIZE {
            let p = texel(pxx as f32 * UNIT, py as f32 * UNIT);
            sum += 0.299 * p.0[0] + 0.587 * p.0[1] + 0.114 * p.0[2];
            px.push(p);
        }
    }
    let k = luma / 255.0 * n as f32 / sum.max(1e-3);
    Image::from_fn(SIZE, SIZE, |x, y| {
        let (col, sheen) = px[(y * SIZE + x) as usize];
        let [r, g, b, _] = pixel(scale(col, k));
        [r, g, b, shine(sheen)]
    })
}

/// Bright ground steel (see [`steel`]) as a thing of `rarity` has it.
pub fn steel_made(rarity: Rarity) -> Image {
    let m = Make::of(rarity);
    finished(m.by([92.0, 113.0, 128.0, 138.0, 149.0]), |x, y| {
        steel_by(x, y, 0x5701, 0.0, m)
    })
}

/// Forged iron (see [`iron`]) as a thing of `rarity` has it.
pub fn iron_made(rarity: Rarity) -> Image {
    let m = Make::of(rarity);
    finished(m.by([47.0, 54.0, 59.0, 64.0, 70.0]), |x, y| {
        iron_by(x, y, 0x5702, 0.0, m)
    })
}

/// Timber (see [`wood`]) as a thing of `rarity` has it: two boards, the
/// joint between them gaping on a common thing and hardly to be seen on a
/// legendary one.
pub fn wood_made(rarity: Rarity) -> Image {
    const BOARD: f32 = S / 2.0;
    let m = Make::of(rarity);
    let wander = m.by([2.4, 1.4, 0.8, 0.4, 0.2]);
    let gape = m.by([1.0, 0.6, 0.4, 0.3, 0.24]);
    finished(m.by([53.0, 59.0, 64.0, 68.0, 73.0]), |x, y| {
        let wobble = wander * (fbm2(x, 0.0, 3, 1, 2, 113) - 0.5);
        let b = (y - wobble).rem_euclid(S);
        let board = (b / BOARD).floor();
        let across = b - board * BOARD - BOARD / 2.0;
        let wood = timber_made(x, y, across, BOARD / 2.0, (board as u32, 112), m);
        let edge = BOARD / 2.0 - across.abs();
        let gap = gape * (0.8 + 1.2 * noise(x, y, 40, 114));
        let seam = 1.0 - smoothstep(gap, gap + 0.7, edge);
        let lip = 1.0 - smoothstep(gap + 0.5, gap + 3.0, edge);
        let k = if across < 0.0 { 0.15 } else { -0.25 };
        covered(lit(wood, 1.0 + k * lip), SOOT, 0.92 * seam)
    })
}

/// Hide (see [`leather`]) as a thing of `rarity` has it.
pub fn leather_made(rarity: Rarity) -> Image {
    let m = Make::of(rarity);
    finished(m.by([42.0, 54.0, 59.0, 62.0, 66.0]), |x, y| {
        hide_by(x, y, 0x5704, m)
    })
}

/// Woven cloth (see [`cloth`]) as a thing of `rarity` has it: the threads
/// uneven, thin and stained on a common thing, close, even and full on a
/// legendary one. Near grey, so that a tint sets its colour.
pub fn cloth_made(rarity: Rarity) -> Image {
    const THREADS: u32 = 48;
    let m = Make::of(rarity);
    let weave = m.by([
        [0.6, 0.565, 0.515],
        [0.62, 0.6, 0.575],
        [0.62, 0.602, 0.582],
        [0.62, 0.603, 0.585],
        [0.62, 0.604, 0.588],
    ]);
    let slubbed = m.by([0.46, 0.3, 0.22, 0.14, 0.09]);
    let gritty = m.by([0.24, 0.16, 0.12, 0.09, 0.07]);
    finished(m.by([103.0, 120.0, 128.0, 134.0, 140.0]), |x, y| {
        let g = grit(x, y, 108);
        let pitch = S / THREADS as f32;
        // Half a thread in, so the wrap falls mid-thread.
        let (u, v) = (x / pitch + 0.5, y / pitch + 0.5);
        let (i, j) = (u.floor(), v.floor());
        let (fu, fv) = (u - i, v - j);
        let (iu, jv) = (i as u32 % THREADS, j as u32 % THREADS);
        let warp_up = (iu + jv) % 2 == 0;
        let (across, along, thread) = if warp_up {
            (fu, fv, iu)
        } else {
            (fv, fu, jv + 100)
        };
        let round = (across * PI).sin().powf(0.7);
        let arch = 0.7 + 0.3 * (along * PI).sin();
        let tone = 1.0 + slubbed * (rand(thread, 0, 109) - 0.5);
        let slub = if warp_up {
            noise2(x, y, 48, 6, 110 + iu)
        } else {
            noise2(x, y, 6, 48, 110 + jv)
        };
        let mut k = (0.74 + 0.26 * round * arch) * tone * (1.0 + slubbed * (slub - 0.5));
        k += gritty * g;
        // It hangs in soft folds whatever it is.
        k *= 0.82 + 0.36 * fbm(x, y, 3, 3, 101);
        let mut col = weave;
        if m.wear > 0.3 {
            let (crease, _) = strokes(
                x,
                y,
                8,
                102,
                0.5 * m.wear + 0.2,
                0.44,
                0.6,
                (PI / 2.0, 0.25),
            );
            k *= 1.0 - 0.25 * crease;
            let thin = m.by([0.5, 0.64, 0.7, 0.9, 0.9]);
            let bare = smoothstep(thin, thin + 0.08, fbm(x, y, 6, 4, 104) + 0.1 * g);
            k *= 1.0 - m.by([0.62, 0.3, 0.0, 0.0, 0.0]) * bare * (1.0 - round);
            let stain = patches(x, y, 5, m.by([0.52, 0.64, 0.8, 0.9, 0.9]), 105);
            col = times(col, mix([1.0; 3], [0.7, 0.6, 0.47], 0.85 * stain));
        }
        (scale(col, k), 0.0)
    })
}

/// Bone and horn (see [`bone`]) as a thing of `rarity` has it: brown,
/// porous and cracked on a common thing; scraped clean on a better; and
/// polished close and creamy on a fine one, never white.
pub fn bone_made(rarity: Rarity) -> Image {
    let m = Make::of(rarity);
    let stained = m.by([0.5, 0.58, 0.66, 0.8, 0.9]);
    finished(m.by([121.0, 142.0, 153.0, 161.0, 170.0]), |x, y| {
        let g = grit(x, y, 78);
        let ochre = m.by([0.3, 0.22, 0.17, 0.14, 0.12]);
        let mut col = mix(BONE, OCHRE, ochre * (0.5 + fbm(x, y, 3, 3, 71)));
        col = mix(col, OCHRE, 0.3 * patches(x, y, 4, stained, 70));
        col = mix(
            col,
            BARK,
            0.45 * m.wear * patches(x, y, 5, stained + 0.04, 72),
        );
        // Fibres running down the bone (along V).
        let fibres = 0.7 * noise2(x, y, 96, 6, 73) + 0.3 * noise2(x, y, 192, 12, 79);
        let mut k = 0.92
            + m.by([0.3, 0.24, 0.18, 0.14, 0.11]) * (fibres - 0.5)
            + m.by([0.28, 0.19, 0.12, 0.08, 0.06]) * g
            + 0.16 * (fbm(x, y, 2, 2, 75) - 0.5);
        let p = cells(x, y, 38, 74);
        let open = f32::from(rand(p.id, 0, 74) < m.by([0.5, 0.22, 0.1, 0.04, 0.0]));
        let pore = open * (1.0 - smoothstep(0.06, 0.18, p.f1));
        k *= 1.0 - 0.35 * pore;
        col = mix(col, BARK, 0.45 * pore);
        let cracked = m.by([0.75, 0.3, 0.1, 0.0, 0.0]);
        let mut crack = 0.0;
        if cracked > 0.0 {
            let width = m.by([0.55, 0.4, 0.3, 0.3, 0.3]);
            crack = strokes(x, y, 8, 76, cracked, 0.44, width, (PI / 2.0, 0.3)).0;
            k *= 1.0 - 0.5 * crack;
            col = mix(col, UMBER, 0.4 * crack);
        }
        (scale(col, k), 0.33 * m.sheen * (1.0 - pore) * (1.0 - crack))
    })
}
