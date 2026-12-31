//! The ghoul's skin: one picture, cut into patches that the model lays over
//! its parts. As for the skeleton, each patch's rectangle is a constant
//! here, shared with the model, and so is the span of the model a patch
//! laid flat covers, so the face, ribs and wounds land where the model
//! puts them.
//!
//! Dead skin is pale grey-green, mottled, bruised and veined, stained, and
//! drawn tight over bone: ribs, collarbones, spine and knuckles show. Its
//! one accent is blood: dried and dull, round its mouth, down its chest and
//! on its claws.

use super::{
    skeleton::{ENAMEL, HOLLOW, Vec2f, bump, jagged, old_bone, patchwork, pores, rust},
    *,
};

// ---------------------------------------------------------------------------
// The patches.

/// The head from the front: brow, sunken eyes, the rotted nose, torn lips
/// and gums, the hanging jaw.
pub const FACE: Rect = Rect::new(2.0, 2.0, 46.0, 50.0);
/// The bald scalp and the back of the head, wrapped round behind the face.
pub const SCALP: Rect = Rect::new(48.0, 2.0, 88.0, 34.0);
/// The trunk, wrapped all the way round it, the seam down the spine.
pub const TORSO: Rect = Rect::new(2.0, 52.0, 66.0, 126.0);
/// An upper arm or the neck, wrapped round it, its outside in the middle:
/// one cord of muscle and a hollow beside it.
pub const ARM: Rect = Rect::new(90.0, 2.0, 108.0, 62.0);
/// A thigh, wrapped round it, its outside in the middle.
pub const THIGH: Rect = Rect::new(110.0, 2.0, 126.0, 30.0);
/// A shin, wrapped round it, its front in the middle.
pub const SHIN: Rect = Rect::new(110.0, 32.0, 126.0, 62.0);
/// A forearm, wrapped round it, its outside in the middle: two bones under
/// the skin, tendons at the wrist.
pub const FOREARM: Rect = Rect::new(92.0, 102.0, 118.0, 126.0);
/// A knob of spine standing out of the back, laid along it from its root.
pub const KNOB: Rect = Rect::new(120.0, 102.0, 126.0, 126.0);
/// The back of a hand, wrapped round it, palm round the edges.
pub const HAND: Rect = Rect::new(48.0, 36.0, 68.0, 50.0);
/// A finger or toe laid along it, ending in its claw.
pub const FINGER: Rect = Rect::new(70.0, 36.0, 88.0, 42.0);
/// The inside of the mouth, from the front.
pub const MOUTH: Rect = Rect::new(70.0, 44.0, 88.0, 50.0);
/// A fang, laid along it from the gum.
pub const TOOTH: Rect = Rect::new(70.0, 52.0, 88.0, 58.0);
/// The top of a foot, wrapped round it.
pub const FOOT: Rect = Rect::new(68.0, 64.0, 90.0, 84.0);
/// The rag at its hips: each strip of it takes its own slice, top to
/// hem.
pub const CLOTH: Rect = Rect::new(92.0, 64.0, 126.0, 100.0);
/// A horn or a spur of bone, laid along it from its root.
pub const HORN: Rect = Rect::new(68.0, 86.0, 90.0, 94.0);
/// The elite's rusted iron collar, wrapped round it.
pub const IRON: Rect = Rect::new(68.0, 96.0, 90.0, 126.0);

// ---------------------------------------------------------------------------
// Where things are on the model.

/// The face patch, laid flat over the head from the front: half its
/// width, its top and bottom.
pub const FACE_SPAN: [f32; 3] = [0.052, 0.68, 0.52];
/// The eye sockets: centre (x either side, y), half width, half height.
pub const EYE: [f32; 4] = [0.021, 0.619, 0.012, 0.009];
/// The hole left of the nose: half its width, and its middle's height.
pub const NOSE: [f32; 2] = [0.006, 0.604];
/// Where the upper gum is torn bare, and where the upper teeth end.
pub const GUM: f32 = 0.585;
pub const TEETH: f32 = 0.577;
/// The scalp is wrapped round an upright axis through the head: its foot,
/// its top and how far forward it stands (z).
pub const SCALP_AXIS: [f32; 3] = [0.571, 0.677, -0.24];
/// How far round the scalp patch reaches, in radians: all but the face.
pub const SCALP_SPREAD: f32 = 216.0 * std::f32::consts::PI / 180.0;
/// The trunk is wrapped round its own axis, which runs from the hips (0)
/// to the base of the neck (1); the patch spans this much of it, foot to
/// top.
pub const TORSO_SPAN: [f32; 2] = [-0.07, 1.05];
/// The mouth patch, laid flat from the front: half width, top, bottom.
pub const MOUTH_SPAN: [f32; 3] = [0.04, 0.59, 0.53];

// ---------------------------------------------------------------------------
// Shared painting.

/// Dried blood, dull and dark.
const BLOOD: [f32; 3] = [0.3, 0.075, 0.055];
/// Fresher blood, still red.
const GORE: [f32; 3] = [0.42, 0.1, 0.075];
/// Raw flesh inside a wound.
const RAW: [f32; 3] = [0.46, 0.2, 0.17];

/// Dead skin at (`x`, `y`): pale grey-green, sallow in places, bruised,
/// mouldy and stained, veined, with fine pores.
pub(super) fn dead_skin(x: f32, y: f32, seed: u32) -> [f32; 3] {
    let (wx, wy) = warp(x, y, 12.0, seed);
    let pale = [0.56, 0.58, 0.49];
    let sallow = [0.53, 0.52, 0.39];
    let livid = [0.43, 0.39, 0.42];
    let mould = [0.38, 0.43, 0.31];
    let mut col = mix(
        pale,
        sallow,
        smoothstep(0.4, 0.7, fbm(wx, wy, 4, 3, seed + 1)),
    );
    col = mix(
        col,
        livid,
        0.65 * smoothstep(0.55, 0.75, fbm(wx, wy, 8, 3, seed + 2)),
    );
    col = mix(
        col,
        mould,
        0.5 * smoothstep(0.52, 0.75, fbm(wx, wy, 6, 3, seed + 3)),
    );
    col = mix(
        col,
        [0.34, 0.27, 0.2],
        0.55 * smoothstep(0.62, 0.84, fbm(wx, wy, 12, 3, seed + 4)),
    );
    let (vx, vy) = warp(x, y, 18.0, seed + 5);
    let vein = 1.0 - smoothstep(0.006, 0.022, (fbm(vx, vy, 6, 2, seed + 6) - 0.5).abs());
    col = mix(col, [0.3, 0.33, 0.37], 0.45 * vein);
    let mut k = 0.92 + 0.22 * (fbm(x, y, 48, 2, seed + 7) - 0.5);
    k *= pores(x, y, seed + 8, 0.22);
    scale(col, k)
}

/// A ragged wound at `d` (0 its middle, 1 its edge, more outside): dark
/// clotted blood deep in it, raw flesh round the inside of its lip, a
/// swollen livid rim, all blended over `col`.
fn wound(col: [f32; 3], d: f32, x: f32, y: f32) -> [f32; 3] {
    let ragged = d + 0.25 * (noise(x, y, 64, 900) - 0.5);
    let rim = bump(ragged, 1.15, 0.3);
    let mut out = mix(col, scale([0.4, 0.3, 0.33], 0.9), 0.5 * rim);
    let inside = 1.0 - smoothstep(0.9, 1.0, ragged);
    let flesh = mix(scale(HOLLOW, 1.2), BLOOD, smoothstep(0.2, 0.6, ragged));
    let flesh = mix(flesh, RAW, smoothstep(0.6, 0.95, ragged) * 0.8);
    out = mix(out, flesh, inside);
    out
}

/// Dried blood that ran down from a wound or a mouth: streaks hanging
/// from `top` (in the same units as `along`, which grows downwards) at
/// `across`, `width` wide and up to `length` long.
fn trickle(across: f32, along: f32, top: f32, width: f32, length: f32, seed: u32) -> f32 {
    let lane = (across / width).floor();
    if rand(lane as i32 as u32, 3, seed) < 0.45 {
        return 0.0;
    }
    let f = (across / width).fract();
    let reach = length * (0.3 + 0.7 * rand(lane as i32 as u32, 1, seed));
    let below = along - top;
    let thin = 0.12 + 0.3 * rand(lane as i32 as u32, 2, seed) * (1.0 - below / reach.max(1e-4));
    let streak = 1.0 - smoothstep(thin * 0.7, thin, (f - 0.5).abs());
    streak
        * smoothstep(-0.01 * length, 0.02 * length, below)
        * (1.0 - smoothstep(reach * 0.8, reach, below))
}

// ---------------------------------------------------------------------------
// The painters.

/// The face: the skull under the skin. A heavy, furrowed brow; hollow
/// temples; deep sockets with lidless, filmy eyes staring out; the nose
/// rotted to a dark hole; sharp cheekbones over hollow cheeks; the upper
/// lip shrunk back off dark gums and a few broken teeth; blood round the
/// jaw.
fn face(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let [half, top, bottom] = FACE_SPAN;
    let mx = half * (1.0 - 2.0 * s);
    let my = top + (bottom - top) * t;
    let ax = mx.abs();
    let mut col = dead_skin(x, y, 500);
    let mut k = 0.8 + 0.25 * smoothstep(0.56, 0.66, my);
    // The brow: a lit ridge over the eyes, furrows above.
    let [ex, ey, ew, eh] = EYE;
    k *= 1.0 + 0.2 * bump(my, ey + eh + 0.006, 0.006) * (1.0 - smoothstep(0.035, 0.048, ax));
    let furrow =
        (my * TAU / 0.0055).sin() * bump(my, 0.648, 0.012) * (1.0 - smoothstep(0.02, 0.035, ax));
    k *= 1.0 - 0.12 * furrow.max(0.0);
    // Hollow temples, lit cheekbones, sunken cheeks below them.
    k *= 1.0 - 0.35 * smoothstep(0.036, 0.046, ax) * bump(my, 0.627, 0.016);
    k *= 1.0 + 0.2 * (1.0 - smoothstep(0.003, 0.012, Vec2f::new(ax - 0.038, my - 0.603).length()));
    k *= 1.0 - 0.4 * (1.0 - smoothstep(0.004, 0.016, Vec2f::new(ax - 0.029, my - 0.592).length()));
    // Sockets: deep and dark-rimmed, shadow gathering under the brow.
    let d = Vec2f::new((ax - ex) / ew, (my - ey) / eh).length();
    k *= 1.0 - 0.4 * bump(d, 1.1, 0.55);
    col = mix(col, [0.3, 0.22, 0.22], 0.15 * bump(d, 1.0, 0.4));
    let socket = 1.0 - smoothstep(0.85, 1.0, d);
    col = mix(
        scale(col, k),
        mix(scale(HOLLOW, 1.2), [0.14, 0.09, 0.07], 0.4),
        socket,
    );
    // A lidless eye in each: a filmy, yellowed ball with a pinprick of a
    // pupil, staring.
    let eye = Vec2f::new(ax - ex - 0.0008, my - ey + 0.001).length();
    let ball = 1.0 - smoothstep(0.0026, 0.0038, eye);
    let film = mix(
        [0.42, 0.39, 0.28],
        [0.26, 0.21, 0.14],
        smoothstep(0.0, 0.0042, eye),
    );
    col = mix(col, film, ball * 0.85);
    col = mix(
        col,
        [0.12, 0.09, 0.05],
        1.0 - smoothstep(0.0005, 0.0009, eye),
    );
    // The nose rotted away to a dark hole, pointed at the top.
    let [nw, ny] = NOSE;
    let f = ((my - (ny - 0.006)) / 0.012).clamp(0.0, 1.0);
    let width = nw * (1.0 - f * f).max(0.0).sqrt();
    let in_nose = (1.0 - smoothstep(0.75, 1.0, ax / width.max(1e-4)))
        * smoothstep(ny - 0.0065, ny - 0.005, my)
        * (1.0 - smoothstep(ny + 0.005, ny + 0.006, my));
    col = scale(
        col,
        1.0 - 0.3 * bump(ax, 0.0, 0.012) * bump(my, ny, 0.01) * (1.0 - in_nose),
    );
    col = mix(col, HOLLOW, in_nose);
    // The upper lip shrunk back: dark gums, a few broken teeth between
    // the fangs, gaps between them.
    if my < GUM + 0.004 && my > TEETH - 0.002 && ax < 0.024 {
        let gum = smoothstep(TEETH + 0.002, TEETH + 0.004, my);
        let gums = mix([0.28, 0.1, 0.085], BLOOD, noise(x, y, 64, 501));
        let lane = (mx / 0.0042).floor();
        let present = rand(lane as i32 as u32, 7, 505) > 0.3;
        let worn = 0.4 * rand(lane as i32 as u32, 8, 505);
        let tooth = (1.0 - smoothstep(0.3, 0.45, ((mx / 0.0042).fract() - 0.5).abs()))
            * smoothstep(TEETH - 0.002 + worn * 0.006, TEETH + worn * 0.006, my)
            * if present { 1.0 } else { 0.0 };
        let enamel = mix(
            mix(ENAMEL, BARK, 0.5),
            UMBER,
            0.3 * rand(lane as i32 as u32, 9, 505),
        );
        let teeth = mix(scale(HOLLOW, 1.2), enamel, tooth);
        let mouth = mix(teeth, gums, gum);
        let lip = smoothstep(GUM + 0.004, GUM, my) * (1.0 - smoothstep(0.02, 0.024, ax));
        col = mix(col, mouth, lip);
    }
    // Below the teeth: the jaw, smeared with blood dribbling down the chin.
    if my < TEETH {
        let smear = smoothstep(0.55, 0.75, fbm(x, y, 12, 3, 502)) * 0.6
            + trickle(mx, TEETH - my, 0.0, 0.006, 0.05, 503);
        col = mix(
            col,
            BLOOD,
            0.7 * smear.min(1.0) * (1.0 - smoothstep(0.03, 0.045, ax)),
        );
        k = 0.75 + 0.2 * smoothstep(0.52, 0.56, my);
        col = scale(col, k);
        // The lower gums along the top of the jaw in front.
        let lower = bump(my, 0.545, 0.004) * (1.0 - smoothstep(0.014, 0.02, ax));
        col = mix(col, [0.28, 0.1, 0.085], lower);
    }
    // A scar across the scalp.
    let scar =
        jagged(my - 0.666 - 0.3 * mx, mx, 0.0009, 504) * (1.0 - smoothstep(0.02, 0.03, ax + 0.01));
    col = mix(col, [0.45, 0.28, 0.27], 0.7 * scar);
    col
}

/// The bald scalp and the back of the head: stretched blotchy skin with
/// veins standing out, scabs, the ears' roots, the neck's shadow below.
fn scalp(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let [foot, top, _] = SCALP_AXIS;
    let my = foot + (top - foot) * (1.0 - t);
    let a = ((s - 0.5) * SCALP_SPREAD).abs();
    let mut col = dead_skin(x, y, 510);
    let mut k = 0.75 + 0.35 * smoothstep(0.585, 0.665, my);
    // Veins over the skull, standing out.
    let (vx, vy) = warp(x, y, 10.0, 511);
    let vein = 1.0 - smoothstep(0.01, 0.03, (fbm(vx, vy, 4, 2, 512) - 0.5).abs());
    col = mix(col, [0.32, 0.36, 0.38], 0.5 * vein);
    k *= 1.0 + 0.1 * vein;
    // Scabs.
    let scab = smoothstep(0.7, 0.8, fbm(x, y, 16, 3, 513));
    col = mix(col, BLOOD, 0.7 * scab);
    // The ears' roots, and the jaw's hinge in front of them.
    k *= 1.0 - 0.3 * bump(a, 1.35, 0.2) * bump(my, 0.61, 0.02);
    // Underneath, where the neck goes in: shade and grime.
    col = mix(col, UMBER, 0.4 * (1.0 - smoothstep(0.58, 0.6, my)));
    k *= 0.7 + 0.3 * smoothstep(0.575, 0.6, my);
    scale(col, k)
}

/// The trunk, round it (s, the chest in the middle, the spine at both
/// edges) from the neck (t = 0) to the hips: ribs and breastbone standing
/// out over a sunken belly, collarbones, a knobbled spine and shoulder
/// blades behind, a gash in its flank, a bite in its shoulder, blood
/// dried down its chest from its mouth, grime low down.
fn torso(s: f32, t: f32, _x: f32, _y: f32) -> [f32; 3] {
    let [foot, top] = TORSO_SPAN;
    let u = foot + (top - foot) * (1.0 - t);
    // Radians round from the chest, either way; seamless round the back.
    let a = (s - 0.5) * TAU;
    let aa = a.abs();
    let (px, py) = (s * S, t * 96.0);
    let mut col = dead_skin(px, py, 520);
    // Broad modelling: lit across the top of the back and shoulders, dark
    // under the chest and low on the belly.
    let mut k = 0.8 + 0.25 * smoothstep(0.3, 0.9, u);
    k *= 1.0 - 0.2 * (1.0 - smoothstep(0.0, 0.9, aa)) * (1.0 - smoothstep(0.4, 0.7, u));

    // Ribs: bands sloping down towards the front, lit along their tops,
    // with dark grooves between.
    let wobble = 0.03 * (fbm(px, py, 6, 2, 524) - 0.5);
    let r = (u + wobble - 0.46 + 0.06 * (1.9 - aa).clamp(0.0, 1.6)) / 0.062;
    let f = r.rem_euclid(1.0);
    let rib = 0.62 + 0.5 * smoothstep(0.2, 0.55, f) - 0.45 * smoothstep(0.8, 1.0, f);
    let show = smoothstep(0.22, 0.45, aa)
        * (1.0 - smoothstep(1.9, 2.4, aa))
        * smoothstep(-0.3, 0.2, r)
        * (1.0 - smoothstep(6.0, 6.5, r));
    k *= lerp(1.0, rib, (0.55 + 0.4 * fbm(px, py, 4, 2, 525)) * show);
    // The breastbone, and the arch of the ribs over the belly.
    let sternum = smoothstep(0.52, 0.58, u) * (1.0 - smoothstep(0.9, 0.95, u));
    k *= 1.0 + sternum * (0.18 * bump(aa, 0.0, 0.08) - 0.25 * bump(aa, 0.16, 0.07));
    let arch = 0.52 - 0.09 * aa;
    k *= 1.0 - 0.5 * bump(u, arch - 0.035, 0.05) * (1.0 - smoothstep(1.2, 1.5, aa));
    // The armpits, and the flanks below the ribs, in shadow.
    k *= 1.0 - 0.5 * bump(aa, 1.62, 0.3) * bump(u, 0.8, 0.09);
    k *= 1.0 - 0.22 * bump(aa, 1.57, 0.6) * (1.0 - smoothstep(0.35, 0.65, u));
    // The belly sunken, the navel, the hip bones jutting.
    let belly = (1.0 - smoothstep(0.8, 1.2, aa)) * bump(u, 0.3, 0.16);
    k *= 1.0 - 0.32 * belly;
    let navel = Vec2f::new(a * 0.12, u - 0.24).length();
    col = mix(col, HOLLOW, 1.0 - smoothstep(0.006, 0.012, navel));
    k *= 1.0 + 0.2 * bump(u, 0.1, 0.04) * bump(aa, 0.95, 0.3);
    // Collarbones, the hollow above them.
    let collar = 0.915 + 0.03 * aa;
    let bones = 1.0 - smoothstep(1.1, 1.4, aa);
    k *= 1.0 + bones * (0.25 * bump(u, collar, 0.018) - 0.25 * bump(u, collar + 0.035, 0.02));
    // The back: a knobbled spine down the middle, shoulder blades.
    let back = aa - std::f32::consts::PI;
    let knobs = (u * 15.0).fract();
    k *= 1.0
        + bump(back, 0.0, 0.14)
            * (0.3 * bump(knobs, 0.5, 0.3)
                - 0.25 * bump(knobs, 0.0, 0.2)
                - 0.25 * bump(knobs, 1.0, 0.2));
    k *= 1.0 - 0.25 * bump(back, -0.2, 0.1) * smoothstep(0.3, 0.5, u);
    let blade = Vec2f::new((aa - 2.45) * 0.35, u - 0.8).length();
    k *= 1.0 + 0.2 * bump(blade, 0.07, 0.03) - 0.15 * (1.0 - smoothstep(0.0, 0.06, blade));
    col = scale(col, k);

    // A gash across its left flank, and blood run down from it.
    let gash = Vec2f::new((a + 0.75 - 0.6 * (u - 0.34)) / 0.08, (u - 0.34) / 0.13);
    let gx = (a + 0.75) * 0.17;
    col = wound(
        col,
        Vec2f::new(gash.x * 1.0, gash.y * 0.35).length(),
        px,
        py,
    );
    col = mix(
        col,
        BLOOD,
        0.85 * trickle(gx, 0.34 - u, 0.0, 0.012, 0.2, 521)
            * (1.0 - smoothstep(0.3, 0.45, (a + 0.75).abs())),
    );
    // A bite out of its right shoulder.
    let bite = Vec2f::new((a - 1.0) * 0.18, u - 0.83).length() / 0.035;
    col = wound(col, bite, px, py);
    col = mix(
        col,
        BLOOD,
        0.85 * trickle((a - 1.0) * 0.17, 0.8 - u, 0.0, 0.01, 0.15, 522)
            * (1.0 - smoothstep(0.08, 0.15, (a - 1.0).abs() * 0.18)),
    );
    // Blood from its mouth down its chest.
    let drool =
        trickle(a * 0.17, top - 0.04 - u, 0.0, 0.014, 0.4, 523) * (1.0 - smoothstep(0.3, 0.5, aa));
    col = mix(col, BLOOD, 0.7 * drool);
    col = mix(col, GORE, 0.3 * drool * smoothstep(0.85, 0.95, u));
    // Grime low down.
    col = mix(col, UMBER, 0.45 * (1.0 - smoothstep(0.0, 0.2, u)));
    col
}

/// An upper arm or the neck, round it (s, its outside in the middle) and
/// from its top (t = 0) to its foot: a bony knob at each end with a dark
/// crease below the shoulder and above the elbow, one cord of muscle lit
/// down its outside with a hollow beside it, the inside in shadow, claw
/// scratches and old blood.
fn arm(s: f32, t: f32, _x: f32, _y: f32) -> [f32; 3] {
    let (u, v) = (s * S, t * 64.0);
    let mut col = dead_skin(u, v, 530);
    let mut k = sinews(s, u, v, 531);
    let middle = smoothstep(0.1, 0.25, t) * (1.0 - smoothstep(0.75, 0.88, t));
    k *= 1.0 + middle * (0.28 * bump(s, 0.42, 0.07) - 0.35 * bump(s, 0.56, 0.05));
    k *= creases(t, 0.14, 0.86);
    let scratch = jagged((s - 0.2 - 0.3 * t) * 0.3, t * 0.3, 0.003, 532) * bump(t, 0.5, 0.25);
    col = mix(col, [0.4, 0.17, 0.14], 0.7 * scratch);
    col = mix(
        col,
        BLOOD,
        0.6 * smoothstep(0.66, 0.8, fbm(u, v, 8, 3, 533)) * smoothstep(0.5, 0.9, t),
    );
    scale(col, k)
}

/// A forearm round it (s, its outside in the middle) from the elbow
/// (t = 0) to the wrist: its two bones lit along it with a groove between,
/// the tendons standing out towards the wrist, a knob of elbow, dark
/// creases at both joints, blood crusted near the hand.
fn forearm(s: f32, t: f32, _x: f32, _y: f32) -> [f32; 3] {
    let (u, v) = (s * S, t * 48.0);
    let mut col = dead_skin(u, v, 535);
    let mut k = sinews(s, u, v, 536);
    let bones = 0.26 * (bump(s, 0.36, 0.05) + bump(s, 0.64, 0.05)) - 0.3 * bump(s, 0.5, 0.06);
    k *= 1.0 + bones * smoothstep(0.08, 0.2, t);
    let tendons = (s * 16.0 * TAU).cos().max(0.0) * bump(s, 0.5, 0.3);
    k *= 1.0 + 0.22 * tendons * smoothstep(0.55, 0.8, t)
        - 0.12 * smoothstep(0.6, 0.85, t) * (1.0 - tendons);
    k *= creases(t, 0.1, 0.95);
    col = mix(
        col,
        BLOOD,
        0.75 * smoothstep(0.6, 0.78, fbm(u, v, 8, 3, 537)) * smoothstep(0.6, 1.0, t),
    );
    scale(col, k)
}

/// A thigh, round it (s, its outside in the middle) from the hip (t = 0)
/// to the knee: sinews, the inside in shadow, a lit knob of knee with a
/// crease above it, scabs.
fn thigh(s: f32, t: f32, _x: f32, _y: f32) -> [f32; 3] {
    let (u, v) = (s * S, t * 48.0);
    let mut col = dead_skin(u, v, 540);
    let mut k = sinews(s, u, v, 541);
    k *= creases(t, 0.05, 0.84);
    col = mix(
        col,
        BLOOD,
        0.7 * smoothstep(0.72, 0.84, fbm(u, v, 16, 3, 542)),
    );
    col = mix(col, UMBER, 0.3 * smoothstep(0.5, 1.0, t));
    scale(col, k)
}

/// A shin, round it (s, its front in the middle) from the knee (t = 0) to
/// the ankle: the kneecap lit at the top, the shinbone's edge lit straight
/// down the front with shadow falling off either side, the calf behind in
/// shadow, dirt caked thicker towards the foot.
fn shin(s: f32, t: f32, _x: f32, _y: f32) -> [f32; 3] {
    let (u, v) = (s * S, t * 64.0);
    let mut col = dead_skin(u, v, 545);
    let back = 1.0 - bump(s, 0.5, 0.45);
    let mut k = 0.92 + 0.2 * (fbm2(u, v, 10, 1, 3, 546) - 0.5);
    k *= 1.0 + 0.32 * bump(s, 0.5, 0.03) * smoothstep(0.12, 0.2, t)
        - 0.2 * bump((s - 0.5).abs(), 0.07, 0.04);
    k *= 1.0 - 0.4 * back;
    // The kneecap, and the crease behind the knee.
    k *= 1.0 + 0.25 * bump(t, 0.05, 0.05) * bump(s, 0.5, 0.2);
    k *= 1.0 - 0.5 * bump(t, 0.1, 0.05) * back;
    k *= creases(t, -1.0, 0.95);
    let dirt = smoothstep(0.35, 1.0, t) * smoothstep(0.4, 0.65, fbm(u, v, 8, 3, 547));
    col = mix(col, scale(UMBER, 0.9), 0.75 * dirt);
    col = mix(
        col,
        BLOOD,
        0.6 * smoothstep(0.74, 0.86, fbm(u, v, 16, 3, 548)),
    );
    scale(col, k)
}

/// A knob of spine from its root (s = 0) to its blunt tip: the skin's own
/// colour, drawn tight and pale over the bone at the tip, dark and creased
/// where it rises from the back.
fn knob(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let col = dead_skin(x * 2.0, y, 550);
    let k = (0.5 + 0.55 * smoothstep(0.0, 0.6, s)) * (0.75 + 0.3 * (1.0 - (2.0 * t - 1.0).powi(2)));
    scale(col, k)
}

/// The shading of a wasted limb round it: cords of sinew along it with
/// dark grooves between, and the inside (the patch's edges) in shadow.
fn sinews(s: f32, u: f32, v: f32, seed: u32) -> f32 {
    let wander = 0.25 * (fbm2(u, v, 4, 2, 2, seed) - 0.5);
    let cord = ((s * 7.0 + wander) * TAU).cos();
    let mut k = 0.88 + 0.12 * cord * (0.5 + fbm2(u, v, 6, 2, 2, seed + 1));
    k *= 1.0 + 0.3 * (fbm2(u, v, 12, 1, 3, seed + 2) - 0.5);
    k * (0.55 + 0.45 * bump(s, 0.5, 0.5))
}

/// The shading along a limb: a dark crease at `top` and at `foot` (as
/// shares of its length) where it bends, and the knob of bone beyond each
/// lit. A crease off the patch is left out.
fn creases(t: f32, top: f32, foot: f32) -> f32 {
    let mut k = 1.0;
    for (at, knob) in [(top, top - 0.06), (foot, foot + 0.05)] {
        k *= 1.0 - 0.4 * bump(t, at, 0.035) + 0.15 * bump(t, knob, 0.04);
    }
    k
}

/// The back of a hand (the middle of the patch) from its knuckles (t = 0)
/// to the wrist: the forearm's grey-green skin over tendons fanning to the
/// knuckles, darker and bloodied towards them, the palm round the edges in
/// grimy shadow.
fn hand(s: f32, t: f32, _x: f32, _y: f32) -> [f32; 3] {
    let (u, v) = (s * S, t * 30.0);
    let mut col = dead_skin(u, v, 550);
    let back = bump(s, 0.5, 0.3);
    let tendon = ((s - 0.5) * 8.0 * TAU).cos().max(0.0);
    let mut k = 0.72 + 0.14 * tendon * back * smoothstep(0.1, 0.5, t);
    k *= 1.0 + 0.12 * bump(t, 0.1, 0.06) * back;
    // Darker towards the knuckles, old blood over them.
    k *= 0.72 + 0.28 * smoothstep(0.0, 0.6, t);
    let gore = smoothstep(0.5, 0.75, fbm(u, v, 8, 3, 551)) * (1.0 - smoothstep(0.2, 0.6, t));
    col = mix(col, scale(BLOOD, 0.8), 0.6 * gore);
    col = mix(col, UMBER, 0.4 * (1.0 - back));
    k *= 0.65 + 0.35 * back;
    scale(col, k)
}

/// A finger or toe from its root (s = 0) to the point of its claw (the
/// last quarter): the same grey-green dead skin, knuckled and creased,
/// going darker and crusted with old blood towards the end, then a short
/// claw of dark horn going black at its tip.
fn finger(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let across = 0.6 + 0.25 * (1.0 - (2.0 * t - 1.0).powi(2));
    let mut skin = dead_skin(x * 3.0, y * 3.0, 560);
    // A knuckle: a faintly lit knob between dark creases.
    let knuckle = |at: f32| {
        0.1 * bump(s, at, 0.035)
            - 0.35 * bump(s, at - 0.045, 0.015)
            - 0.35 * bump(s, at + 0.045, 0.015)
    };
    skin = scale(
        skin,
        (1.0 + knuckle(0.43) + knuckle(0.2) * 0.6) * (1.0 - 0.35 * smoothstep(0.2, 0.75, s)),
    );
    let crust = smoothstep(0.45, 0.75, s) * (0.5 + 0.5 * noise(x * 3.0, y * 3.0, 32, 562));
    skin = mix(skin, scale(BLOOD, 0.75), 0.55 * crust);
    let horn = mix(
        [0.2, 0.15, 0.09],
        [0.13, 0.1, 0.06],
        fbm2(x, y, 4, 32, 2, 561),
    );
    let claw = mix(horn, scale(BLOOD, 0.7), smoothstep(0.84, 0.95, s));
    let claw = mix(claw, scale(HOLLOW, 1.3), smoothstep(0.94, 1.0, s) * 0.7);
    let is_claw = smoothstep(0.75, 0.78, s);
    let mut col = mix(skin, claw, is_claw);
    col = scale(col, across * (1.0 - 0.45 * bump(s, 0.765, 0.015)));
    col
}

/// The maw from the front: dark gums and wet flesh round its edges going
/// down to a black gullet.
fn mouth(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let edge = (s - 0.5).abs().max((t - 0.4).abs() * 0.8) * 2.0;
    let deep = mix(
        [0.2, 0.05, 0.045],
        [0.045, 0.018, 0.018],
        1.0 - smoothstep(0.35, 0.9, edge),
    );
    let wet = smoothstep(0.7, 0.8, noise(x, y, 32, 570)) * 0.2;
    scale(deep, 1.0 + wet)
}

/// A tooth from the gum (s = 0) to its point: dark gum at the root, then
/// yellow-brown, stained and browner towards the root, bloody at the tip.
fn tooth(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let enamel = mix(
        ENAMEL,
        BARK,
        0.35 + 0.35 * (1.0 - smoothstep(0.2, 0.7, s)) + 0.2 * noise(x, y, 32, 580),
    );
    let mut col = mix([0.28, 0.1, 0.085], enamel, smoothstep(0.12, 0.2, s));
    col = mix(col, BLOOD, 0.5 * smoothstep(0.7, 1.0, s));
    scale(col, 0.68 + 0.3 * (1.0 - (2.0 * t - 1.0).powi(2)))
}

/// The top of a foot from its toes (t = 0) to its heel: tendons, knuckles,
/// caked dirt, a black sole round the edges.
fn foot(s: f32, t: f32, _x: f32, _y: f32) -> [f32; 3] {
    let (u, v) = (s * S, t * 40.0);
    let mut col = dead_skin(u, v, 590);
    let top = bump(s, 0.5, 0.3);
    let mut k = 0.8 + 0.15 * ((s - 0.5) * 3.0 * TAU).cos() * top * (1.0 - t);
    k *= 1.0 + 0.2 * bump(t, 0.12, 0.06) * top;
    let dirt = (1.0 - top * 0.6) * smoothstep(0.35, 0.6, fbm(u, v, 8, 3, 591));
    col = mix(col, scale(UMBER, 0.8), 0.8 * dirt);
    scale(col, k * (0.6 + 0.4 * top))
}

/// One strip of the rag at its hips, top (t = 0) to hem: dark,
/// filthy linen hanging in folds, a knot at the top, rents, blood, and a
/// frayed, tattered hem.
fn cloth(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let linen = [0.29, 0.25, 0.19];
    let (wx, wy) = warp(x, y, 10.0, 600);
    let mut col = mix(
        linen,
        scale(linen, 0.55),
        smoothstep(0.4, 0.7, fbm(wx, wy, 6, 3, 601)),
    );
    col = mix(
        col,
        BLOOD,
        0.6 * smoothstep(0.62, 0.78, fbm(wx, wy, 8, 3, 602)),
    );
    col = mix(col, UMBER, 0.55 * smoothstep(0.4, 1.0, t));
    // Folds hanging down, lit on their ridges, dark in their hollows.
    let fold = (s * 2.3 * TAU + 3.0 * fbm2(x, y, 3, 1, 2, 603)).sin();
    let weave = (x * TAU / 1.2).cos() * (y * TAU / 1.2).cos();
    let mut k = (0.82 + 0.3 * fold) * (1.0 + 0.1 * weave);
    k *= 0.92 + 0.16 * noise2(x, y, 2, 64, 604);
    // Rents in it, dark.
    let rent = smoothstep(0.72, 0.76, fbm(wx * 2.0, wy, 8, 2, 605));
    k *= 1.0 - 0.6 * rent;
    // A knot at the top.
    k *= 1.0 - 0.45 * (1.0 - smoothstep(0.05, 0.1, t)) * (0.5 + 0.5 * (x * TAU / 1.5).sin());
    // The hem: loose threads hanging, tattered dark.
    let threads = noise2(x, y, 96, 2, 606);
    k *= 1.0 - 0.6 * smoothstep(0.75, 1.0, t) * smoothstep(0.35, 0.65, threads);
    scale(col, k)
}

/// A horn or spur of bone from its root (s = 0) to its point: ridged
/// rings, dark at the root, paler towards the tip.
fn horn(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let base = mix(
        scale(BARK, 0.8),
        mix(BONE, OCHRE, 0.5),
        smoothstep(0.1, 0.9, s),
    );
    let col = mix(base, old_bone(x, y, 610), 0.3);
    let rings = 1.0 - 0.25 * (s * 26.0 * TAU).sin().max(0.0) * (1.0 - s);
    scale(col, rings * (0.72 + 0.4 * (1.0 - (2.0 * t - 1.0).powi(2))))
}

/// The ghoul's skin.
pub fn ghoul_skin() -> Image {
    patchwork(&[
        (FACE, &face),
        (SCALP, &scalp),
        (TORSO, &torso),
        (ARM, &arm),
        (THIGH, &thigh),
        (SHIN, &shin),
        (FOREARM, &forearm),
        (KNOB, &knob),
        (HAND, &hand),
        (FINGER, &finger),
        (MOUTH, &mouth),
        (TOOTH, &tooth),
        (FOOT, &foot),
        (CLOTH, &cloth),
        (HORN, &horn),
        (IRON, &rust),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Rect; 16] = [
        FACE, SCALP, TORSO, ARM, THIGH, SHIN, FOREARM, KNOB, HAND, FINGER, MOUTH, TOOTH, FOOT,
        CLOTH, HORN, IRON,
    ];

    #[test]
    fn the_patches_fit_and_keep_apart() {
        for (i, a) in ALL.iter().enumerate() {
            assert!(
                a.x0 >= 0.0 && a.y0 >= 0.0 && a.x1 <= S && a.y1 <= S,
                "{a:?}"
            );
            for b in &ALL[i + 1..] {
                let apart = a.x1 + 2.0 <= b.x0
                    || b.x1 + 2.0 <= a.x0
                    || a.y1 + 2.0 <= b.y0
                    || b.y1 + 2.0 <= a.y0;
                assert!(apart, "{a:?} and {b:?} touch");
            }
        }
    }

    fn mean(img: &Image, r: Rect, keep: impl Fn(f32, f32) -> bool) -> [f32; 3] {
        let mut sum = [0.0; 3];
        let mut n = 0.0;
        for py in 0..SIZE {
            for px in 0..SIZE {
                let (x, y) = (px as f32 * UNIT, py as f32 * UNIT);
                if let Some((s, t)) = r.inside(x, y)
                    && keep(s, t)
                {
                    let p = img.get(px, py);
                    for c in 0..3 {
                        sum[c] += f32::from(p[c]) / 255.0;
                    }
                    n += 1.0;
                }
            }
        }
        assert!(n > 0.0);
        sum.map(|c| c / n)
    }

    #[test]
    fn dead_skin_is_pale_grey_green_and_the_mouth_is_bloody() {
        let img = ghoul_skin();
        // The back of the arm: grey-green, green at least as strong as red,
        // and blue weakest; mid-dark, never white.
        let skin = mean(&img, ARM, |s, t| {
            (s - 0.25).abs() < 0.1 && t > 0.2 && t < 0.5
        });
        assert!(skin[1] >= skin[0] - 0.02 && skin[2] < skin[1], "{skin:?}");
        assert!(skin[1] > 0.25 && skin[1] < 0.65, "{skin:?}");
        // The maw is dark red.
        let maw = mean(&img, MOUTH, |_, _| true);
        assert!(maw[0] > 1.8 * maw[1] && maw[0] < 0.4, "{maw:?}");
        // The claws' tips are darker than their roots.
        let root = mean(&img, FINGER, |s, _| s > 0.78 && s < 0.84);
        let tip = mean(&img, FINGER, |s, _| s > 0.92);
        assert!(tip.iter().sum::<f32>() < root.iter().sum::<f32>());
    }
}
