//! How the moving things are posed and drawn: enemies, chests and the
//! player's held sword. Everything is a rigid model, so life comes from
//! moving, tilting and tinting the whole thing.

use std::f32::consts::PI;

use engine::{
    Gpu, MeshId, Renderer, Scene,
    glam::{Mat4, Vec2, Vec3},
};

use crate::{
    combat::{Combat, DEATH_TIME, Enemy, EnemyKind, Fighter, HURT_TIME, Mind},
    models::{self, Model},
};

/// How much bigger an elite stands than its ordinary kind.
const ELITE_SCALE: f32 = 1.15;
/// An elite's cold cast, against the warm torch.
const ELITE_TINT: Vec3 = Vec3::new(0.62, 0.74, 1.0);
/// The flash of something that has just been hit.
const HURT_TINT: Vec3 = Vec3::new(1.0, 0.3, 0.3);

/// The uploaded mesh of every model.
#[derive(Debug, Clone)]
pub struct ModelSet {
    ids: [MeshId; Model::ALL.len()],
}

impl ModelSet {
    /// Builds and uploads every model.
    pub fn upload(gpu: &Gpu, renderer: &mut Renderer) -> Self {
        renderer.clear_dynamic_meshes();
        Self {
            ids: Model::ALL.map(|m| renderer.add_mesh(gpu, &models::build(m))),
        }
    }

    pub fn id(&self, model: Model) -> MeshId {
        let index = Model::ALL
            .iter()
            .position(|&m| m == model)
            .expect("every model is listed in Model::ALL");
        self.ids[index]
    }
}

/// The model an enemy kind wears.
pub fn model_of(kind: EnemyKind) -> Model {
    match kind {
        EnemyKind::Skeleton => Model::Skeleton,
        EnemyKind::Ghoul => Model::Ghoul,
        EnemyKind::Brute => Model::Brute,
        EnemyKind::Lord => Model::Lord,
    }
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A model standing at ground position `pos` (tile units), turned to `yaw`
/// (0 faces north, positive turns east), in world space.
pub fn standing(pos: Vec2, yaw: f32) -> Mat4 {
    // Models face -Z; a turn of -yaw about Y points that at (sin yaw, -cos yaw).
    Mat4::from_translation(Vec3::new(pos.x, 0.0, pos.y)) * Mat4::from_rotation_y(-yaw)
}

/// Where and how an enemy is drawn at `time`, `alpha` of the way from its
/// previous tick to its latest. Returns its transform and tint.
pub fn enemy_pose(enemy: &Enemy, alpha: f32, time: f32) -> (Mat4, Vec3) {
    let pos = enemy.prev_pos.lerp(enemy.pos, alpha.clamp(0.0, 1.0));
    let scale = if enemy.elite { ELITE_SCALE } else { 1.0 };
    let mut tint = if enemy.elite { ELITE_TINT } else { Vec3::ONE };
    // Each enemy keeps its own rhythm, so a pack does not bob in step.
    let phase = pos.x * 1.7 + pos.y * 2.3;

    // In its own frame: +X tilt leans back (it faces -Z), -Z is forward.
    let lean;
    let mut forward = 0.0;
    let mut lift = 0.0;
    let mut squash = 1.0;
    match enemy.mind {
        Mind::Idle => {
            // Slow breathing sway.
            lean = 0.03 * (time * 1.3 + phase).sin();
        }
        Mind::Chasing => {
            let stride = time * enemy.stats.speed * 5.0 + phase;
            lift = 0.03 * stride.sin().abs();
            lean = -0.12 + 0.04 * stride.sin();
        }
        Mind::WindingUp { .. } => {
            // Rear back as the blow builds: the warning the player reads.
            let p = enemy.windup_progress().unwrap_or(0.0);
            lean = 0.32 * smooth(p);
            lift = 0.04 * smooth(p);
        }
        Mind::Recovering { t } => {
            // Thrown forward by the blow, then drawn back up.
            let p = (t / 0.3).clamp(0.0, 1.0);
            lean = -0.38 * (1.0 - smooth(p));
            forward = 0.16 * (1.0 - smooth(p));
        }
        Mind::Dying { t } => {
            // Topples backwards, sinks and goes dark.
            let p = (t / DEATH_TIME).clamp(0.0, 1.0);
            lean = 1.45 * smooth(p);
            squash = 1.0 - 0.5 * p * p;
            tint *= 1.0 - 0.85 * p;
        }
    }
    if enemy.hurt > 0.0 && enemy.is_alive() {
        tint = tint.lerp(HURT_TINT, (enemy.hurt / HURT_TIME).clamp(0.0, 1.0));
    }

    let local = Mat4::from_translation(Vec3::new(0.0, lift, -forward))
        * Mat4::from_rotation_x(lean)
        * Mat4::from_scale(Vec3::new(scale, scale * squash, scale));
    (standing(pos, enemy.yaw) * local, tint)
}

/// The held sword's transform in view space (camera at the origin looking
/// down -Z, +X right, +Y up). `swing` is how far through a swing it is, 0 to
/// 1, or `None` at rest; `time` and `moving` drive the idle sway.
pub fn sword_pose(swing: Option<f32>, time: f32, moving: bool) -> Mat4 {
    // The sword model stands upright: grip at the origin, blade along +Y,
    // flats facing +-X.
    let sway_rate = if moving { 9.0 } else { 1.6 };
    let sway_size = if moving { 0.012 } else { 0.004 };
    let sway = Vec3::new(
        (time * sway_rate * 0.5).sin() * sway_size,
        (time * sway_rate).sin().abs() * sway_size,
        0.0,
    );
    // At rest: low on the right, tip tilted forward and a little inward.
    let rest_pos = Vec3::new(0.26, -0.27, -0.52);
    let (rest_pitch, rest_roll, rest_yaw) = (-0.55, 0.22, 0.0);

    let Some(p) = swing else {
        return Mat4::from_translation(rest_pos + sway)
            * Mat4::from_rotation_z(rest_roll)
            * Mat4::from_rotation_x(rest_pitch);
    };
    // A swing in three beats: draw back up and to the right, cut down and
    // across to the left, then return to rest.
    let p = p.clamp(0.0, 1.0);
    let (pos, pitch, roll, yaw);
    let back_pos = Vec3::new(0.34, -0.08, -0.5);
    let end_pos = Vec3::new(-0.16, -0.34, -0.6);
    if p < 0.22 {
        let k = smooth(p / 0.22);
        pos = rest_pos.lerp(back_pos, k);
        pitch = rest_pitch + (0.25 - rest_pitch) * k;
        roll = rest_roll + (-0.75 - rest_roll) * k;
        yaw = rest_yaw;
    } else if p < 0.5 {
        let k = smooth((p - 0.22) / 0.28);
        pos = back_pos.lerp(end_pos, k);
        pitch = 0.25 + (-1.35 - 0.25) * k;
        roll = -0.75 + (1.15 + 0.75) * k;
        yaw = 0.5 * k;
    } else {
        let k = smooth((p - 0.5) / 0.5);
        pos = end_pos.lerp(rest_pos, k);
        pitch = -1.35 + (rest_pitch + 1.35) * k;
        roll = 1.15 + (rest_roll - 1.15) * k;
        yaw = 0.5 * (1.0 - k);
    }
    Mat4::from_translation(pos)
        * Mat4::from_rotation_y(yaw)
        * Mat4::from_rotation_z(roll)
        * Mat4::from_rotation_x(pitch)
}

/// Adds everything that moves to `scene`.
pub fn draw(
    scene: &mut Scene,
    models: &ModelSet,
    combat: &Combat,
    alpha: f32,
    time: f32,
    player_moving: bool,
) {
    for enemy in &combat.enemies {
        let (transform, tint) = enemy_pose(enemy, alpha, time);
        scene.draw(models.id(model_of(enemy.kind)), transform, tint);
    }
    for &chest in &combat.chests {
        // Chests face out of their corner well enough turned a fixed way
        // that varies from chest to chest.
        let turn = ((chest.x * 3.0 + chest.y * 5.0) as i32).rem_euclid(4) as f32 * (PI / 2.0);
        scene.draw(models.id(Model::Chest), standing(chest, turn), Vec3::ONE);
    }
    draw_held(scene, models, &combat.fighter, time, player_moving);
}

/// Adds the player's held weapon, unless they are dead.
pub fn draw_held(
    scene: &mut Scene,
    models: &ModelSet,
    fighter: &Fighter,
    time: f32,
    player_moving: bool,
) {
    if fighter.is_dead() {
        return;
    }
    let tint = Vec3::ONE.lerp(HURT_TINT, (fighter.hurt / HURT_TIME).clamp(0.0, 1.0) * 0.5);
    scene.draw_held(
        models.id(Model::Sword),
        sword_pose(fighter.swing_progress(), time, player_moving),
        tint,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::Swing;

    fn at(m: Mat4, p: Vec3) -> Vec3 {
        m.transform_point3(p)
    }

    #[test]
    fn standing_models_face_their_yaw() {
        let pos = Vec2::new(3.5, 7.5);
        // Model forward is -Z. Yaw 0 is north (-Z in the world), 90 degrees is east (+X).
        let north = standing(pos, 0.0).transform_vector3(Vec3::NEG_Z);
        assert!((north - Vec3::NEG_Z).length() < 1e-5);
        let east = standing(pos, PI / 2.0).transform_vector3(Vec3::NEG_Z);
        assert!((east - Vec3::X).length() < 1e-5, "{east}");
        let south = standing(pos, PI).transform_vector3(Vec3::NEG_Z);
        assert!((south - Vec3::Z).length() < 1e-5);
        assert_eq!(at(standing(pos, 1.0), Vec3::ZERO), Vec3::new(3.5, 0.0, 7.5));
    }

    #[test]
    fn enemies_stand_where_they_are_between_ticks() {
        let mut e = Enemy::new(EnemyKind::Skeleton, false, 1, Vec2::new(2.0, 2.0));
        e.prev_pos = Vec2::new(1.0, 2.0);
        let (m, tint) = enemy_pose(&e, 0.5, 0.0);
        let feet = at(m, Vec3::ZERO);
        assert!((feet - Vec3::new(1.5, 0.0, 2.0)).length() < 0.05, "{feet}");
        assert_eq!(tint, Vec3::ONE);
        // Upright: the top of its head is above its feet.
        let head = at(m, Vec3::Y);
        let drift = head - feet;
        assert!(head.y > 0.9 && Vec2::new(drift.x, drift.z).length() < 0.1);
    }

    #[test]
    fn elites_are_bigger_and_tinted_and_hits_flash() {
        let plain = Enemy::new(EnemyKind::Ghoul, false, 1, Vec2::ONE);
        let elite = Enemy::new(EnemyKind::Ghoul, true, 1, Vec2::ONE);
        let height = |e: &Enemy| {
            let (m, _) = enemy_pose(e, 1.0, 0.0);
            at(m, Vec3::Y).distance(at(m, Vec3::ZERO))
        };
        assert!(height(&elite) > height(&plain) * 1.1);
        assert_eq!(enemy_pose(&elite, 1.0, 0.0).1, ELITE_TINT);

        let mut hurt = plain.clone();
        hurt.hurt = HURT_TIME;
        assert_eq!(enemy_pose(&hurt, 1.0, 0.0).1, HURT_TINT);
    }

    #[test]
    fn a_blow_rears_back_then_lunges_and_the_dead_fall() {
        // Facing north (-Z): leaning back moves the head towards +Z.
        let head_z = |mind: Mind| {
            let mut e = Enemy::new(EnemyKind::Skeleton, false, 1, Vec2::new(5.0, 5.0));
            e.mind = mind;
            let (m, tint) = enemy_pose(&e, 1.0, 0.0);
            (at(m, Vec3::Y), tint)
        };
        let windup = EnemyKind::Skeleton.base().windup;
        let (reared, _) = head_z(Mind::WindingUp { t: windup });
        assert!(reared.z > 5.2, "did not rear back: {reared}");
        let (lunged, _) = head_z(Mind::Recovering { t: 0.0 });
        assert!(lunged.z < 4.6, "did not lunge: {lunged}");
        let (settled, _) = head_z(Mind::Recovering { t: 0.5 });
        assert!((settled.z - 5.0).abs() < 0.01);

        let (fallen, dark) = head_z(Mind::Dying { t: DEATH_TIME });
        assert!(fallen.y < 0.3, "still standing: {fallen}");
        assert!(dark.max_element() < 0.2);
    }

    #[test]
    fn the_sword_rests_low_on_the_right_and_cuts_across() {
        let grip = |swing| at(sword_pose(swing, 0.0, false), Vec3::ZERO);
        let tip = |swing| at(sword_pose(swing, 0.0, false), Vec3::Y * 0.5);
        // At rest: in front of the camera, right of centre, below eye level,
        // tip above the grip and further forward.
        let (g, t) = (grip(None), tip(None));
        assert!(g.x > 0.1 && g.y < -0.1 && g.z < -0.3, "{g}");
        assert!(t.y > g.y && t.z < g.z, "tip {t} grip {g}");
        // Drawn back, the tip is up and to the right; at the end of the cut
        // it has crossed to the left and dropped.
        let back = tip(Some(0.22));
        let cut = tip(Some(0.5));
        assert!(back.x > 0.3 && back.y > 0.2, "{back}");
        assert!(cut.x < back.x - 0.5 && cut.y < back.y - 0.3, "{cut}");
        // And it comes home.
        assert!((tip(Some(1.0)) - t).length() < 1e-3);
        assert!((tip(Some(0.0)) - t).length() < 1e-3);
        // Always in front of the camera.
        for i in 0..=20 {
            let p = i as f32 / 20.0;
            assert!(grip(Some(p)).z < -0.2 && tip(Some(p)).z < -0.2);
        }
    }

    #[test]
    fn the_sword_follows_the_fighter_s_swing() {
        let mut f = Fighter::default();
        let rest = sword_pose(f.swing_progress(), 0.0, false);
        f.swing = Swing::Recovering { t: 0.0 };
        assert_ne!(sword_pose(f.swing_progress(), 0.0, false), rest);
    }

    #[test]
    fn every_enemy_kind_has_a_model() {
        let kinds = [
            EnemyKind::Skeleton,
            EnemyKind::Ghoul,
            EnemyKind::Brute,
            EnemyKind::Lord,
        ];
        let mut seen: Vec<Model> = kinds.map(model_of).to_vec();
        seen.dedup();
        assert_eq!(seen.len(), kinds.len());
    }
}
