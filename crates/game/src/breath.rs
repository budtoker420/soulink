//! A cinder drake's fire as it is seen (see [`crate::combat::Breath`]):
//! leaking between its teeth as it draws breath, and then poured out of its
//! mouth over everything in front of it.
//!
//! It is the same fire as a torch's and an imp's ([`crate::fire`],
//! [`crate::gobs`]), driven: soft billows of it and the scraps torn off them
//! flung out along the way they go, small and bright at the teeth, tumbling
//! and swelling and cooling as they slow, over a floor that glows where they
//! pass. Every one of them flies inside the wedge the fight burns, no further
//! than the breath reaches and no further than the first wall in the way, and
//! together they fill it: what is seen alight is what hurts.
//!
//! Nothing is remembered from one frame to the next: where each scrap is
//! follows from how long the fire has been pouring.

use std::f32::consts::FRAC_PI_2;

use engine::{
    Scene,
    glam::{Mat4, Vec2, Vec3},
};

use crate::{
    actors::ModelSet,
    anim,
    combat::{Breath, Combat, Enemy, line_of_sight},
    fire::{Flame, Seen, chance},
    grid::TileGrid,
    models::{Blaze, Model},
};

/// Seconds in a tick of the fight.
const TICK: f32 = 1.0 / 60.0;
/// Rays across the wedge that say how far it is to a wall, and how finely
/// each is walked.
const RAYS: usize = 9;
const STEP: f32 = 0.08;
/// How far short of a wall the fire is stopped, and how far inside the
/// edges of the wedge the middle of a scrap keeps: it has a width itself.
const SHORT: f32 = 0.1;
const WITHIN: f32 = 0.86;

/// How far back down its throat from its teeth the fire comes from, in
/// tiles: it pours out between its jaws, and is seen to with it standing
/// right over somebody.
const DEEP: f32 = 0.3;
/// Scraps in the air at once, how long each lasts in seconds, and how much
/// that varies.
const SCRAPS: usize = 300;
const LIFE: f32 = 0.46;
const LONGER: f32 = 0.2;
/// How much of a scrap's going it does early: it is slowed by the air.
const DRIVEN: f32 = 1.7;
/// How big a scrap is at the teeth and at the end of it, against a wall
/// torch's flame.
const SMALL: f32 = 0.35;
const BIG: f32 = 1.7;
/// The body of the fire that the scraps are torn off: how many soft billows
/// of it are in the air at once, and how wide one is at the teeth and at the
/// end, in tiles.
const BILLOWS: usize = 96;
const NARROW: f32 = 0.16;
const WIDE: f32 = 1.0;
/// The flames running along the floor at the far edge of it.
const RUNNERS: usize = 9;
const RUNNER: f32 = 0.95;
/// The glow lying on the floor under it: how many pictures of it, and their
/// colour all together.
const BEDS: usize = 7;
const BED: Vec3 = Vec3::new(0.5, 0.115, 0.02);
/// How wide the picture of a puff is as it is modelled ([`Blaze`]).
pub(crate) const PUFF: f32 = 0.1;

/// The tints a scrap goes through: at the teeth, in the body of the fire and
/// going out. Orange at its hottest and never white, for there are a great
/// many of them over one another.
pub(crate) const HOT: Vec3 = Vec3::new(0.6, 0.34, 0.15);
pub(crate) const BODY: Vec3 = Vec3::new(0.52, 0.18, 0.05);
pub(crate) const SPENT: Vec3 = Vec3::new(0.3, 0.05, 0.012);

/// Nearer the eye than the first of these a scrap is not drawn at all, and
/// at the second it is all there: standing in it one sees it go by, and not
/// the back of one picture.
pub(crate) const TOO_NEAR: f32 = 0.15;
pub(crate) const CLEAR: f32 = 0.7;

/// What it lights: its colour, and how bright it is and how far it reaches
/// at the mouth and over the floor. Two lights, however much fire there is.
pub(crate) const LIGHT: Vec3 = Vec3::new(1.0, 0.46, 0.17);
const MOUTH_LIGHT: (f32, f32) = (2.0, 3.0);
const FLOOR_LIGHT: (f32, f32) = (3.0, 4.6);
pub const LIGHTS: usize = 2;

/// How big the fire leaking out of its mouth is by the time it lets go.
const LEAK: f32 = 0.55;

pub(crate) fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A drake's fire, `t` seconds after it began.
struct Torrent {
    breath: Breath,
    /// The drake's middle, which the wedge opens from, and the way it faces.
    pos: Vec2,
    facing: Vec2,
    mouth: Vec3,
    t: f32,
    /// How far from `pos` it is to a wall along each ray, or to the end of
    /// the breath: from one edge of the wedge to the other.
    clear: [f32; RAYS],
}

/// One thing in the air: which turn of its own it is on, how much of that
/// is gone, how far out it has come and where that is, the way it is going,
/// and how much is left of it to see.
struct Flying {
    n: f32,
    age: f32,
    share: f32,
    at: Vec3,
    way: Vec3,
    fade: f32,
}

impl Torrent {
    fn new(
        breath: Breath,
        grid: &impl TileGrid,
        pos: Vec2,
        facing: Vec2,
        mouth: Vec3,
        t: f32,
    ) -> Torrent {
        let clear = std::array::from_fn(|i| {
            let across = 2.0 * i as f32 / (RAYS - 1) as f32 - 1.0;
            free(
                grid,
                pos,
                along(facing, across * breath.half_arc),
                breath.reach,
            )
        });
        Torrent {
            breath,
            pos,
            facing,
            mouth,
            t,
            clear,
        }
    }

    /// How far out it may go `across` the wedge, from -1 at one edge to 1 at
    /// the other: the nearer of the rays to either side.
    fn far(&self, across: f32) -> f32 {
        let at = (0.5 + 0.5 * across.clamp(-1.0, 1.0)) * (RAYS - 1) as f32;
        let (lo, hi) = (at.floor() as usize, at.ceil() as usize);
        (self.clear[lo].min(self.clear[hi]) - SHORT).max(0.0)
    }

    /// The place `share` of the way (0 to 1) from the mouth to the end of the
    /// fire, `across` the wedge and `up` its thickness (-1 to 1), and the way
    /// what is there is going.
    fn place(&self, share: f32, across: f32, up: f32) -> (Vec3, Vec3) {
        let at = |share: f32| {
            let mouth = Vec2::new(self.mouth.x, self.mouth.z);
            let out = (mouth - self.pos).dot(self.facing).max(0.0);
            let end = self.far(across);
            let r = out.min(end) + (end - out).max(0.0) * share;
            let on = self.pos + along(self.facing, across * self.breath.half_arc) * r;
            // Out of the one place, and spread over all of the wedge within
            // the first few feet.
            let flat = mouth.lerp(on, smooth(share / 0.3));
            // It comes down on the floor as it goes and rolls along it, up
            // to about a man's chest.
            let middle = self.mouth.y + (0.48 - self.mouth.y) * smooth(share / 0.75);
            let thick = 0.04 + 0.36 * smooth(share / 0.8);
            Vec3::new(flat.x, middle + up * thick, flat.y)
        };
        let here = at(share);
        let way = at((share + 0.03).min(1.0)) - at((share - 0.03).max(0.0));
        let ahead = Vec3::new(self.facing.x, 0.0, self.facing.y);
        (here, way.normalize_or(ahead))
    }

    /// Whether what left the mouth `ago` seconds ago did so while the fire
    /// poured, and how strongly it was then pouring.
    fn poured(&self, ago: f32) -> f32 {
        let left = self.t - ago;
        // What is let go last has its going to do before it is over.
        let stops = self.breath.lasts - LIFE;
        if left < 0.0 || left > stops {
            return 0.0;
        }
        smooth(left / 0.12 + 0.35) * smooth((stops - left) / 0.25 + 0.2)
    }

    /// Where the `k`th of the things in the air is by now, if it is seen
    /// from `eye` at all; `salt` sets one lot of them apart from another.
    fn flying(&self, k: usize, salt: f32, eye: Vec3) -> Option<Flying> {
        let own = |n: f32, which: f32| chance(salt, k, n, which);
        let life = LIFE * (1.0 - LONGER * own(0.0, 8.0));
        let turn = self.t / life + own(0.0, 9.0);
        let (n, age) = (turn.floor(), turn - turn.floor());
        let poured = self.poured(age * life);
        // As many to each part of the wedge, and as many near its edges.
        let across = WITHIN * (2.0 * own(n, 1.0) - 1.0);
        let up = 2.0 * own(n, 2.0) - 1.0;
        // Every third falls short, for it is thickest at its mouth.
        let short = if k % 3 == 0 { 0.4 } else { 1.0 };
        let share = short * (1.0 - (1.0 - age).powf(DRIVEN));
        let (at, way) = self.place(share, across, up);
        let seen = smooth((at.distance(eye) - TOO_NEAR) / (CLEAR - TOO_NEAR));
        // Lit at the teeth, all there in the middle, gone at the end.
        let fade = poured * seen * (age * 9.0).min(1.0) * (1.0 - age).powf(0.8);
        (fade > 0.0).then_some(Flying {
            n,
            age,
            share,
            at,
            way,
            fade,
        })
    }

    /// Every picture of it, seen from `eye`: which, where and its tint, at
    /// full brightness.
    fn cards(&self, eye: Vec3) -> Vec<(Blaze, Mat4, Vec3)> {
        let mut out = Vec::with_capacity(SCRAPS + BILLOWS + BEDS);
        for k in 0..BILLOWS {
            let Some(it) = self.flying(k, 1.3, eye) else {
                continue;
            };
            let own = |which: f32| chance(1.3, k, it.n, which);
            let wide = (NARROW + (WIDE - NARROW) * it.share) * (0.7 + 0.6 * own(3.0));
            let flame = Flame {
                foot: it.at,
                up: Vec3::Y,
                size: 1.0,
                phase: 0.0,
            };
            let roll = 6.0 * own(4.0) + 3.0 * (own(5.0) - 0.5) * it.age;
            let pose = flame.card(it.at, eye, roll, wide / PUFF, 0.8 * wide / PUFF);
            let tint = BODY.lerp(HOT, smooth(1.0 - 3.0 * it.share));
            let tint = tint.lerp(SPENT, smooth(1.3 * it.age));
            out.push((Blaze::Smoke, pose, tint * (1.1 * it.fade)));
        }
        for k in 0..SCRAPS {
            let Some(it) = self.flying(k, 0.7, eye) else {
                continue;
            };
            let own = |which: f32| chance(0.7, k, it.n, which);
            let size = (SMALL + (BIG - SMALL) * it.share.powf(0.8)) * (0.6 + 0.8 * own(3.0));
            let hot = smooth(1.0 - 2.4 * it.share);
            let tint = BODY.lerp(HOT, hot).lerp(SPENT, smooth(1.6 * it.age - 0.6)) * it.fade;
            let flame = Flame {
                foot: it.at,
                // Streaming the way it goes, and more and more upward as it
                // slows.
                up: (it.way + Vec3::Y * (0.25 + 1.1 * it.age * it.age)).normalize(),
                size,
                phase: k as f32,
            };
            let roll = (own(4.0) - 0.5) * (0.6 + 2.4 * it.age);
            let flip = if own(5.0) > 0.5 { 1.0 } else { -1.0 };
            let which = Blaze::Lick((own(7.0) > 0.5) as u8);
            let pose = flame.card(it.at, eye, roll, flip * 1.3 * size, 2.5 * size);
            out.push((which, pose, tint * 2.1));
        }
        // The glow of the floor under it, as far as it has come.
        let come = smooth(self.t / LIFE);
        let pours = self.poured(0.4 * LIFE);
        for k in 0..BEDS {
            let i = k as f32 / (BEDS - 1) as f32;
            let across = 0.5 * WITHIN * if k % 2 == 0 { 1.0 } else { -1.0 } * i;
            let share = 0.2 + 0.72 * i * come;
            let (at, _) = self.place(share, across, 0.0);
            let r = Vec2::new(at.x, at.z).distance(self.pos);
            // As wide as what is left of the wedge to either side of it, and
            // to its end.
            let edge = r * ((1.0 - across.abs()) * self.breath.half_arc).tan();
            let wide = edge.min(self.far(across) - r + SHORT).max(0.05) * 1.25;
            let pose = Mat4::from_translation(Vec3::new(at.x, 0.007 + 0.0015 * k as f32, at.z))
                * Mat4::from_rotation_y(1.9 * k as f32 + 0.9 * self.t)
                * Mat4::from_rotation_x(FRAC_PI_2)
                * Mat4::from_scale(Vec3::splat(2.0 * wide / PUFF));
            out.push((Blaze::Smoke, pose, BED * (pours / 2.5)));
        }
        out
    }

    /// The flames that run along the floor in front of it, where it is
    /// slowest.
    fn runners(&self) -> impl Iterator<Item = (Flame, f32)> + '_ {
        let come = smooth((self.t - 0.12) / LIFE);
        let pours = self.poured(0.6 * LIFE);
        (0..RUNNERS).map(move |k| {
            let across = WITHIN * (2.0 * k as f32 / (RUNNERS - 1) as f32 - 1.0);
            let share = come * (0.62 + 0.36 * chance(2.1, k, 0.0, 1.0));
            let (at, way) = self.place(share, across, 0.0);
            let flame = Flame {
                foot: Vec3::new(at.x, 0.0, at.z),
                up: (Vec3::Y + 0.45 * way.with_y(0.0)).normalize(),
                size: RUNNER * (0.7 + 0.5 * chance(2.1, k, 0.0, 2.0)) * pours.sqrt(),
                phase: 1.9 * k as f32,
            };
            (flame, 0.8 * pours)
        })
    }

    /// Where its light is, its colour and how far that reaches.
    fn lights(&self) -> [(Vec3, Vec3, f32); LIGHTS] {
        let flicker = 1.0 + 0.1 * (self.t * 31.0).sin() + 0.07 * (self.t * 53.0).sin();
        let (near, far) = (self.poured(0.0), self.poured(0.5 * LIFE));
        let over = self.place(0.55 * smooth(self.t / LIFE), 0.0, 0.6).0;
        [
            (
                self.mouth,
                LIGHT * (MOUTH_LIGHT.0 * near * flicker),
                MOUTH_LIGHT.1,
            ),
            (over, LIGHT * (FLOOR_LIGHT.0 * far * flicker), FLOOR_LIGHT.1),
        ]
    }
}

/// Where the fire comes from, behind a `mouth` that is turned to `facing`.
fn throat(mouth: Vec3, facing: Vec2) -> Vec3 {
    mouth + Vec3::new(-facing.x, 0.15, -facing.y) * DEEP
}

/// `facing` turned by `by` radians.
fn along(facing: Vec2, by: f32) -> Vec2 {
    Vec2::from_angle(by).rotate(facing)
}

/// How far it is from `pos` along `way` to the first thing in it that stops
/// sight, `most` at the most.
fn free(grid: &impl TileGrid, pos: Vec2, way: Vec2, most: f32) -> f32 {
    if line_of_sight(grid, pos, pos + way * most) {
        return most;
    }
    let mut gone = 0.0;
    while gone + STEP < most && line_of_sight(grid, pos, pos + way * (gone + STEP)) {
        gone += STEP;
    }
    gone
}

/// A place on the floor that `enemy` is burning, if it is breathing fire:
/// `out` (0 to 1) of the way to the end of it and `across` it (-1 to 1), for
/// what the fire leaves lying there.
pub fn scorched(enemy: &Enemy, grid: &impl TileGrid, out: f32, across: f32) -> Option<Vec2> {
    enemy.breathing()?;
    let breath = enemy.kind.breath()?;
    let way = along(enemy.facing(), WITHIN * across * breath.half_arc);
    let far = free(grid, enemy.pos, way, breath.reach);
    // From past its own feet.
    let near = (2.0 * enemy.stats.radius).min(far);
    Some(enemy.pos + way * (near + (far - near) * out))
}

/// Adds the fire of every drake's that is breathing it, or about to, to
/// `scene` as it is seen from `eye` at `time`, `alpha` of the way through the
/// last tick. `brightness` (0 to 1) dims it all, for fades.
#[allow(clippy::too_many_arguments)]
pub fn draw(
    scene: &mut Scene,
    models: &ModelSet,
    combat: &Combat,
    grid: &impl TileGrid,
    eye: Vec3,
    alpha: f32,
    time: f32,
    brightness: f32,
) {
    let brightness = brightness.clamp(0.0, 1.0);
    for (index, enemy) in combat.enemies.iter().enumerate() {
        let Some(breath) = enemy.kind.breath() else {
            continue;
        };
        let pouring = enemy.breathing();
        let leaking = enemy.feat_progress().map(|(_, p)| p);
        if pouring.is_none() && leaking.is_none() {
            continue;
        }
        let (parts, _) = anim::enemy_parts(enemy, alpha, time, index);
        if let Some((mouth, grown)) = anim::leaking_fire(enemy, &parts) {
            let flame = Flame {
                foot: mouth,
                up: Vec3::Y,
                size: LEAK * grown,
                phase: index as f32,
            };
            flame.draw(scene, models, Seen::From(eye), time, grown * brightness);
            scene.light(mouth, LIGHT * (1.2 * grown * brightness), 2.2);
        }
        let Some(p) = pouring else {
            continue;
        };
        let late = (1.0 - alpha.clamp(0.0, 1.0)) * TICK;
        let torrent = Torrent::new(
            breath,
            grid,
            enemy.prev_pos.lerp(enemy.pos, alpha.clamp(0.0, 1.0)),
            enemy.facing(),
            throat(anim::drake_mouth(&parts), enemy.facing()),
            (p * breath.lasts - late).max(0.0),
        );
        for (card, pose, tint) in torrent.cards(eye) {
            scene.draw_fire(models.id(Model::Fire(card)), pose, tint * brightness);
        }
        for (flame, glow) in torrent.runners() {
            if flame.size > 0.05 {
                flame.draw(scene, models, Seen::From(eye), time, glow * brightness);
            }
        }
        for (at, colour, reach) in torrent.lights() {
            scene.light(at, colour * brightness, reach);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::{EnemyKind, Mind};

    /// Open floor, but for a wall across it at `wall` tiles from the drake.
    struct Hall {
        wall: i32,
    }

    impl TileGrid for Hall {
        fn size(&self) -> (u32, u32) {
            (100, 100)
        }

        fn tile(&self, x: i32, z: i32) -> dungeon::Tile {
            if self.blocks(x, z) {
                dungeon::Tile::Wall
            } else {
                dungeon::Tile::Floor
            }
        }

        fn blocks(&self, _: i32, z: i32) -> bool {
            z <= -self.wall
        }
    }

    const EYE: Vec3 = Vec3::new(0.5, 0.82, -3.0);

    fn drake() -> Enemy {
        // Looking along -Z.
        let mut enemy = Enemy::new(EnemyKind::CinderDrake, false, 1, Vec2::new(0.5, 0.5));
        enemy.yaw = 0.0;
        enemy.prev_pos = enemy.pos;
        enemy
    }

    fn torrent(grid: &Hall, t: f32) -> Torrent {
        let mut enemy = drake();
        enemy.mind = Mind::Breathing { t };
        let breath = EnemyKind::CinderDrake.breath().unwrap();
        let (parts, _) = anim::enemy_parts(&enemy, 1.0, 0.0, 0);
        let mouth = throat(anim::drake_mouth(&parts), enemy.facing());
        Torrent::new(breath, grid, enemy.pos, enemy.facing(), mouth, t)
    }

    /// Where the middle of every scrap in the air is, over the floor.
    fn scraps(of: &Torrent) -> Vec<Vec3> {
        of.cards(EYE + Vec3::Y * 50.0)
            .iter()
            .filter(|(card, ..)| matches!(card, Blaze::Lick(_)))
            .map(|(_, pose, _)| pose.transform_point3(Vec3::ZERO))
            .collect()
    }

    #[test]
    fn what_looks_like_fire_is_what_burns() {
        let open = Hall { wall: 40 };
        let breath = EnemyKind::CinderDrake.breath().unwrap();
        let (mut widest, mut furthest) = (0.0f32, 0.0f32);
        for i in 4..30 {
            let of = torrent(&open, 0.05 * i as f32);
            for at in scraps(&of) {
                let off = Vec2::new(at.x, at.z) - of.pos;
                assert!(off.length() <= breath.reach, "{at}");
                assert!(at.y > 0.0 && at.y < 1.4, "{at}");
                // Its mouth is swung a little aside, and all else is within.
                let angle = of.facing.angle_to(off).abs();
                assert!(angle <= breath.half_arc + 0.03, "{at}: {angle}");
                if off.length() > 2.0 {
                    widest = widest.max(angle);
                }
                furthest = furthest.max(off.length());
            }
        }
        // All of what burns, too: out to the end and to both edges.
        assert!(widest > 0.8 * breath.half_arc, "{widest}");
        assert!(furthest > 0.9 * breath.reach, "{furthest}");
    }

    #[test]
    fn it_stops_at_a_wall() {
        let shut = Hall { wall: 2 };
        for i in 2..30 {
            let of = torrent(&shut, 0.05 * i as f32);
            for at in scraps(&of) {
                assert!(at.z > -1.0, "{at} is in the wall");
            }
        }
        let mut enemy = drake();
        enemy.mind = Mind::Breathing { t: 0.5 };
        let at = scorched(&enemy, &shut, 1.0, 0.3).unwrap();
        assert!(at.y > -1.0 && at.y < 0.0, "{at}");
        enemy.mind = Mind::Idle;
        assert_eq!(scorched(&enemy, &shut, 1.0, 0.3), None);
    }

    #[test]
    fn it_starts_at_the_teeth_and_is_over_when_the_breath_is() {
        let open = Hall { wall: 40 };
        let lasts = EnemyKind::CinderDrake.breath().unwrap().lasts;
        let bright = |t: f32| -> f32 {
            let cards = torrent(&open, t).cards(EYE + Vec3::Y * 50.0);
            cards.iter().map(|c| c.2.x).sum()
        };
        let full = bright(0.5 * lasts);
        assert!(bright(0.02) < 0.35 * full);
        assert!(bright(0.25) > 0.5 * full, "{} of {full}", bright(0.25));
        assert!(bright(lasts - 0.001) < 0.06 * full);
        for at in scraps(&torrent(&open, 0.04)) {
            assert!(at.z > -1.6, "{at} so soon");
        }
    }

    #[test]
    fn its_light_is_bounded_and_the_torches_keep_theirs() {
        const {
            assert!(
                LIGHTS + crate::gobs::MOST_LIGHTS + crate::torches::LIT_TORCHES
                    <= engine::scene::MAX_LIGHTS
            );
        }
        let mut combat = Combat::default();
        let mut enemy = drake();
        enemy.mind = Mind::Breathing { t: 0.8 };
        combat.enemies.push(enemy);
        let mut scene = Scene::new();
        let (models, open) = (ModelSet::empty(), Hall { wall: 40 });
        draw(&mut scene, &models, &combat, &open, EYE, 1.0, 0.3, 1.0);
        assert_eq!(scene.light_count(), LIGHTS);
        for light in scene.lights() {
            assert!(light.color.x < 3.8, "{}", light.color);
            assert!(light.color.x > 2.0 * light.color.y, "{}", light.color);
        }
        // Never white, however it is added up, and all of it light.
        assert!(scene.instances().iter().all(|i| i.glow));
        for (_, _, tint) in torrent(&open, 0.8).cards(EYE) {
            assert!(tint.x >= 1.5 * tint.y && tint.y >= tint.z, "{tint}");
        }
        // Dark in a fade.
        let mut faded = Scene::new();
        draw(&mut faded, &models, &combat, &open, EYE, 1.0, 0.3, 0.0);
        assert!(faded.instances().iter().all(|i| i.tint == Vec3::ZERO));
    }
}
