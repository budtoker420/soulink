//! The ways an enemy has of striking beside its plain blow. Which one is
//! next is settled as the last is over, so it tells on how near it comes
//! before it begins as well as on what it does then.

use super::*;

/// What a blow is, to whoever has to read it: each is drawn back in a way of
/// its own, and answered in one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Manner {
    /// Short, quick and light, and seldom alone.
    Jab,
    /// Begun from further off and carried in along one line: stepped aside
    /// from, and slow to get over.
    Lunge,
    /// Wide: there is no stepping round it.
    Sweep,
    /// Slow, narrow and heavy: there is time to be elsewhere, and need.
    Crush,
    /// Hard on the heels of another, before that is recovered from.
    Double,
}

/// One way of striking, as it differs from the plain blow of whoever strikes
/// it: with what it carries in hand, and as strong as its depth makes it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Strike {
    pub manner: Manner,
    /// The share of its blows that begin with this one: 0 for one that only
    /// ever follows another.
    pub share: f32,
    /// The plain blow's damage, windup, recovery and arc, multiplied by
    /// these.
    pub damage: f32,
    pub windup: f32,
    pub recover: f32,
    pub arc: f32,
    /// How far it carries whoever strikes it once its facing has locked, in
    /// tiles: it is begun from that much further off.
    pub carry: f32,
    /// What follows straight on it, if the player has not got clear.
    pub then: Option<Manner>,
}

/// The widest arc of any blow, either side of the way it is struck: all but
/// what is square behind.
const WIDEST: f32 = 150.0 * std::f32::consts::PI / 180.0;

/// How much further off than its reach the player may be for a blow to be
/// followed up, in tiles.
const FOLLOWS: f32 = 0.6;

/// Names the stream an enemy settles its blows by.
const STRIKE_SALT: u64 = 0x57_21CE;

impl Enemy {
    /// It has all the ways of striking its kind has, as every one a floor
    /// puts somewhere does. One that shoots has none.
    pub fn practised(&mut self) {
        if self.volley().is_none() {
            self.strikes = self.kind.def().strikes;
            self.choose();
        }
    }

    /// The way of striking it is at, or will be next.
    fn strike_now(&self) -> Option<&'static Strike> {
        let manner = self.manner?;
        self.strikes.iter().find(|s| s.manner == manner)
    }

    /// Its stats as the blow it is at, or will strike next, has them.
    pub fn blow(&self) -> EnemyStats {
        let mut stats = self.stats;
        if let Some(s) = self.strike_now() {
            stats.damage *= s.damage;
            stats.windup *= s.windup;
            stats.recover *= s.recover;
            stats.half_arc = (stats.half_arc * s.arc).min(WIDEST.max(stats.half_arc));
        }
        stats
    }

    /// Settles what its next blow is, by its own seed and how many it has
    /// struck.
    fn choose(&mut self) {
        let mut roll = Rng::for_floor(self.loot_seed, self.blows, STRIKE_SALT).unit();
        self.manner = None;
        for s in self.strikes {
            if roll < s.share {
                self.manner = Some(s.manner);
                return;
            }
            roll -= s.share;
        }
    }

    /// How far past touching it begins its next blow from.
    pub(super) fn begins_at(&self) -> f32 {
        self.stats.reach + self.strike_now().map_or(0.0, |s| s.carry)
    }

    /// It begins its blow with the player `gap` past touching. A lunge has
    /// to have somewhere to go, and what follows another something to
    /// follow, which one that was stopped between the two has not: either is
    /// a plain blow instead.
    pub(super) fn settle_on(&mut self, gap: f32) {
        // Pressed together the gap is a hair under nothing: that stops a lunge
        // and no other blow.
        let lost = |s: &Strike| s.share == 0.0 || (s.carry > 0.0 && gap < 0.5 * s.carry);
        if self.strike_now().is_some_and(lost) {
            self.manner = None;
        }
    }

    /// Tiles a second its lunge carries it, from when its facing locks to
    /// when it lands.
    pub(super) fn carried(&self) -> Option<f32> {
        let strike = self.strike_now().filter(|s| s.carry > 0.0)?;
        Some(strike.carry / (self.blow().windup * (1.0 - self.tracking())))
    }

    /// Its blow is struck, with whoever it was for `gap` past touching and
    /// `offset` from it. One with another to follow it goes straight on to
    /// that, unless they are clear away or it was its undoing; else it is
    /// over, and its next is settled.
    pub(super) fn follow_up(&mut self, gap: f32, offset: Vec2, events: &mut Vec<Event>) {
        let then = self.strike_now().and_then(|s| s.then);
        let on = self.is_alive() && !self.is_staggered();
        self.blows += 1;
        if on && then.is_some() && gap <= self.stats.reach + FOLLOWS {
            self.manner = then;
            self.mind = Mind::WindingUp { t: 0.0 };
            return;
        }
        self.spring_back(offset, events);
        self.struck = self.manner;
        self.choose();
    }

    /// The blow the one it is winding up follows straight on from, if it
    /// does.
    pub fn follows(&self) -> Option<Manner> {
        let now = self.strike_now().filter(|s| s.share == 0.0)?;
        let before = self.strikes.iter().find(|s| s.then == Some(now.manner))?;
        Some(before.manner)
    }

    /// The manner of the blow it is getting over, and seconds since that
    /// landed.
    pub fn since_blow(&self) -> Option<(Option<Manner>, f32)> {
        let Mind::Recovering { t } = self.mind else {
            return None;
        };
        let was = self.strikes.iter().find(|s| Some(s.manner) == self.struck);
        let recover = self.stats.recover * was.map_or(1.0, |s| s.recover);
        Some((self.struck, t - (self.stats.recover - recover)))
    }
}

#[cfg(test)]
mod tests;
