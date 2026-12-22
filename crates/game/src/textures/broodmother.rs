//! The broodmother's skin: one picture, cut into patches that the model
//! lays over its parts. As for the other creatures, each patch's rectangle
//! is a constant here, shared with the model.
//!
//! Where her young are furred, she is bald: mange has left her a grey,
//! dirty pink hide, creased and stretched, crossed with old scars and wet
//! with sores, and what fur she still has stands black and greasy down her
//! spine and over the hump of her shoulders. Her one accent is the yellow
//! of her teeth.

use super::{
    brute::{At, Patch, band, blob, blood, flesh, fur, grit, patched, segment},
    skeleton::{ENAMEL, HOLLOW, bump},
    *,
};

/// The trunk, wrapped all the way round it, the spine down the middle and
/// the seam along the belly: the neck at the top, the rump at the foot.
pub const BODY: Rect = Rect::new(0.0, 0.0, 84.0, 60.0);
/// The head, wrapped round it the same way: the nose at the top, the nape
/// at the foot.
pub const HEAD: Rect = Rect::new(0.0, 64.0, 56.0, 104.0);
/// The lower jaw laid along it from its hinge: the wet inside above, the
/// chin below.
pub const JAW: Rect = Rect::new(60.0, 64.0, 84.0, 84.0);
/// An ear laid along it from its root: its inside, facing forward, in the
/// upper half, its back in the lower.
pub const EAR: Rect = Rect::new(60.0, 88.0, 84.0, 104.0);
/// The tail, laid along it from its root.
pub const TAIL: Rect = Rect::new(0.0, 108.0, 84.0, 122.0);
/// A ham or a shoulder, wrapped round it, its outside in the middle.
pub const THIGH: Rect = Rect::new(88.0, 0.0, 116.0, 22.0);
/// A shin or a forearm, wrapped round it, its outside in the middle.
pub const SHIN: Rect = Rect::new(88.0, 25.0, 114.0, 47.0);
/// A bare paw, wrapped round it, its top in the middle, toes at the top.
pub const PAW: Rect = Rect::new(88.0, 50.0, 108.0, 66.0);
/// A toe laid along it, ending in its claw.
pub const TOE: Rect = Rect::new(112.0, 50.0, 128.0, 58.0);
/// An incisor, laid along it from the gum.
pub const TOOTH: Rect = Rect::new(112.0, 61.0, 128.0, 68.0);
/// An eye, laid along it from its foot to its top.
pub const EYE: Rect = Rect::new(112.0, 71.0, 122.0, 81.0);
/// A dug, laid along it from its root.
pub const DUG: Rect = Rect::new(88.0, 70.0, 108.0, 80.0);
/// A spike of matted fur, laid along it from its root.
pub const BRISTLE: Rect = Rect::new(88.0, 84.0, 108.0, 94.0);
/// The broken spear's haft, laid along it from the wound.
pub const HAFT: Rect = Rect::new(88.0, 98.0, 108.0, 104.0);
/// One of her young, laid along it from its rump to its nose, its back
/// above.
pub const PUP: Rect = Rect::new(88.0, 108.0, 116.0, 122.0);
/// The ear of one of her young, laid along it from its root.
pub const PUP_EAR: Rect = Rect::new(112.0, 85.0, 120.0, 93.0);

/// Bald, unwashed hide; where it is stretched thin over the belly; and
/// where it has been rubbed grey.
const HIDE: [f32; 3] = [0.42, 0.33, 0.285];
const BELLY: [f32; 3] = [0.51, 0.405, 0.345];
const RUBBED: [f32; 3] = [0.33, 0.295, 0.265];
/// What is left of her fur.
const COAT: [f32; 3] = [0.2, 0.165, 0.135];
/// A healed scar, and an open sore.
const SCAR: [f32; 3] = [0.6, 0.47, 0.41];
const SORE: [f32; 3] = [0.27, 0.105, 0.08];

/// Bald hide, `soft` (0 to 1) of the way from the leather of her back to
/// the thin skin of her belly: mottled, creased across the picture, grey
/// where she has rubbed it on the rock and filthy in its folds.
fn bald(a: &At, soft: f32, seed: u32) -> [f32; 3] {
    let mut col = flesh(a, mix(HIDE, BELLY, soft), seed);
    let (wx, wy) = warp(a.nx, a.ny, 9.0, seed + 5);
    col = mix(
        col,
        RUBBED,
        0.75 * smoothstep(0.42, 0.68, fbm(wx, wy, 7, 3, seed + 6)),
    );
    col = mix(
        col,
        scale(UMBER, 0.75),
        0.65 * smoothstep(0.52, 0.76, fbm(wx, wy, 13, 3, seed + 7)),
    );
    // Folds: thin dark lines with a lit lip under each.
    let fold = fbm2(wx, wy, 5, 15, 2, seed + 8);
    let line = 1.0 - smoothstep(0.0, 0.045, (fold - 0.5).abs());
    let lip = bump(fold, 0.56, 0.05);
    // Pimples, and the stubs of hairs.
    let stub = smoothstep(0.68, 0.82, noise(a.nx, a.ny, 120, seed + 9));
    scale(
        col,
        (1.0 - 0.36 * line + 0.12 * lip)
            * (1.0 - 0.25 * stub)
            * (0.94 + 0.2 * (grit(a, seed) - 0.5)),
    )
}

/// `cover` (0 to 1) of black, greasy fur over `skin`, its edge ragged with
/// single locks.
fn coated(skin: [f32; 3], a: &At, cover: f32, seed: u32) -> [f32; 3] {
    let locks = noise2(a.nx, a.ny, 90, 14, seed + 3);
    let on = smoothstep(0.42, 0.56, cover + 0.28 * (locks - 0.5));
    let hair = scale(fur(a, COAT, seed), 1.05);
    // The skin round its edge lies in its shadow.
    let shade = 1.0 - 0.3 * smoothstep(0.2, 0.42, cover);
    mix(scale(skin, shade), hair, on)
}

/// A cut, from one end to the other.
type Cut = ((f32, f32), (f32, f32));

/// Healed cuts along `cuts` (in units on the patch), pale and puckered.
fn scarred(mut col: [f32; 3], a: &At, cuts: &[Cut]) -> [f32; 3] {
    let (x, y) = warp(a.u, a.v, 3.0, 77);
    for &(p, q) in cuts {
        let d = segment((x, y), p, q);
        let pucker = 0.75 + 0.25 * ((a.u + a.v) * 2.4).sin();
        col = scale(col, 1.0 - 0.4 * band(d, 0.95, 0.15, 0.45));
        col = mix(col, scale(SCAR, pucker), 0.85 * band(d, 0.0, 0.3, 0.35));
    }
    col
}

/// The trunk, round it (its spine in the middle, its belly at both edges)
/// from the neck to the rump: a ridge of fur from the hump down the spine,
/// ribs telling through the flanks, three long rakes of old claws, sores,
/// the wound round the broken spear, and a pale belly veined and stretched.
fn body(a: &At) -> [f32; 3] {
    let (s, t) = (a.s(), a.t());
    let round = (2.0 * (s - 0.5)).abs();
    let soft = smoothstep(0.45, 0.85, round);
    let mut col = bald(a, soft, 1000);
    // Veins under the skin of the belly.
    let (vx, vy) = warp(a.nx, a.ny, 12.0, 1020);
    let vein = 1.0 - smoothstep(0.0, 0.028, (fbm(vx, vy, 7, 2, 1021) - 0.5).abs());
    col = mix(col, [0.27, 0.2, 0.21], 0.5 * vein * soft);
    let mut k = 1.12 - 0.5 * smoothstep(0.5, 1.0, round);
    // Ribs.
    let ribs = ((t + 0.05 * round) * 13.0 * TAU).sin();
    k *= 1.0 + 0.17 * ribs * bump(round, 0.42, 0.28) * bump(t, 0.5, 0.24);
    // The shadow behind the shoulder and in front of the ham.
    k *= 1.0 - 0.35 * bump(round, 0.55, 0.3) * (bump(t, 0.36, 0.06) + bump(t, 0.6, 0.06));
    col = scarred(
        col,
        a,
        &[
            ((52.0, 24.0), (66.0, 34.0)),
            ((51.0, 28.0), (65.0, 38.0)),
            ((52.0, 32.5), (62.0, 41.0)),
            ((16.0, 14.0), (29.0, 20.0)),
            ((24.0, 48.0), (33.0, 53.0)),
        ],
    );
    // Sores, wet in the middle and scabbed round.
    for (u, v, r, seed) in [
        (60.0, 16.0, 3.6, 1030),
        (22.0, 33.0, 3.8, 1031),
        (57.0, 50.0, 3.2, 1032),
    ] {
        let off = (a.u - u).hypot(a.v - v) / r + 1.9 * (fbm(a.nx, a.ny, 24, 3, seed) - 0.5);
        col = mix(col, SORE, 0.9 * (1.0 - smoothstep(0.55, 0.85, off)));
        k *= 1.0 - 0.35 * bump(off, 0.95, 0.25);
        k *= 1.0 + 0.2 * bump(off, 0.25, 0.25);
    }
    col = scale(col, k);
    // The fur: thick over the hump, a narrowing ridge down the back.
    let hump = 1.0 - smoothstep(0.22, 0.6, t);
    let ragged = fbm(a.nx, a.ny, 9, 3, 1040) - 0.5;
    let cover = 0.95 - round * (2.5 - 0.95 * hump) + 1.1 * ragged;
    col = coated(col, a, cover, 1050);
    // Blood down her left side from the spear, old and dark.
    let run = (1.0 - smoothstep(0.0, 2.2 + 0.05 * (28.0 - a.u).max(0.0), (a.v - 41.5).abs()))
        * smoothstep(8.0, 16.0, a.u)
        * (1.0 - smoothstep(27.5, 30.0, a.u));
    col = mix(col, SORE, 0.35 * run);
    scale(blood(col, a, 0.8 * run, 1060), 1.0 - 0.45 * run)
}

/// The head, round it (its top in the middle) from the nose to the nape:
/// black fur between the ears, a bald, scarred muzzle, the gums swollen
/// over the roots of the teeth, and old blood round her mouth.
fn head(a: &At) -> [f32; 3] {
    let (s, t) = (a.s(), a.t());
    let round = (2.0 * (s - 0.5)).abs();
    let mut col = bald(a, 0.25 + 0.4 * smoothstep(0.4, 0.9, round), 1100);
    let mut k = 1.15 - 0.4 * smoothstep(0.45, 0.95, round);
    // Deep wrinkles over the muzzle, as of a snarl held for years.
    let snarl = ((t + 0.1 * round) * 24.0 * TAU / 2.0).sin();
    k *= 1.0 - 0.24 * snarl.max(0.0) * bump(t, 0.3, 0.15) * (1.0 - smoothstep(0.35, 0.6, round));
    // Whisker roots.
    let rows = bump((round * 13.0).fract(), 0.5, 0.32) * bump((t * 26.0).fract(), 0.5, 0.36);
    k *= 1.0 - 0.7 * rows * bump(round, 0.46, 0.14) * bump(t, 0.2, 0.09);
    // The brow's shadow, the socket and a wet red rim to it.
    let eye = ((round - 0.34) * 1.25).hypot(t - 0.52);
    k *= 1.0 - 0.7 * (1.0 - smoothstep(0.05, 0.14, eye));
    k += 0.25 * bump(t, 0.63, 0.05) * bump(round, 0.32, 0.16);
    col = mix(col, SORE, 0.7 * bump(eye, 0.062, 0.03));
    col = scarred(
        col,
        a,
        &[
            ((31.0, 8.0), (40.0, 19.0)),
            ((19.0, 12.0), (26.0, 16.5)),
            ((13.0, 24.0), (20.0, 32.0)),
        ],
    );
    // The mouth along the underside, red and black.
    let mouth = smoothstep(0.66, 0.74, round) * (1.0 - smoothstep(0.6, 0.74, t));
    let gums = mix([0.34, 0.115, 0.1], HOLLOW, smoothstep(0.78, 0.94, round));
    col = mix(col, gums, 0.92 * mouth);
    // The nose, cleft down the middle.
    let nose = 1.0 - smoothstep(0.07, 0.11, t);
    let mut snout = scale(flesh(a, [0.36, 0.25, 0.23], 1130), 0.95);
    snout = scale(snout, 1.0 - 0.6 * bump(round, 0.0, 0.08));
    snout = mix(
        snout,
        HOLLOW,
        0.9 * bump(round, 0.4, 0.13) * bump(t, 0.05, 0.04),
    );
    col = mix(col, snout, nose);
    col = scale(col, mix([k; 3], [0.95; 3], nose)[0]);
    let cover = smoothstep(0.42, 0.75, t) * (1.35 - 1.7 * round)
        + 0.9 * (fbm(a.nx, a.ny, 11, 3, 1140) - 0.5);
    col = coated(col, a, cover, 1150);
    let gore = bump(round, 0.62, 0.16) * (1.0 - smoothstep(0.35, 0.6, t));
    blood(col, a, 0.95 * gore, 1160)
}

/// A ham or a shoulder from its top: the fur of her back giving out over
/// bald muscle, dark on the inside.
fn thigh(a: &At) -> [f32; 3] {
    let inside = (2.0 * (a.s() - 0.5)).abs();
    let mut col = bald(a, 0.1, 1200);
    col = scarred(
        col,
        a,
        &[((9.0, 11.0), (17.0, 16.0)), ((10.0, 14.5), (16.0, 19.0))],
    );
    let k =
        (1.14 - 0.55 * smoothstep(0.35, 1.0, inside)) * (1.06 - 0.3 * smoothstep(0.6, 1.0, a.t()));
    let cover = 0.72 - 1.5 * a.t() - 0.25 * inside + 1.1 * (fbm(a.nx, a.ny, 11, 3, 1210) - 0.5);
    coated(scale(col, k), a, cover, 1220)
}

/// A shin or a forearm from its top to the paw: bald, corded, scabbed at
/// the joint and black with filth towards the foot.
fn shin(a: &At) -> [f32; 3] {
    let (s, t) = (a.s(), a.t());
    let inside = (2.0 * (s - 0.5)).abs();
    let mut col = bald(a, 0.2, 1300);
    col = mix(col, scale(UMBER, 0.7), 0.55 * smoothstep(0.55, 1.0, t));
    let cord = 0.5 + 0.5 * (inside * 3.5 * TAU / 2.0).cos();
    let k = (0.86 + 0.32 * cord * bump(t, 0.6, 0.45)) * (1.08 - 0.5 * smoothstep(0.4, 1.0, inside));
    col = scale(col, k);
    let scab = blob(a.u - 0.5 * a.w, a.v - 5.0, 5.0, 3.5);
    mix(
        col,
        scale(SORE, 0.75),
        0.8 * scab * smoothstep(0.4, 0.6, fbm(a.nx, a.ny, 20, 3, 1310)),
    )
}

/// A paw round it (its top in the middle) from the toes back to the heel.
fn paw(a: &At) -> [f32; 3] {
    let under = (2.0 * (a.s() - 0.5)).abs();
    let col = mix(
        bald(a, 0.3, 1400),
        scale(UMBER, 0.65),
        smoothstep(0.4, 0.8, under),
    );
    let bones = ((a.s() - 0.5) * 12.0 * TAU).cos().max(0.0) * (1.0 - a.t());
    scale(col, 0.78 + 0.34 * bones)
}

/// A toe from its root to the point of a thick, split claw.
fn toe(a: &At) -> [f32; 3] {
    let (s, t) = (a.s(), a.t());
    let horn = mix([0.36, 0.3, 0.2], HOLLOW, smoothstep(0.75, 1.0, s));
    let ridges = 0.85 + 0.25 * noise2(a.nx, a.ny, 16, 128, 1510);
    let col = mix(
        bald(a, 0.3, 1500),
        scale(horn, ridges),
        smoothstep(0.5, 0.56, s),
    );
    let knuckle = 1.0 - 0.4 * bump(s, 0.5, 0.06);
    scale(col, knuckle * (0.65 + 0.45 * (1.0 - t)))
}

/// An incisor from the gum to its edge: brown at the root, a deep dirty
/// yellow, cracked down its length and worn paler at the edge.
fn tooth(a: &At) -> [f32; 3] {
    let (s, t) = (a.s(), a.t());
    let stain = 0.3 + 0.45 * (1.0 - s) + 0.3 * (noise(a.nx, a.ny, 40, 1600) - 0.5);
    let mut col = mix(mix(ENAMEL, [0.68, 0.5, 0.2], 0.45), BARK, stain);
    let crack = noise2(a.nx, a.ny, 8, 90, 1610);
    col = mix(
        col,
        UMBER,
        0.6 * (1.0 - smoothstep(0.02, 0.07, (crack - 0.5).abs())) * smoothstep(0.1, 0.4, s),
    );
    col = mix(col, scale(ENAMEL, 0.95), 0.5 * smoothstep(0.82, 1.0, s));
    col = mix(
        [0.34, 0.115, 0.1],
        col,
        smoothstep(0.05, 0.15, s + 0.06 * noise(a.nx, a.ny, 64, 1620)),
    );
    scale(col, 0.78 + 0.32 * bump(t, 0.35, 0.45))
}

/// An eye from its foot to its top: a wet black bead, red at its rim, with
/// a dull catch of light.
fn eye(a: &At) -> [f32; 3] {
    let (s, t) = (a.s(), a.t());
    let col = mix(
        [0.3, 0.08, 0.05],
        [0.07, 0.05, 0.045],
        smoothstep(0.0, 0.4, s),
    );
    let gleam = 1.0 - smoothstep(0.03, 0.13, (s - 0.66).hypot(0.6 * (t - 0.3)));
    mix(col, [0.66, 0.5, 0.4], 0.85 * gleam)
}

/// A dug from its root to its end: stretched skin, chapped and dark at the
/// tip.
fn dug(a: &At) -> [f32; 3] {
    let col = mix(
        bald(a, 1.0, 1650),
        [0.36, 0.19, 0.17],
        smoothstep(0.45, 0.8, a.s()),
    );
    scale(col, 0.72 + 0.3 * (1.0 - a.t()))
}

/// A spike of matted fur from its root to its tip.
fn bristle(a: &At) -> [f32; 3] {
    let strands = noise2(a.nx, a.ny, 10, 150, 1680);
    let k = (0.7 + 0.75 * a.s()) * (0.62 + 0.76 * strands);
    scale(mix(COAT, BARK, 0.35 * a.s()), k)
}

/// The tail from its root to its tip: scaly rings, dark in their creases,
/// sore in places.
fn tail(a: &At) -> [f32; 3] {
    let (s, t) = (a.s(), a.t());
    let mut col = bald(a, 0.4, 1700);
    col = mix(
        col,
        scale(UMBER, 0.8),
        0.4 * (1.0 - smoothstep(0.1, 0.6, t)),
    );
    col = mix(col, UMBER, 0.4 * smoothstep(0.65, 1.0, s));
    let rings = 0.5 + 0.5 * ((a.u + 0.7 * noise(a.nx, a.ny, 28, 1710)) * TAU / 1.9).sin();
    let k = (0.62 + 0.5 * rings) * (0.72 + 0.45 * bump(t, 0.35, 0.6));
    let bitten = smoothstep(0.62, 0.72, fbm(a.nx, a.ny, 9, 3, 1720));
    mix(scale(col, k), SORE, 0.75 * bitten)
}

/// An ear from its root to its rim: its inside raw and veined, dark at the
/// root, its back bald and scabbed, the rim torn and black.
fn ear(a: &At) -> [f32; 3] {
    let (s, t) = (a.s(), a.t());
    let (vx, vy) = warp(a.nx, a.ny, 8.0, 1800);
    let vein = 1.0 - smoothstep(0.01, 0.045, (fbm(vx, vy, 9, 2, 1801) - 0.5).abs());
    let mut inner = mix(flesh(a, [0.47, 0.3, 0.26], 1810), SORE, 0.6 * vein);
    inner = scale(inner, 0.35 + 0.75 * smoothstep(0.08, 0.6, s));
    let back = scale(bald(a, 0.0, 1820), 0.8);
    let col = mix(inner, back, smoothstep(0.46, 0.56, t));
    scale(col, 1.0 - 0.5 * smoothstep(0.84, 0.97, s))
}

/// The lower jaw from its hinge to the chin: a wet tongue between black
/// gums above, a slobbered, bloody chin below.
fn jaw(a: &At) -> [f32; 3] {
    let (s, t) = (a.s(), a.t());
    let tongue = mix(
        scale(HOLLOW, 1.3),
        [0.42, 0.18, 0.16],
        smoothstep(0.2, 0.65, s) * (1.0 - smoothstep(0.12, 0.3, t)),
    );
    let chin = blood(scale(bald(a, 0.6, 1900), 0.85), a, 0.8 * s, 1910);
    mix(tongue, chin, smoothstep(0.36, 0.46, t))
}

/// The broken spear's haft from the wound to the splintered end: weathered
/// ash wood, soaked dark where it goes in.
fn haft(a: &At) -> [f32; 3] {
    let grain = noise2(a.nx, a.ny, 6, 110, 1950);
    let col = mix(BARK, OCHRE, 0.25 + 0.4 * a.s());
    let col = scale(col, 0.65 + 0.6 * grain);
    mix(SORE, col, smoothstep(0.1, 0.35, a.s()))
}

/// One of her young from its rump to its nose: thin, mouse-grey fur over
/// pink, an eye not long open, a raw pink nose.
fn pup(a: &At) -> [f32; 3] {
    let (s, t) = (a.s(), a.t());
    let skin = flesh(a, [0.5, 0.35, 0.3], 1970);
    let hairs = noise2(a.nx, a.ny, 22, 90, 1971);
    let coat = scale([0.33, 0.28, 0.225], 0.6 + 0.8 * hairs);
    let mut col = mix(
        coat,
        skin,
        smoothstep(0.5, 0.75, t + 0.3 * (hairs - 0.5)).max(smoothstep(0.84, 0.92, s)),
    );
    let eye = blob(s - 0.74, t - 0.36, 0.035, 0.1);
    col = mix(col, HOLLOW, 0.95 * eye);
    scale(col, 1.12 - 0.5 * smoothstep(0.4, 1.0, t))
}

/// The broodmother's skin.
pub fn broodmother_skin() -> Image {
    patched(&[
        Patch::new(BODY, true, body),
        Patch::new(HEAD, true, head),
        Patch::new(JAW, false, jaw),
        Patch::new(EAR, false, ear),
        Patch::new(TAIL, false, tail),
        Patch::new(THIGH, true, thigh),
        Patch::new(SHIN, true, shin),
        Patch::new(PAW, true, paw),
        Patch::new(TOE, false, toe),
        Patch::new(TOOTH, false, tooth),
        Patch::new(EYE, false, eye),
        Patch::new(DUG, false, dug),
        Patch::new(BRISTLE, false, bristle),
        Patch::new(HAFT, false, haft),
        Patch::new(PUP, false, pup),
        Patch::new(PUP_EAR, false, |a| {
            scale(flesh(a, [0.5, 0.33, 0.29], 1980), 0.6 + 0.5 * a.s())
        }),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn she_is_paler_than_her_coat_and_no_patch_overlaps_another() {
        let patches = [
            BODY, HEAD, JAW, EAR, TAIL, THIGH, SHIN, PAW, TOE, TOOTH, EYE, DUG, BRISTLE, HAFT, PUP,
            PUP_EAR,
        ];
        for (i, a) in patches.iter().enumerate() {
            assert!(a.x0 >= 0.0 && a.y0 >= 0.0 && a.x1 <= S && a.y1 <= S);
            for b in &patches[..i] {
                let apart = a.x0 >= b.x1 + 1.0
                    || b.x0 >= a.x1 + 1.0
                    || a.y0 >= b.y1 + 1.0
                    || b.y0 >= a.y1 + 1.0;
                assert!(apart, "{a:?} over {b:?}");
            }
        }
        // Bald on the flank, black along the hump.
        let img = broodmother_skin();
        let light = |s: f32, t: f32| {
            let mut sum = 0.0;
            for dx in -6..=6 {
                for dy in -6..=6 {
                    let x = (BODY.x0 + s * BODY.width()) / UNIT + dx as f32;
                    let y = (BODY.y0 + t * BODY.height()) / UNIT + dy as f32;
                    let p = img.get(x as u32, y as u32);
                    sum += p[..3].iter().map(|&c| f32::from(c)).sum::<f32>();
                }
            }
            sum
        };
        assert!(light(0.72, 0.55) > 1.4 * light(0.5, 0.2));
    }
}
