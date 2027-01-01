//! What in the game throws up particles: the fight's events, what burns and
//! glows on the floor, and a few things the player does. All of it is read
//! off the world as the tick left it; nothing is written back.

use engine::glam::{Vec2, Vec3};

use super::{Effect, FAR, Landing, Particles, colour};
use crate::{
    actors::{SHOT_HEIGHT, linear},
    combat::{Combat, Enemy, EnemyKind, Event, Feat, ShotKind, line_of_sight},
    decor::{PropKind, Stuff},
    flintlock, frost,
    grid::TileGrid,
    inventory_ui::item_color,
    items::{AttackKind, Consumable, OffHandKind, Slot},
    models::{self, FLINTLOCK_MUZZLE, PORTAL_CENTRE, SCONCE_FLAME_BASE},
    skills::{Refusal, Skill},
    town::{FixtureKind, PORTAL_OPEN_TIME},
    traps::PLATE_HALF,
    world::{Used, World},
};

mod magic;

/// How far from the player, in tiles, what burns and glows by itself is
/// given its embers and motes.
const NEARBY: f32 = 8.0;
/// Embers let fall by one torch a second, and by a brazier: a few a minute.
const EMBERS: f32 = 0.2;
const BRAZIER_EMBERS: f32 = 0.6;
/// And by an altar's fire, a good few more for its size: something is in it.
const ALTAR_EMBERS: f32 = 1.5;
/// And by a floor on fire, and by a gob of it in the air, which is gone in
/// under a second.
const FLOOR_EMBERS: f32 = 4.0;
const GOB_EMBERS: f32 = 22.0;
/// Puffs of dust a second off the floor over a grub going along under it,
/// and off one about to come up, by the time it does: grit goes with each.
const HEAVES: f32 = 9.0;
const BREAKS: f32 = 42.0;
/// And out of a drake's fire while it pours, and the scraps of char it lets
/// fall all over what it burns.
const BREATH_EMBERS: f32 = 26.0;
const BREATH_CHAR: f32 = 34.0;
/// Motes of dust come into one torch's light a second. Each lasts about
/// five, so this many times that hang there at once. How far out from the
/// wall, to either side and how high they do.
const HAZE: f32 = 1.0;
const HAZE_OUT: (f32, f32) = (0.3, 1.7);
const HAZE_ASIDE: f32 = 1.1;
const HAZE_HIGH: (f32, f32) = (0.35, 1.3);
/// Motes a second off loot whose shine throws a light of its own.
const GLINTS: f32 = 0.9;
/// Motes a second off an open portal, and off one tearing open.
const RIFTS: f32 = 3.0;
const RIFTS_OPENING: f32 = 45.0;
/// The share of ticks a flying bolt leaves something behind it in.
const TRAIL: f32 = 0.6;
/// How near a wall a spent arrow is that has struck it.
const AT_WALL: f32 = 0.13;
/// How far ahead of the player what they do to themselves is seen, and how
/// high: low in the view, clear of its middle.
const BEFORE: f32 = 0.55;
const LOW: f32 = 0.42;
/// The radius of a body that bleeds as its row says: a skeleton's or a
/// ghoul's. A rat does less, and a troll more.
const BULK: f32 = 0.26;
/// How much more of it a killing blow throws, against a blow that takes all
/// the health there is and is worth 1.5.
const KILL: f32 = 1.5;
/// How wide the pool under a body of [`BULK`] spreads, in tiles.
const POOL: f32 = 0.95;
/// How far in front of the eye a blow is met on the guard.
const GUARD: f32 = 0.5;

/// The heights a Shadowstep leaves its dark hanging at where the Rogue was:
/// as a body stood there. And where they come out of it, how far ahead of
/// them and how far to either side, so that it frames the back they are put
/// behind and does not hide it.
const SHADE_HIGH: [f32; 2] = [0.25, 0.6];
const SHADE_AHEAD: f32 = 0.45;
const SHADE_ASIDE: f32 = 0.28;

/// The heights an enemy that blinks leaves its soot hanging at where it was,
/// against the middle of its body: its legs and its head.
const SOOT_HIGH: [f32; 2] = [0.5, 1.3];

/// What turns the grey of smoke and stone into that of mist and ice.
const ICY: Vec3 = Vec3::new(1.2, 1.7, 2.4);

/// How high the middle of an enemy's shield is held.
const SHIELD_HIGH: f32 = 0.6;

/// `p` on the ground, `high` over it.
fn over(p: Vec2, high: f32) -> Vec3 {
    Vec3::new(p.x, high, p.y)
}

/// The middle of what a creature of `kind` is struck in: over half way up.
fn chest_height(kind: EnemyKind) -> f32 {
    0.62 * models::bounds(kind.def().rig.model).1.y
}

/// How much a body of `radius` bleeds against one of [`BULK`].
fn bulk(radius: f32) -> f32 {
    (radius / BULK).clamp(0.6, 1.6)
}

/// What comes off a prop of `kind` struck.
fn off_prop(kind: PropKind) -> Effect {
    match kind.stuff() {
        Stuff::Wood => Effect::Splinter,
        Stuff::Clay => Effect::Shard,
    }
}

/// The way out of the wall beside `p`, if one is as near as [`AT_WALL`].
fn off_wall(grid: &impl TileGrid, p: Vec2) -> Option<Vec2> {
    [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y]
        .into_iter()
        .find(|&out| {
            let at = p - out * AT_WALL;
            grid.blocks(at.x.floor() as i32, at.y.floor() as i32)
        })
}

/// How far along `dir` from `p` the first wall is, if within `reach`: just
/// short of it.
fn wall_ahead(grid: &impl TileGrid, p: Vec2, dir: Vec2, reach: f32) -> Option<f32> {
    const STEP: f32 = 0.03;
    (0..=(reach / STEP) as u32)
        .map(|i| i as f32 * STEP)
        .find(|&far| {
            let at = p + dir * (far + STEP);
            grid.blocks(at.x.floor() as i32, at.y.floor() as i32)
        })
}

/// Who the player is to what their blows throw up.
struct Me {
    pos: Vec2,
    /// How high their eyes are.
    eyes: f32,
    forward: Vec2,
    /// Their most health, which says how bad a blow is.
    health: f32,
    /// How far a swing of the steel in their hand goes, if there is any.
    steel: Option<f32>,
    /// Whether what they guard with rings: a blade or a shield.
    rings: bool,
    /// Whether a bow or a crossbow is in their left hand, so that a pistol is
    /// in their right.
    bow: bool,
}

impl Me {
    /// The way to `pos` from where they stand, as a unit vector: the way they
    /// look, to where they stand themselves.
    fn toward(&self, pos: Vec2) -> Vec2 {
        (pos - self.pos).try_normalize().unwrap_or(self.forward)
    }

    /// Where the muzzle of their pistol is seen as it goes off, pointing along
    /// `dir`, or as near it as the wall before them lets it be; and the way
    /// out to its own side of the view.
    fn muzzle(&self, grid: &impl TileGrid, dir: Vec2) -> (Vec3, Vec2) {
        let held = flintlock::pose(0.0, 0.0, false, self.bow).transform_point3(FLINTLOCK_MUZZLE);
        // In view space: x to the right, and ahead is less than nothing.
        let side = dir.perp() * held.x;
        let out = side - dir * held.z;
        let (way, far) = (out.normalize_or_zero(), out.length());
        let far = wall_ahead(grid, self.pos, way, far).unwrap_or(far);
        let at = over(self.pos + way * far, self.eyes + held.y);
        (at, side.normalize_or_zero())
    }

    /// The side the player sees of a `kind` at `pos`, at the height a blow
    /// takes it.
    fn near_side(&self, kind: EnemyKind, pos: Vec2) -> Vec3 {
        let out = kind.base().radius * 0.7;
        over(pos - self.toward(pos) * out, chest_height(kind))
    }
}

/// Where the body of a `kind` slain at `pos` lies: the blow may drive it on
/// a little first.
fn comes_to_rest(kind: EnemyKind, pos: Vec2, grid: &impl TileGrid, combat: &Combat) -> Vec2 {
    let far = |e: &&Enemy| e.pos.distance_squared(pos);
    let slain = combat
        .enemies
        .iter()
        .filter(|e| !e.is_alive() && e.kind == kind);
    let body = slain.min_by(|a, b| far(a).total_cmp(&far(b)));
    let rest = body.map_or(pos, |e| e.pos + e.knock);
    if line_of_sight(grid, pos, rest) {
        rest
    } else {
        pos
    }
}

impl Particles {
    /// The pool under the body of a `kind` at `pos`, if it has blood in it.
    fn spill(&mut self, kind: EnemyKind, pos: Vec2, grid: &impl TileGrid) {
        let sheds = kind.def().sheds;
        if let Landing::Stains { .. } = sheds.def().landing {
            let across = POOL * bulk(kind.base().radius) * self.between(0.85, 1.15);
            self.pool(grid, sheds, pos, across);
        }
    }

    /// Throws what the fight's `events` of this tick call for.
    fn see(&mut self, events: &[Event], grid: &impl TileGrid, combat: &Combat, me: &Me) {
        let guard = over(me.pos + me.forward * GUARD, me.eyes - 0.1);
        let back = Vec3::new(-me.forward.x, 0.6, -me.forward.y);
        // Each enemy a blow reached, from the side it was struck on and along
        // the blow: the more was taken the more of it, and the most for the
        // blow that killed. A tick with no blow in it may be one the fight
        // stood still in, its last wounds still showing.
        if events.iter().any(|e| matches!(e, Event::Struck { .. })) {
            for enemy in &combat.enemies {
                let Some(wound) = enemy.wound.filter(|w| w.share > 0.0) else {
                    continue;
                };
                let (dir, radius) = (wound.dir, enemy.stats.radius);
                let slain = if enemy.is_alive() { 0.0 } else { 1.0 };
                let strength = (0.5 + wound.share.min(1.0) + KILL * slain) * bulk(radius);
                let high = chest_height(enemy.kind);
                let at = over(enemy.pos - dir * radius * 0.6, high);
                let way = over(dir, 0.45 + 0.35 * slain);
                self.burst(enemy.kind.def().sheds, at, way, strength);
            }
        }
        self.see_enchants(events, grid, combat, me);
        let mut whirled = false;
        for (i, event) in events.iter().enumerate() {
            match *event {
                Event::EnemyBurst { kind, pos } => {
                    let at = over(pos, chest_height(kind));
                    self.burst(kind.def().sheds, at, Vec3::Y, 3.0);
                    self.round(kind.def().sheds, pos, 0.2, 0.5, 0.6);
                    self.spill(kind, pos, grid);
                }
                // However it died: of poison and bleeding too. One that is
                // to burst has yet to.
                Event::EnemyDied { kind, pos, .. } if kind.burst().is_none() => {
                    self.spill(kind, comes_to_rest(kind, pos, grid, combat), grid);
                }
                Event::EnemyFeatDone {
                    kind,
                    feat: Feat::Slam,
                    pos,
                } => {
                    let radius = kind.slam().map_or(1.0, |s| s.radius);
                    self.round(Effect::Dust, pos, 0.5 * radius, 0.05, 0.8);
                    self.round(Effect::Chip, pos, 0.4 * radius, 0.03, 0.3);
                }
                Event::EnemyFeatDone {
                    kind,
                    feat: Feat::Keen,
                    pos,
                } => self.keened(kind, pos, combat),
                // The floor broken from under: flags and earth thrown up all
                // over what it hits, with less of it where it went in.
                Event::EnemyFeatDone {
                    kind,
                    feat: feat @ (Feat::Erupt | Feat::Dive),
                    pos,
                } => {
                    let radius = kind.burrow().map_or(0.5, |b| b.radius);
                    let hard = if feat == Feat::Erupt { 1.0 } else { 0.4 };
                    self.burst(Effect::Chip, over(pos, 0.1), Vec3::Y, 5.0 * hard);
                    self.burst(Effect::Dust, over(pos, 0.15), Vec3::Y, 3.0 * hard);
                    self.round(Effect::Grit, pos, 0.45 * radius, 0.25, hard);
                    self.round(Effect::Chip, pos, 0.5 * radius, 0.08, hard);
                    self.round(Effect::Dust, pos, 0.7 * radius, 0.06, 0.9 * hard);
                }
                Event::EnemyFeatDone { kind, feat, .. } => self.called_up(kind, feat, combat),
                // A blow turned by a shield: a few chips off the wood and a
                // spark or two off the iron, thrown back at who struck it.
                Event::EnemyGuarded { kind, pos } => self.off_shield(kind, pos, me.pos, 0.5),
                Event::EnemyGuardBroken { kind, pos } => self.off_shield(kind, pos, me.pos, 1.5),
                // Feet and shoulders, and a boss turning on its heel.
                Event::EnemyCharged { pos, .. }
                | Event::EnemySidestepped { pos, .. }
                | Event::EnemyWithdrew { pos, .. } => {
                    self.burst(Effect::Dust, over(pos, 0.05), Vec3::Y, 1.0);
                }
                // The last of its mending, all at once.
                Event::EnemyRestored { kind, pos } => {
                    for _ in 0..magic::RESTORED {
                        self.mends(kind, pos);
                    }
                }
                Event::EnemyCrashed { pos, .. } => {
                    self.burst(Effect::Dust, over(pos, 0.6), Vec3::Y, 2.0);
                    self.burst(Effect::Chip, over(pos, 0.7), Vec3::Y, 1.0);
                }
                Event::DodgeStarted => {
                    let from = me.pos - combat.fighter.dashed.normalize_or_zero() * 0.15;
                    self.burst(Effect::Dust, over(from, 0.04), Vec3::Y, 1.4);
                }
                // The player's own blood falls ahead of them and low: seen,
                // and in the way of nothing.
                Event::PlayerHit { damage } if damage > 0.0 => {
                    let bad = (damage / me.health.max(1.0)).min(1.0);
                    let at = over(me.pos + me.forward * BEFORE, LOW);
                    self.burst(Effect::Blood, at, over(me.forward, 0.3), 0.3 + 0.9 * bad);
                }
                Event::Blocked { .. } if me.rings => {
                    self.burst(Effect::Spark, guard, back, 0.8);
                }
                Event::Parried if me.rings => self.burst(Effect::Spark, guard, back, 1.8),
                Event::GuardBroken if me.rings => self.burst(Effect::Spark, guard, back, 1.2),
                Event::SkillLanded {
                    skill: Skill::Whirl,
                    ..
                } => whirled = true,
                // Steel that met nothing but the wall. (A whirl's goes by.)
                Event::SwingMissed if !whirled => {
                    let Some(reach) = me.steel else { continue };
                    if let Some(far) = wall_ahead(grid, me.pos, me.forward, reach) {
                        let at = over(me.pos + me.forward * far, SHOT_HEIGHT);
                        self.burst(Effect::Spark, at, back, 0.8);
                    }
                }
                // One on the player's side: called up out of the floor, struck
                // like any other body, and let go again.
                Event::AllyRose { pos, .. } => {
                    self.burst(Effect::Raise, over(pos, 0.05), Vec3::Y, 1.4);
                    self.burst(Effect::Dust, over(pos, 0.05), Vec3::Y, 1.2);
                }
                Event::AllyStruck { kind, pos } => {
                    let at = over(pos, chest_height(kind));
                    self.burst(kind.def().sheds, at, Vec3::Y, 0.4);
                }
                Event::AllyFell { kind, pos } => {
                    let at = over(pos, 0.7 * chest_height(kind));
                    self.burst(Effect::Raise, at, Vec3::Y, 0.8);
                }
                // One of the raised unbound: the light that held it up let go
                // from the floor to the head, and the body with it. (The
                // reach of it is the flash's to show.)
                Event::AllyBurst { kind, pos } => {
                    let high = chest_height(kind);
                    self.burst(Effect::Raise, over(pos, high), Vec3::Y, 1.2);
                    self.burst(kind.def().sheds, over(pos, high), Vec3::Y, 1.5);
                    self.burst(Effect::Raise, over(pos, 0.1), Vec3::Y, 0.8);
                }
                // A few motes off the head a Death Mark comes down on.
                Event::Marked { kind, pos } => {
                    let at = over(pos, 1.4 * chest_height(kind));
                    self.burst(Effect::Raise, at, Vec3::Y, 0.3);
                }
                Event::Slammed { kind, pos } => self.slammed(kind, pos, grid, me),
                // The force goes out in the blow that lands next.
                Event::ForceLoosed { damage } => {
                    let whom = events[i..].iter().find_map(|e| match *e {
                        Event::Struck { kind, pos } => Some((kind, pos)),
                        _ => None,
                    });
                    let most = combat.fighter.pent_most().max(1.0);
                    let strength = 0.8 + 1.4 * (damage / most).clamp(0.0, 1.0);
                    let (at, dir) = match whom {
                        Some((kind, pos)) => (me.near_side(kind, pos), me.toward(pos)),
                        None => (over(me.pos + me.forward * BEFORE, LOW), me.forward),
                    };
                    self.burst(Effect::Force, at, over(dir, 0.4), strength);
                }
                // The answer's point going in: sparks off steel, back along
                // the blade. A bare hand only knocks the dust off.
                Event::Countered { kind, pos } => {
                    let at = me.near_side(kind, pos);
                    let back = over(-me.toward(pos), 0.5);
                    if me.steel.is_some() {
                        self.burst(Effect::Spark, at, back, 1.5);
                    } else {
                        self.burst(Effect::Dust, at, back, 0.8);
                    }
                }
                // All the poison out at once, towards whoever drew it, and
                // what is left of it hanging.
                Event::PoisonSpent { kind, pos, share } => {
                    let at = me.near_side(kind, pos);
                    let share = share.clamp(0.0, 1.0);
                    let out = over(-me.toward(pos), 0.9);
                    self.burst(Effect::Gout, at, out, 0.8 + 1.6 * share);
                    self.burst(Effect::Poison, at, Vec3::Y, 1.0 + share);
                }
                // One that came to nothing has gone nowhere.
                Event::SkillLanded {
                    skill: Skill::Shadowstep,
                    pos,
                } if !events.contains(&Event::SkillRefused {
                    skill: Skill::Shadowstep,
                    why: Refusal::Target,
                }) =>
                {
                    for high in SHADE_HIGH {
                        self.burst(Effect::Shade, over(pos, high), Vec3::Y, 1.0);
                    }
                    for side in [-SHADE_ASIDE, SHADE_ASIDE] {
                        let at = me.pos + me.forward * SHADE_AHEAD + me.forward.perp() * side;
                        self.burst(Effect::Shade, over(at, LOW), Vec3::Y, 0.4);
                    }
                }
                // Poison taking hold, more with every dose, and at its work.
                Event::Poisoned { kind, pos, share } => {
                    let at = over(pos, chest_height(kind));
                    self.burst(Effect::Poison, at, Vec3::Y, 0.8 + 0.8 * share);
                }
                Event::PoisonBit { kind, pos } => {
                    let at = over(pos, chest_height(kind));
                    self.burst(Effect::Poison, at, Vec3::Y, 0.6);
                }
                // A drop or two let fall wherever it stands, which makes a trail
                // of them where it goes.
                Event::Bled { kind, pos } => {
                    let at = over(pos, chest_height(kind));
                    self.burst(kind.def().sheds, at, Vec3::NEG_Y, 0.12);
                }
                // A passive at its work on someone: a few motes in the
                // colour of its own sigil, which lights by the skill wells.
                Event::Perk {
                    sigil,
                    pos: Some(pos),
                } if !events[..i].contains(event) => {
                    let at = over(pos - me.toward(pos) * BULK, SHOT_HEIGHT);
                    let tint = colour(sigil.light());
                    self.burst_in(Effect::Charm, at, Vec3::Y, 0.75, tint);
                }
                // The floor under a passive's blast. (The reach of it is the
                // flash's to show.)
                Event::Blast { pos, radius } => {
                    self.round(Effect::Dust, pos, 0.5 * radius, 0.05, 0.5);
                }
                Event::SmokeBurst { pos } => {
                    self.round(Effect::Gunsmoke, pos, 0.7, 0.25, 1.5);
                    self.round(Effect::Gunsmoke, pos, 1.3, 0.7, 1.0);
                }
                Event::FrostBurst { pos } => self.frosted(pos, grid),
                // A gob of fire bursting over the floor: live scraps thrown
                // up out of it, and the char it leaves lying all over what
                // it has set alight.
                Event::LobLanded { pos, radius, .. } => {
                    self.round(Effect::Cinder, pos, 0.2 * radius, 0.08, 1.0);
                    self.round(Effect::Char, pos, 0.25 * radius, 0.04, 0.8);
                    self.round(Effect::Char, pos, 0.65 * radius, 0.04, 1.2);
                }
                Event::EnemyBlinked { kind, from, to } => self.blinked(kind, from, to),
                // The floor burning under the player: a few sparks up past
                // them, low.
                Event::Burned { .. } => {
                    let at = over(me.pos + me.forward * BEFORE, 0.5 * LOW);
                    self.burst(Effect::Cinder, at, Vec3::Y, 1.5);
                }
                Event::PropStruck { kind, pos } => {
                    let at = over(pos, 0.6 * models::bounds(kind.model()).1.y);
                    self.burst(off_prop(kind), at, over(pos - me.pos, 0.5), 0.6);
                }
                Event::PropBroken { kind, pos, .. } => {
                    let at = over(pos, 0.5 * models::bounds(kind.model()).1.y);
                    self.burst(off_prop(kind), at, over(pos - me.pos, 1.0), 1.6);
                    self.burst(Effect::Dust, at, Vec3::Y, 1.2);
                }
                Event::ShotHit {
                    kind: ShotKind::Bolt,
                    pos,
                }
                | Event::ShotSpent {
                    kind: ShotKind::Bolt,
                    pos,
                } => self.burst(Effect::BoltBurst, over(pos, SHOT_HEIGHT), Vec3::Y, 1.0),
                // The powder of the player's flintlock going off: a cloud
                // out of the muzzle where it is seen, rolling off to its own
                // side and clear of the middle of the view; grains still
                // burning, thrown down the hall; and a few that only drop.
                Event::Gunshot { dir, .. } => {
                    let (at, side) = me.muzzle(grid, dir);
                    self.burst(Effect::Powder, at, over(dir + side * 0.35, 0.15), 1.0);
                    self.burst(Effect::Grain, at, over(dir, 0.08), 1.0);
                    self.burst(Effect::Ember, at, over(dir, 0.3), 3.0);
                }
                // Only an arrow or a bullet that has met a wall, not one that
                // fell short or struck the player or a barrel. The bullet
                // bites deeper, and brings dust and a spit of sparks out.
                Event::ShotSpent {
                    kind: kind @ (ShotKind::Arrow | ShotKind::Bullet),
                    pos,
                } => {
                    if let Some(out) = off_wall(grid, pos) {
                        let (at, way) = (over(pos, SHOT_HEIGHT), over(out, 0.2));
                        if kind == ShotKind::Bullet {
                            self.burst(Effect::Chip, at, way, 2.4);
                            self.burst(Effect::Spark, at, way, 1.6);
                            self.burst(Effect::Pound, at, way, 1.0);
                        } else {
                            self.burst(Effect::Chip, at, way, 1.0);
                        }
                    }
                }
                // And in whoever it strikes, a spit of hot lead back the way
                // it came, on top of what the blow itself throws.
                Event::ShotHit {
                    kind: ShotKind::Bullet,
                    pos,
                } => {
                    let back = over(-me.toward(pos), 0.4);
                    self.burst(Effect::Spark, over(pos, SHOT_HEIGHT), back, 1.2);
                }
                // A trap's plate dropping: grit squeezed up out of the
                // joint round it.
                Event::PlateSprung { pos } => {
                    self.round(Effect::Grit, pos, PLATE_HALF, 0.05, 0.3);
                }
                // Spikes throw up more of the same grit; a jet spits cinders,
                // a vent flecks of poison, and gas going up cinders all round.
                Event::SpikesUp { pos } => {
                    self.round(Effect::Grit, pos, PLATE_HALF, 0.05, 0.6);
                }
                Event::JetLit { pos, dir } => {
                    self.burst(Effect::Cinder, over(pos, SHOT_HEIGHT), over(dir, 0.1), 1.0);
                }
                Event::GasVented { pos } => {
                    self.round(Effect::Poison, pos, PLATE_HALF, 0.1, 1.0);
                }
                Event::GasLit { pos, radius } => {
                    self.round(Effect::Cinder, pos, 0.5 * radius, 0.3, 1.5);
                }
                // Old dust blown out of the slit ahead of each dart.
                Event::DartLoosed { pos, dir } => {
                    let at = over(pos + dir * 0.04, SHOT_HEIGHT);
                    self.burst(Effect::Dust, at, over(dir, 0.1), 0.6);
                }
                // A dart is all steel: where it meets a wall there is a
                // spark with the chip.
                Event::ShotSpent {
                    kind: ShotKind::Dart,
                    pos,
                } => {
                    if let Some(out) = off_wall(grid, pos) {
                        let (at, way) = (over(pos, SHOT_HEIGHT), over(out, 0.2));
                        self.burst(Effect::Chip, at, way, 0.6);
                        self.burst(Effect::Spark, at, way, 0.5);
                    }
                }
                _ => {}
            }
        }
    }

    /// A `kind` at `pos` that a Palm Strike of `me` drove back, stopped short:
    /// dust off it and round its feet, and chips off the wall at its back, if
    /// it was a wall that stopped it.
    fn slammed(&mut self, kind: EnemyKind, pos: Vec2, grid: &impl TileGrid, me: &Me) {
        let (dir, radius) = (me.toward(pos), kind.base().radius);
        let back = pos + dir * radius * 0.6;
        let high = chest_height(kind);
        self.burst(Effect::Dust, over(back, high), over(-dir, 0.6), 2.4);
        self.round(Effect::Dust, pos, radius, 0.05, 0.3);
        // As far as an elite's bulk, and a little more.
        if let Some(far) = wall_ahead(grid, pos, dir, radius * 1.3 + 0.15) {
            let at = pos + dir * far;
            self.burst(Effect::Chip, over(at, 1.2 * high), over(-dir, 0.5), 2.0);
        }
    }

    /// A `kind` gone from `from` and out again at `to`: soot and a breath of
    /// smoke left hanging in the shape of it, with a few embers dropping out;
    /// and live scraps thrown out and up off its body where it comes out,
    /// with a ring of char round its feet that lies there a while. The scraps
    /// fly from the height of its body, where a gob of fire's fly from the
    /// floor.
    fn blinked(&mut self, kind: EnemyKind, from: Vec2, to: Vec2) {
        let (high, radius) = (chest_height(kind), kind.base().radius);
        for share in SOOT_HIGH {
            self.burst(Effect::Shade, over(from, share * high), Vec3::Y, 1.0);
        }
        self.burst(Effect::Gunsmoke, over(from, high), Vec3::Y, 0.5);
        self.round(Effect::Ember, from, 0.6 * radius, high, 0.6);

        self.round(Effect::Cinder, to, 0.8 * radius, high, 1.0);
        self.burst(Effect::Cinder, over(to, 1.5 * high), Vec3::Y, 2.0);
        self.round(Effect::Char, to, radius + 0.1, 0.04, 0.5);
    }

    /// Chips and sparks off the shield that a `kind` at `pos` holds up
    /// towards `from`.
    fn off_shield(&mut self, kind: EnemyKind, pos: Vec2, from: Vec2, strength: f32) {
        let out = (from - pos).normalize_or_zero();
        let at = over(pos + out * kind.base().radius, SHIELD_HIGH);
        let way = over(out, 0.4);
        self.burst(Effect::Splinter, at, way, strength);
        self.burst(Effect::Spark, at, way, 0.6 * strength);
    }

    /// A frost flask bursting at `pos`: its glass flung about, and cold mist
    /// and motes of ice in two rings, the outer near the edge of what it
    /// chills. A wall stops them, as it does the cold.
    fn frosted(&mut self, pos: Vec2, grid: &impl TileGrid) {
        self.burst_in(Effect::Chip, over(pos, 0.3), Vec3::Y, 2.0, ICY);
        for (share, high, strength) in [(0.25, 0.35, 0.6), (0.75, 0.2, 1.0)] {
            for i in 0..8 {
                let out = Vec2::from_angle(std::f32::consts::TAU * i as f32 / 8.0);
                let far = share * frost::REACH;
                let far = wall_ahead(grid, pos, out, far).unwrap_or(far);
                let at = over(pos + out * far, high);
                self.burst_in(Effect::Gunsmoke, at, over(out, 0.2), strength, ICY);
                self.burst(Effect::Wisp, at, over(out, 0.35), 0.6 * strength);
            }
        }
    }

    /// Eight bursts of `effect` in a ring `radius` out from `middle`, each
    /// thrown outward.
    fn round(&mut self, effect: Effect, middle: Vec2, radius: f32, high: f32, strength: f32) {
        for i in 0..8 {
            let out = Vec2::from_angle(std::f32::consts::TAU * i as f32 / 8.0);
            let at = over(middle + out * radius, high);
            self.burst(effect, at, over(out, 0.35), strength);
        }
    }
}

impl World {
    /// The tick's particles: what its events and `used` (what the use key
    /// did) throw up, what the floor lets go by itself, and then a tick of
    /// the pool. Comes last, so that it sees all the tick did.
    pub(crate) fn tick_particles(&mut self, used: Used, dt: f32) {
        let me = self.me();
        self.particles
            .see(&self.events, &self.floor, &self.combat, &me);
        if let Used::SecretDoor(x, y) = used {
            // Down the whole of the doorway, off its near side.
            let door = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            let near = door + (me.pos - door).clamp_length_max(0.45);
            for high in [0.25, 0.55, 0.85, 1.1] {
                self.particles
                    .burst(Effect::Grit, over(near, high), Vec3::NEG_Y, 1.0);
            }
            self.particles
                .burst(Effect::Dust, over(near, 0.1), Vec3::Y, 2.0);
        }
        self.stir(dt);
        let eye = over(me.pos, me.eyes);
        self.particles.step(&self.floor, eye, dt);
    }

    /// The player, as what is thrown up by their blows sees them.
    fn me(&self) -> Me {
        let held = self.held();
        let melee = held.is_some_and(|kind| kind.def().attack == AttackKind::Melee);
        let shield = self
            .character
            .inventory
            .equipped(Slot::OffHand)
            .is_some_and(|item| {
                matches!(
                    item.kind,
                    crate::items::ItemKind::OffHand {
                        kind: OffHandKind::Shield,
                        ..
                    }
                )
            });
        Me {
            pos: self.player.pos,
            eyes: self.player.eyes,
            forward: self.player.forward(),
            health: self.combat.fighter.max_health,
            steel: melee.then_some(self.combat.fighter.weapon.reach),
            rings: melee || shield,
            bow: held.is_some_and(|kind| kind.def().attack == AttackKind::Ranged),
        }
    }

    /// What goes on by itself: embers and hanging dust at the torches near
    /// the player and at an altar not yet spent, motes off fine loot and an open portal, what the bolts in
    /// the air leave behind them, and magic at its work.
    fn stir(&mut self, dt: f32) {
        let me = self.player.pos;
        let near = |p: Vec2| p.distance_squared(me) < NEARBY * NEARBY;
        let out = &mut self.particles;
        for torch in self.torches.iter().filter(|t| !t.out) {
            let foot = torch.mount();
            if !near(foot) {
                continue;
            }
            if out.due(EMBERS, dt) {
                let flame = torch.transform().transform_point3(SCONCE_FLAME_BASE);
                out.burst(Effect::Ember, flame, Vec3::Y, 1.0);
            }
            // Under the open sky the air is clean.
            if self.town.is_none() && out.due(HAZE, dt) {
                let facing = torch.facing();
                let far = out.between(HAZE_OUT.0, HAZE_OUT.1);
                let aside = out.between(-HAZE_ASIDE, HAZE_ASIDE);
                let high = out.between(HAZE_HIGH.0, HAZE_HIGH.1);
                let at = foot + facing * far + facing.perp() * aside;
                // Dimmer the further from the flame it hangs.
                let lit = 1.0 - 0.35 * Vec2::new(far, aside).length();
                out.burst_in(
                    Effect::Haze,
                    over(at, high),
                    Vec3::Y,
                    1.0,
                    Vec3::splat(lit.max(0.1)),
                );
            }
        }
        for fixture in self.town.iter().flat_map(|town| &town.fixtures) {
            let fire = fixture.kind == FixtureKind::Brazier;
            if fire && near(fixture.pos) && out.due(BRAZIER_EMBERS, dt) {
                let at = over(fixture.pos, models::BRAZIER_FIRE.y);
                out.burst(Effect::Ember, at, Vec3::Y, 1.0);
            }
        }
        for altar in self.combat.altars.iter().filter(|a| !a.spent) {
            if near(altar.pos) && out.due(ALTAR_EMBERS, dt) {
                let at = over(altar.pos, models::ALTAR_FIRE.y);
                out.burst(Effect::Ember, at, Vec3::Y, 1.0);
            }
        }
        for blaze in &self.combat.blazes {
            if near(blaze.pos) && out.due(FLOOR_EMBERS, dt) {
                let far = blaze.radius * out.between(0.0, 1.0).sqrt();
                let way = Vec2::from_angle(out.between(0.0, std::f32::consts::TAU));
                let at = over(blaze.pos + way * far, 0.12);
                out.burst(Effect::Ember, at, 2.0 * Vec3::Y, 1.0);
            }
        }
        for e in &self.combat.under {
            // Thrown up higher as it comes: it is under the player's own feet
            // then, and nobody looking straight ahead sees those.
            let (rate, radius, high) = match (e.erupting(), e.kind.burrow()) {
                (Some(p), Some(b)) => (HEAVES + (BREAKS - HEAVES) * p, b.radius, 0.45 * p),
                _ => (HEAVES, 0.3, 0.0),
            };
            if near(e.pos) && out.due(rate, dt) {
                let far = radius * out.between(0.0, 1.0).sqrt();
                let way = Vec2::from_angle(out.between(0.0, std::f32::consts::TAU));
                let at = over(e.pos + way * far, 0.1 + out.between(0.0, high));
                out.burst(Effect::Dust, at, Vec3::Y, 0.5);
                out.burst(Effect::Chip, at, Vec3::Y, 0.3);
            }
        }
        for enemy in &self.combat.enemies {
            if enemy.breathing().is_none() || !near(enemy.pos) {
                continue;
            }
            for (effect, rate, high) in [
                (Effect::Ember, BREATH_EMBERS, 0.35),
                (Effect::Char, BREATH_CHAR, 0.04),
            ] {
                let (far, across) = (out.between(0.0, 1.0), out.between(-1.0, 1.0));
                if out.due(rate, dt)
                    && let Some(at) =
                        crate::breath::scorched(enemy, &self.floor, far.sqrt(), across)
                {
                    out.burst(effect, over(at, high), Vec3::Y, 1.0);
                }
            }
        }
        for lob in &self.combat.lobs {
            let at = crate::gobs::arc(lob, lob.t / lob.flight);
            if near(Vec2::new(at.x, at.z)) && out.due(GOB_EMBERS, dt) {
                out.burst(Effect::Ember, at, Vec3::Y, 1.0);
            }
        }
        for lying in self.ground.items() {
            if lying.item.rarity.def().shine.light > 0.0 && near(lying.pos) && out.due(GLINTS, dt) {
                let tint = linear(item_color(&lying.item));
                out.burst_in(Effect::Glint, over(lying.pos, 0.08), Vec3::Y, 1.0, tint);
            }
        }
        if let Some(portal) = self.portal.as_ref().filter(|p| near(p.pos)) {
            let rate = if portal.age < PORTAL_OPEN_TIME {
                RIFTS_OPENING
            } else {
                RIFTS
            };
            if out.due(rate, dt) {
                let at = over(portal.pos, PORTAL_CENTRE.y);
                let to_me = (me - portal.pos).normalize_or_zero();
                out.burst(Effect::Rift, at, over(to_me * 0.5, 1.0), 1.0);
            }
        }
        for shot in &self.combat.shots {
            let seen = shot.pos.distance_squared(me) < FAR * FAR;
            if shot.kind == ShotKind::Bolt && seen && out.due(TRAIL / dt, dt) {
                let at = over(shot.pos, SHOT_HEIGHT);
                out.burst(Effect::Trail, at, over(-shot.dir, 0.0), 1.0);
            }
        }
        self.stir_magic(near, dt);
    }

    /// Motes rising round the player as they gain a level.
    pub(crate) fn lift(&mut self) {
        let at = self.player.pos + self.player.forward() * 0.8;
        self.particles
            .burst(Effect::Lift, over(at, 0.2), Vec3::Y, 1.0);
    }

    /// Motes off a draught of `what` just drunk, in its own colour.
    pub(crate) fn drunk(&mut self, what: Consumable) {
        let hex = match what {
            Consumable::HealthPotion(_) => 0xb03024,
            Consumable::ManaPotion(_) => 0x6f9fd0,
            Consumable::SightElixir => magic::SIGHT,
            Consumable::VenomVial => 0x7a9030,
            Consumable::FightersTonic => 0xc98a3a,
            Consumable::BarbedOil => 0x7a3a22,
            // Set down, not drunk: its portal has motes of its own. And a
            // bomb has its smoke.
            Consumable::Waystone
            | Consumable::SmokeBomb
            | Consumable::FrostFlask
            | Consumable::BlackCandle
            | Consumable::FloorChart => return,
        };
        let at = over(self.player.pos + self.player.forward() * BEFORE, LOW);
        self.particles
            .burst_in(Effect::Draught, at, Vec3::Y, 1.0, super::colour(hex));
    }
}

#[cfg(test)]
mod tests;
