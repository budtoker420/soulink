//! What two of the traps throw, as it is seen: the tongue of fire a nozzle in
//! the wall sends over its plate, and the gas that comes up out of a vent and
//! hangs over it.
//!
//! The fire is a drake's ([`crate::breath`]) kept to a pipe: the same billows
//! and torn scraps flung out along one line, small and bright at the mouth and
//! swelling and cooling as they go. The gas is the same soft pictures of light,
//! dim and the wrong colour for any fire, lying low and rolling over itself.
//!
//! Neither remembers anything from one frame to the next.

use std::f32::consts::{FRAC_PI_2, TAU};

use engine::{
    Scene,
    glam::{Mat4, Vec2, Vec3},
};

use crate::{
    actors::{ModelSet, SHOT_HEIGHT},
    breath::{BODY, CLEAR, HOT, LIGHT, PUFF, SPENT, TOO_NEAR, smooth},
    fire::{Flame, chance},
    models::{Blaze, Model},
};

/// How much of a jet there is to each tile of it, billows and then scraps, and
/// the most of each however far it reaches.
const PER_TILE: (f32, f32) = (14.0, 26.0);
const MOST: (usize, usize) = (56, 104);
/// How far either side of its line the middle of any of it strays, at the mouth
/// and at the end, in tiles.
const SPREAD: (f32, f32) = (0.015, 0.2);
/// How wide a billow and a scrap are, at the mouth and at the end, in tiles.
const BILLOW: (f32, f32) = (0.12, 0.62);
const SCRAP: (f32, f32) = (0.07, 0.19);
/// Seconds anything in it lasts, mouth to end.
const LIFE: f32 = 0.34;
/// The glow of the floor under it: how many pictures, and the colour of each.
const BEDS: usize = 4;
const BED: Vec3 = Vec3::new(0.16, 0.038, 0.007);
/// How bright it is and how far that reaches. It is all its light there is.
const JET_LIGHT: (f32, f32) = (3.2, 4.4);

/// How many puffs a cloud is, whatever its size; those that stand up out of the
/// vent as it opens; and what lies on the floor under it, to its very edge.
const PUFFS: usize = 40;
const PLUME: usize = 6;
const POOLS: usize = 2;
/// How wide a puff is, against the cloud's radius.
const PUFF_WIDE: f32 = 0.85;
/// Gas: yellow and green and dim, for it is added to what is behind it, and
/// that is to be seen.
const GAS: Vec3 = Vec3::new(0.104, 0.16, 0.018);
const POOL: Vec3 = Vec3::new(0.085, 0.135, 0.014);
/// Seconds it takes to come up out of the vent, and to thin away at the last.
const SWELLS: f32 = 0.9;
const THINS: f32 = 1.6;

/// How much is seen of what is at `at`: nothing of it in the eye itself.
fn clear_of(eye: Vec3, at: Vec3) -> f32 {
    smooth((at.distance(eye) - TOO_NEAR) / (CLEAR - TOO_NEAR))
}

/// A picture lying on the floor about `pos`, `wide` tiles across.
fn lying(pos: Vec2, high: f32, turn: f32, wide: f32) -> Mat4 {
    Mat4::from_translation(Vec3::new(pos.x, high, pos.y))
        * Mat4::from_rotation_y(turn)
        * Mat4::from_rotation_x(FRAC_PI_2)
        * Mat4::from_scale(Vec3::splat(wide / PUFF))
}

/// A card at `at`, turned to `eye`, standing along `up`.
fn card(at: Vec3, up: Vec3, eye: Vec3, roll: f32, size: Vec2) -> Mat4 {
    let flame = Flame {
        foot: at,
        up,
        size: 1.0,
        phase: 0.0,
    };
    flame.card(at, eye, roll, size.x / PUFF, size.y / PUFF)
}

/// Its own place in the flicker for a thing at `pos`.
fn phase_at(pos: Vec2) -> f32 {
    (pos.x * 12.9898 + pos.y * 78.233).rem_euclid(TAU)
}

/// Every picture of a jet, as [`draw_jet`] has it.
fn jet_cards(
    mouth: Vec2,
    dir: Vec2,
    reach: f32,
    strength: f32,
    eye: Vec3,
    time: f32,
) -> Vec<(Blaze, Mat4, Vec3)> {
    let strength = strength.clamp(0.0, 1.0);
    if strength <= 0.0 || reach <= 0.0 {
        return Vec::new();
    }
    let (ahead, side) = (Vec3::new(dir.x, 0.0, dir.y), dir.perp());
    let from = Vec3::new(mouth.x, SHOT_HEIGHT, mouth.y);
    // Weak, it only gutters at the mouth.
    let far = reach * (0.15 + 0.85 * strength);
    let bright = strength.sqrt();
    let phase = phase_at(mouth);
    let many = |per: f32, most: usize| ((per * reach).ceil() as usize).min(most);
    let (billows, scraps) = (many(PER_TILE.0, MOST.0), many(PER_TILE.1, MOST.1));
    let mut out = Vec::with_capacity(billows + scraps + BEDS);
    for k in 0..billows + scraps {
        let billow = k < billows;
        let first = |salt: f32| chance(phase, k, 0.0, salt);
        let turn = time / (LIFE * (0.8 + 0.4 * first(8.0))) + first(9.0);
        let (n, age) = (turn.floor(), turn - turn.floor());
        let own = |salt: f32| chance(phase, k, n, salt);
        // Driven hard, and slowed a little by the air.
        let share = 1.0 - (1.0 - age).powf(1.3);
        // What is widest at the end stops short by half of that, so that no
        // fire is seen past where it burns.
        let wide = if billow { BILLOW } else { SCRAP };
        let wide = (wide.0 + (wide.1 - wide.0) * share) * (0.75 + 0.5 * own(3.0));
        let gone = (far - 0.3 * wide).max(0.0) * share;
        let strays = (SPREAD.0 + (SPREAD.1 - SPREAD.0) * smooth(1.4 * share)) * own(1.0).sqrt();
        let round = TAU * own(2.0);
        let off = side * (strays * round.cos());
        // It licks upward as it spends itself.
        let high = strays * round.sin() + 0.1 * share * share;
        let at = from + ahead * gone + Vec3::new(off.x, high, off.y);
        let fade = bright * clear_of(eye, at) * (age * 12.0).min(1.0) * (1.0 - age).powf(0.45);
        let tint = BODY
            .lerp(HOT, smooth(1.0 - 2.2 * share))
            .lerp(SPENT, smooth(1.5 * age - 0.65));
        out.push(if billow {
            let roll = TAU * own(4.0) + 3.0 * (own(5.0) - 0.5) * age;
            let pose = card(at, Vec3::Y, eye, roll, Vec2::new(wide, 0.8 * wide));
            (Blaze::Smoke, pose, tint * (2.6 * fade))
        } else {
            let up = (ahead + Vec3::Y * (0.1 + 0.7 * age * age)).normalize();
            let roll = (own(4.0) - 0.5) * (0.3 + 1.6 * age);
            let flip = if own(5.0) > 0.5 { 1.0 } else { -1.0 };
            let pose = card(at, up, eye, roll, Vec2::new(flip * wide, 2.6 * wide));
            let which = Blaze::Lick((own(7.0) > 0.5) as u8);
            (which, pose, tint * (3.0 * fade))
        });
    }
    for k in 0..BEDS {
        let along = far * (k as f32 + 0.5) / BEDS as f32;
        let wide = (far / BEDS as f32 * 1.9).clamp(0.5, 1.1);
        let pose = lying(
            mouth + dir * along,
            0.007 + 0.0015 * k as f32,
            1.9 * k as f32 + 0.9 * time,
            wide,
        );
        out.push((Blaze::Smoke, pose, BED * strength));
    }
    out
}

/// Adds a flame trap's fire to `scene`: a tongue of it out of the nozzle at
/// `mouth` (on the face of the wall, at the height a dart flies), straight along
/// `dir`, a unit vector, for `reach` tiles. `strength` eases it in and out, from 0
/// (nothing at all) to 1. `time` runs its flicker.
///
/// It costs at most 164 cards and throws one light.
#[allow(dead_code, clippy::too_many_arguments)] // wired by the traps' rules
pub fn draw_jet(
    scene: &mut Scene,
    models: &ModelSet,
    mouth: Vec2,
    dir: Vec2,
    reach: f32,
    strength: f32,
    camera: Vec3,
    time: f32,
) {
    let cards = jet_cards(mouth, dir, reach, strength, camera, time);
    if cards.is_empty() {
        return;
    }
    for (which, pose, tint) in cards {
        scene.draw_fire(models.id(Model::Fire(which)), pose, tint);
    }
    let strength = strength.clamp(0.0, 1.0);
    let flicker = 1.0 + 0.1 * (time * 31.0).sin() + 0.07 * (time * 53.0).sin();
    let over = mouth + dir * (0.45 * reach * strength).max(0.1);
    scene.light(
        Vec3::new(over.x, SHOT_HEIGHT, over.y),
        LIGHT * (JET_LIGHT.0 * strength * flicker),
        JET_LIGHT.1,
    );
}

/// Every picture of a cloud, as [`draw_cloud`] has it.
fn cloud_cards(
    pos: Vec2,
    radius: f32,
    age: f32,
    left: f32,
    eye: Vec3,
    time: f32,
) -> Vec<(Blaze, Mat4, Vec3)> {
    let thick = smooth(age / 0.25) * smooth(left / THINS);
    if thick <= 0.0 || radius <= 0.0 {
        return Vec::new();
    }
    // Fast at first, and the last of the way slowly.
    let swelled = 1.0 - (1.0 - (age / SWELLS).clamp(0.0, 1.0)).powi(3);
    let phase = phase_at(pos);
    let mut out = Vec::with_capacity(PUFFS + PLUME + POOLS);
    for k in 0..PUFFS {
        let own = |salt: f32| chance(phase, k, 0.0, salt);
        // Scattered as evenly as seeds in a sunflower, and the whole of it
        // turning slowly, the middle the quicker.
        let share = ((k as f32 + 0.5) / PUFFS as f32).sqrt();
        let wide = PUFF_WIDE * radius * (0.8 + 0.4 * own(1.0));
        let sway = 0.06 * radius * (time * (0.5 + 0.5 * own(2.0)) + TAU * own(3.0)).sin();
        // A puff is seen to about a third of its card either side of its
        // middle: the outermost end where the cloud does.
        let out_to = ((radius - 0.33 * wide) * share + sway).max(0.0) * swelled;
        let way = Vec2::from_angle(phase + 2.4 * k as f32 + (0.2 - 0.1 * share) * time);
        let on = pos + way * out_to;
        // Heaped over the vent and low at the edge.
        let high = (0.1 + 0.42 * own(4.0) * (1.15 - share))
            * (0.3 + 0.7 * swelled)
            * (1.0 + 0.12 * (time * 0.9 + TAU * own(5.0)).sin());
        let at = Vec3::new(on.x, high, on.y);
        let spin = if own(6.0) > 0.5 { 0.35 } else { -0.35 };
        let size = Vec2::new(wide, 0.62 * wide) * (0.35 + 0.65 * swelled);
        let pose = card(
            at,
            Vec3::Y,
            eye,
            0.5 * (spin * time + TAU * own(7.0)).sin(),
            size,
        );
        let tint = GAS * (thick * clear_of(eye, at) * (0.4 + 1.2 * own(8.0)));
        out.push((Blaze::Smoke, pose, tint));
    }
    // Still coming out of the grate, as long as it swells.
    let venting = thick * smooth(2.0 - 1.4 * age / SWELLS);
    for k in (0..PLUME).filter(|_| venting > 0.0) {
        let turn = time / 0.5 + k as f32 / PLUME as f32;
        let (n, up) = (turn.floor(), turn - turn.floor());
        let strays = Vec2::from_angle(TAU * chance(phase, k, n, 1.0)) * (0.16 * up);
        let at = Vec3::new(pos.x + strays.x, 0.05 + 0.75 * up, pos.y + strays.y);
        let wide = 0.18 + 0.4 * up;
        let pose = card(
            at,
            Vec3::Y,
            eye,
            TAU * chance(phase, k, n, 2.0),
            Vec2::splat(wide),
        );
        let fade = venting * clear_of(eye, at) * (up * 5.0).min(1.0) * (1.0 - up);
        out.push((Blaze::Smoke, pose, GAS * (2.4 * fade)));
    }
    for k in 0..POOLS {
        let way = if k % 2 == 0 { 0.3 } else { -0.22 };
        // Its picture fades out short of its edge.
        let wide = 2.3 * radius * (0.25 + 0.75 * swelled);
        let pose = lying(pos, 0.008 + 0.002 * k as f32, phase + way * time, wide);
        out.push((Blaze::Smoke, pose, POOL * thick));
    }
    out
}

/// Adds a vent's gas to `scene`: a low cloud of it about `pos`, `age` seconds
/// after it was let out and with `left` seconds to go, hanging out to `radius`
/// tiles and no further, which is as far as it hurts. It can be seen through from
/// any side, and from inside. `time` runs its drift.
///
/// It costs 48 cards at the most, whatever its size, and throws no light.
#[allow(dead_code, clippy::too_many_arguments)] // wired by the traps' rules
pub fn draw_cloud(
    scene: &mut Scene,
    models: &ModelSet,
    pos: Vec2,
    radius: f32,
    age: f32,
    left: f32,
    camera: Vec3,
    time: f32,
) {
    for (which, pose, tint) in cloud_cards(pos, radius, age, left, camera, time) {
        scene.draw_fire(models.id(Model::Fire(which)), pose, tint);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MOUTH: Vec2 = Vec2::new(2.0, 5.5);
    const EYE: Vec3 = Vec3::new(5.0, 0.82, 9.0);

    fn bright(cards: &[(Blaze, Mat4, Vec3)]) -> f32 {
        cards.iter().map(|c| c.2.max_element()).sum()
    }

    /// Where the middle of each is, and half of how wide it is.
    fn placed(cards: &[(Blaze, Mat4, Vec3)]) -> Vec<(Vec3, f32)> {
        let half = |m: &Mat4| m.transform_vector3(Vec3::X).length() * PUFF / 2.0;
        cards
            .iter()
            .map(|(_, m, _)| (m.transform_point3(Vec3::ZERO), half(m)))
            .collect()
    }

    #[test]
    fn a_jet_keeps_to_its_line_and_reaches_the_end_of_it() {
        for reach in [1.5, 4.0, 9.0] {
            let mut furthest = 0.0f32;
            for i in 0..60 {
                let cards = jet_cards(MOUTH, Vec2::X, reach, 1.0, EYE, 0.037 * i as f32);
                assert!(cards.len() <= MOST.0 + MOST.1 + BEDS);
                for (at, _) in placed(&cards) {
                    let gone = at.x - MOUTH.x;
                    assert!((-0.01..=reach).contains(&gone), "{at}");
                    assert!((at.z - MOUTH.y).abs() <= SPREAD.1 + 1e-4, "{at}");
                    assert!(at.y > 0.0 && at.y < 1.0, "{at}");
                    furthest = furthest.max(gone);
                }
            }
            assert!(furthest > 0.85 * reach, "{furthest} of {reach}");
        }
    }

    #[test]
    fn a_jet_eases_in_and_out_with_one_light_or_none() {
        let models = ModelSet::empty();
        let drawn = |strength: f32| {
            let mut scene = Scene::new();
            let m = &models;
            draw_jet(&mut scene, m, MOUTH, Vec2::NEG_Y, 4.0, strength, EYE, 0.6);
            scene
        };
        assert!(drawn(0.0).is_empty());
        let mut last = 0.0;
        for k in 1..=10 {
            let scene = drawn(0.1 * k as f32);
            assert_eq!((scene.light_count(), scene.refused()), (1, 0));
            assert!(scene.instances().iter().all(|i| i.fire));
            let light = scene.lights()[0].color.x;
            assert!(light > last && light < 4.0, "{light}");
            last = light;
        }
        let of = |strength| bright(&jet_cards(MOUTH, Vec2::X, 4.0, strength, EYE, 0.6));
        assert!(of(0.05) < 0.35 * of(1.0));
        // Fire, and never white.
        for (_, _, tint) in jet_cards(MOUTH, Vec2::X, 4.0, 1.0, EYE, 0.6) {
            assert!(tint.x >= 1.5 * tint.y && tint.y >= tint.z, "{tint}");
        }
    }

    #[test]
    fn a_cloud_swells_to_where_it_hurts_and_no_further() {
        for radius in [0.8, 1.5, 2.5] {
            let reach = |age: f32| {
                let cards = cloud_cards(MOUTH, radius, age, 5.0, EYE, age);
                assert!(cards.len() <= PUFFS + PLUME + POOLS);
                // What lies on the floor says it as well as the puffs do.
                placed(&cards[..PUFFS])
                    .iter()
                    .map(|(at, half)| {
                        assert!(at.y > 0.0 && at.y < 0.7, "{at}");
                        Vec2::new(at.x, at.z).distance(MOUTH) + 0.66 * half
                    })
                    .fold(0.0, f32::max)
            };
            for i in 1..40 {
                let out = reach(0.2 * i as f32);
                assert!(out < 1.08 * radius, "{out} of {radius}");
            }
            assert!(reach(0.1) < 0.7 * radius);
            assert!(reach(3.0) > 0.9 * radius, "{} of {radius}", reach(3.0));
        }
    }

    #[test]
    fn a_cloud_is_gas_thins_out_and_is_seen_through() {
        let of = |age, left| bright(&cloud_cards(MOUTH, 1.5, age, left, EYE, 2.0));
        assert_eq!(of(0.0, 5.0), 0.0);
        assert_eq!(of(3.0, 0.0), 0.0);
        assert!(of(3.0, 0.4) < 0.3 * of(3.0, 5.0));
        for t in 0..20 {
            let t = 0.4 * t as f32;
            let cards = cloud_cards(MOUTH, 1.5, 3.0, 5.0, EYE, t);
            // Greener than it is yellow, and nothing like fire.
            assert!(
                cards
                    .iter()
                    .all(|c| c.2.y > c.2.x && c.2.x > 4.0 * c.2.z || c.2 == Vec3::ZERO)
            );
            // Along any look through it, all of it together adds well under
            // half of white to what is behind.
            for k in -6..=6 {
                let past = Vec3::new(MOUTH.x + 0.25 * k as f32, 0.25, MOUTH.y);
                let look = (past - EYE).normalize();
                let sum: f32 = cards
                    .iter()
                    .zip(placed(&cards))
                    .map(|((_, m, tint), (at, half))| {
                        let off = EYE + look * look.dot(at - EYE) - at;
                        let up = m.transform_vector3(Vec3::Y).normalize();
                        let tall = m.transform_vector3(Vec3::Y).length() * PUFF / 2.0;
                        let y = off.dot(up);
                        let x = (off - up * y).length();
                        // A puff's picture: half lit in its middle, as sRGB.
                        let painted = 0.5 * (1.0 - (x / half).hypot(y / tall)).max(0.0);
                        tint.y * painted.powf(2.2)
                    })
                    .sum();
                assert!(sum < 0.4, "{sum}");
            }
        }
    }

    #[test]
    fn a_cloud_throws_no_light() {
        let (mut scene, models) = (Scene::new(), ModelSet::empty());
        draw_cloud(&mut scene, &models, MOUTH, 1.5, 0.8, 3.0, EYE, 2.0);
        assert_eq!((scene.light_count(), scene.refused()), (0, 0));
        assert_eq!(scene.len(), PUFFS + PLUME + POOLS);
        // Nor does it put a picture in the eye of whoever stands in it.
        let inside = Vec3::new(MOUTH.x, 0.5, MOUTH.y);
        for (_, m, tint) in cloud_cards(MOUTH, 1.5, 2.0, 3.0, inside, 2.0) {
            let near = m.transform_point3(Vec3::ZERO).distance(inside) < TOO_NEAR;
            assert!(!near || tint == Vec3::ZERO);
        }
    }
}
