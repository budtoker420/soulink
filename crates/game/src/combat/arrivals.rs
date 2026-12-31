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

/// Going under the floor and coming up beneath the player. It sinks for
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
    /// It breathes with the player at least this far off, in tiles...
    pub nearest: f32,
    /// ...and no further than this, in sight.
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
