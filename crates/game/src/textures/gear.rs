//! Painted detail for props, weapons and loot: one picture, cut into
//! patches that the models lay over their parts (see `models::kit`'s
//! `wrapped` and `projected`). Each patch's rectangle, and any measurement
//! its picture shares with a model, is a constant here that the model
//! uses too, so painter and model cannot drift apart.
//!
//! Patches are painted in their own fractions: `s` across (0 at the left)
//! and `t` down (0 at the top). Each paints a band a unit wide round
//! itself with its edge colours, so smoothing and mip levels never reach a
//! neighbour.

use std::f32::consts::PI;

use super::materials::{cells, contour, grit, iron_at, leather_at, patches, steel_at, timber_at};
use super::*;

// ---------------------------------------------------------------------------
// The patches.

/// A blade, both flats alike: `s` across from one edge to the other, `t`
/// from the point (0) down to the shoulder at the guard (1). Ground
/// bevels along both edges, a honed line with nicks, a fuller down the
/// middle, scratches, rust specks and old blood.
pub const BLADE: Rect = Rect::new(1.0, 1.0, 21.0, 127.0);
/// How far down the blade the fuller starts, as `t`.
pub const BLADE_FULLER: f32 = 0.36;
/// The fuller's half width, and the bevels' width, as fractions of `s`.
pub const BLADE_FULLER_HALF: f32 = 0.1;
pub const BLADE_BEVEL: f32 = 0.18;

/// An axe's bit, both cheeks alike: `s` from the edge (0) back to the eye
/// (1), `t` from the toe (0) down to the heel (1). A bright ground bevel to
/// [`AXE_BEVEL`], the rest black forged iron.
pub const AXE: Rect = Rect::new(23.0, 1.0, 59.0, 49.0);
pub const AXE_BEVEL: f32 = 0.3;

/// A leather thong wound round a grip, to wrap all the way round: `s` once
/// round, `t` from the top of the grip (0) to the bottom (1).
pub const GRIP: Rect = Rect::new(23.0, 51.0, 45.0, 83.0);
/// Turns of the thong from top to bottom.
const GRIP_TURNS: f32 = 10.0;
/// Turns of rag round the torch's head.
const RAG_TURNS: f32 = 6.0;

/// A parchment label with a drawn eye, to wrap part way round a vial.
pub const LABEL: Rect = Rect::new(23.0, 85.0, 45.0, 101.0);

/// A riveted helm, to wrap all the way round with its front in the middle:
/// `t` from the crown (0) to the rim (1). Four riveted ribs run from the
/// crown to a riveted brow band between [`HELM_BAND`]'s two `t`.
pub const HELM: Rect = Rect::new(23.0, 103.0, 73.0, 127.0);
pub const HELM_BAND: (f32, f32) = (0.52, 0.66);

/// A wall torch's stick and head, to wrap all the way round: `t` from the
/// top of the head (0) to the foot of the stick (1). Pitch-soaked rag down
/// to [`TORCH_RAG`], then charred and sooted wood.
pub const TORCH: Rect = Rect::new(47.0, 51.0, 63.0, 101.0);
pub const TORCH_RAG: f32 = 0.3;

/// The chest's front (and back) seen straight on, and its ends, from the
/// floor (`t` = 1) up to the seam (`t` = 0): boards between iron straps,
/// corner irons and rims, all riveted.
pub const CHEST_FRONT: Rect = Rect::new(65.0, 1.0, 127.0, 29.0);
pub const CHEST_END: Rect = Rect::new(65.0, 31.0, 91.0, 49.0);
/// The lock plate on the chest's front, with its keyhole.
pub const LOCK: Rect = Rect::new(93.0, 31.0, 109.0, 49.0);
/// The chest's lid unrolled: `s` across, `t` along its cross-section from
/// the front seam (0) over the top to the back seam (1) (see
/// [`chest_lid_t`]). Boards, the straps running over it, iron edges, the
/// hasp at the front and hinges at the back.
pub const CHEST_LID: Rect = Rect::new(65.0, 51.0, 127.0, 81.0);

/// A glass flask or vial, to wrap all the way round with its front in the
/// middle: `t` from the shoulder (0) to the base (1). Grey, for a tint to
/// colour: a painted highlight streak on the front left, murk in the
/// draught and a darker base.
pub const FLASK: Rect = Rect::new(75.0, 83.0, 91.0, 127.0);

/// A heater shield's face seen from above (point down the picture), over
/// the box [`SHIELD_BOX`]: an iron rim, chipped paint on boards, a cross.
pub const SHIELD: Rect = Rect::new(93.0, 83.0, 127.0, 127.0);

// ---------------------------------------------------------------------------
// Measurements shared with the models, in metres.

/// The chest's half width (x) and half depth (z), and the height of the
/// seam where its lid sits.
pub const CHEST_HALF: (f32, f32) = (0.28, 0.18);
pub const CHEST_SEAM: f32 = 0.25;
/// The two iron straps' inner and outer x, mirrored either side.
pub const CHEST_STRAP: (f32, f32) = (0.15, 0.19);
/// The corner irons' width, the iron band round the foot's height and the
/// iron rim round the seam (bottom, top).
pub const CHEST_CORNER: f32 = 0.03;
pub const CHEST_FOOT: f32 = 0.02;
pub const CHEST_RIM: (f32, f32) = (0.24, 0.262);
/// The lock plate: half width, bottom and top.
pub const CHEST_LOCK: (f32, f32, f32) = (0.045, 0.16, 0.262);
/// The handle on each end: bottom and top, and half its length.
pub const CHEST_HANDLE: (f32, f32, f32) = (0.165, 0.19, 0.05);
/// The lid's cross-section: heights and half depths, from the seam up.
pub const CHEST_LID_PROFILE: [(f32, f32); 4] = [
    (CHEST_SEAM, CHEST_HALF.1),
    (0.31, CHEST_HALF.1),
    (0.36, 0.145),
    (0.39, 0.075),
];

/// The shield's outline (x, z), point towards +z, and the box (min x, min
/// z, max x, max z) its patch spans.
pub const SHIELD_OUTLINE: [(f32, f32); 9] = [
    (-0.14, -0.16),
    (0.14, -0.16),
    (0.146, -0.06),
    (0.132, 0.04),
    (0.092, 0.122),
    (0.0, 0.2),
    (-0.092, 0.122),
    (-0.132, 0.04),
    (-0.146, -0.06),
];
pub const SHIELD_BOX: (f32, f32, f32, f32) = (-0.146, -0.16, 0.146, 0.2);
/// Where the shield's boss sits (x, z).
pub const SHIELD_BOSS: (f32, f32) = (0.0, -0.058);

/// The lid's cross-section as one path (y, z) from the front seam over
/// the top to the back seam.
fn lid_path() -> [(f32, f32); 8] {
    let p = CHEST_LID_PROFILE;
    [
        (p[0].0, -p[0].1),
        (p[1].0, -p[1].1),
        (p[2].0, -p[2].1),
        (p[3].0, -p[3].1),
        (p[3].0, p[3].1),
        (p[2].0, p[2].1),
        (p[1].0, p[1].1),
        (p[0].0, p[0].1),
    ]
}

/// How long the lid's cross-section is, seam to seam.
pub fn chest_lid_length() -> f32 {
    lid_path()
        .windows(2)
        .map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1))
        .sum()
}

/// Where the point at height `y` and depth `z` falls along the lid's
/// cross-section, as a fraction from the front seam (0) to the back (1):
/// the `t` of [`CHEST_LID`].
pub fn chest_lid_t(y: f32, z: f32) -> f32 {
    let mut best = (f32::MAX, 0.0);
    let mut start = 0.0;
    for w in lid_path().windows(2) {
        let (a, b) = (w[0], w[1]);
        let d = (b.0 - a.0, b.1 - a.1);
        let len = d.0.hypot(d.1);
        let u = (((y - a.0) * d.0 + (z - a.1) * d.1) / (len * len)).clamp(0.0, 1.0);
        let dist = (y - a.0 - u * d.0).hypot(z - a.1 - u * d.1);
        if dist < best.0 - 1e-6 {
            best = (dist, start + u * len);
        }
        start += len;
    }
    best.1 / start
}

// ---------------------------------------------------------------------------
// Painting helpers.

/// Grit and noise density for the chest's patches: texture units per
/// metre, as the chest's finishes are laid at.
const CHEST_UNITS: f32 = 256.0;
/// The chest's iron, painted in: the chest wears the gear sheet untinted.
const CHEST_IRON: [f32; 3] = [0.85, 0.83, 0.8];
/// Raw [`steel_at`] runs a little darker than the steel finish.
const STEEL_LIFT: f32 = 1.12;
/// Tarnished brass: steel tinted, as the old brass fittings were.
const BRASS: [f32; 3] = [0.66, 0.5, 0.26];
/// Old blood, dried dark brown-red.
const DRIED: [f32; 3] = [0.2, 0.065, 0.045];
/// The palette's blood red, as paint.
const BLOOD_PAINT: [f32; 3] = [0.45, 0.1, 0.075];

fn tinted(c: [f32; 3], t: [f32; 3]) -> [f32; 3] {
    [c[0] * t[0], c[1] * t[1], c[2] * t[2]]
}

/// The shade a domed rivet head of radius `r` throws at offset (`dx`,
/// `dy`) from its centre (picture space, y down), lit from the upper
/// left: lit on its dome, a shadow off its lower right. 1 away from it.
fn stud(dx: f32, dy: f32, r: f32) -> f32 {
    let d = dx.hypot(dy) / r;
    let (nx, ny) = (dx / r, dy / r);
    if d < 1.0 {
        let nz = (1.0 - d * d).sqrt();
        let lit = (-0.45 * nx - 0.55 * ny + 0.7 * nz).max(0.0);
        0.4 + 1.0 * lit + 0.35 * (1.0 - smoothstep(0.0, 0.35, (nx + 0.35).hypot(ny + 0.4)))
    } else {
        let side = ((0.6 * nx + 0.8 * ny) / d).max(0.0);
        1.0 - 0.55 * side * (1.0 - smoothstep(1.0, 1.5, d))
    }
}

/// The nearest of a row of rivets `pitch` apart along one axis, offset by
/// `phase`: the offset from it.
fn nearest(v: f32, pitch: f32, phase: f32) -> f32 {
    let k = ((v - phase) / pitch).round();
    v - (phase + k * pitch)
}

/// Shading for the edges of a raised plate, lit from the upper left:
/// distances in to its left, right, top and bottom edges, `w` the bevel.
fn edges(dl: f32, dr: f32, dt: f32, db: f32, w: f32) -> f32 {
    let lit = 1.0 - smoothstep(0.0, w, dt.min(dl).max(0.0));
    let shade = 1.0 - smoothstep(0.0, w, db.min(dr).max(0.0));
    1.0 + 0.4 * lit - 0.5 * shade
}

/// Iron on a prop at (`x`, `y`) in texture units, a little darker and
/// rustier than bare iron.
fn prop_iron(x: f32, y: f32, seed: u32) -> [f32; 3] {
    tinted(iron_at(x, y, seed), CHEST_IRON)
}

/// Weathered oak for props: the timber at half the finish's scale, so its
/// grain is broad and calm, drawn half way to one medium warm brown.
fn oak(a: f32, b: f32, across: f32, half: f32, id: u32, seed: u32) -> [f32; 3] {
    const OAK: [f32; 3] = [0.4, 0.3, 0.2];
    let raw = timber_at(a * 0.5, b * 0.5, across * 0.5, half * 0.5, id, seed);
    mix(raw, OAK, 0.5)
}

// ---------------------------------------------------------------------------
// The weapons.

/// A few small spatters of old blood at (`x`, `y`), 0..1: `chance` of
/// each cell of a fine scatter holding one.
fn spatter(x: f32, y: f32, seed: u32, chance: f32) -> f32 {
    let spot = cells(x, y, 34, seed);
    if rand(spot.id, 0, seed) >= chance {
        return 0.0;
    }
    let size = 0.08 + 0.1 * rand(spot.id, 1, seed);
    // Ragged at the edge, as dried drops are.
    let ragged = size * (1.0 + 0.5 * (noise(x, y, 128, seed ^ 1) - 0.5));
    1.0 - smoothstep(ragged * 0.7, ragged, spot.f1)
}

fn blade(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    // Mid-grey steel, polished along the blade.
    let col = scale(steel_at(y * 1.5, x * 1.5, 201), 0.82);
    let e = s.min(1.0 - s);
    let side = if s < 0.5 { 0 } else { 1 };
    // The bevel's shoulder wanders a little, as hand grinding does.
    let shoulder = BLADE_BEVEL + 0.012 * (noise(y, side as f32 * 40.0, 24, 203) - 0.5);
    let mut k = 1.0;
    if e < shoulder {
        // Ground bevel: scored by the stone across the blade.
        let score = noise2(x, y + 0.35 * x, 3, 110, 204);
        k *= 1.04 + 0.12 * (score - 0.5);
        // The honed edge: a thin brighter line, nicked here and there.
        let bite = smoothstep(0.72, 0.9, noise(t * 300.0, side as f32 * 50.0, 128, 205));
        let depth = 0.07 * bite;
        if e < depth {
            k *= 0.7;
        } else if e < depth + 0.03 {
            k *= 1.35;
        }
        // The shoulder line: a faint crease.
        k *= 1.0 - 0.15 * (1.0 - smoothstep(0.0, 0.02, shoulder - e));
    }
    // The fuller: a groove from BLADE_FULLER to the shoulder, rounded at
    // its top, a shade darker, lit on its far wall.
    let c = (s - 0.5) / BLADE_FULLER_HALF;
    let along = (t - BLADE_FULLER) / 0.06;
    let reach = if along < 1.0 {
        (1.0 - (along - 1.0).powi(2)).max(0.0).sqrt()
    } else {
        1.0
    };
    let inside = if along > 0.0 && t < 0.985 {
        1.0 - smoothstep(reach - 0.15, reach, c.abs())
    } else {
        0.0
    };
    k *= 1.0 - inside * (0.2 - 0.1 * c);
    let mut col = scale(col, k);
    // A little grime in the fuller.
    let foul = patches(x, y, 16, 0.6, 206);
    col = mix(col, [0.25, 0.2, 0.16], 0.3 * foul * inside);
    // A few small spatters of old blood towards the point.
    let b = spatter(x, y, 207, 0.3) * (1.0 - smoothstep(0.15, 0.4, t));
    col = mix(col, DRIED, 0.85 * b);
    // The shoulder at the guard is left rough from the forge.
    mix(
        col,
        scale(iron_at(x * 2.0, y * 2.0, 209), 1.3),
        smoothstep(0.975, 1.0, t),
    )
}

fn axe(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let g = grit(x, y, 211);
    let shoulder = AXE_BEVEL + 0.025 * (noise(x, y, 12, 212) - 0.5) + 0.015 * g;
    let col = if s < shoulder {
        // Ground steel, scored by the stone from the edge back.
        let mut col = scale(steel_at(x * 2.0, y * 2.0, 213), STEEL_LIFT);
        let score = noise2(x, y, 3, 120, 214);
        let mut k = 1.04 + 0.2 * (score - 0.5);
        let bite = smoothstep(0.72, 0.9, noise(t * 200.0, 7.0, 128, 215));
        let depth = 0.06 * bite;
        if s < depth {
            k *= 0.5;
        } else if s < depth + 0.04 {
            k *= 1.12;
        }
        // Darker towards the shoulder, where the grinding stopped.
        k *= 1.0 - 0.25 * smoothstep(shoulder - 0.08, shoulder, s);
        col = scale(col, k);
        let b = spatter(x, y, 216, 0.35) * (1.0 - smoothstep(0.0, 0.2, s));
        mix(col, DRIED, 0.85 * b)
    } else {
        // Black forged iron, hammer marked, scaled and rusting towards
        // the eye; a hard dark line where the grinding met the scale.
        let mut col = scale(iron_at(x * 2.5, y * 2.5, 218), 0.8);
        let line = 1.0 - smoothstep(0.0, 0.03, s - shoulder);
        col = scale(col, 1.0 - 0.5 * line);
        let eye = smoothstep(0.75, 1.0, s);
        mix(
            col,
            [0.17, 0.1, 0.06],
            0.5 * eye * smoothstep(0.4, 0.6, noise(x, y, 24, 219) + 0.2 * g),
        )
    };
    col
}

fn grip(s: f32, t: f32, _x: f32, _y: f32) -> [f32; 3] {
    // The thong advances one width each turn, so the picture's left and
    // right edges meet round the back.
    let q = t * GRIP_TURNS + s;
    let f = q - q.floor();
    let round = (f * PI).sin().max(0.0).powf(0.6);
    let mut k = 0.5 + 0.65 * round;
    // Where the next turn tucks over this one: a dark crease.
    k *= 1.0 - 0.6 * (1.0 - smoothstep(0.0, 0.14, f));
    // Leather laid round the grip, so it too meets itself at the back.
    let col = leather_at(s * S, t * GRIP.height() * 3.0, 221);
    // Polished dark where the hand holds.
    let held = smoothstep(0.15, 0.35, t) * (1.0 - smoothstep(0.7, 0.9, t));
    scale(col, k * (1.0 - 0.15 * held) * 0.95)
}

fn label(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let g = grit(x, y, 231);
    let (wx, wy) = warp(x, y, 6.0, 232);
    let stain = smoothstep(0.52, 0.7, fbm(wx, wy, 8, 4, 233) + 0.1 * g);
    let mut col = mix(BONE, OCHRE, 0.15 + 0.6 * stain);
    // Soiled, frayed edges.
    let e = s.min(1.0 - s).min(t.min(1.0 - t) * 0.7);
    col = scale(col, 0.55 + 0.45 * smoothstep(0.0, 0.08 + 0.04 * g, e));
    // An inked border and an eye: an almond outline and its pupil.
    let ink = [0.12, 0.09, 0.07];
    let border = 1.0 - smoothstep(0.0, 0.025, (e - 0.1).abs());
    let (ex, ey) = ((s - 0.5) * 2.0, (t - 0.5) * 2.0);
    let almond = ey.abs() - 0.42 * (1.0 - ex * ex).max(0.0);
    let outline =
        (1.0 - smoothstep(0.0, 0.09, almond.abs())) * (1.0 - smoothstep(0.85, 0.95, ex.abs()));
    let pupil = 1.0 - smoothstep(0.15, 0.22, ex.hypot(ey * 0.9));
    let faded = 0.75 + 0.25 * noise(x, y, 64, 234);
    col = mix(col, ink, faded * border.max(outline).max(pupil));
    scale(col, 1.0 + 0.15 * g)
}

// ---------------------------------------------------------------------------
// Props.

fn torch(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let g = grit(x, y, 241);
    if t < TORCH_RAG {
        // Rag wound round the head, soaked in pitch and charred to black
        // at the top, a paler unburnt edge peeping out below.
        let q = t / TORCH_RAG * RAG_TURNS + s;
        let f = q - q.floor();
        let round = (f * PI).sin().max(0.0).powf(0.5);
        let weave = 0.75 + 0.5 * noise2(x, y, 64, 128, 242);
        let burnt = 1.0 - smoothstep(0.0, TORCH_RAG * 0.8, t);
        let pale =
            smoothstep(TORCH_RAG * 0.75, TORCH_RAG, t) * smoothstep(0.5, 0.6, noise(x, y, 16, 243));
        let base = mix([0.13, 0.09, 0.06], [0.05, 0.04, 0.035], burnt);
        let col = mix(base, [0.4, 0.3, 0.19], 0.75 * pale);
        // A dark tuck where each turn laps the last.
        let tuck = 1.0 - 0.7 * (1.0 - smoothstep(0.0, 0.18, f));
        scale(col, (0.4 + 0.8 * round) * tuck * weave * (1.0 + 0.5 * g))
    } else {
        // The stick: rough wood with the grain along it, charred into
        // cracked black blocks below the rag and sooted further down.
        let wood = tinted(
            timber_at(y * 3.0, x * 3.0, (s - 0.5) * 20.0, 10.0, 7, 244),
            [0.72, 0.6, 0.46],
        );
        let char = 1.0 - smoothstep(TORCH_RAG, TORCH_RAG + 0.22 + 0.06 * noise(x, y, 16, 245), t);
        let c = cells(x * 2.0, y * 3.0, 40, 246);
        let block = 0.1 + 0.06 * rand(c.id, 0, 246) + 0.04 * g;
        let crack = 1.0 - smoothstep(0.0, 0.1, c.f2 - c.f1);
        let charcoal = scale([0.16, 0.14, 0.13], block / 0.16 * (1.0 - 0.7 * crack));
        let soot = 0.6 * (1.0 - smoothstep(TORCH_RAG, TORCH_RAG + 0.45, t));
        // Glints of ash grey on the char's blocks.
        let ash = smoothstep(0.75, 0.9, noise(x * 3.0, y * 3.0, 64, 247)) * (1.0 - crack);
        let charcoal = mix(charcoal, [0.3, 0.29, 0.27], 0.5 * ash);
        mix(scale(wood, 1.0 - soot), charcoal, char)
    }
}

/// What the chest's front (or, without `straps`, its end) shows at `xm`
/// across from its middle and `ym` up from the floor: iron, and how far in
/// from each edge of its plate, or wood.
enum Face {
    Wood,
    Iron { dl: f32, dr: f32, dt: f32, db: f32 },
}

fn chest_part(xm: f32, ym: f32, half: f32, straps: bool) -> Face {
    let (s0, s1) = CHEST_STRAP;
    let ax = xm.abs();
    let top = CHEST_SEAM.min(CHEST_RIM.1);
    if ym > CHEST_RIM.0 {
        return Face::Iron {
            dl: 1.0,
            dr: 1.0,
            dt: top - ym,
            db: ym - CHEST_RIM.0,
        };
    }
    if ym < CHEST_FOOT {
        return Face::Iron {
            dl: 1.0,
            dr: 1.0,
            dt: CHEST_FOOT - ym,
            db: ym,
        };
    }
    let (dt, db) = (CHEST_RIM.0 - ym, ym - CHEST_FOOT);
    if ax > half - CHEST_CORNER {
        let inner = ax - (half - CHEST_CORNER);
        return if xm > 0.0 {
            Face::Iron {
                dl: inner,
                dr: 1.0,
                dt,
                db,
            }
        } else {
            Face::Iron {
                dl: 1.0,
                dr: inner,
                dt,
                db,
            }
        };
    }
    if straps && (s0..=s1).contains(&ax) {
        let (a, b) = (ax - s0, s1 - ax);
        let (dl, dr) = if xm > 0.0 { (a, b) } else { (b, a) };
        return Face::Iron {
            dl,
            dr,
            dt: 1.0,
            db: 1.0,
        };
    }
    Face::Wood
}

/// Boards running across between riveted iron, for the chest's front and
/// (without `straps`) its ends: `xm` across from the middle, `ym` up from
/// the floor, `half` the face's half width.
fn chest_face(xm: f32, ym: f32, half: f32, straps: bool, seed: u32) -> [f32; 3] {
    let (x, y) = (xm * CHEST_UNITS, ym * CHEST_UNITS);
    match chest_part(xm, ym, half, straps) {
        Face::Iron { dl, dr, dt, db } => {
            let mut k = edges(dl, dr, dt, db, 0.004);
            // Rivets down the uprights and along the bands.
            let ax = xm.abs();
            let r = 0.0055;
            if ym > CHEST_RIM.0 || ym < CHEST_FOOT {
                let mid = if ym < CHEST_FOOT {
                    CHEST_FOOT / 2.0
                } else {
                    (CHEST_RIM.0 + CHEST_SEAM) / 2.0
                };
                k *= stud(nearest(xm, 0.07, 0.035), mid - ym, r * 0.8);
            } else {
                let centre = if ax > half - CHEST_CORNER {
                    half - CHEST_CORNER / 2.0
                } else {
                    (CHEST_STRAP.0 + CHEST_STRAP.1) / 2.0
                };
                k *= stud(ax - centre, -nearest(ym, 0.05, 0.045), r);
            }
            scale(prop_iron(x, y, seed), k)
        }
        Face::Wood => {
            // Two broad boards between the foot and the rim.
            let span = CHEST_RIM.0 - CHEST_FOOT;
            let b = ((ym - CHEST_FOOT) / span * 2.0).clamp(0.0, 1.999);
            let board = b.floor();
            let across = (b - board - 0.5) * span / 2.0 * CHEST_UNITS;
            let half_board = span / 4.0 * CHEST_UNITS;
            let mut col = oak(
                x + 40.0 * board,
                y,
                -across,
                half_board,
                board as u32 + seed,
                301,
            );
            // A visible gap between the boards, their edges rounded.
            let edge = half_board - across.abs();
            let gap = 0.8 + 0.6 * noise(x, y, 40, 302);
            col = scale(col, 1.0 - 0.2 * (1.0 - smoothstep(gap, gap + 3.0, edge)));
            col = mix(col, SOOT, 0.9 * (1.0 - smoothstep(gap, gap + 0.5, edge)));
            // Darker into the corners and against the iron, and in its
            // shadow to the lower right.
            let ax = xm.abs();
            let mut near = (half - CHEST_CORNER - ax)
                .min(ym - CHEST_FOOT)
                .min(CHEST_RIM.0 - ym);
            if straps {
                near = near.min((ax - CHEST_STRAP.1).abs().min((CHEST_STRAP.0 - ax).abs()));
            }
            col = scale(
                col,
                1.0 - 0.3 * (1.0 - smoothstep(0.0, 0.035, near.max(0.0))),
            );
            let o = 0.006;
            let shadow = match chest_part(xm - o, ym + o, half, straps) {
                Face::Iron { .. } => 1.0,
                Face::Wood => 0.0,
            };
            col = mix(col, SOOT, 0.2 * patches(x, y, 6, 0.62, 304));
            scale(col, 1.0 - 0.4 * shadow)
        }
    }
}

fn chest_front(s: f32, t: f32, _x: f32, _y: f32) -> [f32; 3] {
    let half = CHEST_HALF.0;
    chest_face(
        s * 2.0 * half - half,
        (1.0 - t) * CHEST_SEAM,
        half,
        true,
        310,
    )
}

fn chest_end(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let half = CHEST_HALF.1;
    let (zm, ym) = (s * 2.0 * half - half, (1.0 - t) * CHEST_SEAM);
    let col = chest_face(zm, ym, half, false, 320);
    // The handle's back plate, riveted at its ends.
    let (h0, h1, hl) = CHEST_HANDLE;
    let (pw, py0, py1) = (hl + 0.018, h0 - 0.012, h1 + 0.012);
    if zm.abs() < pw && (py0..=py1).contains(&ym) {
        let k = edges(zm + pw, pw - zm, py1 - ym, ym - py0, 0.003)
            * stud(zm.abs() - (pw - 0.009), (h0 + h1) / 2.0 - ym, 0.005);
        return scale(prop_iron(x * 3.0, y * 3.0, 321), k);
    }
    col
}

fn lock(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let (hw, y0, y1) = CHEST_LOCK;
    let (xm, ym) = (s * 2.0 * hw - hw, y1 - t * (y1 - y0));
    let g = grit(x, y, 331);
    let mut col = tinted(scale(steel_at(x * 3.0, y * 3.0, 332), STEEL_LIFT), BRASS);
    let mut k = edges(xm + hw, hw - xm, y1 - ym, ym - y0, 0.004);
    // Rivets in the corners.
    for (cx, cy) in [(-1.0, 1.0), (1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        let (rx, ry) = (
            cx * (hw - 0.01),
            if cy > 0.0 { y1 - 0.012 } else { y0 + 0.01 },
        );
        k *= stud(xm - rx, ry - ym, 0.0055);
    }
    // A raised escutcheon round the keyhole, worn bright, then the hole.
    let (kx, ky) = (0.0, 0.215);
    let d = (xm - kx).hypot(ym - ky);
    let plate = 1.0 - smoothstep(0.019, 0.021, d);
    k *= 1.0 + 0.25 * plate * (1.0 - smoothstep(0.0, 0.02, d))
        - 0.3 * contour(0.5 + (d - 0.02) * 20.0, 0.0, 0.05);
    let hole = (1.0 - smoothstep(0.0075, 0.0095, d)) + {
        let slot = xm.abs() < 0.0045 - (ky - ym) * 0.05 && ym < ky && ym > ky - 0.025;
        if slot { 1.0 } else { 0.0 }
    };
    // Grime in the recesses and verdigris-dark tarnish.
    let tarnish = smoothstep(0.5, 0.65, fbm(x, y, 12, 3, 333) + 0.15 * g);
    col = mix(col, [0.2, 0.16, 0.09], 0.45 * tarnish);
    col = scale(col, k);
    mix(col, [0.02, 0.02, 0.025], hole.min(1.0))
}

fn chest_lid(s: f32, t: f32, _x: f32, _y: f32) -> [f32; 3] {
    let half = CHEST_HALF.0;
    let len = chest_lid_length();
    let xm = s * 2.0 * half - half;
    let u = t * len;
    let (x, y) = (xm * CHEST_UNITS, u * CHEST_UNITS);
    let ax = xm.abs();
    let (s0, s1) = CHEST_STRAP;
    let band = 0.018;
    // Each face of the lid is a board, the top two.
    let path = lid_path();
    let mut starts = [0.0f32; 8];
    for i in 1..8 {
        let (a, b) = (path[i - 1], path[i]);
        starts[i] = starts[i - 1] + (b.0 - a.0).hypot(b.1 - a.1);
    }
    let mut face = 0;
    while face < 6 && u > starts[face + 1] {
        face += 1;
    }
    let (f0, f1) = (starts[face], starts[face + 1]);
    let (mut lo, mut hi, mut id) = (f0, f1, face as u32);
    if face == 3 {
        let mid = (f0 + f1) / 2.0;
        if u < mid {
            hi = mid;
        } else {
            lo = mid;
            id = 9;
        }
    }
    let hinge = u > len - 0.075;
    let hasp = ax < CHEST_LOCK.0 && u < 0.065;
    let strap_w = if hinge { 0.012 } else { 0.0 };
    let on_strap = ax > s0 - strap_w && ax < s1 + strap_w;
    let on_band = u < band || u > len - band;
    if hasp {
        // The hasp: a brass flap riveted at its top with a loop at its foot.
        let hw = CHEST_LOCK.0;
        let mut col = tinted(scale(steel_at(x * 3.0, y * 3.0, 341), STEEL_LIFT), BRASS);
        let k = edges(xm + hw, hw - xm, u, 0.065 - u, 0.004)
            * stud(xm.abs() - 0.025, u - 0.052, 0.0055)
            * (1.0 - 0.6 * contour(0.5 + (xm.hypot(u - 0.014) - 0.01) * 25.0, 0.0, 0.06));
        col = mix(
            col,
            [0.2, 0.16, 0.09],
            0.4 * smoothstep(0.5, 0.65, fbm(x, y, 12, 3, 342)),
        );
        return scale(col, k);
    }
    if on_strap || on_band {
        let mut k = 1.0;
        if on_strap {
            let (a, b) = (ax - (s0 - strap_w), s1 + strap_w - ax);
            let (dl, dr) = if xm > 0.0 { (a, b) } else { (b, a) };
            k *= edges(dl, dr, 1.0, 1.0, 0.004);
            let centre = (s0 + s1) / 2.0;
            k *= stud(ax - centre, nearest(u, 0.06, 0.03), 0.0055);
            if hinge {
                // The hinge's knuckle at the back edge: a rolled barrel.
                let r = (u - (len - 0.012)) / 0.012;
                if r > -1.0 {
                    k *= 0.55 + 0.7 * (1.0 - r * r).max(0.0).sqrt() * (1.0 - 0.4 * r);
                }
                k *= stud(ax - centre, u - (len - 0.055), 0.006);
            }
        } else {
            let dt = if u < band { u } else { len - u };
            k *= edges(1.0, 1.0, dt, band - dt, 0.004);
            k *= stud(
                nearest(xm, 0.07, 0.035),
                (if u < band {
                    band / 2.0
                } else {
                    len - band / 2.0
                }) - u,
                0.0045,
            );
        }
        return scale(prop_iron(x, y, 343), k);
    }
    // Wood: boards running across, the grain along X.
    let across = (u - (lo + hi) / 2.0) * CHEST_UNITS;
    let half_board = (hi - lo) / 2.0 * CHEST_UNITS;
    let mut col = oak(x + 30.0 * id as f32, y, across, half_board, id + 50, 344);
    let edge = half_board - across.abs();
    col = mix(col, SOOT, 0.85 * (1.0 - smoothstep(0.5, 1.1, edge)));
    col = scale(col, 1.0 - 0.2 * (1.0 - smoothstep(0.5, 3.0, edge)));
    // Darker against the straps and the edge bands.
    let near = (ax - s1)
        .abs()
        .min((s0 - ax).abs())
        .min(u - band)
        .min(len - band - u)
        .max(0.0);
    col = mix(col, SOOT, 0.2 * patches(x, y, 6, 0.62, 346));
    scale(col, 1.0 - 0.3 * (1.0 - smoothstep(0.0, 0.03, near)))
}

// ---------------------------------------------------------------------------
// Loot.

fn helm(s: f32, t: f32, _x: f32, _y: f32) -> [f32; 3] {
    // Dark worn steel round the dome (tiling round, so the back closes),
    // dented.
    let (sx, sy) = (s * S, t * 40.0);
    let mut col = scale(steel_at(sx, sy * 2.0, 351), 0.9);
    let g = grit(sx, sy, 352);
    let dent = cells(sx, sy, 10, 353);
    let mut k =
        1.0 + 0.12 * (0.6 * dent.off.0 + 0.8 * dent.off.1) * (1.0 - smoothstep(0.2, 0.5, dent.f1));
    let (b0, b1) = HELM_BAND;
    // Four ribs from the crown to the band, on the diagonals, and the
    // nasal down the front below it.
    let rib = nearest(s, 0.25, 0.125);
    let rib_w = 0.022;
    let nasal = s - 0.5;
    let iron = scale(iron_at(sx, sy * 2.0, 354), 1.25);
    if t < b0 && rib.abs() < rib_w {
        k *= edges(rib + rib_w, rib_w - rib, 1.0, 1.0, 0.006);
        k *= stud(rib * 2.4, nearest(t, 0.12, 0.08) * 0.8, 0.018);
        col = iron;
    } else if (b0..=b1).contains(&t) {
        // The brow band, riveted all the way round.
        k *= edges(1.0, 1.0, t - b0, b1 - t, 0.02);
        k *= stud(
            nearest(s, 1.0 / 20.0, 0.0) * 2.4,
            (t - (b0 + b1) / 2.0) * 0.8,
            0.018,
        );
        col = iron;
    } else if t > b1 && nasal.abs() < 0.022 {
        k *= edges(nasal + 0.022, 0.022 - nasal, 1.0, 1.0, 0.006);
        k *= stud(nasal * 2.4, nearest(t, 0.13, b1 + 0.09) * 0.8, 0.016);
        col = iron;
    } else if t > b1 {
        // The rim below the band, rolled at its edge.
        k *= 1.0 - 0.5 * smoothstep(0.93, 1.0, t);
    }
    // Rust in the seams, as a speckle.
    let by_rib = if t < b0 {
        1.0 - smoothstep(rib_w, rib_w + 0.03, rib.abs())
    } else {
        0.0
    };
    let seam = by_rib + 1.0 - smoothstep(0.0, 0.05, (t - b0).abs().min((t - b1).abs()));
    let rust = smoothstep(0.62, 0.68, noise(sx, sy * 3.0, 128, 355) + 0.1 * g) * seam.min(1.0);
    col = mix(col, [0.28, 0.15, 0.1], 0.35 * rust);
    scale(col, k)
}

/// Signed distance inside the shield's outline (positive inside).
fn shield_inside(x: f32, z: f32) -> f32 {
    let p = SHIELD_OUTLINE;
    // Wound with the inside on each edge's left, seen with x right and z
    // up the picture.
    let mut d = f32::MAX;
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        let (ex, ez) = (b.0 - a.0, b.1 - a.1);
        let len = ex.hypot(ez);
        let side = (ex * (z - a.1) - ez * (x - a.0)) / len;
        d = d.min(side);
    }
    d
}

fn shield(s: f32, t: f32, _x: f32, _y: f32) -> [f32; 3] {
    let (x0, z0, x1, z1) = SHIELD_BOX;
    let (xm, zm) = (x0 + s * (x1 - x0), z0 + t * (z1 - z0));
    // The outline goes round anticlockwise with z down the picture, so
    // flip the sign if need be: the middle must be inside.
    let flip = if shield_inside(0.0, 0.0) < 0.0 {
        -1.0
    } else {
        1.0
    };
    let d = flip * shield_inside(xm, zm);
    let (gx, gy) = (xm * 400.0, zm * 400.0);
    let g = grit(gx, gy, 361);
    let rim = 0.015;
    if d < rim {
        // The iron rim, riveted.
        let along = (xm.atan2(zm - 0.02) / TAU + 0.5) * 22.0;
        let k = edges(d, rim - d, d, rim - d, 0.004)
            * stud((along - along.round()) * 0.045, d - rim / 2.0, 0.0045);
        return scale(prop_iron(gx, gy, 362), k * 0.8);
    }
    // Boards running down the shield under chipped paint: a dull ochre
    // field with a blood-red cross.
    let plank = ((xm + 0.15) / 0.075).floor();
    let across = ((xm + 0.15) / 0.075 - plank - 0.5) * 0.075 * 400.0;
    let wood = oak(gy, gx, across, 15.0, plank as u32, 363);
    let cross = (xm.abs() < 0.017 && zm > -0.125 && zm < 0.155)
        || (zm > -0.075 && zm < -0.041 && xm.abs() < 0.105);
    let paint = if cross {
        scale(BLOOD_PAINT, 0.65)
    } else {
        [0.3, 0.25, 0.17]
    };
    // Worn: faded in patches, and chipped back to the wood in broad flakes,
    // most of all near the rim.
    let paint = scale(paint, 0.88 + 0.12 * fbm(gx, gy, 4, 3, 364) + 0.06 * g);
    let worn = 0.25 * (1.0 - smoothstep(rim, rim + 0.03, d));
    let chipped = patches(gx, gy, 5, 0.6 - worn, 366);
    let mut col = mix(paint, wood, chipped);
    // Seams between the boards, and grime against the rim.
    let edge = 15.0 - across.abs();
    col = mix(col, SOOT, 0.6 * (1.0 - smoothstep(0.3, 0.9, edge)));
    col = scale(col, 1.0 - 0.4 * (1.0 - smoothstep(rim, rim + 0.012, d)));
    col
}

fn flask(s: f32, t: f32, _x: f32, _y: f32) -> [f32; 3] {
    // Murk in the glass and the draught, tiling round.
    let (sx, sy) = (s * S, t * 60.0);
    let g = grit(sx, sy, 371);
    let mut k = 0.45 + 0.08 * (fbm(sx, sy, 6, 3, 372) - 0.5) + 0.04 * g;
    // The highlight: a soft-edged streak down the front left, brightest
    // high up, and a faint second one on the right.
    let streak = (1.0 - smoothstep(0.012, 0.03, (s - 0.39).abs()))
        * smoothstep(0.08, 0.22, t)
        * (1.0 - smoothstep(0.55, 0.8, t));
    let glint = (1.0 - smoothstep(0.006, 0.018, (s - 0.62).abs()))
        * smoothstep(0.2, 0.3, t)
        * (1.0 - smoothstep(0.45, 0.6, t));
    k += 0.5 * streak * (1.0 - 0.4 * t) + 0.18 * glint;
    // Darker towards the base, where the light goes through most of it.
    k *= 1.0 - 0.5 * smoothstep(0.75, 1.0, t);
    [k, k, k]
}

// ---------------------------------------------------------------------------
// The sheet.

type Painter = fn(f32, f32, f32, f32) -> [f32; 3];

/// Every patch with its painter.
const PATCHES: [(Rect, Painter); 12] = [
    (BLADE, blade),
    (AXE, axe),
    (GRIP, grip),
    (LABEL, label),
    (HELM, helm),
    (TORCH, torch),
    (CHEST_FRONT, chest_front),
    (CHEST_END, chest_end),
    (LOCK, lock),
    (CHEST_LID, chest_lid),
    (SHIELD, shield),
    (FLASK, flask),
];

/// Painted detail for props, weapons and loot, cut into [`PATCHES`] on a
/// dark ground.
pub fn gear() -> Image {
    paint(|x, y| {
        for (r, painter) in PATCHES {
            // A unit's band round each patch takes its edge colours.
            if x >= r.x0 - 1.0 && x <= r.x1 + 1.0 && y >= r.y0 - 1.0 && y <= r.y1 + 1.0 {
                let (cx, cy) = (x.clamp(r.x0, r.x1), y.clamp(r.y0, r.y1));
                return painter((cx - r.x0) / r.width(), (cy - r.y0) / r.height(), cx, cy);
            }
        }
        scale(SLATE, 0.4)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patches_stay_on_the_sheet_and_apart() {
        for (i, (a, _)) in PATCHES.iter().enumerate() {
            assert!(a.x0 >= 1.0 && a.y0 >= 1.0 && a.x1 <= S - 1.0 && a.y1 <= S - 1.0);
            assert!(a.width() > 8.0 && a.height() > 8.0);
            for (b, _) in &PATCHES[i + 1..] {
                // At least a two-unit gutter between any two.
                let apart = a.x1 + 2.0 <= b.x0
                    || b.x1 + 2.0 <= a.x0
                    || a.y1 + 2.0 <= b.y0
                    || b.y1 + 2.0 <= a.y0;
                assert!(apart, "{a:?} and {b:?} overlap");
            }
        }
    }

    #[test]
    fn the_lid_unrolls_from_front_to_back() {
        let len = chest_lid_length();
        assert!((len - 0.544).abs() < 0.01, "{len}");
        let p = CHEST_LID_PROFILE;
        assert!(chest_lid_t(p[0].0, -p[0].1).abs() < 1e-4);
        assert!((chest_lid_t(p[0].0, p[0].1) - 1.0).abs() < 1e-4);
        assert!((chest_lid_t(0.4, 0.0) - 0.5).abs() < 1e-4);
        // Points just proud of the lid fall where they sit over it.
        let front = chest_lid_t(0.28, -p[0].1 - 0.007);
        assert!((front - 0.03 / len).abs() < 1e-3, "{front}");
    }

    #[test]
    fn edges_are_painted_as_edges() {
        let img = gear();
        let at = |r: Rect, s: f32, t: f32| {
            let [u, v] = r.uv(s, t);
            let p = img.get((u * SIZE as f32) as u32, (v * SIZE as f32) as u32);
            0.299 * f32::from(p[0]) + 0.587 * f32::from(p[1]) + 0.114 * f32::from(p[2])
        };
        let mean = |r: Rect, s0: f32, s1: f32, t0: f32, t1: f32| {
            let mut sum = 0.0;
            for i in 0..20 {
                for j in 0..20 {
                    sum += at(
                        r,
                        s0 + (s1 - s0) * i as f32 / 19.0,
                        t0 + (t1 - t0) * j as f32 / 19.0,
                    );
                }
            }
            sum / 400.0
        };
        // An axe's ground bevel is brighter than its forged cheek.
        let bevel = mean(AXE, 0.05, AXE_BEVEL - 0.05, 0.1, 0.9);
        let cheek = mean(AXE, AXE_BEVEL + 0.1, 0.95, 0.1, 0.9);
        assert!(bevel > cheek + 40.0, "bevel {bevel}, cheek {cheek}");
        // A blade's fuller is darker than the flat beside it.
        let fuller = mean(BLADE, 0.47, 0.53, 0.5, 0.9);
        let flat = mean(BLADE, 0.28, 0.33, 0.5, 0.9);
        assert!(fuller < flat - 10.0, "fuller {fuller}, flat {flat}");
        // The keyhole is the darkest thing on the lock.
        assert!(
            at(
                LOCK,
                0.5,
                (CHEST_LOCK.2 - 0.215) / (CHEST_LOCK.2 - CHEST_LOCK.1)
            ) < 20.0
        );
        // A wrapped grip's left and right edges meet round the back.
        for t in [0.2, 0.5, 0.8] {
            let (a, b) = (at(GRIP, 0.0, t), at(GRIP, 1.0, t));
            assert!((a - b).abs() < 40.0, "{a} vs {b}");
        }
    }
}
