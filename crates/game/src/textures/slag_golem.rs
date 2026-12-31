//! The slag golem's skin: one picture, cut into patches that the model lays
//! over its parts. As for the brute, each patch's rectangle is a constant
//! here, shared with the model, and so are the heights that a patch wrapped
//! round it spans.
//!
//! It is a boiler, and whoever kept it going mended it with what there was:
//! plates of rust-black iron lapped over one another and riveted, one of them
//! newer than the rest, burnt blue-brown and sooted round the grate. Over the
//! iron lies what it has been splashed with ever since, slag gone cold (the
//! imp's hide is the same stuff, [`super::imp`]). The one accent is what is
//! still hot, and that is the glow's ([`COALS`]).

use super::{
    brute::{At, Patch, RUST, band, blob, grit, metal, nearest, patched, rivet, segment, worn},
    imp::slag,
    materials::cells,
    *,
};

// ---------------------------------------------------------------------------
// Where each part's picture is (texture units, 128 across).

/// The boiler, wrapped all the way round, its front in the middle, between
/// the heights [`TRUNK_SPAN`].
pub const TRUNK: Rect = Rect::new(0.0, 0.0, 128.0, 46.0);
/// Bare iron bar and strap, laid along it.
pub const BAR: Rect = Rect::new(0.0, 48.0, 30.0, 58.0);
/// Iron plate, any way up.
pub const PLATE: Rect = Rect::new(0.0, 60.0, 30.0, 72.0);
/// The bed of coals behind the grate, seen from the front, for the glow.
pub const COALS: Rect = Rect::new(32.0, 48.0, 60.0, 72.0);
/// The head, wrapped all the way round between [`HEAD_SPAN`]'s heights.
pub const HEAD: Rect = Rect::new(62.0, 48.0, 100.0, 70.0);
/// A flue, wrapped round it, its mouth at the top.
pub const FLUE: Rect = Rect::new(102.0, 48.0, 128.0, 82.0);
/// Cooled slag, wrapped round whatever it was poured over.
pub const SLAG: Rect = Rect::new(0.0, 74.0, 44.0, 110.0);
/// A riveted iron sleeve, wrapped round an arm.
pub const SLEEVE: Rect = Rect::new(46.0, 74.0, 72.0, 96.0);
/// A leg's plating, wrapped round it.
pub const LEG: Rect = Rect::new(74.0, 72.0, 100.0, 96.0);
/// The bellows on its back: leather in pleats, seen from behind.
pub const BELLOWS: Rect = Rect::new(46.0, 98.0, 72.0, 126.0);
/// A tool's haft, laid along it.
pub const HAFT: Rect = Rect::new(74.0, 98.0, 100.0, 104.0);
/// A tool's head, rusted steel.
pub const TOOL: Rect = Rect::new(74.0, 106.0, 100.0, 126.0);
/// One link of a chain, laid along it.
pub const LINK: Rect = Rect::new(102.0, 84.0, 128.0, 94.0);
/// The top of an iron shoe, heel to toe.
pub const SHOE: Rect = Rect::new(102.0, 96.0, 128.0, 126.0);
/// Slag that ran and set in a drip, laid along it from its root.
pub const DRIP: Rect = Rect::new(0.0, 112.0, 44.0, 126.0);

/// The heights the boiler's patch spans, foot and top.
pub const TRUNK_SPAN: [f32; 2] = [0.38, 1.12];
/// The heights the head's patch spans.
pub const HEAD_SPAN: [f32; 2] = [0.995, 1.215];
/// The grate's mouth: half its width, its foot, and the height its arch
/// springs from and comes up to.
pub const GRATE: [f32; 4] = [0.135, 0.47, 0.64, 0.745];
/// The slit it looks out of: its height, half its height, and how far round
/// it goes either way from the front, in degrees (its left is less).
pub const SLIT: [f32; 4] = [1.112, 0.0115, -58.0, 44.0];
/// The bar still standing across the slit: degrees round, and half its width.
pub const SLIT_BAR: [f32; 2] = [12.0, 7.0];

// ---------------------------------------------------------------------------
// Shared painting.

/// Boiler plate: near black, browned.
const IRON: [f32; 3] = [0.215, 0.198, 0.186];
/// The plate somebody put in later.
const NEWER: [f32; 3] = [0.3, 0.285, 0.27];
const HEAD_OF_RIVET: [f32; 3] = [0.34, 0.315, 0.29];
const IRON_WORN: [f32; 3] = [1.75, 1.65, 1.5];
const LEATHER: [f32; 3] = [0.25, 0.185, 0.135];

/// Boiler iron: hammered and pitted, rust in broad blooms and run down in
/// streaks from wherever water stood on it.
fn boiler(a: &At, base: [f32; 3], seed: u32) -> [f32; 3] {
    let col = metal(a, base, 0.55, seed);
    let run = fbm2(a.nx, a.ny, 26, 3, 3, seed + 20);
    let from = smoothstep(0.42, 0.62, fbm(a.nx, a.ny, 5, 2, seed + 21));
    let col = mix(
        col,
        scale(RUST, 0.62 + 0.5 * grit(a, seed + 22)),
        0.75 * smoothstep(0.54, 0.7, run) * from,
    );
    // Old soot in what is low.
    mix(
        col,
        scale(SOOT, 1.1),
        0.55 * smoothstep(0.56, 0.72, fbm(a.nx, a.ny, 9, 3, seed + 23)),
    )
}

/// A lap of one plate over the next, `d` below its edge: lit along the edge,
/// a hard shadow under it.
fn lap(d: f32) -> f32 {
    (1.0 + 0.5 * band(d, -0.45, 0.2, 0.3)) * (1.0 - 0.68 * band(d, 0.4, 0.3, 0.6))
}

/// The seams of the boiler between its courses, as heights, and how far
/// round the upright seams of each course are, in degrees.
const COURSES: [f32; 2] = [0.575, 0.815];
const UPRIGHTS: [&[f32]; 3] = [
    &[-128.0, -48.0, 62.0, 150.0],
    &[-158.0, -82.0, 40.0, 104.0],
    &[-104.0, -14.0, 82.0, 168.0],
];
/// The plate riveted on over a hole: round from and to, foot and top.
const PATCHED: [f32; 4] = [-72.0, -26.0, 0.725, 0.945];

// ---------------------------------------------------------------------------
// The painters.

/// The boiler, its front in the middle: three courses of plate, a patch on
/// its left breast, the grate's black mouth and the soot that has come out
/// of it, ash on its shoulders.
fn trunk(a: &At) -> [f32; 3] {
    let [foot, top] = TRUNK_SPAN;
    let y = top - (top - foot) * a.t();
    // Its right is the picture's left.
    let deg = 360.0 * (0.5 - a.s());
    let per_deg = a.w / 360.0;
    let per_tile = a.h / (top - foot);
    let mut col = boiler(a, IRON, 3000);
    // Each plate a shade of its own.
    let course = COURSES.iter().filter(|&&s| y > s).count();
    let mut k = [0.9, 1.06, 0.96][course];
    let ups = UPRIGHTS[course];
    let plate = ups.iter().filter(|&&d| deg > d).count() as u32;
    k *= 0.88 + 0.26 * rand(plate, course as u32, 3031);
    // Upright laps, a row of rivets down each.
    for &at in ups {
        let d = (deg - at) * per_deg;
        k *= lap(d);
        col = rivet(
            col,
            HEAD_OF_RIVET,
            d + 1.5,
            nearest(a.v, 1.6, 3.1, 15),
            0.72,
        );
    }
    // Laps right round, two rows.
    for at in COURSES {
        let d = (at - y) * per_tile;
        let sag = 0.5 * (noise(a.nx, 0.0, 10, 3032) - 0.5);
        k *= lap(d + sag);
        for off in [-1.7, 1.9] {
            col = rivet(
                col,
                HEAD_OF_RIVET,
                nearest(a.u, 1.7, 3.55, 36),
                d - off,
                0.78,
            );
        }
    }
    // Dents, each a shadow over a lit lower lip.
    for (at, high, wide, tall) in [
        (38.0, 0.9, 7.0, 4.5),
        (-96.0, 0.68, 8.0, 6.0),
        (118.0, 0.72, 9.0, 5.0),
        (74.0, 0.52, 5.0, 3.5),
        (-150.0, 0.96, 7.0, 4.0),
    ] {
        let (du, dv) = ((at - deg) * per_deg, (high - y) * per_tile);
        k *= 1.0 - 0.42 * blob(du, dv + 0.2 * tall, wide, 0.8 * tall);
        k *= 1.0 + 0.5 * blob(du, dv - 0.75 * tall, 0.8 * wide, 0.4 * tall);
    }
    col = scale(col, k);
    // The patch: paler, square, bolted through at the corners and round.
    let [from, to, low, high] = PATCHED;
    let (l, r) = ((deg - from) * per_deg, (to - deg) * per_deg);
    let (b, t) = ((y - low) * per_tile, (high - y) * per_tile);
    let inside = l.min(r).min(b).min(t);
    if inside > 0.0 {
        let mut p = boiler(a, NEWER, 3040);
        p = worn(p, a, inside, IRON_WORN, 3041);
        for (du, dv) in [
            (nearest(r, 1.3, 3.4, 5), t - 1.3),
            (nearest(r, 1.3, 3.4, 5), b - 1.3),
            (l - 1.3, nearest(t, 1.3, 3.5, 4)),
            (r - 1.3, nearest(t, 1.3, 3.5, 4)),
        ] {
            p = rivet(p, HEAD_OF_RIVET, du, dv, 0.72);
        }
        col = p;
    } else {
        col = scale(col, 1.0 - 0.5 * band(inside, -0.4, 0.3, 0.7));
    }
    // Burnt round the grate: brown, then black, and a tongue of soot
    // licking up from the top of it.
    let [half, sill, spring, crown] = GRATE;
    let x = 0.325 * deg.to_radians().sin();
    let lick = 0.05 * (fbm2(a.nx, a.ny, 22, 4, 3, 3050) - 0.5);
    let above = 0.42 * (y - (spring + 0.7 * (crown - spring)));
    let d = ((x.abs() - half).max(0.0) + lick).hypot((sill - y).max(above).max(0.0));
    if deg.abs() < 90.0 {
        col = mix(
            col,
            scale([0.33, 0.215, 0.14], 0.7 + 0.5 * grit(a, 3051)),
            0.5 * (1.0 - smoothstep(0.05, 0.11, d)),
        );
        col = mix(
            col,
            scale(SOOT, 1.05),
            0.9 * (1.0 - smoothstep(0.012, 0.085, d)),
        );
    }
    // Ash and clinker dust lying on its shoulders, and grime at its foot.
    let dust = smoothstep(0.93, 1.06, y + 0.07 * (fbm(a.nx, a.ny, 10, 3, 3060) - 0.5));
    col = mix(
        col,
        scale([0.42, 0.4, 0.365], 0.7 + 0.6 * grit(a, 3061)),
        0.5 * dust,
    );
    scale(col, 1.05 - 0.4 * (1.0 - smoothstep(0.38, 0.52, y)))
}

/// An iron bar or strap laid along it: worn bright on its upper edge, scaly
/// with heat, a rivet here and there.
fn bar(a: &At) -> [f32; 3] {
    let mut col = boiler(a, scale(IRON, 1.12), 3100);
    col = worn(col, a, a.v - 0.6, IRON_WORN, 3101);
    col = rivet(
        col,
        HEAD_OF_RIVET,
        nearest(a.u, 3.0, 6.0, 5),
        a.v - 0.5 * a.h,
        0.9,
    );
    scale(col, 1.18 - 0.5 * a.t())
}

fn plate(a: &At) -> [f32; 3] {
    let edge = a.u.min(a.w - a.u).min(a.v).min(a.h - a.v);
    let col = boiler(a, IRON, 3110);
    let col = worn(col, a, edge, IRON_WORN, 3111);
    rivet(
        col,
        HEAD_OF_RIVET,
        nearest(a.u, 2.0, 6.5, 5),
        nearest(a.v, 2.0, 8.0, 2),
        0.85,
    )
}

/// The fire behind the bars: a heap of coals with the heat between them,
/// hottest low down, dying to a dull red under the arch. Its own light: the
/// glow wears this, and nothing else does.
fn coals(a: &At) -> [f32; 3] {
    let t = a.t();
    let (wx, wy) = warp(a.nx, a.ny, 5.0, 3200);
    let coal = cells(wx, wy, 26, 3201);
    let gap = 1.0 - smoothstep(0.02, 0.3, coal.f2 - coal.f1);
    let own = rand(coal.id, 1, 3202);
    // The heap's ragged top, above which there is only the back of the fire
    // box, lit by it.
    let heap = 0.3 + 0.24 * (fbm(a.nx, 0.0, 12, 2, 3203) - 0.5);
    let on = smoothstep(heap - 0.03, heap + 0.05, t);
    let hot = (0.32 + 0.68 * smoothstep(0.3, 0.95, t)) * (0.7 + 0.6 * own);
    let coal = mix([0.2, 0.05, 0.025], [0.8, 0.3, 0.08], 0.55 * hot);
    let col = mix(coal, [0.96, 0.52, 0.16], gap * hot.min(1.0));
    let lick = smoothstep(0.42, 0.75, fbm2(a.nx, a.ny, 16, 5, 3, 3204));
    let back = mix(
        [0.13, 0.03, 0.018],
        [0.62, 0.2, 0.05],
        lick * smoothstep(0.0, 0.32, t),
    );
    scale(mix(back, col, on), 0.9 + 0.2 * grit(a, 3205))
}

/// The head: a cap of old iron, its slit burnt black, five slots under it
/// like teeth, a crack down from one end of the slit, soot over all.
fn head(a: &At) -> [f32; 3] {
    let [foot, top] = HEAD_SPAN;
    let y = top - (top - foot) * a.t();
    let deg = 360.0 * (0.5 - a.s());
    let per_deg = a.w / 360.0;
    let per_tile = a.h / (top - foot);
    let mut col = boiler(a, scale(IRON, 1.2), 3300);
    // A band under the crown, and a ridge over it from front to back.
    let d = (1.142 - y) * per_tile;
    let mut k = lap(d);
    k *= 1.0 + 0.45 * band(deg * per_deg, 0.0, 0.35, 0.6) * smoothstep(1.14, 1.15, y);
    col = scale(col, k);
    if y > 1.07 {
        col = rivet(
            col,
            HEAD_OF_RIVET,
            nearest(a.u, 1.2, 3.25, 12),
            d + 1.5,
            0.75,
        );
    }
    // The slit, a worn lip round it, and what stands across it.
    let [at, half, left, right] = SLIT;
    let off = (deg - left).min(right - deg) * per_deg;
    let high = (y - at).abs() * per_tile;
    let open = half * per_tile;
    if off > -1.5 {
        col = scale(
            col,
            1.0 + 0.55 * band(high, open + 0.9, 0.25, 0.4) * smoothstep(-1.2, 0.2, off),
        );
        let [bar, wide] = SLIT_BAR;
        let barred = 1.0 - smoothstep(wide * 0.8, wide, (deg - bar).abs());
        let hole = (1.0 - smoothstep(open, open + 0.4, high)) * smoothstep(-0.3, 0.3, off);
        col = mix(col, scale(SOOT, 0.8), hole * (1.0 - barred));
    }
    // The slots, uneven, one of them knocked in.
    if deg.abs() < 52.0 && y < 1.085 {
        let n = nearest(deg, -36.0, 18.0, 5);
        let i = ((deg + 36.0) / 18.0).round().clamp(0.0, 4.0) as u32;
        let (low, up) = (
            1.024 + 0.008 * rand(i, 1, 3310),
            1.066 + 0.012 * rand(i, 2, 3310),
        );
        let du = n.abs() * per_deg - 0.42 - 0.18 * rand(i, 3, 3310);
        let dv = (low - y).max(y - up) * per_tile;
        let d = du.max(dv);
        col = scale(col, 1.0 + 0.4 * band(d, 0.6, 0.2, 0.3));
        col = mix(col, scale(SOOT, 0.8), 1.0 - smoothstep(0.0, 0.35, d));
    }
    // The crack, down from the end of the slit.
    let crack = segment(
        (deg * per_deg, y * per_tile),
        (left * per_deg, at * per_tile),
        ((left + 14.0) * per_deg, 1.03 * per_tile),
    ) + 0.8 * (noise(a.nx, a.ny, 40, 3320) - 0.5);
    col = mix(
        col,
        scale(SOOT, 0.9),
        0.9 * (1.0 - smoothstep(0.1, 0.45, crack)),
    );
    // Soot round what the heat comes out of, ash on the crown.
    let front = 1.0 - smoothstep(40.0, 80.0, deg.abs());
    col = scale(col, 1.0 - 0.4 * front * band(y, 1.13, 0.01, 0.03));
    let ash = smoothstep(1.15, 1.2, y) * smoothstep(0.35, 0.6, fbm(a.nx, a.ny, 14, 2, 3330));
    mix(col, [0.4, 0.385, 0.35], 0.45 * ash)
}

/// A flue from its burnt mouth (t = 0) to where it leaves the boiler: rolled
/// plate, a hoop at each joint, black at the top and rusting below.
fn flue(a: &At) -> [f32; 3] {
    let t = a.t();
    let mut col = boiler(a, scale(IRON, 1.15), 3400);
    let mut k = 1.0;
    for at in [0.13, 0.46, 0.82] {
        let d = (t - at) * a.h;
        k *= lap(d) * lap(1.6 - d);
        col = rivet(
            col,
            HEAD_OF_RIVET,
            nearest(a.u, 1.6, 3.25, 8),
            d - 0.9,
            0.62,
        );
    }
    k *= lap((a.s() - 0.23) * a.w);
    col = scale(col, k);
    let black = 1.0
        - smoothstep(
            0.05,
            0.5,
            t + 0.3 * (fbm2(a.nx, a.ny, 20, 4, 3, 3410) - 0.5),
        );
    mix(col, scale(SOOT, 1.15), 0.85 * black)
}

/// Slag set over iron: clinker in lumps, each with its own shade, glassy
/// where it has broken, rust weeping out from under it.
fn clinker(a: &At) -> [f32; 3] {
    let (wx, wy) = warp(a.nx, a.ny, 9.0, 3500);
    let lump = cells(wx, wy, 13, 3501);
    let mut col = scale(slag(a.nx, a.ny, 3502), 0.78 + 0.62 * rand(lump.id, 1, 3503));
    let edge = lump.f2 - lump.f1;
    let mut k = 1.0 - 0.55 * (1.0 - smoothstep(0.03, 0.2, edge));
    k *= 1.0 + 0.3 * (-0.5 * lump.off.0 - 0.85 * lump.off.1);
    col = scale(col, k);
    let rusty = smoothstep(0.55, 0.72, fbm(wx, wy, 7, 3, 3504));
    col = mix(col, scale(RUST, 0.7 + 0.5 * grit(a, 3505)), 0.42 * rusty);
    // Broken faces like black glass, with a hard light on them.
    let glass = smoothstep(0.8, 0.86, rand(lump.id, 2, 3503));
    let shine = 1.0 + 1.1 * band(lump.off.0 + 0.7 * lump.off.1, -0.18, 0.03, 0.1);
    mix(
        col,
        scale([0.13, 0.12, 0.115], shine),
        0.8 * glass * smoothstep(0.08, 0.2, edge),
    )
}

/// An arm's sleeve: two rolled plates riveted down the seam, a strap at the
/// top of each.
fn sleeve(a: &At) -> [f32; 3] {
    let mut col = boiler(a, scale(IRON, 1.1), 3600);
    let mut k = 1.0;
    for at in [0.12, 0.58] {
        let d = (a.t() - at) * a.h;
        k *= lap(d) * lap(2.6 - d);
        col = rivet(col, HEAD_OF_RIVET, nearest(a.u, 1.6, 3.25, 8), d - 1.3, 0.7);
    }
    let seam = (a.s() - 0.3) * a.w;
    k *= lap(seam);
    col = rivet(
        col,
        HEAD_OF_RIVET,
        seam + 1.4,
        nearest(a.v, 1.0, 3.0, 8),
        0.65,
    );
    scale(col, k * (1.1 - 0.3 * a.t()))
}

/// A leg's plating, burnt and caked towards the foot.
fn leg(a: &At) -> [f32; 3] {
    let col = sleeve(&At {
        nx: a.nx + 31.0,
        ..*a
    });
    let caked = smoothstep(
        0.4,
        0.95,
        a.t() + 0.35 * (fbm(a.nx, a.ny, 12, 3, 3650) - 0.5),
    );
    mix(col, slag(a.nx, a.ny, 3651), 0.85 * caked)
}

/// Leather in pleats, cracked along every fold, brass-headed nails down the
/// edges of the boards that hold it.
fn bellows(a: &At) -> [f32; 3] {
    let fold = (a.t() * 5.0).rem_euclid(1.0);
    let k = 0.42 + 0.85 * (std::f32::consts::PI * fold).sin().powf(0.8);
    let grain = 0.8 + 0.4 * fbm(a.nx, a.ny, 24, 3, 3700);
    let mut col = scale(LEATHER, k * grain * (0.88 + 0.24 * grit(a, 3701)));
    let burnt = smoothstep(0.52, 0.7, fbm(a.nx, a.ny, 7, 3, 3702));
    col = mix(col, scale(SOOT, 1.2), 0.7 * burnt);
    let edge = a.u.min(a.w - a.u);
    if edge < 3.2 {
        col = scale(
            boiler(a, scale(IRON, 1.25), 3703),
            1.0 - 0.5 * band(edge, 3.2, 0.2, 0.5),
        );
        col = rivet(
            col,
            [0.42, 0.32, 0.17],
            edge - 1.6,
            nearest(a.v, 1.6, 3.5, 8),
            0.8,
        );
    }
    col
}

/// An old haft: grey wood, split along the grain, charred at its far end.
fn haft(a: &At) -> [f32; 3] {
    let grain = fbm2(a.nx, a.ny, 5, 60, 3, 3800);
    let col = mix(UMBER, scale(OCHRE, 0.75), smoothstep(0.25, 0.75, grain));
    let split = 1.0 - smoothstep(0.0, 0.04, (noise2(a.nx, a.ny, 4, 40, 3801) - 0.5).abs());
    let col = scale(col, (1.0 - 0.6 * split) * (1.15 - 0.5 * a.t()));
    mix(
        col,
        scale(SOOT, 1.1),
        0.9 * smoothstep(0.6, 0.95, a.s() + 0.2 * (grit(a, 3802) - 0.5)),
    )
}

fn tool(a: &At) -> [f32; 3] {
    let edge = a.u.min(a.w - a.u).min(a.v).min(a.h - a.v);
    worn(
        metal(a, [0.33, 0.32, 0.31], 0.75, 3810),
        a,
        edge,
        IRON_WORN,
        3811,
    )
}

/// A chain's link, seen flat: a hole down its middle.
fn link(a: &At) -> [f32; 3] {
    let (du, dv) = ((a.s() - 0.5).abs() * a.w, (a.t() - 0.5).abs() * a.h);
    let hole = 1.0 - smoothstep(0.0, 0.8, (du - 6.5).max(dv - 1.7));
    let round = 1.0 + 0.55 * band(dv, 3.0, 0.4, 0.8) - 0.3 * smoothstep(3.6, 5.0, dv);
    let col = scale(metal(a, [0.3, 0.285, 0.27], 0.6, 3820), round);
    mix(col, scale(SOOT, 0.9), hole)
}

/// An iron shoe from its heel (t = 1) to its toe: lames across it, bright
/// where it is dragged, caked with ash.
fn shoe(a: &At) -> [f32; 3] {
    let lame = (a.t() * 4.0).rem_euclid(1.0);
    let k = 0.72 + 0.55 * smoothstep(0.0, 0.5, lame) - 0.5 * smoothstep(0.88, 1.0, lame);
    let col = scale(boiler(a, scale(IRON, 1.15), 3830), k);
    let col = mix(
        col,
        slag(a.nx, a.ny, 3831),
        0.8 * smoothstep(0.5, 0.66, fbm(a.nx, a.ny, 9, 3, 3832)),
    );
    scale(col, 1.0 + 0.4 * (1.0 - smoothstep(0.0, 0.12, a.t())))
}

/// A drip from its root (s = 0) to its point.
fn drip(a: &At) -> [f32; 3] {
    let col = clinker(&At {
        nx: a.nx + 53.0,
        ..*a
    });
    scale(col, (1.25 - 0.75 * a.t()) * (1.0 - 0.25 * a.s()))
}

/// Every patch of the golem's skin.
#[cfg(test)]
const PATCHES: [Rect; 15] = [
    TRUNK, BAR, PLATE, COALS, HEAD, FLUE, SLAG, SLEEVE, LEG, BELLOWS, HAFT, TOOL, LINK, SHOE, DRIP,
];

/// The slag golem's skin.
pub fn slag_golem_skin() -> Image {
    patched(&[
        Patch::new(TRUNK, true, trunk),
        Patch::new(BAR, false, bar),
        Patch::new(PLATE, false, plate),
        Patch::new(COALS, false, coals),
        Patch::new(HEAD, true, head),
        Patch::new(FLUE, true, flue),
        Patch::new(SLAG, true, clinker),
        Patch::new(SLEEVE, true, sleeve),
        Patch::new(LEG, true, leg),
        Patch::new(BELLOWS, false, bellows),
        Patch::new(HAFT, false, haft),
        Patch::new(TOOL, false, tool),
        Patch::new(LINK, false, link),
        Patch::new(SHOE, false, shoe),
        Patch::new(DRIP, false, drip),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_patches_fit_and_keep_apart() {
        for (i, a) in PATCHES.iter().enumerate() {
            let fits = a.x0 >= 0.0 && a.y0 >= 0.0 && a.x1 <= S && a.y1 <= S;
            assert!(fits, "{a:?}");
            for b in &PATCHES[i + 1..] {
                let apart = a.x1 + 1.9 <= b.x0
                    || b.x1 + 1.9 <= a.x0
                    || a.y1 + 1.9 <= b.y0
                    || b.y1 + 1.9 <= a.y0;
                assert!(apart, "{a:?} and {b:?} touch");
            }
        }
    }

    /// The mean colour of the patch `r`, and how much its brightness
    /// strays from that.
    fn look(img: &Image, r: Rect) -> ([f32; 3], f32) {
        let mut all = Vec::new();
        for py in 0..SIZE {
            for px in 0..SIZE {
                if r.inside(px as f32 * UNIT, py as f32 * UNIT).is_some() {
                    let p = img.get(px, py);
                    all.push([0, 1, 2].map(|c| f32::from(p[c]) / 255.0));
                }
            }
        }
        let n = all.len() as f32;
        let mean = [0, 1, 2].map(|c| all.iter().map(|p| p[c]).sum::<f32>() / n);
        let off = all.iter().map(|p| (p[0] - mean[0]).powi(2)).sum::<f32>();
        (mean, (off / n).sqrt())
    }

    #[test]
    fn it_is_black_iron_and_dead_slag_with_all_its_fire_behind_the_bars() {
        let img = slag_golem_skin();
        for r in PATCHES {
            let ([red, green, blue], strays) = look(&img, r);
            if r == COALS {
                // A bed of coals: orange, and never white.
                assert!(
                    red > 1.7 * green && green > 1.5 * blue,
                    "{red} {green} {blue}"
                );
                continue;
            }
            // Dark, and never one flat tone.
            assert!((0.08..0.42).contains(&red), "{r:?}: {red}");
            assert!(red - blue < 0.18, "{r:?}: {red} {blue}");
            assert!(strays > 0.025, "{r:?}: {strays}");
        }
    }
}
