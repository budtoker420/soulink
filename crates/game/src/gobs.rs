//! The fire an imp or a slag golem throws as it is seen (see
//! [`crate::combat::Lob`]): gathering in the cup of its hand, going over in a
//! high arc, and burning on the floor where it comes down; and the floor
//! alight round a golem that has brought its fists down on it.
//!
//! It is the same fire as a torch's ([`crate::fire`]), smaller: one flame in
//! the hand and one round the gob, blown back along its flight, and over a
//! burning floor a scatter of them out to the edge of what burns, so that
//! what is seen alight is what hurts. The fight knows only when and where a
//! gob comes down; the arc is drawn here.
//!
//! Each fire throws light, but only the [`MOST_LIGHTS`] nearest the eye do:
//! the renderer has room for so many lights in all
//! ([`engine::scene::MAX_LIGHTS`]) and drops the furthest of them, and the
//! torches on the walls are not to go dark because the floor is burning.

use std::f32::consts::TAU;

use engine::{
    Scene,
    glam::{Mat4, Vec2, Vec3},
};

use crate::{
    actors::ModelSet,
    anim,
    combat::{Blaze, Combat, EnemyKind, Lobbed},
    fire::{Flame, Seen},
    models::{self, Model},
};

/// Seconds in a tick of the fight.
const TICK: f32 = 1.0 / 60.0;

/// How high the hand lets go of a gob, in tiles: at the top of its reach. And
/// how far over the straight line from there to the floor the arc rises at
/// its middle: high enough to go over anybody's head, under a ceiling at
/// 1.5. An imp's, thrown up from low down, and a slag golem's, hurled from
/// over its shoulder.
const IMPS_ARC: (f32, f32) = (0.46, 1.02);
const GOLEMS_ARC: (f32, f32) = (1.08, 0.62);

/// How big a gob's flame is against a wall torch's, and what the hand holds
/// by the time it throws; and the hot heart of it, a soft ball of light: how
/// wide it is in tiles, at a gob's full size, and its colour, ember and
/// never white.
const GOB_FLAME: f32 = 0.62;
const HAND_FLAME: f32 = 0.5;
const HEART_WIDE: f32 = 0.17;
const HEART: Vec3 = Vec3::new(1.5, 0.42, 0.07);
/// How fast that turns over, in radians a second.
const TUMBLE: f32 = 7.0;
/// How wide the picture of a puff is as it is modelled ([`models::Blaze`]).
const PUFF: f32 = 0.1;

/// The flames on a floor burning as wide as an imp's gob sets it, and the most
/// there are on one that burns wider: spread thinner, since the glow under
/// them says where it burns and each is several pictures to draw. And how big
/// one is in the middle and at the edge.
const FLAMES: usize = 15;
const FLAMES_OVER: f32 = 0.75;
const MOST_FLAMES: usize = 28;
const MIDDLE_FLAME: f32 = 0.82;
const EDGE_FLAME: f32 = 0.46;
/// How far out the last of them stands, as a share of how far the fire
/// reaches: with its own width, to the very edge.
const OUTERMOST: f32 = 0.9;
/// The glow of the floor itself under them, lying on it out to the edge of
/// what burns: how many pictures of it over one another, turning slowly so
/// that it crawls, its colour (a dull red-orange, all of them together) and
/// how far over the floor the lowest lies.
const BEDS: usize = 3;
const BED: Vec3 = Vec3::new(0.62, 0.15, 0.028);
const BED_TURN: f32 = 0.35;
const BED_LIES: f32 = 0.006;
/// Seconds a floor takes to be well alight, starting from a flare as the gob
/// bursts, and to die down at the last.
const FLARE: f32 = 0.3;
const DYING: f32 = 0.5;

/// The fire's light: a torch's, a shade redder. How bright and how far it
/// reaches in the hand, in the air and on the floor. A burning floor is a
/// big low fire, but it is not a wall torch.
const LIGHT: Vec3 = Vec3::new(1.0, 0.52, 0.22);
const HAND_LIGHT: (f32, f32) = (1.3, 2.0);
const GOB_LIGHT: (f32, f32) = (1.7, 2.8);
const FLOOR_LIGHT: (f32, f32) = (2.4, 3.6);
/// How high over a burning floor its light hangs.
const FLOOR_LIGHT_HIGH: f32 = 0.28;
/// How many of these fires throw light at once: those nearest the eye.
pub const MOST_LIGHTS: usize = 4;
/// Past this many tiles from the eye none of it is drawn: the fog has it.
const FAR: f32 = 13.0;

/// Where `lob` is `share` of the way (0 to 1) through its flight: from the
/// hand, over in a high arc, to the floor.
pub fn arc(lob: &Lobbed, share: f32) -> Vec3 {
    let s = share.clamp(0.0, 1.0);
    let over = lob.from.lerp(lob.to, s);
    let (let_go, rise) = match lob.kind {
        EnemyKind::SlagGolem => GOLEMS_ARC,
        _ => IMPS_ARC,
    };
    let high = let_go * (1.0 - s) + 4.0 * rise * s * (1.0 - s);
    Vec3::new(over.x, high, over.y)
}

/// How far through its flight `lob` is, `late` seconds before its last tick.
fn share(lob: &Lobbed, late: f32) -> f32 {
    ((lob.t - late) / lob.flight.max(1e-3)).clamp(0.0, 1.0)
}

/// A place in the flicker for a fire at `pos`, in radians: its own.
fn phase_at(pos: Vec2) -> f32 {
    (pos.x * 12.9898 + pos.y * 78.233).rem_euclid(TAU)
}

/// How bright a fire burns at `time`, around 1: a torch's flicker, livelier.
fn flicker(time: f32, phase: f32) -> f32 {
    1.0 + 0.09 * (time * 8.7 + phase).sin() + 0.06 * (time * 15.3 + 1.7 * phase).sin()
}

/// How high a burning floor burns, from 0 (out) to 1 (steady), and over 1
/// for the moment the gob bursts: `left` seconds of its `lasts` to go.
fn burning(blaze: &Blaze) -> f32 {
    let lit = (blaze.lasts - blaze.left).max(0.0);
    let flare = (1.0 - lit / FLARE).max(0.0);
    let dying = (blaze.left / DYING).clamp(0.0, 1.0);
    (1.0 + 0.7 * flare * flare) * dying
}

/// How many flames there are on a floor that burns `radius` tiles out.
fn flames_on(radius: f32) -> usize {
    let wider = (radius / FLAMES_OVER).powi(2);
    ((FLAMES as f32 * wider).round() as usize).clamp(FLAMES, MOST_FLAMES)
}

/// The flames on a burning floor, each on a spot of its own, scattered as
/// evenly as seeds in a sunflower, biggest in the middle.
fn flames(blaze: &Blaze) -> impl Iterator<Item = Flame> + '_ {
    let burning = burning(blaze);
    let phase = phase_at(blaze.pos);
    // Spreading from the middle as it bursts.
    let lit = (blaze.lasts - blaze.left).max(0.0);
    let spread = 0.35 + 0.65 * (lit / (0.5 * FLARE)).min(1.0);
    let count = flames_on(blaze.radius);
    (0..count).map(move |i| {
        let out = (i as f32 / (count - 1) as f32).sqrt();
        let way = phase + i as f32 * 2.4;
        let at =
            blaze.pos + Vec2::new(way.cos(), way.sin()) * (out * OUTERMOST * blaze.radius * spread);
        let size = MIDDLE_FLAME + (EDGE_FLAME - MIDDLE_FLAME) * out;
        Flame {
            foot: Vec3::new(at.x, 0.0, at.y),
            // Drawn in a little to the middle, as the flames of one fire are.
            up: Vec3::new(-0.16 * out * way.cos(), 1.0, -0.16 * out * way.sin()).normalize(),
            // They sink into the floor as they die: fire is only light, so
            // small is gone.
            size: size * burning.sqrt(),
            phase: phase + i as f32 * 1.9,
        }
    })
}

/// The glow lying on a burning floor, picture by picture: each flat on it,
/// face up, reaching as far as the fire does.
fn beds(blaze: &Blaze, time: f32) -> impl Iterator<Item = Mat4> + '_ {
    let phase = phase_at(blaze.pos);
    (0..BEDS).map(move |i| {
        let way = if i % 2 == 0 { 1.0 } else { -1.0 };
        let turn = phase + i as f32 * 2.1 + way * BED_TURN * time;
        let lies = BED_LIES + 0.002 * i as f32;
        Mat4::from_translation(Vec3::new(blaze.pos.x, lies, blaze.pos.y))
            * Mat4::from_rotation_y(turn)
            * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2)
            * Mat4::from_scale(Vec3::splat(2.0 * blaze.radius / PUFF))
    })
}

/// A light a fire throws: where, its colour and how far it reaches.
type Light = (Vec3, Vec3, f32);

fn light((bright, reach): (f32, f32), at: Vec3, k: f32) -> Light {
    (at, LIGHT * (bright * k), reach)
}

/// A card at `at` turned square to `eye`, which its -Z faces.
fn turned(at: Vec3, eye: Vec3) -> Mat4 {
    let to_eye = (eye - at).normalize_or(Vec3::Z);
    let left = to_eye.cross(Vec3::Y).normalize_or(Vec3::X);
    Mat4::from_cols(
        left.extend(0.0),
        left.cross(to_eye).extend(0.0),
        (-to_eye).extend(0.0),
        at.extend(1.0),
    )
}

/// A gob, or what there is of one, burning at `at`: its heart and the flame
/// round it, `size` against a torch's, streaming the way `up`.
#[allow(clippy::too_many_arguments)]
fn gob(
    scene: &mut Scene,
    models: &ModelSet,
    at: Vec3,
    up: Vec3,
    size: f32,
    phase: f32,
    eye: Vec3,
    time: f32,
    glow: f32,
) {
    let heart = turned(at, eye)
        * Mat4::from_rotation_z(phase + time * TUMBLE)
        * Mat4::from_scale(Vec3::splat(HEART_WIDE / PUFF * size / GOB_FLAME));
    let puff = models.id(Model::Fire(models::Blaze::Smoke));
    scene.draw_fire(puff, heart, HEART * glow);
    Flame {
        // Its foot in the heart of it, so that the heart is in the flame.
        foot: at - up * (0.03 * size),
        up,
        size,
        phase,
    }
    .draw(scene, models, Seen::From(eye), time, glow);
}

/// Adds every fire thrown and every floor alight to `scene` as it is seen from `eye` at
/// `time`, `alpha` of the way through the last tick. `brightness` (0 to 1)
/// dims it all, for fades.
pub fn draw(
    scene: &mut Scene,
    models: &ModelSet,
    combat: &Combat,
    eye: Vec3,
    alpha: f32,
    time: f32,
    brightness: f32,
) {
    let brightness = brightness.clamp(0.0, 1.0);
    let near = |p: Vec3| p.distance_squared(eye) < FAR * FAR;
    let mut lights: Vec<Light> = Vec::new();
    for (index, enemy) in combat.enemies.iter().enumerate() {
        if enemy.feat_progress().is_none() {
            continue;
        }
        let (parts, _) = anim::enemy_parts(enemy, alpha, time, index);
        let Some((at, grown)) = anim::gathering_fire(enemy, &parts) else {
            continue;
        };
        if !near(at) {
            continue;
        }
        let phase = index as f32 * 2.4;
        let glow = flicker(time, phase) * brightness;
        let size = HAND_FLAME * grown;
        gob(scene, models, at, Vec3::Y, size, phase, eye, time, glow);
        lights.push(light(HAND_LIGHT, at, glow * grown));
    }
    let late = (1.0 - alpha.clamp(0.0, 1.0)) * TICK;
    for lob in &combat.lobs {
        let s = share(lob, late);
        let at = arc(lob, s);
        if !near(at) {
            continue;
        }
        // Blown back the way it came, and still fire: never pointing down.
        let ahead = arc(lob, s + 0.02) - arc(lob, s - 0.02);
        let back = -ahead.normalize_or_zero();
        let up = (Vec3::new(back.x, back.y.max(0.0), back.z) + 0.5 * Vec3::Y).normalize();
        let phase = phase_at(lob.to);
        let glow = flicker(time, phase) * brightness;
        gob(scene, models, at, up, GOB_FLAME, phase, eye, time, glow);
        lights.push(light(GOB_LIGHT, at, glow));
    }
    for blaze in &combat.blazes {
        let middle = Vec3::new(blaze.pos.x, FLOOR_LIGHT_HIGH, blaze.pos.y);
        let burning = burning(blaze);
        if !near(middle) || burning <= 0.0 {
            continue;
        }
        let phase = phase_at(blaze.pos);
        for flame in flames(blaze) {
            let glow = flicker(time, flame.phase) * brightness * burning.min(1.0);
            flame.draw(scene, models, Seen::From(eye), time, glow);
        }
        let glow = flicker(time, phase) * brightness * burning;
        for bed in beds(blaze, time) {
            let puff = models.id(Model::Fire(models::Blaze::Smoke));
            scene.draw_fire(puff, bed, BED * (glow / BEDS as f32));
        }
        lights.push(light(FLOOR_LIGHT, middle, glow));
    }
    lights.sort_by(|a, b| {
        a.0.distance_squared(eye)
            .total_cmp(&b.0.distance_squared(eye))
    });
    for (at, colour, reach) in lights.into_iter().take(MOST_LIGHTS) {
        scene.light(at, colour, reach);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        combat::{Enemy, Feat, Mind},
        models::{TONGUE_HEIGHT, part},
    };

    const EYE: Vec3 = Vec3::new(4.5, 0.82, 8.5);

    fn thrown(kind: EnemyKind, t: f32) -> Lobbed {
        let lob = kind.lob().unwrap();
        Lobbed {
            kind,
            elite: false,
            from: Vec2::new(4.5, 2.5),
            to: Vec2::new(4.5, 7.5),
            flight: lob.flight,
            t,
            radius: lob.radius,
            damage: 10.0,
            burn: 5.0,
            lasts: lob.lasts,
        }
    }

    fn burnt(left: f32) -> Blaze {
        let lob = EnemyKind::Imp.lob().unwrap();
        Blaze {
            kind: EnemyKind::Imp,
            pos: Vec2::new(4.5, 6.5),
            radius: lob.radius,
            lasts: lob.lasts,
            left,
            burn: 5.0,
            beat: 0.5,
        }
    }

    fn seen(combat: &Combat, alpha: f32, brightness: f32) -> Scene {
        let mut scene = Scene::new();
        let models = ModelSet::empty();
        draw(&mut scene, &models, combat, EYE, alpha, 0.7, brightness);
        scene
    }

    #[test]
    fn a_gob_goes_over_high_from_the_hand_to_the_floor() {
        for (kind, let_go) in [
            (EnemyKind::Imp, IMPS_ARC.0),
            (EnemyKind::SlagGolem, GOLEMS_ARC.0),
        ] {
            let Lobbed {
                flight, from, to, ..
            } = thrown(kind, 0.0);
            let at = |t: f32| {
                let mut combat = Combat::default();
                combat.lobs.push(thrown(kind, t));
                let scene = seen(&combat, 1.0, 1.0);
                // One light, where the gob is, and all of it light.
                assert_eq!(scene.light_count(), 1);
                assert!(scene.instances().iter().all(|i| i.glow && !i.held));
                scene.lights()[0].position
            };
            let start = at(0.0);
            assert!(Vec2::new(start.x, start.z).distance(from) < 1e-4);
            assert!((start.y - let_go).abs() < 1e-4);
            let end = at(flight);
            assert!(Vec2::new(end.x, end.z).distance(to) < 1e-4 && end.y.abs() < 1e-4);
            // Over the player's head at its height, and never into the
            // ceiling.
            let top = (0..=100)
                .map(|i| at(flight * i as f32 / 100.0).y)
                .fold(0.0, f32::max);
            assert!((1.1..1.35).contains(&top), "{kind:?}: {top}");
            let high = at(flight / 2.0).y;
            assert!(high > crate::player::EYE_HEIGHT + 0.3, "{kind:?}: {high}");
            // Between two ticks it is between where it was and where it is.
            let mut combat = Combat::default();
            combat.lobs.push(thrown(kind, 0.3));
            let part = |alpha| seen(&combat, alpha, 1.0).lights()[0].position;
            assert!(part(0.0).distance(at(0.3 - TICK)) < 1e-4);
            assert!(part(0.5).z > part(0.0).z && part(0.5).z < part(1.0).z);
        }
    }

    #[test]
    fn a_floor_that_burns_wider_has_more_flames_but_only_so_many() {
        let gob = burnt(3.0);
        assert_eq!(flames(&gob).count(), FLAMES);
        let slam = Blaze {
            radius: 1.6,
            ..burnt(3.0)
        };
        let count = flames(&slam).count();
        assert!(count > FLAMES && count <= MOST_FLAMES, "{count}");
        // Out to its edge, and no two far enough apart to stand between.
        let at: Vec<Vec3> = flames(&slam).map(|f| f.foot).collect();
        for a in &at {
            let next = at.iter().filter(|b| *b != a).map(|b| a.distance(*b));
            let next = next.fold(f32::MAX, f32::min);
            assert!((0.12..0.62).contains(&next), "{next}");
        }
        // One light, as from any other.
        let mut combat = Combat::default();
        combat.blazes.push(slam);
        assert_eq!(seen(&combat, 1.0, 1.0).light_count(), 1);
    }

    #[test]
    fn a_burning_floor_is_alight_as_far_as_it_burns_and_goes_out() {
        let far = |left: f32| {
            let blaze = burnt(left);
            flames(&blaze)
                .map(|f| {
                    assert!(f.foot.y.abs() < 1e-6 && f.up.y > 0.9);
                    Vec2::new(f.foot.x, f.foot.z).distance(blaze.pos)
                })
                .fold(0.0f32, f32::max)
        };
        // Out to the edge and not past it, for as long as it burns.
        let radius = burnt(4.0).radius;
        for left in [3.5, 2.0, 1.0, 0.2] {
            let reach = far(left);
            assert!(reach > 0.85 * radius && reach <= radius, "{left}: {reach}");
        }
        // As bright and as big for most of its life, then dying down over
        // the last of it to nothing.
        let look = |left: f32| {
            let mut combat = Combat::default();
            combat.blazes.push(burnt(left));
            let scene = seen(&combat, 1.0, 1.0);
            let light: f32 = scene.lights().iter().map(|l| l.color.x).sum();
            let size: f32 = flames(&burnt(left)).map(|f| f.size).sum();
            (scene.len(), light, size)
        };
        let (steady, later) = (look(3.0), look(0.8));
        assert_eq!((steady.1, steady.2), (later.1, later.2));
        assert!(steady.0 > 6 * FLAMES);
        let (_, dim, small) = look(0.25);
        assert!(dim < 0.6 * steady.1 && small < 0.8 * steady.2);
        let (n, dark, _) = look(0.0);
        assert_eq!((n, dark), (0, 0.0));
        // It flares as the gob bursts.
        assert!(look(4.0).1 > 1.4 * steady.1);
        // Low flames: nothing to hide an enemy behind.
        for flame in flames(&burnt(3.0)) {
            assert!(flame.size * TONGUE_HEIGHT < 0.25, "{}", flame.size);
        }
        // The glow lies on the floor, face up, as wide as the fire.
        for bed in beds(&burnt(3.0), 1.7) {
            let face = bed.transform_vector3(Vec3::NEG_Z).normalize();
            assert!(face.y > 0.999, "{face}");
            let edge = bed.transform_vector3(Vec3::X * PUFF / 2.0).length();
            assert!((edge - radius).abs() < 1e-4, "{edge}");
            let at = bed.transform_point3(Vec3::ZERO);
            assert!((0.001..0.02).contains(&at.y));
        }
        // Dark in a fade.
        let mut combat = Combat::default();
        combat.blazes.push(burnt(3.0));
        let faded = seen(&combat, 1.0, 0.0);
        assert!(faded.instances().iter().all(|i| i.tint == Vec3::ZERO));
    }

    #[test]
    fn the_heart_of_a_gob_faces_whoever_looks_and_is_not_mirrored() {
        for at in [
            Vec3::new(4.5, 1.2, 6.0),
            Vec3::new(3.0, 0.1, 8.4),
            Vec3::new(4.5, 1.3, 8.5),
        ] {
            let card = turned(at, EYE);
            let to_eye = (EYE - at).normalize();
            assert!(card.transform_vector3(Vec3::NEG_Z).dot(to_eye) > 0.999);
            assert!((card.determinant() - 1.0).abs() < 1e-3, "{at}");
            assert!(card.transform_vector3(Vec3::Y).y >= 0.0);
        }
    }

    #[test]
    fn what_is_gathered_to_throw_burns_in_the_hand_that_throws_it() {
        for (kind, side, palm) in [
            (EnemyKind::Imp, part::RIGHT, crate::models::IMP_PALM),
            (EnemyKind::SlagGolem, part::LEFT, crate::models::RAKE_PALM),
        ] {
            let windup = kind.lob().unwrap().windup;
            let mut combat = Combat::default();
            let mut enemy = Enemy::new(kind, false, 1, Vec2::new(4.5, 5.5));
            combat.enemies.push(enemy.clone());
            assert!(seen(&combat, 1.0, 1.0).is_empty());
            enemy.mind = Mind::Performing {
                feat: Feat::Lob,
                t: 0.9 * windup,
            };
            combat.enemies = vec![enemy.clone()];
            let scene = seen(&combat, 1.0, 1.0);
            assert!(!scene.is_empty());
            let hand = anim::enemy_parts(&enemy, 1.0, 0.7, 0).0[part::forearm(side)]
                .transform_point3(palm);
            assert!(scene.lights()[0].position.distance(hand) < 1e-4);
        }
        // Weaker than the floor it will set alight.
        assert!(HAND_LIGHT.0 < GOB_LIGHT.0 && GOB_LIGHT.0 < FLOOR_LIGHT.0);
        assert!(FLOOR_LIGHT.0 < crate::torches::TORCH_INTENSITY);
    }

    #[test]
    fn however_much_is_burning_the_torches_keep_their_light() {
        let mut combat = Combat::default();
        for i in 0..9 {
            let mut blaze = burnt(3.0);
            blaze.pos.y -= 0.5 * i as f32;
            combat.blazes.push(blaze);
        }
        let scene = seen(&combat, 1.0, 1.0);
        assert_eq!(scene.light_count(), MOST_LIGHTS);
        // The nearest of them.
        assert!(scene.lights().iter().all(|l| l.position.z > 4.6));
        const {
            assert!(MOST_LIGHTS + crate::torches::LIT_TORCHES < engine::scene::MAX_LIGHTS);
        }
    }
}
