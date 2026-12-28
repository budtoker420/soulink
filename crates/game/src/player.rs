//! The player's body: position, facing and movement. No rendering here.

use std::f32::consts::FRAC_PI_2;

use engine::glam::Vec2;

use crate::{collision, grid::TileGrid};

/// Collision radius in tiles.
pub const RADIUS: f32 = 0.28;
/// A man's eye height above the floor, in world units (one tile = one unit);
/// other races have their own ([`crate::races::RaceDef::eyes`]). It is a
/// little under a skeleton's eye sockets, so a skeleton or a townsman is met
/// nearly eye to eye, a ghoul is looked down on, and the brute and the lord
/// loom. The crown of the head is well under a doorway's lintel.
pub const EYE_HEIGHT: f32 = 0.82;
/// Walking speed in tiles per second: a little quicker than a skeleton and
/// no quicker than the boss, so a ghoul runs down anyone who only walks.
pub const WALK_SPEED: f32 = 1.6;
/// Running speed in tiles per second: clear of every enemy, a ghoul only
/// just, for as long as the stamina lasts.
pub const RUN_SPEED: f32 = 2.6;
/// The most [`Player::step_scaled`] will speed a step up by: a guard against
/// a runaway multiplier, well above anything Agility gives.
pub const MAX_SPEED_SCALE: f32 = 2.0;
/// How far up or down the player can look.
pub const MAX_PITCH: f32 = 85.0 * std::f32::consts::PI / 180.0;

/// Movement wishes for one tick, already read from the keyboard.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct MoveIntent {
    /// +1 forward, -1 back.
    pub forward: f32,
    /// +1 right, -1 left.
    pub strafe: f32,
    pub run: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Player {
    /// Ground position in tile units (`x` east, `y` = floor row, south).
    pub pos: Vec2,
    /// Position before the last tick, for smooth rendering between ticks.
    pub prev_pos: Vec2,
    /// Radians; 0 faces north (towards row 0), positive turns right (east).
    pub yaw: f32,
    /// Radians; positive looks up.
    pub pitch: f32,
    /// How high the eyes are above the floor: the race's own.
    pub eyes: f32,
}

impl Player {
    pub fn new(pos: Vec2, yaw: f32) -> Self {
        Self {
            pos,
            prev_pos: pos,
            yaw,
            pitch: 0.0,
            eyes: EYE_HEIGHT,
        }
    }

    /// The same player stood somewhere else, looking ahead.
    pub fn moved_to(&self, pos: Vec2, yaw: f32) -> Self {
        Self {
            eyes: self.eyes,
            ..Self::new(pos, yaw)
        }
    }

    /// Spawns at the centre of `tile`, facing whichever cardinal direction has
    /// the longest clear run of walkable tiles.
    pub fn spawn(grid: &impl TileGrid, tile: (u32, u32)) -> Self {
        let pos = Vec2::new(tile.0 as f32 + 0.5, tile.1 as f32 + 0.5);
        Self::new(pos, open_facing(grid, tile))
    }

    /// Unit vector of the facing direction on the ground plane.
    pub fn forward(&self) -> Vec2 {
        let (s, c) = self.yaw.sin_cos();
        Vec2::new(s, -c)
    }

    /// Unit vector to the right on the ground plane.
    pub fn right(&self) -> Vec2 {
        let (s, c) = self.yaw.sin_cos();
        Vec2::new(c, s)
    }

    /// Applies mouse look. `delta` is in radians (already scaled by sensitivity).
    pub fn look(&mut self, delta_yaw: f32, delta_pitch: f32) {
        self.yaw = (self.yaw + delta_yaw).rem_euclid(std::f32::consts::TAU);
        self.pitch = (self.pitch + delta_pitch).clamp(-MAX_PITCH, MAX_PITCH);
    }

    /// One movement tick of `dt` seconds against `grid`.
    #[cfg(test)]
    pub fn step(&mut self, grid: &impl TileGrid, intent: MoveIntent, dt: f32) {
        self.step_scaled(grid, intent, 1.0, dt);
    }

    /// One movement tick of `dt` seconds against `grid`, at `scale` times
    /// (0 to [`MAX_SPEED_SCALE`]) the speed the intent asks for: slowed by
    /// what the player's fighting commits them to (see
    /// [`crate::combat::Fighter::move_scale`]), quickened or slowed by
    /// Agility (see [`crate::derived::Derived::movement`]).
    pub fn step_scaled(&mut self, grid: &impl TileGrid, intent: MoveIntent, scale: f32, dt: f32) {
        self.prev_pos = self.pos;
        let wish = self.wish(intent);
        let scale = if scale.is_finite() {
            scale.clamp(0.0, MAX_SPEED_SCALE)
        } else {
            0.0
        };
        if wish == Vec2::ZERO || scale <= 0.0 {
            return;
        }
        let speed = if intent.run { RUN_SPEED } else { WALK_SPEED };
        let delta = wish * speed * scale * dt;
        self.pos = collision::move_circle(grid, self.pos, delta, RADIUS);
    }

    /// The way `intent`'s keys point on the ground, as a unit vector, or
    /// zero when they point nowhere.
    pub fn wish(&self, intent: MoveIntent) -> Vec2 {
        let wish = self.forward() * intent.forward + self.right() * intent.strafe;
        if wish.length_squared() < 1e-6 {
            Vec2::ZERO
        } else {
            wish.normalize()
        }
    }

    /// Position between the last two ticks, `alpha` of the way to the latest.
    pub fn interpolated_pos(&self, alpha: f32) -> Vec2 {
        self.prev_pos.lerp(self.pos, alpha.clamp(0.0, 1.0))
    }
}

/// How high the eyes of each race are: what the dungeon must look right from.
#[cfg(test)]
pub fn every_eyes() -> [f32; crate::races::Race::ALL.len()] {
    crate::races::Race::ALL.map(|race| race.def().eyes)
}

/// How far from the eye the corners of the camera's near plane are, on a
/// screen up to 21:9: nothing nearer is sure to be drawn whole.
#[cfg(test)]
pub fn near_corners() -> f32 {
    let camera = engine::Camera::default();
    let up = (camera.fov_y / 2.0).tan();
    camera.near * engine::glam::Vec3::new(1.0, up, up * 21.0 / 9.0).length()
}

/// The yaw (radians) of the cardinal direction from `tile` with the most
/// walkable tiles in a straight line. Ties prefer east, south, west, north.
pub fn open_facing(grid: &impl TileGrid, tile: (u32, u32)) -> f32 {
    // (dx, dy, yaw): east, south, west, north.
    let dirs = [
        (1, 0, FRAC_PI_2),
        (0, 1, 2.0 * FRAC_PI_2),
        (-1, 0, 3.0 * FRAC_PI_2),
        (0, -1, 0.0),
    ];
    let (w, h) = grid.size();
    let limit = w.max(h) as i32 + 1;
    let run = |dx: i32, dy: i32| {
        (1..=limit)
            .take_while(|i| !grid.blocks(tile.0 as i32 + dx * i, tile.1 as i32 + dy * i))
            .count()
    };
    let mut best = (0, dirs[0].2);
    for (dx, dy, yaw) in dirs {
        let n = run(dx, dy);
        if n > best.0 {
            best = (n, yaw);
        }
    }
    best.1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::AsciiGrid;
    use crate::models::{self, Model};

    #[test]
    fn the_eyes_are_at_a_mans_height_among_the_creatures() {
        let top = |m: Model| models::bounds(m).1.y;
        // A skeleton is met nearly eye to eye: the eyes are a little under
        // the crown of its skull and over its shoulders.
        let skeleton = models::joints(Model::Skeleton).unwrap();
        assert!(EYE_HEIGHT < top(Model::Skeleton) && EYE_HEIGHT > top(Model::Skeleton) - 0.2);
        assert!(EYE_HEIGHT > skeleton.arms[0][0].y);
        // So are the townsfolk, the stooped merchant and the tall trainer,
        // within a hand's breadth.
        for m in models::TOWNSFOLK {
            let eyes = models::townsfolk(m).unwrap().eyes.y;
            assert!((eyes - EYE_HEIGHT).abs() < 0.12, "{}: {eyes}", m.name());
        }
        // A crouching ghoul is looked down on; the brute and the lord loom.
        assert!(top(Model::Ghoul) < EYE_HEIGHT);
        for m in [
            Model::Brute,
            Model::Lord,
            Model::TombGuardian,
            Model::BoneAbbot,
            Model::CaveTroll,
        ] {
            assert!(top(m) > EYE_HEIGHT + 0.3, "{}", m.name());
        }
    }

    #[test]
    fn faces_the_open_corridor() {
        let g = AsciiGrid::new(&["#####", "#.###", "#.###", "#.###", "#####"]);
        let p = Player::spawn(&g, (1, 1));
        assert_eq!(p.pos, Vec2::new(1.5, 1.5));
        assert!(
            (p.forward() - Vec2::Y).length() < 1e-5,
            "facing {:?}",
            p.forward()
        );
    }

    #[test]
    fn w_moves_forward_d_moves_right() {
        let g = AsciiGrid::new(&["#####", "#...#", "#...#", "#...#", "#####"]);
        let mut p = Player::new(Vec2::new(2.5, 2.5), 0.0);
        p.step(
            &g,
            MoveIntent {
                forward: 1.0,
                ..Default::default()
            },
            0.1,
        );
        assert!(p.pos.y < 2.5 && (p.pos.x - 2.5).abs() < 1e-5);
        let before = p.pos;
        p.step(
            &g,
            MoveIntent {
                strafe: 1.0,
                ..Default::default()
            },
            0.1,
        );
        assert!(p.pos.x > before.x);
    }

    #[test]
    fn diagonal_is_not_faster_and_run_is() {
        // Open grid with no walls in reach.
        let g = AsciiGrid::new(&[
            ".........",
            ".........",
            ".........",
            ".........",
            ".........",
        ]);
        let start = Vec2::new(4.5, 2.5);
        let mut a = Player::new(start, 0.0);
        a.step(
            &g,
            MoveIntent {
                forward: 1.0,
                strafe: 1.0,
                run: false,
            },
            0.1,
        );
        assert!(((a.pos - start).length() - WALK_SPEED * 0.1).abs() < 1e-4);
        let mut b = Player::new(start, 0.0);
        b.step(
            &g,
            MoveIntent {
                forward: 1.0,
                strafe: 0.0,
                run: true,
            },
            0.1,
        );
        assert!(((b.pos - start).length() - RUN_SPEED * 0.1).abs() < 1e-4);
    }

    #[test]
    fn a_scaled_step_is_slower_and_no_step_at_zero() {
        let g = AsciiGrid::new(&[".......", ".......", ".......", "......."]);
        let start = Vec2::new(3.5, 2.5);
        let ahead = MoveIntent {
            forward: 1.0,
            ..Default::default()
        };
        let mut p = Player::new(start, 0.0);
        p.step_scaled(&g, ahead, 0.5, 0.1);
        assert!(((p.pos - start).length() - WALK_SPEED * 0.05).abs() < 1e-4);
        let mut still = Player::new(start, 0.0);
        still.step_scaled(&g, ahead, 0.0, 0.1);
        still.step_scaled(&g, ahead, f32::NAN, 0.1);
        assert_eq!(still.pos, start);
        // The wish is a unit vector along the keys, or nothing.
        assert!((p.wish(ahead) - Vec2::NEG_Y).length() < 1e-5);
        assert_eq!(p.wish(MoveIntent::default()), Vec2::ZERO);
    }

    #[test]
    fn a_step_can_be_quickened_up_to_a_cap() {
        let g = AsciiGrid::new(&[".......", ".......", ".......", "......."]);
        let start = Vec2::new(3.5, 2.5);
        let ahead = MoveIntent {
            forward: 1.0,
            ..Default::default()
        };
        let mut quick = Player::new(start, 0.0);
        quick.step_scaled(&g, ahead, 1.25, 0.1);
        assert!(((quick.pos - start).length() - WALK_SPEED * 0.125).abs() < 1e-4);
        let mut capped = Player::new(start, 0.0);
        capped.step_scaled(&g, ahead, f32::INFINITY, 0.1);
        assert_eq!(capped.pos, start, "a runaway scale is no step");
        capped.step_scaled(&g, ahead, 1e6, 0.1);
        let most = WALK_SPEED * MAX_SPEED_SCALE * 0.1;
        assert!(((capped.pos - start).length() - most).abs() < 1e-4);
    }

    #[test]
    fn the_player_is_paced_against_the_enemies() {
        use crate::combat::EnemyKind;
        let speed = |kind: EnemyKind| kind.base().speed;
        let (skeleton, ghoul) = (speed(EnemyKind::Skeleton), speed(EnemyKind::Ghoul));
        let (brute, lord) = (speed(EnemyKind::Brute), speed(EnemyKind::Lord));
        // A walk barely leaves a skeleton behind and never a boss.
        assert!(WALK_SPEED > skeleton && WALK_SPEED < skeleton * 1.15);
        assert!(WALK_SPEED <= lord);
        // A ghoul runs down a walker and only just falls behind a sprinter.
        assert!(ghoul > WALK_SPEED && ghoul < RUN_SPEED);
        assert!(RUN_SPEED < ghoul * 1.1);
        // A sprint gets clear of everything.
        for enemy in [skeleton, ghoul, brute, lord] {
            assert!(RUN_SPEED > enemy, "{enemy}");
        }
    }

    #[test]
    fn pitch_is_clamped() {
        let mut p = Player::new(Vec2::ZERO, 0.0);
        p.look(0.0, 10.0);
        assert_eq!(p.pitch, MAX_PITCH);
        p.look(-7.0, -20.0);
        assert_eq!(p.pitch, -MAX_PITCH);
        assert!((0.0..std::f32::consts::TAU).contains(&p.yaw));
    }
}
