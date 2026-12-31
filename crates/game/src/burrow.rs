//! The floor over a grub (see [`crate::combat::Burrow`]): heaved up in a low
//! hump that goes along with it while it is under there, breaking up over
//! the whole of what it will hit as it is about to come out, and left broken
//! round the hole a while after.
//!
//! All of it is one thing drawn many times: a broken piece of the paving
//! ([`Model::FloorPiece`]), lying level with the floor and out of sight
//! until something pushes it up. The pieces belong to the floor and not to
//! the grub: each has its own place, turn and size wherever they are asked
//! for, so what goes along is the heaving and not the stones. Nothing is
//! kept between frames.

use std::f32::consts::TAU;

use engine::{
    Scene,
    glam::{Mat4, Quat, Vec2, Vec3},
};

use crate::{
    actors::ModelSet,
    combat::{Combat, Enemy, Feat, Mind},
    models::Model,
    strata::Stratum,
};

/// How far apart the pieces lie, how far each may lie from its place among
/// them, and the least and most of its full size one is.
const APART: f32 = 0.2;
const ASTRAY: f32 = 0.045;
const SIZES: (f32, f32) = (0.8, 1.25);
/// How far a piece that nothing pushes lies under the floor, out of sight.
const FLUSH: f32 = 0.012;
/// What they are multiplied by to match the floor they break out of: the
/// Caves' own, whose texture they have, and the dark paving of the rest.
/// shortcut: one grey for every paving, until one of them stands out.
const IN_CAVES: Vec3 = Vec3::splat(1.35);
const IN_PAVING: Vec3 = Vec3::new(0.5, 0.54, 0.62);

/// The hump over one going along: how far out it reaches, how high it is,
/// and how much it shudders.
const HUMP: Heave = Heave {
    reach: 0.56,
    high: 0.13,
    rim: 0.0,
    hollow: 0.0,
    shakes: 0.012,
};
/// How high the floor is by the time it bursts, and how high its edge is
/// then: enough of a step all round that where it ends is plain.
const BURSTS: f32 = 0.25;
const EDGE: f32 = 0.3;
/// How high the pieces lie round the hole it has made, and how wide the
/// hole is against how far they reach.
const THROWN: f32 = 0.12;
const HOLE: f32 = 0.45;
/// Seconds the broken floor takes to lie down again when it is done with.
const SETTLES: f32 = 0.5;

/// How the floor is pushed up round a place.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Heave {
    /// How far out from the middle of it, in tiles.
    reach: f32,
    /// How high the highest of it is.
    high: f32,
    /// How high its edge is, as a share of that.
    rim: f32,
    /// How far out the hole in the middle of it goes, as a share of its
    /// reach, for one that has been broken through.
    hollow: f32,
    /// How far the pieces jump.
    shakes: f32,
}

/// Something of its own for each piece `(x, y)` and `what`, from 0 to 1.
fn own(x: i32, y: i32, what: i32) -> f32 {
    let mut h = (x.wrapping_mul(374_761_393))
        .wrapping_add(y.wrapping_mul(668_265_263))
        .wrapping_add(what.wrapping_mul(1_274_126_177)) as u32;
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    (h ^ (h >> 16)) as f32 / u32::MAX as f32
}

/// Every piece of floor that `heave` pushes up round `middle` at `time`.
fn pieces(middle: Vec2, heave: Heave, time: f32) -> impl Iterator<Item = Mat4> {
    let span = |at: f32| {
        let (lo, hi) = (at - heave.reach, at + heave.reach);
        (lo / APART).floor() as i32..=(hi / APART).ceil() as i32
    };
    let rows = span(middle.y);
    span(middle.x)
        .flat_map(move |x| rows.clone().map(move |y| (x, y)))
        .filter_map(move |(x, y)| {
            let stray = Vec2::new(own(x, y, 0) - 0.5, own(x, y, 1) - 0.5) * (2.0 * ASTRAY);
            let at = Vec2::new(x as f32, y as f32) * APART + stray;
            let out = at - middle;
            let far = out.length() / heave.reach;
            if far >= 1.0 {
                return None;
            }
            let hump = if far < heave.hollow {
                0.0
            } else {
                1.0 - ((far - heave.hollow) / (1.0 - heave.hollow)).powi(2)
            };
            if hump <= 0.0 {
                return None;
            }
            let uneven = 0.7 + 0.6 * own(x, y, 2);
            let up = heave.high * (heave.rim + (1.0 - heave.rim) * hump) * uneven;
            // Each jumps in its own time, the highest hardest.
            let beat = time * (31.0 + 9.0 * own(x, y, 3)) + TAU * own(x, y, 4);
            let jump = heave.shakes * hump * beat.sin();
            // Leaning out from the middle, and a little any way.
            let away = Vec3::new(out.x, 0.0, out.y).normalize_or_zero();
            let steep = (3.4 * up * far.sqrt()).min(0.85);
            let lean = Quat::from_scaled_axis(Vec3::Y.cross(away) * steep)
                * Quat::from_rotation_x(2.2 * up * (own(x, y, 5) - 0.5))
                * Quat::from_rotation_z(2.0 * jump);
            let size = SIZES.0 + (SIZES.1 - SIZES.0) * own(x, y, 6);
            Some(
                Mat4::from_translation(Vec3::new(at.x, up + jump - FLUSH, at.y))
                    * Mat4::from_quat(lean * Quat::from_rotation_y(TAU * own(x, y, 7)))
                    * Mat4::from_scale(Vec3::splat(size)),
            )
        })
}

/// How the floor is over `enemy`, which is under it: heaped up along its
/// way, or breaking up over all that it will hit.
fn over_it(enemy: &Enemy) -> Heave {
    let Some(p) = enemy.erupting() else {
        return HUMP;
    };
    let radius = enemy.kind.burrow().map_or(HUMP.reach, |b| b.radius);
    // The hump spreads to the full of it at once, and rises from there.
    let spread = (p / 0.2).min(1.0);
    Heave {
        reach: HUMP.reach + (radius - HUMP.reach) * spread,
        high: HUMP.high + (BURSTS - HUMP.high) * p * p,
        rim: EDGE * spread,
        hollow: 0.0,
        shakes: HUMP.shakes + 0.026 * p,
    }
}

/// How the floor is round `enemy`, which is on it: broken by its going
/// down, or by its having come up.
fn round_it(enemy: &Enemy) -> Option<Heave> {
    let broken = |radius: f32, by: f32| Heave {
        reach: 0.8 * radius,
        high: THROWN * by,
        rim: 0.0,
        hollow: HOLE * by.min(1.0),
        shakes: 0.0,
    };
    let radius = enemy.kind.burrow()?.radius;
    if let Mind::Performing { .. } = enemy.mind {
        // Not until its mouth is in the floor.
        let (_, p) = enemy.feat_progress().filter(|(f, _)| *f == Feat::Dive)?;
        let bitten = ((p - 0.6) / 0.4).clamp(0.0, 1.0);
        return (bitten > 0.0).then(|| Heave {
            shakes: 0.02 * bitten,
            hollow: 0.0,
            ..broken(radius, bitten)
        });
    }
    let (_, since) = enemy.since_feat().filter(|(f, _)| *f == Feat::Erupt)?;
    let left = enemy.kind.feat_recover(Feat::Erupt)? - since;
    (left > 0.0).then(|| broken(radius, (left / SETTLES).min(1.0)))
}

/// Adds to `scene` the floor over and round every grub of `combat`, `alpha`
/// of the way from its last tick to this, on a floor of `stratum`.
pub fn draw(
    scene: &mut Scene,
    models: &ModelSet,
    combat: &Combat,
    stratum: Stratum,
    alpha: f32,
    time: f32,
) {
    let tint = if stratum == Stratum::Caves {
        IN_CAVES
    } else {
        IN_PAVING
    };
    let under = combat.under.iter().map(|e| (e, Some(over_it(e))));
    let up = combat.enemies.iter().map(|e| (e, round_it(e)));
    for (enemy, heave) in under.chain(up) {
        let Some(heave) = heave else { continue };
        let at = enemy.prev_pos.lerp(enemy.pos, alpha.clamp(0.0, 1.0));
        for piece in pieces(at, heave, time) {
            scene.draw(models.id(Model::FloorPiece), piece, tint);
        }
    }
}

/// How far the floor lifts whoever stands at `at`, trembling as it does, in
/// tiles: a player looking level does not see the floor under their own
/// feet, so this is how they are told to step off it. Nothing out of reach
/// of what is coming.
pub fn underfoot(combat: &Combat, at: Vec2, alpha: f32, time: f32) -> f32 {
    let lift = |e: &Enemy| {
        let heave = over_it(e);
        let middle = e.prev_pos.lerp(e.pos, alpha.clamp(0.0, 1.0));
        let far = at.distance(middle) / (heave.reach + crate::player::RADIUS);
        let share = 1.0 - far.min(1.0).powi(2);
        (heave.high * 0.6 + heave.shakes * 0.7 * (time * 37.0).sin()) * share
    };
    combat.under.iter().map(lift).fold(0.0, f32::max)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::EnemyKind;

    fn grub(mind: Mind) -> Enemy {
        let mut e = Enemy::new(EnemyKind::Grub, false, 1, Vec2::new(5.3, 4.7));
        e.mind = mind;
        e
    }

    fn about_to_erupt(p: f32) -> Enemy {
        let feat = Feat::Erupt;
        let t = p * EnemyKind::Grub.feat_windup(feat).unwrap();
        grub(Mind::Performing { feat, t })
    }

    /// Where each piece is that shows over the floor.
    fn shown(middle: Vec2, heave: Heave) -> Vec<Vec3> {
        pieces(middle, heave, 0.0)
            .map(|m| m.transform_point3(Vec3::ZERO))
            .filter(|p| p.y > 0.0)
            .collect()
    }

    #[test]
    fn the_floor_breaks_over_all_that_will_be_hit_and_no_more() {
        let radius = EnemyKind::Grub.burrow().unwrap().radius;
        let e = about_to_erupt(0.3);
        let at = shown(e.pos, over_it(&e));
        let out = |p: &Vec3| Vec2::new(p.x, p.z).distance(e.pos);
        assert!(at.iter().all(|p| out(p) < radius));
        // To within a piece of the edge of it, whichever way one looks.
        for i in 0..12 {
            let way = Vec2::from_angle(TAU * i as f32 / 12.0);
            let furthest = at
                .iter()
                .map(|p| (Vec2::new(p.x, p.z) - e.pos).dot(way))
                .fold(0.0, f32::max);
            assert!(furthest > radius - 0.2, "{i}: {furthest}");
        }
    }

    #[test]
    fn it_heaves_higher_and_shakes_harder_till_it_bursts() {
        let mut last = over_it(&grub(Mind::Tunnelling { t: 0.0 }));
        assert_eq!(last, HUMP);
        for p in [0.1, 0.4, 0.7, 1.0] {
            let now = over_it(&about_to_erupt(p));
            assert!(now.high > last.high && now.shakes > last.shakes, "{p}");
            assert!(now.reach >= last.reach);
            last = now;
        }
    }

    #[test]
    fn whoever_stands_on_it_is_lifted_and_shaken_and_nobody_else_is() {
        let e = about_to_erupt(0.8);
        let (on, off) = (e.pos + Vec2::X * 0.15, e.pos + Vec2::X * 1.1);
        let mut combat = Combat::default();
        assert_eq!(underfoot(&combat, on, 1.0, 0.0), 0.0);
        combat.under.push(e);
        let at = |i: i32| underfoot(&combat, on, 1.0, i as f32 / 60.0);
        let (lo, hi) = (0..30)
            .map(at)
            .fold((f32::MAX, 0.0f32), |(lo, hi), x| (lo.min(x), hi.max(x)));
        assert!(lo > 0.05 && hi < 0.2 && hi - lo > 0.02, "{lo} to {hi}");
        // One clear of the blow stands still.
        assert!((0..30).all(|i| underfoot(&combat, off, 1.0, i as f32 / 60.0) == 0.0));
    }

    #[test]
    fn the_hump_goes_along_and_the_stones_stay_where_they_are() {
        let (a, b) = (Vec2::new(5.3, 4.7), Vec2::new(5.36, 4.7));
        let (at, after) = (shown(a, HUMP), shown(b, HUMP));
        assert!(at.len() >= 8, "{}", at.len());
        let same = |p: &Vec3| after.iter().any(|q| p.x == q.x && p.z == q.z);
        assert!(at.iter().filter(|p| same(p)).count() * 3 > at.len() * 2);
    }

    #[test]
    fn a_hole_is_left_round_one_that_has_come_up_and_closes_when_it_is_done() {
        let e = grub(Mind::Idle);
        assert_eq!(round_it(&e), None);
        let recover = EnemyKind::Grub.feat_recover(Feat::Erupt).unwrap();
        let at = |since: f32| {
            let t = e.stats.recover - recover + since;
            let mut e = grub(Mind::Recovering { t });
            e.after = Some(Feat::Erupt);
            round_it(&e)
        };
        let fresh = at(0.1).unwrap();
        assert!(shown(e.pos, fresh).iter().all(|p| {
            let far = Vec2::new(p.x, p.z).distance(e.pos);
            far > 0.9 * HOLE * fresh.reach
        }));
        assert!(at(recover - 0.1).unwrap().high < 0.4 * fresh.high);
        assert_eq!(at(recover + 0.01), None);
    }
}
