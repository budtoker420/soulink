//! The weapons in their named forms ([`crate::forms`]): what each is
//! modelled as and how it is shown.
//!
//! A form is held exactly as its kind's plain model is (see
//! [`super::weapons`] and [`super::armoury`]): the grip on the origin, the
//! head up +Y, the flat of the blade to +-X and the edge that leads to -Z;
//! a bow and a crossbow in the off hand's way. So every pose, swing and
//! grip made for the kind fits every form of it.
//!
//! The plain form of a kind is the kind's own model. The others are here,
//! by the family they are forged in, each told apart first by its outline
//! and then by what it is made of: the painted detail is on the
//! [`crate::textures::arsenal`] sheet and the gear sheet both.

use super::*;
use crate::textures::{
    arsenal::{
        BACKED, BACKED_BEVEL, CORD, CORD_TURNS, ETCHED, ETCHED_BEVEL, FEATHER, GILT, RIND, TASSEL,
    },
    gear::{AXE, AXE_BEVEL, BLADE, BLADE_BEVEL, GRIP},
};

mod axes;
mod blades;
mod blunts;
mod bows;
pub(super) mod daggers;
mod magic;
mod poles;

/// Builds `form`.
pub(super) fn build(form: Form, art: &mut Art) {
    match form {
        Form::Sword => sword(art, SWORD_STEEL, SWORD_GUARD, SWORD_GRIP, true),
        Form::Blade => blades::seax(art),
        Form::Falchion => blades::falchion(art),
        Form::Longsword => blades::longsword(art),
        Form::Scimitar => blades::scimitar(art),
        Form::Rapier => blades::rapier(art),
        Form::Broadsword => blades::broadsword(art),
        Form::Gladius => blades::gladius(art),
        Form::Flamberge => blades::flamberge(art),

        Form::Axe => axe(art),
        Form::Hatchet => axes::hatchet(art),
        Form::Cleaver => axes::cleaver(art),
        Form::Tomahawk => axes::tomahawk(art),
        Form::Broadaxe => axes::broadaxe(art),
        Form::Francisca => axes::francisca(art),
        Form::Sickle => axes::sickle(art),

        Form::Mace => mace(art),
        Form::Morningstar => blunts::morningstar(art),
        Form::Flail => blunts::flail(art),
        Form::Club => blunts::club(art),
        Form::Cudgel => blunts::cudgel(art),
        Form::Hammer => blunts::hammer(art),

        Form::Greataxe => greataxe(art),
        Form::Executioner => axes::executioner(art),
        Form::Bardiche => axes::bardiche(art),
        Form::Halberd => axes::halberd(art),
        Form::Poleaxe => axes::poleaxe(art),
        Form::Glaive => axes::glaive(art),

        Form::Bow => bow(art),
        Form::Longbow => bows::longbow(art),
        Form::Recurve => bows::recurve(art),
        Form::Shortbow => bows::shortbow(art),
        Form::Warbow => bows::warbow(art),
        Form::Hornbow => bows::hornbow(art),

        Form::Staff => staff(art),
        Form::Stave => magic::stave(art),
        Form::Crook => magic::crook(art),
        Form::Crosier => magic::crosier(art),
        Form::Gnarlroot => magic::gnarlroot(art),
        Form::Deathshead => magic::deathshead(art),

        Form::Wand => wand(art),
        Form::Rod => magic::rod(art),
        Form::Sceptre => magic::sceptre(art),
        Form::Talon => magic::talon(art),
        Form::Antler => magic::antler(art),
        Form::Spindle => magic::spindle(art),

        Form::Quarterstaff => quarterstaff(art),
        Form::Bo => poles::bo(art),
        Form::Longstaff => poles::longstaff(art),
        Form::Khakkhara => poles::khakkhara(art),
        Form::Jo => poles::jo(art),
        Form::Bourdon => poles::bourdon(art),

        Form::Spear => spear(art),
        Form::Pike => poles::pike(art),
        Form::Partisan => poles::partisan(art),
        Form::Trident => poles::trident(art),
        Form::Harpoon => poles::harpoon(art),
        Form::Javelin => poles::javelin(art),

        Form::Warhammer => warhammer(art),
        Form::Maul => blunts::maul(art),
        Form::Sledge => blunts::sledge(art),
        Form::Mallet => blunts::mallet(art),
        Form::Lucerne => blunts::lucerne(art),
        Form::Crowbill => blunts::crowbill(art),

        Form::Crossbow => crossbow(art),
        Form::Arbalest => bows::arbalest(art),
        Form::Latchbow => bows::latchbow(art),
        Form::Repeater => bows::repeater(art),
        Form::Handbow => bows::handbow(art),
        Form::Stonebow => bows::stonebow(art),

        Form::Dagger => daggers::dagger(art),
        Form::Dirk => daggers::dirk(art),
        Form::Stiletto => daggers::stiletto(art),
        Form::Kris => daggers::kris(art),
        Form::Kukri => daggers::kukri(art),
        Form::Baselard => daggers::baselard(art),
        Form::Poniard => daggers::poniard(art),
    }
}

/// How `form` is shown.
pub(super) fn look(form: Form) -> Look {
    let slant = IconView::SLANT;
    Look::plain(match form {
        // The long poles, whole, are hairlines: it is their heads that are
        // pictured, with enough of the haft to say that it goes on.
        Form::Javelin => slant.above(0.12),
        Form::Harpoon => slant.above(0.28),
        Form::Pike => slant.above(0.44),
        Form::Khakkhara | Form::Bourdon => slant.above(0.4),
        // A skull is known by its face, and its horns by their curl.
        Form::Deathshead => IconView::new(26.0, 0.0, 45.0).above(0.42),
        _ => match form.kind() {
            // Seen from above, shooting to the upper right.
            WeaponKind::Crossbow => IconView::new(180.0, 78.0, 45.0),
            WeaponKind::Spear => slant.above(0.4),
            WeaponKind::Quarterstaff => slant.above(0.32),
            WeaponKind::Staff => slant.above(0.28),
            WeaponKind::Greataxe | WeaponKind::Warhammer => slant.above(0.0),
            _ => slant,
        },
    })
}

// ---------------------------------------------------------------------------
// What the families share.

const ID: Affine3A = Affine3A::IDENTITY;

/// What wears the arsenal's own sheet, which is painted at its colours:
/// cooled a little, as all held things are, against the torch.
const OWN: Mat = Mat::new(layer::ARSENAL, 0.9, 0.92, 0.98);
/// Darker timber than [`HAFT`]: oak gone brown with handling.
const OAK: Mat = Mat::new(layer::WOOD, 0.54, 0.54, 0.6);
/// Forged steel left grey: tines, prods, fittings that are not iron.
const GREY: Mat = Mat::new(layer::STEEL, 0.6, 0.61, 0.66);
/// Old bone and horn fittings.
const IVORY: Mat = Mat::new(layer::BONE, 0.64, 0.64, 0.66);
/// Dyed cord and cloth: madder, the red of the palette.
const MADDER: Vec3 = Vec3::new(0.35, 0.07, 0.05);

/// Runs `f`, then turns every corner it laid on the gear sheet over to the
/// arsenal's: the same plates and wraps, given one of this sheet's patches.
fn on_sheet(art: &mut Art, f: impl FnOnce(&mut Art)) {
    let first = art.mesh.vertices.len();
    f(art);
    for v in &mut art.mesh.vertices[first..] {
        if v.layer == layer::GEAR {
            v.layer = layer::ARSENAL;
        }
    }
}

/// One cut across a blade, wherever it leads: a point `(z, y)` on its
/// line, how far it reaches forward to its edge and back, and half its
/// thickness.
type Cut = (f32, f32, f32, f32, f32);

/// The two ends of each cut, square to the line the cuts run along from
/// the point down, and how far down that line each is, 0 to 1.
fn across(cuts: &[Cut]) -> (Vec<[Vec2; 2]>, Vec<f32>) {
    let at = |i: usize| Vec2::new(cuts[i].0, cuts[i].1);
    let last = cuts.len() - 1;
    let mut far = 0.0;
    let mut fars = Vec::new();
    let ends = (0..=last)
        .map(|i| {
            let down = (at((i + 1).min(last)) - at(i.saturating_sub(1))).normalize();
            // Forward, -Z, for a blade that runs straight down.
            let fore = Vec2::new(down.y, -down.x);
            far += (at(i) - at(i.saturating_sub(1))).length();
            fars.push(far);
            [at(i) + fore * cuts[i].2, at(i) - fore * cuts[i].3]
        })
        .collect();
    (ends, fars.iter().map(|f| f / far).collect())
}

/// Which painted steel a one-edged blade or bit wears.
#[derive(Clone, Copy)]
enum Steel {
    /// Ground grey steel with a fuller, for blades.
    Backed,
    /// The same without the fuller, for a plain slab.
    Slab,
    /// Black forged iron with a bright edge, for bits.
    Forged,
    /// Bright steel with a knot etched in it, for what is made to be seen.
    Etched,
}

impl Steel {
    /// Its patch, how wide the bevel is on it, and how far across it the
    /// back lies: all the way, but for what stops short of the fuller.
    fn patch(self) -> (Rect, f32, f32) {
        match self {
            Steel::Backed => (BACKED, BACKED_BEVEL, 1.0),
            Steel::Slab => (BACKED, BACKED_BEVEL, 0.64),
            Steel::Forged => (AXE, AXE_BEVEL, 1.0),
            Steel::Etched => (ETCHED, ETCHED_BEVEL, 1.0),
        }
    }

    /// Lays `rows` of edge, bevel and back in it, `ts` down the patch.
    fn plate(
        self,
        art: &mut Art,
        xf: Affine3A,
        rows: &[[(f32, f32, f32); 3]],
        ts: &[f32],
        tint: Vec3,
    ) {
        let (rect, bevel, back) = self.patch();
        let lay =
            |a: &mut Art| painted_plate(a, xf, rows, [0.0, bevel, back], ts, rect, tint, true);
        match self {
            Steel::Forged => lay(art),
            _ => on_sheet(art, lay),
        }
    }
}

/// A blade or a bit with one edge, along `cuts` from its point down: edge
/// forward, its back a wall of the full thickness.
fn one_edged(art: &mut Art, xf: Affine3A, cuts: &[Cut], steel: Steel, tint: Vec3) {
    let (ends, ts) = across(cuts);
    let (_, bevel, _) = steel.patch();
    let rows: Vec<[(f32, f32, f32); 3]> = ends
        .iter()
        .zip(cuts)
        .map(|(&[edge, back], cut)| {
            let b = edge.lerp(back, bevel);
            [
                (edge.x, edge.y, 0.0),
                (b.x, b.y, 0.85 * cut.4),
                (back.x, back.y, cut.4),
            ]
        })
        .collect();
    steel.plate(art, xf, &rows, &ts, tint);
}

/// A blade with two edges along `cuts` from its point down.
fn two_edged(art: &mut Art, xf: Affine3A, cuts: &[Cut], tint: Vec3) {
    let (ends, ts) = across(cuts);
    let rows: Vec<[(f32, f32, f32); 4]> = ends
        .iter()
        .zip(cuts)
        .map(|(&[fore, back], cut)| {
            let (a, b) = (fore.lerp(back, 0.3), fore.lerp(back, 0.7));
            [
                (fore.x, fore.y, 0.0),
                (a.x, a.y, cut.4),
                (b.x, b.y, cut.4),
                (back.x, back.y, 0.0),
            ]
        })
        .collect();
    let ss = [0.0, 1.4 * BLADE_BEVEL, 1.0 - 1.4 * BLADE_BEVEL, 1.0];
    painted_plate(art, xf, &rows, ss, &ts, BLADE, tint, false);
}

/// A [`Art::sweep`] wearing the patch `rect` of `m`'s sheet wrapped
/// round it, however it bends: `t0..t1` of the patch runs from the path's
/// start to its end, and the patch's middle is on the side of `hint`.
/// Smooth, and open at its ends.
fn skinned(
    art: &mut Art,
    path: &[(Vec3, f32, f32)],
    sides: usize,
    hint: Vec3,
    rect: Rect,
    along: (f32, f32),
    m: Mat,
) {
    wound(art, path, (sides, 1), hint, rect, along, m);
}

/// [`skinned`], with the patch going round `times` times in its `sides`,
/// which must divide by it.
fn wound(
    art: &mut Art,
    path: &[(Vec3, f32, f32)],
    (sides, times): (usize, usize),
    hint: Vec3,
    rect: Rect,
    (t0, t1): (f32, f32),
    m: Mat,
) {
    let each = sides / times;
    let last = path.len() - 1;
    let mut far = vec![0.0f32];
    for w in path.windows(2) {
        far.push(far[far.len() - 1] + (w[1].0 - w[0].0).length());
    }
    let rings: Vec<Vec<Vec3>> = (0..=last)
        .map(|i| {
            let (p, rx, rz) = path[i];
            let y = (path[(i + 1).min(last)].0 - path[i.saturating_sub(1)].0).normalize();
            let z = (hint - y * y.dot(hint)).normalize();
            let x = y.cross(z);
            (0..sides)
                .map(|k| {
                    let a = PI / sides as f32 + TAU * k as f32 / sides as f32;
                    p + x * (rx * a.sin()) - z * (rz * a.cos())
                })
                .collect()
        })
        .collect();
    art.smooth(75.0, |art| {
        for i in 0..last {
            for k in 0..sides {
                let k1 = (k + 1) % sides;
                let c = [rings[i][k1], rings[i][k], rings[i + 1][k], rings[i + 1][k1]];
                let first = art.mesh.vertices.len();
                art.quad(c, m);
                for v in &mut art.mesh.vertices[first..] {
                    let p = Vec3::from(v.position);
                    let j = (0..4).find(|&j| c[j] == p).unwrap_or(0);
                    let k = k % each + usize::from(j == 0 || j == 3);
                    let s = k as f32 / each as f32;
                    let t = far[if j < 2 { i } else { i + 1 }] / far[last];
                    v.uv = rect.uv(s, t0 + (t1 - t0) * t);
                }
            }
        }
    });
}

/// The same path again and again up +Y: what [`skinned`] takes for a
/// straight, turned part, from its `(y, radius)`.
fn upright(profile: &[(f32, f32)]) -> Vec<(Vec3, f32, f32)> {
    profile.iter().map(|&(y, r)| (Vec3::Y * y, r, r)).collect()
}

/// Cord wound close round the Y axis from `y0` to `y1`, dyed `dye`.
fn corded(art: &mut Art, y0: f32, y1: f32, r: f32, dye: Vec3) {
    // About a turn to every four and a half millimetres.
    let lengths = ((y1 - y0) / (0.0045 * CORD_TURNS)).round().max(1.0) as usize;
    let m = Mat { tint: dye, ..OWN };
    for k in 0..lengths {
        let at = |k: usize| y0 + (y1 - y0) * k as f32 / lengths as f32;
        let part = upright(&[(at(k), r), (at(k + 1), r)]);
        skinned(art, &part, 7, Vec3::Z, CORD, (0.0, 1.0), m);
    }
}

/// A leather thong wound round a haft from `y0` to `y1`, as
/// [`bound_grip`] winds it but plain and open at its ends, for hafts that
/// have better things to spend their triangles on. `xf` only stretches.
fn grip(art: &mut Art, xf: Affine3A, y0: f32, y1: f32, r: f32) {
    let lengths = ((y1 - y0) / 0.0435).round().max(1.0) as usize;
    let (rx, rz) = (r * xf.matrix3.x_axis.x, r * xf.matrix3.z_axis.z);
    let m = Mat {
        layer: layer::GEAR,
        ..SWORD_GRIP
    };
    for k in 0..lengths {
        let at = |k: usize| Vec3::Y * (y0 + (y1 - y0) * k as f32 / lengths as f32);
        let part = [(at(k), rx, rz), (at(k + 1), rx, rz)];
        skinned(art, &part, 8, Vec3::Z, GRIP, (1.0, 0.0), m);
    }
}

/// A plain hoop of metal round the Y axis of `xf`, `r` out.
fn hooped(art: &mut Art, xf: Affine3A, y0: f32, y1: f32, r: f32, m: Mat) {
    art.smooth(40.0, |a| {
        a.revolve(
            xf,
            &[(y0, 0.92 * r), ((y0 + y1) / 2.0, 1.03 * r), (y1, 0.92 * r)],
            8,
            PI / 8.0,
            false,
            m,
        );
    });
}

/// A cap over the butt of a haft of radius `r`, its foot at `y`: iron, or
/// what a better thing's fittings are of ([`Art::fitting`]).
fn butt(art: &mut Art, xf: Affine3A, y: f32, r: f32) {
    let cap = art.fitting(HEAD);
    art.smooth(60.0, |a| {
        a.revolve(
            xf,
            &[
                (y, 0.0),
                (y + 0.002, 0.75 * r),
                (y + 0.01, 1.14 * r),
                (y + 0.045, 1.08 * r),
            ],
            8,
            PI / 8.0,
            false,
            cap,
        );
    });
}

/// Two strips down the sides of a haft, from under its head: iron, or what
/// a better thing's fittings are of ([`Art::fitting`]).
fn langets(art: &mut Art, y0: f32, y1: f32, x: f32) {
    let strip = art.fitting(HEAD);
    art.mirrored(|a| {
        a.block(
            Vec3::new(x - 0.004, y0, -0.0065),
            Vec3::new(x + 0.0016, y1, 0.0065),
            strip,
        );
    });
}

/// A square iron spike from `a` to `b`.
fn spike(art: &mut Art, a: Vec3, b: Vec3, r: f32, m: Mat) {
    art.revolve(
        along(a, b, 1.0, 1.0),
        &[(0.0, r), (1.0, 0.0)],
        4,
        0.0,
        false,
        m,
    );
}

/// One link of a chain, or a ring: centred on `c`, long along `d` in the
/// YZ plane, seen face on from the side if `open` and edge on if not.
fn link(
    art: &mut Art,
    c: Vec3,
    d: Vec3,
    open: bool,
    radii: Vec2,
    (r, segments): (f32, usize),
    m: Mat,
) {
    let up = if open { Vec3::X } else { Vec3::X.cross(d) };
    let turn = Mat3::from_cols(up.cross(d), up, d);
    art.smooth(80.0, |a| {
        a.transformed(Affine3A::from_mat3_translation(turn, c), |a| {
            a.hoop(Vec3::ZERO, radii, r, segments, 3, m);
        });
    });
}

/// A feather from its quill's root `at`, `along` its length, in the YZ
/// plane, `wide` across.
fn plume(art: &mut Art, at: Vec3, along: Vec3, wide: f32) {
    let side = Vec3::X.cross(along.normalize()) * wide;
    let p = |s: f32, t: f32| at + along * t + side * (s - 0.5);
    art.projected(layer::ARSENAL, FEATHER, p(0.0, 1.0), side, -along, |a| {
        a.sheet(
            &[
                p(0.5, 0.0),
                p(1.0, 0.3),
                p(0.95, 0.78),
                p(0.5, 1.0),
                p(0.05, 0.78),
                p(0.0, 0.3),
            ],
            OWN,
            OWN,
        );
    });
}

/// A bunch of dyed threads hanging from `at` to `foot`, spreading to `r`.
fn tassel(art: &mut Art, at: Vec3, foot: Vec3, r: f32, dye: Vec3) {
    let p = |t: f32| at.lerp(foot, t);
    let m = Mat { tint: dye, ..OWN };
    let hint = if (foot - at).normalize().z.abs() > 0.7 {
        Vec3::Y
    } else {
        Vec3::Z
    };
    let path = [
        (p(0.0), 0.45 * r, 0.45 * r),
        (p(0.2), 0.5 * r, 0.5 * r),
        (p(0.55), 0.95 * r, 0.95 * r),
        (p(1.0), r, r),
        (p(0.97), 0.0, 0.0),
    ];
    skinned(art, &path, 6, hint, TASSEL, (0.0, 1.0), m);
}

/// Gilt metal, engraved, turned round the Y axis through `profile`.
fn gilded(art: &mut Art, profile: &[(f32, f32)]) {
    skinned(art, &upright(profile), 8, Vec3::Z, GILT, (0.0, 1.0), OWN);
}

/// Wood with its bark on, along `path`, its sides even in number.
fn barked(art: &mut Art, path: &[(Vec3, f32, f32)], sides: usize, m: Mat) {
    wound(art, path, (sides, 2), Vec3::Z, RIND, (0.0, 1.0), m);
}

/// A six-sided crystal, standing on `foot`, widest a third of the way up:
/// the frost blue that every caster's is, or glowing on a better thing
/// ([`cut_crystal`]).
fn crystal(art: &mut Art, foot: Vec3, tip: Vec3, r: f32) {
    cut_crystal(
        art,
        along(foot, tip, 1.0, 1.0),
        &[(0.0, 0.0), (0.32, r), (0.55, 0.88 * r), (1.0, 0.0)],
        6,
        PI / 6.0,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How many times the faces of `mesh` close round `p`, outsides out:
    /// 1 inside one solid, 0 outside them all, less than nothing inside one
    /// that is inside out.
    fn wound_round(faces: &[[Vec3; 3]], p: Vec3) -> f32 {
        let angle = |&[a, b, c]: &[Vec3; 3]| {
            let (a, b, c) = (a - p, b - p, c - p);
            let (la, lb, lc) = (a.length(), b.length(), c.length());
            let over = a.dot(b.cross(c));
            let under = la * lb * lc + a.dot(b) * lc + b.dot(c) * la + c.dot(a) * lb;
            2.0 * over.atan2(under)
        };
        faces.iter().map(angle).sum::<f32>() / (4.0 * PI)
    }

    #[test]
    fn no_part_of_a_weapon_is_inside_out() {
        for &form in Form::ALL {
            let mut art = Art::new(SWORD_DENSITY);
            build(form, &mut art);
            let faces: Vec<[Vec3; 3]> = art
                .mesh
                .indices
                .as_chunks::<3>()
                .0
                .iter()
                .map(|t| [t[0], t[1], t[2]].map(|i| art.mesh.vertices[i as usize].position.into()))
                .collect();
            let wrong = faces
                .iter()
                .filter(|&&[a, b, c]| {
                    let n = (b - a).cross(c - a).normalize();
                    // Just before each face is outside what it belongs to;
                    // a sheet that shuts nothing in counts for a half.
                    wound_round(&faces, (a + b + c) / 3.0 + n * 3e-4) < -0.7
                })
                .count();
            assert!(wrong == 0, "{}: {wrong} faces", form.name());
        }
    }

    #[test]
    fn every_form_is_told_apart_from_the_rest_of_its_kind() {
        // By its outline on the flat: no two forms of a kind fill the same
        // places in a picture of both to one scale.
        let filled = |form: Form| {
            let mut art = Art::new(SWORD_DENSITY);
            build(form, &mut art);
            // A crossbow is seen from above; all else from the side.
            let flat = |v: &Vertex| {
                let [x, y, z] = v.position;
                match form.kind() {
                    WeaponKind::Crossbow => Vec2::new(x, z),
                    _ => Vec2::new(z, y),
                }
            };
            let mut cells = std::collections::HashSet::new();
            for t in art.mesh.indices.as_chunks::<3>().0 {
                let p = [t[0], t[1], t[2]].map(|i| flat(&art.mesh.vertices[i as usize]));
                for i in 0..=8 {
                    for j in 0..=8 - i {
                        let (u, v) = (i as f32 / 8.0, j as f32 / 8.0);
                        let q = p[0] + (p[1] - p[0]) * u + (p[2] - p[0]) * v;
                        cells.insert((q / 0.015).round().as_ivec2());
                    }
                }
            }
            cells
        };
        for kind in WeaponKind::ALL {
            let all: Vec<_> = Form::of(kind).map(|f| (f, filled(f))).collect();
            for (i, (a, ca)) in all.iter().enumerate() {
                for (b, cb) in &all[i + 1..] {
                    let both = ca.intersection(cb).count() as f32;
                    let either = ca.union(cb).count() as f32;
                    let alike = both / either;
                    assert!(alike < 0.85, "{} and {}: {alike}", a.name(), b.name());
                }
            }
        }
    }
}
