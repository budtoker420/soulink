//! Fire, as it burns: a flame put together out of small pictures of light
//! ([`crate::textures::fire`]), turned to the eye and added one over
//! another, the way the games of the period did it.
//!
//! A flame is a wide, dull red tongue with a brighter one before it and a
//! small hot one at its foot, each running through its pictures at a pace
//! of its own, so that the whole never repeats to the eye; scraps that tear
//! off its top and climb out of it, shrinking as they go; now and then a
//! spark; and a little smoke with its light on it. Wall torches, the torch
//! in the hand and the Town's braziers all burn the same way, only bigger
//! or smaller. What light a fire throws is its owner's to add.
//!
//! Nothing here is remembered from one frame to the next: where every scrap
//! is follows from the time and the flame's own phase.

use std::f32::consts::TAU;

use engine::{
    Scene,
    glam::{Mat4, Quat, Vec3},
};

use crate::{
    actors::ModelSet,
    models::{Blaze, Model, TONGUE_HEIGHT},
    textures::fire::FRAMES,
};

/// One flame, wherever it burns.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flame {
    /// Its foot: on a torch's crown, among a brazier's coals.
    pub foot: Vec3,
    /// The way it burns, a unit vector: up, leaning as it is blown.
    pub up: Vec3,
    /// How big it is against a wall torch's.
    pub size: f32,
    /// Its own place in the flicker, in radians.
    pub phase: f32,
}

/// Where a flame is drawn: in the world, seen from this eye, or in the
/// player's hand, in view space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Seen {
    From(Vec3),
    InHand,
}

/// A tongue of the flame: its size across and up against the whole's, how
/// many pictures a second it runs through, what it is tinted with, whether
/// it is turned about left for right, and how far before the flame's middle
/// it stands, as a share of its height.
struct Layer {
    across: f32,
    tall: f32,
    pace: f32,
    tint: Vec3,
    turned: bool,
    before: f32,
}

const LAYERS: [Layer; 3] = [
    // The dull outer flame, all torn edges.
    Layer {
        across: 1.18,
        tall: 1.14,
        pace: 9.0,
        tint: Vec3::new(0.95, 0.34, 0.13),
        turned: true,
        before: -0.03,
    },
    // The flame itself.
    Layer {
        across: 1.0,
        tall: 0.96,
        pace: 13.0,
        tint: Vec3::new(1.15, 1.05, 0.85),
        turned: false,
        before: 0.0,
    },
    // Its heart, round the wick.
    Layer {
        across: 0.62,
        tall: 0.62,
        pace: 11.0,
        tint: Vec3::new(0.8, 0.72, 0.6),
        turned: true,
        before: 0.03,
    },
];

/// The scraps that tear off its top: how many are out at once, and how long
/// each lasts in seconds.
const LICKS: usize = 3;
const LICK_LIFE: f32 = 0.6;
/// Sparks: how many might be out at once, how long each lasts, and what
/// share of the times one is due it really flies.
const SPARKS: usize = 2;
const SPARK_LIFE: f32 = 1.4;
const SPARK_SHARE: f32 = 0.45;
/// Puffs of smoke, the same, and how bright the fire's light on it is.
const PUFFS: usize = 2;
const PUFF_LIFE: f32 = 2.1;
const PUFF_LIGHT: f32 = 0.045;

/// How far a card tips back to face an eye above or below it, 0 (stands
/// straight up like the fire it is) to 1 (square to the eye). In between, a
/// flame looked down on is shorter but never edge on.
const TIP: f32 = 0.45;

/// A number from 0 to 1 for the `n`th time something happens to the thing
/// numbered `k` of a flame with `phase`.
pub(crate) fn chance(phase: f32, k: usize, n: f32, salt: f32) -> f32 {
    let v = (phase * 12.9898 + k as f32 * 78.233 + n * 37.719 + salt * 4.581).sin() * 43_758.547;
    v - v.floor()
}

impl Flame {
    /// A card's transform: its middle foot at `at`, upright along the
    /// flame, turned to `eye`, rolled by `roll`, and scaled.
    pub(crate) fn card(&self, at: Vec3, eye: Vec3, roll: f32, across: f32, tall: f32) -> Mat4 {
        let to_eye = (eye - at).normalize_or(Vec3::Z);
        // Square to the eye, or as near as may be if it looks straight
        // down the flame.
        let square =
            (self.up - to_eye * self.up.dot(to_eye)).normalize_or(to_eye.any_orthogonal_vector());
        let up = self.up.lerp(square, TIP).normalize_or(square);
        let left = to_eye
            .cross(up)
            .normalize_or(to_eye.any_orthonormal_vector());
        let back = left.cross(up);
        Mat4::from_cols(
            left.extend(0.0),
            up.extend(0.0),
            back.extend(0.0),
            at.extend(1.0),
        ) * Mat4::from_quat(Quat::from_rotation_z(roll))
            * Mat4::from_scale(Vec3::new(across, tall, 1.0))
    }

    /// Every card of the flame at `time`, seen from `eye`: the picture, its
    /// transform and its tint, for a fire at full brightness.
    pub(crate) fn cards(&self, time: f32, eye: Vec3) -> Vec<(Blaze, Mat4, Vec3)> {
        let mut out = Vec::with_capacity(16);
        let (size, p) = (self.size, self.phase);
        let tall = TONGUE_HEIGHT * size;
        let to_eye = (eye - self.foot).normalize_or(Vec3::Z);
        for (k, layer) in LAYERS.iter().enumerate() {
            let turn = time * layer.pace + p * 5.0 + k as f32 * 2.7;
            let (frame, part) = (turn.floor(), turn - turn.floor());
            // It draws itself up and sinks back, and is blown about a bit.
            let draw = 1.0 + 0.11 * (time * 6.3 + p * 1.9 + k as f32).sin();
            let sway = 0.07 * (time * 4.1 + p * 3.0 + k as f32 * 1.1).sin();
            let across = size * layer.across * if layer.turned { -1.0 } else { 1.0 };
            let at = self.foot + to_eye * (layer.before * tall);
            let pose = self.card(at, eye, sway, across, size * layer.tall * draw);
            // One picture fades into the next, so that it licks and does
            // not blink. What fades cools as it goes: amber merely dimmed
            // is a dirty tan, which no fire is.
            for (step, share) in [(0.0, 1.0 - part), (1.0, part)] {
                let i = (frame + step).rem_euclid(FRAMES as f32) as u8;
                let cooled = Vec3::new(share.powf(0.7), share.powf(1.6), share.powf(2.2));
                out.push((Blaze::Tongue(i), pose, layer.tint * cooled));
            }
        }
        let side = to_eye.cross(self.up).normalize_or(Vec3::X);
        // Something let go every so often, over and over: how far through
        // its life the `k`th of `of` is, and which one it is.
        let nth = |k: usize, of: usize, life: f32| {
            let t = time / life + k as f32 / of as f32 + chance(p, k, 0.0, 9.0);
            (t - t.floor(), t.floor())
        };
        for k in 0..LICKS {
            let (age, n) = nth(k, LICKS, LICK_LIFE);
            let drift = chance(p, k, n, 1.0) - 0.5;
            let at = self.foot
                + self.up * (tall * (0.42 + 0.72 * age))
                + side * (tall * drift * (0.16 + 0.3 * age));
            let big = size * (0.95 - 0.5 * age);
            let roll = 1.6 * (chance(p, k, n, 2.0) - 0.5) + 0.8 * drift * age;
            let pose = self.card(at, eye, roll, big * 0.8, big * 1.35);
            let fade = (age * 6.0).min(1.0) * (1.0 - age).powf(1.3);
            let which = Blaze::Lick((chance(p, k, n, 3.0) > 0.5) as u8);
            // It cools as it goes, from orange to a dull red.
            let tint = Vec3::new(1.0, 0.55 * fade.sqrt(), 0.32 * fade);
            out.push((which, pose, tint * fade));
        }
        for k in 0..SPARKS {
            let (age, n) = nth(k, SPARKS, SPARK_LIFE);
            if chance(p, k, n, 4.0) > SPARK_SHARE {
                continue;
            }
            let way = chance(p, k, n, 5.0) * TAU;
            let wander = 0.24 * age + 0.05 * (age * 9.0 + way).sin();
            let at = self.foot
                + self.up * (tall * (0.5 + 1.5 * age.powf(0.8)))
                + Vec3::new(way.cos(), 0.0, way.sin()) * (tall * wander);
            // Sparks are much of a size, whatever they fly from.
            let big = size.sqrt() * (0.55 + 0.35 * chance(p, k, n, 6.0));
            let pose = self.card(at, eye, 0.0, big, big);
            let fade = (1.0 - age) * (0.75 + 0.25 * (age * 40.0 + way).sin());
            out.push((Blaze::Spark, pose, Vec3::new(1.5, 0.9, 0.5) * fade));
        }
        for k in 0..PUFFS {
            let (age, n) = nth(k, PUFFS, PUFF_LIFE);
            let drift = chance(p, k, n, 7.0) - 0.5;
            let at = self.foot
                + self.up * (tall * (0.85 + 1.25 * age))
                + side * (tall * drift * 0.7 * age);
            let big = size * (0.8 + 1.7 * age);
            let pose = self.card(at, eye, 6.0 * drift + 0.5 * age, big, big);
            let fade = PUFF_LIGHT * (4.0 * age).min(1.0) * (1.0 - age);
            out.push((Blaze::Smoke, pose, Vec3::splat(fade)));
        }
        out
    }

    /// Adds the flame to `scene` as it burns at `time`, its glow scaled by
    /// `brightness`.
    pub fn draw(
        &self,
        scene: &mut Scene,
        models: &ModelSet,
        seen: Seen,
        time: f32,
        brightness: f32,
    ) {
        let eye = match seen {
            Seen::From(eye) => eye,
            Seen::InHand => Vec3::ZERO,
        };
        for (card, pose, tint) in self.cards(time, eye) {
            let mesh = models.id(Model::Fire(card));
            match seen {
                Seen::From(_) => scene.draw_fire(mesh, pose, tint * brightness),
                Seen::InHand => scene.draw_held_fire(mesh, pose, tint * brightness),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLAME: Flame = Flame {
        foot: Vec3::new(2.0, 1.0, 3.0),
        up: Vec3::Y,
        size: 1.0,
        phase: 1.3,
    };

    /// The way a card's face looks and how upright it stands.
    fn faces(pose: Mat4) -> (Vec3, Vec3) {
        (
            pose.transform_vector3(Vec3::NEG_Z).normalize(),
            pose.transform_vector3(Vec3::Y).normalize(),
        )
    }

    #[test]
    fn a_flame_faces_whoever_looks_and_still_stands_up() {
        for i in 0..24 {
            let a = i as f32 / 24.0 * TAU;
            for height in [-0.6, 0.0, 0.7] {
                let eye = FLAME.foot + Vec3::new(a.cos(), height, a.sin()) * 1.2;
                for (card, pose, _) in FLAME.cards(0.7, eye) {
                    assert!(pose.is_finite());
                    let (face, up) = faces(pose);
                    let at = pose.transform_point3(Vec3::ZERO);
                    assert!(face.dot((eye - at).normalize()) > 0.8, "{card:?}");
                    if matches!(card, Blaze::Tongue(_)) {
                        assert!(up.y > 0.8, "{card:?} lies over: {up}");
                        assert!(at.distance(FLAME.foot) < 0.02);
                    }
                }
            }
        }
        // Even from straight above, or from inside it.
        for eye in [FLAME.foot + Vec3::Y, FLAME.foot] {
            assert!(FLAME.cards(0.7, eye).iter().all(|(_, m, _)| m.is_finite()));
        }
    }

    #[test]
    fn it_never_stands_still_and_never_jumps() {
        let eye = FLAME.foot + Vec3::new(0.3, 0.1, 2.0);
        // How bright each picture burns, in the order of `Blaze::ALL`.
        let look = |t: f32| {
            let cards = FLAME.cards(t, eye);
            Blaze::ALL.map(|b| {
                cards
                    .iter()
                    .filter(|(card, ..)| *card == b)
                    .map(|(.., tint)| tint.x)
                    .sum::<f32>()
            })
        };
        for i in 0..400 {
            let t = i as f32 * 0.05;
            let (a, b) = (look(t), look(t + 0.004));
            assert_ne!(a, b);
            for (x, y) in a.iter().zip(b) {
                assert!((x - y).abs() < 0.35, "at {t}: {x} to {y}");
            }
        }
    }

    #[test]
    fn its_glow_fades_with_it_and_it_keeps_to_its_place() {
        let models = ModelSet::empty();
        let eye = FLAME.foot + Vec3::new(0.0, 0.0, 2.0);
        let mut scene = Scene::new();
        FLAME.draw(&mut scene, &models, Seen::From(eye), 0.4, 1.0);
        assert!(scene.len() >= 6 + LICKS + PUFFS && scene.len() <= 16);
        assert!(scene.instances().iter().all(|i| i.fire && !i.held));
        assert_eq!(scene.light_count(), 0);
        // Nothing of it strays: even its smoke is gone within three times
        // its height.
        for i in 0..200 {
            for (_, pose, _) in FLAME.cards(i as f32 * 0.037, eye) {
                let from = pose.transform_point3(Vec3::ZERO) - FLAME.foot;
                assert!(from.y > -0.05 && from.length() < 3.0 * TONGUE_HEIGHT);
            }
        }
        let mut dark = Scene::new();
        FLAME.draw(&mut dark, &models, Seen::InHand, 0.4, 0.0);
        assert!(
            dark.instances()
                .iter()
                .all(|i| i.held && i.tint == Vec3::ZERO)
        );
    }
}
