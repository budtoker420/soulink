//! The wight's skin: one picture, cut into patches that the model lays over
//! its parts. As for the other creatures, each patch's rectangle is a
//! constant here, shared with the model, and so is the span of the model
//! that a patch laid flat covers.
//!
//! A man-at-arms a long time dead: grey-green flesh dried on the bone and
//! stained brown, mail gone to rust, a dented iron hat, and the one thing it
//! has kept up, a tall shield of planks bound in iron. Everything is dull;
//! the only colour is an elite's crest, the blood red of rank cloth.

use super::{
    brute::{At, Patch, band, blob, grit, mail, metal, patched, rivet, segment, worn},
    skeleton::{ENAMEL, HOLLOW, jagged},
    *,
};

// ---------------------------------------------------------------------------
// The patches.

/// The face of the shield, seen from in front as it is held up on guard.
pub const SHIELD: Rect = Rect::new(2.0, 2.0, 40.0, 66.0);
/// The back of the shield: bare planks, and the straps the arm goes through.
pub const SHIELD_BACK: Rect = Rect::new(42.0, 2.0, 66.0, 42.0);
/// An upper arm, wrapped round it, its outside in the middle: a mail sleeve
/// down to [`CUFF`], the arm in it below that.
pub const SLEEVE: Rect = Rect::new(42.0, 44.0, 66.0, 66.0);
/// The mail shirt, wrapped all the way round the trunk, the seam down the
/// back.
pub const MAIL: Rect = Rect::new(2.0, 68.0, 66.0, 126.0);
/// The head from the front, from under the hat's brim to the chin.
pub const FACE: Rect = Rect::new(68.0, 2.0, 98.0, 34.0);
/// The back of the head and the neck, wrapped round them.
pub const SCALP: Rect = Rect::new(100.0, 2.0, 126.0, 20.0);
/// The hat's brim, wrapped round it: where it leaves the bowl at the top,
/// its edge at the bottom.
pub const BRIM: Rect = Rect::new(100.0, 22.0, 126.0, 34.0);
/// The hat's bowl, wrapped round it.
pub const HELM: Rect = Rect::new(68.0, 36.0, 126.0, 58.0);
/// A forearm, wrapped round it, its outside in the middle.
pub const FOREARM: Rect = Rect::new(68.0, 60.0, 86.0, 96.0);
/// A thigh in what is left of its hose, wrapped round it.
pub const THIGH: Rect = Rect::new(88.0, 60.0, 106.0, 78.0);
/// A shin bound in rags, wrapped round it, its front in the middle.
pub const SHIN: Rect = Rect::new(108.0, 60.0, 126.0, 98.0);
/// An elite's crest of stiff hair, its roots along the bottom.
pub const CREST: Rect = Rect::new(88.0, 80.0, 106.0, 92.0);
/// The back of a closed hand, wrapped round it.
pub const HAND: Rect = Rect::new(68.0, 98.0, 86.0, 110.0);
/// The top of a shoe from its toe (at the top) to its heel, wrapped round
/// it.
pub const FOOT: Rect = Rect::new(68.0, 112.0, 86.0, 126.0);
/// The sword's blade on the flat, its point at the top.
pub const BLADE: Rect = Rect::new(88.0, 94.0, 98.0, 126.0);
/// The sword's grip, wrapped round it.
pub const HILT: Rect = Rect::new(100.0, 94.0, 106.0, 126.0);
/// Rusted iron: the sword's cross and pommel, the shield's boss and rim, an
/// elite's plates and spikes.
pub const IRON: Rect = Rect::new(108.0, 100.0, 126.0, 126.0);

// ---------------------------------------------------------------------------
// Where things are on the model.

/// The face patch, laid flat over the head from the front: half its width,
/// its top and its bottom.
pub const FACE_SPAN: [f32; 3] = [0.058, 0.918, 0.806];
/// The eyes: centre (x either side, y), half width, half height.
pub const EYE: [f32; 4] = [0.023, 0.875, 0.0145, 0.0095];
/// The mouth: its middle's height, half its width, half its height.
pub const MOUTH: [f32; 3] = [0.836, 0.021, 0.0062];
/// The mail shirt's patch covers the trunk from the hem to the neck: the
/// heights of its foot and its top.
pub const MAIL_SPAN: [f32; 2] = [0.36, 0.8];
/// How high the belt sits on it.
pub const BELT: f32 = 0.535;
/// How far down the sleeve's patch the mail stops and the arm begins.
pub const CUFF: f32 = 0.7;
/// How far down the face of the shield its two iron bands cross it, and how
/// far across the middle of its boss is (it sits a half of the way down).
pub const BANDS: [f32; 2] = [0.2, 0.8];

// ---------------------------------------------------------------------------
// Colours.

/// Flesh dried on the bone.
const FLESH: [f32; 3] = [0.395, 0.43, 0.335];
/// The same gone to leather, where it is drawn tightest and has browned.
const CURED: [f32; 3] = [0.33, 0.275, 0.19];
/// Mail that has been wet for years: rust with a little iron left in it.
const RUSTED: [f32; 3] = [0.29, 0.228, 0.17];
const IRON_COLOUR: [f32; 3] = [0.26, 0.255, 0.245];
/// Rust, browner than the other creatures' for how much of it there is.
const RUST: [f32; 3] = [0.265, 0.19, 0.14];
const IRON_WORN: [f32; 3] = [1.5, 1.42, 1.3];
/// Old oak, greyed.
const OAK: [f32; 3] = [0.345, 0.275, 0.195];
/// What is left of the shield's paint.
const FADED: [f32; 3] = [0.3, 0.295, 0.23];
const HOSE: [f32; 3] = [0.235, 0.21, 0.165];
const LINEN: [f32; 3] = [0.375, 0.335, 0.245];
const SHOE: [f32; 3] = [0.2, 0.155, 0.115];
/// The rank cloth's blood red, for hair.
const RANK: [f32; 3] = [0.29, 0.07, 0.055];

// ---------------------------------------------------------------------------
// Shared painting.

/// Dried dead skin: grey-green, browned in places like old leather, creased
/// in fine lines along the limb where it has shrunk.
fn dried(a: &At, seed: u32) -> [f32; 3] {
    let (wx, wy) = warp(a.nx, a.ny, 10.0, seed);
    let mut col = mix(
        FLESH,
        [0.37, 0.415, 0.31],
        smoothstep(0.42, 0.7, fbm(wx, wy, 6, 3, seed + 1)),
    );
    col = mix(
        col,
        CURED,
        0.8 * smoothstep(0.48, 0.74, fbm(wx, wy, 8, 3, seed + 2)),
    );
    col = mix(
        col,
        UMBER,
        0.55 * smoothstep(0.56, 0.78, fbm(wx, wy, 14, 3, seed + 3)),
    );
    let sinew = noise2(a.nx, a.ny, 56, 9, seed + 4);
    let k = 0.84 + 0.26 * sinew + 0.14 * (grit(a, seed + 5) - 0.5);
    scale(col, k)
}

/// Old iron: dark, hammered, bloomed over with rust where there is `rust`
/// (0 to 1), a brown so dull that torchlight cannot make paint of it.
fn iron(a: &At, rust: f32, seed: u32) -> [f32; 3] {
    let col = metal(a, IRON_COLOUR, 0.0, seed);
    let (wx, wy) = warp(a.nx, a.ny, 8.0, seed + 8);
    let bloom = smoothstep(
        0.66 - 0.3 * rust,
        0.84 - 0.3 * rust,
        fbm(wx, wy, 9, 3, seed + 9),
    );
    let dull = scale(RUST, 0.75 + 0.5 * grit(a, seed + 10));
    mix(col, dull, 0.6 * bloom)
}

/// Round a limb whose outside is in the middle of its patch: the outside
/// lit, the inside in shadow.
fn rounded(a: &At) -> f32 {
    0.6 + 0.44 * band(a.s(), 0.5, 0.06, 0.42)
}

/// Rusted mail over `a`, dark where rings are lost: rows of rings, brown,
/// with a little grey iron left where it still rubs.
fn rusted_mail(a: &At, seed: u32) -> [f32; 3] {
    let (wx, wy) = warp(a.nx, a.ny, 8.0, seed);
    // Whole rings round the patch, so that the rows meet at the back.
    let pitch = a.w / (a.w / 1.25).round();
    let ring = mail(a.u, a.v, pitch);
    let mut col = scale(RUSTED, 0.8 + 0.5 * fbm(wx, wy, 8, 3, seed + 1));
    col = mix(
        col,
        scale(IRON_COLOUR, 1.1),
        0.75 * smoothstep(0.52, 0.72, fbm(wx, wy, 5, 3, seed + 2)),
    );
    col = mix(
        col,
        scale(RUST, 0.62),
        0.42 * smoothstep(0.5, 0.75, fbm(a.nx, a.ny, 10, 3, seed + 3)),
    );
    scale(col, 0.35 + 0.72 * ring)
}

/// A hole rotted in the mail, `d` from its middle (1 at its edge): how much
/// of the point is hole, its edge eaten.
fn rotted(a: &At, d: f32, seed: u32) -> f32 {
    let edge = d + 0.7 * (noise(a.nx, a.ny, 40, seed) - 0.5);
    1.0 - smoothstep(0.86, 1.0, edge)
}

// ---------------------------------------------------------------------------
// The painters.

/// The face: skin drawn back off the teeth and into the sockets, a nose
/// eaten down to the bone, cheeks fallen in, and in each socket a clouded
/// dead eye.
fn face(a: &At) -> [f32; 3] {
    let [half, top, bottom] = FACE_SPAN;
    let mx = half * (1.0 - 2.0 * a.s());
    let my = top + (bottom - top) * a.t();
    let ax = mx.abs();
    let mut col = dried(a, 1500);
    // The brim's shadow over the brow, the jaw dirty.
    let mut k = 1.08 - 0.5 * smoothstep(0.888, 0.914, my);
    col = mix(col, UMBER, 0.45 * (1.0 - smoothstep(0.81, 0.832, my)));
    let [ex, ey, ew, eh] = EYE;
    // Cheekbones standing out, the cheeks under them gone, cords of the jaw.
    k *= 1.0 + 0.24 * blob(ax - 0.038, my - 0.859, 0.014, 0.008);
    k *= 1.0 - 0.52 * blob(ax - 0.035, my - 0.84, 0.013, 0.013);
    k *= 1.0 + 0.14 * band(ax - 0.5 * (my - 0.82), 0.038, 0.001, 0.005);
    // The sockets, and the eye far back in each: dull, pale, no pupil.
    let d = ((ax - ex) / ew).hypot((my - ey) / eh);
    k *= 1.0 + 0.22 * band(d, 1.3, 0.05, 0.25);
    let socket = 1.0 - smoothstep(0.75, 1.05, d);
    let eye = ((ax - ex) / 0.0052).hypot((my - ey + 0.0015) / 0.0046);
    let lit = scale([0.62, 0.62, 0.47], 1.0 - 0.45 * eye.min(1.0));
    // The bridge of the nose, and the two holes left under it.
    k *= 1.0 + 0.22 * band(ax, 0.0, 0.002, 0.005) * band(my, 0.869, 0.008, 0.008);
    let hole = blob(ax - 0.0042, my - 0.8535, 0.0048, 0.0078);
    // Lips shrunk off two rows of long brown teeth.
    let [my0, mw, mh] = MOUTH;
    let grin = my - my0 - 0.25 * ax * ax / mw;
    let mouth = (ax / mw).powi(4) + (grin / mh).powi(4);
    let open = 1.0 - smoothstep(0.7, 1.1, mouth);
    k *= 1.0 - 0.35 * band(mouth, 1.5, 0.2, 0.8);
    let tooth = 0.0046;
    let across = ((ax / tooth).fract() - 0.5).abs();
    let between = smoothstep(0.34, 0.48, across).max(band(grin, 0.0, 0.0004, 0.0012));
    let id = (ax / tooth).floor() as u32 + if mx > 0.0 { 8 } else { 0 };
    let gone = rand(id, u32::from(grin > 0.0), 1520) < 0.18;
    let enamel = scale(
        mix(ENAMEL, OCHRE, 0.55),
        0.72 + 0.25 * rand(id, 5, 1521) - 0.25 * (grin.abs() / mh),
    );
    let teeth = mix(enamel, HOLLOW, if gone { 0.9 } else { between });
    // Creases fanned round the eyes and mouth, split at the cheek.
    let split = jagged(ax - 0.044 + 0.35 * (my - 0.85), my, 0.0009, 1522)
        * band(my, 0.843, 0.008, 0.006)
        * if mx > 0.0 { 1.0 } else { 0.0 };
    col = scale(col, k * (1.0 - 0.6 * split));
    col = mix(col, HOLLOW, 0.94 * socket);
    col = mix(col, lit, 1.0 - smoothstep(0.75, 1.0, eye));
    col = mix(col, HOLLOW, 0.92 * smoothstep(0.1, 0.5, hole));
    mix(col, teeth, open)
}

/// The back of the head and the neck: thin lank hair over skin, and the two
/// cords of the neck standing out below.
fn scalp(a: &At) -> [f32; 3] {
    let col = dried(a, 1530);
    let hair = noise2(a.nx, a.ny, 110, 5, 1537);
    let grown = 1.0 - smoothstep(0.4, 0.9, a.t() + 0.25 * noise(a.nx, a.ny, 14, 1538));
    let col = mix(
        col,
        scale([0.24, 0.215, 0.165], 0.6 + 0.8 * hair),
        0.9 * smoothstep(0.36, 0.52, hair) * grown,
    );
    let cord = band((a.s() * 7.0).fract(), 0.5, 0.05, 0.35) * smoothstep(0.55, 0.85, a.t());
    scale(col, 0.66 + 0.3 * cord + 0.16 * (1.0 - a.t()))
}

/// The hat's bowl from its crown (t = 0) down: hammered iron, two riveted
/// straps over it, a long dent in one side, rust run down it.
fn helm(a: &At) -> [f32; 3] {
    let mut col = iron(a, 0.25, 1540);
    let mut k = 0.72 + 0.4 * (1.0 - a.t());
    let pitch = a.w / 4.0;
    let d = (a.u + pitch / 2.0).rem_euclid(pitch) - pitch / 2.0;
    k += 0.14 * band(d.abs(), 0.0, 1.0, 0.25) * (-d / 1.2);
    k *= 1.0 - 0.45 * band(d.abs(), 1.3, 0.1, 0.35);
    for rv in [5.0, 11.0, 17.0] {
        col = rivet(col, IRON_COLOUR, d, a.v - rv, 0.6);
    }
    // The dent, matching the one beaten into the model.
    let hit = blob(a.round(DENT[0]), a.v - DENT[1] * a.h, 6.0, 6.5);
    k *= 1.0 - 0.45 * hit + 0.3 * band(hit, 0.12, 0.05, 0.1);
    let streak = noise2(a.nx, a.ny, 48, 3, 1545);
    col = mix(
        col,
        scale(RUST, 0.8),
        0.4 * smoothstep(0.55, 0.78, streak) * a.t(),
    );
    col = mix(
        col,
        SOOT,
        0.5 * smoothstep(0.55, 0.8, fbm(a.nx, a.ny, 7, 3, 1546)),
    );
    let col = scale(col, k);
    worn(col, a, (d.abs() - 1.05).abs(), IRON_WORN, 1547)
}

/// Where the hat is dented: how far round from its back edge (0.5 is the
/// front) and how far down its bowl.
pub const DENT: [f32; 2] = [0.64, 0.5];

/// The brim, from the bowl (t = 0) to a rolled edge, chipped and rusted.
fn brim(a: &At) -> [f32; 3] {
    let col = iron(a, 0.3, 1550);
    let mut k = 0.62 + 0.36 * a.t();
    k *= 1.0 - 0.4 * band(a.v, 0.3, 0.3, 0.8);
    k += 0.3 * band(a.t(), 0.9, 0.05, 0.06);
    let mut col = col;
    let pitch = a.w / 12.0;
    let du = (a.u + pitch / 2.0).rem_euclid(pitch) - pitch / 2.0;
    col = rivet(col, IRON_COLOUR, du, a.v - 2.6, 0.5);
    worn(scale(col, k), a, a.h - a.v, IRON_WORN, 1553)
}

/// The mail shirt from the neck (t = 0) to the hem, round it (the breast in
/// the middle): rusted rows of rings under a rotten belt, a great hole on
/// one side with ribs under dried skin in it, others about the hem, and a
/// leather binding at the neck.
fn shirt(a: &At) -> [f32; 3] {
    let [foot, top] = MAIL_SPAN;
    let y = top + (foot - top) * a.t();
    // Radians round from the breast, towards its left (the viewer's right).
    let round = (a.s() - 0.5) * TAU;
    let mut col = rusted_mail(a, 1560);
    let mut k = 0.78 + 0.34 * smoothstep(0.52, 0.72, y);
    // Hanging in folds under the belt, lying on the breast above it.
    let below = 1.0 - smoothstep(BELT - 0.03, BELT - 0.01, y);
    k *= 1.0 + 0.2 * below * (round * 7.0).sin() - 0.1 * below;
    k *= 1.0 + 0.12 * blob(round.abs() - 0.5, y - 0.7, 0.45, 0.045);
    k *= 1.0 - 0.3 * band(round.abs(), 1.57, 0.12, 0.5) * band(y, 0.72, 0.05, 0.05);
    col = scale(col, k);
    // Holes: the ribs on its right side, skin and shadow elsewhere.
    let ribs = |a: &At| {
        let skin = scale(dried(a, 1566), 0.86);
        let f = ((y + 0.03 * round) / 0.017).rem_euclid(1.0);
        mix(HOLLOW, skin, 0.2 + 0.8 * band(f, 0.5, 0.12, 0.28))
    };
    for (i, (at, high, wide, tall, bare)) in [
        (-0.72, 0.655, 0.42, 0.04, true),
        (2.35, 0.7, 0.3, 0.03, true),
        (0.95, 0.42, 0.24, 0.024, false),
        (-1.9, 0.45, 0.3, 0.03, false),
    ]
    .into_iter()
    .enumerate()
    {
        let d = ((round - at) / wide).hypot((y - high) / tall);
        let hole = rotted(a, d, 1570 + i as u32);
        let under = if bare { ribs(a) } else { scale(HOSE, 0.42) };
        // The rings round it hang rusted through.
        col = mix(col, scale(RUST, 0.8), 0.6 * band(d, 1.1, 0.05, 0.3));
        col = mix(col, under, hole);
    }
    // The belt: black, cracked leather, a square iron buckle off centre.
    let on = band(y, BELT, 0.0105, 0.002);
    let leather = scale(
        SHOE,
        0.72 + 0.6 * noise2(a.nx, a.ny, 40, 90, 1575)
            - 0.3 * band((y - BELT).abs(), 0.0095, 0.0005, 0.0015),
    );
    k = 1.0 - 0.5 * band(y, BELT - 0.0145, 0.001, 0.004);
    col = mix(scale(col, k), leather, on);
    let (bu, bv) = ((round - 0.12) * 0.1, y - BELT);
    let frame = band(bu.abs().max(bv.abs()), 0.011, 0.0022, 0.0012);
    col = mix(col, scale(IRON_COLOUR, 1.25 + 14.0 * bv), frame);
    // Bound in leather at the neck; mud up from the hem.
    col = mix(col, scale(SHOE, 1.1), smoothstep(0.785, 0.79, y));
    mix(
        col,
        scale(UMBER, 0.7),
        0.55 * (1.0 - smoothstep(0.0, 0.09, y - foot)) * (0.5 + noise(a.nx, a.ny, 12, 1577)),
    )
}

/// An upper arm: the mail sleeve from the shoulder (t = 0) to its cuff,
/// and out of it an arm that is hardly there.
fn sleeve(a: &At) -> [f32; 3] {
    let ragged = 0.05 * (noise2(a.nx, a.ny, 40, 3, 1580) - 0.5);
    let t = a.t() + ragged;
    let mail = scale(rusted_mail(a, 1581), rounded(a) * (1.1 - 0.25 * a.t()));
    let arm = scale(
        dried(a, 1585),
        rounded(a) * (0.3 + 0.7 * smoothstep(CUFF, CUFF + 0.2, t)),
    );
    let edge = 1.0 - 0.4 * band(t, CUFF, 0.01, 0.05);
    mix(
        scale(mail, edge),
        arm,
        smoothstep(CUFF - 0.01, CUFF + 0.01, t),
    )
}

/// A forearm from the elbow (t = 0) to the wrist: skin sunk between the two
/// bones, tendons standing out, dark at the wrist.
fn forearm(a: &At) -> [f32; 3] {
    let col = dried(a, 1590);
    let mut k = rounded(a);
    let d = a.round(0.5);
    k *= 1.0 - 0.45 * band(d, 0.0, 0.3, 1.5) * band(a.t(), 0.55, 0.22, 0.2);
    k *= 1.0 + 0.18 * band(d, 2.6, 0.2, 0.9);
    k *= 1.0 + 0.16 * band(a.t(), 0.08, 0.04, 0.06);
    let col = mix(col, CURED, 0.5 * smoothstep(0.55, 1.0, a.t()));
    scale(col, k)
}

/// A closed hand from the knuckles (t = 0) to the wrist: four fingers
/// folded, bone nearly through at each knuckle.
fn hand(a: &At) -> [f32; 3] {
    let col = mix(dried(a, 1600), CURED, 0.45);
    let f = (a.u / (a.w / 9.0)).fract();
    let gap = smoothstep(0.3, 0.48, (f - 0.5).abs()) * (1.0 - smoothstep(0.55, 0.75, a.t()));
    let knuckle = band(a.t(), 0.42, 0.05, 0.12) * band(f, 0.5, 0.1, 0.25);
    let col = mix(col, scale(FLESH, 1.15), 0.55 * knuckle);
    scale(
        col,
        (0.66 + 0.3 * band(a.s(), 0.5, 0.1, 0.4)) * (1.0 - 0.62 * gap),
    )
}

/// A thigh, from the hip (t = 0) to the knee: hose rotted through, dark up
/// under the mail.
fn thigh(a: &At) -> [f32; 3] {
    let weave = noise2(a.nx, a.ny, 128, 40, 1610) * 0.5 + noise2(a.nx, a.ny, 40, 128, 1611) * 0.5;
    let cloth = scale(HOSE, 0.6 + 0.75 * weave);
    let (wx, wy) = warp(a.nx, a.ny, 8.0, 1612);
    let torn = smoothstep(0.55, 0.62, fbm(wx, wy, 9, 3, 1613)) * smoothstep(0.35, 0.6, a.t());
    let col = mix(cloth, scale(dried(a, 1614), 0.9), torn);
    scale(
        col,
        rounded(a) * (0.42 + 0.58 * smoothstep(0.2, 0.7, a.t())),
    )
}

/// A shin, from the knee (t = 0) to the ankle: a bare knee like a knot, and
/// strips of linen wound slantwise down from it, gone the brown of the
/// floor.
fn shin(a: &At) -> [f32; 3] {
    let skin = scale(
        dried(a, 1620),
        1.0 + 0.22 * blob(a.round(0.5), a.v - 4.0, 3.5, 3.5),
    );
    // Whole turns to one round, so that they meet at the back.
    let wind = a.v / 5.2 - a.s();
    let f = wind.rem_euclid(1.0);
    let id = wind.floor() as i32 as u32;
    let mut rag = scale(LINEN, 0.62 + 0.3 * f + 0.28 * rand(id, 1, 1625));
    rag = scale(rag, 0.84 + 0.32 * noise2(a.nx, a.ny, 128, 30, 1626));
    rag = mix(
        rag,
        scale(UMBER, 0.85),
        0.65 * smoothstep(0.45, 0.72, fbm(a.nx, a.ny, 9, 3, 1627) + 0.25 * a.t()),
    );
    rag = scale(
        rag,
        1.0 - 0.6 * band(f, 0.0, 0.03, 0.09).max(band(f, 1.0, 0.0, 0.03)),
    );
    let bound = smoothstep(
        0.23,
        0.26,
        a.t() + 0.05 * (noise(a.nx, a.ny, 24, 1628) - 0.5),
    );
    let shows = bound * (1.0 - smoothstep(0.62, 0.68, fbm(a.nx, a.ny, 11, 2, 1629)));
    scale(mix(skin, rag, shows), rounded(a))
}

/// A shoe from its toe (t = 0) to its heel, wrapped round it: cracked
/// leather, a strap over it, the sole at the edges.
fn foot(a: &At) -> [f32; 3] {
    let mut col = scale(SHOE, 0.7 + 0.7 * fbm(a.nx, a.ny, 12, 3, 1630));
    col = mix(
        col,
        scale(mix(OCHRE, ASH, 0.5), 0.6),
        0.35 * smoothstep(0.6, 0.8, fbm(a.nx, a.ny, 20, 2, 1631)),
    );
    // Split over the toes, the toes in it.
    let toe = blob(a.round(0.5), a.v - 1.8, 3.2, 1.8);
    col = mix(col, scale(dried(a, 1632), 0.8), smoothstep(0.35, 0.6, toe));
    let strap = band(a.t(), 0.62, 0.05, 0.02);
    let sole = smoothstep(0.26, 0.36, (a.s() - 0.5).abs());
    let k = (1.0 + 0.3 * strap - 0.35 * band(a.t(), 0.7, 0.01, 0.03)) * (1.0 - 0.5 * sole);
    scale(col, k * 1.1)
}

/// Planks standing side by side, `n` of them across the patch: their tone,
/// grain and the dark gaps between them.
fn planks(a: &At, n: f32, seed: u32) -> [f32; 3] {
    let at = a.s() * n;
    let id = at.floor().min(n - 1.0) as u32;
    let f = (at - id as f32).clamp(0.0, 1.0);
    let tone = 0.76 + 0.42 * rand(id, 1, seed);
    let (gx, gy) = warp(a.nx, a.ny + 37.0 * id as f32, 5.0, seed + 1);
    let grain = fbm2(gx, gy, 44, 4, 3, seed + 2);
    let mut col = scale(OAK, tone * (0.62 + 0.76 * grain));
    // Silvered where it has stood dry, black where it has rotted.
    col = mix(
        col,
        scale(ASH, 0.62 + 0.3 * grain),
        0.45 * smoothstep(0.5, 0.75, fbm(a.nx, a.ny, 6, 3, seed + 3)),
    );
    col = mix(
        col,
        scale(UMBER, 0.55),
        0.6 * smoothstep(0.56, 0.78, fbm(a.nx, a.ny, 8, 3, seed + 4)),
    );
    let gap = (f.min(1.0 - f)) * a.w / n;
    let k = 1.0 - 0.72 * (1.0 - smoothstep(0.15, 0.55, gap)) + 0.14 * band(gap, 0.8, 0.1, 0.4);
    scale(col, k)
}

/// The face of the shield: five planks with a ghost of paint on them, a
/// pale cross, hacked and split, bound with an iron rim and two iron bands,
/// everything riveted; rust weeps from all of it.
fn shield(a: &At) -> [f32; 3] {
    let (u, v, w, h) = (a.u, a.v, a.w, a.h);
    let wood = planks(a, 5.0, 1640);
    // The paint: most of it gone, a cross limned paler on it.
    let left = smoothstep(0.44, 0.62, fbm(a.nx, a.ny, 9, 4, 1646));
    let field = mix(
        wood,
        scale(FADED, 0.6 + 0.7 * noise(a.nx, a.ny, 60, 1647)),
        0.5 * left,
    );
    let cross = band(u, w / 2.0, 2.3, 0.4).max(band(v, 0.4 * h, 2.3, 0.4));
    let limned = scale(mix(BONE, OCHRE, 0.45), 0.66);
    let mut col = mix(field, limned, 0.55 * cross * left);
    // Cuts taken on it: pale at one lip, dark along the bite.
    for (from, to) in [
        ((7.0, 17.0), (17.5, 8.5)),
        ((23.0, 22.0), (33.0, 17.0)),
        ((9.0, 41.0), (14.0, 28.5)),
        ((22.0, 46.0), (31.5, 41.0)),
        ((26.0, 9.0), (28.5, 15.0)),
    ] {
        let d = segment((u, v), from, to);
        let lip = segment((u, v + 0.9), from, to);
        col = mix(
            col,
            scale(OAK, 1.3),
            0.4 * (1.0 - smoothstep(0.2, 1.0, lip)),
        );
        col = mix(
            col,
            scale(UMBER, 0.55),
            0.85 * (1.0 - smoothstep(0.25, 0.85, d)),
        );
    }
    // Shade round the boss and at the edges, where the bow falls away.
    let boss = (u - w / 2.0).hypot(v - h / 2.0);
    let mut k = 1.12 - 0.3 * ((u / w - 0.5) * 2.0).powi(2);
    k *= 1.0 - 0.45 * band(boss, 6.0, 0.5, 1.8);
    col = scale(col, k);
    // The iron: the rim, and the bands across.
    let rim_in = corner(u, v, w, h);
    let mut bands = iron(a, 0.4, 1650);
    let mut bound = 1.0 - smoothstep(2.1, 2.35, rim_in);
    let mut edge = (rim_in - 2.2).abs();
    let mut shadow = band(rim_in, 2.7, 0.2, 0.6);
    for at in BANDS {
        let d = (v - at * h).abs();
        bound = bound.max(1.0 - smoothstep(1.55, 1.75, d));
        edge = edge.min((d - 1.6).abs());
        shadow = shadow.max(band(v - at * h, 2.1, 0.2, 0.6));
        let du = (u - w / 2.0 + 3.6).rem_euclid(7.2) - 3.6;
        bands = rivet(bands, scale(IRON_COLOUR, 1.15), du, v - at * h, 0.75);
    }
    let along = (v + 3.4).rem_euclid(6.8) - 3.4;
    for side in [1.1, w - 1.1] {
        bands = rivet(bands, scale(IRON_COLOUR, 1.15), u - side, along, 0.6);
    }
    col = scale(col, 1.0 - 0.45 * shadow);
    // Rust run down the wood from the bands.
    for at in BANDS {
        let run = v - at * h - 1.6;
        let lane = smoothstep(0.55, 0.75, noise2(a.nx, a.ny, 60, 3, 1655));
        let wet = lane * smoothstep(0.0, 0.5, run) * (1.0 - smoothstep(3.0, 9.0, run));
        col = mix(col, scale(RUST, 0.75), 0.55 * wet);
    }
    let lit = worn(bands, a, edge, IRON_WORN, 1656);
    mix(col, lit, bound)
}

/// How far in from the edge of a `w` by `h` shield the point is, its
/// corners rounded off as the model's are.
fn corner(u: f32, v: f32, w: f32, h: f32) -> f32 {
    let round = 6.0;
    let dx = u.min(w - u);
    let dy = v.min(h - v);
    if dx < round && dy < round {
        round - (round - dx).hypot(round - dy)
    } else {
        dx.min(dy)
    }
}

/// The back of the shield: the bare planks, dark with old hands, two
/// battens nailed over them.
fn shield_back(a: &At) -> [f32; 3] {
    let mut col = scale(planks(a, 5.0, 1660), 0.68);
    for at in BANDS {
        let d = (a.v - at * a.h).abs();
        let batten = scale(OAK, 0.62 + 0.4 * noise2(a.nx, a.ny, 8, 90, 1665));
        col = scale(col, 1.0 - 0.5 * band(d, 1.6, 0.1, 0.8));
        col = mix(col, batten, 1.0 - smoothstep(1.2, 1.4, d));
        let du = (a.u + 2.4).rem_euclid(4.8) - 2.4;
        col = rivet(col, IRON_COLOUR, du, a.v - at * a.h, 0.5);
    }
    col
}

/// The blade on the flat from its point (t = 0) to the hilt: dull iron
/// ground to a paler edge down both sides, a shallow fuller, rust and
/// notches.
fn blade(a: &At) -> [f32; 3] {
    let across = (a.s() - 0.5).abs() * 2.0;
    let mut col = metal(a, [0.34, 0.34, 0.335], 0.0, 1670);
    let mut k = 0.9 + 0.12 * a.t();
    k *= 1.0 - 0.32 * band(across, 0.0, 0.1, 0.16) * smoothstep(0.22, 0.4, a.t());
    k *= 1.0 + 0.45 * smoothstep(0.62, 0.8, across);
    let notch =
        smoothstep(0.6, 0.72, noise2(a.nx, a.ny, 4, 60, 1675)) * smoothstep(0.78, 0.9, across);
    k *= 1.0 - 0.6 * notch;
    col = mix(
        col,
        scale(RUST, 0.8),
        0.65 * smoothstep(0.5, 0.72, fbm(a.nx, a.ny, 9, 3, 1676) + 0.18 * a.t()),
    );
    scale(col, k)
}

/// The grip: cord wound over wood, black with handling.
fn hilt(a: &At) -> [f32; 3] {
    let f = (a.v / 1.9 + a.s()).rem_euclid(1.0);
    let col = scale(SHOE, 0.6 + 0.7 * band(f, 0.5, 0.1, 0.4));
    scale(col, 0.85 + 0.3 * grit(a, 1680))
}

/// An elite's crest: horsehair dyed the red of rank, stiff with dirt, dark
/// at its roots along the bottom.
fn crest(a: &At) -> [f32; 3] {
    let hair = noise2(a.nx + 0.35 * a.ny, a.ny, 120, 6, 1690);
    let col = scale(RANK, 0.55 + 0.95 * hair);
    let col = mix(
        col,
        UMBER,
        0.45 * smoothstep(0.55, 0.75, fbm(a.nx, a.ny, 9, 3, 1691)),
    );
    scale(col, 1.12 - 0.55 * smoothstep(0.55, 1.0, a.t()))
}

/// The wight's skin.
pub fn wight_skin() -> Image {
    patched(&[
        Patch::new(SHIELD, false, shield),
        Patch::new(SHIELD_BACK, false, shield_back),
        Patch::new(SLEEVE, true, sleeve),
        Patch::new(MAIL, true, shirt),
        Patch::new(FACE, false, face),
        Patch::new(SCALP, false, scalp),
        Patch::new(BRIM, true, brim),
        Patch::new(HELM, true, helm),
        Patch::new(FOREARM, true, forearm),
        Patch::new(THIGH, true, thigh),
        Patch::new(SHIN, true, shin),
        Patch::new(CREST, false, crest),
        Patch::new(HAND, true, hand),
        Patch::new(FOOT, true, foot),
        Patch::new(BLADE, false, blade),
        Patch::new(HILT, true, hilt),
        Patch::new(IRON, true, |a| iron(a, 0.4, 1695)),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Rect; 17] = [
        SHIELD,
        SHIELD_BACK,
        SLEEVE,
        MAIL,
        FACE,
        SCALP,
        BRIM,
        HELM,
        FOREARM,
        THIGH,
        SHIN,
        CREST,
        HAND,
        FOOT,
        BLADE,
        HILT,
        IRON,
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

    #[test]
    fn its_flesh_is_grey_green_its_mail_rust_and_its_crest_red() {
        let img = wight_skin();
        let mean = |r: Rect, keep: &dyn Fn(f32, f32) -> bool| {
            let (mut sum, mut n) = ([0.0f32; 3], 0.0);
            for py in 0..SIZE {
                for px in 0..SIZE {
                    if let Some((s, t)) = r.inside(px as f32 * UNIT, py as f32 * UNIT)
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
            sum.map(|c| c / n)
        };
        // Dead flesh: green at least as strong as red, blue weakest, never
        // pale enough to be white.
        let skin = mean(FOREARM, &|_, t| t < 0.4);
        assert!(skin[1] > skin[0] - 0.02 && skin[2] < skin[1], "{skin:?}");
        assert!(skin[1] > 0.2 && skin[1] < 0.6, "{skin:?}");
        // The mail is brown, and darker than the skin.
        let mail = mean(MAIL, &|_, t| t < 0.5);
        assert!(mail[0] > 1.2 * mail[2] && mail[0] > mail[1], "{mail:?}");
        assert!(mail[1] < skin[1], "{mail:?}");
        // Wood on the shield, and iron round it: the rim greyer.
        let wood = mean(SHIELD, &|s, t| (s - 0.5).abs() < 0.3 && t > 0.3 && t < 0.4);
        let rim = mean(SHIELD, &|s, t| s < 0.04 && t > 0.2 && t < 0.8);
        assert!(wood[0] / wood[2] > rim[0] / rim[2], "{wood:?} {rim:?}");
        // The one accent is the red of rank.
        let crest = mean(CREST, &|_, _| true);
        assert!(crest[0] > 2.0 * crest[1] && crest[0] < 0.5, "{crest:?}");
        // The eyes are pale in dark sockets, so that they are seen over
        // the shield.
        let luma = |c: [f32; 3]| 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2];
        let [half, top, bottom] = FACE_SPAN;
        let [ex, ey, ew, _] = EYE;
        let near = |dx: f32, r: f32| {
            move |s: f32, t: f32| {
                let (x, y) = (half * (1.0 - 2.0 * s), top + (bottom - top) * t);
                (x - ex - dx).hypot(y - ey) < r
            }
        };
        let (eye, socket) = (
            luma(mean(FACE, &near(0.0, 0.003))),
            luma(mean(FACE, &near(0.62 * ew, 0.0025))),
        );
        assert!(eye > 3.0 * socket, "{eye} in {socket}");
    }
}
