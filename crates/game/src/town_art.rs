//! How [Town]'s own things are drawn: the townsfolk, the fixtures and the
//! portal. What and where they are is [`crate::town`].
//!
//! The townsfolk breathe, shift their weight and turn their heads to a
//! player who comes near. The braziers burn like the wall torches, bigger
//! and a little stronger: they light the Town by its gate. The lanterns on
//! their posts are the square's own light: steadier, a little weaker and
//! yellower than a torch, a pool round each. A portal rises out
//! of the floor, tears open as a slit of light that widens to a disc,
//! flares, and settles to a slow pulse, throwing its own cold light about.

use std::f32::consts::{PI, TAU};

use engine::{
    Scene,
    glam::{Mat4, Vec2, Vec3},
};

use crate::{
    actors::{ModelSet, standing},
    fire::{Flame, Seen},
    models::{self, BRAZIER_FIRE, LANTERN_FLAME, Model, PORTAL_CENTRE},
    town::{Fixture, FixtureKind, Npc, Portal, Role},
};

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// `a` brought into -PI..PI.
fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}

// ---------------------------------------------------------------------------
// The townsfolk.

/// The model one of the townsfolk is drawn with.
pub fn model_of(role: Role) -> Model {
    match role {
        Role::Merchant => Model::Merchant,
        Role::Trainer => Model::Trainer,
        Role::Jeweller => Model::Jeweller,
        Role::Smuggler => Model::Smuggler,
    }
}

/// Within this many tiles the townsfolk look full at the player; beyond
/// [`LOOK_FAR`] they pay no heed. Between, the turn eases in.
pub const LOOK_NEAR: f32 = 2.5;
pub const LOOK_FAR: f32 = 4.0;
/// The furthest a head turns from straight ahead, and nods.
pub const MAX_TURN: f32 = 1.15;
const MAX_NOD: f32 = 0.3;
/// A player further round than this (behind a shoulder) is let be: the
/// turn fades out to none by [`BEHIND`], so it never snaps across.
const SHOULDER: f32 = 1.6;
const BEHIND: f32 = 2.4;

/// Where one of the townsfolk's body and head are this frame, model to
/// world.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NpcPose {
    pub body: Mat4,
    pub head: Mat4,
}

/// How `npc` stands at `time` with the player's eye at `eye`: breathing,
/// shifting their weight now and then, and turning their head (and
/// nodding down a little) towards a player within a few tiles, in front
/// of them or to one side. Further off, or behind, they look about on
/// their own.
pub fn npc_pose(npc: &Npc, eye: Vec3, time: f32) -> NpcPose {
    let model = model_of(npc.role);
    let joints = models::townsfolk(model).expect("every role has one of the townsfolk");
    let phase = match npc.role {
        Role::Merchant => 0.0,
        Role::Trainer => 2.3,
        Role::Jeweller => 4.1,
        Role::Smuggler => 5.6,
    };
    // A breath every four seconds or so; a slow shift of weight from one
    // foot to the other, about the feet.
    let breath = (time * 1.55 + phase).sin();
    let shift = (time * 0.37 + phase * 1.7).sin();
    let body = standing(npc.pos, npc.yaw)
        * Mat4::from_rotation_z(0.014 * shift)
        * Mat4::from_scale(Vec3::new(
            1.0 + 0.004 * breath,
            1.0 + 0.007 * breath,
            1.0 + 0.006 * breath,
        ));
    let (turn, nod) = look(npc, eye, joints.eyes.y, time, phase);
    let neck = joints.neck;
    let head = body
        * Mat4::from_translation(neck)
        * Mat4::from_rotation_y(-turn)
        * Mat4::from_rotation_x(-nod)
        * Mat4::from_translation(-neck);
    NpcPose { body, head }
}

/// How far `npc`'s head turns (to their right is positive) and nods down,
/// in radians, their own eyes `eyes` high, towards the player's at `eye`.
fn look(npc: &Npc, eye: Vec3, eyes: f32, time: f32, phase: f32) -> (f32, f32) {
    let to = Vec2::new(eye.x, eye.z) - npc.pos;
    let dist = to.length();
    let rel = wrap(to.x.atan2(-to.y) - npc.yaw);
    let heed =
        smoothstep(LOOK_FAR, LOOK_NEAR, dist) * (1.0 - smoothstep(SHOULDER, BEHIND, rel.abs()));
    let idle = 0.12 * (time * 0.21 + phase).sin() + 0.05 * (time * 0.53 + 2.0 * phase).sin();
    let turn = heed * rel.clamp(-MAX_TURN, MAX_TURN) + (1.0 - heed) * idle;
    let nod = heed * (eyes - eye.y).atan2(dist.max(0.3)).clamp(-MAX_NOD, MAX_NOD);
    (turn, nod)
}

/// Draws one of the townsfolk standing at their place. `eye` is where
/// the player's is (they may turn their head, or shift, towards a player
/// who comes close) and `time` the world's clock, for an idle sway.
pub fn draw_npc(scene: &mut Scene, models: &ModelSet, npc: &Npc, eye: Vec3, time: f32) {
    let pose = npc_pose(npc, eye, time);
    let [body, head] = models.townsfolk(model_of(npc.role));
    scene.draw(body, pose.body, Vec3::ONE);
    scene.draw(head, pose.head, Vec3::ONE);
}

// ---------------------------------------------------------------------------
// The fixtures.

/// A brazier's light: firelight a shade deeper than a torch's, stronger
/// and reaching further, since the braziers light the Town. Linear RGB,
/// how strong, and where it fades to nothing.
pub const BRAZIER_LIGHT: Vec3 = Vec3::new(1.0, 0.6, 0.3);
pub const BRAZIER_INTENSITY: f32 = 4.4;
pub const BRAZIER_RADIUS: f32 = 6.5;
/// How high over the ground its light sits: in the flames.
pub const BRAZIER_LIGHT_HEIGHT: f32 = 0.85;
/// How bright the coals glow (their colours are their picture's).
const EMBER_GLOW: Vec3 = Vec3::new(1.25, 1.1, 1.0);
/// The brazier's flames: where each stands on the coals, how big it is
/// against a torch's, and its own place in the flicker.
const FLAMES: [(Vec3, f32, f32); 3] = [
    (Vec3::new(0.0, 0.0, 0.0), 2.0, 0.0),
    (Vec3::new(0.075, -0.012, 0.035), 1.45, 2.1),
    (Vec3::new(-0.068, -0.012, -0.04), 1.35, 4.2),
];

/// Each brazier's own place in the flicker, from where it stands.
fn phase_at(pos: Vec2) -> f32 {
    let h = (pos.x * 12.9898 + pos.y * 78.233).sin() * 43_758.547;
    (h - h.floor()) * TAU
}

/// How bright a brazier burns at `time`, around 1: a torch's flicker,
/// a little quicker and deeper, a big fire's.
pub fn brazier_flicker(pos: Vec2, time: f32) -> f32 {
    let p = phase_at(pos);
    1.0 + 0.08 * (time * 6.1 + p).sin()
        + 0.05 * (time * 11.3 + p * 1.7).sin()
        + 0.03 * (time * 19.7 + p * 2.3).sin()
}

/// A brazier's light this frame: where it is, its colour times strength,
/// and its radius, as [`Scene::light`] takes them.
pub fn brazier_light(fixture: &Fixture, time: f32, brightness: f32) -> (Vec3, Vec3, f32) {
    let f = brazier_flicker(fixture.pos, time);
    (
        Vec3::new(fixture.pos.x, BRAZIER_LIGHT_HEIGHT, fixture.pos.y),
        BRAZIER_LIGHT * BRAZIER_INTENSITY * f * brightness.clamp(0.0, 1.0),
        BRAZIER_RADIUS,
    )
}

/// A lantern's light: a candle behind horn, a little weaker and yellower
/// than a wall torch and reaching a little less far, a pool about three
/// tiles across. Linear RGB, how strong, and where it fades to nothing.
pub const LANTERN_LIGHT: Vec3 = Vec3::new(1.0, 0.72, 0.4);
pub const LANTERN_INTENSITY: f32 = 2.5;
pub const LANTERN_RADIUS: f32 = 5.0;
/// How bright its panes glow (their colours are their model's).
const LANTERN_GLOW: Vec3 = Vec3::new(1.3, 1.15, 1.05);

/// How bright a lantern burns at `time`, around 1: a flame shut in from
/// the wind, so it hardly flickers, far less than an open fire.
pub fn lantern_flicker(pos: Vec2, time: f32) -> f32 {
    let p = phase_at(pos);
    1.0 + 0.025 * (time * 3.7 + p).sin() + 0.012 * (time * 8.9 + p * 1.9).sin()
}

/// A lantern's light this frame: where it is (in the lantern, out on its
/// bracket), its colour times strength, and its radius, as
/// [`Scene::light`] takes them.
pub fn lantern_light(fixture: &Fixture, time: f32, brightness: f32) -> (Vec3, Vec3, f32) {
    let f = lantern_flicker(fixture.pos, time);
    (
        standing(fixture.pos, fixture.yaw).transform_point3(LANTERN_FLAME),
        LANTERN_LIGHT * LANTERN_INTENSITY * f * brightness.clamp(0.0, 1.0),
        LANTERN_RADIUS,
    )
}

/// The model a fixture is drawn with (a brazier's and a lantern's fire
/// and light are drawn besides).
pub fn fixture_model(kind: FixtureKind) -> Model {
    match kind {
        FixtureKind::Stall => Model::Stall,
        FixtureKind::Dummy => Model::Dummy,
        FixtureKind::Brazier => Model::Brazier,
        FixtureKind::Well => Model::Well,
        FixtureKind::Lantern => Model::LanternPost,
        FixtureKind::Cart => Model::Cart,
        FixtureKind::Stack => Model::Stack,
        FixtureKind::Bench => Model::Bench,
        FixtureKind::Showcase => Model::Showcase,
    }
}

/// Draws a fixture, with its light if it gives one (a brazier's fire, a
/// lantern). A fire is turned to `eye`. `brightness` (0 to 1) scales that
/// light, for fades.
pub fn draw_fixture(
    scene: &mut Scene,
    models: &ModelSet,
    fixture: &Fixture,
    eye: Vec3,
    time: f32,
    brightness: f32,
) {
    let at = standing(fixture.pos, fixture.yaw);
    match fixture.kind {
        FixtureKind::Stall
        | FixtureKind::Dummy
        | FixtureKind::Well
        | FixtureKind::Cart
        | FixtureKind::Stack
        | FixtureKind::Bench
        | FixtureKind::Showcase => {
            scene.draw(models.id(fixture_model(fixture.kind)), at, Vec3::ONE)
        }
        FixtureKind::Brazier => {
            let brightness = brightness.clamp(0.0, 1.0);
            scene.draw(models.id(Model::Brazier), at, Vec3::ONE);
            let f = brazier_flicker(fixture.pos, time);
            scene.draw_glow(
                models.id(Model::Embers),
                at,
                EMBER_GLOW * (0.8 + 0.2 * f) * brightness,
            );
            let p = phase_at(fixture.pos);
            for (offset, size, own) in FLAMES {
                let flame = Flame {
                    foot: at.transform_point3(BRAZIER_FIRE + offset),
                    up: Vec3::Y,
                    size,
                    phase: p + own,
                };
                flame.draw(scene, models, Seen::From(eye), time, f * brightness);
            }
            let (position, colour, radius) = brazier_light(fixture, time, brightness);
            scene.light(position, colour, radius);
        }
        FixtureKind::Lantern => {
            let brightness = brightness.clamp(0.0, 1.0);
            scene.draw(models.id(Model::LanternPost), at, Vec3::ONE);
            let f = lantern_flicker(fixture.pos, time);
            scene.draw_glow(
                models.id(Model::LanternGlass),
                at,
                LANTERN_GLOW * (0.9 + 0.1 * f) * brightness,
            );
            let (position, colour, radius) = lantern_light(fixture, time, brightness);
            scene.light(position, colour, radius);
        }
    }
}

// ---------------------------------------------------------------------------
// The portal.

/// A portal's light: a cold, pale sea-green, nothing like firelight, a
/// bolt's blue-white or any rarity's colour. Linear RGB, how strong at
/// full, and where it fades to nothing.
pub const PORTAL_LIGHT: Vec3 = Vec3::new(0.3, 1.0, 0.85);
pub const PORTAL_INTENSITY: f32 = 2.2;
pub const PORTAL_RADIUS: f32 = 4.5;
/// How bright the veil glows at full (its colour is its model's).
pub const PORTAL_GLOW: Vec3 = Vec3::splat(1.5);
/// How far the ring sinks under the floor before it rises: all of it.
const SUNK: f32 = 1.15;

/// How a portal looks this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PortalLook {
    /// The ring of stone, model to world.
    pub frame: Mat4,
    /// The veil of light, model to world, once it has begun to open.
    pub veil: Option<Mat4>,
    /// The veil's glow.
    pub glow: Vec3,
    /// Where its light is, and its colour times strength (zero before it
    /// opens).
    pub light_pos: Vec3,
    pub light: Vec3,
}

/// The slow swell and ebb of an open portal's light, around 1.
pub fn portal_pulse(time: f32) -> f32 {
    1.0 + 0.1 * (time * 1.3).sin() + 0.04 * (time * 0.47 + 1.3).sin()
}

/// How `portal` looks at `time`, its light scaled by `brightness`. Over
/// the first half of its opening the ring rises out of the floor; from a
/// quarter of the way the light tears open inside it, a slit that widens
/// to a disc, spinning fast and slowing; near the end it flares, then
/// settles to full and pulses slowly.
pub fn portal_look(portal: &Portal, time: f32, brightness: f32) -> PortalLook {
    let open = portal.open();
    let brightness = brightness.clamp(0.0, 1.0);
    let at = standing(portal.pos, portal.yaw);
    let rise = 1.0 - (1.0 - (open / 0.5).min(1.0)).powi(3);
    let frame = at * Mat4::from_translation(Vec3::Y * -(SUNK * (1.0 - rise)));
    let v = smoothstep(0.25, 1.0, open);
    let veil = (v > 0.0).then(|| {
        let spin = time * 0.4 + 3.0 * (1.0 - v).powi(2);
        at * Mat4::from_translation(PORTAL_CENTRE)
            * Mat4::from_scale(Vec3::new(v.powf(1.5), v.sqrt(), 1.0))
            * Mat4::from_rotation_z(spin)
            * Mat4::from_translation(-PORTAL_CENTRE)
    });
    let flare = (1.0 - ((open - 0.8) / 0.2).powi(2)).max(0.0);
    let pulse = portal_pulse(time);
    PortalLook {
        frame,
        veil,
        glow: PORTAL_GLOW * pulse * (1.0 + 0.6 * flare) * brightness,
        light_pos: at.transform_point3(PORTAL_CENTRE),
        light: PORTAL_LIGHT * PORTAL_INTENSITY * (v + 0.8 * flare) * pulse * brightness,
    }
}

/// Draws a portal, as far open as [`Portal::open`] says, with the light it
/// throws. `brightness` (0 to 1) scales that light, for fades.
pub fn draw_portal(
    scene: &mut Scene,
    models: &ModelSet,
    portal: &Portal,
    time: f32,
    brightness: f32,
) {
    let look = portal_look(portal, time, brightness);
    scene.draw(models.id(Model::Portal), look.frame, Vec3::ONE);
    if let Some(veil) = look.veil {
        scene.draw_glow(models.id(Model::PortalVeil), veil, look.glow);
    }
    scene.light(look.light_pos, look.light, PORTAL_RADIUS);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        inventory_ui::{RELIC, rarity_color},
        items::Rarity,
        player::EYE_HEIGHT,
        torches::{TORCH_INTENSITY, TORCH_LIGHT, TORCH_RADIUS},
        town::{NPC_RADIUS, PORTAL_OPEN_TIME},
    };

    /// Whoever looks at a fixture in these tests, a few steps off.
    const EYE: Vec3 = Vec3::new(3.5, EYE_HEIGHT, 10.0);

    fn npc(role: Role) -> Npc {
        Npc {
            role,
            pos: Vec2::new(5.5, 4.5),
            yaw: 0.6,
        }
    }

    /// Which way a transform's model front (-Z) points on the ground, as a
    /// yaw.
    fn facing(m: Mat4) -> f32 {
        let f = m.transform_vector3(Vec3::NEG_Z);
        f.x.atan2(-f.z)
    }

    /// The player `dist` tiles from `npc`, `rel` radians round to its right
    /// from where it faces.
    fn player_at(npc: &Npc, rel: f32, dist: f32) -> Vec3 {
        let a = npc.yaw + rel;
        let at = npc.pos + Vec2::new(a.sin(), -a.cos()) * dist;
        Vec3::new(at.x, EYE_HEIGHT, at.y)
    }

    #[test]
    fn the_head_turns_to_a_near_player_and_not_a_far_one() {
        for role in Role::ALL {
            let n = npc(role);
            for time in [0.0, 3.7, 12.0] {
                for rel in [-0.9f32, -0.3, 0.0, 0.5, 1.0] {
                    let pose = npc_pose(&n, player_at(&n, rel, 1.5), time);
                    let turned = wrap(facing(pose.head) - n.yaw);
                    assert!((turned - rel).abs() < 0.03, "{role:?}: {turned} for {rel}");
                    // The body stays put.
                    assert!(wrap(facing(pose.body) - n.yaw).abs() < 1e-3);
                }
                // Far off, wherever the player is, the head does the same.
                let a = npc_pose(&n, player_at(&n, -0.8, 6.0), time);
                let b = npc_pose(&n, player_at(&n, 0.9, 9.0), time);
                assert!(a.head.abs_diff_eq(b.head, 1e-6));
                assert!(wrap(facing(a.head) - n.yaw).abs() < 0.2);
            }
        }
    }

    #[test]
    fn a_head_never_turns_past_the_shoulder_nor_snaps_behind() {
        let n = npc(Role::Trainer);
        let mut last = None;
        for i in 0..=720 {
            let rel = -PI + TAU * i as f32 / 720.0;
            let pose = npc_pose(&n, player_at(&n, rel, 1.2), 1.0);
            let turned = wrap(facing(pose.head) - n.yaw);
            assert!(turned.abs() <= MAX_TURN + 0.15, "{turned} for {rel}");
            if let Some(prev) = last {
                let step: f32 = turned - prev;
                assert!(step.abs() < 0.05, "snapped by {step} at {rel}");
            }
            last = Some(turned);
        }
    }

    #[test]
    fn the_townsfolk_breathe_and_shift_but_keep_their_feet() {
        for role in Role::ALL {
            let n = npc(role);
            let far = player_at(&n, 0.0, 10.0);
            let poses: Vec<NpcPose> = (0..40).map(|i| npc_pose(&n, far, i as f32 * 0.4)).collect();
            let feet = Vec3::new(n.pos.x, 0.0, n.pos.y);
            for p in &poses {
                assert!(p.body.transform_point3(Vec3::ZERO).distance(feet) < 1e-4);
                // The head is on the neck, whatever it does.
                let neck = models::townsfolk(model_of(role)).unwrap().neck;
                let a = p.body.transform_point3(neck);
                let b = p.head.transform_point3(neck);
                assert!(a.distance(b) < 1e-4);
            }
            // Not a statue: the shoulders move, a little.
            let top = |p: &NpcPose| p.body.transform_point3(Vec3::new(0.0, 0.8, 0.0));
            let (lo, hi) = poses
                .iter()
                .map(top)
                .fold((Vec3::MAX, Vec3::MIN), |(lo, hi), t| (lo.min(t), hi.max(t)));
            let moved = (hi - lo).max_element();
            assert!(moved > 0.003 && moved < 0.03, "{role:?}: {moved}");
        }
    }

    #[test]
    fn they_look_down_a_little_at_a_player_close_by() {
        let n = npc(Role::Trainer);
        let pose = npc_pose(&n, player_at(&n, 0.0, 1.0), 0.0);
        let f = pose.head.transform_vector3(Vec3::NEG_Z);
        assert!(f.y < -0.05 && f.y > -0.4, "{f}");
    }

    #[test]
    fn townsfolk_are_drawn_as_body_and_head() {
        let mut scene = Scene::new();
        let n = npc(Role::Merchant);
        draw_npc(&mut scene, &ModelSet::empty(), &n, Vec3::ZERO, 1.0);
        assert_eq!(scene.len(), 2);
        assert_eq!(scene.light_count(), 0);
        assert!(scene.instances().iter().all(|i| !i.glow));
        // They stand within the circle that keeps the player off them.
        for m in models::TOWNSFOLK {
            let (lo, hi) = models::bounds(m);
            assert!(lo.x.abs().max(hi.x.abs()) <= NPC_RADIUS);
            assert!(lo.z.abs().max(hi.z.abs()) <= NPC_RADIUS);
        }
    }

    fn fixture(kind: FixtureKind) -> Fixture {
        Fixture {
            kind,
            pos: Vec2::new(3.5, 7.5),
            yaw: 1.0,
        }
    }

    #[test]
    fn a_brazier_burns_and_lights_the_place_round_it() {
        let mut scene = Scene::new();
        let f = fixture(FixtureKind::Brazier);
        draw_fixture(&mut scene, &ModelSet::empty(), &f, EYE, 2.0, 1.0);
        // The bowl lit, the coals glowing, fire over them, and a light.
        let drawn = scene.instances();
        assert!(!drawn[0].glow && drawn[1].glow && !drawn[1].fire);
        assert!(drawn.len() > 2 + 3 * 6 && drawn[2..].iter().all(|i| i.fire));
        assert_eq!(scene.light_count(), 1);
        let light = scene.lights()[0];
        assert!(light.color.x > light.color.y && light.color.y > light.color.z);
        assert!(
            light
                .position
                .distance(Vec3::new(3.5, BRAZIER_LIGHT_HEIGHT, 7.5))
                < 1e-5
        );
        // Warmer and stronger than a wall torch, and further reaching.
        let torch = TORCH_LIGHT * TORCH_INTENSITY;
        assert!((BRAZIER_LIGHT * BRAZIER_INTENSITY).length() > 1.15 * torch.length());
        assert!(light.color.z / light.color.x <= torch.z / torch.x);
        assert!(light.radius > TORCH_RADIUS);
        // It flickers, and a fade puts it out.
        let a = brazier_light(&f, 0.3, 1.0).1;
        let b = brazier_light(&f, 0.9, 1.0).1;
        assert_ne!(a, b);
        for i in 0..300 {
            let k = brazier_flicker(f.pos, i as f32 * 0.041);
            assert!((0.75..1.25).contains(&k), "{k}");
        }
        let mut dark = Scene::new();
        draw_fixture(&mut dark, &ModelSet::empty(), &f, EYE, 2.0, 0.0);
        assert_eq!(dark.light_count(), 0);
        // The flames stand on the coals, in the bowl, and what comes away
        // from them goes up.
        let at = standing(f.pos, f.yaw).transform_point3(BRAZIER_FIRE);
        let foot = |i: &engine::Instance| i.transform.transform_point3(Vec3::ZERO);
        // Three flames of three tongues, each fading between two pictures.
        let rooted = drawn[2..].iter().filter(|i| foot(i).distance(at) < 0.1);
        assert!(rooted.count() >= 3 * 3 * 2);
        for i in &drawn[2..] {
            let base = foot(i);
            let out = Vec2::new(base.x - at.x, base.z - at.z).length();
            assert!(out < 0.4 && base.y > at.y - 0.05, "{base}");
        }
    }

    #[test]
    fn a_stall_and_a_dummy_are_one_thing_each_and_unlit() {
        for kind in [FixtureKind::Stall, FixtureKind::Dummy] {
            let mut scene = Scene::new();
            let f = fixture(kind);
            draw_fixture(&mut scene, &ModelSet::empty(), &f, EYE, 2.0, 1.0);
            assert_eq!(scene.len(), 1);
            assert_eq!(scene.light_count(), 0);
            assert!(
                scene.instances()[0]
                    .transform
                    .abs_diff_eq(standing(f.pos, f.yaw), 1e-6)
            );
        }
    }

    #[test]
    fn a_lantern_glows_steadily_and_lights_a_pool_round_it() {
        let mut scene = Scene::new();
        let f = fixture(FixtureKind::Lantern);
        draw_fixture(&mut scene, &ModelSet::empty(), &f, EYE, 2.0, 1.0);
        // The post lit, its panes glowing, and one light.
        let drawn = scene.instances();
        assert_eq!(drawn.len(), 2);
        assert!(!drawn[0].glow && drawn[1].glow);
        assert!(
            drawn
                .iter()
                .all(|i| i.transform.abs_diff_eq(standing(f.pos, f.yaw), 1e-6))
        );
        assert_eq!(scene.light_count(), 1);
        // It shines from inside the lantern, out on its bracket over head
        // height, not from the post.
        let light = scene.lights()[0];
        let at = standing(f.pos, f.yaw).transform_point3(LANTERN_FLAME);
        assert!(light.position.distance(at) < 1e-5);
        assert!(light.position.y > EYE_HEIGHT + 0.25);
        assert!(Vec2::new(light.position.x, light.position.z).distance(f.pos) > 0.2);
        // Warm, in the torch's family: a little weaker, a little yellower,
        // reaching a little less far, but still a pool tiles across.
        let torch = TORCH_LIGHT * TORCH_INTENSITY;
        let mine = LANTERN_LIGHT * LANTERN_INTENSITY;
        assert!(light.color.x > light.color.y && light.color.y > light.color.z);
        assert!(mine.length() < torch.length() && mine.length() > 0.6 * torch.length());
        assert!(LANTERN_LIGHT.y / LANTERN_LIGHT.x > TORCH_LIGHT.y / TORCH_LIGHT.x);
        assert!(hue(LANTERN_LIGHT) > hue(TORCH_LIGHT) && hue(LANTERN_LIGHT) < 45.0);
        assert!(light.radius < TORCH_RADIUS && light.radius >= 4.0);
        // It hardly flickers, far less than an open fire, and its colour
        // never shifts: only its strength.
        let range = |k: &dyn Fn(f32) -> f32| {
            (0..400)
                .map(|i| k(i as f32 * 0.037))
                .fold((f32::MAX, f32::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)))
        };
        let (lo, hi) = range(&|t| lantern_flicker(f.pos, t));
        assert!(lo > 0.95 && hi < 1.05 && hi > lo, "{lo}..{hi}");
        let (blo, bhi) = range(&|t| brazier_flicker(f.pos, t));
        assert!(hi - lo < 0.5 * (bhi - blo));
        let hue_at = |t: f32| lantern_light(&f, t, 1.0).1.normalize();
        for i in 0..50 {
            assert!(hue_at(i as f32 * 0.21).abs_diff_eq(hue_at(0.0), 1e-5));
        }
        // A fade puts it out, panes and all.
        let mut dark = Scene::new();
        draw_fixture(&mut dark, &ModelSet::empty(), &f, EYE, 2.0, 0.0);
        assert_eq!(dark.light_count(), 0);
        assert_eq!(lantern_light(&f, 1.0, 0.0).1, Vec3::ZERO);
    }

    #[test]
    fn the_square_s_furniture_is_one_thing_each_and_unlit() {
        for kind in [
            FixtureKind::Well,
            FixtureKind::Cart,
            FixtureKind::Stack,
            FixtureKind::Bench,
        ] {
            let mut scene = Scene::new();
            let f = fixture(kind);
            draw_fixture(&mut scene, &ModelSet::empty(), &f, EYE, 2.0, 1.0);
            assert_eq!(scene.len(), 1, "{kind:?}");
            assert_eq!(scene.light_count(), 0);
            assert!(!scene.instances()[0].glow);
            assert!(
                scene.instances()[0]
                    .transform
                    .abs_diff_eq(standing(f.pos, f.yaw), 1e-6)
            );
        }
        // Every kind of fixture has a model of its own.
        let models: std::collections::HashSet<Model> =
            FixtureKind::ALL.into_iter().map(fixture_model).collect();
        assert_eq!(models.len(), FixtureKind::ALL.len());
    }

    fn portal(age: f32) -> Portal {
        Portal {
            age,
            ..Portal::standing(Vec2::new(8.5, 2.5), 0.3)
        }
    }

    #[test]
    fn a_portal_s_light_is_none_shut_and_full_open() {
        for time in [0.0, 1.0, 7.3] {
            let shut = portal_look(&portal(0.0), time, 1.0);
            assert_eq!(shut.light, Vec3::ZERO);
            assert!(shut.veil.is_none());
            let full = PORTAL_LIGHT * PORTAL_INTENSITY * portal_pulse(time);
            for age in [PORTAL_OPEN_TIME, PORTAL_OPEN_TIME + 5.0] {
                let open = portal_look(&portal(age), time, 1.0);
                assert!((open.light - full).length() < 1e-4, "{}", open.light);
                assert!(open.veil.is_some());
            }
            // Faded out, nothing.
            assert_eq!(portal_look(&portal(5.0), time, 0.0).light, Vec3::ZERO);
        }
        // On the way it grows, flaring past full near the end.
        let strength = |age: f32| portal_look(&portal(age), 0.0, 1.0).light.length();
        let peak = (0..=24)
            .map(|i| strength(i as f32 * 0.05))
            .fold(0.0, f32::max);
        assert!(peak > 1.3 * strength(PORTAL_OPEN_TIME));
        assert!(strength(0.2) < strength(0.6));
        // The pulse is slow and gentle.
        for i in 0..200 {
            let p = portal_pulse(i as f32 * 0.1);
            assert!((0.8..1.2).contains(&p));
        }
        let fast = (portal_pulse(0.05) - portal_pulse(0.0)).abs();
        assert!(fast < 0.01);
    }

    #[test]
    fn a_portal_rises_out_of_the_floor_and_its_light_tears_open() {
        let p = portal(0.0);
        let at = |m: Mat4, y: f32| m.transform_point3(Vec3::new(0.0, y, 0.0)).y;
        // Shut, the whole ring is under the floor; open, it stands on it.
        let shut = portal_look(&p, 0.0, 1.0);
        assert!(at(shut.frame, models::bounds(Model::Portal).1.y) < 0.0);
        let open = portal_look(&portal(PORTAL_OPEN_TIME), 0.0, 1.0);
        assert!(at(open.frame, 0.0).abs() < 1e-5);
        // Half open, the veil is a slit: much taller than it is wide.
        let half = portal_look(&portal(0.55 * PORTAL_OPEN_TIME), 0.0, 1.0)
            .veil
            .unwrap();
        let r = models::VEIL_RADIUS;
        let c = PORTAL_CENTRE;
        // Its rim, in the portal's own frame.
        let own = standing(p.pos, p.yaw).inverse() * half;
        let rim: Vec<Vec3> = (0..64)
            .map(|k| {
                let a = TAU * k as f32 / 64.0;
                own.transform_point3(c + Vec3::new(a.cos(), a.sin(), 0.0) * r) - c
            })
            .collect();
        let wide = rim.iter().map(|p| p.x.abs()).fold(0.0, f32::max);
        let tall = rim.iter().map(|p| p.y.abs()).fold(0.0, f32::max);
        assert!(tall > 2.0 * wide, "{tall} {wide}");
        assert!(rim.iter().all(|p| p.z.abs() < 1e-4));
        // Open, it fills the ring: as wide as it is tall, about its middle.
        let veil = open.veil.unwrap();
        let mid = veil.transform_point3(c);
        assert!(mid.distance(open.frame.transform_point3(c)) < 1e-5);
        let wide = veil.transform_vector3(Vec3::X * r).length();
        assert!((wide - r).abs() < 1e-4);
    }

    #[test]
    fn a_portal_is_drawn_as_ring_veil_and_light() {
        let mut scene = Scene::new();
        draw_portal(&mut scene, &ModelSet::empty(), &portal(3.0), 1.0, 1.0);
        let drawn = scene.instances();
        assert_eq!(drawn.len(), 2);
        assert!(!drawn[0].glow && drawn[1].glow);
        assert_eq!(scene.light_count(), 1);
        // Its light shines from the middle of the ring.
        let light = scene.lights()[0];
        let centre = standing(Vec2::new(8.5, 2.5), 0.3).transform_point3(PORTAL_CENTRE);
        assert!(light.position.distance(centre) < 1e-5);
        assert_eq!(light.radius, PORTAL_RADIUS);
        // Just opened: no veil and no light yet, only the ring.
        let mut first = Scene::new();
        draw_portal(&mut first, &ModelSet::empty(), &portal(0.0), 1.0, 1.0);
        assert_eq!((first.len(), first.light_count()), (1, 0));
    }

    /// The hue of a colour, in degrees.
    fn hue(c: Vec3) -> f32 {
        let (max, min) = (c.max_element(), c.min_element());
        let d = max - min;
        let h = if max == c.x {
            60.0 * ((c.y - c.z) / d)
        } else if max == c.y {
            60.0 * ((c.z - c.x) / d) + 120.0
        } else {
            60.0 * ((c.x - c.y) / d) + 240.0
        };
        h.rem_euclid(360.0)
    }

    #[test]
    fn a_portal_s_colour_is_its_own() {
        let mine = hue(PORTAL_LIGHT);
        let veil = Vec3::from(models::build(Model::PortalVeil).vertices[0].tint);
        assert!((hue(veil) - mine).abs() < 10.0, "{}", hue(veil));
        let rgb = |c: engine::Color| Vec3::new(c.r, c.g, c.b);
        let mut others = vec![
            ("torch", TORCH_LIGHT),
            ("brazier", BRAZIER_LIGHT),
            ("lantern", LANTERN_LIGHT),
            ("bolt", Vec3::new(0.6, 1.2, 3.0)),
        ];
        for r in [
            Rarity::Uncommon,
            Rarity::Rare,
            Rarity::Epic,
            Rarity::Legendary,
        ] {
            others.push(("rarity", rgb(rarity_color(r))));
        }
        others.push(("relic", rgb(RELIC)));
        for (name, c) in others {
            let d = (hue(c) - mine).rem_euclid(360.0);
            let d = d.min(360.0 - d);
            assert!(d > 40.0, "{name}: {d} degrees apart");
        }
        // Saturated: a cold light, not a grey one.
        assert!(PORTAL_LIGHT.min_element() < 0.4 * PORTAL_LIGHT.max_element());
    }
}
