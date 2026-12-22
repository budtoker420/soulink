//! The rat's skin: one picture, cut into patches that the model lays over
//! its parts. As for the other creatures, each patch's rectangle is a
//! constant here, shared with the model.
//!
//! Coarse, greasy fur, grey-brown and darker down the spine, paler and
//! yellower on the belly, clumped with damp and parted over scabs; bare
//! skin a dirty, dulled pink on the ears, nose, paws and ringed tail.

use super::{
    skeleton::{ENAMEL, HOLLOW, Vec2f, bump, patchwork, pores, rust},
    *,
};

/// The trunk, wrapped all the way round it, the spine down the middle and
/// the seam along the belly: the neck at the top, the rump at the foot.
pub const BODY: Rect = Rect::new(2.0, 2.0, 78.0, 66.0);
/// The head, wrapped round it the same way: the nose at the top, the nape
/// at the foot.
pub const HEAD: Rect = Rect::new(2.0, 70.0, 66.0, 126.0);
/// A haunch or an upper foreleg, wrapped round it, its outside in the
/// middle.
pub const THIGH: Rect = Rect::new(82.0, 2.0, 106.0, 38.0);
/// A shin or a forearm, wrapped round it, fur thinning to bare skin.
pub const SHIN: Rect = Rect::new(82.0, 42.0, 106.0, 66.0);
/// A bare paw, wrapped round it, its top in the middle, toes at the top.
pub const PAW: Rect = Rect::new(110.0, 2.0, 126.0, 22.0);
/// A toe laid along it, ending in its claw.
pub const TOE: Rect = Rect::new(110.0, 26.0, 126.0, 34.0);
/// A tooth, laid along it from the gum.
pub const TOOTH: Rect = Rect::new(110.0, 38.0, 126.0, 46.0);
/// An eye, laid along it from its foot to its top.
pub const EYE: Rect = Rect::new(110.0, 50.0, 126.0, 66.0);
/// The tail, laid along it from its root.
pub const TAIL: Rect = Rect::new(70.0, 70.0, 126.0, 80.0);
/// An ear laid along it from its root: its inside, facing forward, in the
/// upper half, its furred back in the lower.
pub const EAR: Rect = Rect::new(70.0, 84.0, 94.0, 104.0);
/// The lower jaw laid along it from its hinge: the wet inside above, the
/// chin's fur below.
pub const JAW: Rect = Rect::new(98.0, 84.0, 126.0, 104.0);
/// The elite's rusted iron collar, wrapped round it.
pub const IRON: Rect = Rect::new(70.0, 108.0, 96.0, 126.0);
/// One of its spikes, laid along it from its root.
pub const SPIKE: Rect = Rect::new(100.0, 108.0, 126.0, 126.0);

/// Fur down the spine, on the flanks and under the belly.
const DARK: [f32; 3] = [0.17, 0.14, 0.11];
const FLANK: [f32; 3] = [0.35, 0.29, 0.22];
const PALE: [f32; 3] = [0.49, 0.43, 0.33];
/// Bare skin: a dirty pink, dulled well down.
const BARE: [f32; 3] = [0.44, 0.325, 0.275];
/// A scab, and what is under it.
const SCAB: [f32; 3] = [0.19, 0.08, 0.06];

/// Coarse fur at (`x`, `y`), its hairs lying down the picture: `pale` runs
/// from the dark of the spine (0) through the flanks to the belly (1).
fn fur(x: f32, y: f32, pale: f32, seed: u32) -> [f32; 3] {
    let (wx, wy) = warp(x, y, 9.0, seed);
    let drift = pale + 0.35 * (fbm(wx, wy, 6, 3, seed + 1) - 0.5);
    let mut col = mix(DARK, FLANK, smoothstep(0.0, 0.45, drift));
    col = mix(col, PALE, smoothstep(0.55, 1.0, drift));
    // Rust-brown in places, and grease and dirt matting it in others.
    col = mix(
        col,
        BARK,
        0.4 * smoothstep(0.5, 0.75, fbm(wx, wy, 5, 2, seed + 2)),
    );
    let matted = smoothstep(0.52, 0.72, fbm(wx, wy, 10, 3, seed + 3));
    col = mix(col, scale(UMBER, 0.6), 0.55 * matted);
    // Hairs: long thin streaks in two sizes, and tufts lit at their tips
    // with a shadow under each.
    let hairs = 0.6 * fbm2(wx, y, 64, 9, 2, seed + 4) + 0.4 * noise2(x, y, 128, 16, seed + 5);
    let tufts = fbm2(wx, wy, 22, 11, 2, seed + 6);
    let k = 0.36 + 1.25 * hairs * (0.75 + 0.25 * matted) + 0.8 * (tufts - 0.5);
    scale(col, k.max(0.25))
}

/// Bare skin at (`x`, `y`): dirty pink, mottled, creased and grimy.
fn bare(x: f32, y: f32, seed: u32) -> [f32; 3] {
    let (wx, wy) = warp(x, y, 8.0, seed);
    let mut col = mix(
        BARE,
        [0.37, 0.3, 0.27],
        smoothstep(0.4, 0.7, fbm(wx, wy, 8, 3, seed + 1)),
    );
    col = mix(
        col,
        UMBER,
        0.6 * smoothstep(0.5, 0.78, fbm(wx, wy, 12, 3, seed + 2)),
    );
    let k = (0.88 + 0.3 * (fbm(x, y, 40, 2, seed + 3) - 0.5)) * pores(x, y, seed + 4, 0.25);
    scale(col, k)
}

/// The trunk, round it (s, the spine in the middle, the belly at both
/// edges) from the neck (t = 0) to the rump: dark along the spine, paler
/// below, the ribs just telling through the flank, a scarred patch on one
/// haunch where the fur has gone and a bite on the other shoulder.
fn body(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let round = (2.0 * (s - 0.5)).abs();
    let mut col = fur(x, y, 1.15 * round * round, 1000);
    // Lit along the top, dark underneath.
    let mut k = 1.12 - 0.5 * smoothstep(0.45, 1.0, round);
    k *= 1.0 - 0.25 * bump(round, 0.0, 0.08);
    let ribs = ((t + 0.08 * round) * 22.0 * TAU / 2.0).sin();
    let flank = bump(round, 0.5, 0.25) * bump(t, 0.45, 0.22);
    k *= 1.0 + 0.16 * ribs * flank;
    // Behind the shoulder and ahead of the haunch, in shadow.
    k *= 1.0 - 0.3 * bump(round, 0.6, 0.3) * (bump(t, 0.34, 0.07) + bump(t, 0.62, 0.07));
    // Mange: the fur gone, sore skin and scabs in its place.
    for (at, down, size, seed) in [(0.69, 0.76, 0.085, 1020), (0.3, 0.3, 0.06, 1030)] {
        let off = Vec2f::new((s - at) * 0.8, t - down).length() / size;
        let ragged = off + 0.7 * (fbm(x, y, 16, 3, seed) - 0.5);
        let gone = 1.0 - smoothstep(0.7, 1.0, ragged);
        let sore = mix(
            scale(bare(x, y, seed + 1), 0.8),
            SCAB,
            0.85 * smoothstep(0.45, 0.65, fbm(x, y, 20, 3, seed + 6)),
        );
        col = mix(col, sore, gone);
        k *= 1.0 - 0.3 * bump(ragged, 1.0, 0.25);
    }
    scale(col, k)
}

/// The head, round it (s, its top in the middle) from the nose (t = 0) to
/// the nape: a bare pink nose split by a groove, a pale muzzle dotted with
/// whisker roots, dark round the eyes and between the ears, the mouth's
/// line along its underside with old blood on the lips.
fn head(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let round = (2.0 * (s - 0.5)).abs();
    let muzzle = 1.0 - smoothstep(0.2, 0.5, t);
    let mut col = fur(x, y, 0.15 + 0.8 * round * round + 0.35 * muzzle, 1100);
    let mut k = 1.1 - 0.35 * smoothstep(0.5, 1.0, round);
    // Whisker roots in rows along the lip.
    let rows = bump((round * 14.0).fract(), 0.5, 0.3) * bump((t * 34.0).fract(), 0.5, 0.35);
    let lip = bump(round, 0.55, 0.18) * bump(t, 0.24, 0.1);
    k *= 1.0 - 0.7 * rows * lip;
    // The brow's shadow and the dark round each eye.
    let eye = Vec2f::new((round - 0.42) * 0.9, t - 0.5).length();
    k *= 1.0 - 0.65 * (1.0 - smoothstep(0.05, 0.13, eye));
    // The mouth: dark and wet underneath, blood dried along its edge.
    let mouth = smoothstep(0.72, 0.8, round) * (1.0 - smoothstep(0.5, 0.62, t));
    let gums = mix(
        [0.24, 0.085, 0.075],
        scale(HOLLOW, 1.2),
        smoothstep(0.8, 0.95, round),
    );
    col = mix(col, gums, 0.9 * mouth);
    let blood = bump(round, 0.68, 0.12) * (1.0 - smoothstep(0.3, 0.55, t));
    col = mix(
        col,
        SCAB,
        0.75 * blood * smoothstep(0.35, 0.6, fbm(x, y, 14, 3, 1120)),
    );
    // The nose.
    let nose = 1.0 - smoothstep(0.075, 0.105, t);
    let wet = scale(bare(x, y, 1130), 1.0 - 0.6 * bump(round, 0.0, 0.1));
    let nostril = bump(round, 0.4, 0.14) * bump(t, 0.05, 0.035);
    col = mix(col, mix(wet, HOLLOW, 0.9 * nostril), nose);
    scale(col, mix([k; 3], [0.95; 3], nose)[0])
}

/// A haunch or an upper foreleg, round it (s, its outside in the middle)
/// from the hip (t = 0): the flank's fur, dark on the inside, lit where the
/// muscle rounds out.
fn thigh(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let inside = (2.0 * (s - 0.5)).abs();
    let k = (1.08 - 0.5 * smoothstep(0.4, 1.0, inside)) * (1.05 - 0.3 * smoothstep(0.5, 1.0, t));
    scale(fur(x, y, 0.42 + 0.2 * t, 1200), k)
}

/// A shin or a forearm from its top (t = 0) to the paw: short fur thinning
/// out to bare, dirty skin over the tendons.
fn shin(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let inside = (2.0 * (s - 0.5)).abs();
    let gone = smoothstep(0.5, 0.85, t + 0.3 * (fbm2(x, y, 24, 6, 2, 1310) - 0.5));
    let col = mix(fur(x, y, 0.4, 1300), bare(x, y, 1320), gone);
    let tendon = 1.0 + 0.18 * bump(s, 0.5, 0.1) * gone;
    scale(col, tendon * (1.0 - 0.45 * smoothstep(0.4, 1.0, inside)))
}

/// A paw round it (s, its top in the middle) from the toes (t = 0) back to
/// the heel: bare and wrinkled, the sole black with dirt.
fn paw(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let under = (2.0 * (s - 0.5)).abs();
    let col = mix(
        bare(x, y, 1400),
        scale(UMBER, 0.7),
        smoothstep(0.45, 0.8, under),
    );
    let bones = ((s - 0.5) * 12.0 * TAU).cos().max(0.0) * (1.0 - t);
    scale(
        col,
        0.85 + 0.25 * bones - 0.1 * (t * 9.0 * TAU).sin().max(0.0),
    )
}

/// A toe from its root (s = 0) to the point of its claw.
fn toe(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let claw = mix([0.3, 0.24, 0.16], HOLLOW, smoothstep(0.75, 1.0, s));
    let col = mix(bare(x, y, 1500), claw, smoothstep(0.52, 0.58, s));
    let knuckle = 1.0 - 0.35 * bump(s, 0.5, 0.06);
    scale(col, knuckle * (0.65 + 0.4 * (1.0 - t)))
}

/// A tooth from the gum (s = 0) to its edge: long, stained orange-brown at
/// the root, chipped and yellow at the end.
fn tooth(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let stain = 0.25 + 0.5 * (1.0 - s) + 0.25 * noise(x, y, 32, 1600);
    let mut col = mix(ENAMEL, mix(OCHRE, BARK, 0.5), stain);
    col = mix([0.27, 0.1, 0.085], col, smoothstep(0.08, 0.16, s));
    scale(col, 0.75 + 0.3 * bump(t, 0.4, 0.4))
}

/// An eye from its foot (s = 0) to its top: a black bead with a dull red
/// gleam, and a catch of light high on its front.
fn eye(s: f32, t: f32, _x: f32, _y: f32) -> [f32; 3] {
    let col = mix([0.1, 0.045, 0.035], [0.055, 0.045, 0.04], s);
    let gleam = 1.0 - smoothstep(0.03, 0.12, Vec2f::new(s - 0.68, 0.6 * (t - 0.3)).length());
    mix(col, [0.6, 0.5, 0.42], 0.8 * gleam)
}

/// The tail from its root (s = 0) to its tip: scaly rings of dirty pink
/// skin, dark in their creases, greyer above and furred at the root.
fn tail(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let mut col = bare(x, y, 1700);
    col = mix(
        col,
        scale(UMBER, 0.85),
        0.45 * (1.0 - smoothstep(0.1, 0.6, t)),
    );
    col = mix(col, UMBER, 0.45 * smoothstep(0.6, 1.0, s));
    let rings = 0.5 + 0.5 * ((x + 0.5 * noise(x, y, 32, 1710)) * TAU / 1.75).sin();
    let k = (0.68 + 0.42 * rings) * (0.72 + 0.4 * bump(t, 0.35, 0.6));
    let furred = 1.0 - smoothstep(0.05, 0.13, s + 0.05 * noise(x, y, 64, 1720));
    mix(scale(col, k), fur(x, y, 0.35, 1730), furred)
}

/// An ear from its root (s = 0) to its rim: its inside thin, veined skin
/// with the hollow at the root in shadow, its back short dark fur, a
/// ragged dark rim.
fn ear(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let (vx, vy) = warp(x, y, 8.0, 1800);
    let vein = 1.0 - smoothstep(0.01, 0.04, (fbm(vx, vy, 8, 2, 1801) - 0.5).abs());
    let mut inner = mix(bare(x, y, 1810), [0.36, 0.16, 0.14], 0.4 * vein);
    inner = scale(inner, 0.45 + 0.6 * smoothstep(0.1, 0.55, s));
    let back = fur(x, y, 0.25, 1820);
    let col = mix(inner, back, smoothstep(0.46, 0.56, t));
    scale(col, 1.0 - 0.4 * smoothstep(0.86, 0.98, s))
}

/// The lower jaw from its hinge (s = 0) to the chin: the wet tongue and
/// gums above, pale stained fur below.
fn jaw(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let tongue = mix(
        scale(HOLLOW, 1.3),
        [0.4, 0.17, 0.15],
        smoothstep(0.25, 0.7, s),
    );
    let mut chin = fur(x, y, 0.85, 1900);
    chin = mix(
        chin,
        SCAB,
        0.6 * smoothstep(0.45, 0.7, fbm(x, y, 14, 3, 1910)) * s,
    );
    mix(tongue, scale(chin, 0.8), smoothstep(0.38, 0.5, t))
}

/// An iron spike from its root (s = 0) to its point: rusty, its edge worn
/// bright, old blood on the end.
fn spike(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let mut col = rust(s, 0.4 * t, x, y);
    col = mix(col, SLATE, 0.5 * smoothstep(0.3, 0.8, s));
    col = mix(col, SCAB, 0.5 * smoothstep(0.75, 1.0, s));
    scale(col, 0.75 + 0.5 * bump(t, 0.4, 0.3))
}

/// The rat's skin.
pub fn rat_skin() -> Image {
    patchwork(&[
        (BODY, &body),
        (HEAD, &head),
        (THIGH, &thigh),
        (SHIN, &shin),
        (PAW, &paw),
        (TOE, &toe),
        (TOOTH, &tooth),
        (EYE, &eye),
        (TAIL, &tail),
        (EAR, &ear),
        (JAW, &jaw),
        (IRON, &rust),
        (SPIKE, &spike),
    ])
}
