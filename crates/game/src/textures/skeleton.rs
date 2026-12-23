//! The skeleton's skin: one picture, cut into patches that the model lays
//! over its parts. Each patch's rectangle is a constant here, used by the
//! painter and by the model alike. Where a patch is laid flat over a part,
//! the span of the model it covers is a constant too, so that what is
//! painted (sockets, teeth, the discs between vertebrae) lands on the bone
//! modelled for it.

use super::*;

// ---------------------------------------------------------------------------
// The patches.

/// The skull and jaw seen from the front, laid flat over the face.
pub const SKULL_FACE: Rect = Rect::new(2.0, 2.0, 42.0, 54.0);
/// The sides and back of the cranium, wrapped round behind the face.
pub const SKULL_BACK: Rect = Rect::new(44.0, 2.0, 84.0, 36.0);
/// The pelvis seen from the front.
pub const PELVIS: Rect = Rect::new(44.0, 38.0, 84.0, 66.0);
/// A long bone wrapped round its length: shaft, knuckled ends.
pub const LONG: Rect = Rect::new(86.0, 2.0, 104.0, 66.0);
/// The back of a hand or the top of a foot, wrapped round it: rods of
/// metacarpals or metatarsals, a cluster of small bones at the wrist or
/// heel.
pub const PALM: Rect = Rect::new(106.0, 2.0, 126.0, 30.0);
/// A finger or toe, laid along it: knuckles across it.
pub const DIGIT: Rect = Rect::new(106.0, 32.0, 126.0, 40.0);
/// A shoulder blade seen from behind.
pub const SCAPULA: Rect = Rect::new(106.0, 42.0, 126.0, 66.0);
/// The spine seen from the side.
pub const SPINE: Rect = Rect::new(2.0, 56.0, 16.0, 126.0);
/// A rib, a collarbone or the breastbone, laid along it.
pub const STRIP: Rect = Rect::new(18.0, 68.0, 126.0, 78.0);
/// Rusted iron for an elite's helm and pauldron, wrapped round them.
pub const RUST: Rect = Rect::new(18.0, 80.0, 60.0, 126.0);
/// An elite's blood-red tabard, seen from the front.
pub const RANK: Rect = Rect::new(62.0, 80.0, 126.0, 116.0);
/// An elite's sash, laid along it.
pub const SASH: Rect = Rect::new(62.0, 118.0, 126.0, 126.0);

// ---------------------------------------------------------------------------
// Where things are on the model, for the patches laid flat over it.

/// The skull, in its own model space (as modelled, before it is set on
/// the neck). The face patch is laid flat over it from the front: half its
/// width, its top and its bottom.
pub const FACE_HALF_WIDTH: f32 = 0.056;
pub const FACE_TOP: f32 = 0.953;
pub const FACE_BOTTOM: f32 = 0.803;
/// The eye sockets: centre (x either side, y), half width, half height.
pub const EYE: [f32; 4] = [0.025, 0.869, 0.0175, 0.0155];
/// The nose hole: its top, its foot, and half its width at the widest.
pub const NOSE: [f32; 3] = [0.858, 0.836, 0.0085];
/// Where the teeth meet, and the gum lines above and below.
pub const BITE: f32 = 0.8265;
pub const UPPER_GUM: f32 = 0.8355;
pub const LOWER_GUM: f32 = 0.8175;
/// The back of the skull is wrapped round an upright axis: its foot, its
/// top, and how far forward it stands (z).
pub const CRANIUM_AXIS: [f32; 3] = [0.822, 0.951, -0.018];
/// How far round the back patch reaches, in radians: all but the face.
pub const BACK_SPREAD: f32 = 200.0 * PI_180;
const PI_180: f32 = std::f32::consts::PI / 180.0;

/// The spine, seen from its right: the patch spans z from front to back
/// and y from top to bottom.
pub const SPINE_SPAN: [f32; 4] = [-0.015, 0.06, 0.845, 0.495];
/// The discs between the five lumbar vertebrae, bottom to top; the model
/// swells each vertebra between them.
pub const LUMBAR_DISCS: [f32; 6] = [0.505, 0.529, 0.553, 0.577, 0.601, 0.625];
/// Where the thoracic spine meets the neck.
const NECK_BASE: f32 = 0.775;

/// The pelvis seen from the front: half its width, its top and bottom.
pub const PELVIS_SPAN: [f32; 3] = [0.105, 0.6, 0.44];
/// The hip sockets: x either side, and height.
pub const HIP: [f32; 2] = [0.062, 0.485];

/// A shoulder blade seen from behind: x from the spine side out, y top
/// and bottom.
pub const SCAPULA_SPAN: [f32; 4] = [0.035, 0.13, 0.776, 0.645];

// ---------------------------------------------------------------------------
// Shared painting.

/// One patch's painter: given the fractions (s, t) across and down the
/// patch and the position (x, y) in texture units, its colour.
pub(super) type Painter<'a> = &'a dyn Fn(f32, f32, f32, f32) -> [f32; 3];

/// A skin painted patch by patch. Every pixel is painted by the nearest
/// patch, clamped to it, so gutters and spare corners take the colour of
/// the nearest edge.
pub(super) fn patchwork(patches: &[(Rect, Painter)]) -> Image {
    paint(|x, y| patched(patches, x, y))
}

/// What [`patchwork`] paints at (`x`, `y`).
pub(super) fn patched(patches: &[(Rect, Painter)], x: f32, y: f32) -> [f32; 3] {
    let mut best = (f32::MAX, 0);
    for (i, (r, _)) in patches.iter().enumerate() {
        let dx = (r.x0 - x).max(x - r.x1).max(0.0);
        let dy = (r.y0 - y).max(y - r.y1).max(0.0);
        let d = dx.max(dy);
        if d < best.0 {
            best = (d, i);
        }
    }
    let (r, painter) = &patches[best.1];
    let (cx, cy) = (x.clamp(r.x0, r.x1), y.clamp(r.y0, r.y1));
    painter((cx - r.x0) / r.width(), (cy - r.y0) / r.height(), cx, cy)
}

/// 1 at `c`, falling smoothly to 0 at `w` either side.
pub(super) fn bump(v: f32, c: f32, w: f32) -> f32 {
    1.0 - smoothstep(0.0, w, (v - c).abs())
}

/// How much of a jagged suture or crack line lies on a point whose signed
/// distance from the line's middle is `d`, `along` being how far along it
/// the point is (both in the same units as `width`, its half width): 1 on
/// the line, 0 off it. The line zigzags by about three widths.
pub(super) fn jagged(d: f32, along: f32, width: f32, seed: u32) -> f32 {
    let step = along / (width * 3.0);
    let zig = (fbm(step * 4.0, 0.0, 16, 2, seed) - 0.5) * width * 7.0;
    1.0 - smoothstep(width * 0.4, width * 1.3, (d - zig).abs())
}

/// Old bone at (`x`, `y`) in texture units: tan stained with ochre and
/// brown, grime in places and a faint cast of damp, over fine grain and
/// pores. Never white.
pub(super) fn old_bone(x: f32, y: f32, seed: u32) -> [f32; 3] {
    let (wx, wy) = warp(x, y, 14.0, seed);
    let tan = scale(mix(BONE, OCHRE, 0.32), 0.94);
    let stain = fbm(wx, wy, 6, 4, seed + 1);
    let mut col = mix(
        tan,
        mix(OCHRE, BARK, 0.45),
        0.9 * smoothstep(0.45, 0.75, stain),
    );
    // Brown grime, and the green cast of damp and mould in places.
    let grime = fbm(wx, wy, 12, 3, seed + 2);
    col = mix(col, UMBER, 0.65 * smoothstep(0.52, 0.82, grime));
    col = mix(
        col,
        mix(OLIVE, MOSS, 0.4),
        0.42 * smoothstep(0.5, 0.78, fbm(wx, wy, 4, 2, seed + 3)),
    );
    let mut k = 0.96 + 0.3 * (fbm(x, y, 40, 2, seed + 4) - 0.5) + 0.06;
    k *= pores(x, y, seed + 5, 0.25);
    k *= 0.94 + 0.12 * fbm(wx, wy, 24, 2, seed + 6);
    scale(col, k)
}

/// Fine pores and pitting at (`x`, `y`): a brightness factor, 1 on clean
/// surface and down by up to `depth` in a pore. The noise is warped and
/// mixed at two scales so no lattice squares show.
pub(super) fn pores(x: f32, y: f32, seed: u32, depth: f32) -> f32 {
    let (px, py) = warp(x, y, 5.0, seed);
    let n = 0.6 * noise(px, py, 80, seed + 1) + 0.4 * noise(py + 17.0, px, 128, seed + 2);
    1.0 - depth * smoothstep(0.6, 0.85, n)
}

/// The dark of a deep hollow in bone: a socket, a nose hole, a gap.
pub(super) const HOLLOW: [f32; 3] = [0.075, 0.06, 0.048];
/// Old teeth: yellowed enamel.
pub(super) const ENAMEL: [f32; 3] = [0.74, 0.68, 0.5];

// ---------------------------------------------------------------------------
// The painters.

/// The skull and jaw from the front: brow, sockets, the nose hole,
/// cheekbones, two rows of worn teeth, the chin, sutures and a crack.
fn skull_face(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let mx = FACE_HALF_WIDTH * (1.0 - 2.0 * s);
    let my = FACE_TOP + (FACE_BOTTOM - FACE_TOP) * t;
    let ax = mx.abs();
    let mut col = old_bone(x, y, 300);
    // Light from above: the cranium lit, the jaw in shade, grime low down.
    let mut k = 0.8 + 0.28 * smoothstep(0.81, 0.93, my);
    col = mix(col, UMBER, 0.3 * (1.0 - smoothstep(0.806, 0.84, my)));
    // The temples are hollow behind the sockets.
    k *= 1.0 - 0.3 * smoothstep(0.04, 0.054, ax) * bump(my, 0.876, 0.022);

    // The brow ridge catches the light; the forehead bulges above it.
    let [ex, ey, ew, eh] = EYE;
    k *= 1.0 + 0.14 * bump(my, ey + eh + 0.006, 0.007) * (1.0 - smoothstep(0.04, 0.05, ax));
    k *= 1.0 + 0.08 * bump(my, 0.915, 0.02) * bump(ax, 0.022, 0.02);

    // Cheekbones lit, hollows under them.
    let cheek = Vec2f::new(ax - 0.042, my - 0.852).length();
    k *= 1.0 + 0.16 * (1.0 - smoothstep(0.003, 0.012, cheek));
    let fossa = Vec2f::new(ax - 0.028, my - 0.84).length();
    k *= 1.0 - 0.22 * (1.0 - smoothstep(0.002, 0.011, fossa));

    // The sockets: square-ish, their outer corners drooping, deep and
    // dark under the brow, the floor catching a little light, the rim
    // standing proud.
    let dx = (ax - ex) / ew;
    let dy = (my - ey + 0.15 * (ax - ex)) / eh;
    let d = (dx.abs().powf(2.6) + dy.abs().powf(2.6)).powf(1.0 / 2.6);
    k *= 1.0 + 0.16 * bump(d, 1.14, 0.16);
    k *= 1.0 - 0.3 * bump(d, 1.02, 0.06);
    col = mix(col, UMBER, 0.45 * bump(d, 1.05, 0.3));
    let inside = 1.0 - smoothstep(0.9, 1.0, d);
    let floor = smoothstep(-0.2, -0.85, dy) * (1.0 - smoothstep(0.55, 0.9, d)) * 0.35;
    let depth = mix(
        scale(col, 0.32 + floor),
        HOLLOW,
        smoothstep(1.0, 0.45, d) * (1.0 - floor),
    );
    col = mix(scale(col, k), depth, inside);

    // The nose hole: a pear, narrow at the top and round at its foot, with
    // a thin wall down the middle and the nasal bones lit above it.
    let [n_top, n_foot, n_wide] = NOSE;
    let f = ((my - n_foot) / (n_top - n_foot)).clamp(0.0, 1.0);
    let width =
        n_wide * (1.0 - f.powf(1.6)).max(0.0).sqrt() * (0.7 + 0.3 * smoothstep(0.0, 0.25, f));
    let in_nose = (1.0 - smoothstep(0.82, 1.0, ax / width.max(1e-4)))
        * smoothstep(n_foot - 0.0012, n_foot + 0.0006, my)
        * (1.0 - smoothstep(n_top - 0.001, n_top, my));
    let septum = (1.0 - smoothstep(0.0004, 0.0011, ax)) * (1.0 - smoothstep(0.3, 0.6, f));
    let nose_dark = mix(HOLLOW, scale(col, 0.45), 0.6 * septum);
    let bridge = bump(my, n_top + 0.004, 0.006) * (1.0 - smoothstep(0.003, 0.008, ax));
    col = scale(col, 1.0 + 0.12 * bridge);
    // Shade round the hole's rim.
    let rim = (1.0 - smoothstep(1.0, 1.5, ax / width.max(1e-4)))
        * bump(my, (n_top + n_foot) / 2.0, (n_top - n_foot) * 0.7);
    col = scale(col, 1.0 - 0.25 * rim * (1.0 - in_nose));
    col = mix(col, nose_dark, in_nose);

    // Roots bulge over the upper teeth.
    if my > UPPER_GUM && my < UPPER_GUM + 0.007 && ax < 0.03 {
        let ridge = (ax * TAU / 0.0045).cos();
        col = scale(col, 1.0 + 0.07 * ridge - 0.08);
    }

    // The teeth: worn, yellowed, uneven, dark between, one gone above
    // and one broken below.
    let upper = my > BITE && my < UPPER_GUM;
    let lower = my < BITE && my > LOWER_GUM;
    if (upper || lower) && ax < 0.032 {
        let edges: [f32; 8] = if upper {
            [0.0, 0.0045, 0.0088, 0.0128, 0.017, 0.0215, 0.0265, 0.032]
        } else {
            [0.0, 0.0036, 0.0071, 0.011, 0.0155, 0.0205, 0.026, 0.032]
        };
        let i = edges.iter().rposition(|&e| e <= ax).unwrap_or(0).min(6);
        let (e0, e1) = (edges[i], edges[i + 1]);
        let u = (ax - e0) / (e1 - e0);
        // How far from the bite to the gum, 0 to 1.
        let h = if upper {
            (my - BITE) / (UPPER_GUM - BITE)
        } else {
            (BITE - my) / (BITE - LOWER_GUM)
        };
        let id = i as u32 + if upper { 0 } else { 10 } + if mx > 0.0 { 0 } else { 20 };
        // A tooth narrows to its neck at the gum and is worn at the bite.
        let half = 0.5 - 0.06 - 0.14 * smoothstep(0.6, 1.0, h);
        let worn = 0.12 * rand(id, 1, 310);
        let tooth = (1.0 - smoothstep(half - 0.12, half, (u - 0.5).abs()))
            * smoothstep(worn, worn + 0.1, h);
        let mut enamel = mix(ENAMEL, scale(ENAMEL, 0.85), noise(x, y, 64, 311));
        enamel = mix(enamel, BARK, 0.45 * smoothstep(0.55, 1.0, h));
        enamel = mix(enamel, OCHRE, 0.3 * rand(id, 2, 310));
        enamel = scale(enamel, 0.9 + 0.2 * (1.0 - (2.0 * u - 1.0).powi(2)));
        let gone = (upper && mx > 0.0 && i == 4) || (lower && mx < 0.0 && i == 3 && h < 0.5);
        let gap = scale(HOLLOW, 1.4);
        col = mix(gap, enamel, if gone { 0.0 } else { tooth });
    }
    // The bite itself, a dark seam.
    col = mix(
        col,
        HOLLOW,
        bump(my, BITE, 0.0011) * (1.0 - smoothstep(0.03, 0.04, ax)),
    );

    // The chin: a lit point, small holes either side, shade beneath.
    let chin = (1.0 - smoothstep(0.0, 0.012, ax + (my - 0.81).abs() * 1.5)) * 0.14;
    col = scale(col, 1.0 + chin);
    let foramen = Vec2f::new(ax - 0.019, my - 0.8115).length();
    col = mix(
        col,
        HOLLOW,
        0.8 * (1.0 - smoothstep(0.0008, 0.0016, foramen)),
    );

    // Sutures over the top, and a crack down the forehead.
    let coronal = my - (0.938 - 3.0 * mx * mx);
    let lines = jagged(coronal, mx, 0.0007, 312) * smoothstep(0.92, 0.93, my)
        + jagged(mx, my, 0.0007, 313) * smoothstep(0.938, 0.945, my);
    let crack_x = 0.014 + 0.008 * (my - 0.9) / 0.05;
    let crack = jagged(mx - crack_x, my, 0.0006, 314)
        * smoothstep(0.895, 0.905, my)
        * (1.0 - smoothstep(0.935, 0.945, my));
    col = scale(col, 1.0 - 0.5 * lines.min(1.0) - 0.6 * crack);
    col
}

/// The sides and back of the cranium: sutures, an ear hole and the bony
/// lump behind it, the bulge at the back, and grime underneath.
fn skull_back(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let [foot, top, _] = CRANIUM_AXIS;
    let my = foot + (top - foot) * (1.0 - t);
    // Radians round from straight behind, either way.
    let side = (s - 0.5) * BACK_SPREAD;
    let a = side.abs();
    let mut col = old_bone(x, y, 320);
    let mut k = 0.78 + 0.3 * smoothstep(0.83, 0.93, my);
    // The underside, out of the light, grimy.
    col = mix(col, UMBER, 0.45 * (1.0 - smoothstep(0.83, 0.85, my)));
    k *= 1.0 - 0.25 * (1.0 - smoothstep(0.828, 0.848, my));
    // The bulge at the back of the head.
    k *= 1.0 + 0.12 * bump(a, 0.0, 0.5) * bump(my, 0.89, 0.025);
    // The ear hole, the lump behind it, the cheekbone's arch in front.
    let ear = Vec2f::new((a - 1.45) * 0.03, my - 0.848).length();
    col = mix(col, HOLLOW, 1.0 - smoothstep(0.0035, 0.0055, ear));
    k *= 1.0 - 0.25 * bump(ear, 0.006, 0.004);
    let mastoid = Vec2f::new((a - 1.2) * 0.03, my - 0.836).length();
    k *= 1.0 + 0.14 * (1.0 - smoothstep(0.002, 0.008, mastoid));
    k *= 1.0 - 0.3 * smoothstep(1.55, 1.7, a) * bump(my, 0.842, 0.008);
    // Sutures: the one down the middle, the arch at the back, and the one
    // over the top in front.
    let sagittal = jagged(a * 0.05, my, 0.0007, 321) * smoothstep(0.915, 0.93, my);
    let lambda = my - (0.918 - 0.032 * a.min(1.4));
    let lambdoid = jagged(lambda, a * 0.05, 0.0007, 322) * (1.0 - smoothstep(1.3, 1.5, a));
    let coronal = jagged((a - 1.62) * 0.05, my, 0.0007, 323) * smoothstep(0.885, 0.905, my);
    k *= 1.0 - 0.5 * (sagittal + lambdoid + coronal).min(1.0);
    scale(col, k)
}

/// A long bone, round its shaft (s) and along it (t): fibres and stains
/// along the shaft, a nutrient hole, a split, and smoother knuckled ends
/// ringed where the shaft swells, dark where they tuck into the joint.
fn long_bone(s: f32, t: f32, _x: f32, _y: f32) -> [f32; 3] {
    // Round the shaft the noise repeats, so the seam at the back is hidden.
    let (u, v) = (s * S, t * S);
    let mut col = old_bone(u, v * 0.6, 330);
    let fibres = fbm2(u, v, 24, 3, 2, 331);
    let mut k = 0.92 + 0.22 * (fibres - 0.5);
    let end = t.min(1.0 - t);
    // The ends: smoother, paler, ringed where the shaft swells.
    col = mix(
        col,
        mix(BONE, OCHRE, 0.4),
        0.4 * (1.0 - smoothstep(0.05, 0.1, end)),
    );
    k *= 1.0 - 0.22 * bump(end, 0.11, 0.025);
    k *= 0.45 + 0.55 * smoothstep(0.0, 0.08, end);
    col = mix(col, UMBER, 0.55 * (1.0 - smoothstep(0.0, 0.09, end)));
    // A split down part of the shaft, and the hole for the blood vessel.
    let wander = 0.7 + 0.03 * (t * 18.0).sin();
    let split = jagged((s - wander) * 0.4, t * 0.4, 0.002, 332)
        * smoothstep(0.25, 0.3, t)
        * (1.0 - smoothstep(0.6, 0.66, t));
    let hole = Vec2f::new((s - 0.3) * 3.0, t - 0.42).length();
    k *= 1.0 - 0.5 * split - 0.6 * (1.0 - smoothstep(0.008, 0.018, hole));
    scale(col, k)
}

/// The back of a hand or top of a foot (the middle of the patch), its
/// palm or sole round the edges; knuckles and toes at the top (t = 0), the
/// small bones of the wrist or heel at the bottom.
fn palm(s: f32, t: f32, _x: f32, _y: f32) -> [f32; 3] {
    let (u, v) = (s * S, t * 40.0);
    let col = old_bone(u, v, 340);
    let back = bump(s, 0.5, 0.3);
    let mut k = 0.62 + 0.38 * back;
    // Four rods side by side, waisted in the middle, dark between.
    let across = ((s - 0.25) / 0.5 * 4.0).clamp(0.0, 4.0);
    let f = across.fract();
    let waist = 0.36 - 0.1 * bump(t, 0.5, 0.35);
    let rod = 1.0 - smoothstep(waist - 0.08, waist, (f - 0.5).abs());
    k *= lerp(0.45, 1.05, rod * back + (1.0 - back) * 0.6);
    // Knuckles across the top, and a dark joint line below them.
    k *= 1.0 + 0.15 * bump(t, 0.2, 0.06) - 0.35 * bump(t, 0.13, 0.025);
    // The little bones of the wrist or heel, a knobbly cluster.
    let lumps = noise(u, v * 3.0, 16, 341);
    let cluster = smoothstep(0.7, 0.8, t);
    k = lerp(k, 0.55 + 0.6 * smoothstep(0.35, 0.6, lumps), cluster * back);
    scale(col, k)
}

/// A finger or toe, base (s = 0) to tip: two knuckles across it, a lit
/// top, a grimy tip.
fn digit(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let mut col = old_bone(x * 2.0, y * 4.0, 350);
    let mut k = 0.7 + 0.4 * (1.0 - (2.0 * t - 1.0).powi(2));
    for knuckle in [0.4, 0.72] {
        k *= 1.0 - 0.45 * bump(s, knuckle, 0.035) + 0.12 * bump(s, knuckle + 0.06, 0.04);
    }
    col = mix(col, UMBER, 0.5 * smoothstep(0.85, 1.0, s));
    scale(col, k)
}

/// A shoulder blade from behind: a flat, thin blade with a lit ridge
/// running across it and hollows either side.
fn scapula(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let col = old_bone(x, y, 360);
    // The ridge runs from the spine side, a third of the way down, up and
    // out to the shoulder.
    let ridge = t - (0.33 - 0.22 * s);
    let mut k = 0.88 + 0.25 * bump(ridge, 0.0, 0.07) - 0.2 * bump(ridge, 0.09, 0.08);
    k *= 1.0 - 0.15 * bump(ridge, -0.1, 0.08);
    // Thinner and darker towards the edges.
    k *= 0.8 + 0.2 * smoothstep(0.0, 0.2, s.min(1.0 - s).min(1.0 - t));
    scale(col, k)
}

/// A rib, collarbone or breastbone, along it (s) and across it (t, top
/// to bottom): fibres along it, lit on top, grimy beneath, dark at the
/// spine, and the dried brown cartilage at its front end.
fn strip(s: f32, t: f32, _x: f32, _y: f32) -> [f32; 3] {
    let (u, v) = (s * S, t * 12.0);
    let mut col = old_bone(u * 0.5, v * 3.0, 370);
    let fibres = fbm2(u, v, 6, 32, 2, 371);
    let mut k = (0.92 + 0.2 * (fibres - 0.5)) * (0.72 + 0.4 * (1.0 - (2.0 * t - 1.0).powi(2)));
    k *= 1.0 + 0.1 * bump(t, 0.15, 0.12);
    col = mix(col, UMBER, 0.6 * smoothstep(0.5, 1.0, t));
    k *= 1.0 - 0.35 * smoothstep(0.55, 1.0, t);
    // Dark where it meets the spine, and cartilage at the far end.
    k *= 0.65 + 0.35 * smoothstep(0.0, 0.07, s);
    let cartilage = smoothstep(0.84, 0.9, s);
    col = mix(col, [0.4, 0.35, 0.27], 0.75 * cartilage);
    scale(col, k)
}

/// The spine from its right side, front (s = 0) to back: vertebrae
/// stacked with dark discs between them, their bodies lit in front, the
/// spurs behind in shadow.
fn spine(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let [_, _, top, bottom] = SPINE_SPAN;
    let my = top + (bottom - top) * t;
    let col = old_bone(x * 2.0, y, 380);
    // Distance to the nearest disc, as a share of this vertebra's height.
    let (disc, height) = if my < LUMBAR_DISCS[5] {
        let d = LUMBAR_DISCS
            .iter()
            .map(|&c| (my - c).abs())
            .fold(f32::MAX, f32::min);
        (d, 0.024)
    } else if my < NECK_BASE {
        let h = (NECK_BASE - LUMBAR_DISCS[5]) / 12.0;
        let f = ((my - LUMBAR_DISCS[5]) / h).fract();
        (f.min(1.0 - f) * h, h)
    } else {
        let h = (top - NECK_BASE) / 7.0;
        let f = ((my - NECK_BASE) / h).fract();
        (f.min(1.0 - f) * h, h)
    };
    let d = disc / height;
    let mut k = 0.4 + 0.7 * smoothstep(0.03, 0.22, d);
    let col = mix(col, UMBER, 0.6 * (1.0 - smoothstep(0.05, 0.25, d)));
    k *= 1.0 + 0.12 * bump(d, 0.35, 0.2);
    // The bodies in front lit, the spurs behind darker.
    k *= 1.0 - 0.3 * smoothstep(0.45, 1.0, s);
    scale(col, k)
}

/// The pelvis from the front: hip sockets, the sacrum's holes in the
/// shadow at the back, lit crests, hollow bowls inside the blades.
fn pelvis(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let [half, top, bottom] = PELVIS_SPAN;
    let mx = half * (1.0 - 2.0 * s);
    let my = top + (bottom - top) * t;
    let ax = mx.abs();
    let mut col = old_bone(x, y, 390);
    let mut k = 0.85 + 0.2 * smoothstep(0.5, 0.57, my);
    // The crests lit, the bowls inside the blades in shade.
    k *= 1.0 + 0.12 * bump(my, 0.565, 0.012);
    k *= 1.0 - 0.2 * bump(ax, 0.05, 0.025) * bump(my, 0.53, 0.025);
    // The sacrum between the blades: deep, with four pairs of holes.
    let sacrum = 1.0 - smoothstep(0.022, 0.03, ax);
    k *= 1.0 - 0.3 * sacrum * smoothstep(0.45, 0.47, my);
    for hy in [0.476, 0.491, 0.506, 0.521] {
        let hole = Vec2f::new(ax - 0.011, my - hy).length();
        col = mix(
            col,
            HOLLOW,
            sacrum * (1.0 - smoothstep(0.0018, 0.003, hole)),
        );
    }
    // The hip sockets, dark cups with a lit rim.
    let [hx, hy] = HIP;
    let cup = Vec2f::new(ax - hx, my - hy).length();
    k *= 1.0 + 0.15 * bump(cup, 0.014, 0.004);
    col = mix(
        col,
        scale(HOLLOW, 1.8),
        0.85 * (1.0 - smoothstep(0.009, 0.013, cup)),
    );
    // The seam where the two halves meet in front, low down.
    k *= 1.0 - 0.5 * (1.0 - smoothstep(0.0006, 0.0015, ax)) * (1.0 - smoothstep(0.468, 0.474, my));
    scale(col, k)
}

/// Rusted iron, round a helm or pauldron (s, the front in the middle)
/// from its top (t = 0) down: pitted dark iron, rust running down in
/// streaks, a lighter worn ridge down the front, and a riveted band at the
/// rim.
pub(super) fn rust(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let (u, v) = (s * S, t * S * 0.6);
    let (wx, wy) = warp(u, v, 12.0, 400);
    let iron = [0.25, 0.25, 0.25];
    let red = [0.36, 0.2, 0.11];
    let rusty = smoothstep(0.45, 0.7, fbm(wx, wy, 4, 4, 401));
    let streak = smoothstep(0.5, 0.75, fbm2(u, v, 16, 2, 3, 402));
    let mut col = mix(iron, red, 0.75 * rusty.max(0.6 * streak));
    col = mix(col, UMBER, 0.4 * smoothstep(0.6, 0.8, fbm(u, v, 8, 3, 403)));
    let mut k = 0.9 + 0.35 * (fbm(u, v, 8, 2, 404) - 0.5);
    k *= pores(x, y, 405, 0.3);
    // A worn ridge down the front.
    k *= 1.0 + 0.3 * bump(s, 0.5, 0.025) * (1.0 - smoothstep(0.7, 0.8, t));
    // The band at the rim, edged and riveted.
    let band = smoothstep(0.76, 0.78, t);
    k *= 1.0 - 0.45 * bump(t, 0.775, 0.012) + 0.12 * band;
    let r = (s * 16.0).fract();
    let rivet = Vec2f::new((r - 0.5) * 0.06, t - 0.885).length();
    let head = 1.0 - smoothstep(0.012, 0.02, rivet);
    let lit = (0.5 - (r - 0.5) * 4.0 - (t - 0.885) * 20.0).clamp(0.0, 1.0);
    k *= 1.0 + band * head * (0.5 * lit - 0.25);
    k *= 1.0 - 0.3 * band * bump(rivet, 0.022, 0.005);
    scale(col, k)
}

/// Dull blood-red cloth, coarse and stained: a tabard seen from the
/// front, with a bone-coloured trim along its top, a faded mark of rank
/// and a frayed hem.
fn rank(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let mut col = red_cloth(x, y, 410);
    let mut k = 1.0;
    // The trim.
    let trim = 1.0 - smoothstep(0.07, 0.09, t);
    col = mix(col, scale(mix(BONE, OCHRE, 0.5), 0.75), trim);
    k *= 1.0 - 0.4 * bump(t, 0.09, 0.012);
    // A faded mark of rank: a ring over a chevron pointing down.
    let p = Vec2f::new((s - 0.5) * 1.6, t - 0.34);
    let chevron =
        bump(p.y - 0.17 + 0.6 * p.x.abs(), 0.0, 0.025) * (1.0 - smoothstep(0.14, 0.17, p.x.abs()));
    let ring = bump(p.length(), 0.1, 0.022) + chevron;
    col = mix(col, scale(OCHRE, 0.6), 0.55 * ring.min(1.0));
    // The hem: frayed threads, darker and grimier.
    let fray = smoothstep(0.82, 1.0, t) * (0.6 + 0.4 * noise2(x, y, 64, 4, 411));
    col = mix(col, UMBER, 0.5 * fray);
    k *= 1.0 - 0.3 * fray * noise2(x, y, 96, 2, 412);
    scale(col, k)
}

/// The sash: the same red cloth along it, its edges hemmed.
fn sash(s: f32, t: f32, x: f32, y: f32) -> [f32; 3] {
    let mut col = red_cloth(x, y * 3.0, 420);
    // Folds running slantwise across it where it twists, its hemmed
    // edges, the knot's shadow and the frayed end.
    let fold = ((s * 9.0 + (t - 0.5) * 1.6) * TAU).sin();
    let edge = bump(t, 0.12, 0.08) + bump(t, 0.88, 0.08);
    let mut k = (0.85 + 0.25 * fold) * (1.0 - 0.35 * edge.min(1.0));
    k *= 1.0 - 0.4 * bump(s, 0.66, 0.05);
    col = mix(col, UMBER, 0.5 * smoothstep(0.9, 1.0, s));
    k *= 1.0 - 0.5 * smoothstep(0.94, 1.0, s) * noise2(x, y, 96, 2, 421);
    scale(col, k)
}

/// Coarse dull red cloth: a basket weave, uneven threads, folds and stains.
fn red_cloth(x: f32, y: f32, seed: u32) -> [f32; 3] {
    let blood = [0.24, 0.064, 0.05];
    let (wx, wy) = warp(x, y, 10.0, seed);
    let mut col = mix(
        blood,
        scale(blood, 0.55),
        smoothstep(0.45, 0.75, fbm(wx, wy, 6, 3, seed + 1)),
    );
    col = mix(
        col,
        UMBER,
        0.4 * smoothstep(0.6, 0.8, fbm(wx, wy, 8, 3, seed + 2)),
    );
    let fold = fbm2(x, y, 6, 1, 3, seed + 3);
    let weave = (x * TAU / 1.5).cos() * (y * TAU / 1.5).cos();
    let mut k = (0.7 + 0.5 * fold) * (1.0 + 0.08 * weave);
    k *= 0.94 + 0.12 * noise2(x, y, 2, 64, seed + 4);
    scale(col, k)
}

/// A small 2D vector for the painters' distances.
#[derive(Clone, Copy)]
pub(super) struct Vec2f {
    pub x: f32,
    pub y: f32,
}

impl Vec2f {
    pub(super) const fn new(x: f32, y: f32) -> Vec2f {
        Vec2f { x, y }
    }

    pub(super) fn length(self) -> f32 {
        self.x.hypot(self.y)
    }
}

/// The skeleton's skin.
pub fn skeleton_skin() -> Image {
    patchwork(&[
        (SKULL_FACE, &skull_face),
        (SKULL_BACK, &skull_back),
        (PELVIS, &pelvis),
        (LONG, &long_bone),
        (PALM, &palm),
        (DIGIT, &digit),
        (SCAPULA, &scapula),
        (SPINE, &spine),
        (STRIP, &strip),
        (RUST, &rust),
        (RANK, &rank),
        (SASH, &sash),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Rect; 12] = [
        SKULL_FACE, SKULL_BACK, PELVIS, LONG, PALM, DIGIT, SCAPULA, SPINE, STRIP, RUST, RANK, SASH,
    ];

    #[test]
    fn the_patches_fit_and_keep_apart() {
        for (i, a) in ALL.iter().enumerate() {
            assert!(
                a.x0 >= 0.0 && a.y0 >= 0.0 && a.x1 <= S && a.y1 <= S,
                "{a:?}"
            );
            assert!(a.width() > 4.0 && a.height() > 4.0);
            for b in &ALL[i + 1..] {
                // A gutter of at least two units between any two.
                let apart = a.x1 + 2.0 <= b.x0
                    || b.x1 + 2.0 <= a.x0
                    || a.y1 + 2.0 <= b.y0
                    || b.y1 + 2.0 <= a.y0;
                assert!(apart, "{a:?} and {b:?} touch");
            }
        }
    }

    /// Mean sRGB colour of the pixels in a patch whose fractions pass `keep`.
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

    fn luma(c: [f32; 3]) -> f32 {
        0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2]
    }

    #[test]
    fn bone_is_old_and_tan_and_the_sockets_are_dark() {
        let img = skeleton_skin();
        let bone = mean(&img, LONG, |_, t| t > 0.3 && t < 0.7);
        // Tan: red over green over blue, and never near white.
        assert!(bone[0] > bone[1] && bone[1] > bone[2] + 0.05, "{bone:?}");
        assert!(luma(bone) > 0.38 && luma(bone) < 0.7, "{bone:?}");
        // The middle of each socket is far darker than the forehead.
        let [ex, ey, _, _] = EYE;
        let at = |mx: f32, my: f32| {
            let s = (1.0 - mx / FACE_HALF_WIDTH) / 2.0;
            let t = (my - FACE_TOP) / (FACE_BOTTOM - FACE_TOP);
            (s, t)
        };
        let socket = mean(&img, SKULL_FACE, |s, t| {
            let (s0, t0) = at(ex, ey);
            (s - s0).abs() < 0.04 && (t - t0).abs() < 0.03
        });
        let brow = mean(&img, SKULL_FACE, |s, t| {
            let (s0, t0) = at(0.0, 0.915);
            (s - s0).abs() < 0.1 && (t - t0).abs() < 0.05
        });
        assert!(luma(socket) < 0.3 * luma(brow), "{socket:?} vs {brow:?}");
        // And so is the nose hole.
        let nose = mean(&img, SKULL_FACE, |s, t| {
            let (s0, t0) = at(0.0, 0.842);
            (s - s0).abs() < 0.03 && (t - t0).abs() < 0.02
        });
        assert!(luma(nose) < 0.5 * luma(brow), "{nose:?} vs {brow:?}");
    }

    #[test]
    fn the_rank_cloth_is_blood_red() {
        let img = skeleton_skin();
        let cloth = mean(&img, RANK, |_, t| t > 0.15 && t < 0.8);
        assert!(
            cloth[0] > 2.0 * cloth[1] && cloth[0] > 2.0 * cloth[2],
            "{cloth:?}"
        );
    }
}
