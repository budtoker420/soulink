//! What blood leaves where it comes down: splats on the floor and the walls,
//! and the pool that spreads under a body. They lie until the player leaves
//! the floor, in a list of their own of a fixed size.

use dungeon::Tile;
use engine::{
    Scene,
    glam::{Mat4, Vec2, Vec3},
};

use super::{Effect, FAR, Landing, Particle, ground, tile};
use crate::{
    actors::ModelSet,
    floor_mesh::WALL_HEIGHT,
    grid::TileGrid,
    models::{Blot, Model, RUNS_FROM},
    rng::Rng,
    rock::Rock,
};

/// The most there are at once, and how many of those places are kept free
/// for what is still to come: past the rest, the oldest go.
pub(super) const MOST: usize = 1000;
const SPARE: usize = 100;
/// Seconds one takes to shrink away as it goes.
const GOES: f32 = 1.5;
/// Seconds a pool takes to spread and what runs down a wall to stop, and the
/// share of its size each starts at.
pub(super) const SPREADS: f32 = 1.5;
const POOL_FROM: f32 = 0.12;
const RUN_FROM: f32 = 0.4;
/// How bright what lies is against what flies: it is drying.
const DRIED: f32 = 0.75;
/// The same of a pool, which is deep.
const DEEP: f32 = 0.5;
/// A splat's size against its drop's own share of it, from the least to the
/// most, so that no two are the same.
const UNEVEN: (f32, f32) = (0.55, 1.6);
/// The most times as long as wide a drop that comes in along a surface
/// leaves its splat, and how far along it must come to taper.
const LONGEST: f32 = 2.2;
const SLANTS: f32 = 1.1;
/// How large a splat on a wall must be to run, in tiles.
const RUNS: f32 = 0.11;
/// The largest splat on rock, which is nowhere flat for long, and how far
/// the rock may stand out through one before it is let be.
const ON_ROCK: f32 = 0.16;
const PROUD: f32 = 0.02;
/// How far off its floor or wall the lowest is, and each layer over the last:
/// those that overlap are each on a layer of their own, or they would flicker.
/// Pools have the lowest few.
const LIFT: f32 = 0.004;
const LAYER: f32 = 1.5e-4;
const LAYERS: u32 = 32;
const POOL_LAYERS: u32 = 8;
/// How far out from its middle a pool hides a drop, against its width.
const SOLID: f32 = 0.33;

/// One mark on the floor or a wall.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Stain {
    pub(super) effect: Effect,
    pub(super) blot: Blot,
    /// Its middle on the flat floor or wall, and the way that faces.
    pub(super) at: Vec3,
    pub(super) out: Vec3,
    /// Which way on it the shape's own up is.
    up: Vec3,
    /// How wide and how tall it is when it is whole; less than nothing wide
    /// is the other way round.
    pub(super) size: Vec2,
    layer: u32,
    /// Linear.
    pub(super) colour: Vec3,
    pub(super) age: f32,
    /// Seconds it has left, once it is on its way out.
    pub(super) going: Option<f32>,
    /// Where it is drawn when it is whole.
    pub(super) seat: Mat4,
}

impl Stain {
    /// How far any of it is from its middle, at most.
    fn reach(&self) -> f32 {
        0.5 * self.size.length()
    }

    fn on_wall(&self) -> bool {
        self.out.y == 0.0
    }

    /// The tile its wall is, if it is on one.
    fn wall(&self) -> Option<(i32, i32)> {
        self.on_wall().then(|| tile(self.at - 0.5 * self.out))
    }

    /// How much of its width and its height there is.
    fn share(&self) -> Vec2 {
        let left = self.going.map_or(1.0, |left| (left / GOES).max(0.0));
        let still = 1.0 - (self.age / SPREADS).min(1.0);
        let spread = |from: f32| from + (1.0 - from) * (1.0 - still * still);
        left * match self.blot {
            Blot::Pool => Vec2::splat(spread(POOL_FROM)),
            Blot::Runs | Blot::Trickle => Vec2::new(1.0, spread(RUN_FROM)),
            _ => Vec2::ONE,
        }
    }

    /// Where it is drawn now. What runs hangs from its head.
    pub(super) fn pose(&self) -> Mat4 {
        let (share, seat) = (self.share(), self.seat);
        let hung = match self.blot {
            Blot::Runs | Blot::Trickle => 0.5 * (1.0 - share.y),
            _ => 0.0,
        };
        Mat4::from_cols(
            seat.x_axis * share.x,
            seat.y_axis * share.y,
            seat.z_axis,
            seat.w_axis + seat.y_axis * hung,
        )
    }

    /// Lays it on what it is on, bent or flat, on top of all that stands out
    /// there. `None` if that is too much.
    fn seated(&self, rock: Option<&Rock>) -> Option<Mat4> {
        let left = self.out.cross(self.up);
        let face = |x: f32, y: f32| {
            let p = self.at + left * (x * self.size.x) + self.up * (y * self.size.y);
            match rock {
                Some(rock) if self.on_wall() => rock.face(p, self.out),
                _ => p,
            }
        };
        let (middle, half) = (face(0.0, 0.0), 0.5);
        let across = face(half, 0.0) - face(-half, 0.0);
        let along = face(0.0, half) - face(0.0, -half);
        let out = across.cross(along).try_normalize()?;
        let out = out * out.dot(self.out).signum();
        let stands = |x: f32, y: f32| {
            let flat = middle + across * x + along * y;
            (face(x, y) - flat).dot(out)
        };
        let proud = [-half, 0.0, half]
            .into_iter()
            .flat_map(|x| [-half, 0.0, half].map(|y| stands(x, y)))
            .fold(0.0, f32::max);
        let at = middle + out * (proud + LIFT + LAYER * self.layer as f32);
        (proud <= PROUD).then(|| {
            Mat4::from_cols(
                across.extend(0.0),
                along.extend(0.0),
                (-out).extend(0.0),
                at.extend(1.0),
            )
        })
    }
}

/// Every mark on the floor the player is on, the oldest first.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Stains {
    pub(super) list: Vec<Stain>,
    /// How the walls are bent, once the floor's mesh is built.
    rock: Option<Rock>,
}

impl Default for Stains {
    fn default() -> Self {
        Self {
            // All the memory it will ever have.
            list: Vec::with_capacity(MOST),
            rock: None,
        }
    }
}

/// Where the way from `from` to `to` meets the face of a wall, and the way
/// that looks. Not a door, shut or open: its leaf is no wall.
pub(super) fn wall_met(grid: &impl TileGrid, from: Vec3, to: Vec3) -> Option<(Vec3, Vec3)> {
    let ((x, z), (tx, tz)) = (tile(from), tile(to));
    if grid.tile(x, z) == Tile::Door || grid.tile(x, z).is_shut_door() {
        return None;
    }
    let stone = |x, z| grid.blocks(x, z) && !grid.tile(x, z).is_shut_door();
    if tx != x && stone(tx, z) {
        let wall = x.max(tx) as f32;
        let at = from.lerp(to, (wall - from.x) / (to.x - from.x));
        Some((at.with_x(wall), Vec3::X * (x - tx) as f32))
    } else if tz != z && stone(x, tz) {
        let wall = z.max(tz) as f32;
        let at = from.lerp(to, (wall - from.z) / (to.z - from.z));
        Some((at.with_z(wall), Vec3::Z * (z - tz) as f32))
    } else {
        None
    }
}

impl Stains {
    /// The player is on another floor.
    pub(super) fn clear(&mut self) {
        self.list.clear();
        self.rock = None;
    }

    /// The walls are bent as `rock` has it from here on.
    pub(super) fn bend(&mut self, rock: Option<Rock>) {
        self.rock = rock;
        let rock = self.rock.as_ref();
        self.list.retain_mut(|s| match s.seated(rock) {
            Some(seat) => {
                s.seat = seat;
                true
            }
            None => false,
        });
    }

    /// One tick: pools spread, the oldest go, and what was on a wall that is
    /// one no longer goes with it.
    pub(super) fn tick(&mut self, grid: &impl TileGrid, dt: f32) {
        self.list.retain_mut(|s| {
            s.age += dt;
            if let Some(left) = &mut s.going {
                *left -= dt;
            }
            s.going.is_none_or(|left| left > 0.0) && s.wall().is_none_or(|(x, z)| grid.blocks(x, z))
        });
    }

    /// The drop `p` comes down at `at` on what looks along `out`. False if it
    /// leaves nothing there.
    pub(super) fn splat(
        &mut self,
        grid: &impl TileGrid,
        rng: &mut Rng,
        p: &Particle,
        (at, out): (Vec3, Vec3),
    ) -> bool {
        let Landing::Stains { wide } = p.effect.def().landing else {
            return false;
        };
        let wall = out.y == 0.0;
        let rock = self.rock.as_ref().filter(|_| wall);
        if rock.is_some_and(|rock| rock.hung(at)) {
            return false;
        }
        let bent = rock.is_some_and(|rock| rock.face(at, out).distance(at) > 1e-3);
        let most = if bent { ON_ROCK } else { f32::MAX };
        let across = (p.size * wide * rng.range(UNEVEN.0, UNEVEN.1)).min(most);
        // How far it came along the surface for each tile into it.
        let into = -p.vel.dot(out);
        let along = p.vel + out * into;
        let slant = along.length() / into.max(0.2);
        let long = (1.0 + 0.5 * slant).min(LONGEST);
        let turned = || {
            let (side, over) = out.any_orthonormal_pair();
            let (s, c) = p.roll.sin_cos();
            side * c + over * s
        };
        let (blot, up, tall) = if wall && !bent && across > RUNS {
            let blot = *rng.pick(&[Blot::Runs, Blot::Trickle]);
            (blot, Vec3::Y, across * rng.range(1.3, 2.4))
        } else if slant > SLANTS {
            (Blot::Tail, along.normalize(), across * long)
        } else {
            let blot = *rng.pick(&[Blot::Splash, Blot::Burst, Blot::Spatter]);
            (blot, turned(), across)
        };
        let mut stain = Stain {
            effect: p.effect,
            blot,
            at,
            out,
            up,
            size: Vec2::new(if rng.chance(0.5) { across } else { -across }, tall),
            layer: 0,
            colour: p.colour * DRIED,
            age: 0.0,
            going: None,
            seat: Mat4::IDENTITY,
        };
        if wall {
            // It met the wall with its head, and is all on the one face.
            if matches!(blot, Blot::Runs | Blot::Trickle) {
                stain.at.y -= RUNS_FROM * tall;
            }
            let left = out.cross(up);
            let half = 0.5 * (left.abs() * across + up.abs() * tall);
            let least = Vec3::new(at.x.floor(), 0.0, at.z.floor()) + half;
            let most = Vec3::new(at.x.floor() + 1.0, WALL_HEIGHT, at.z.floor() + 1.0) - half;
            let within = stain.at.max(least).min(most);
            // Where the wall is, it is.
            stain.at = within * (Vec3::ONE - out.abs()) + at * out.abs();
        }
        self.lay(grid, stain)
    }

    /// A pool of `effect`'s `across` tiles wide begins to spread at `at`.
    pub(super) fn pool(
        &mut self,
        grid: &impl TileGrid,
        rng: &mut Rng,
        (effect, colour): (Effect, Vec3),
        at: Vec2,
        across: f32,
    ) {
        let (s, c) = rng.range(0.0, std::f32::consts::TAU).sin_cos();
        self.lay(
            grid,
            Stain {
                effect,
                blot: Blot::Pool,
                at: Vec3::new(at.x, 0.0, at.y),
                out: Vec3::Y,
                up: Vec3::new(s, 0.0, c),
                size: Vec2::new(across, across * rng.range(0.75, 0.95)),
                layer: 0,
                colour: colour * DEEP,
                age: 0.0,
                going: None,
                seat: Mat4::IDENTITY,
            },
        );
    }

    /// Finds `stain` a layer clear of all it overlaps and lays it there.
    /// False if there is no laying it.
    fn lay(&mut self, grid: &impl TileGrid, mut stain: Stain) -> bool {
        // The stairs go down: nothing lies over the well.
        if stain.out == Vec3::Y {
            let clear = off_stairs(grid, stain.at);
            stain.size *= (clear / stain.reach()).min(1.0);
            if stain.size.min_element().abs() < 0.01 {
                return false;
            }
        }
        let pool = stain.blot == Blot::Pool;
        let layers = if pool {
            0..POOL_LAYERS
        } else {
            POOL_LAYERS..LAYERS
        };
        let mut taken = 0u32;
        for s in &self.list {
            let off = s.at.distance(stain.at);
            if off < s.reach() + stain.reach() {
                taken |= 1 << s.layer;
            }
            // A drop in a pool is only more of the pool.
            let (solid, small) = (SOLID * s.size.y * s.share().y, 0.5 * stain.size.y);
            if !pool && s.blot == Blot::Pool && s.effect == stain.effect && off + small < solid {
                return true;
            }
        }
        // Where every layer is, there is blood enough.
        let Some(layer) = layers.into_iter().find(|l| taken >> l & 1 == 0) else {
            return true;
        };
        stain.layer = layer;
        let Some(seat) = stain.seated(self.rock.as_ref()) else {
            return false;
        };
        stain.seat = seat;
        if self.list.len() == MOST {
            return true;
        }
        self.list.push(stain);
        if self.list.len() > MOST - SPARE
            && let Some(oldest) = self.list.iter_mut().find(|s| s.going.is_none())
        {
            oldest.going = Some(GOES);
        }
        true
    }

    /// Adds every one near `eye` and not wholly behind it, looking along
    /// `forward`, to `scene`.
    pub(super) fn draw(&self, scene: &mut Scene, models: &ModelSet, eye: Vec3, forward: Vec2) {
        for s in &self.list {
            let to_eye = eye - s.at;
            if to_eye.length() <= FAR && ground(to_eye).dot(forward) < s.reach() {
                scene.draw(models.id(Model::Stain(s.blot)), s.pose(), s.colour);
            }
        }
    }
}

/// How far a point of the floor is from the nearest stairs, if they are as
/// near as the next tile.
fn off_stairs(grid: &impl TileGrid, p: Vec3) -> f32 {
    let (x, z) = tile(p);
    let mut clear = f32::MAX;
    for (tx, tz) in (-1..=1).flat_map(|dz| (-1..=1).map(move |dx| (x + dx, z + dz))) {
        if grid.tile(tx, tz) == Tile::StairsDown {
            let lo = Vec2::new(tx as f32, tz as f32);
            let near = ground(p).clamp(lo, lo + 1.0);
            clear = clear.min(near.distance(ground(p)));
        }
    }
    clear
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{grid::AsciiGrid, strata};

    const DT: f32 = 1.0 / 60.0;

    /// A room with stairs in it, a door shut and one open, and the wall
    /// behind it with a secret door in it if `secret`.
    fn room(secret: bool) -> AsciiGrid {
        AsciiGrid::new(&[
            "#########",
            "#.......#",
            "#.......G",
            "#...>...+",
            if secret { "S.......#" } else { "........#" },
            "#.......#",
            "#########",
        ])
    }

    fn rock(grid: &AsciiGrid, depth: u32) -> Rock {
        Rock::new(grid, &[((3, 1), (0, -1))], |_, _| {
            strata::finish(depth, None)
        })
    }

    /// A drop of blood `size` across going `vel`.
    fn drop(size: f32, vel: Vec3) -> Particle {
        Particle {
            effect: Effect::Blood,
            pos: Vec3::ONE,
            prev: Vec3::ONE,
            vel,
            colour: Vec3::X,
            size,
            roll: 1.0,
            age: 0.0,
            life: 1.0,
            lying: false,
            seen: true,
            look_in: 1,
        }
    }

    fn dice() -> Rng {
        Rng::new(7)
    }

    /// Everywhere the corners of `s` are drawn.
    fn corners(s: &Stain) -> [Vec3; 4] {
        [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)]
            .map(|(x, y)| s.pose().transform_point3(Vec3::new(x, y, 0.0)))
    }

    #[test]
    fn a_drop_marks_the_wall_it_meets_wholly_on_its_face() {
        let grid = room(true);
        let (mut stains, mut rng) = (Stains::default(), dice());
        for i in 0..300 {
            let k = i as f32 / 300.0;
            // At the north wall, near its corners, its head and its foot.
            let from = Vec3::new(1.01 + 6.98 * k, 0.02 + 1.4 * (k * 37.0).fract(), 1.02);
            let vel = Vec3::new(2.0 - 4.0 * (k * 11.0).fract(), 1.0 - 3.0 * k, -2.0);
            let met = wall_met(&grid, from, from + vel * DT).expect("a wall is there");
            assert_eq!((met.0.z, met.1), (1.0, Vec3::Z));
            assert!(stains.splat(&grid, &mut rng, &drop(0.02, vel), met));
        }
        assert!(stains.list.len() > 100);
        for s in &stains.list {
            // Its face is out into the room, a hair off the wall.
            let face = s.pose().transform_vector3(Vec3::NEG_Z).normalize();
            assert!(face.distance(Vec3::Z) < 1e-3);
            for c in corners(s) {
                assert!((LIFT - 1e-5..0.01).contains(&(c.z - 1.0)), "{c}");
                assert!((-1e-3..=WALL_HEIGHT + 1e-3).contains(&c.y), "{c}");
                let along = c.x - s.at.x.floor();
                assert!((-1e-3..=1.001).contains(&along), "{c}");
            }
        }
        // The big ones run, straight down.
        let running: Vec<_> = stains
            .list
            .iter()
            .filter(|s| matches!(s.blot, Blot::Runs | Blot::Trickle))
            .collect();
        assert!(!running.is_empty() && running.iter().all(|s| s.up == Vec3::Y));
        assert!(running.iter().all(|s| s.size.x.abs() > RUNS));
    }

    #[test]
    fn a_door_is_no_wall_shut_or_open() {
        let grid = room(true);
        let met = |from: Vec3, to: Vec3| wall_met(&grid, from, to);
        let y = Vec3::Y * 0.5;
        let (gate, open) = (Vec3::new(7.99, 0.5, 2.5), Vec3::new(8.5, 0.5, 3.01));
        assert_eq!(met(gate, gate + Vec3::X * 0.02), None);
        assert_eq!(met(open, open - Vec3::Z * 0.02), None);
        // A secret one gives nothing away.
        let secret = Vec3::new(1.01, 0.0, 4.5) + y;
        assert!(met(secret, secret - Vec3::X * 0.02).is_some());
    }

    #[test]
    fn what_was_on_a_secret_door_goes_as_it_opens() {
        let (grid, open) = (room(true), room(false));
        let (mut stains, mut rng) = (Stains::default(), dice());
        let vel = Vec3::new(-2.0, 0.0, 0.0);
        for z in [2.5, 4.5] {
            let met = (Vec3::new(1.0, 0.5, z), Vec3::X);
            assert!(stains.splat(&grid, &mut rng, &drop(0.01, vel), met));
        }
        stains.tick(&grid, DT);
        assert_eq!(stains.list.len(), 2);
        stains.tick(&open, DT);
        assert_eq!(stains.list.len(), 1);
        assert_eq!(stains.list[0].at.z, 2.5);
    }

    #[test]
    fn on_rock_they_lie_on_what_is_drawn_and_off_what_is_fixed_to_it() {
        let grid = room(true);
        let rock = rock(&grid, 11);
        let (mut stains, mut rng) = (Stains::default(), dice());
        stains.bend(Some(rock.clone()));
        let (mut laid, mut bent) = (0, 0);
        for i in 0..400 {
            let k = i as f32 / 400.0;
            let at = Vec3::new(1.05 + 6.9 * k, 0.1 + 1.2 * (k * 41.0).fract(), 1.0);
            let vel = Vec3::new(0.5, -0.5, -2.0);
            let left = stains.splat(&grid, &mut rng, &drop(0.02, vel), (at, Vec3::Z));
            assert!(!(left && rock.hung(at)), "over the torch at {at}");
            laid += usize::from(left);
        }
        assert!(laid > 200, "{laid}");
        for s in &stains.list {
            // All over it, the rock behind it is behind it.
            let (left, pose) = (s.out.cross(s.up), s.pose());
            let out = pose.transform_vector3(Vec3::NEG_Z).normalize();
            for (x, y) in (0..25).map(|i| ((i % 5) as f32, (i / 5) as f32)) {
                let (x, y) = (0.25 * x - 0.5, 0.25 * y - 0.5);
                let flat = s.at + left * (x * s.size.x) + s.up * (y * s.size.y);
                let at = pose.transform_point3(Vec3::new(x, y, 0.0));
                let off = (at - rock.face(flat, s.out)).dot(out);
                bent += usize::from(at.z > 1.03);
                assert!((0.0..0.05).contains(&off), "{off} at {at}");
            }
        }
        assert!(bent > 100, "{bent}");
        // The same marks on dressed stone lie flat on it.
        stains.bend(Some(super::tests::rock(&grid, 1)));
        for s in &stains.list {
            assert!(corners(s).iter().all(|c| c.z < 1.01));
        }
    }

    #[test]
    fn those_that_overlap_are_each_on_a_layer_of_their_own() {
        let grid = room(true);
        let (mut stains, mut rng) = (Stains::default(), dice());
        for i in 0..200 {
            let k = i as f32 / 200.0;
            let at = Vec3::new(2.0 + (k * 13.0).fract(), 0.0, 2.0 + (k * 7.0).fract());
            stains.splat(&grid, &mut rng, &drop(0.02, Vec3::NEG_Y), (at, Vec3::Y));
            if i % 60 == 0 {
                stains.pool(&grid, &mut rng, (Effect::Blood, Vec3::X), ground(at), 0.6);
            }
        }
        assert!(stains.list.len() > 60);
        for (i, a) in stains.list.iter().enumerate() {
            for b in &stains.list[..i] {
                if a.at.distance(b.at) < a.reach() + b.reach() {
                    assert_ne!(a.layer, b.layer);
                }
            }
            // A pool is under what lies in it.
            assert_eq!(a.layer < POOL_LAYERS, a.blot == Blot::Pool);
            assert!(a.pose().w_axis.y < 0.01);
        }
    }

    #[test]
    fn a_pool_spreads_and_keeps_and_is_never_over_the_stairs() {
        let grid = room(true);
        let (mut stains, mut rng) = (Stains::default(), dice());
        let hue = (Effect::Blood, Vec3::X);
        stains.pool(&grid, &mut rng, hue, Vec2::new(2.5, 2.5), 0.8);
        let wide = |s: &Stains| s.list[0].pose().x_axis.length();
        let mut last = wide(&stains);
        assert!(last < 0.2);
        for _ in 0..(SPREADS / DT) as u32 {
            stains.tick(&grid, DT);
            assert!(wide(&stains) >= last && wide(&stains) - last < 0.03);
            last = wide(&stains);
        }
        assert!(last > 0.79);
        // It is still there when they come back this way.
        for _ in 0..60 * 60 {
            stains.tick(&grid, 1.0);
        }
        assert!((wide(&stains) - 0.8).abs() < 1e-4);
        // A drop in it is only more of it.
        let at = Vec3::new(2.55, 0.0, 2.5);
        assert!(stains.splat(&grid, &mut rng, &drop(0.02, Vec3::NEG_Y), (at, Vec3::Y)));
        assert_eq!(stains.list.len(), 1);
        // Beside the stairs one is smaller, and on them there is none.
        stains.pool(&grid, &mut rng, hue, Vec2::new(4.5, 2.8), 0.8);
        assert_eq!(stains.list.len(), 2);
        assert!(stains.list[1].reach() <= 0.2 + 1e-4);
        stains.pool(&grid, &mut rng, hue, Vec2::new(4.5, 3.5), 0.8);
        assert_eq!(stains.list.len(), 2);
    }

    #[test]
    fn there_is_always_room_for_more_and_the_oldest_shrink_away_for_it() {
        let grid = room(true);
        let (mut stains, mut rng) = (Stains::default(), dice());
        for i in 0..6 * MOST {
            let k = i as f32 / 997.0;
            let at = Vec3::new(1.2 + 2.6 * k.fract(), 0.0, 1.2 + 4.6 * (k * 31.0).fract());
            stains.splat(&grid, &mut rng, &drop(0.01, Vec3::NEG_Y), (at, Vec3::Y));
            let before = stains.list.clone();
            stains.tick(&grid, DT);
            assert!(stains.list.len() <= MOST);
            // None goes but one that had shrunk to next to nothing.
            let gone = before.len() - stains.list.len();
            assert!(before[..gone].iter().all(|s| s.share().x < 0.05), "{i}");
        }
        assert!(stains.list.len() > MOST - 2 * SPARE);
        assert_eq!(stains.list.capacity(), MOST);
    }

    #[test]
    fn what_lies_is_darker_than_what_flies_and_seen_from_far_and_near() {
        let grid = room(true);
        let (mut stains, mut rng) = (Stains::default(), dice());
        let at = Vec3::new(2.5, 0.0, 2.5);
        stains.splat(&grid, &mut rng, &drop(0.02, Vec3::NEG_Y), (at, Vec3::Y));
        assert!(stains.list[0].colour.x < 1.0);
        let drawn = |eye: Vec3, forward: Vec2| {
            let mut scene = Scene::new();
            stains.draw(&mut scene, &ModelSet::empty(), eye, forward);
            scene.len()
        };
        // Underfoot too, but not behind.
        assert_eq!(drawn(at + Vec3::Y * 0.8, Vec2::Y), 1);
        assert_eq!(drawn(at + Vec3::new(0.0, 0.8, 1.0), Vec2::NEG_Y), 1);
        assert_eq!(drawn(at + Vec3::new(0.0, 0.8, 1.0), Vec2::Y), 0);
        assert_eq!(drawn(at + Vec3::X * (FAR + 1.0), Vec2::NEG_X), 0);
    }
}
