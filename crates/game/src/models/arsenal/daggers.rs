//! The daggers: everything short enough to go up a sleeve. Each is held as
//! a sword is, but its blade is no longer than a forearm.

use super::*;

/// Metal turned through `profile`, eight-sided and smooth.
fn turned_metal(art: &mut Art, profile: &[(f32, f32)], m: Mat) {
    art.smooth(60.0, |a| {
        a.revolve(ID, profile, 8, PI / 8.0, false, m);
    });
}

/// A crossguard through `path` of `(z, y, half width, half height)`.
fn guard(art: &mut Art, path: &[(f32, f32, f32, f32)], m: Mat) {
    let path: Vec<_> = path
        .iter()
        .map(|&(z, y, rx, ry)| (Vec3::new(0.0, y, z), rx, ry))
        .collect();
    art.smooth(60.0, |a| a.sweep(&path, 6, PI / 6.0, Vec3::Y, true, m));
}

/// The plain grip of a dagger: a hand's breadth, bound in leather.
fn held(art: &mut Art) {
    bound_grip(
        art,
        ID,
        &[
            (-0.05, 0.0125),
            (-0.02, 0.0155),
            (0.015, 0.0158),
            (0.046, 0.0135),
        ],
        8,
        SWORD_GRIP,
    );
}

/// The plain "Dagger": a leaf of a blade with two edges, a short cross that
/// droops towards it and a round pommel. About 0.38 long.
pub(in crate::models) fn dagger(art: &mut Art) {
    let metal = art.fitting(SWORD_GUARD);
    two_edged(
        art,
        ID,
        &[
            (0.0, 0.3, 0.0, 0.0, 0.0),
            (0.0, 0.272, 0.0105, 0.0105, 0.0038),
            (0.0, 0.225, 0.0195, 0.0195, 0.0058),
            (0.0, 0.165, 0.0235, 0.0235, 0.0068),
            (0.0, 0.105, 0.0205, 0.0205, 0.0075),
            (0.0, 0.062, 0.0225, 0.0225, 0.008),
        ],
        SWORD_STEEL.tint,
    );
    guard(
        art,
        &[
            (-0.062, 0.071, 0.0105, 0.0095),
            (-0.05, 0.064, 0.0065, 0.006),
            (-0.018, 0.054, 0.0085, 0.008),
            (0.018, 0.054, 0.0085, 0.008),
            (0.05, 0.064, 0.0065, 0.006),
            (0.062, 0.071, 0.0105, 0.0095),
        ],
        metal,
    );
    held(art);
    turned_metal(
        art,
        &[
            (-0.086, 0.0),
            (-0.084, 0.0085),
            (-0.074, 0.0185),
            (-0.062, 0.0185),
            (-0.05, 0.0115),
        ],
        metal,
    );
    boss(art, (0.044, 0.066), Vec2::new(0.0105, 0.0115), metal);
    gems(art, 0.0, 0.055, 0.0054);
    written(art, &[(0.0, 0.08), (0.0, 0.25)], 0.0078, 5);
}

/// "Dirk": a long straight back and one edge, on a bulbous grip of dark
/// wood under a brass cap, with no guard at all. About 0.42 long.
pub(super) fn dirk(art: &mut Art) {
    let brass = art.fitting(GOLD);
    let cuts = [
        (0.012, 0.345, 0.0, 0.0, 0.0),
        (0.008, 0.31, 0.0135, 0.0045, 0.0042),
        (0.004, 0.24, 0.0195, 0.0095, 0.0058),
        (0.0, 0.15, 0.0215, 0.0145, 0.0068),
        (0.0, 0.056, 0.0225, 0.0175, 0.0078),
    ];
    one_edged(art, ID, &cuts, Steel::Backed, SWORD_STEEL.tint);
    // Two round lobes stand in for a guard.
    for s in [-1.0f32, 1.0] {
        let lobe = [
            (Vec3::new(0.0, 0.026, s * 0.011), 0.007, 0.007),
            (Vec3::new(0.0, 0.037, s * 0.018), 0.0145, 0.0145),
            (Vec3::new(0.0, 0.052, s * 0.017), 0.0135, 0.0135),
            (Vec3::new(0.0, 0.059, s * 0.014), 0.0, 0.0),
        ];
        art.smooth(70.0, |a| a.sweep(&lobe, 7, 0.0, Vec3::Z, false, OAK));
    }
    turned(
        art,
        ID,
        &[
            (-0.068, 0.0205),
            (-0.045, 0.0165),
            (-0.015, 0.0135),
            (0.012, 0.0145),
            (0.045, 0.0165),
        ],
        false,
        OAK,
    );
    turned_metal(
        art,
        &[(-0.077, 0.0), (-0.075, 0.017), (-0.067, 0.0222)],
        brass,
    );
    // Between the lobes is where a guard's middle would be.
    gems(art, 0.0, 0.0365, 0.0052);
    written(art, &lane(&cuts, 0.5, (0.06, 0.86)), 0.0072, 6);
}

/// "Stiletto": a square spike of steel with no edge to speak of, a thin
/// cross ending in beads and a bead for a pommel. About 0.41 long.
pub(super) fn stiletto(art: &mut Art) {
    let steel = art.fitting(GREY);
    art.revolve(
        ID,
        &[(0.072, 0.0092), (0.2, 0.0076), (0.342, 0.0)],
        4,
        0.0,
        false,
        GREY,
    );
    turned_metal(
        art,
        &[
            (0.05, 0.007),
            (0.056, 0.0135),
            (0.066, 0.0125),
            (0.077, 0.0085),
        ],
        steel,
    );
    guard(
        art,
        &[
            (-0.055, 0.052, 0.0095, 0.0095),
            (-0.045, 0.052, 0.0042, 0.0042),
            (0.045, 0.052, 0.0042, 0.0042),
            (0.055, 0.052, 0.0095, 0.0095),
        ],
        steel,
    );
    corded(art, -0.045, 0.046, 0.0122, MADDER);
    turned_metal(
        art,
        &[
            (-0.074, 0.0),
            (-0.072, 0.0075),
            (-0.061, 0.0145),
            (-0.05, 0.0125),
            (-0.043, 0.0125),
        ],
        steel,
    );
    gems(art, 0.0, 0.0595, 0.0052);
    // Four flats and no fuller: the thread runs up its corners.
    written(art, &[(0.0, 0.09), (0.0, 0.29)], 0.0062, 0);
}

/// "Kris": a blade ground in waves that flares out on one side over a hilt
/// carved of old bone. About 0.41 long.
pub(super) fn kris(art: &mut Art) {
    let brass = art.fitting(GOLD);
    let (top, foot) = (0.319f32, 0.07f32);
    let mut rows = vec![[(0.0, 0.335, 0.0); 3]];
    for i in 0..=16 {
        let u = i as f32 / 16.0;
        let wide = 0.0075 + 0.0105 * (u * 2.2).min(1.0);
        let sway = 0.0115 * (u * 3.0 * TAU).sin() * (0.5 + 0.5 * u);
        // The flare over the hand is all on the back.
        let flare = 0.028 * ((u - 0.82) / 0.18).max(0.0);
        let y = top + (foot - top) * u;
        let (fore, back) = (sway - wide, sway + wide + flare);
        rows.push([
            (fore, y, 0.0),
            ((fore + back) / 2.0, y, 0.0045 + 0.003 * u),
            (back, y, 0.0),
        ]);
    }
    let ts: Vec<f32> = rows
        .iter()
        .map(|r| (0.335 - r[0].1) / (0.335 - foot))
        .collect();
    let ss = [0.0, 0.5, 1.0];
    painted_plate(art, ID, &rows, ss, &ts, BLADE, SWORD_STEEL.tint, false);
    turned_metal(
        art,
        &[(0.05, 0.012), (0.056, 0.019), (0.066, 0.02), (0.073, 0.012)],
        brass,
    );
    // The hilt bows forward at its foot, as a bird's head would.
    let hilt = [
        (Vec3::new(0.0, 0.055, 0.0), 0.0115, 0.0135),
        (Vec3::new(0.0, 0.015, 0.002), 0.0135, 0.0155),
        (Vec3::new(0.0, -0.025, 0.003), 0.0125, 0.0145),
        (Vec3::new(0.0, -0.05, -0.004), 0.0145, 0.018),
        (Vec3::new(0.0, -0.066, -0.021), 0.0115, 0.0135),
        (Vec3::new(0.0, -0.068, -0.037), 0.0, 0.0),
    ];
    art.smooth(70.0, |a| a.sweep(&hilt, 7, 0.0, Vec3::Z, false, IVORY));
    gems(art, 0.0, 0.0615, 0.0052);
    // A thread down the ridge, waved as the blade is.
    let ridge: Vec<(f32, f32)> = rows[2..14].iter().rev().map(|r| (r[1].0, r[1].1)).collect();
    written(art, &ridge, 0.0085, 0);
}

/// "Kukri": a heavy blade bent forward like an elbow, broad below the
/// bend, on a grip of dark wood with a flared foot. About 0.4 long.
pub(super) fn kukri(art: &mut Art) {
    let brass = art.fitting(GOLD);
    let cuts = [
        (-0.074, 0.31, 0.0, 0.0, 0.0),
        (-0.066, 0.285, 0.0165, 0.01, 0.0045),
        (-0.044, 0.235, 0.0285, 0.0155, 0.0065),
        (-0.013, 0.18, 0.0275, 0.0165, 0.008),
        (0.008, 0.125, 0.0175, 0.0145, 0.009),
        (0.002, 0.056, 0.0165, 0.015, 0.0095),
    ];
    one_edged(art, ID, &cuts, Steel::Forged, SWORD_STEEL.tint);
    hooped(art, ID, 0.043, 0.06, 0.0185, brass);
    turned(
        art,
        ID,
        &[
            (-0.07, 0.0235),
            (-0.05, 0.0165),
            (-0.018, 0.0158),
            (-0.01, 0.0178),
            (-0.002, 0.0158),
            (0.045, 0.0145),
        ],
        false,
        OAK,
    );
    turned_metal(
        art,
        &[(-0.076, 0.0), (-0.075, 0.021), (-0.069, 0.0245)],
        brass,
    );
    gems(art, 0.0, 0.0515, 0.0058);
    written(art, &lane(&cuts, 0.6, (0.1, 0.88)), 0.0095, 6);
}

/// "Baselard": a broad wedge of a blade between two straight bars, so that
/// the hilt stands like a capital I. About 0.4 long.
pub(super) fn baselard(art: &mut Art) {
    let metal = art.fitting(SWORD_GUARD);
    two_edged(
        art,
        ID,
        &[
            (0.0, 0.319, 0.0, 0.0, 0.0),
            (0.0, 0.24, 0.0135, 0.0135, 0.0052),
            (0.0, 0.15, 0.0245, 0.0245, 0.007),
            (0.0, 0.06, 0.0345, 0.0345, 0.0085),
        ],
        SWORD_STEEL.tint,
    );
    guard(
        art,
        &[
            (-0.056, 0.053, 0.0105, 0.0085),
            (0.056, 0.053, 0.0105, 0.0085),
        ],
        metal,
    );
    held(art);
    guard(
        art,
        &[
            (-0.043, -0.056, 0.0115, 0.0085),
            (0.043, -0.056, 0.0115, 0.0085),
        ],
        metal,
    );
    boss(art, (0.044, 0.062), Vec2::new(0.0125, 0.013), metal);
    gems(art, 0.0, 0.053, 0.0056);
    written(art, &[(0.0, 0.08), (0.0, 0.26)], 0.0085, 5);
}

/// "Poniard": a slender blade, behind gilt quillons curled in an S. About 0.43
/// long.
pub(super) fn poniard(art: &mut Art) {
    let brass = art.fitting(GOLD);
    two_edged(
        art,
        ID,
        &[
            (0.0, 0.352, 0.0, 0.0, 0.0),
            (0.0, 0.3, 0.0078, 0.0078, 0.0046),
            (0.0, 0.18, 0.0118, 0.0118, 0.0062),
            (0.0, 0.06, 0.0152, 0.0152, 0.0075),
        ],
        SWORD_STEEL.tint,
    );
    guard(
        art,
        &[
            (-0.074, 0.09, 0.0085, 0.0085),
            (-0.067, 0.072, 0.0052, 0.0052),
            (-0.05, 0.057, 0.006, 0.0058),
            (0.0, 0.053, 0.008, 0.0075),
            (0.05, 0.049, 0.006, 0.0058),
            (0.067, 0.034, 0.0052, 0.0052),
            (0.074, 0.016, 0.0085, 0.0085),
        ],
        brass,
    );
    held(art);
    turned_metal(
        art,
        &[
            (-0.088, 0.0),
            (-0.086, 0.0055),
            (-0.076, 0.0135),
            (-0.063, 0.0165),
            (-0.05, 0.011),
        ],
        brass,
    );
    button(art, -0.086, 0.005, brass);
    boss(art, (0.043, 0.064), Vec2::new(0.0102, 0.0112), brass);
    gems(art, 0.0, 0.0535, 0.0052);
    written(art, &[(0.0, 0.08), (0.0, 0.29)], 0.0058, 5);
}

// ---------------------------------------------------------------------------
// What the better ones of every family have more of.

/// How far what is written on a face is lifted off it.
const PROUD: f32 = 0.0009;

/// The faces of all that is built so far, but for what glows.
fn solid(art: &Art) -> Vec<[Vec3; 3]> {
    let corner = |i: u32| &art.mesh.vertices[i as usize];
    let faces = art.mesh.indices.as_chunks::<3>().0;
    faces
        .iter()
        .filter(|t| corner(t[0]).layer != LIT)
        .map(|t| t.map(|i| corner(i).position.into()))
        .collect()
}

/// How far out to the `side`, -X or +X, the outermost of `faces` is over
/// `at` `(z, y)`; none if there is nothing there.
fn reach(faces: &[[Vec3; 3]], side: f32, at: Vec2) -> Option<f32> {
    faces
        .iter()
        .filter_map(|face| {
            let [a, b, c] = face.map(|p| Vec2::new(p.z, p.y) - at);
            let whole = (b - a).perp_dot(c - a);
            if whole.abs() < 1e-9 {
                return None;
            }
            let shares = [b.perp_dot(c), c.perp_dot(a), a.perp_dot(b)].map(|s| s / whole);
            let over = shares.iter().all(|&s| s > -1e-3);
            over.then(|| side * (0..3).map(|i| shares[i] * face[i].x).sum::<f32>())
        })
        .reduce(f32::max)
}

/// The one cut stone of an epic or a legendary weapon, on both its sides
/// ([`stones`]): over `(z, y)`, seated on whatever is outermost there, so
/// it is called for when that is built.
pub(in crate::models) fn gems(art: &mut Art, z: f32, y: f32, r: f32) {
    if !art.jewelled() {
        return;
    }
    let seat = reach(&solid(art), 1.0, Vec2::new(z, y));
    debug_assert!(seat.is_some(), "a stone set in the air at {z}, {y}");
    stones(art, Vec3::new(seat.unwrap_or(0.0), y, z), r);
}

/// The inlay of a legendary weapon, on both its sides: a thread along
/// `path` of `(z, y)`, from the hand up, broken in its middle by `count`
/// letters ([`runes`]), each `size` across. It bends as the path does and
/// lies on whatever is outermost under it, flat or not, so it is called
/// for when that is built.
pub(in crate::models) fn written(art: &mut Art, path: &[(f32, f32)], size: f32, count: usize) {
    if !art.inlaid() {
        return;
    }
    let path: Vec<Vec2> = path.iter().map(|&(z, y)| Vec2::new(z, y)).collect();
    let mut far = vec![0.0f32];
    for w in path.windows(2) {
        far.push(far[far.len() - 1] + (w[1] - w[0]).length());
    }
    let long = far[far.len() - 1];
    let on = |d: f32| {
        let i = far[1..far.len() - 1].iter().filter(|&&f| f < d).count();
        path[i].lerp(path[i + 1], (d - far[i]) / (far[i + 1] - far[i]))
    };
    let letters = ((1.9 * count as f32 - 0.4) * size).max(0.0);
    let foot = (long - letters) / 2.0;
    debug_assert!(foot >= 0.0, "no room for {count} letters in {long}");
    let threads = if count == 0 {
        vec![(0.0, long)]
    } else {
        vec![(0.0, foot - size), (foot + letters + size, long)]
    };
    let faces = solid(art);
    for side in [-1.0f32, 1.0] {
        // Laid out straight up +Y first, then bent to the path.
        let first = art.mesh.vertices.len();
        let out = Vec3::X * side;
        for &(a, b) in &threads {
            // One too short to be seen as a thread is left out.
            if b - a > 1.5 * size {
                let steps = ((b - a) / 0.015).ceil() as usize;
                let line: Vec<Vec3> = (0..=steps)
                    .map(|i| Vec3::Y * (a + (b - a) * i as f32 / steps as f32))
                    .collect();
                inlay(art, &line, out, 0.19 * size, 0.55);
            }
        }
        runes(art, Vec3::Y * foot, Vec3::Y, out, size, count, 0.8);
        for v in &mut art.mesh.vertices[first..] {
            let [_, d, w] = v.position;
            let run = (on(d + size / 2.0) - on(d - size / 2.0)).normalize();
            let at = on(d) + Vec2::new(run.y, -run.x) * w;
            // Over a ridge it is as high as the ridge all across, or the
            // middle of a stroke would sink into it.
            let face =
                reach(&faces, side, at).map(|x| x.max(reach(&faces, side, on(d)).unwrap_or(x)));
            debug_assert!(face.is_some(), "inlay off its face at {at}");
            v.position = [side * (face.unwrap_or(0.0) + PROUD), at.y, at.x];
        }
    }
}

/// A line for [`written`] to follow up a blade or a bit laid along `cuts`,
/// `s` of the way across it from its edge to its back, between two parts of
/// its length from the hand (0) to the point (1).
pub(super) fn lane(cuts: &[Cut], s: f32, (from, to): (f32, f32)) -> Vec<(f32, f32)> {
    let (ends, ts) = across(cuts);
    const STEPS: usize = 16;
    (0..=STEPS)
        .map(|k| {
            let t = 1.0 - (from + (to - from) * k as f32 / STEPS as f32);
            let i = ts[1..ts.len() - 1].iter().filter(|&&far| far < t).count();
            let on = |i: usize| ends[i][0].lerp(ends[i][1], s);
            let p = on(i).lerp(on(i + 1), (t - ts[i]) / (ts[i + 1] - ts[i]));
            (p.x, p.y)
        })
        .collect()
}

/// A block round the middle of a guard that is a plain bar, `half` out
/// across X and Z: on a rare weapon or better, and the seat of its stone.
pub(super) fn boss(art: &mut Art, (y0, y1): (f32, f32), half: Vec2, m: Mat) {
    if art.fine(Rarity::Rare) {
        art.taper(ID, y0, half, y1, half, m);
    }
}

/// A button turned on the foot of a pommel at `y`, on a rare weapon or
/// better.
pub(super) fn button(art: &mut Art, y: f32, r: f32, m: Mat) {
    if art.fine(Rarity::Rare) {
        let profile = [
            (y - 1.5 * r, 0.0),
            (y - 1.3 * r, 0.7 * r),
            (y - 0.6 * r, r),
            (y + 0.2 * r, 0.6 * r),
        ];
        art.smooth(70.0, |a| a.revolve(ID, &profile, 6, 0.0, false, m));
    }
}

/// Runs `f`, and leaves off the discs its parts are shut with at their ends
/// if the weapon carries a stone: they are out of sight inside a grip, and
/// a weapon with many parts has its stone's triangles from them.
pub(super) fn uncapped(art: &mut Art, f: impl FnOnce(&mut Art)) {
    let first = art.mesh.indices.len();
    f(art);
    if !art.jewelled() {
        return;
    }
    let parts = art.mesh.indices.split_off(first);
    let height = |i: u32| art.mesh.vertices[i as usize].position[1];
    let seen = parts.as_chunks::<3>().0.iter().filter(|t| {
        let [a, b, c] = t.map(height);
        (a - b).abs().max((a - c).abs()) > 1e-5
    });
    let seen: Vec<u32> = seen.flatten().copied().collect();
    art.mesh.indices.extend(seen);
}

/// One hoop more than the plain weapon has, on a rare one or better.
pub(in crate::models) fn collar(art: &mut Art, xf: Affine3A, y0: f32, y1: f32, r: f32, m: Mat) {
    if art.fine(Rarity::Rare) {
        hooped(art, xf, y0, y1, r, m);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_glows_on_what_is_swung_lies_on_it_and_not_in_it() {
        use WeaponKind::{Axe, Dagger, Greataxe, Mace, Sword, Warhammer};
        let swung = [Sword, Dagger, Axe, Mace, Greataxe, Warhammer];
        let forms = swung.into_iter().flat_map(Form::of);
        // The plain sword's builder lays its own.
        for form in forms.filter(|&f| f != Form::Sword) {
            let mut art = Art::new(SWORD_DENSITY);
            art.rarity = Rarity::Legendary;
            super::super::build(form, &mut art);
            let faces = solid(&art);
            let glow = art.wrought(true);
            assert!(!glow.is_empty(), "{} has no stone", form.name());
            for t in glow.indices.as_chunks::<3>().0 {
                let corners = t.map(|i| Vec3::from(glow.vertices[i as usize].position));
                let middle = corners.iter().sum::<Vec3>() / 3.0;
                // The sides of what goes right through are sunk in it.
                let normal = (corners[1] - corners[0]).cross(corners[2] - corners[0]);
                if normal.normalize().x.abs() < 0.3 {
                    continue;
                }
                let under = reach(&faces, middle.x.signum(), Vec2::new(middle.z, middle.y));
                assert!(
                    under.is_some_and(|x| x < middle.x.abs()),
                    "{}: {middle} is over {under:?}",
                    form.name()
                );
            }
        }
    }
}
