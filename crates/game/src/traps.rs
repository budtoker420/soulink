//! Traps: the plate that springs one, the darts it looses, and how they are
//! drawn. (Where a floor has them is the generator's: see
//! [`dungeon::DartTrap`]. What is there is settled here: see [`lay`]. What
//! the other kinds do is in [`hazards`].)
//!
//! A plate springs when the middle of a body comes over its slab, whoever's
//! body it is: the player's, an ally's or a living enemy's. It clicks and
//! sinks, a moment later the trap goes off, and the plate rises again,
//! armed, once it has been clear for a while. All of that is the same
//! whatever its kind ([`TrapKind`]). A dart trap's slit looses its darts one
//! after another over the slab. A dart is a shot like any other ([`Shot`])
//! and nobody's ([`Side::Trap`]): it strikes whoever is first in its way.
//!
//! Enemies know the plates for what they are. An armed one is so much
//! further to walk ([`WARY`]) that they go round it where there is a way
//! round, and over it where the way round is long or there is none.
//!
//! The traps are the fight's ([`Combat::traps`]), so they stay with their
//! floor when it is put aside.

use dungeon::{DartTrap, Floor};
use engine::{
    Scene,
    glam::{Mat4, Vec2, Vec3},
};

use crate::{
    actors::{self, ModelSet},
    allies::Harm,
    combat::{
        Arms, Blow, Combat, Enemy, EnemyKind, Event, HURT_TIME, Outcome, SHOT_RADIUS, Shot,
        ShotKind, Side, Slayer, clear_walk, enemy_stats, line_of_sight, strike, tile_centre,
        tile_of,
    },
    explored::SIGHT_RADIUS,
    grid::TileGrid,
    models::{self, Model},
    player,
    rng::Rng,
    strata::Stratum,
    trap_fire,
    weapons::WeaponKind,
    world::{FOG_END, World},
};

mod hazards;

#[cfg(test)]
pub(crate) use hazards::GAS_FUSE;
use hazards::charged;
pub use hazards::{Cloud, TrapKind};

/// Half of how wide and how deep a plate's slab is, in tiles. One against a
/// corridor's wall leaves the middle of a body as wide as the player's a
/// lane of 0.16 along the other.
pub const PLATE_HALF: f32 = 0.28;
/// Seconds from the click to the first dart, to the fire or to the gas.
pub const LOOSE_AFTER: f32 = 0.35;
/// How many darts a trap looses, and the seconds from one to the next.
pub const DARTS: u32 = 3;
pub const DART_SPACING: f32 = 0.12;
/// Seconds a plate must have been clear before it is up and armed again.
pub const REARM: f32 = 4.0;
/// How many steps further an armed plate's tile is than it looks, to an
/// enemy or an ally choosing its way.
pub const WARY: u16 = 6;

/// How fast a dart flies, in tiles a second: as fast as an enemy's arrow.
pub const DART_SPEED: f32 = 11.0;
/// How far one flies: past the end of any room, and not the whole length of
/// a long passage.
pub const DART_RANGE: f32 = 20.0;
/// What a dart does, against an arrow from a plain skeleton's bow on the
/// same floor.
pub const DART_SHARE: f32 = 2.0 / 3.0;
/// How far a dart shoves an enemy, and how hard it lands on its footing:
/// the third to strike a skeleton has it reeling.
const DART_KNOCKBACK: f32 = 0.1;
const DART_IMPACT: f32 = 8.0;
/// How far out of the wall a dart is when it is first there, in tiles.
const MUZZLE: f32 = 0.05;

/// The least of a plate's tile a line must cut to count as crossing it.
const BRUSH: f32 = 0.02;
/// How far off the corners of a plate's tile one going round it keeps.
const BERTH: f32 = 0.1;

/// A dart's damage on the floor at `depth`.
pub fn dart_damage(depth: u32) -> f32 {
    let bow = Arms::of(WeaponKind::Bow);
    DART_SHARE
        * bow
            .apply(enemy_stats(EnemyKind::Skeleton, false, depth))
            .damage
}

/// What a trap's plate is doing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Plate {
    /// Fresh with the floor, and nobody has looked at who stands on it yet:
    /// one with a body on it already lies pressed, and looses nothing.
    Fresh,
    /// Up, and waiting for a step.
    Armed,
    /// Pressed `t` seconds ago, having gone off `loosed` times since (once
    /// for each dart), and `clear` seconds since there was anybody on it.
    Sprung { t: f32, loosed: u32, clear: f32 },
}

/// One of a floor's traps.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Trap {
    pub at: DartTrap,
    pub kind: TrapKind,
    pub plate: Plate,
    /// What a dart does on its floor, by which every kind is measured.
    pub damage: f32,
    /// Whether the player knows of it, and so has it on the map: they have
    /// sprung it, or seen it sprung.
    pub known: bool,
}

/// A step in tiles, as a vector.
fn way((x, y): (i32, i32)) -> Vec2 {
    Vec2::new(x as f32, y as f32)
}

fn signed((x, y): (u32, u32)) -> (i32, i32) {
    (x as i32, y as i32)
}

/// The middle of the slab of `trap`: of its tile, or up against the wall it
/// lies by.
fn slab(trap: &DartTrap) -> Vec2 {
    tile_centre(signed(trap.plate)) + way(trap.against) * (0.5 - PLATE_HALF)
}

/// The middle of the slit of `trap`, on the face of the wall, in line with
/// the middle of the slab.
pub fn mouth(trap: &DartTrap) -> Vec2 {
    let (dir, wall) = (way(trap.dir), tile_centre(signed(trap.slit)));
    let to = slab(trap) - wall;
    wall + dir * 0.5 + (to - dir * to.dot(dir))
}

/// Every trap of `floor`, freshly laid, each of the kind the run's `seed`
/// makes it.
pub(crate) fn lay(floor: &Floor, seed: u64) -> Vec<Trap> {
    let depth = floor.depth.max(1);
    let trap = |&at| Trap::new(at, TrapKind::pick(&at, depth, seed), depth);
    floor.traps.iter().map(trap).collect()
}

impl Trap {
    /// `at` as it is on the floor at `depth`, freshly laid.
    pub fn new(at: DartTrap, kind: TrapKind, depth: u32) -> Self {
        Self {
            at,
            kind,
            plate: Plate::Fresh,
            damage: dart_damage(depth),
            known: false,
        }
    }

    /// The tile its plate is on.
    pub fn tile(&self) -> (i32, i32) {
        signed(self.at.plate)
    }

    /// The middle of its plate's slab.
    pub fn slab(&self) -> Vec2 {
        slab(&self.at)
    }

    /// Whether a body with its middle at `p` is on the slab.
    pub fn under(&self, p: Vec2) -> bool {
        (p - self.slab()).abs().max_element() <= PLATE_HALF
    }

    /// The way its darts or its fire fly.
    pub fn dir(&self) -> Vec2 {
        way(self.at.dir)
    }

    /// The middle of its slit: see [`mouth`].
    pub fn mouth(&self) -> Vec2 {
        mouth(&self.at)
    }

    /// Whether a step on its plate would spring it.
    pub fn is_armed(&self) -> bool {
        !matches!(self.plate, Plate::Sprung { .. })
    }

    /// Presses the plate.
    pub fn spring(&mut self) {
        self.plate = Plate::Sprung {
            t: 0.0,
            loosed: 0,
            clear: 0.0,
        };
    }

    /// Up and armed again, or for the first time.
    pub fn reset(&mut self) {
        self.plate = Plate::Fresh;
    }

    /// How far down its plate is drawn, from 0 (up) to 1: it drops at once
    /// and grinds back up in the last moment before it is armed.
    pub fn sunk(&self) -> f32 {
        const DROP: f32 = 0.06;
        const RISE: f32 = 0.3;
        match self.plate {
            Plate::Fresh | Plate::Armed => 0.0,
            Plate::Sprung { t, clear, .. } => {
                (t / DROP).min((REARM - clear) / RISE).clamp(0.0, 1.0)
            }
        }
    }

    /// A dart of its as it leaves the slit.
    fn dart(&self) -> Shot {
        let dir = self.dir();
        let pos = self.mouth() + dir * MUZZLE;
        Shot {
            kind: ShotKind::Dart,
            side: Side::Trap,
            passed: false,
            pos,
            prev_pos: pos,
            dir,
            speed: DART_SPEED,
            damage: self.damage,
            knockback: DART_KNOCKBACK,
            impact: DART_IMPACT,
            splash: 0.0,
            left: DART_RANGE,
            pierce: 0,
            practised: false,
            skill: None,
            unbidden: false,
            homeward: false,
            by: Some(Slayer::DartTrap),
        }
    }
}

/// Whether anything round, of `radius`, set down at `p` would be on the tile
/// of any of `floor`'s plates: nothing may be put there.
pub fn on_a_plate(floor: &Floor, p: Vec2, radius: f32) -> bool {
    floor.traps.iter().any(|trap| {
        let low = way(signed(trap.plate));
        p.distance_squared(p.clamp(low, low + Vec2::ONE)) <= radius * radius
    })
}

/// The tiles of the plates in `traps` that would spring at a step.
pub(crate) fn armed_tiles(traps: &[Trap]) -> Vec<(i32, i32)> {
    traps
        .iter()
        .filter(|t| t.is_armed())
        .map(Trap::tile)
        .collect()
}

/// Whether the straight way from `a` to `b` goes over any of the tiles
/// `plates`.
pub(crate) fn crosses(plates: &[(i32, i32)], a: Vec2, b: Vec2) -> bool {
    let along = b - a;
    plates.iter().any(|&tile| {
        let low = way(tile) + BRUSH;
        let high = way(tile) + (1.0 - BRUSH);
        // What share of the way is between the tile's two sides, and then
        // between the other two.
        let (mut first, mut last) = (0.0f32, 1.0f32);
        for (from, step, low, high) in
            [(a.x, along.x, low.x, high.x), (a.y, along.y, low.y, high.y)]
        {
            if step.abs() < 1e-6 {
                if from < low || from > high {
                    return false;
                }
                continue;
            }
            let (s, t) = ((low - from) / step, (high - from) / step);
            first = first.max(s.min(t));
            last = last.min(s.max(t));
        }
        first <= last
    })
}

/// The way one of `radius` at `from` sets off for `to` so as to go round
/// the first of the tiles `plates` that lies between: to the corner of it
/// that is on the shortest way. `None` if none lies between, or there is no
/// room to get round.
pub(crate) fn way_round(
    grid: &impl TileGrid,
    plates: &[(i32, i32)],
    from: Vec2,
    to: Vec2,
    radius: f32,
) -> Option<Vec2> {
    let far = |&tile: &(i32, i32)| tile_centre(tile).distance_squared(from);
    let tile = plates
        .iter()
        .copied()
        .filter(|&tile| crosses(&[tile], from, to))
        .min_by(|a, b| far(a).total_cmp(&far(b)))?;
    // Its corners, each beside the next.
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
        .map(|(x, y)| tile_centre(tile) + Vec2::new(x, y) * (0.5 + BERTH));
    // How far it still is from each: straight on if the tile is not in the
    // way from there, and by the next corner if it is. Measured the whole
    // way, so that one at a corner is never sent back to the one it has
    // come by.
    let mut left = corners.map(|corner| {
        let past = !crosses(&[tile], corner, to);
        if past {
            corner.distance(to)
        } else {
            f32::INFINITY
        }
    });
    let side = 1.0 + 2.0 * BERTH;
    for _ in 0..2 {
        for i in 0..4 {
            for next in [(i + 1) % 4, (i + 3) % 4] {
                if side + left[next] < left[i]
                    && clear_walk(grid, corners[i], corners[next], radius)
                {
                    left[i] = side + left[next];
                }
            }
        }
    }
    let mut best: Option<(f32, Vec2)> = None;
    for (corner, left) in corners.into_iter().zip(left) {
        let off = corner - from;
        if !left.is_finite()
            || off.length() < 0.5 * BERTH
            || crosses(plates, from, corner)
            || !clear_walk(grid, from, corner, radius)
        {
            continue;
        }
        let far = off.length() + left;
        if best.is_none_or(|(least, _)| far < least) {
            best = Some((far, off));
        }
    }
    best.map(|(_, off)| off)
}

/// Where one of `radius` at `from`, about to walk to `next` (the middle of
/// the tile beside it), makes for instead if that takes it past an armed
/// plate that leaves a lane it fits: into the lane before it comes to the
/// slab, and along it. For whoever goes at the player's heels, who have
/// just seen them do it.
pub(crate) fn down_the_lane(traps: &[Trap], from: Vec2, next: Vec2, radius: f32) -> Vec2 {
    /// How far short of the slab it is to be in the lane.
    const SHORT: f32 = PLATE_HALF + 0.06;
    let (here, there) = (tile_of(from), tile_of(next));
    let Some(trap) = traps
        .iter()
        .filter(|t| t.is_armed() && t.at.against != (0, 0))
        .find(|t| t.tile() == here || t.tile() == there)
    else {
        return next;
    };
    let out = -way(trap.at.against);
    // The slab's edge and the furthest out such a body can keep, both from
    // the middle of the passage.
    let (edge, room) = (2.0 * PLATE_HALF - 0.5, 0.5 - radius);
    if room <= edge {
        return next;
    }
    let lane = 0.5 * (edge + room);
    let middle = tile_centre(trap.tile());
    let on = out.perp() * (next - from).dot(out.perp()).signum();
    let at = from - middle;
    let in_lane = at.dot(out) >= lane - 0.02;
    let along = if !in_lane && at.dot(on) < -SHORT {
        -SHORT
    } else {
        0.7
    };
    middle + out * lane + on * along
}

impl Combat {
    /// The tiles of this floor's armed plates.
    pub(crate) fn wary_of(&self) -> Vec<(i32, i32)> {
        armed_tiles(&self.traps)
    }

    /// Whether any plate, armed or not, has a body with its middle at `p`
    /// on it.
    pub(crate) fn on_a_slab(&self, p: Vec2) -> bool {
        self.traps.iter().any(|t| t.under(p))
    }

    /// Springs each armed plate somebody has stepped on, sets off those
    /// already sprung, and arms again each that has been clear for long
    /// enough. Where the armed ones are is part of how everyone finds their
    /// way, so that is worked out afresh whenever it changes. And the gas
    /// that hangs about runs its course.
    pub(crate) fn tick_traps(
        &mut self,
        grid: &impl TileGrid,
        player_pos: Vec2,
        player_forward: Vec2,
        dt: f32,
        events: &mut Vec<Event>,
    ) {
        let player = (player_pos, player_forward);
        self.tick_gas(grid, player, dt, events);
        if self.traps.is_empty() {
            return;
        }
        let standing = self.crew.standing();
        // A race too light for a plate passes over it.
        let light = self.fighter.race.def().light_tread;
        let mut changed = false;
        let mut going_off = Vec::new();
        for trap in &mut self.traps {
            let (after, times, spacing) = trap.kind.volley();
            let stepped = !light && trap.under(player_pos);
            let on = stepped
                || standing.iter().any(|a| trap.under(a.pos))
                || self
                    .enemies
                    .iter()
                    .any(|e| e.is_alive() && trap.under(e.pos));
            let was = trap.is_armed();
            match trap.plate {
                Plate::Fresh => {
                    trap.plate = if on {
                        // Under it since before anybody came, and all that
                        // comes of it long over.
                        Plate::Sprung {
                            t: f32::INFINITY,
                            loosed: times,
                            clear: 0.0,
                        }
                    } else {
                        Plate::Armed
                    };
                }
                Plate::Armed if on => {
                    let slab = trap.slab();
                    trap.known |= stepped
                        || player_pos.distance(slab) <= SIGHT_RADIUS
                            && line_of_sight(grid, player_pos, slab);
                    trap.spring();
                    if trap.kind == TrapKind::Spikes && charged(&self.enemies, trap) {
                        trap.hurry();
                    }
                    events.push(Event::PlateSprung { pos: slab });
                }
                Plate::Armed => {}
                Plate::Sprung {
                    t,
                    mut loosed,
                    clear,
                } => {
                    let t = t + dt;
                    let due = |n: u32| after + spacing * n as f32 - 1e-4;
                    while loosed < times && t >= due(loosed) {
                        loosed += 1;
                        going_off.push((*trap, loosed));
                    }
                    let clear = if on { 0.0 } else { clear + dt };
                    trap.plate = if loosed == times && clear >= REARM - 1e-4 {
                        events.push(Event::PlateReset { pos: trap.slab() });
                        Plate::Armed
                    } else {
                        Plate::Sprung { t, loosed, clear }
                    };
                }
            }
            changed |= was != trap.is_armed();
        }
        if changed {
            self.ground_changed();
        }
        for (trap, nth) in going_off {
            self.go_off(grid, &trap, nth, player, events);
        }
    }

    /// What `dart` meets as it comes to where it now is, whoever is nearest
    /// to it: the player, who may dodge it, block it or parry it as any
    /// shot; an ally; or a living enemy, whose death by it is the player's
    /// kill. Whether it is spent.
    pub(crate) fn dart_meets(
        &mut self,
        grid: &impl TileGrid,
        dart: &mut Shot,
        (player_pos, player_forward): (Vec2, Vec2),
        events: &mut Vec<Event>,
    ) -> bool {
        enum Met {
            Player,
            Ally(u32),
            Enemy(usize),
        }
        let gap = |at: Vec2, radius: f32| at.distance(dart.pos) - radius;
        let player = (!dart.passed && !self.fighter.is_dead())
            .then(|| (gap(player_pos, player::RADIUS), Met::Player));
        let allies = self.crew.standing().into_iter();
        let enemies = self.enemies.iter().enumerate();
        let met = player
            .into_iter()
            .chain(allies.map(|a| (gap(a.pos, a.radius), Met::Ally(a.id))))
            .chain(
                enemies
                    .filter(|(_, e)| e.is_alive())
                    .map(|(i, e)| (gap(e.pos, e.stats.radius), Met::Enemy(i))),
            )
            .filter(|&(gap, _)| gap <= SHOT_RADIUS)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let (kind, pos) = (dart.kind, dart.pos);
        match met {
            None => return false,
            Some((_, Met::Player)) => {
                let outcome = self.fighter.receive_shot(dart, player_forward, events);
                self.fighter.blame(dart.by);
                if outcome == Outcome::Dodged {
                    dart.passed = true;
                    return false;
                }
                if self.fighter.returns(outcome, dart, events) {
                    return false;
                }
                events.push(Event::ShotSpent { kind, pos });
            }
            Some((_, Met::Ally(id))) => {
                let damage = dart.damage;
                self.crew.wound(Harm { id, damage }, events);
                events.push(Event::ShotSpent { kind, pos });
            }
            Some((_, Met::Enemy(i))) => {
                let blow = Blow {
                    damage: dart.damage,
                    dir: dart.dir,
                    knockback: dart.knockback,
                    impact: dart.impact,
                };
                strike(grid, &mut self.enemies[i], blow, events);
                events.push(Event::ShotHit { kind, pos });
            }
        }
        true
    }
}

/// What the slab's stone is dimmed by, so that its flat top is no lighter
/// than the paving round it under a torch or a lantern.
const SLAB_DIM: f32 = 0.55;
/// How low a pressed plate lies, against one that is up.
const PRESSED: f32 = 0.35;
/// Past this many tiles from the eye none of it is drawn: the fog has it.
const DRAW_DISTANCE: f32 = FOG_END + 1.0;

/// What a trap's stone is multiplied by in `stratum`, so that the slab is
/// about as light as the floor it lies in: it is one stone everywhere.
fn stone(stratum: Stratum) -> Vec3 {
    let tone = match stratum {
        Stratum::Cellars => Vec3::ONE,
        Stratum::Crypt => Vec3::new(0.7, 0.77, 0.84),
        Stratum::Caves => Vec3::new(1.17, 1.15, 0.9),
        Stratum::BurningDeep => Vec3::new(0.58, 0.63, 0.66),
    };
    // Its flat top catches a light that the paving's worn stones do not.
    tone * SLAB_DIM
}

/// How what is in the floor at the slab of `trap` lies, `up` tiles over it.
fn laid(trap: &Trap, up: f32) -> Mat4 {
    let slab = trap.slab();
    // Every other one is laid the other way about, so that they are not all
    // chipped alike.
    let turn = (trap.at.plate.0 + trap.at.plate.1) % 4;
    Mat4::from_translation(Vec3::new(slab.x, up, slab.y))
        * Mat4::from_rotation_y(turn as f32 * std::f32::consts::FRAC_PI_2)
}

/// How the plate of `trap` lies.
fn plate_pose(trap: &Trap) -> Mat4 {
    let high = 1.0 + (PRESSED - 1.0) * trap.sunk();
    laid(trap, 0.0) * Mat4::from_scale(Vec3::new(1.0, high, 1.0))
}

/// How the spikes of `trap` stand, `up` from 0 (all under the floor) to 1.
fn spikes_pose(trap: &Trap, up: f32) -> Mat4 {
    laid(trap, (up - 1.0) * models::SPIKES_HIGH)
}

/// How the slit or the nozzle of `trap` is set in its wall: at the height its
/// darts fly.
fn slit_pose(trap: &Trap) -> Mat4 {
    let dir = trap.dir();
    Mat4::from_translation(Vec3::Y * actors::SHOT_HEIGHT)
        * actors::standing(trap.mouth(), dir.x.atan2(-dir.y))
}

/// Adds the plate of each of `traps` near `camera` (a point on the ground) to
/// `scene`, on a floor cut from `stratum`, and the slit of each that has one.
/// (Their darts are drawn with the other shots.)
pub fn draw(scene: &mut Scene, models: &ModelSet, traps: &[Trap], stratum: Stratum, camera: Vec2) {
    let near = |p: Vec2| p.distance(camera) <= DRAW_DISTANCE;
    for trap in traps {
        let (plate, slit) = match trap.kind {
            TrapKind::Darts => (Model::PressurePlate, Some(Model::DartSlit)),
            TrapKind::Spikes => (Model::SpikePlate, None),
            TrapKind::Flame => (Model::FlamePlate, Some(Model::FlameNozzle)),
            TrapKind::Gas => (Model::GasVent, None),
        };
        if near(trap.slab()) {
            scene.draw(models.id(plate), plate_pose(trap), stone(stratum));
            let up = trap.spikes_up();
            if up > 0.0 {
                scene.draw(models.id(Model::Spikes), spikes_pose(trap, up), Vec3::ONE);
            }
        }
        if let Some(slit) = slit.filter(|_| near(trap.mouth())) {
            scene.draw(models.id(slit), slit_pose(trap), Vec3::ONE);
        }
    }
}

/// Adds the fire that traps are throwing and the gas they have let out near
/// `camera` to `scene`, the fire as bright as `brightness` (0 to 1, for
/// fades).
pub fn draw_hazards(
    scene: &mut Scene,
    models: &ModelSet,
    fight: &Combat,
    grid: &impl TileGrid,
    camera: Vec3,
    time: f32,
    brightness: f32,
) {
    let near = |p: Vec2| p.distance(Vec2::new(camera.x, camera.z)) <= DRAW_DISTANCE;
    for trap in fight.traps.iter().filter(|t| near(t.mouth())) {
        if let Some(strength) = trap.jet() {
            let (mouth, reach) = (trap.mouth(), trap.jet_reach(grid, fight));
            let strength = strength * brightness;
            trap_fire::draw_jet(
                scene,
                models,
                mouth,
                trap.dir(),
                reach,
                strength,
                camera,
                time,
            );
        }
    }
    for c in fight.clouds.iter().filter(|c| near(c.pos)) {
        trap_fire::draw_cloud(scene, models, c.pos, c.radius, c.age, c.left, camera, time);
    }
}

impl World {
    /// Springs the plate nearest the player, for a picture (`--spring`),
    /// and has it known: of `kind`, if that is given (`--trap`), whatever it
    /// was. On a floor with no trap one is laid first, darts unless told
    /// otherwise: its plate two tiles before the player, its slit in the wall
    /// beyond. False if there is no room for one.
    pub fn picture_trap(&mut self, kind: Option<TrapKind>) -> bool {
        let me = self.player.pos;
        if self.combat.traps.is_empty() {
            let f = self.player.forward();
            let ahead = if f.x.abs() > f.y.abs() {
                (f.x.signum() as i32, 0)
            } else {
                (0, f.y.signum() as i32)
            };
            let (x, y) = tile_of(me);
            let step = |n: i32| (x + ahead.0 * n, y + ahead.1 * n);
            let wall = (1..24).find(|&n| self.floor.blocks(step(n).0, step(n).1));
            let Some(wall) = wall.filter(|&n| n > 3) else {
                return false;
            };
            let on_floor = |(x, y): (i32, i32)| (x.max(0) as u32, y.max(0) as u32);
            let trap = DartTrap {
                plate: on_floor(step(2)),
                slit: on_floor(step(wall)),
                dir: (-ahead.0, -ahead.1),
                against: (0, 0),
            };
            self.floor.traps.push(trap);
            let trap = Trap::new(trap, TrapKind::Darts, self.floor.depth);
            self.combat.traps.push(trap);
        }
        let nearest = self
            .combat
            .traps
            .iter_mut()
            .min_by(|a, b| a.slab().distance(me).total_cmp(&b.slab().distance(me)));
        if let Some(trap) = nearest {
            trap.kind = kind.unwrap_or(trap.kind);
            trap.spring();
            trap.known = true;
        }
        self.combat.ground_changed();
        true
    }
}

#[cfg(test)]
mod tests {
    use dungeon::{Room, Spawn, SpawnKind};
    use engine::InputState;

    use super::*;
    use crate::{
        allies::{Bond, test_support::raise},
        combat::{
            Controls, DODGE_COOLDOWN, DODGE_TIME, Enemy, Mind, PARRY_WINDOW, PLAYER_MAX_HEALTH,
        },
        decor::{Prop, PropKind},
        run::Run,
        world::{Phase, slain_by},
    };

    pub(in crate::traps) const DT: f32 = 1.0 / 60.0;
    /// The passage's plate: on tile (6, 1), against the north wall, its
    /// slit in the west end. And the room's, in the middle of tile (6, 4).
    pub(in crate::traps) const PASSAGE: DartTrap = DartTrap {
        plate: (6, 1),
        slit: (0, 1),
        dir: (1, 0),
        against: (0, -1),
    };
    pub(in crate::traps) const ROOM: DartTrap = DartTrap {
        plate: (6, 4),
        slit: (0, 4),
        dir: (1, 0),
        against: (0, 0),
    };

    /// A passage one tile wide, east to west.
    pub(in crate::traps) fn passage() -> Floor {
        let mut floor = Floor::from_ascii(&["##############", "#@...........#", "##############"]);
        floor.traps.push(PASSAGE);
        floor
    }

    pub(in crate::traps) fn room() -> Floor {
        let mut floor = Floor::from_ascii(&[
            "##############",
            "#@...........#",
            "#............#",
            "#............#",
            "#............#",
            "#............#",
            "#............#",
            "#............#",
            "##############",
        ]);
        floor.traps.push(ROOM);
        floor
    }

    /// The fight on `floor`, its plates armed.
    pub(in crate::traps) fn fight(floor: &Floor) -> Combat {
        let mut c = Combat::new();
        c.populate(floor, 1);
        for trap in &mut c.traps {
            trap.plate = Plate::Armed;
            trap.kind = TrapKind::Darts;
        }
        c
    }

    pub(in crate::traps) fn tick(
        c: &mut Combat,
        floor: &Floor,
        player: Vec2,
        forward: Vec2,
    ) -> Vec<Event> {
        hands(c, floor, player, forward, Controls::default(), DT)
    }

    /// `seconds` with the player held at `player` and doing as `controls`
    /// say.
    pub(in crate::traps) fn hands(
        c: &mut Combat,
        floor: &Floor,
        player: Vec2,
        forward: Vec2,
        controls: Controls,
        seconds: f32,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        for _ in 0..(seconds / DT).round() as u32 {
            c.tick(
                floor,
                &mut player.clone(),
                forward,
                controls,
                DT,
                &mut events,
            );
        }
        events
    }

    pub(in crate::traps) fn wait(
        c: &mut Combat,
        floor: &Floor,
        player: Vec2,
        seconds: f32,
    ) -> Vec<Event> {
        hands(c, floor, player, Vec2::X, Controls::default(), seconds)
    }

    pub(in crate::traps) fn count(events: &[Event], f: impl Fn(&Event) -> bool) -> usize {
        events.iter().filter(|e| f(e)).count()
    }

    pub(in crate::traps) fn springs(events: &[Event]) -> usize {
        count(events, |e| matches!(e, Event::PlateSprung { .. }))
    }

    fn loosed(events: &[Event]) -> usize {
        count(events, |e| matches!(e, Event::DartLoosed { .. }))
    }

    /// One that stands where it is put.
    pub(in crate::traps) fn stood(kind: EnemyKind, pos: Vec2) -> Enemy {
        let mut e = Enemy::new(kind, false, 1, pos);
        e.mind = Mind::Recovering { t: -600.0 };
        e
    }

    // ----- the plate -----------------------------------------------------------

    #[test]
    fn a_plate_lies_in_the_middle_of_a_room_s_tile_and_against_a_passage_s_wall() {
        let trap = Trap::new(ROOM, TrapKind::Darts, 1);
        assert_eq!(trap.slab(), Vec2::new(6.5, 4.5));
        assert_eq!(trap.mouth(), Vec2::new(1.0, 4.5));
        let trap = Trap::new(PASSAGE, TrapKind::Darts, 1);
        assert!(trap.slab().distance(Vec2::new(6.5, 1.28)) < 1e-6);
        // The slit is in line with the slab, not with the passage.
        assert!(trap.mouth().distance(Vec2::new(1.0, 1.28)) < 1e-6);
        // The four ways round.
        for (dir, slit, mouth) in [
            ((0, 1), (6, 0), Vec2::new(6.5, 1.0)),
            ((-1, 0), (13, 4), Vec2::new(13.0, 4.5)),
            ((0, -1), (6, 8), Vec2::new(6.5, 8.0)),
        ] {
            let trap = Trap::new(DartTrap { slit, dir, ..ROOM }, TrapKind::Darts, 1);
            assert_eq!(trap.mouth(), mouth);
        }
    }

    #[test]
    fn a_plate_springs_under_the_player_and_not_beside_them_in_the_lane() {
        let floor = passage();
        // As near the far wall as the player can walk, and to the edge.
        let mut c = fight(&floor);
        for y in [2.0 - player::RADIUS, 1.65, 1.57] {
            for x in 20..100 {
                let events = tick(&mut c, &floor, Vec2::new(x as f32 * 0.1, y), Vec2::X);
                assert_eq!(springs(&events), 0, "{x} {y}");
            }
        }
        assert_eq!(c.traps[0].plate, Plate::Armed);
        // That lane is 0.16 across for the middle of them.
        assert!((1.0 - player::RADIUS - 2.0 * PLATE_HALF - 0.16).abs() < 1e-5);
        let events = tick(&mut c, &floor, Vec2::new(6.5, 1.55), Vec2::X);
        let pos = c.traps[0].slab();
        assert!(events.contains(&Event::PlateSprung { pos }));
        assert!(c.traps[0].known && !c.traps[0].is_armed());
    }

    #[test]
    fn a_plate_springs_under_an_ally_and_a_living_enemy_and_not_under_the_dead() {
        let floor = room();
        let (away, on) = (Vec2::new(1.5, 6.5), Vec2::new(6.5, 4.5));
        let mut c = fight(&floor);
        raise(&mut c, EnemyKind::Skeleton, on, 60.0);
        assert_eq!(springs(&tick(&mut c, &floor, away, Vec2::X)), 1);
        for kind in [EnemyKind::Rat, EnemyKind::Skeleton, EnemyKind::Brute] {
            let mut c = fight(&floor);
            c.enemies.push(stood(kind, on));
            assert_eq!(springs(&tick(&mut c, &floor, away, Vec2::X)), 1);
            // On the tile, and off the slab.
            let mut c = fight(&floor);
            c.enemies.push(stood(kind, Vec2::new(6.05, 4.05)));
            assert_eq!(springs(&tick(&mut c, &floor, away, Vec2::X)), 0);
            let mut c = fight(&floor);
            let mut body = stood(kind, on);
            body.health = 0.0;
            body.mind = Mind::Dying { t: 0.0 };
            c.enemies.push(body);
            assert_eq!(springs(&tick(&mut c, &floor, away, Vec2::X)), 0);
        }
    }

    #[test]
    fn a_gnome_is_too_light_for_a_plate_and_those_with_them_are_not() {
        let floor = room();
        let on = Vec2::new(6.5, 4.5);
        for race in crate::races::Race::ALL {
            let mut c = fight(&floor);
            c.fighter.race = race;
            let sprung = springs(&tick(&mut c, &floor, on, Vec2::X));
            let gnome = race == crate::races::Race::Gnome;
            assert_eq!(sprung, usize::from(!gnome), "{race:?}");
            // An enemy on it is as heavy as ever.
            c.enemies.push(stood(EnemyKind::Rat, on));
            let sprung = springs(&tick(&mut c, &floor, on, Vec2::X));
            assert_eq!(sprung, usize::from(gnome), "{race:?}");
        }
    }

    #[test]
    fn a_plate_is_armed_again_only_once_it_has_been_clear() {
        let floor = room();
        let (on, off) = (Vec2::new(6.5, 4.5), Vec2::new(6.5, 6.5));
        let mut c = fight(&floor);
        c.fighter.max_health = 1.0e6;
        c.fighter.health = 1.0e6;
        // However long somebody stands there, it is sprung the once.
        let events = wait(&mut c, &floor, on, 10.0);
        assert_eq!((springs(&events), loosed(&events)), (1, 3));
        let reset = |e: &Event| matches!(e, Event::PlateReset { .. });
        assert_eq!(count(&events, reset), 0);
        // Stepped off, and on again before it is up.
        assert!(wait(&mut c, &floor, off, REARM - 0.1).is_empty());
        assert!(wait(&mut c, &floor, on, DT).is_empty());
        let events = wait(&mut c, &floor, off, REARM - 0.1);
        assert!(events.is_empty() && !c.traps[0].is_armed());
        let events = wait(&mut c, &floor, off, 0.1);
        assert_eq!(events, [Event::PlateReset { pos: on }]);
        assert!(c.traps[0].is_armed());
        assert_eq!(springs(&wait(&mut c, &floor, on, DT)), 1);
    }

    #[test]
    fn a_plate_somebody_was_on_before_anyone_came_looses_nothing() {
        let floor = room();
        let (on, away) = (Vec2::new(6.5, 4.5), Vec2::new(1.5, 6.5));
        let mut c = Combat::new();
        c.populate(&floor, 1);
        assert!(c.traps[0].is_armed());
        c.enemies.push(stood(EnemyKind::Rat, on));
        let events = wait(&mut c, &floor, away, 2.0);
        assert_eq!((springs(&events), loosed(&events)), (0, 0));
        assert!(!c.traps[0].is_armed() && c.traps[0].sunk() == 1.0);
        // Once it has gone the plate is as any other.
        c.enemies.clear();
        wait(&mut c, &floor, away, REARM + DT);
        assert_eq!(c.traps[0].plate, Plate::Armed);
        assert_eq!(springs(&wait(&mut c, &floor, on, DT)), 1);
    }

    #[test]
    fn a_plate_drops_at_once_and_comes_up_as_it_is_armed() {
        let mut trap = Trap::new(ROOM, TrapKind::Darts, 1);
        assert_eq!(trap.sunk(), 0.0);
        trap.spring();
        assert_eq!(trap.sunk(), 0.0);
        let at = |t: f32, clear: f32| {
            let plate = Plate::Sprung {
                t,
                loosed: 3,
                clear,
            };
            Trap { plate, ..trap }.sunk()
        };
        assert_eq!((at(0.1, 0.0), at(3.0, 3.0)), (1.0, 1.0));
        let rising = at(4.0, REARM - 0.1);
        assert!(rising > 0.0 && rising < 0.5, "{rising}");
        // It is lower pressed than up, and never under the floor.
        let up = plate_pose(&trap).transform_point3(Vec3::Y);
        trap.plate = Plate::Sprung {
            t: 1.0,
            loosed: 3,
            clear: 0.0,
        };
        let down = plate_pose(&trap).transform_point3(Vec3::Y);
        assert!(down.y < 0.5 * up.y && down.y > 0.0);
    }

    // ----- the darts -----------------------------------------------------------

    #[test]
    fn three_darts_come_after_the_click_along_the_line_and_stop_at_the_wall() {
        let floor = passage();
        let mut c = fight(&floor);
        // In the lane once it is sprung, and out of the darts' way.
        tick(&mut c, &floor, Vec2::new(6.5, 1.3), Vec2::X);
        let lane = Vec2::new(6.5, 2.0 - player::RADIUS);
        let (mut left, mut spent) = (Vec::new(), Vec::new());
        for i in 1..240 {
            for event in tick(&mut c, &floor, lane, Vec2::X) {
                match event {
                    Event::DartLoosed { pos, dir } => {
                        assert_eq!((pos, dir), (c.traps[0].mouth(), Vec2::X));
                        left.push(i as f32 * DT);
                    }
                    Event::ShotSpent { kind, pos } => {
                        assert_eq!(kind, ShotKind::Dart);
                        spent.push(pos);
                    }
                    other => panic!("{other:?}"),
                }
            }
            for dart in &c.shots {
                assert_eq!((dart.kind, dart.side), (ShotKind::Dart, Side::Trap));
                assert!((dart.pos.y - c.traps[0].slab().y).abs() < 1e-5);
            }
        }
        assert_eq!(left.len(), 3);
        for (n, at) in left.iter().enumerate() {
            let due = LOOSE_AFTER + n as f32 * DART_SPACING;
            assert!((-1e-3..DT).contains(&(at - due)), "{at} for {due}");
        }
        assert_eq!(spent.len(), 3);
        for pos in spent {
            assert!((12.88..13.0).contains(&pos.x), "{pos}");
        }
        assert_eq!(c.fighter.health, PLAYER_MAX_HEALTH);
    }

    #[test]
    fn darts_fly_over_furniture_and_stop_at_a_chest() {
        let mut floor = room();
        let on = Vec2::new(6.5, 4.5);
        let beyond = |c: &mut Combat| {
            c.traps[0].spring();
            wait(c, &floor, Vec2::new(1.5, 6.5), 2.0)
        };
        let ends = |events: &[Event]| -> Vec<f32> {
            let spent = events.iter().filter_map(|e| match e {
                Event::ShotSpent { pos, .. } => Some(pos.x),
                _ => None,
            });
            spent.collect()
        };
        let mut c = fight(&floor);
        c.props
            .push(Prop::new(PropKind::Barrel, Vec2::new(3.5, 4.5)));
        let events = beyond(&mut c);
        assert!(c.props[0].stands());
        assert!(ends(&events).iter().all(|&x| x > on.x + 6.0));
        floor.spawns.push(Spawn {
            x: 9,
            y: 4,
            kind: SpawnKind::Chest,
        });
        let mut c = fight(&floor);
        c.traps[0].spring();
        let events = wait(&mut c, &floor, Vec2::new(1.5, 6.5), 2.0);
        let ends = ends(&events);
        assert!(ends.len() == 3 && ends.iter().all(|x| (8.0..9.5).contains(x)));
    }

    #[test]
    fn a_dart_strikes_the_player_as_a_shot_does_and_can_be_dodged_or_blocked() {
        let floor = room();
        let on = Vec2::new(6.5, 4.5);
        let ready = || {
            let mut c = fight(&floor);
            c.traps[0].spring();
            c
        };
        let took = |events: &[Event]| -> Vec<f32> {
            let hits = events.iter().filter_map(|e| match e {
                Event::PlayerHit { damage } => Some(*damage),
                _ => None,
            });
            hits.collect()
        };
        // Stood there: all three.
        let mut c = ready();
        let events = wait(&mut c, &floor, on, 2.0);
        assert_eq!(took(&events), [dart_damage(1); 3]);
        assert!(c.shots.is_empty());

        // On a guard held a while and turned to the slit: blocked, each one
        // spent on it.
        let mut c = ready();
        let guard = Controls {
            guard: true,
            ..Controls::default()
        };
        const { assert!(PARRY_WINDOW < LOOSE_AFTER) };
        let events = hands(&mut c, &floor, on, Vec2::NEG_X, guard, 2.0);
        let blocked = |e: &Event| matches!(e, Event::Blocked { .. });
        assert_eq!(count(&events, blocked), 3);
        assert!(took(&events).is_empty() && c.shots.is_empty());
        // Turned the other way it does nothing for them.
        let mut c = ready();
        let events = hands(&mut c, &floor, on, Vec2::X, guard, 2.0);
        assert_eq!(took(&events).len(), 3);

        // Dodged: it goes by, once, and on to the wall.
        let mut c = ready();
        c.traps[0].plate = Plate::Armed;
        let mut dart = c.traps[0].dart();
        dart.pos = Vec2::new(5.7, 4.5);
        dart.prev_pos = dart.pos;
        c.shots.push(dart);
        let dodge = Controls {
            dodge: true,
            move_dir: Vec2::NEG_X,
            ..Controls::default()
        };
        let mut events = hands(&mut c, &floor, on, Vec2::NEG_X, dodge, DT);
        assert!(!c.traps[0].is_armed(), "they are on it all the while");
        events.extend(wait(&mut c, &floor, on, 0.3));
        const { assert!(DODGE_TIME + DODGE_COOLDOWN > 0.3) };
        assert_eq!(count(&events, |e| matches!(e, Event::Evaded)), 1);
        assert!(took(&events).is_empty());
        assert!(c.shots.iter().any(|s| s.passed && s.pos.x > 7.5));
    }

    #[test]
    fn a_dart_is_two_thirds_of_an_arrow_at_any_depth() {
        assert!((dart_damage(1) - 11.9).abs() < 0.01, "{}", dart_damage(1));
        for depth in [1, 3, 7, 20] {
            let archer =
                Enemy::new(EnemyKind::Skeleton, false, depth, Vec2::ZERO).wielding(WeaponKind::Bow);
            let share = dart_damage(depth) / archer.stats.damage;
            assert!((share - 2.0 / 3.0).abs() < 1e-4);
        }
        // A plate stood on costs a fresh character about a third of their
        // health.
        let all = DARTS as f32 * dart_damage(1) / PLAYER_MAX_HEALTH;
        assert!((0.3..0.4).contains(&all), "{all}");
    }

    #[test]
    fn a_dart_strikes_whoever_is_first_in_its_way() {
        let floor = room();
        let (near, far) = (Vec2::new(4.5, 4.5), Vec2::new(8.5, 4.5));
        // An enemy between the slit and the player takes all three.
        let mut c = fight(&floor);
        c.enemies.push(stood(EnemyKind::Brute, near));
        c.traps[0].spring();
        let events = wait(&mut c, &floor, far, 2.0);
        let struck = |e: &Event| matches!(e, Event::Struck { .. });
        assert_eq!(count(&events, struck), 3);
        let lost = c.enemies[0].stats.max_health - c.enemies[0].health;
        assert!((lost - 3.0 * dart_damage(1)).abs() < 0.01, "{lost}");
        assert_eq!(c.fighter.health, PLAYER_MAX_HEALTH);
        // And the player does for one behind them.
        let mut c = fight(&floor);
        c.enemies.push(stood(EnemyKind::Brute, far));
        c.traps[0].spring();
        let events = wait(&mut c, &floor, near, 2.0);
        assert_eq!(count(&events, struck), 0);
        assert!(c.fighter.health < PLAYER_MAX_HEALTH);
        // An ally, at the player's heels and staying there, is wounded by one as
        // by an arrow.
        let mut c = fight(&floor);
        raise(&mut c, EnemyKind::Brute, near, 60.0);
        c.traps[0].spring();
        let beside = near + Vec2::new(0.0, 1.2);
        let events = wait(&mut c, &floor, beside, 0.8);
        let hurt = |e: &Event| matches!(e, Event::AllyStruck { .. });
        assert!(count(&events, hurt) > 0, "{events:?}");
    }

    #[test]
    fn a_boss_beyond_harm_takes_nothing_from_a_dart() {
        let floor = room();
        let mut c = fight(&floor);
        c.enemies.push(stood(EnemyKind::Lord, Vec2::new(4.5, 4.5)));
        c.enemies[0].mind = Mind::Returning { t: 0.0 };
        assert!(c.enemies[0].is_beyond_harm());
        let whole = c.enemies[0].health;
        let mut dart = c.traps[0].dart();
        dart.pos = Vec2::new(4.1, 4.5);
        let ways = (Vec2::new(12.5, 7.5), Vec2::X);
        let mut events = Vec::new();
        assert!(c.dart_meets(&floor, &mut dart, ways, &mut events));
        assert_eq!(c.enemies[0].health, whole);
        assert!(matches!(events[0], Event::Unharmed { .. }));
    }

    // ----- in a running game -----------------------------------------------------

    /// A world on `floor`, with nobody about but the player, stood at `at`,
    /// and its plates armed.
    pub(in crate::traps) fn world_on(floor: Floor, at: Vec2) -> World {
        let mut world = World::new(Run::new(3));
        world.set_floor(floor);
        world.combat.enemies.clear();
        for trap in &mut world.combat.traps {
            trap.kind = TrapKind::Darts;
        }
        world.player = player::Player::new(at, std::f32::consts::FRAC_PI_2);
        world.look_around();
        world.tick(&InputState::default(), DT);
        world
    }

    pub(in crate::traps) fn play(world: &mut World, seconds: f32) {
        for _ in 0..(seconds / DT).round() as u32 {
            world.tick(&InputState::default(), DT);
        }
    }

    #[test]
    fn a_dart_s_kill_is_the_player_s() {
        let mut world = world_on(room(), Vec2::new(1.5, 6.5));
        let mut rat = stood(EnemyKind::Rat, Vec2::new(6.5, 4.5));
        rat.health = 1.0;
        world.combat.enemies.push(rat);
        let (xp, kills) = (world.character.xp, world.kills);
        play(&mut world, 1.5);
        assert_eq!(world.kills, kills + 1);
        assert!(world.character.xp > xp);
        assert!(world.combat.enemies.is_empty());
        // Told as a dart's: no bolt's, no bullet's, no blade's.
        let mut c = fight(&room());
        let mut rat = stood(EnemyKind::Rat, Vec2::new(6.5, 4.5));
        rat.health = 1.0;
        c.enemies.push(rat);
        let events = wait(&mut c, &room(), Vec2::new(1.5, 6.5), 1.5);
        let death = events
            .iter()
            .position(|e| matches!(e, Event::EnemyDied { .. }));
        let death = death.expect("the rat died");
        assert_eq!(slain_by(&events, death), Some(ShotKind::Dart));
    }

    #[test]
    fn a_death_by_a_dart_is_announced() {
        let mut world = world_on(room(), Vec2::new(5.5, 4.5));
        world.combat.fighter.health = 1.0;
        world.player.pos = Vec2::new(6.5, 4.5);
        play(&mut world, 0.3);
        assert_eq!(world.phase, Phase::Playing);
        play(&mut world, 1.0);
        assert!(matches!(world.phase, Phase::Dead { .. }));
        assert!(world.combat.fighter.is_dead());
        let slayer = world.combat.fighter.slain_by.expect("a dart");
        assert_eq!(slayer.to_string(), "Dart trap");
    }

    #[test]
    fn a_trap_is_known_once_sprung_by_the_player_or_in_their_sight() {
        let on = Vec2::new(6.5, 4.5);
        // Seen, lying armed, it is not yet known for what it is.
        let mut world = world_on(room(), Vec2::new(1.5, 6.5));
        play(&mut world, 1.0);
        assert!(!world.combat.traps[0].known);
        world.combat.enemies.push(stood(EnemyKind::Rat, on));
        play(&mut world, DT);
        assert!(world.combat.traps[0].known);
        // One sprung where the player cannot see it is not.
        let mut floor = Floor::from_ascii(&[
            "##############",
            "#............#",
            "#............#",
            "##############",
            "#@...........#",
            "##############",
        ]);
        floor.traps.push(DartTrap {
            plate: (6, 1),
            slit: (0, 1),
            ..ROOM
        });
        let mut world = world_on(floor, Vec2::new(6.5, 4.5));
        world
            .combat
            .enemies
            .push(stood(EnemyKind::Rat, Vec2::new(6.5, 1.5)));
        play(&mut world, DT);
        assert!(!world.combat.traps[0].is_armed() && !world.combat.traps[0].known);
    }

    #[test]
    fn what_is_known_of_a_trap_is_kept_with_its_floor_and_the_plate_is_not() {
        let mut floor = room();
        floor.traps.push(DartTrap {
            plate: (6, 2),
            slit: (0, 2),
            ..ROOM
        });
        let mut world = world_on(floor.clone(), Vec2::new(1.5, 6.5));
        assert!(world.floor_state().traps_known.is_empty());
        world.player.pos = Vec2::new(6.5, 2.5);
        play(&mut world, DT);
        world.player.pos = Vec2::new(1.5, 6.5);
        let state = world.floor_state();
        assert_eq!(state.traps_known, [(6, 2)]);
        // Made again as from a save, both are up and the one is known.
        let mut again = World::new(Run::new(3));
        again.set_floor(floor.clone());
        assert!(again.restore_floor(&state));
        let known: Vec<bool> = again.combat.traps.iter().map(|t| t.known).collect();
        assert_eq!(known, [false, true]);
        assert!(again.combat.traps.iter().all(Trap::is_armed));
        // Not of a floor with no trap there.
        let odd = crate::save::format::FloorState {
            traps_known: vec![(5, 5)],
            ..state
        };
        again.set_floor(floor);
        assert!(!again.restore_floor(&odd));

        // A visit to town and back leaves them as they were.
        let before = world.combat.traps.clone();
        world.visit_town();
        assert!(world.combat.traps.is_empty(), "the town has none");
        let parked = world.parked.take().expect("the floor is kept");
        world.come_back(parked);
        assert_eq!(world.combat.traps, before);
        assert_eq!(world.floor.traps.len(), 2);
        // Those who fell here come back to it armed, and know what they
        // knew.
        world.combat.stand_down();
        assert!(world.combat.traps.iter().all(Trap::is_armed));
        assert!(world.combat.traps[1].known);
    }

    // ----- who is wary -----------------------------------------------------------

    /// Has `kind` come at a player stood at `player` from `from`, and gives
    /// back the events and every place it was. Whoever they are, they have
    /// to get there.
    pub(in crate::traps) fn come(
        floor: &Floor,
        kind: EnemyKind,
        from: Vec2,
        player: Vec2,
    ) -> (Vec<Event>, Vec<Vec2>) {
        let mut c = fight(floor);
        c.fighter.max_health = 1.0e6;
        c.fighter.health = 1.0e6;
        let mut e = Enemy::new(kind, false, 1, from);
        e.stats.max_health = 1.0e6;
        e.health = 1.0e6;
        e.mind = Mind::Chasing;
        c.enemies.push(e);
        let (mut events, mut went) = (Vec::new(), Vec::new());
        for _ in 0..(20.0 / DT) as u32 {
            c.tick(
                floor,
                &mut player.clone(),
                Vec2::X,
                Controls::default(),
                DT,
                &mut events,
            );
            // Under the floor or on it.
            let e = c.enemies.iter().chain(&c.under).next();
            went.push(e.expect("it is somewhere").pos);
            let blow = |e: &Event| matches!(e, Event::EnemyBlow { reached: true, .. });
            if events.iter().any(blow) {
                return (events, went);
            }
        }
        panic!("{kind:?} never got there: {:?}", went.last());
    }

    /// What fights hand to hand, and does nothing else.
    pub(in crate::traps) const PLAIN: [EnemyKind; 3] =
        [EnemyKind::Skeleton, EnemyKind::Bloat, EnemyKind::Wight];

    #[test]
    fn an_enemy_goes_round_a_plate_in_a_room() {
        let floor = room();
        for kind in PLAIN {
            for (from, player) in [
                (Vec2::new(11.5, 4.5), Vec2::new(2.5, 4.5)),
                (Vec2::new(6.5, 1.5), Vec2::new(6.5, 7.5)),
                (Vec2::new(10.5, 2.0), Vec2::new(3.5, 6.5)),
                (Vec2::new(8.0, 4.5), Vec2::new(4.5, 4.5)),
            ] {
                let (events, went) = come(&floor, kind, from, player);
                assert_eq!(springs(&events), 0, "{kind:?} from {from}");
                // It keeps off the whole tile, bar a brush with a corner.
                let off = |p: &Vec2| (*p - Vec2::new(6.5, 4.5)).abs().max_element();
                assert!(went.iter().all(|p| off(p) > 0.45), "{kind:?}");
            }
            // With nothing there it is walked straight over.
            let mut bare = floor.clone();
            bare.traps.clear();
            let (_, went) = come(&bare, kind, Vec2::new(11.5, 4.5), Vec2::new(2.5, 4.5));
            assert!(went.iter().any(|&p| tile_of(p) == (6, 4)));
        }
    }

    #[test]
    fn an_enemy_crosses_a_plate_in_a_passage_and_takes_the_darts() {
        for kind in PLAIN {
            let from = Vec2::new(3.5, 1.5);
            let (events, _) = come(&passage(), kind, from, Vec2::new(10.5, 1.5));
            assert_eq!(springs(&events), 1, "{kind:?}");
            assert!(count(&events, |e| matches!(e, Event::ShotHit { .. })) > 0);
        }
    }

    #[test]
    fn an_enemy_takes_a_long_way_round_only_so_far() {
        // Past the plate in the short passage it is six steps; round by the
        // other, its `rows` longer.
        for (rows, crosses) in [(1, false), (3, true)] {
            let mut lines = vec!["#########".to_string(), "#...#...#".to_string()];
            lines[1] = "#.......#".into();
            for _ in 0..rows {
                lines.push("#.#####.#".into());
            }
            lines.push("#.......#".into());
            lines.push("#########".into());
            let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
            let mut floor = Floor::from_ascii(&lines);
            floor.traps.push(DartTrap {
                plate: (4, 1),
                slit: (0, 1),
                dir: (1, 0),
                against: (0, -1),
            });
            // Two steps out and back and along: `2 * (rows + 1)` further.
            let extra = 2 * (rows + 1);
            assert_eq!(extra > WARY as i32, crosses);
            let (events, _) = come(
                &floor,
                EnemyKind::Skeleton,
                Vec2::new(7.5, 1.5),
                Vec2::new(1.5, 1.5),
            );
            assert_eq!(springs(&events) > 0, crosses, "{rows}");
        }
    }

    #[test]
    fn no_enemy_is_left_standing_by_plates_wherever_they_lie() {
        // Every tile of a line across the room is a plate, then every tile
        // but one, and then half the room.
        let line = |gap: Option<u32>| {
            let mut floor = room();
            floor.traps.clear();
            for y in (1..=7).filter(|&y| Some(y) != gap) {
                floor.traps.push(DartTrap {
                    plate: (6, y),
                    slit: (0, y),
                    ..ROOM
                });
            }
            floor
        };
        let mut chequered = room();
        chequered.traps.clear();
        for y in 1..=7 {
            for x in (3..=10).filter(|x| (x + y) % 2 == 0) {
                chequered.traps.push(DartTrap {
                    plate: (x, y),
                    slit: (0, y),
                    ..ROOM
                });
            }
        }
        let melee = EnemyKind::ALL
            .into_iter()
            .filter(|k| !k.is_boss() && k.lob().is_none() && k.hook().is_none());
        for kind in melee {
            let (from, to) = (Vec2::new(11.0, 4.5), Vec2::new(1.5, 4.5));
            for floor in [line(None), line(Some(1)), chequered.clone()] {
                come(&floor, kind, from, to);
            }
        }
        // By the one gap, they keep off all the rest.
        let (events, _) = come(
            &line(Some(3)),
            EnemyKind::Skeleton,
            Vec2::new(11.0, 4.5),
            Vec2::new(1.5, 4.5),
        );
        assert_eq!(springs(&events), 0);
    }

    #[test]
    fn a_sprung_plate_is_floor_like_any_other_until_it_is_armed_again() {
        let floor = room();
        let mut c = fight(&floor);
        let player = Vec2::new(2.5, 4.5);
        let step = |c: &Combat| c.flow.next_step(&[], Vec2::new(7.5, 4.5), 0.2);
        tick(&mut c, &floor, player, Vec2::X);
        assert_ne!(step(&c), Some((6, 4)));
        c.enemies.push(stood(EnemyKind::Rat, Vec2::new(6.5, 4.5)));
        tick(&mut c, &floor, player, Vec2::X);
        c.enemies.clear();
        tick(&mut c, &floor, player, Vec2::X);
        assert_eq!(step(&c), Some((6, 4)), "worked out afresh at once");
        wait(&mut c, &floor, player, REARM + 2.0 * DT);
        assert_ne!(step(&c), Some((6, 4)));
    }

    #[test]
    fn a_boss_goes_home_round_a_plate() {
        let mut floor = room();
        floor.rooms.push(Room {
            x: 1,
            y: 1,
            w: 12,
            h: 7,
            secret: false,
        });
        floor.spawns.push(Spawn {
            x: 2,
            y: 4,
            kind: SpawnKind::Boss,
        });
        let mut c = fight(&floor);
        assert_eq!(c.lair.map(|l| l.home), Some(Vec2::new(2.5, 4.5)));
        c.enemies[0].pos = Vec2::new(10.5, 4.5);
        c.enemies[0].mind = Mind::Returning { t: 0.0 };
        let mut events = Vec::new();
        for _ in 0..600 {
            events.extend(tick(&mut c, &floor, Vec2::new(12.5, 1.5), Vec2::X));
        }
        assert_eq!(springs(&events), 0);
        let home = |e: &Event| matches!(e, Event::EnemyRestored { .. });
        assert_eq!(count(&events, home), 1);
    }

    #[test]
    fn whoever_goes_for_an_ally_goes_round_a_plate_too_and_so_does_the_ally() {
        let floor = room();
        let mut c = fight(&floor);
        raise(&mut c, EnemyKind::Skeleton, Vec2::new(3.5, 4.5), 60.0);
        let mut foe = Enemy::new(EnemyKind::Skeleton, false, 1, Vec2::new(9.5, 4.5));
        foe.mind = Mind::Chasing;
        c.enemies.push(foe);
        // The player well out of it.
        let events = wait(&mut c, &floor, Vec2::new(1.5, 1.2), 4.0);
        assert_eq!(springs(&events), 0);
        let fought = |e: &Event| matches!(e, Event::AllyBlow { .. } | Event::AllyStruck { .. });
        assert!(count(&events, fought) > 0);
    }

    #[test]
    fn whoever_goes_for_one_that_stands_past_a_plate_gets_there_round_it() {
        // From all about the plate in the room to all about it, whoever is
        // gone for never stirring: no dithering at a corner of its tile.
        let floor = room();
        let plates = [(6, 4)];
        let middle = Vec2::new(6.5, 4.5);
        let about = |far: f32, i: usize| {
            middle + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 16.0) * far
        };
        for (step, radius) in [(0.02, 0.2), (0.045, 0.26), (0.09, 0.26)] {
            for from in (0..16).flat_map(|i| [about(1.2, i), about(2.4, i)]) {
                for to in (0..16).flat_map(|i| [about(0.9, i), about(1.7, i), about(2.4, i)]) {
                    let (mut at, mut went) = (from, 0.0);
                    while at.distance(to) > step {
                        let way = way_round(&floor, &plates, at, to, radius).unwrap_or(to - at);
                        at += way.normalize() * step;
                        went += step;
                        let off = (at - middle).abs().max_element();
                        assert!(off > 0.45, "{from} to {to}: over it at {at}");
                        assert!(went < 9.0, "{from} to {to}: stuck at {at}");
                    }
                }
            }
        }
    }

    #[test]
    fn an_ally_gets_at_one_that_stands_its_ground_past_a_plate() {
        let floor = room();
        for foe in [
            Vec2::new(7.6, 4.5),
            Vec2::new(8.0, 4.7),
            Vec2::new(7.7, 5.7),
        ] {
            for from in [Vec2::new(3.5, 4.5), Vec2::new(5.0, 3.0)] {
                let mut c = fight(&floor);
                raise(&mut c, EnemyKind::Skeleton, from, 60.0);
                c.enemies.push(stood(EnemyKind::Skeleton, foe));
                let events = wait(&mut c, &floor, Vec2::new(1.5, 1.2), 6.0);
                assert_eq!(springs(&events), 0);
                let landed = |e: &Event| matches!(e, Event::AllyBlow { landed: true, .. });
                let at = c.crew.allies[0].body.pos;
                assert!(count(&events, landed) > 0, "{from} to {foe}: at {at}");
            }
        }
    }

    #[test]
    fn an_ally_at_the_player_s_heels_keeps_to_the_lane() {
        let floor = passage();
        let mut c = fight(&floor);
        let mut player = Vec2::new(4.5, 1.65);
        raise(&mut c, EnemyKind::Skeleton, Vec2::new(2.5, 1.35), 600.0);
        let mut events = Vec::new();
        for _ in 0..(8.0 / DT) as u32 {
            player.x = (player.x + 1.2 * DT).min(12.4);
            events.extend(tick(&mut c, &floor, player, Vec2::X));
        }
        assert_eq!(springs(&events), 0);
        let ally = &c.crew.allies[0];
        assert!(matches!(ally.bond, Bond::Raised { .. }));
        assert!(ally.body.pos.x > 9.0, "{}", ally.body.pos);
        // One too broad for it goes over the middle, as it must.
        let next = Vec2::new(6.5, 1.5);
        let from = Vec2::new(5.5, 1.5);
        assert_eq!(down_the_lane(&c.traps, from, next, 0.45), next);
        assert_ne!(down_the_lane(&c.traps, from, next, 0.26), next);
    }

    #[test]
    fn a_straight_line_crosses_only_the_tiles_it_goes_over() {
        let plates = [(6, 4)];
        let (a, b) = (Vec2::new(2.5, 4.5), Vec2::new(10.5, 4.5));
        assert!(crosses(&plates, a, b) && crosses(&plates, b, a));
        // Not one that stops short of it, runs along its edge or misses it.
        assert!(!crosses(&plates, a, Vec2::new(5.9, 4.5)));
        assert!(!crosses(&plates, a - Vec2::Y * 0.5, b - Vec2::Y * 0.5));
        assert!(!crosses(&plates, a, Vec2::new(10.5, 1.0)));
        assert!(!crosses(&plates, a, a));
        assert!(crosses(&plates, Vec2::new(5.5, 5.4), Vec2::new(6.6, 4.4)));
        // The way round is by a corner, and there is none in a passage.
        let floor = room();
        let way = way_round(&floor, &plates, a, b, 0.26).expect("there is room");
        assert!(way.x > 3.0 && way.y.abs() > 0.5, "{way}");
        assert_eq!(way_round(&floor, &[], a, b, 0.26), None);
        let (a, b) = (Vec2::new(2.5, 1.5), Vec2::new(10.5, 1.5));
        assert_eq!(way_round(&passage(), &[(6, 1)], a, b, 0.26), None);
    }

    // ----- what keeps off them ---------------------------------------------------

    #[test]
    fn nothing_is_put_on_a_plate_as_a_floor_is_furnished_and_peopled() {
        let mut plates = 0;
        for seed in 0..12 {
            for depth in [2, 7, 12] {
                let mut floor = Run::at_depth(seed, depth).generate_floor();
                let bare = floor.clone();
                let torches = crate::torches::place(&floor, seed);
                // A plate on every tile anything was put on without them:
                // what a prop stood on, what lay there, and where the rest
                // of a pack began.
                let decor = crate::decor::place(&bare, &torches, seed);
                let spawns = |x: u32, y: u32| bare.spawns.iter().any(|s| (s.x, s.y) == (x, y));
                let mut on: Vec<(i32, i32)> = decor.props.iter().map(|p| p.tile).collect();
                on.extend(Combat::starts(&bare, seed));
                on.sort_unstable();
                on.dedup();
                for (x, y) in on.into_iter().map(|(x, y)| (x as u32, y as u32)) {
                    if spawns(x, y) || bare.tile(x as i32, y as i32) != dungeon::Tile::Floor {
                        continue;
                    }
                    let plate = (x, y);
                    floor.traps.push(DartTrap { plate, ..ROOM });
                }
                plates += floor.traps.len();
                let on_one = |tile: (i32, i32)| floor.traps.iter().any(|t| signed(t.plate) == tile);
                let decor = crate::decor::place(&floor, &torches, seed);
                assert!(!decor.props.is_empty());
                for prop in &decor.props {
                    assert!(!on_one(prop.tile), "{seed} {depth} {:?}", prop.kind);
                }
                // What lies out on the floor lies in the middle of tiles;
                // what gathers by walls is on their edges.
                for heap in &decor.litter {
                    let off = (heap.pos - tile_centre(tile_of(heap.pos))).abs();
                    let out = off.max_element() < 0.4;
                    assert!(!(out && on_one(tile_of(heap.pos))), "{:?}", heap.model);
                }
                for start in Combat::starts(&floor, seed) {
                    assert!(!on_one(start), "{seed} {depth}");
                }
            }
        }
        assert!(plates > 100, "{plates}");
    }

    #[test]
    fn no_portal_opens_on_a_plate_and_nobody_wakes_on_one() {
        // A boss's: wherever it would have opened, there is now a plate.
        let mut floor = Run::at_depth(3, 5).generate_floor();
        let room = floor.rooms[floor.boss_room.expect("the fifth floor has a boss")];
        let fell = Vec2::new(room.x as f32 + 0.5, room.y as f32 + 0.5);
        let on_floor = |(x, y): (i32, i32)| (x as u32, y as u32);
        for _ in 0..5 {
            let at = crate::town::portal_spot(&floor, &[], fell);
            assert!(!on_a_plate(&floor, at, crate::town::PORTAL_RADIUS));
            assert_ne!(at, fell);
            let plate = on_floor(tile_of(at));
            floor.traps.push(DartTrap { plate, ..ROOM });
        }

        // A waystone's, wherever the player stands and looks.
        let floor = self::room();
        let mut opened = 0;
        for x in 0..40 {
            for turn in 0..8 {
                let pos = Vec2::new(4.5 + 0.1 * x as f32, 4.5 + 0.03 * x as f32);
                let forward = Vec2::from_angle(turn as f32 * std::f32::consts::FRAC_PI_4);
                if let Some(at) = crate::waystone::call_spot(&floor, &[], pos, forward) {
                    opened += 1;
                    let shut = crate::town::PORTAL_RADIUS + PLATE_HALF;
                    assert!(at.distance(Vec2::new(6.5, 4.5)) > shut, "{at}");
                    assert!(!on_a_plate(&floor, at, crate::town::PORTAL_RADIUS));
                }
            }
        }
        assert!(opened > 200, "{opened}");

        // One who fell on a plate comes back beside it.
        let world = world_on(self::room(), Vec2::new(6.5, 4.5));
        let (at, _) = crate::revive::safe_spot(
            &world.floor,
            &world.explored,
            &world.combat,
            world.player.pos,
            0.0,
        );
        assert_ne!(tile_of(at), (6, 4));
        assert!(at.distance(world.player.pos) < 1.5, "{at}");
    }

    // ----- what is seen ----------------------------------------------------------

    #[test]
    fn a_trap_is_drawn_near_by_with_its_darts_and_marked_once_known() {
        let mut world = world_on(room(), Vec2::new(1.5, 6.5));
        world.draw_without_gpu();
        let drawn = |world: &World| {
            let mut scene = Scene::new();
            world.draw_scene(&mut scene, 1.0);
            scene.len()
        };
        let marks = |world: &World| {
            let mut ui = engine::Ui::new(1280, 720);
            world.draw_ui(&mut ui);
            ui.quad_count()
        };
        let trapped = (drawn(&world), marks(&world));
        let traps = std::mem::take(&mut world.combat.traps);
        assert_eq!(drawn(&world), trapped.0 - 2, "a plate and a slit");
        assert_eq!(marks(&world), trapped.1, "neither is on the map");
        world.combat.traps = traps;
        world.combat.traps[0].known = true;
        assert_eq!(marks(&world), trapped.1 + 3, "a cross of three bars");
        // Too far off in the fog, nothing.
        let mut scene = Scene::new();
        let models = ModelSet::empty();
        draw(
            &mut scene,
            &models,
            &world.combat.traps,
            Stratum::Crypt,
            Vec2::new(60.0, 4.5),
        );
        assert_eq!(scene.len(), 0);
    }

    #[test]
    fn dust_blows_out_of_the_slit_and_a_spent_dart_strikes_a_spark() {
        use crate::particles::Effect;
        let mut world = world_on(room(), Vec2::new(4.5, 6.5));
        world.torches.clear();
        let mut most = [0; 3];
        world.combat.traps[0].spring();
        for _ in 0..(2.0 / DT) as u32 {
            engine::Game::update(&mut world, &InputState::default(), DT);
            for (most, effect) in most
                .iter_mut()
                .zip([Effect::Dust, Effect::Spark, Effect::Chip])
            {
                *most = world.particles.count(effect).max(*most);
            }
        }
        assert!(most.iter().all(|&n| (1..40).contains(&n)), "{most:?}");
    }

    #[test]
    fn the_slit_looks_along_the_flight_at_the_height_the_darts_fly() {
        for dir in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
            let trap = Trap::new(DartTrap { dir, ..ROOM }, TrapKind::Darts, 1);
            let pose = slit_pose(&trap);
            let out = pose.transform_vector3(Vec3::NEG_Z);
            assert!(out.distance(Vec3::new(dir.0 as f32, 0.0, dir.1 as f32)) < 1e-5);
            let at = pose.transform_point3(Vec3::ZERO);
            assert!((at.y - actors::SHOT_HEIGHT).abs() < 1e-6);
            assert!(Vec2::new(at.x, at.z).distance(trap.mouth()) < 1e-5);
        }
        // The rock of a cave keeps flat round one, so that it is not grown
        // over: from end to end of it, in the middle of its tile or to one
        // side.
        let finish = |_: i32, _: i32| crate::strata::finish(11, None);
        for floor in [room(), passage()] {
            let at = Trap::new(floor.traps[0], TrapKind::Darts, 11).mouth();
            let mut bare = floor.clone();
            bare.traps.clear();
            let rock = |floor: &Floor| crate::rock::Rock::new(floor, &[], finish);
            let mut bent = 0.0f32;
            for (up, along) in [(0.0, 0.0), (0.07, 0.12), (-0.07, -0.12), (0.0, 0.12)] {
                let p = Vec3::new(at.x, actors::SHOT_HEIGHT + up, at.y + along);
                assert_eq!(rock(&floor).bend(p), p);
                bent = bent.max(rock(&bare).bend(p).distance(p));
            }
            assert!(bent > 0.01, "{bent}");
        }
    }

    #[test]
    fn one_can_be_laid_and_sprung_for_a_picture() {
        let mut world = world_on(room(), Vec2::new(9.5, 4.5));
        assert!(world.picture_trap(None));
        assert!(world.combat.traps[0].known && !world.combat.traps[0].is_armed());
        let mut bare = room();
        bare.traps.clear();
        let mut world = world_on(bare, Vec2::new(2.5, 4.5));
        assert!(world.picture_trap(None));
        let laid = world.combat.traps[0].at;
        assert_eq!(
            (laid.plate, laid.slit, laid.dir),
            ((4, 4), (13, 4), (-1, 0))
        );
        play(&mut world, 0.45);
        assert!(!world.combat.shots.is_empty());
    }
}
