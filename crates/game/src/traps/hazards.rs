//! What comes of a plate that looses no darts: spikes up through its own
//! slab, fire thrown along the line over it, and a cloud of gas that poisons
//! and goes up if fire reaches it. How often each lies on a floor goes by
//! its stratum ([`crate::strata::StratumDef::traps`]).

use crate::{combat::Mind, poison::Lasting};

use super::*;

/// What a trap does to whoever springs it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TrapKind {
    /// A slit in the wall looses darts along the line over the plate.
    Darts,
    /// Spikes come up through the plate.
    Spikes,
    /// A nozzle in the wall throws fire along that line.
    Flame,
    /// The plate lets out a cloud of gas (see [`Cloud`]).
    Gas,
}

/// Names the random stream that says which kind each trap is, above the bits
/// that say where its plate lies.
const KIND_SALT: u64 = 0x7A9D << 48;

/// The furthest a nozzle is from its plate, in tiles.
const FLAME_NEAR: u32 = 4;

/// What spikes do to each body on them, in darts of the same floor: about a
/// Brute's own blow. And how hard they land: a Brute sure of its footing
/// loses it.
pub const SPIKE_DARTS: f32 = 4.0;
const SPIKE_IMPACT: f32 = 90.0;
/// Seconds from the click until they strike: short enough to catch what runs
/// no faster than a skeleton, and long enough for a player at a run to be
/// off the slab.
const SPIKES_AFTER: f32 = 0.33;
/// How long they take to come up, how long they stand, and how long they
/// take to go down again.
const SPIKES_RISE: f32 = 0.08;
const SPIKES_STAND: f32 = 0.7;
const SPIKES_FALL: f32 = 0.35;

/// What each beat of a jet of fire does to whoever is in it, in darts, how
/// many beats there are, and the seconds from one to the next.
pub const JET_DARTS: f32 = 0.5;
const JET_BEATS: u32 = 6;
const JET_BEAT: f32 = 0.2;
/// Seconds the fire pours out.
const JET_LASTS: f32 = JET_BEATS as f32 * JET_BEAT;
/// Half its width, and how far past the plate's slab it goes, in tiles.
const JET_HALF: f32 = 0.2;
const JET_PAST: f32 = 1.0;

/// How far from the vent gas hangs, in tiles, and for how many seconds.
pub const GAS_RADIUS: f32 = 1.5;
pub const GAS_LASTS: f32 = 6.0;
/// Seconds gas takes to come to a torch it hangs about, and so to get clear of
/// it in.
pub const GAS_FUSE: f32 = 0.8;
/// Each dose of it, in darts a second, and the seconds from one dose to the
/// next for whoever stays in it.
pub const GAS_DARTS: f32 = 0.2;
const GAS_BEAT: f32 = 0.5;
/// What gas going up does to everyone in it, in darts, and how hard it lands
/// on an enemy and how far it throws one.
pub const BLAST_DARTS: f32 = 4.0;
const BLAST_IMPACT: f32 = 60.0;
const BLAST_KNOCKBACK: f32 = 0.45;

impl TrapKind {
    /// Every kind, in the order of a stratum's shares.
    pub const ALL: [TrapKind; 4] = [
        TrapKind::Darts,
        TrapKind::Spikes,
        TrapKind::Flame,
        TrapKind::Gas,
    ];

    /// As the command line names it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Darts => "darts",
            Self::Spikes => "spikes",
            Self::Flame => "flame",
            Self::Gas => "gas",
        }
    }

    /// Which kind the trap `at` is on the floor at `depth` of the run that
    /// `seed` made: always the same, whatever else is rolled there.
    pub(super) fn pick(at: &DartTrap, depth: u32, seed: u64) -> Self {
        let mut shares = Stratum::at(depth).def().traps;
        let far = at.plate.0.abs_diff(at.slit.0) + at.plate.1.abs_diff(at.slit.1);
        if depth == 1 || far > FLAME_NEAR {
            shares[Self::Flame as usize] = 0.0;
        }
        if depth == 1 {
            shares[Self::Gas as usize] = 0.0;
        }
        let place = u64::from(at.plate.0) << 24 | u64::from(at.plate.1);
        Self::ALL[Rng::for_floor(seed, depth, KIND_SALT | place).weighted(&shares)]
    }

    /// How long after a step on its plate it goes off, how many times it
    /// does, and the seconds from one to the next.
    pub(super) fn volley(self) -> (f32, u32, f32) {
        match self {
            Self::Darts => (LOOSE_AFTER, DARTS, DART_SPACING),
            Self::Spikes => (SPIKES_AFTER, 1, 0.0),
            Self::Flame => (LOOSE_AFTER, JET_BEATS, JET_BEAT),
            Self::Gas => (LOOSE_AFTER, 1, 0.0),
        }
    }
}

impl Trap {
    /// How far through something that begins `from` seconds after the click
    /// it is: 0 before it, up to 1 over `rise` seconds, and back to 0 over the
    /// `fall` seconds that end at `until`.
    fn swell(&self, from: f32, rise: f32, until: f32, fall: f32) -> f32 {
        match self.plate {
            Plate::Sprung { t, .. } => ((t - from) / rise).min((until - t) / fall).clamp(0.0, 1.0),
            Plate::Fresh | Plate::Armed => 0.0,
        }
    }

    /// Has its spikes, just sprung, come up with no more warning.
    pub(super) fn hurry(&mut self) {
        if let Plate::Sprung { t, .. } = &mut self.plate {
            *t = SPIKES_AFTER - SPIKES_RISE;
        }
    }

    /// How far up its spikes are, from 0 (down) to 1. They strike as they are
    /// fully up.
    #[allow(dead_code)] // STAND-IN: nothing draws them yet.
    pub fn spikes_up(&self) -> f32 {
        if self.kind != TrapKind::Spikes {
            return 0.0;
        }
        let until = SPIKES_AFTER + SPIKES_STAND + SPIKES_FALL;
        self.swell(SPIKES_AFTER - SPIKES_RISE, SPIKES_RISE, until, SPIKES_FALL)
    }

    /// How strongly its nozzle is throwing fire, from 0 to 1, while it is.
    #[allow(dead_code)] // STAND-IN: nothing draws it yet.
    pub fn jet(&self) -> Option<f32> {
        let strength = self.swell(LOOSE_AFTER, 0.12, LOOSE_AFTER + JET_LASTS, 0.2);
        (self.kind == TrapKind::Flame && strength > 0.0).then_some(strength)
    }

    /// How far from its [`Trap::mouth`] the fire gets, in tiles: past the
    /// plate, unless a wall, a shut door, a chest or an altar stops it.
    pub fn jet_reach(&self, grid: &impl TileGrid, fight: &Combat) -> f32 {
        const STEP: f32 = 0.1;
        let (from, dir) = (self.mouth(), self.dir());
        let far = (self.slab() - from).dot(dir) + PLATE_HALF + JET_PAST;
        (1..=(far / STEP).round() as u32)
            .map(|n| n as f32 * STEP)
            .take_while(|&off| !fight.stops_a_shot(grid, from + dir * off))
            .last()
            .unwrap_or(0.0)
    }
}

/// Whether any of `enemies` is over the plate of `trap` at a charge. One is
/// past it long before spikes would be up, and a charge is the one way to
/// have a Brute cross a plate it can walk round: under it they come at once.
pub(super) fn charged(enemies: &[Enemy], trap: &Trap) -> bool {
    let charging = |e: &Enemy| matches!(e.mind, Mind::Charging { .. });
    enemies.iter().any(|e| charging(e) && trap.under(e.pos))
}

/// Gas let out by a trap, hanging where there is a clear line from its vent.
/// Whoever is in it is poisoned ([`crate::poison`]), again and again while
/// they stay. Fire that reaches it, a jet's, a drake's or a burning floor's,
/// sets all of it off at once, and so does a torch ([`Combat::flames`]) once
/// it has hung [`GAS_FUSE`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cloud {
    pub pos: Vec2,
    /// How far it hangs, in tiles, to the nearest side of a body.
    pub radius: f32,
    /// Seconds since it was let out, and how many it has left.
    pub age: f32,
    pub left: f32,
    /// What a dart does on its floor.
    damage: f32,
    /// Seconds until its next dose.
    beat: f32,
    /// Fire has reached it, and it is about to go up.
    lit: bool,
}

impl Cloud {
    /// Whether any of a body of `radius` at `at` is in it.
    fn holds(&self, grid: &impl TileGrid, at: Vec2, radius: f32) -> bool {
        at.distance(self.pos) - radius <= self.radius && line_of_sight(grid, self.pos, at)
    }
}

impl Combat {
    /// Fire has come to whatever `reached` says: gas there is about to go up.
    pub(crate) fn light_gas(&mut self, reached: impl Fn(&Cloud) -> bool) {
        for cloud in &mut self.clouds {
            cloud.lit |= reached(cloud);
        }
    }

    /// Lands the blow that `blow` makes of each enemy on everyone but the
    /// player whom `caught` finds: their allies, and every living enemy. No
    /// blow of the player's, so nothing they wear has a hand in it, but what
    /// it slays is slain as by any.
    fn catch(
        &mut self,
        grid: &impl TileGrid,
        caught: impl Fn(Vec2, f32) -> bool,
        damage: f32,
        blow: impl Fn(&Enemy) -> Option<Blow>,
        events: &mut Vec<Event>,
    ) {
        for ally in self.crew.standing() {
            if caught(ally.pos, ally.radius) {
                self.crew.wound(
                    Harm {
                        id: ally.id,
                        damage,
                    },
                    events,
                );
            }
        }
        for e in self.enemies.iter_mut().filter(|e| e.is_alive()) {
            if caught(e.pos, e.stats.radius)
                && let Some(blow) = blow(e)
            {
                strike(grid, e, blow, events);
            }
        }
    }

    /// `trap` goes off, for the `nth` time since it was stepped on.
    pub(super) fn go_off(
        &mut self,
        grid: &impl TileGrid,
        trap: &Trap,
        nth: u32,
        (player_pos, player_forward): (Vec2, Vec2),
        events: &mut Vec<Event>,
    ) {
        let (pos, dir) = (trap.mouth(), trap.dir());
        match trap.kind {
            TrapKind::Darts => {
                self.shots.push(trap.dart());
                events.push(Event::DartLoosed { pos, dir });
            }
            TrapKind::Spikes => {
                let pos = trap.slab();
                events.push(Event::SpikesUp { pos });
                let on = |at: Vec2, radius: f32| {
                    at.distance(at.clamp(pos - PLATE_HALF, pos + PLATE_HALF)) < radius
                };
                let damage = SPIKE_DARTS * trap.damage;
                if on(player_pos, player::RADIUS) && !self.fighter.is_dead() {
                    // From under them, where no guard is: as from behind.
                    self.fighter
                        .receive(damage, -player_forward, player_forward, events);
                    self.fighter.blame(Some(Slayer::SpikeTrap));
                }
                let blow = |e: &Enemy| {
                    Some(Blow {
                        damage,
                        // Nor does a Wight's shield turn them.
                        dir: e.facing(),
                        knockback: 0.0,
                        impact: SPIKE_IMPACT,
                    })
                };
                self.catch(grid, on, damage, blow, events);
            }
            TrapKind::Flame => {
                if nth == 1 {
                    events.push(Event::JetLit { pos, dir });
                }
                let reach = trap.jet_reach(grid, self).max(MUZZLE);
                let within = |at: Vec2, radius: f32| {
                    let fire = pos + dir * (at - pos).dot(dir).clamp(MUZZLE, reach);
                    at.distance(fire) <= JET_HALF + radius && line_of_sight(grid, fire, at)
                };
                let damage = JET_DARTS * trap.damage;
                self.light_gas(|cloud| within(cloud.pos, cloud.radius));
                if within(player_pos, player::RADIUS) {
                    self.fighter.burn(damage, Slayer::FlameJet, events);
                }
                let blow = |e: &Enemy| {
                    (!e.kind.is_fireproof()).then_some(Blow {
                        damage,
                        dir,
                        knockback: 0.0,
                        impact: 0.0,
                    })
                };
                self.catch(grid, within, damage, blow, events);
            }
            TrapKind::Gas => {
                let pos = trap.slab();
                events.push(Event::GasVented { pos });
                self.clouds.push(Cloud {
                    pos,
                    radius: GAS_RADIUS,
                    age: 0.0,
                    left: GAS_LASTS,
                    damage: trap.damage,
                    beat: 0.0,
                    lit: false,
                });
            }
        }
    }

    /// Hangs every cloud of gas a little longer, sets off those that fire has
    /// reached, doses whoever is in the rest, and runs what the player and
    /// their allies have breathed in. (What the enemies have runs with all
    /// else that ails them: see [`crate::poison::tick`].)
    pub(super) fn tick_gas(
        &mut self,
        grid: &impl TileGrid,
        (player_pos, player_forward): (Vec2, Vec2),
        dt: f32,
        events: &mut Vec<Event>,
    ) {
        for cloud in &mut self.clouds {
            cloud.age += dt;
            cloud.left -= dt;
            cloud.beat -= dt;
            cloud.lit |= (self.blazes.iter()).any(|b| cloud.holds(grid, b.pos, b.radius))
                || cloud.age >= GAS_FUSE
                    && (self.flames.iter()).any(|&flame| cloud.holds(grid, flame, 0.0));
        }
        self.clouds.retain(|c| c.left > 1e-3);
        let lit: Vec<Cloud> = self.clouds.extract_if(.., |c| c.lit).collect();
        for cloud in lit {
            let (pos, radius) = (cloud.pos, cloud.radius);
            events.push(Event::GasLit { pos, radius });
            let damage = BLAST_DARTS * cloud.damage;
            if cloud.holds(grid, player_pos, player::RADIUS) && !self.fighter.is_dead() {
                let from = (pos - player_pos).try_normalize();
                let from = from.unwrap_or(-player_forward);
                self.fighter.receive(damage, from, player_forward, events);
                self.fighter.blame(Some(Slayer::GasVent));
            }
            let blow = |e: &Enemy| {
                Some(Blow {
                    damage,
                    dir: (e.pos - pos).try_normalize().unwrap_or(Vec2::X),
                    knockback: BLAST_KNOCKBACK,
                    impact: BLAST_IMPACT,
                })
            };
            let caught = |at: Vec2, radius: f32| cloud.holds(grid, at, radius);
            self.catch(grid, caught, damage, blow, events);
        }

        for cloud in &mut self.clouds {
            if cloud.beat > 1e-4 {
                continue;
            }
            cloud.beat += GAS_BEAT;
            let dose = GAS_DARTS * cloud.damage;
            if cloud.holds(grid, player_pos, player::RADIUS) && !self.fighter.is_invulnerable() {
                self.fighter.ails.dose(Lasting::Poison, dose);
            }
            for ally in &mut self.crew.allies {
                let body = &mut ally.body;
                if cloud.holds(grid, body.pos, body.stats.radius) {
                    body.ails.dose(Lasting::Poison, dose);
                }
            }
            for e in &mut self.enemies {
                if e.is_alive() && !e.is_beyond_harm() && cloud.holds(grid, e.pos, e.stats.radius) {
                    e.ails.dose(Lasting::Poison, dose);
                    let share = e.ails.get(Lasting::Poison).map_or(0.0, |on| on.share);
                    let (kind, pos) = (e.kind, e.pos);
                    events.push(Event::Poisoned { kind, pos, share });
                }
            }
        }

        let mut toll = 0.0;
        self.fighter.ails.run(dt, |_, health| toll += health);
        if toll > 0.0 && !self.fighter.is_dead() {
            // In the blood already: no armour turns it and no dodge slips it.
            let damage = self.fighter.suffer(toll, events);
            self.fighter.blame(Some(Slayer::GasVent));
            self.fighter.hurt = self.fighter.hurt.max(HURT_TIME * 0.6);
            events.push(Event::Choked { damage });
        }
        let mut wounds = Vec::new();
        for ally in &mut self.crew.allies {
            let id = ally.id;
            let took = |_, damage| wounds.push(Harm { id, damage });
            ally.body.ails.run(dt, took);
        }
        for wound in wounds {
            self.crew.wound(wound, events);
        }
    }
}

#[cfg(test)]
mod tests;
