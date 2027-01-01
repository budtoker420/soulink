//! What the mimic, the mourner, the grub, the slag golem and the cinder drake
//! do that no other enemy does: lying in wait as a chest ([`Ambush`]),
//! keening for the pack ([`Keen`]), going under the floor ([`Burrow`]),
//! leaving the floor alight ([`Embers`]) and breathing fire ([`Breath`]).

use super::*;

/// The way of a kind that lies in wait as something it is not. Until it has
/// noticed anyone it is a shut chest to the eye, the map and the use key
/// (see [`Enemy::disguised`]), hears no alarm, and notices nothing further
/// off than its own [`EnemyStats::notice`], which is hardly past its reach.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ambush {
    /// What a blow struck at whoever opened it is multiplied by: the first
    /// one, before it has been seen for what it is.
    pub damage: f32,
}

/// A keening that puts heart into the rest of a pack. She begins one with
/// another enemy hunting within [`Keen::radius`] of her in her sight; if it
/// is not stopped, every such one mends and is quickened for a while (see
/// [`Enemy::quickened`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Keen {
    /// How far off it is heard, in tiles.
    pub radius: f32,
    /// Seconds it climbs first: the time to stop it.
    pub windup: f32,
    /// The share of its full health each that hears it gets back.
    pub mend: f32,
    /// How many times as fast the quickened move and strike...
    pub haste: f32,
    /// ...and for how many seconds.
    pub lasts: f32,
    /// Seconds she is spent afterwards.
    pub recover: f32,
    /// Seconds after one before she can begin another.
    pub wait: f32,
    /// What it sounds like climbing, and let go.
    pub tell: Call,
    pub sound: Call,
}

/// Going under the floor and coming up at the player's feet. It sinks for
/// [`Burrow::windup`] seconds, in which it can still be struck, and is then
/// out of the fight (see [`Combat::under`]): nothing reaches it while it
/// makes for the player, and only the stone working over it shows where it
/// is. Under them, or after [`Burrow::longest`], it stops where it is, the
/// floor there works for [`Burrow::warning`] seconds, and it breaks out,
/// striking whatever stands over it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Burrow {
    /// It goes under with the player at least this far off, in tiles...
    pub nearest: f32,
    /// ...and no further than this, in sight.
    pub furthest: f32,
    /// Seconds it takes to go under.
    pub windup: f32,
    /// Tiles per second it goes, down there.
    pub speed: f32,
    /// The most seconds it follows them for.
    pub longest: f32,
    /// Seconds the floor works before it breaks out: the time to step off.
    pub warning: f32,
    /// How far from its middle it strikes as it does, in tiles, to the
    /// nearest side of a body.
    pub radius: f32,
    /// Its own blow's damage, multiplied by this.
    pub damage: f32,
    /// Seconds it is spent afterwards, out in the open.
    pub recover: f32,
    /// Seconds after coming up before it can go under again.
    pub wait: f32,
    /// What it sounds like going down, working the floor and breaking out.
    pub dive: Call,
    pub tell: Call,
    pub sound: Call,
}

/// Fire a slam leaves on the floor round it (see [`Slam::embers`] and
/// [`Blaze`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Embers {
    /// How far out the floor burns, in tiles, to the nearest side of a body.
    pub radius: f32,
    /// What it deals at each beat: its lighter's own blow, multiplied by
    /// this.
    pub burn: f32,
    /// Seconds it burns.
    pub lasts: f32,
}

/// Fire breathed out in a cone, for [`Breath::lasts`] seconds together. It
/// turns to follow the player all the while, but no faster than
/// [`Breath::turn`]: it is answered by going round it, or by being out of its
/// reach. It is fire and no blow, as a burning floor is (see [`Blaze`]):
/// no guard meets it, armour turns its share and a dodge passes through.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Breath {
    /// It breathes with the player no further off than this, in tiles, in
    /// sight.
    pub furthest: f32,
    /// Seconds it draws breath first: the warning.
    pub windup: f32,
    /// Seconds the fire pours out.
    pub lasts: f32,
    /// How far from its middle the fire reaches, in tiles, to the nearest
    /// side of a body.
    pub reach: f32,
    /// Half the width of the cone, in radians.
    pub half_arc: f32,
    /// Radians a second it can turn while it breathes.
    pub turn: f32,
    /// What it deals every [`BREATH_BEAT`] to whatever is in it: its own
    /// blow, multiplied by this.
    pub burn: f32,
    /// Seconds it is spent afterwards.
    pub recover: f32,
    /// Seconds after one before it can breathe again.
    pub wait: f32,
    /// What it sounds like drawing breath, and breathing out.
    pub tell: Call,
    pub sound: Call,
}

/// Seconds between one toll of a breath of fire and the next.
pub const BREATH_BEAT: f32 = 0.2;

impl Enemy {
    /// Whether it is passing for a chest (see [`Ambush`]).
    pub fn disguised(&self) -> bool {
        self.kind.ambush().is_some() && self.mind == Mind::Idle
    }

    /// How far through a breath of fire it is, 0 to 1, while it breathes
    /// (see [`Mind::Breathing`]).
    pub fn breathing(&self) -> Option<f32> {
        match (self.mind, self.kind.breath()) {
            (Mind::Breathing { t }, Some(breath)) => Some((t / breath.lasts).clamp(0.0, 1.0)),
            _ => None,
        }
    }

    /// How far through working the floor over it before it breaks out it
    /// is, 0 to 1: `None` while it is still on its way, or not under it at
    /// all.
    pub fn erupting(&self) -> Option<f32> {
        self.feat_progress()
            .filter(|(feat, _)| *feat == Feat::Erupt)
            .map(|(_, p)| p)
    }
}

/// How near a mourner with anyone to fight for her lets the player come
/// before she backs off, and how near she comes to them herself, in tiles.
pub(super) const KEENS_FROM: (f32, f32) = (3.2, 5.0);

/// How much room one under the floor leaves between its side and the
/// player's when it comes up at their feet, in tiles: any nearer and they
/// would be inside it, and not see what bit them.
const AT_THEIR_FEET: f32 = 0.08;

/// Where one that passes for a chest stands, which the floor put at `at`:
/// where a chest would, in the nearest corner or else against the nearest
/// wall (of the tiles [`Floor::prowl`] allows it), and not where one of
/// `taken` is, on a trap's plate or where a lever is worked from.
pub(super) fn lurk(floor: &Floor, at: (u32, u32), taken: &[(u32, u32)]) -> (u32, u32) {
    let walls = |(x, y): (u32, u32)| {
        [(0, -1), (1, 0), (0, 1), (-1, 0)]
            .into_iter()
            .filter(|(dx, dy)| floor.tile(x as i32 + dx, y as i32 + dy) == dungeon::Tile::Wall)
            .count()
    };
    let near = floor.prowl(at.0, at.1);
    let free = near.into_iter().filter(|tile| {
        !taken.contains(tile)
            && floor.traps.iter().all(|t| t.plate != *tile)
            && floor.gates.iter().all(|g| g.lever.at != *tile)
    });
    std::iter::once(at)
        .chain(free)
        .enumerate()
        .max_by_key(|&(nth, tile)| (walls(tile), Reverse(nth)))
        .map_or(at, |(_, tile)| tile)
}

/// Every enemy a mourner would keen for, as its index and where it is: the
/// ordinary ones up and after the player, but for her own kind.
pub(super) fn hunting(enemies: &[Enemy]) -> Vec<(usize, Vec2)> {
    enemies
        .iter()
        .enumerate()
        .filter(|(_, e)| heeds(e))
        .map(|(i, e)| (i, e.pos))
        .collect()
}

/// Whether a keening does anything for `e`.
fn heeds(e: &Enemy) -> bool {
    e.is_after_the_player() && e.kind.def().rank == Rank::Ordinary && e.kind.keen().is_none()
}

/// Whether `e`, at `index`, keens and has any of `hunting` near enough to
/// hear it, in her sight.
pub(super) fn has_company(
    grid: &impl TileGrid,
    e: &Enemy,
    index: usize,
    hunting: &[(usize, Vec2)],
) -> bool {
    e.kind.keen().is_some_and(|keen| {
        hunting.iter().any(|&(i, pos)| {
            i != index && pos.distance(e.pos) <= keen.radius && line_of_sight(grid, e.pos, pos)
        })
    })
}

/// One beat of a breath of fire (see [`BREATH_BEAT`]): where from, which way
/// and whose.
pub(super) struct Gout {
    pos: Vec2,
    facing: Vec2,
    breath: Breath,
    damage: f32,
    by: Slayer,
}

impl Gout {
    pub(super) fn of(e: &Enemy, breath: Breath) -> Gout {
        Gout {
            pos: e.pos,
            facing: e.facing(),
            breath,
            damage: e.stats.damage * breath.burn,
            by: Slayer::of(e),
        }
    }

    /// Whether any of a body of `radius` at `at` is in the fire.
    fn catches(&self, grid: &impl TileGrid, at: Vec2, radius: f32) -> bool {
        let offset = at - self.pos;
        let ahead = offset.dot(self.facing);
        let aside = offset.perp_dot(self.facing).abs();
        ahead > 0.0
            && offset.length() - radius <= self.breath.reach
            && aside <= ahead * self.breath.half_arc.tan() + radius
            && line_of_sight(grid, self.pos, at)
    }
}

impl Enemy {
    /// How many times as fast it moves and strikes for having heard a
    /// mourner (see [`Keen::haste`]). It gets up no sooner when it reels.
    pub(super) fn haste(&self) -> f32 {
        if self.quickened <= 0.0 || self.is_staggered() {
            return 1.0;
        }
        EnemyKind::Mourner.keen().map_or(1.0, |keen| keen.haste)
    }

    /// What the blow it is striking now is multiplied by, once: more for the
    /// one it has lain in wait for (see [`Ambush::damage`]).
    pub(super) fn springs(&mut self) -> f32 {
        let sprung = std::mem::take(&mut self.sprung);
        match self.kind.ambush() {
            Some(ambush) if sprung => ambush.damage,
            _ => 1.0,
        }
    }

    /// Turns towards `dir` by `most` radians at the most.
    pub(super) fn turn_toward(&mut self, dir: Vec2, most: f32) {
        if dir.length_squared() > 1e-8 {
            let turn = self.facing().angle_to(dir);
            self.face(Vec2::from_angle(turn.clamp(-most, most)).rotate(self.facing()));
        }
    }
}

impl Fighter {
    /// Fire takes `burn` of them, which is no blow: no guard meets it and
    /// nothing answers it, a dodge passes through it early on and armour
    /// turns its share. `by` is whose it is.
    pub(crate) fn burn(&mut self, burn: f32, by: Slayer, events: &mut Vec<Event>) {
        if self.is_dead() || self.is_invulnerable() {
            return;
        }
        let damage = self.armoured(burn);
        let damage = self.suffer(damage, events);
        self.blame(Some(by));
        self.hurt = self.hurt.max(HURT_TIME * 0.6);
        events.push(Event::Burned { damage });
    }
}

impl Combat {
    /// Whoever is after a chest at `index` finds it is none: it wakes, and
    /// snaps at them there and then (see [`Ambush`]).
    pub fn spring(&mut self, index: usize, player_pos: Vec2, events: &mut Vec<Event>) {
        let Some(e) = self.enemies.get_mut(index).filter(|e| e.disguised()) else {
            return;
        };
        e.rouse();
        e.sprung = true;
        e.alarm = true;
        e.face(player_pos - e.pos);
        e.settle_on(0.0);
        e.mind = Mind::WindingUp { t: 0.0 };
        let (kind, pos) = (e.kind, e.pos);
        events.push(Event::EnemyNoticed { kind, pos });
        events.push(Event::EnemyWindup { kind, pos });
    }

    /// Everyone who hears the mourner at `index` mends and is quickened
    /// (see [`Keen`]).
    pub(super) fn hearten(&mut self, grid: &impl TileGrid, index: usize) {
        let from = self.enemies[index].pos;
        let Some(keen) = self.enemies[index].kind.keen() else {
            return;
        };
        for (i, e) in self.enemies.iter_mut().enumerate() {
            if i == index
                || !heeds(e)
                || e.pos.distance(from) > keen.radius
                || !line_of_sight(grid, from, e.pos)
            {
                continue;
            }
            let whole = e.stats.max_health;
            e.health = (e.health + keen.mend * whole).min(whole);
            e.quickened = keen.lasts;
        }
    }

    /// One beat of a breath of fire takes its toll of whatever is in it, as
    /// a burning floor does (see [`Combat::tick_blazes`]).
    pub(super) fn scorch(
        &mut self,
        grid: &impl TileGrid,
        gout: Gout,
        player_pos: Vec2,
        events: &mut Vec<Event>,
    ) {
        self.light_gas(|cloud| gout.catches(grid, cloud.pos, cloud.radius));
        if gout.catches(grid, player_pos, player::RADIUS) {
            self.fighter.burn(gout.damage, gout.by, events);
        }
        for ally in self.crew.standing() {
            if gout.catches(grid, ally.pos, ally.radius) {
                let wound = Harm {
                    id: ally.id,
                    damage: gout.damage,
                };
                self.crew.wound(wound, events);
            }
        }
        for e in self.enemies.iter_mut().filter(|e| e.is_alive()) {
            if e.kind.is_fireproof() || !gout.catches(grid, e.pos, e.stats.radius) {
                continue;
            }
            let blow = Blow {
                damage: gout.damage,
                dir: (e.pos - gout.pos).try_normalize().unwrap_or(gout.facing),
                knockback: 0.0,
                impact: 0.0,
            };
            strike(grid, e, blow, events);
        }
    }

    /// Carries each of [`Combat::under`] on towards the player, round walls
    /// and whatever is solid, and brings up each that is due (see
    /// [`Burrow`]): it strikes the player and their allies over it, in plain
    /// sight of where it comes up, as any blow of its does.
    pub(super) fn tick_under(
        &mut self,
        grid: &impl TileGrid,
        player_pos: Vec2,
        player_forward: Vec2,
        dt: f32,
        events: &mut Vec<Event>,
    ) {
        if self.under.is_empty() {
            return;
        }
        let solids: Vec<(Vec2, f32)> = self.solids().collect();
        for mut e in std::mem::take(&mut self.under) {
            let Some(burrow) = e.kind.burrow() else {
                self.enemies.push(e);
                continue;
            };
            e.quickened = (e.quickened - dt).max(0.0);
            let dt = dt * e.wakefulness() * e.haste();
            let offset = player_pos - e.pos;
            let dist = offset.length();
            let (kind, pos, radius) = (e.kind, e.pos, e.stats.radius);
            if let Mind::Tunnelling { t } = e.mind {
                let t = t + dt;
                if dist <= radius + player::RADIUS + AT_THEIR_FEET || t >= burrow.longest {
                    let feat = Feat::Erupt;
                    e.mind = Mind::Performing { feat, t: 0.0 };
                    events.push(Event::EnemyFeat { kind, feat, pos });
                } else {
                    e.mind = Mind::Tunnelling { t };
                    let step = burrow.speed * dt;
                    let straight = clear_walk(grid, pos, player_pos, radius)
                        && !solid_in_the_way(&solids, pos, player_pos, radius);
                    let way = if straight {
                        Some(offset)
                    } else {
                        let next = self.flow.next_step(&solids, pos, radius);
                        next.map(|next| tile_centre(next) - pos)
                    };
                    if let Some(way) = way {
                        e.face(way);
                        let delta = way.clamp_length_max(step);
                        e.pos = collision::move_circle(grid, pos, delta, radius);
                    }
                }
                self.under.push(e);
                continue;
            }
            let t = match e.mind {
                Mind::Performing { t, .. } => t + dt,
                _ => burrow.warning,
            };
            if t < burrow.warning {
                let feat = Feat::Erupt;
                e.mind = Mind::Performing { feat, t };
                self.under.push(e);
                continue;
            }
            e.face(offset);
            e.mind = Mind::Chasing;
            e.burrow_wait = burrow.wait;
            events.push(Event::EnemyFeatDone {
                kind,
                feat: Feat::Erupt,
                pos,
            });
            let damage = e.stats.damage * burrow.damage;
            for ally in self.crew.standing() {
                if ally.pos.distance(pos) - ally.radius <= burrow.radius
                    && line_of_sight(grid, pos, ally.pos)
                {
                    let id = ally.id;
                    self.crew.wound(Harm { id, damage }, events);
                }
            }
            if dist - player::RADIUS <= burrow.radius
                && !self.fighter.is_dead()
                && line_of_sight(grid, pos, player_pos)
            {
                let fighter = &mut self.fighter;
                land_on_player(
                    grid,
                    &mut e,
                    fighter,
                    damage,
                    offset,
                    player_forward,
                    events,
                );
            }
            e.end_feat(Feat::Erupt, burrow.recover);
            self.enemies.push(e);
        }
    }
}

#[cfg(test)]
mod tests;
