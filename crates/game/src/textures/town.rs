//! The town sheet: one picture for the Town's own things, cut into patches
//! that the models in `models::townsfolk`, `models::fixtures` and
//! `models::portal` lay over their parts. The townsfolk's faces and
//! clothes, the stall's awning, the practice dummy's sacking, the portal's
//! carved stones and the light inside it.
//!
//! The townsfolk are the first living people in the game, and the one
//! place warm skin and warm cloth are seen: weathered tan faces, russet and
//! mustard wool, brown leather and a faded madder red, all held low and
//! dull as the rest of the palette is. Everything here is old and used but
//! looked after: darned, patched and oiled, not rotting.

use std::f32::consts::{PI, TAU};

use engine::Image;

use super::brute::{
    At, Patch, band, blob, flesh, grit, hide, mail, metal, patched, segment, stitches,
};
use super::materials::patches;
use super::*;

// ---------------------------------------------------------------------------
// The patches.

/// The merchant's head, wrapped [`HEAD_SPREAD`] round from the front
/// (`s` = 0.5) and from [`HEAD_CROWN`] (`t` = 0) down to [`HEAD_CHIN`]:
/// a lean, lined face with a straggling beard, in the shadow of a hood.
pub const MERCHANT_HEAD: Rect = Rect::new(1.0, 1.0, 62.0, 34.0);
/// The trainer's head, laid the same way: bald and weathered, a grey
/// beard, a fringe of cropped grey hair, an old scar through the right
/// brow.
pub const TRAINER_HEAD: Rect = Rect::new(64.0, 1.0, 127.0, 34.0);
/// The merchant's coat from the shoulders (`t` = 0) to the belt, wrapped
/// once round with the front in the middle: russet wool lapped and
/// toggled down the front, faded on the shoulders, darned behind.
pub const COAT_UPPER: Rect = Rect::new(1.0, 36.0, 38.0, 64.0);
/// The coat's skirts from the belt (`t` = 0) to the hem, wrapped once
/// round: split up the front, a patch sewn on, mud risen from the hem.
pub const COAT_LOWER: Rect = Rect::new(40.0, 36.0, 84.0, 64.0);
/// The merchant's hood and mantle, mustard wool, wrapped round from the
/// top (`t` = 0) to the hem, which is bound in a darker braid.
pub const HOOD: Rect = Rect::new(86.0, 36.0, 127.0, 64.0);
/// The trainer's leather jerkin, wrapped once round from the neck
/// (`t` = 0) to its skirt: stitched panels, laced up the front, scuffed,
/// a gash sewn up on the left side.
pub const JERKIN: Rect = Rect::new(1.0, 66.0, 38.0, 92.0);
/// Riveted mail, rows running round, rust in the low places.
pub const MAIL: Rect = Rect::new(40.0, 66.0, 62.0, 92.0);
/// The trainer's padded sleeves: faded madder wool quilted in lines down
/// the arm, wrapped round from the shoulder (`t` = 0) to the wrist.
pub const QUILT: Rect = Rect::new(64.0, 66.0, 84.0, 92.0);
/// Coarse sacking, wrapped once round from the top (`t` = 0): the
/// dummy's body, with a charcoal target on its chest (`s` = 0.5), sword
/// cuts with straw in them and a seam behind. Also the stall's sack.
pub const SACKING: Rect = Rect::new(86.0, 66.0, 127.0, 92.0);
/// The stall's awning seen from above, `s` from its left to its right as
/// seen from the front and `t` from the back (0) to the front edge of the
/// valance (1): faded stripes, bleached, stained and patched.
pub const AWNING: Rect = Rect::new(1.0, 94.0, 40.0, 127.0);
/// The light inside a portal seen face on: a disc filling the patch, its
/// rim at the patch's edges. Greys only; its colour is the glow's.
pub const SWIRL: Rect = Rect::new(42.0, 94.0, 76.0, 127.0);
/// The merchant's russet sleeves, wrapped round from the shoulder
/// (`t` = 0) to the cuff.
pub const SLEEVE: Rect = Rect::new(78.0, 94.0, 100.0, 110.0);
/// The dummy's sack head, wrapped round from the tie at its top (`t` = 0)
/// to its neck: a crude face in charcoal in front.
pub const DUMMY_HEAD: Rect = Rect::new(102.0, 94.0, 127.0, 110.0);
/// The face of the portal's ring stones, `s` along the ring and `t` from
/// its inner edge (0) to its outer: [`RUNE_CELLS`] runes cut in a row, one
/// to a cell, worn and lichened.
pub const RUNES: Rect = Rect::new(78.0, 112.0, 127.0, 127.0);

/// Every patch on the sheet.
#[cfg(test)]
pub const PATCHES: [Rect; 14] = [
    MERCHANT_HEAD,
    TRAINER_HEAD,
    COAT_UPPER,
    COAT_LOWER,
    HOOD,
    JERKIN,
    MAIL,
    QUILT,
    SACKING,
    AWNING,
    SWIRL,
    SLEEVE,
    DUMMY_HEAD,
    RUNES,
];

// ---------------------------------------------------------------------------
// Measurements shared with the models, in tiles.

/// A head is built about its own middle, the eyes at height 0, and its
/// picture wrapped from [`HEAD_CHIN`] up to [`HEAD_CROWN`] round the
/// upright axis through z = [`HEAD_AXIS_Z`].
pub const HEAD_CHIN: f32 = -0.07;
pub const HEAD_CROWN: f32 = 0.074;
pub const HEAD_AXIS_Z: f32 = 0.006;
/// How far round a head its picture is wrapped; the back of the head takes
/// the colours of the picture's two edges, which match.
pub const HEAD_SPREAD: f32 = 1.5 * PI;
/// The runes on each stretch of the ring's face.
pub const RUNE_CELLS: usize = 4;

/// The radius the head painter lays its features out on: distances round
/// the head are angles times this.
const HEAD_R: f32 = 0.05;

// ---------------------------------------------------------------------------
// Colours.

/// Weathered skin, tan and ruddy: warm, never the grey of the dead.
const MERCHANT_SKIN: [f32; 3] = [0.6, 0.44, 0.33];
const TRAINER_SKIN: [f32; 3] = [0.58, 0.41, 0.3];
/// Russet wool, mustard wool and faded madder: the townsfolk's colours.
const RUSSET: [f32; 3] = [0.4, 0.22, 0.13];
const MUSTARD: [f32; 3] = [0.46, 0.35, 0.16];
const MADDER: [f32; 3] = [0.37, 0.18, 0.13];
const OAT: [f32; 3] = [0.6, 0.53, 0.4];
const LEATHER: [f32; 3] = [0.33, 0.235, 0.155];
const STEEL: [f32; 3] = [0.42, 0.42, 0.42];
const BURLAP: [f32; 3] = [0.5, 0.41, 0.27];
const STRAW: [f32; 3] = [0.66, 0.56, 0.3];
const CHARCOAL: [f32; 3] = [0.1, 0.09, 0.08];
const THREAD: [f32; 3] = [0.5, 0.45, 0.35];
const MUD: [f32; 3] = [0.2, 0.15, 0.1];
const STONE: [f32; 3] = [0.37, 0.355, 0.32];
const LICHEN: [f32; 3] = [0.38, 0.4, 0.26];

/// The town sheet.
pub fn town() -> Image {
    patched(&[
        Patch::new(MERCHANT_HEAD, false, merchant_head),
        Patch::new(TRAINER_HEAD, false, trainer_head),
        Patch::new(COAT_UPPER, true, coat_upper),
        Patch::new(COAT_LOWER, true, coat_lower),
        Patch::new(HOOD, true, hood),
        Patch::new(JERKIN, true, jerkin),
        Patch::new(MAIL, true, mail_shirt),
        Patch::new(QUILT, true, quilt),
        Patch::new(SACKING, true, sacking),
        Patch::new(AWNING, false, awning),
        Patch::new(SWIRL, false, swirl),
        Patch::new(SLEEVE, true, sleeve),
        Patch::new(DUMMY_HEAD, true, dummy_head),
        Patch::new(RUNES, false, runes),
    ])
}

// ---------------------------------------------------------------------------
// Cloth.

/// Coarse wool of colour `base`: a loose weave, soft folds hanging down
/// it, pilling, a slow drift of tone and stains with ragged edges.
fn wool(a: &At, base: [f32; 3], seed: u32) -> [f32; 3] {
    let weave =
        0.5 * noise2(a.nx, a.ny, 256, 64, seed) + 0.5 * noise2(a.nx, a.ny, 64, 256, seed + 1);
    let folds = fbm2(a.nx, a.ny, 8, 1, 3, seed + 2);
    let tone = fbm(a.nx, a.ny, 4, 3, seed + 3);
    let mut col = scale(base, 0.86 + 0.28 * tone);
    col = mix(
        col,
        scale(base, 0.62),
        0.4 * patches(a.nx, a.ny, 5, 0.62, seed + 4),
    );
    let pill = smoothstep(0.72, 0.8, noise(a.nx, a.ny, 128, seed + 5));
    let k =
        0.82 + 0.2 * weave + 0.42 * (folds - 0.5) + 0.16 * (grit(a, seed + 6) - 0.5) + 0.06 * pill;
    scale(col, k)
}

/// A patch of other cloth sewn on over a rectangle `(u0, v0)..(u1, v1)`
/// in units: `cloth` inside, a running stitch round its edge, a little
/// shadow under its lower edge. Returns `col` untouched outside it.
fn sewn_patch(
    col: [f32; 3],
    a: &At,
    (u0, v0, u1, v1): (f32, f32, f32, f32),
    cloth: [f32; 3],
) -> [f32; 3] {
    let (u, v) = (a.u, a.v);
    let inside = (u - u0).min(u1 - u).min(v - v0).min(v1 - v);
    if inside < -0.8 {
        return col;
    }
    if inside < 0.0 {
        // The shadow it throws below and to the right.
        let under = if v > v1 || u > u1 { 0.25 } else { 0.0 };
        return scale(col, 1.0 - under * (1.0 + inside / 0.8));
    }
    let mut out = scale(
        wool(a, cloth, 777),
        1.0 + 0.1 * (1.0 - smoothstep(0.0, 0.8, inside)),
    );
    let edge = inside - 0.55;
    let along = if (u - u0).min(u1 - u) < (v - v0).min(v1 - v) {
        v
    } else {
        u
    };
    out = mix(out, THREAD, 0.7 * stitches(along, edge / 0.35, 1.3));
    out
}

// ---------------------------------------------------------------------------
// Heads.

/// How one of the townsfolk looks in the face.
struct Look {
    skin: [f32; 3],
    hair: [f32; 3],
    /// Bald on top, a fringe of cropped hair round the sides and back.
    bald: bool,
    beard: [f32; 3],
    /// 1 a full beard and moustache; less, a straggle on the chin and
    /// stubble.
    full_beard: f32,
    /// Lines on the brow and about the eyes and mouth, 0 to 1.
    age: f32,
    /// An old scar down through the right brow.
    scar: bool,
    /// In the shadow of a hood.
    hooded: bool,
    seed: u32,
}

const MERCHANT: Look = Look {
    skin: MERCHANT_SKIN,
    hair: [0.24, 0.2, 0.16],
    bald: false,
    beard: [0.3, 0.27, 0.23],
    full_beard: 0.45,
    age: 0.75,
    scar: false,
    hooded: true,
    seed: 610,
};

const TRAINER: Look = Look {
    skin: TRAINER_SKIN,
    hair: [0.46, 0.44, 0.41],
    bald: true,
    beard: [0.5, 0.48, 0.44],
    full_beard: 1.0,
    age: 1.0,
    scar: true,
    hooded: false,
    seed: 640,
};

fn merchant_head(a: &At) -> [f32; 3] {
    head(a, &MERCHANT)
}

fn trainer_head(a: &At) -> [f32; 3] {
    head(a, &TRAINER)
}

/// Where on a head a point of its picture lies: across from the middle of
/// the face (to the model's left is positive) and up from the eyes, both
/// in tiles.
fn head_point(a: &At) -> (f32, f32) {
    let turn = (a.s() - 0.5) * HEAD_SPREAD;
    (turn * HEAD_R, HEAD_CROWN - a.t() * (HEAD_CROWN - HEAD_CHIN))
}

/// A face, its hair and its beard, round a head: the features painted as
/// light and shade, since the head itself is a plain egg with a nose.
fn head(a: &At, look: &Look) -> [f32; 3] {
    let (x, y) = head_point(a);
    let ax = x.abs();
    let mut col = flesh(a, look.skin, look.seed);
    let mut k = 1.0;
    // The face catches the light; round the sides it falls away.
    k *= 1.0 - 0.32 * smoothstep(0.02, 0.1, ax);
    // A drift of colour: ruddier over the cheeks and nose, sallow at the
    // temples.
    let ruddy = blob(ax - 0.022, y + 0.017, 0.016, 0.012).max(blob(ax, y + 0.02, 0.008, 0.008));
    col = mix(
        col,
        [col[0] * 1.12, col[1] * 0.84, col[2] * 0.8],
        0.55 * ruddy,
    );

    // The brow: a lit ridge over sunk sockets.
    let eye = (0.0175, 0.002);
    k += 0.16 * blob(ax - 0.016, y - 0.014, 0.017, 0.0045);
    k *= 1.0 - 0.5 * blob(ax - eye.0, y - eye.1, 0.012, 0.0085);
    // Lines across the forehead, a frown between the brows, crow's feet.
    for row in [0.027, 0.034, 0.041] {
        let wave = row + 0.0012 * (ax * 160.0).sin();
        k *= 1.0
            - 0.3 * look.age * band(y, wave, 0.0004, 0.0008) * (1.0 - smoothstep(0.012, 0.03, ax));
    }
    k *= 1.0 - 0.3 * look.age * band(ax, 0.0025, 0.0004, 0.0008) * band(y, 0.012, 0.004, 0.003);
    for dy in [-0.003, 0.0, 0.003] {
        let crow = segment(
            (ax, y),
            (0.027, eye.1 + dy * 0.5),
            (0.034, eye.1 + dy * 1.6),
        );
        k *= 1.0 - 0.25 * look.age * (1.0 - smoothstep(0.0004, 0.0009, crow));
    }
    // The nose: a lit bridge and tip, shade down its sides, dark nostrils,
    // shadow under it.
    k += 0.22 * blob(ax, y + 0.01, 0.0045, 0.014);
    k += 0.2 * blob(ax, y + 0.024, 0.0075, 0.005);
    k *= 1.0 - 0.28 * blob(ax - 0.0085, y + 0.013, 0.003, 0.013);
    k *= 1.0 - 0.6 * blob(ax - 0.0055, y + 0.029, 0.0028, 0.0018);
    k *= 1.0 - 0.38 * blob(ax, y + 0.032, 0.011, 0.0028);
    // Cheekbones lit, hollows under them, folds from the nose to the mouth.
    k += 0.12 * blob(ax - 0.03, y + 0.012, 0.012, 0.007);
    k *= 1.0 - 0.18 * look.age * blob(ax - 0.03, y + 0.03, 0.01, 0.01);
    let fold = segment((ax, y), (0.009, -0.024), (0.019, -0.045));
    k *= 1.0 - (0.25 + 0.25 * look.age) * (1.0 - smoothstep(0.0008, 0.0022, fold));
    // The mouth, turned down a little at the corners; a lit lower lip.
    let mouth = -0.042 - 12.0 * ax * ax;
    k *= 1.0 - 0.72 * band(y, mouth, 0.0007, 0.0011) * (1.0 - smoothstep(0.012, 0.016, ax));
    k += 0.12 * blob(ax, y + 0.047, 0.011, 0.0028);
    // The chin lit, the jaw's underside dark, the neck below in shade.
    k += 0.12 * blob(ax, y + 0.058, 0.012, 0.006);
    k *= 1.0 - 0.4 * smoothstep(-0.062, -0.07, y) * (1.0 - smoothstep(0.03, 0.06, ax));
    // Ears, a quarter of the way round.
    let ear = blob(ax - 0.078, y + 0.006, 0.008, 0.015);
    let inner = blob(ax - 0.078, y + 0.006, 0.0035, 0.008);
    k *= 1.0 + 0.16 * ear - 0.4 * inner;
    col = mix(col, [col[0] * 1.1, col[1] * 0.86, col[2] * 0.84], 0.5 * ear);

    // Hair.
    let wisp = noise2(a.nx, a.ny, 24, 256, look.seed + 1);
    let strands = scale(look.hair, 0.75 + 0.5 * wisp);
    let hair = if look.bald {
        // A cropped fringe round the sides and back, above the ears.
        let side = smoothstep(0.045, 0.065, ax);
        let fringe = band(y, 0.012, 0.022, 0.006);
        side * fringe * smoothstep(0.35, 0.55, grit(a, look.seed + 2) * 0.6 + 0.3)
    } else {
        // Over the brow and down the sides to the jaw; the hood hides most.
        let line = 0.046 - 0.6 * (ax - 0.02).max(0.0) * (ax - 0.02).max(0.0) * 40.0;
        smoothstep(line - 0.003, line + 0.002, y)
            .max(smoothstep(0.06, 0.07, ax) * smoothstep(-0.03, -0.01, y))
    };
    col = mix(col, strands, hair);
    // A bald crown: a little sheen on top, the scalp a shade paler.
    if look.bald {
        k += 0.08 * smoothstep(0.035, 0.07, y) * (1.0 - smoothstep(0.03, 0.08, ax));
    }

    // The beard: full, or a straggle on the chin over stubble.
    let full = look.full_beard;
    let edge = -0.034 + 0.02 * smoothstep(0.016, 0.06, ax) + 0.006 * (1.0 - full);
    let reach = if full >= 1.0 { 0.075 } else { 0.03 };
    let jaw =
        smoothstep(edge + 0.002, edge - 0.003, y) * (1.0 - smoothstep(reach - 0.01, reach, ax));
    let moustache = full
        * band(y, -0.036 + 3.0 * ax * ax, 0.0028, 0.0015)
        * (1.0 - smoothstep(0.014, 0.019, ax));
    let curl = noise2(a.nx, a.ny, 48, 160, look.seed + 3);
    let beard_col = scale(look.beard, 0.7 + 0.55 * curl);
    let beard = jaw * (0.35 + 0.65 * full.max(smoothstep(0.03, 0.0, ax)));
    let stubble = jaw * (1.0 - full) * smoothstep(0.45, 0.6, grit(a, look.seed + 4));
    col = mix(col, beard_col, (0.9 * beard).max(0.9 * moustache));
    col = mix(col, scale(look.beard, 0.6), 0.4 * stubble);
    // The mouth shows through the beard as a dark line.
    k *= 1.0 - 0.4 * full * band(y, mouth, 0.0008, 0.0012) * (1.0 - smoothstep(0.01, 0.014, ax));

    // An old scar from the brow down across the right cheek, paler and
    // shiny, the brow split where it crosses.
    if look.scar {
        let d = segment((x, y), (-0.012, 0.028), (-0.029, -0.022));
        let scar = 1.0 - smoothstep(0.0009, 0.0018, d);
        col = mix(col, [0.66, 0.5, 0.44], 0.75 * scar);
        k *= 1.0 - 0.3 * band(d, 0.0022, 0.0004, 0.0006);
    }

    let mut out = scale(col, k);

    // Brows: hair over the ridge, split by the scar.
    let brow = segment((ax, y), (0.0075, 0.0115), (0.028, 0.0145));
    let thick = if look.bald { 0.0024 } else { 0.0019 };
    let mut brows = 1.0 - smoothstep(thick * 0.6, thick, brow);
    if look.scar && x < 0.0 {
        brows *= smoothstep(
            0.0015,
            0.003,
            segment((x, y), (-0.012, 0.028), (-0.029, -0.022)),
        );
    }
    out = mix(out, scale(look.hair, 0.8), 0.85 * brows);
    // The eyes: small, deep in the sockets, the upper lid's shadow over
    // them, looking straight ahead.
    let white = blob(ax - eye.0, y - eye.1, 0.0056, 0.0024);
    out = mix(out, [0.5, 0.46, 0.4], 0.9 * white);
    let iris = blob(ax - eye.0 + 0.0006, y - eye.1, 0.0026, 0.0026);
    out = mix(out, [0.16, 0.12, 0.09], 0.95 * iris);
    let lid = band(y, eye.1 + 0.0024, 0.0006, 0.0009) * blob(ax - eye.0, 0.0, 0.0065, 1.0);
    out = mix(out, scale(look.skin, 0.3), 0.8 * lid);

    // Under a hood: the brow and the sides in its shadow.
    if look.hooded {
        let shade = smoothstep(0.012, 0.05, y).max(smoothstep(0.03, 0.06, ax));
        out = scale(out, 1.0 - 0.45 * shade);
    }
    out
}

// ---------------------------------------------------------------------------
// The merchant's clothes.

fn coat_upper(a: &At) -> [f32; 3] {
    let mut col = wool(a, RUSSET, 520);
    let front = a.round(0.5);
    let side = a.s() - 0.5;
    // Faded where the weather has had it, over the shoulders.
    col = mix(
        col,
        scale(mix(RUSSET, OAT, 0.35), 1.05),
        0.35 * (1.0 - smoothstep(0.0, 0.35, a.t())),
    );
    // The front: the right panel lapped over the left, its edge lit, the
    // shadow it throws beside it.
    let lap = front - 0.6 * side.signum();
    let mut k = 1.0;
    k *= 1.0 - 0.45 * band(lap, 0.0, 0.25, 0.4) * smoothstep(0.0, 0.1, side.abs() + 0.05);
    k += 0.15 * band(front, 1.2, 0.3, 0.4);
    // Horn toggles on cord loops down the front.
    for i in 0..3 {
        let ty = a.h * (0.22 + 0.24 * i as f32);
        let toggle = blob(a.u - a.w * 0.5 - 1.4, a.v - ty, 1.1, 0.5);
        col = mix(col, [0.5, 0.42, 0.3], 0.9 * toggle);
        k *= 1.0 - 0.3 * blob(a.u - a.w * 0.5 - 1.2, a.v - ty - 0.6, 1.4, 0.5) * (1.0 - toggle);
        let cord = band(a.v, ty, 0.2, 0.2) * band(a.u - a.w * 0.5, 0.0, 1.0, 0.3);
        col = mix(col, scale(MUD, 1.4), 0.7 * cord * (1.0 - toggle));
    }
    // Grime where the belt and pack straps rub; a darn on the back.
    k *= 1.0 - 0.3 * smoothstep(0.8, 1.0, a.t());
    let darn = (a.w * 0.08, a.h * 0.45, a.w * 0.2, a.h * 0.7);
    col = sewn_patch(col, a, darn, [0.33, 0.3, 0.2]);
    scale(col, k)
}

fn coat_lower(a: &At) -> [f32; 3] {
    let mut col = wool(a, scale(RUSSET, 0.92), 530);
    let front = a.round(0.5);
    let mut k = 1.0;
    // The split up the front, dark in its depth, its edges worn.
    k *= 1.0 - 0.6 * band(front, 0.0, 0.25, 0.35) * smoothstep(0.15, 0.4, a.t());
    k += 0.12 * band(front, 0.8, 0.25, 0.3);
    // Folds deepening down to the hem.
    k *= 1.0 - 0.25 * a.t() * smoothstep(0.55, 0.75, fbm2(a.nx, a.ny, 10, 1, 2, 531));
    // A square of olive cloth sewn over a tear, on the left front.
    col = sewn_patch(
        col,
        a,
        (a.w * 0.62, a.h * 0.35, a.w * 0.75, a.h * 0.6),
        [0.32, 0.3, 0.17],
    );
    // Mud splashed up from the road, thickest at the hem; the hem itself
    // frayed and dark.
    let (wx, wy) = warp(a.nx, a.ny, 6.0, 532);
    let mud = smoothstep(0.55, 1.0, a.t())
        * smoothstep(0.42, 0.62, fbm(wx, wy, 12, 3, 533) + 0.35 * (a.t() - 0.6));
    col = mix(col, scale(MUD, 0.9 + 0.3 * grit(a, 534)), 0.75 * mud);
    k *= 1.0 - 0.45 * smoothstep(0.9, 1.0, a.t());
    // Grime under the belt.
    k *= 1.0 - 0.3 * (1.0 - smoothstep(0.0, 0.12, a.t()));
    scale(col, k)
}

fn hood(a: &At) -> [f32; 3] {
    let mut col = wool(a, MUSTARD, 540);
    // Bleached on top where the sun has had it.
    col = mix(
        col,
        scale(mix(MUSTARD, OAT, 0.5), 1.05),
        0.35 * (1.0 - smoothstep(0.0, 0.4, a.t())),
    );
    let mut k = 1.0;
    // A seam up the back of the hood.
    k *= 1.0 - 0.3 * band(a.round(0.0), 0.0, 0.2, 0.3) * (1.0 - smoothstep(0.3, 0.45, a.t()));
    // The hem bound in a darker braid, frayed.
    let braid = smoothstep(0.86, 0.89, a.t());
    let plait = 0.75 + 0.25 * ((a.u * 2.2 + a.v * 1.4) * PI).sin();
    col = mix(col, scale([0.3, 0.2, 0.11], plait), braid);
    k *= 1.0 - 0.2 * smoothstep(0.97, 1.0, a.t());
    scale(col, k)
}

fn sleeve(a: &At) -> [f32; 3] {
    let col = wool(a, scale(RUSSET, 0.95), 550);
    // Bunched folds at the elbow; the cuff grimy and worn.
    let mut k =
        1.0 - 0.25 * band(a.t(), 0.5, 0.06, 0.1) * smoothstep(0.4, 0.6, noise(a.nx, a.ny, 24, 551));
    k *= 1.0 - 0.35 * smoothstep(0.82, 0.97, a.t());
    k += 0.1 * band(a.t(), 0.86, 0.02, 0.03);
    scale(col, k)
}

// ---------------------------------------------------------------------------
// The trainer's clothes.

fn jerkin(a: &At) -> [f32; 3] {
    let mut col = hide(a, LEATHER, 560);
    let mut k = 1.0;
    // Six panels stitched together, the seams sunk, a row of stitches
    // down each.
    let pitch = a.w / 6.0;
    let seam = (a.u + pitch * 0.5).rem_euclid(pitch) - pitch * 0.5;
    let at_front = a.round(0.5) < pitch * 0.7;
    if !at_front {
        k *= 1.0 - 0.35 * band(seam, 0.0, 0.15, 0.3);
        col = mix(col, THREAD, 0.5 * stitches(a.v, (seam - 0.55) / 0.3, 1.1));
        k += 0.08 * band(seam, -0.6, 0.2, 0.3);
    }
    // Laced up the front: two rows of eyelets and a thong criss-crossed
    // between them, from the neck to the waist.
    let front = a.u - a.w * 0.5;
    if a.t() < 0.72 {
        let rung = 2.4;
        let row = (a.v / rung).round() * rung;
        for x in [-1.4f32, 1.4] {
            let eyelet = blob(front - x, a.v - row, 0.45, 0.45);
            k *= 1.0 - 0.6 * eyelet;
        }
        let phase = (a.v / rung).rem_euclid(1.0);
        let lace = band(front, 2.8 * (phase - 0.5), 0.3, 0.25).max(band(
            front,
            -2.8 * (phase - 0.5),
            0.3,
            0.25,
        ));
        let thong = lace * band(front, 0.0, 1.4, 0.2);
        col = mix(
            col,
            scale([0.22, 0.15, 0.1], 0.9 + 0.3 * phase),
            0.9 * thong,
        );
        // The gap between the edges, the shirt's dark showing.
        k *= 1.0 - 0.4 * band(front, 0.0, 0.5, 0.4) * (1.0 - thong);
    }
    // Scuffed pale over the chest and where the arms rub.
    let scuff = smoothstep(0.62, 0.8, fbm(a.nx, a.ny, 10, 3, 561));
    col = mix(col, scale(mix(LEATHER, OAT, 0.5), 0.9), 0.3 * scuff);
    // A gash on the left side, sewn up with coarse thread.
    let (gu, gv) = (a.u - a.w * 0.3, a.v - a.h * 0.42);
    let gash = segment((gu, gv), (-2.0, -1.5), (2.0, 1.2));
    k *= 1.0 - 0.5 * (1.0 - smoothstep(0.15, 0.35, gash));
    let along = (gu * 0.8 + gv * 0.6) * 1.6;
    let cross = band(along.rem_euclid(1.0), 0.5, 0.1, 0.1) * (1.0 - smoothstep(0.6, 0.9, gash));
    col = mix(
        col,
        THREAD,
        0.6 * cross * smoothstep(2.4, 2.0, gu.hypot(gv)),
    );
    // Darker and oily low down, where the belt sits.
    k *= 1.0 - 0.25 * smoothstep(0.8, 1.0, a.t());
    scale(col, k)
}

fn mail_shirt(a: &At) -> [f32; 3] {
    let base = metal(a, STEEL, 0.45, 570);
    let ring = mail(a.u, a.v, 1.15);
    let col = scale(base, ring);
    // Rust in the low rows and the hollows.
    let rust = smoothstep(0.55, 0.75, fbm(a.nx, a.ny, 8, 3, 571) + 0.25 * a.t());
    mix(col, scale(super::brute::RUST, ring), 0.45 * rust)
}

fn quilt(a: &At) -> [f32; 3] {
    let mut col = wool(a, MADDER, 580);
    // Padding quilted in lines down the arm, puffed between them.
    let pitch = a.w / 7.0;
    let f = (a.u / pitch).rem_euclid(1.0);
    let puff = (f * PI).sin();
    let mut k = 0.72 + 0.34 * puff;
    col = mix(
        col,
        THREAD,
        0.5 * stitches(a.v, ((f - 0.5).abs() * pitch - pitch * 0.5) / 0.25, 1.0)
            * band(f, 0.0, 0.08, 0.05).max(band(f, 1.0, 0.08, 0.05)),
    );
    // Faded and frayed.
    col = mix(
        col,
        scale(mix(MADDER, OAT, 0.4), 0.95),
        0.3 * smoothstep(0.55, 0.75, fbm(a.nx, a.ny, 6, 3, 581)),
    );
    k *= 1.0 - 0.3 * smoothstep(0.85, 1.0, a.t());
    scale(col, k)
}

// ---------------------------------------------------------------------------
// The dummy and the stall.

/// Coarse open-weave sacking.
fn burlap(a: &At, seed: u32) -> [f32; 3] {
    let pitch = 1.3;
    let (fu, fv) = ((a.u / pitch).rem_euclid(1.0), (a.v / pitch).rem_euclid(1.0));
    let warp_up = ((a.u / pitch).floor() + (a.v / pitch).floor()).rem_euclid(2.0) < 1.0;
    let (across, along) = if warp_up { (fu, fv) } else { (fv, fu) };
    let thread = (across * PI).sin().powf(0.6) * (0.75 + 0.25 * (along * PI).sin());
    let hole = (1.0 - smoothstep(0.0, 0.2, fu.min(1.0 - fu)))
        * (1.0 - smoothstep(0.0, 0.2, fv.min(1.0 - fv)));
    let tone = fbm(a.nx, a.ny, 5, 3, seed);
    let mut col = scale(BURLAP, 0.82 + 0.3 * tone);
    col = mix(
        col,
        scale(MUD, 1.5),
        0.45 * patches(a.nx, a.ny, 5, 0.6, seed + 1),
    );
    let k = (0.62 + 0.42 * thread) * (1.0 - 0.45 * hole) + 0.14 * (grit(a, seed + 2) - 0.5);
    scale(col, k)
}

/// A sword cut through sacking along `a0`..`b0` (units): a dark slit with
/// pale straw bristling out of it.
fn cut(col: [f32; 3], a: &At, p0: (f32, f32), p1: (f32, f32)) -> [f32; 3] {
    let d = segment((a.u, a.v), p0, p1);
    if d > 2.5 {
        return col;
    }
    let slit = 1.0 - smoothstep(0.2, 0.5, d);
    let straw =
        (1.0 - smoothstep(0.4, 2.2, d)) * smoothstep(0.55, 0.7, noise2(a.nx, a.ny, 12, 128, 590));
    let out = mix(col, scale(STRAW, 0.8 + 0.4 * grit(a, 591)), 0.9 * straw);
    mix(out, scale(MUD, 0.5), 0.9 * slit)
}

fn sacking(a: &At) -> [f32; 3] {
    let mut col = burlap(a, 600);
    // A seam stitched up the back.
    let back = a.round(0.0);
    col = scale(col, 1.0 - 0.35 * band(back, 0.0, 0.25, 0.4));
    col = mix(
        col,
        scale(THREAD, 0.8),
        0.6 * stitches(a.v, (back - 0.7) / 0.3, 1.6),
    );
    // A target rubbed on the chest in charcoal, two rings and a cross.
    let (du, dv) = (a.u - a.w * 0.5, a.v - a.h * 0.38);
    let r = du.hypot(dv * 1.1);
    let rings = band(r, 2.2, 0.3, 0.3).max(band(r, 5.0, 0.35, 0.35));
    let cross =
        band(du, 0.0, 0.25, 0.25).max(band(dv, 0.0, 0.25, 0.25)) * (1.0 - smoothstep(1.4, 1.8, r));
    let smudge = 0.55 + 0.4 * noise(a.nx, a.ny, 32, 601);
    col = mix(col, CHARCOAL, smudge * rings.max(cross));
    // Old cuts with the straw coming through.
    for (p, q) in [
        ((0.34, 0.2), (0.44, 0.55)),
        ((0.58, 0.6), (0.7, 0.68)),
        ((0.12, 0.5), (0.2, 0.3)),
        ((0.8, 0.25), (0.88, 0.5)),
    ] {
        col = cut(col, a, (p.0 * a.w, p.1 * a.h), (q.0 * a.w, q.1 * a.h));
    }
    // Gathered and dark at the top, frayed at the foot.
    let k = 1.0 - 0.3 * (1.0 - smoothstep(0.0, 0.1, a.t())) - 0.25 * smoothstep(0.92, 1.0, a.t());
    scale(col, k)
}

fn dummy_head(a: &At) -> [f32; 3] {
    let mut col = burlap(a, 620);
    // Gathered under the tie at the top, folds running down from it.
    let gather = 1.0 - smoothstep(0.0, 0.3, a.t());
    let folds = 0.5 + 0.5 * (a.s() * TAU * 9.0).sin();
    col = scale(col, 1.0 - 0.35 * gather * folds);
    // A face scrawled in charcoal: two crosses for eyes, a straight mouth.
    let (du, dv) = (a.u - a.w * 0.5, a.v - a.h * 0.48);
    let mut ink: f32 = 0.0;
    for ex in [-2.0f32, 2.0] {
        let (x, y) = (du - ex, dv);
        ink = ink.max(1.0 - smoothstep(0.25, 0.4, segment((x, y), (-0.9, -0.8), (0.9, 0.8))));
        ink = ink.max(1.0 - smoothstep(0.25, 0.4, segment((x, y), (-0.9, 0.8), (0.9, -0.8))));
    }
    ink = ink.max(1.0 - smoothstep(0.25, 0.4, segment((du, dv), (-2.0, 3.2), (2.2, 2.9))));
    col = mix(
        col,
        CHARCOAL,
        ink * (0.6 + 0.35 * noise(a.nx, a.ny, 48, 621)),
    );
    // A slash across the brow.
    col = cut(col, a, (a.w * 0.3, a.h * 0.25), (a.w * 0.6, a.h * 0.33));
    col
}

fn awning(a: &At) -> [f32; 3] {
    // Eight stripes across, madder and oat in turn, running front to back.
    let stripe = (a.s() * 8.0).floor() as i32;
    let f = (a.s() * 8.0).rem_euclid(1.0);
    let base = if stripe.rem_euclid(2) == 0 {
        MADDER
    } else {
        OAT
    };
    let mut col = wool(a, base, 650);
    // Sewn seams between the stripes.
    let seam = f.min(1.0 - f) * a.w / 8.0;
    col = scale(col, 1.0 - 0.3 * (1.0 - smoothstep(0.1, 0.35, seam)));
    // Bleached by the sun towards the back and top; streaked by rain run
    // down towards the front edge.
    col = mix(col, scale(OAT, 0.95), 0.25 * (1.0 - a.t()));
    let streak = smoothstep(0.55, 0.75, noise2(a.nx, a.ny, 24, 2, 651));
    col = scale(col, 1.0 - 0.25 * streak * a.t());
    // Water stains with dark tide lines.
    let (wx, wy) = warp(a.nx, a.ny, 8.0, 652);
    let stain = fbm(wx, wy, 6, 3, 653);
    col = mix(
        col,
        scale(mix(base, MUD, 0.5), 0.8),
        0.45 * smoothstep(0.6, 0.63, stain),
    );
    col = scale(col, 1.0 - 0.2 * band(stain, 0.62, 0.005, 0.01));
    // A patch over a tear.
    col = sewn_patch(
        col,
        a,
        (a.w * 0.58, a.h * 0.3, a.w * 0.72, a.h * 0.46),
        [0.36, 0.32, 0.2],
    );
    // The valance: darker, a braid along the top of it.
    let k = 1.0 - 0.15 * smoothstep(0.82, 0.86, a.t()) + 0.1 * band(a.t(), 0.845, 0.008, 0.008);
    scale(col, k)
}

// ---------------------------------------------------------------------------
// The portal.

/// The light in a portal: a disc, deep and dim in the middle (the way
/// through), arms of brighter light wound round it, turning out to a
/// bright rim. Greys; the glow gives the colour.
fn swirl(a: &At) -> [f32; 3] {
    let (dx, dy) = (a.s() - 0.5, a.t() - 0.5);
    let r = 2.0 * dx.hypot(dy);
    let angle = dy.atan2(dx);
    let (wx, wy) = warp(a.nx, a.ny, 6.0, 660);
    let n = fbm(wx, wy, 6, 3, 661);
    // Three arms wound into the middle, sharp-edged, dark between.
    let arms = (0.5 + 0.5 * (3.0 * angle + 9.0 * r + 1.6 * (n - 0.5)).cos()).powf(1.6);
    let fine = 0.5 + 0.5 * (7.0 * angle - 16.0 * r + 4.0 * n).cos();
    let well = smoothstep(0.05, 0.6, r);
    let mut k = 0.24 + 0.16 * well + 0.48 * arms * well + 0.07 * fine;
    // A bright rim where it meets the stones.
    k += 0.3 * band(r, 0.88, 0.04, 0.08);
    k *= 0.92 + 0.16 * noise(a.nx, a.ny, 64, 662);
    let k = k.min(0.97);
    // A faint shift of hue: paler in the arms.
    [k * (0.92 + 0.08 * arms), k, k * (0.97 + 0.03 * arms)]
}

/// Rough old stone, the portal ring's face, with a row of runes cut in it.
fn runes(a: &At) -> [f32; 3] {
    let (wx, wy) = warp(a.nx, a.ny, 8.0, 670);
    let tone = fbm(wx, wy, 6, 4, 671);
    let mut col = scale(STONE, 0.8 + 0.4 * tone);
    let pits = smoothstep(0.66, 0.8, noise(a.nx, a.ny, 96, 672));
    let mut k = 0.92 + 0.22 * (grit(a, 673) - 0.5) - 0.25 * pits;
    // Worn rounded edges: lit along the inner edge, shaded at the outer.
    k += 0.15 * (1.0 - smoothstep(0.0, 0.12, a.t())) - 0.2 * smoothstep(0.88, 1.0, a.t());
    // One rune to a cell: a stem and two or three branches cut into it.
    let cells = RUNE_CELLS as f32;
    let cell = (a.s() * cells).floor().min(cells - 1.0);
    let id = cell as u32 + 7;
    let cw = a.w / cells;
    let (cu, cv) = (a.u - (cell + 0.5) * cw, a.v - 0.5 * a.h);
    let (hw, hh) = (cw * 0.28, a.h * 0.3);
    let mut strokes: Vec<((f32, f32), (f32, f32))> = vec![((0.0, -hh), (0.0, hh))];
    for b in 0..3u32 {
        if b == 2 && rand(id, 9, 674) < 0.5 {
            continue;
        }
        let from = (rand(id, b, 675) - 0.5) * 1.2 * hh;
        let side = if rand(id, b + 3, 676) < 0.5 {
            -1.0
        } else {
            1.0
        };
        let rise = if rand(id, b + 6, 677) < 0.5 {
            -0.8
        } else {
            0.8
        };
        strokes.push(((0.0, from), (side * hw, from + rise * hh)));
    }
    let d = strokes
        .iter()
        .map(|&(p, q)| segment((cu, cv), p, q))
        .fold(f32::MAX, f32::min);
    let groove = 1.0 - smoothstep(0.35, 0.6, d);
    // The cut's far wall catches the light below it.
    let lip = band(d, 0.75, 0.15, 0.2) * smoothstep(-0.5, 0.5, cv);
    k *= 1.0 - 0.55 * groove;
    k += 0.12 * lip;
    // Lichen in grey-green crusts, kept out of the cuts.
    let lichen = patches(a.nx, a.ny, 7, 0.64, 678) * (1.0 - groove);
    col = mix(col, scale(LICHEN, 0.85 + 0.3 * grit(a, 679)), 0.6 * lichen);
    scale(col, k)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luma(p: [u8; 4]) -> f32 {
        0.299 * f32::from(p[0]) + 0.587 * f32::from(p[1]) + 0.114 * f32::from(p[2])
    }

    /// The pixel at fractions (`s`, `t`) of `r`.
    fn at(img: &Image, r: Rect, s: f32, t: f32) -> [u8; 4] {
        let [u, v] = r.uv(s, t);
        img.get((u * SIZE as f32) as u32, (v * SIZE as f32) as u32)
    }

    /// Mean colour over a little square of `r` round (`s`, `t`).
    fn mean(img: &Image, r: Rect, s: f32, t: f32, half: f32) -> [f32; 3] {
        let mut sum = [0.0f32; 3];
        for i in 0..9 {
            for j in 0..9 {
                let p = at(
                    img,
                    r,
                    s + half * (i as f32 / 4.0 - 1.0),
                    t + half * (j as f32 / 4.0 - 1.0),
                );
                for c in 0..3 {
                    sum[c] += f32::from(p[c]) / 81.0;
                }
            }
        }
        sum
    }

    #[test]
    fn patches_stay_on_the_sheet_and_apart() {
        for (i, a) in PATCHES.iter().enumerate() {
            assert!(a.x0 >= 1.0 && a.y0 >= 1.0 && a.x1 <= S - 1.0 && a.y1 <= S - 1.0);
            for b in &PATCHES[i + 1..] {
                let apart = a.x1 + 2.0 <= b.x0
                    || b.x1 + 2.0 <= a.x0
                    || a.y1 + 2.0 <= b.y0
                    || b.y1 + 2.0 <= a.y0;
                assert!(apart, "{a:?} and {b:?} overlap");
            }
        }
    }

    #[test]
    fn the_sheet_is_never_black_or_white() {
        let img = town();
        assert_eq!((img.width, img.height), (SIZE, SIZE));
        for p in &img.pixels {
            assert!(p[..3].iter().any(|&c| c > 6), "pure black {p:?}");
            assert!(p[..3].iter().any(|&c| c < 250), "pure white {p:?}");
        }
    }

    #[test]
    fn the_townsfolk_are_warm_and_their_eyes_dark() {
        let img = town();
        for head in [MERCHANT_HEAD, TRAINER_HEAD] {
            // A cheek is warm skin: red over green over blue.
            let cheek = mean(&img, head, 0.5 - 0.025 / (HEAD_R * HEAD_SPREAD), 0.5, 0.01);
            assert!(
                cheek[0] > cheek[1] + 15.0 && cheek[1] > cheek[2],
                "{cheek:?}"
            );
            // The eyes are dark against the skin round them.
            let t = HEAD_CROWN / (HEAD_CROWN - HEAD_CHIN);
            let s = 0.5 + 0.0175 / (HEAD_R * HEAD_SPREAD);
            let eye = luma(at(&img, head, s, t));
            let brow = luma(at(&img, head, s, t - 0.12));
            assert!(eye < brow, "eye {eye} brow {brow}");
        }
        // Their clothes are warm too, never the grey of the dead.
        for (r, s, t) in [
            (COAT_UPPER, 0.3, 0.5),
            (HOOD, 0.3, 0.5),
            (QUILT, 0.5, 0.5),
            (JERKIN, 0.2, 0.5),
        ] {
            let c = mean(&img, r, s, t, 0.1);
            assert!(c[0] > c[2] + 20.0, "{r:?}: {c:?}");
        }
    }

    #[test]
    fn the_portal_s_light_is_bright_at_its_rim_and_deep_in_its_middle() {
        let img = town();
        let middle = luma(at(&img, SWIRL, 0.5, 0.5));
        let rim = mean(&img, SWIRL, 0.5, 0.5 - 0.45, 0.01);
        let rim = 0.299 * rim[0] + 0.587 * rim[1] + 0.114 * rim[2];
        assert!(rim > middle + 40.0, "rim {rim} middle {middle}");
        // Greys only: the glow gives it its colour.
        for i in 0..20 {
            let p = at(&img, SWIRL, 0.1 + 0.04 * i as f32, 0.5);
            let spread = p[..3].iter().max().unwrap() - p[..3].iter().min().unwrap();
            assert!(spread < 24, "{p:?}");
        }
    }
}
