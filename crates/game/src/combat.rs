//! Combat: enemies and how they behave, the player's attacks, health and
//! death. Pure simulation: no rendering, no input devices, every roll seeded.

use std::cmp::Reverse;

use dungeon::{Floor, SpawnKind};
use engine::glam::Vec2;

pub use crate::bestiary::{EnemyKind, Rank};
use crate::{
    allies::{self, Crew, Harm, Raising, Slain},
    bestiary, collision,
    decor::{Prop, PropKind},
    enchants::{
        BERSERK_FLOOR, Enchant, FLURRY_MAX, FLURRY_WINDOW, Gear, LEECH_SHOT_SHARE, PRACTISED_EVERY,
        RESOLVE_EVERY, RIMED_EVERY, RIPOSTE_WINDOW, STEADY_TIME,
    },
    grid::TileGrid,
    interact,
    items::{ItemId, WeaponKind},
    player,
    races::Race,
    rng::Rng,
    skills::{Cost, InHand, Refusal, SLOTS, Skill},
    sound::Call,
    traps::{self, Cloud, Trap},
};

// What each active skill does as it lands (spec 4.6; see
// [`Combat::land_skill`]). What it costs and how long it takes is its row's
// ([`Skill::def`]).

/// Whirl: the weapon's damage, knockback and impact are multiplied by these
/// for everything the swing reaches, all the way round.
pub const WHIRL_DAMAGE: f32 = 1.4;
pub const WHIRL_KNOCKBACK: f32 = 2.0;
pub const WHIRL_IMPACT: f32 = 2.5;
/// War Cry: how far the bellow carries, in tiles from the player.
pub const WAR_CRY_RADIUS: f32 = 4.0;
/// War Cry: seconds an ordinary enemy or an elite reels.
pub const WAR_CRY_STAGGER: f32 = 1.5;
/// War Cry: what a sub-boss or a boss loses of its poise.
pub const WAR_CRY_POISE: f32 = 60.0;
/// Volley: how many arrows.
pub const VOLLEY_ARROWS: usize = 3;
/// Volley: the angle between one arrow of the fan and the next, in radians.
pub const VOLLEY_SPREAD: f32 = 9.0 * std::f32::consts::PI / 180.0;
/// Piercing Shot: an arrow's damage, impact and knockback are multiplied by
/// these.
pub const PIERCE_DAMAGE: f32 = 2.0;
pub const PIERCE_IMPACT: f32 = 3.0;
pub const PIERCE_KNOCKBACK: f32 = 1.5;
/// Nova: how far the blast reaches, in tiles from the player.
pub const NOVA_RADIUS: f32 = 2.5;
/// Nova: the blast deals what this many seconds of casting with the staff
/// or wand in hand would, to each enemy it catches.
pub const NOVA_CASTING: f32 = 2.0;
/// Nova: how far it hurls an ordinary enemy whose footing it breaks, in
/// tiles, and how hard it lands against that footing.
pub const NOVA_KNOCKBACK: f32 = 1.2;
pub const NOVA_IMPACT: f32 = 45.0;
/// Blink: how far the step carries, in tiles, if no wall stops it.
pub const BLINK_DISTANCE: f32 = 4.0;
/// How far to either side of where the player looks an enemy may stand and
/// still be the one a skill done to one enemy falls on, in radians (see
/// [`Combat::aimed_at`]).
pub const AIM_ARC: f32 = 25.0 * std::f32::consts::PI / 180.0;
/// How much nearer the line looked along a tile of distance is worth, as
/// [`Combat::aimed_at`] chooses between two enemies.
const AIM_NEARER: f32 = 0.02;

/// The player's health at the start of a run.
pub const PLAYER_MAX_HEALTH: f32 = 100.0;
/// Health the player gets back each second, alive, at neutral Vitality (see
/// [`crate::derived::health_regen`]): a trickle that takes ten minutes and
/// more to fill the bar. Mending wounds in a fight is still the potions'
/// job.
pub const HEALTH_REGEN: f32 = 0.2;
/// Seconds a slain enemy's body lingers before it is removed.
pub const DEATH_TIME: f32 = 0.6;
/// Seconds a fighter flashes after being hit.
pub const HURT_TIME: f32 = 0.25;
/// Collision radius of a chest, in tiles.
pub const CHEST_RADIUS: f32 = 0.3;
/// The same of an altar.
pub const ALTAR_RADIUS: f32 = 0.3;
/// Seconds a chest's lid takes to swing right back once opened.
pub const CHEST_OPEN_TIME: f32 = 0.4;
/// Names the stream [`Combat::populate`] rolls loot seeds from, apart from
/// the one that picks enemies, so adding loot left the floors as they were.
const LOOT_SEED_SALT: u64 = 0x1007;
/// How much further than its reach an enemy's blow still lands once it has
/// committed: a short lunge, so one step back is not always enough.
pub(crate) const LUNGE: f32 = 0.25;
/// An enemy this close notices the player even without seeing them.
const HEARING: f32 = 1.5;
/// How far off an enemy turns on one of the player's allies, at most.
const ALLY_NOTICE: f32 = 6.0;
/// The share of its windup an enemy spends turning to follow the player.
/// After that its facing is locked and the blow goes where it points, so a
/// late sidestep makes it miss.
pub const TRACKING: f32 = 0.6;
/// Seconds an ordinary enemy reels once its poise is broken.
const STAGGER: f32 = 0.5;
/// Seconds an elite reels once its poise is broken.
const ELITE_STAGGER: f32 = 0.4;
/// Seconds a sub-boss or boss reels once its poise is broken.
const BOSS_STAGGER: f32 = 0.8;
/// Seconds an ordinary enemy or an elite reels from a parried blow.
const PARRY_STAGGER: f32 = 0.9;
/// Poise a parried blow costs a sub-boss or a boss.
const PARRY_POISE: f32 = 60.0;
/// How much harder blows land on a staggered enemy.
const STAGGERED_DAMAGE: f32 = 1.3;
/// Seconds without being hit before poise starts coming back.
const POISE_DELAY: f32 = 1.5;
/// The share of its full poise an enemy regains each second once it does.
const POISE_REGEN: f32 = 0.4;
/// Elites keep their feet this much better than their ordinary kind.
const ELITE_POISE: f32 = 1.8;
/// The share of a blow's knockback that moves an enemy whose poise holds.
const STEADY_KNOCKBACK: f32 = 0.35;
/// Seconds a blow's knockback takes to carry an enemy back.
const KNOCK_TIME: f32 = 0.15;
/// Collision radius of an arrow or a bolt, in tiles.
pub const SHOT_RADIUS: f32 = 0.08;
/// How far in front of the player a shot starts.
pub const MUZZLE: f32 = 0.35;
/// The share of a blast's damage dealt to everything but its direct target.
const SPLASH_SHARE: f32 = 0.6;
/// The share of the weapon's impact an arrow or a bolt lands with: there is
/// no arm behind it, so it takes twice as many to break an enemy's footing
/// as the weapon's figure says, and a pack is not held off by shots alone.
pub const SHOT_IMPACT: f32 = 0.5;
/// Mana regained per second. A stand-in until Wisdom governs it.
pub const MANA_REGEN: f32 = 3.0;
/// Each floor down makes enemies tougher: their health grows by this share
/// of the first floor's for every floor further down. A player who keeps up
/// with the floors hits harder by about as much, from deeper and rarer
/// weapons, attribute points and perks together.
pub const HEALTH_DEPTH: f32 = 0.6;
/// ...and harder-hitting: their damage grows by this share a floor, as the
/// health of a player who keeps up does. The armour on gear grows alike,
/// so a kit that keeps pace turns the same share of a blow all the way
/// down.
pub const DAMAGE_DEPTH: f32 = 0.55;
/// Names the stream [`Combat::populate`] rolls enemies' weapons from, apart
/// from the one that picks the enemies, so arming them left who stands
/// where as it was.
const ARMS_SALT: u64 = 0xA235;
/// Names the stream [`Combat::populate`] gathers packs from (how many, on
/// which tiles, their facings and loot seeds), apart from the rest, so that
/// packs left everything else where it was.
const PACK_SALT: u64 = 0x9ACC;
/// The rest of a pack start on tiles picked from among this many of the
/// free ones nearest the first.
const PACK_SPREAD: usize = 8;
/// The share of its draw or cast an enemy with a bow, a staff or a wand
/// spends turning to follow the player: longer than a blow's [`TRACKING`],
/// since the shot still has to fly.
pub const AIMING: f32 = 0.85;
/// An enemy that shoots backs away, between shots, from a player this close.
const KEEP_AWAY: f32 = 2.2;
/// The share of its speed it backs away at.
const BACKPEDAL: f32 = 0.7;
/// How far past the range it starts shooting from an enemy's shot flies.
const OVERSHOOT: f32 = 4.0;
/// An enemy that fights hand to hand breaks into a run (at its
/// [`EnemyStats::run`]) once the player is further off than this, in tiles,
/// and does not slow again until it has struck at them: there is no
/// walking away from one.
pub const RUN_FROM: f32 = 3.0;
/// An enemy that notices the player, or is struck unawares, rouses every
/// idle enemy within this many tiles that it can see.
pub const ALARM: f32 = 5.0;
/// How far a nimble enemy springs aside from a shot (see
/// [`EnemyKind::sidestep`]), in tiles.
pub const SIDESTEP: f32 = 0.8;
/// It springs when the shot is this many seconds from reaching it.
pub const SIDESTEP_WARNING: f32 = 0.3;
/// How near a charge's path must pass the player to reach them, past
/// touching distance, in tiles.
pub const CHARGE_REACH: f32 = 0.15;
/// Seconds one called up takes to climb out of the floor (see [`Summons`]).
/// It can be struck meanwhile and does nothing.
pub const RISE_TIME: f32 = 0.7;
/// A slam starts once the player is within this share of its reach, so that
/// standing still is always to be caught by it.
const SLAM_FROM: f32 = 0.8;
/// Names the stream what is called up rolls its loot seed from.
const CALL_SALT: u64 = 0xCA11;
/// How much room to one side a nimble enemy needs to spring aside at all,
/// in tiles: enough to carry its body clear of the shot. In a passage one
/// tile wide there is not that much.
const SIDESTEP_ROOM: f32 = 0.5;
/// How near its body a shot's path must pass for it to spring aside, past
/// touching, in tiles.
const SIDESTEP_MARGIN: f32 = 0.1;
/// Seconds after it notices the player before an enemy lobs or throws
/// anything at them (and up to [`CHARGE_STAGGER`] more, as for a charge).
const FIRST_THROW: f32 = 0.5;
/// One that lobs backs away from a player nearer than its [`Lob::nearest`]
/// and this much more, in tiles...
const LOB_SHY: f32 = 0.9;
/// ...and comes no nearer by itself than this share of its
/// [`Lob::furthest`], once it has them in sight.
const LOB_NEAR: f32 = 0.7;
/// How hard a gob of fire lands on the footing of an enemy it lands on.
const LOB_IMPACT: f32 = 8.0;
/// One that blinks goes from a shot of the player's this many seconds from
/// reaching it (see [`Blink`]): a little longer than it takes to go, so one
/// loosed from close by still finds it there.
pub const BLINK_WARNING: f32 = 0.3;
/// One gathering itself to blink goes early, if it has gathered for its
/// [`Blink::least`], once a shot of the player's is this many seconds from
/// reaching it: a couple of ticks, so that it is gone before the shot is in
/// it.
const BLINK_CLOSE: f32 = 0.04;
/// It comes out at least this far from where it went in, in tiles.
const BLINK_HOP: f32 = 2.0;
/// How much clear floor it wants round its body where it comes out, in
/// tiles.
const BLINK_ROOM: f32 = 0.08;
/// It comes out with this much between its body and the path of any shot
/// of the player's in the air, in tiles.
const BLINK_ASIDE: f32 = 0.4;
/// Seconds before one with nowhere to blink to looks for somewhere again.
const BLINK_RETRY: f32 = 0.5;
/// How far round behind the one it flees a place has to be to count as
/// behind their back: the cosine of the angle from the way they face.
const BLINK_BEHIND: f32 = -0.3;
/// Names the stream one that blinks picks where it comes out from.
const BLINK_SALT: u64 = 0xB11C;
/// How near its thrower's body the hooked are hauled, in tiles past
/// touching, before it lets the chain go and strikes.
const HAUL_TO: f32 = 0.15;
/// Seconds a haul lasts at most, should the hooked never arrive.
const HAUL_MAX: f32 = 1.6;
/// How far past its [`Hook::furthest`] a hook flies before it falls.
const HOOK_OVERSHOOT: f32 = 1.0;
/// How much of its sideways pace one that circles spends closing to its
/// ring from outside it.
const RING_PULL: f32 = 0.8;
/// One that circles goes round a way only while half of this many tiles
/// lie open ahead of it that way.
const ROUND_ROOM: f32 = 0.8;
/// Seconds after it finds its feet again before an enemy charges.
const AFTER_STAGGER: f32 = 1.0;
/// A pack that notices together does not charge as one: each waits up to
/// this many seconds first, as its own seed has it.
const CHARGE_STAGGER: f32 = 1.2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnemyStats {
    pub max_health: f32,
    /// Damage of one blow.
    pub damage: f32,
    /// Tiles per second.
    pub speed: f32,
    /// Collision radius in tiles.
    pub radius: f32,
    /// How far past touching distance its blow reaches.
    pub reach: f32,
    /// Seconds from starting a blow to it landing.
    pub windup: f32,
    /// Seconds after a blow before it can act again.
    pub recover: f32,
    /// How far away it notices a player it can see.
    pub notice: f32,
    /// Half the width of its blow, in radians either side of the way it
    /// faces once its facing has locked.
    pub half_arc: f32,
    /// How much impact it takes to break its footing (see [`Blow`]).
    pub poise: f32,
    /// Tiles per second when it runs down a player standing off from it
    /// (see [`RUN_FROM`]). No slower than `speed`.
    pub run: f32,
}

/// A rush an enemy makes at a player who stands off from it: the ghoul's
/// pounce, the sub-boss's charge and the boss's lunge. It gathers itself
/// first, turning to follow the player for [`TRACKING`] of that, then goes
/// straight along its facing. If its path reaches the player its blow lands
/// as any other does, to be dodged through, blocked or parried, and it
/// stops there; a sidestep lets it go by.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Charge {
    /// It starts one with the player at least this far off, in tiles...
    pub nearest: f32,
    /// ...and no further than this, in sight, with a clear run at them.
    pub furthest: f32,
    /// Seconds it gathers itself first (see [`Mind::Bracing`]): the
    /// warning.
    pub brace: f32,
    /// Tiles per second it then covers...
    pub speed: f32,
    /// ...and how far it goes at most, in tiles.
    pub distance: f32,
    /// Its blow's damage is multiplied by this when the charge reaches the
    /// player.
    pub damage: f32,
    /// Seconds it is spent afterwards, whether it reached them or not.
    pub recover: f32,
    /// Seconds after one ends before it can start another.
    pub wait: f32,
    /// Seconds it reels when a wall stops it, open to harder blows; 0 if
    /// it only stops.
    pub crash: f32,
}

/// What a slain enemy does to whatever stands near it. Its killing blow
/// sets it swelling ([`Mind::Swelling`]): no longer solid nor to be struck,
/// but still to be shoved by that blow. When the fuse runs out it bursts,
/// once, over the player and every other living enemy it reaches in plain
/// sight, and is only then a body like any other.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Burst {
    /// Seconds it swells first: the warning, and the time to step back.
    pub fuse: f32,
    /// How far from its middle it reaches, in tiles, to the nearest side of
    /// a body.
    pub radius: f32,
    /// Its damage at the middle: its own blow's, multiplied by this. All
    /// of that lands on a body touching its own.
    pub damage: f32,
    /// The share of the damage, the knockback and the impact left at the
    /// edge. They fall away evenly from its body out to there.
    pub edge: f32,
    /// Tiles it throws an ordinary enemy back, close to.
    pub knockback: f32,
    /// How hard it lands on an enemy's footing, close to (see [`Blow`]).
    pub impact: f32,
    /// What it sounds like.
    pub sound: Call,
}

impl Burst {
    /// The share of it that lands on a body whose nearest side is `gap`
    /// from its middle, bursting out of a body `radius` round: all of it
    /// against that body, [`Burst::edge`] at its furthest, nothing beyond.
    pub fn share(&self, gap: f32, radius: f32) -> f32 {
        if gap > self.radius {
            return 0.0;
        }
        let out = (gap - radius) / (self.radius - radius).max(1e-4);
        1.0 - (1.0 - self.edge) * out.clamp(0.0, 1.0)
    }
}

/// A second kind of attack or trick a sub-boss or a boss has beside its
/// blow and its charge. Each has its own row on the enemy table
/// ([`Slam`], [`Spell`], [`Summons`]) and is worked up to in
/// [`Mind::Performing`]; a stagger on the way stops it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Feat {
    /// Bringing its weight down on the floor, for everything round it.
    Slam,
    /// Casting a fan of bolts at a player who stands off.
    Spell,
    /// Calling lesser enemies up out of the floor.
    Summons,
    /// Lobbing fire in a high arc at where the player stands (see [`Lob`]).
    Lob,
    /// Throwing a hook on a chain at a player who stands off (see
    /// [`Hook`]).
    Hook,
    /// Going from where it stands and coming out somewhere else (see
    /// [`Blink`]).
    Blink,
    /// Keening for the rest of the pack (see [`Keen`]).
    Keen,
    /// Going under the floor (see [`Burrow`]).
    Dive,
    /// Breaking up out of it.
    Erupt,
    /// Breathing fire (see [`Breath`]).
    Breath,
}

impl Feat {
    #[cfg(test)]
    pub const ALL: [Feat; 10] = [
        Feat::Slam,
        Feat::Spell,
        Feat::Summons,
        Feat::Lob,
        Feat::Hook,
        Feat::Blink,
        Feat::Keen,
        Feat::Dive,
        Feat::Erupt,
        Feat::Breath,
    ];
}

/// A blow on the floor whose shock runs out all round: getting behind it
/// is no help. It is answered by being out of [`Slam::radius`] when it
/// lands, by a dodge through it, by a guard or by a parry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slam {
    /// Seconds it heaves itself up first: the warning, and the time to
    /// walk clear.
    pub windup: f32,
    /// How far from its middle the shock reaches, in tiles, to the nearest
    /// side of a body.
    pub radius: f32,
    /// Its own blow's damage, multiplied by this.
    pub damage: f32,
    /// Seconds it is spent afterwards.
    pub recover: f32,
    /// Seconds after one before it can make another.
    pub wait: f32,
    /// The fire it leaves on the floor, if it does.
    pub embers: Option<Embers>,
    /// What it sounds like heaving itself up, and landing.
    pub tell: Call,
    pub sound: Call,
}

/// A fan of bolts cast at a player who stands off. It turns to follow them
/// for [`AIMING`] of the windup and then lets go the way it faces.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spell {
    /// It casts with the player at least this far off, in tiles...
    pub nearest: f32,
    /// ...and no further than this, in sight, with a clear line to them.
    pub furthest: f32,
    /// Seconds it gathers the spell first.
    pub windup: f32,
    /// How many bolts, and the angle between one and the next in radians:
    /// wide enough that no more than one can reach the player.
    pub bolts: usize,
    pub spread: f32,
    /// Each bolt's damage: its own blow's, multiplied by this.
    pub damage: f32,
    /// Tiles per second a bolt flies.
    pub speed: f32,
    /// Seconds it is spent afterwards.
    pub recover: f32,
    /// Seconds after one before it can cast another.
    pub wait: f32,
    /// What it sounds like gathering.
    pub tell: Call,
}

/// Lesser enemies called up out of the floor as its health falls: once at
/// each share in [`Summons::at`] and never again, so a fight has only so
/// many. They come up round it, bare-handed and awake, and are worth what
/// any of their kind is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Summons {
    pub kind: EnemyKind,
    /// How many come at each call.
    pub count: usize,
    /// The shares of its full health it calls at, highest first.
    pub at: &'static [f32],
    /// Seconds it takes to call them: long enough to be stopped.
    pub windup: f32,
    /// Seconds it is spent afterwards.
    pub recover: f32,
    /// What it sounds like calling, and what comes of it.
    pub tell: Call,
    pub sound: Call,
}

/// A shield carried before it. While it is up (see [`Enemy::guarding`]) a
/// blow or a shot that comes at it from within [`Guard::half_arc`] of its
/// facing is turned: only [`Guard::through`] of its damage is taken, and it
/// lands on its footing instead, [`Guard::impact`] times as hard. A turned
/// blow that empties its poise breaks the guard, and it reels wide open for
/// [`Guard::broken`] seconds. The shield is up while it makes for the
/// player and while it still follows them in its windup; it is down once
/// its facing locks, through its blow and its recovery, while it reels, and
/// before it has noticed anyone. So it is answered by breaking the guard,
/// by getting behind it, or by striking as it strikes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Guard {
    /// Radians either side of its facing that the shield covers.
    pub half_arc: f32,
    /// The share of a turned blow's damage that still gets through.
    pub through: f32,
    /// A turned blow lands on its footing this many times as hard.
    pub impact: f32,
    /// Seconds it reels once a turned blow has broken its footing.
    pub broken: f32,
    /// What a blow on the shield sounds like.
    pub sound: Call,
}

/// The way of a kind that will not stand and trade blows. Awake, it keeps
/// about [`Skirmish::ring`] tiles from the player and circles them, facing
/// them all the while. Every [`Skirmish::wait`] seconds or so it darts in at
/// its run, strikes, and whether or not the blow lands springs
/// [`Skirmish::back`] tiles straight back out of reach. A player who closes
/// with one that is circling is struck at there and then.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skirmish {
    /// Tiles from the player's middle it keeps to while it circles.
    pub ring: f32,
    /// Seconds it circles between one dart and the next; each waits up to a
    /// quarter less or more, as its own seed has it, so a nest does not
    /// come in as one.
    pub wait: f32,
    /// Tiles it springs back after its blow.
    pub back: f32,
}

/// Fire lobbed in a high arc at where the player stands as its thrower's
/// aim locks ([`AIMING`] of the windup). It is in the air for
/// [`Lob::flight`] seconds, over the heads of whatever stands between, and
/// where it comes down it bursts and leaves the floor burning (see
/// [`Lobbed`] and [`Blaze`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lob {
    /// It lobs with the player at least this far off, in tiles...
    pub nearest: f32,
    /// ...and no further than this, in sight.
    pub furthest: f32,
    /// Whether it keeps its distance to do it, backing off from whoever
    /// closes; one that does not comes on between one lob and the next.
    pub aloof: bool,
    /// Seconds it gathers the fire first.
    pub windup: f32,
    /// Seconds the gob is in the air: the time to step out from under it.
    pub flight: f32,
    /// How far from where it lands the fire reaches, in tiles, to the
    /// nearest side of a body.
    pub radius: f32,
    /// What the landing deals to whatever it lands on: its thrower's own
    /// blow, multiplied by this.
    pub damage: f32,
    /// What the burning floor deals at each beat to whatever stands on it
    /// (see [`BLAZE_BEAT`]): its thrower's blow, multiplied by this.
    pub burn: f32,
    /// Seconds the floor burns.
    pub lasts: f32,
    /// Seconds it is spent afterwards.
    pub recover: f32,
    /// Seconds after one before it can lob another.
    pub wait: f32,
    /// What it sounds like gathering, and landing.
    pub tell: Call,
    pub sound: Call,
}

/// A hook on a chain thrown at a player who stands off. It is whirled for
/// [`Hook::windup`] seconds, following the player for [`AIMING`] of that,
/// and then flies straight along its thrower's facing. It reaches the
/// player as a blow does: dodged through, it passes them by; blocked or
/// parried, it falls. If it lands it bites, and its thrower hauls them to
/// its feet at [`Hook::drag`] tiles a second (see [`Mind::Hauling`] and
/// [`Chain`]) and goes straight into its blow. One that falls, or flies its
/// length and meets nothing, leaves its thrower dragging the chain back in
/// for [`Hook::recover`] seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hook {
    /// It throws with the player at least this far off, in tiles...
    pub nearest: f32,
    /// ...and no further than this, in sight, with a clear line to them.
    pub furthest: f32,
    /// Seconds it whirls the hook first: the warning.
    pub windup: f32,
    /// Tiles per second the hook flies.
    pub speed: f32,
    /// What it deals as it bites: its thrower's own blow, multiplied by
    /// this.
    pub damage: f32,
    /// Tiles per second the hooked are hauled in.
    pub drag: f32,
    /// Seconds it is spent after a hook that caught nothing.
    pub recover: f32,
    /// Seconds after one before it can throw another.
    pub wait: f32,
    /// What it sounds like whirling, and thrown.
    pub tell: Call,
    pub sound: Call,
}

/// The trick of a kind that will not be run down or shot. When whoever it is
/// fighting comes within [`Blink::within`] tiles of it, or a shot of the
/// player's is [`BLINK_WARNING`] from reaching it, it gathers itself for
/// [`Blink::windup`] seconds and is gone, and comes out that instant
/// somewhere else: on open floor [`Blink::nearest`] to [`Blink::furthest`]
/// tiles from the one it fled, in their sight, behind their back if there is
/// room there (see [`blink_spot`]). With a shot all but on it, it goes as
/// soon as it has gathered for [`Blink::least`]. It cannot again for
/// [`Blink::wait`] seconds, which is when it is run down. A stagger in the
/// windup stops it, and one with nowhere to come out stays where it is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Blink {
    /// It goes once whoever it is fighting is this near its middle, in
    /// tiles.
    pub within: f32,
    /// Seconds it gathers itself first: the warning, and the moment to
    /// strike it.
    pub windup: f32,
    /// The least of that it makes do with when a shot of the player's is
    /// about to reach it (see [`BLINK_CLOSE`]): one loosed from so near
    /// that it has not had this long lands first.
    pub least: f32,
    /// It comes out at least this far from the one it fled, in tiles...
    pub nearest: f32,
    /// ...and no further than this.
    pub furthest: f32,
    /// Seconds it is spent where it comes out.
    pub recover: f32,
    /// Seconds after one before it can blink again.
    pub wait: f32,
    /// Its next lob, if it lobs, waits no longer than this many seconds
    /// once it is out (see [`Lob::wait`]).
    pub lob_after: f32,
    /// What it sounds like gathering itself, and coming out.
    pub tell: Call,
    pub sound: Call,
}

/// A hook that is out (see [`Hook`]), on the end of its thrower's chain.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Chain {
    /// Where the hook is: flying, or in the player once it has caught.
    pub tip: Vec2,
    /// Where it was before the last tick, for smooth rendering between
    /// ticks.
    pub prev_tip: Vec2,
    /// The way it was thrown: a unit vector on the ground.
    pub dir: Vec2,
    /// How far it has flown, in tiles.
    pub out: f32,
    /// It has bitten: the player is being hauled in.
    pub caught: bool,
    /// It has had its chance at the player (they dodged through it) and
    /// flies on without another.
    pub spent: bool,
    /// It has fallen, or let go of the player, and lies at `tip` for its
    /// thrower to drag back in.
    pub down: bool,
}

/// Seconds between one toll of a burning floor and the next (see
/// [`Blaze`]).
pub const BLAZE_BEAT: f32 = 0.5;

/// A gob of fire in the air (see [`Lob`]). The fight knows only when and
/// where it comes down; the arc between is for the eye.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lobbed {
    /// The kind that threw it, and whether that was an elite.
    pub kind: EnemyKind,
    pub elite: bool,
    /// Where it left the hand, and where it will land.
    pub from: Vec2,
    pub to: Vec2,
    /// Seconds it takes over the whole way, and how many it has flown.
    pub flight: f32,
    pub t: f32,
    /// How far the fire will reach from where it lands.
    pub radius: f32,
    /// What its landing deals, and each beat of the blaze it leaves.
    pub damage: f32,
    pub burn: f32,
    /// Seconds the floor will burn.
    pub lasts: f32,
}

/// A patch of floor on fire (see [`Lob`]). Every [`BLAZE_BEAT`] seconds
/// from when it was lit it burns whatever stands on it, the player and
/// enemies alike, bar those that no fire harms. It is no blow: nothing guards
/// against it, though armour turns its share and a dodge passes through.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Blaze {
    /// The kind that lit it.
    pub kind: EnemyKind,
    pub pos: Vec2,
    /// How far from its middle it burns, in tiles, to the nearest side of a
    /// body.
    pub radius: f32,
    /// Seconds it was lit for, and how many it has left.
    pub lasts: f32,
    pub left: f32,
    /// What it deals at each beat, and the seconds until the next.
    pub burn: f32,
    pub beat: f32,
}

/// What an enemy looses instead of striking: an arrow or a bolt.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Volley {
    pub shot: ShotKind,
    /// How far off it starts shooting, with a clear line to the player.
    pub range: f32,
    /// Tiles per second: slower than the player's own shots, so one seen
    /// coming can be stepped out of.
    pub speed: f32,
    /// Radius of the blast where a bolt lands, 0 for none.
    pub splash: f32,
}

/// How a weapon changes the way the enemy carrying it fights, against the
/// same enemy bare-handed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Arms {
    /// Its damage is multiplied by this.
    pub damage: f32,
    /// How far past touching distance its blow reaches (unused by a weapon
    /// that shoots).
    pub reach: f32,
    /// Its windup and recovery are multiplied by these.
    pub windup: f32,
    pub recover: f32,
    /// Half the width of its blow, in degrees.
    pub half_arc: f32,
    /// What it looses, if the weapon shoots.
    pub volley: Option<Volley>,
}

impl Arms {
    /// What a weapon of `kind` does for the enemy that carries it (see
    /// [`crate::weapons::WeaponDef::arms`]).
    pub fn of(kind: WeaponKind) -> Arms {
        kind.def().arms
    }

    /// `stats` as they are with this weapon in hand.
    pub fn apply(&self, mut stats: EnemyStats) -> EnemyStats {
        stats.damage *= self.damage;
        stats.reach = self.reach;
        stats.windup *= self.windup;
        stats.recover *= self.recover;
        stats.half_arc = self.half_arc * std::f32::consts::PI / 180.0;
        stats
    }
}

/// The weapon an ordinary enemy of `kind` turns up carrying on a floor at
/// `depth`, if any. Always takes one roll from `rng`, whatever the kind.
/// About a third of skeletons come bare-handed; most of the rest carry a
/// one-handed blade, axe or mace, one in seven a bow, and from the second
/// floor down a few a staff or a wand. Elites are nearly always armed, and
/// often with a greataxe.
pub fn enemy_weapon(kind: EnemyKind, elite: bool, depth: u32, rng: &mut Rng) -> Option<WeaponKind> {
    // Bare hands first, then every weapon by its row's weights.
    let mut weights = [if elite { 5.0 } else { 32.0 }; WeaponKind::ALL.len() + 1];
    for (w, weapon) in weights[1..].iter_mut().zip(WeaponKind::ALL) {
        let spawn = weapon.def().spawn;
        *w = match (depth >= spawn.from_depth, elite) {
            (false, _) => 0.0,
            (true, true) => spawn.elite,
            (true, false) => spawn.ordinary,
        };
    }
    let rolled = rng
        .weighted(&weights)
        .checked_sub(1)
        .map(|i| WeaponKind::ALL[i]);
    if kind.can_wield() { rolled } else { None }
}

/// An enemy's stats at `depth` (1 is the first floor). Elites are tougher,
/// hit harder and keep their feet better. Poise does not grow with depth.
pub fn enemy_stats(kind: EnemyKind, elite: bool, depth: u32) -> EnemyStats {
    let mut s = kind.base();
    let deeper = depth.saturating_sub(1) as f32;
    s.max_health *= 1.0 + HEALTH_DEPTH * deeper;
    s.damage *= 1.0 + DAMAGE_DEPTH * deeper;
    if elite {
        s.max_health *= 2.2;
        s.damage *= 1.4;
        s.radius *= 1.1;
        s.poise *= ELITE_POISE;
    }
    s
}

/// The chance that an ordinary enemy at `depth` is an elite.
pub fn elite_chance(depth: u32) -> f32 {
    (0.04 + 0.02 * depth as f32).min(0.35)
}

/// A boss going back to where it waits (see [`Mind::Returning`]) makes for
/// it this many times as fast as it runs.
pub const LAIR_HASTE: f32 = 2.0;
/// Once there it mends this share of its full health a second.
pub const LAIR_MEND: f32 = 0.5;
/// One that has not got there this many seconds after it turned for it is
/// put there.
pub const LAIR_RETURN_LIMIT: f32 = 6.0;
/// A player out of its room for less than this many seconds is not yet let
/// go: a dodge over the threshold and back costs them nothing.
pub const LAIR_GRACE: f32 = 1.5;

/// What an enemy is doing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mind {
    /// Has not noticed the player.
    Idle,
    /// Closing in.
    Chasing,
    /// Committed to a blow that lands when `t` reaches its windup.
    WindingUp { t: f32 },
    /// Catching its breath after a blow.
    Recovering { t: f32 },
    /// Gathering itself for a charge (see [`Charge`]), which starts when
    /// `t` reaches the charge's `brace`.
    Bracing { t: f32 },
    /// Charging along its facing; `gone` is how far it has come, in tiles.
    Charging { gone: f32 },
    /// Working up to a [`Feat`], which comes off when `t` reaches its
    /// windup.
    Performing { feat: Feat, t: f32 },
    /// Its poise broken or its blow parried: reeling, open to harder blows,
    /// until `t` reaches `length`. Then its poise is whole again and it
    /// goes back to the chase. While the player wears Cruel, `t` runs the
    /// slower for it, but not in a sub-boss or a boss.
    Staggered { t: f32, length: f32 },
    /// Its hook is out (see [`Hook`] and [`Enemy::chain`]), flying or
    /// hauling the player in; `t` is how long it has been.
    Hauling { t: f32 },
    /// Breathing fire (see [`Breath`]) until `t` reaches its `lasts`.
    Breathing { t: f32 },
    /// Under the floor and making for the player (see [`Burrow`]); `t` is
    /// how long it has been. Only one in [`Combat::under`] is ever here.
    Tunnelling { t: f32 },
    /// The player has been out of its lair for [`LAIR_GRACE`] (see [`Lair`]):
    /// it has let them go and is making for where it waits, in haste (see [`LAIR_HASTE`]), and once
    /// there it mends (see [`LAIR_MEND`]) until it is whole, and then waits
    /// as one that never noticed them. Nothing harms it meanwhile, and it
    /// heeds nobody, the player come back or not. Only a floor's boss is
    /// ever here. `t` is the seconds since it turned for home.
    Returning { t: f32 },
    /// Slain, and about to burst (see [`Burst`]) when `t` reaches its fuse.
    /// Only a kind that bursts is ever here; once it has, it is dying.
    Swelling { t: f32 },
    /// Slain; removed when `t` reaches [`DEATH_TIME`].
    Dying { t: f32 },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Enemy {
    pub kind: EnemyKind,
    pub elite: bool,
    pub stats: EnemyStats,
    pub pos: Vec2,
    /// Position before the last tick, for smooth rendering between ticks.
    pub prev_pos: Vec2,
    /// Radians, same convention as the player: 0 faces north, positive turns east.
    pub yaw: f32,
    pub health: f32,
    pub mind: Mind,
    /// Seconds of hurt flash left.
    pub hurt: f32,
    /// Fixed when the floor is populated: what it drops is rolled from this,
    /// so the loot does not depend on the order enemies fall in.
    pub loot_seed: u64,
    /// What is left of its footing. A blow's impact wears it down; at 0 it
    /// staggers (see [`Mind::Staggered`]).
    pub poise: f32,
    /// Seconds since it was last hit. Poise starts coming back once this
    /// passes [`POISE_DELAY`].
    pub since_hit: f32,
    /// How far knockback still has to carry it, in tiles.
    pub knock: Vec2,
    /// Seconds left to carry it there, easing out.
    pub knock_left: f32,
    /// The weapon it carries, if any (see [`Enemy::wielding`]). Its stats
    /// already count it.
    pub weapon: Option<WeaponKind>,
    /// Whether it is running the player down (see [`RUN_FROM`]) and not at
    /// its fighting pace.
    pub running: bool,
    /// Seconds until it can charge again (see [`Charge::wait`]).
    pub charge_wait: f32,
    /// Seconds until it can spring aside from a shot again (see
    /// [`EnemyKind::sidestep`]).
    pub sidestep_wait: f32,
    /// Its charge has had its chance at the player (they dodged through
    /// it) and carries on without another.
    pub spent: bool,
    /// It has just noticed the player, or been struck unawares, and has yet
    /// to rouse those near it (see [`ALARM`]).
    pub alarm: bool,
    /// The last piercing shots to pass through it (see [`Shot::pierce`]),
    /// the latest first, which do not strike it again; 0 for none.
    /// shortcut: a ninth in it at once has the first strike again; no bow
    /// looses more than a Volley's five together.
    pub pierced: [u32; 8],
    /// The floor it was made for (see [`enemy_stats`]).
    pub depth: u32,
    /// Seconds until it can slam the floor again (see [`Slam::wait`]).
    pub slam_wait: f32,
    /// Seconds until it can cast again (see [`Spell::wait`]).
    pub spell_wait: f32,
    /// How many times it has called others up (see [`Summons::at`]).
    pub called: usize,
    /// What it is recovering from, if that was a feat and not a blow.
    pub after: Option<Feat>,
    /// Seconds it still has to climb out of the floor, having been called
    /// up (see [`RISE_TIME`]).
    pub rising: f32,
    /// The ally of the player's it is after, by [`allies::Ally::id`], and
    /// not the player.
    pub quarrel: Option<u32>,
    /// What the blows of this tick did to it, if any reached it. For the eye
    /// alone (see [`crate::particles`]): the fight never reads it.
    pub wound: Option<Wound>,
    /// What is still at work on it from blows already landed (see
    /// [`crate::poison`]).
    pub ails: crate::poison::Ails,
    /// Seconds more it cannot find the player for the smoke in its eyes
    /// (see [`crate::smoke`]).
    pub lost: f32,
    /// Seconds left of the jolt of a blow its shield turned (see
    /// [`Guard`]). For the eye alone.
    pub blocked: f32,
    /// Seconds until it next darts in (see [`Skirmish::wait`]).
    pub dart_wait: f32,
    /// Which way round the player it is circling just now, 1 or -1, and 0
    /// while it is not circling (see [`Enemy::circling`]).
    pub sidle: f32,
    /// Seconds until it can lob again (see [`Lob::wait`]).
    pub lob_wait: f32,
    /// Seconds until it can throw its hook again (see [`Hook::wait`]).
    pub hook_wait: f32,
    /// Its hook, while that is out (see [`Mind::Hauling`]).
    pub chain: Option<Chain>,
    /// Seconds until it can blink again (see [`Blink::wait`]).
    pub blink_wait: f32,
    /// How many times it has blinked: where it comes out next is picked by
    /// this and its seed.
    pub blinked: u32,
    /// Seconds until she can keen again (see [`Keen::wait`]).
    pub keen_wait: f32,
    /// Seconds until it can go under the floor again (see
    /// [`Burrow::wait`]).
    pub burrow_wait: f32,
    /// Seconds until it can breathe fire again (see [`Breath::wait`]).
    pub breath_wait: f32,
    /// Seconds it is still quickened for, having heard a mourner (see
    /// [`Keen`]).
    pub quickened: f32,
    /// Its next blow is the one it has lain in wait for (see [`Ambush`]).
    pub sprung: bool,
    /// The ways it has of striking beside its plain blow: its kind's own
    /// once it has been [`Enemy::practised`], and none before.
    pub strikes: &'static [Strike],
    /// Which of them its next blow is, or the one it is at: `None` for the
    /// plain one.
    pub manner: Option<Manner>,
    /// Which of them it is getting over, while it is getting over a blow.
    pub struck: Option<Manner>,
    /// How many blows it has struck: what it settles the next one by.
    pub blows: u32,
    /// It is a floor's boss and the player is out of its room (see
    /// [`Lair`]): nothing harms it. Told afresh at every tick.
    pub warded: bool,
    // The Necromancer's.
    /// Seconds a Death Mark has left on it (see [`Skill::DeathMark`]); 0
    /// for none.
    pub marked: f32,
    /// The mark was put on it just now by a rule, and any other enemy's
    /// goes (see [`Combat::settle_marks`]).
    pub fresh_mark: bool,
    /// Seconds it is still Chilled for: slow to move and to strike (see
    /// [`rules::CHILL`]).
    pub chilled: f32,
    // The Monk's.
    /// What it takes if what a Palm Strike drove it into stops it short
    /// (see [`Skill::PalmStrike`]); 0 when it is not being driven.
    pub hurled: f32,
}

/// Seconds the jolt of a blow on a shield shows for (see
/// [`Enemy::blocked`]).
pub const BLOCKED_TIME: f32 = 0.2;

/// The way a blow drove an enemy, and how much of its full health it took,
/// 0 to 1: that of all of them where one tick brought several.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wound {
    pub dir: Vec2,
    pub share: f32,
}

impl Enemy {
    /// What it is called, elite or not. What a skeleton shoots with names
    /// it: the player fights these differently.
    pub fn name(&self) -> &'static str {
        let shoots = self.weapon.and_then(|w| w.def().enemy_title);
        shoots
            .filter(|_| self.kind == EnemyKind::Skeleton)
            .unwrap_or(self.kind.def().name)
    }

    pub fn new(kind: EnemyKind, elite: bool, depth: u32, pos: Vec2) -> Self {
        let stats = enemy_stats(kind, elite, depth);
        Self {
            kind,
            elite,
            stats,
            pos,
            prev_pos: pos,
            yaw: 0.0,
            health: stats.max_health,
            mind: Mind::Idle,
            hurt: 0.0,
            loot_seed: 0,
            poise: stats.poise,
            since_hit: 0.0,
            knock: Vec2::ZERO,
            knock_left: 0.0,
            weapon: None,
            running: false,
            charge_wait: 0.0,
            sidestep_wait: 0.0,
            spent: false,
            alarm: false,
            pierced: [0; 8],
            depth,
            slam_wait: 0.0,
            spell_wait: 0.0,
            called: 0,
            after: None,
            rising: 0.0,
            quarrel: None,
            wound: None,
            ails: crate::poison::Ails::default(),
            lost: 0.0,
            blocked: 0.0,
            dart_wait: 0.0,
            sidle: 0.0,
            lob_wait: 0.0,
            hook_wait: 0.0,
            chain: None,
            blink_wait: 0.0,
            blinked: 0,
            keen_wait: 0.0,
            burrow_wait: 0.0,
            breath_wait: 0.0,
            quickened: 0.0,
            sprung: false,
            strikes: &[],
            manner: None,
            struck: None,
            blows: 0,
            warded: false,
            // The Necromancer's.
            marked: 0.0,
            fresh_mark: false,
            chilled: 0.0,
            // The Monk's.
            hurled: 0.0,
        }
    }

    /// Whether its shield is up (see [`Guard`]): it has one, is on its
    /// feet and awake, and is making for the player or still following
    /// them in its windup.
    pub fn guarding(&self) -> bool {
        self.kind.guard().is_some()
            && self.rising <= 0.0
            && match self.mind {
                Mind::Chasing => true,
                Mind::WindingUp { .. } => !self.committed(),
                _ => false,
            }
    }

    /// Whether its shield, `guard`, turns a blow that drives it along
    /// `dir`: the shield is up and the blow comes from within its arc.
    fn turns(&self, guard: &Guard, dir: Vec2) -> bool {
        self.guarding()
            && dir
                .try_normalize()
                .is_some_and(|d| self.facing().dot(-d) >= guard.half_arc.cos() - 1e-5)
    }

    /// Its share, 0 to 1, of the way between the shortest and the longest
    /// that one of its kind may wait: its own for life, from its seed, so
    /// that a pack roused together does not act as one.
    fn own_share(&self) -> f32 {
        (self.loot_seed % 997) as f32 / 997.0
    }

    /// Seconds one that skirmishes waits before its next dart (see
    /// [`Skirmish::wait`]): a quarter less or more, as its seed has it.
    fn dart_after(&self, skirmish: Skirmish) -> f32 {
        skirmish.wait * (0.75 + 0.5 * self.own_share())
    }

    /// Which way round the player it is circling, 1 or -1, while it is
    /// (see [`Skirmish`]). It faces the player all the while.
    pub fn circling(&self) -> Option<f32> {
        (self.mind == Mind::Chasing && self.sidle != 0.0).then_some(self.sidle)
    }

    /// How far through working up to a feat it is, 0 to 1, and which (see
    /// [`Mind::Performing`]).
    pub fn feat_progress(&self) -> Option<(Feat, f32)> {
        match self.mind {
            Mind::Performing { feat, t } => {
                let windup = self.kind.feat_windup(feat).unwrap_or(1.0);
                Some((feat, (t / windup).clamp(0.0, 1.0)))
            }
            _ => None,
        }
    }

    /// Whether its health has fallen to where it next calls others up.
    fn calls_now(&self) -> bool {
        self.kind.summons().is_some_and(|s| {
            s.at.get(self.called)
                .is_some_and(|&share| self.health <= share * self.stats.max_health)
        })
    }

    /// Counts every call its health has already fallen past as made: for
    /// one brought back from a save, whose called are brought back too.
    pub fn count_calls(&mut self) {
        while self.calls_now() {
            self.called += 1;
        }
    }

    /// Everything it could ever call up, in the order it calls them, each
    /// standing where it does. They are the same every time: their loot
    /// seeds come from its own.
    pub fn could_call(&self) -> Vec<Enemy> {
        let Some(s) = self.kind.summons() else {
            return Vec::new();
        };
        (0..(s.at.len() * s.count) as u32)
            .map(|nth| Enemy {
                loot_seed: Rng::for_floor(self.loot_seed, nth, CALL_SALT).next_u64(),
                ..Enemy::new(s.kind, false, self.depth, self.pos)
            })
            .collect()
    }

    /// The feat it is spent after, and how many seconds ago that came off
    /// (see [`Enemy::after`]): it is spent from then for the feat's own
    /// `recover`.
    pub fn since_feat(&self) -> Option<(Feat, f32)> {
        match (self.mind, self.after) {
            (Mind::Recovering { t }, Some(feat)) => {
                let recover = self.kind.feat_recover(feat)?;
                Some((feat, t - (self.stats.recover - recover)))
            }
            _ => None,
        }
    }

    /// It has done `feat` and is spent for `recover` seconds.
    fn end_feat(&mut self, feat: Feat, recover: f32) {
        if self.is_alive() && !self.is_staggered() {
            self.after = Some(feat);
            self.mind = Mind::Recovering {
                t: self.stats.recover - recover,
            };
        }
    }

    /// This enemy carrying `weapon`: its stats become what the weapon makes
    /// of them (see [`Arms`]). A kind that does not use weapons (see
    /// [`EnemyKind::can_wield`]), or one already armed, is left as it is.
    pub fn wielding(mut self, weapon: WeaponKind) -> Self {
        if self.kind.can_wield() && self.weapon.is_none() {
            self.weapon = Some(weapon);
            self.stats = Arms::of(weapon).apply(self.stats);
        }
        self
    }

    /// What it looses instead of striking, if it carries a weapon that
    /// shoots.
    pub fn volley(&self) -> Option<Volley> {
        self.weapon.and_then(|w| Arms::of(w).volley)
    }

    /// The share of its windup it spends turning to follow the player:
    /// [`TRACKING`] for a blow, [`AIMING`] for a shot.
    pub fn tracking(&self) -> f32 {
        if self.volley().is_some() {
            AIMING
        } else {
            TRACKING
        }
    }

    /// The way it faces, as a unit vector on the ground.
    pub fn facing(&self) -> Vec2 {
        Vec2::new(self.yaw.sin(), -self.yaw.cos())
    }

    /// Whether its facing is locked for the blow or shot it is winding up:
    /// past [`Enemy::tracking`] of the windup it no longer turns to follow
    /// the player.
    pub fn committed(&self) -> bool {
        self.windup_progress().is_some_and(|p| p >= self.tracking())
    }

    /// Whether it is reeling (see [`Mind::Staggered`]).
    pub fn is_staggered(&self) -> bool {
        matches!(self.mind, Mind::Staggered { .. })
    }

    /// Seconds it reels when its poise breaks, by tier.
    pub fn stagger_time(&self) -> f32 {
        if self.kind.is_boss_tier() {
            BOSS_STAGGER
        } else if self.elite {
            ELITE_STAGGER
        } else {
            STAGGER
        }
    }

    /// Whatever it was doing stops and it reels for `length` seconds.
    fn stagger(&mut self, length: f32, events: &mut Vec<Event>) {
        self.poise = 0.0;
        self.mind = Mind::Staggered { t: 0.0, length };
        events.push(Event::EnemyStaggered {
            kind: self.kind,
            pos: self.pos,
        });
    }

    /// Starts knockback of `push` tiles, added to whatever is still carrying
    /// it. A sub-boss or boss is never moved.
    fn shove(&mut self, push: Vec2) {
        if self.kind.is_boss_tier() || !push.is_finite() || push == Vec2::ZERO {
            return;
        }
        self.knock += push;
        self.knock_left = KNOCK_TIME;
    }

    /// Still fighting (a dying body is not, nor one about to burst).
    pub fn is_alive(&self) -> bool {
        !matches!(self.mind, Mind::Dying { .. } | Mind::Swelling { .. })
    }

    /// Whether it lives and has the player in mind.
    pub fn is_after_the_player(&self) -> bool {
        self.is_alive() && self.mind != Mind::Idle && !self.is_returning()
    }

    /// Whether it has let the player go and is on its way back to where it
    /// waits, or there and mending (see [`Mind::Returning`]).
    pub fn is_returning(&self) -> bool {
        matches!(self.mind, Mind::Returning { .. })
    }

    /// Whether nothing harms it: a floor's boss that has let the player go
    /// and is not yet whole, or whose room the player is out of. A blow
    /// that reaches it does nothing to it (see [`Event::Unharmed`]), no
    /// poison takes on it, and a War Cry does not shake it.
    pub fn is_beyond_harm(&self) -> bool {
        self.is_returning() || self.warded
    }

    /// How many times its health alone says it has called others up, were
    /// it never to have been made whole again (see [`Enemy::count_calls`]).
    pub fn calls_by_health(&self) -> usize {
        let mut as_new = self.clone();
        as_new.called = 0;
        as_new.count_calls();
        as_new.called
    }

    /// It loses the player for `seconds` (see [`Enemy::lost`]), whatever it
    /// was about to do to them. One already reeling finishes that first.
    pub fn lose(&mut self, seconds: f32) {
        if self.is_returning() {
            return;
        }
        self.lost = seconds;
        self.alarm = false;
        self.running = false;
        self.spent = false;
        if !self.is_staggered() {
            self.mind = Mind::Idle;
        }
    }

    /// It lets the player go, whatever it was at, and turns for where it
    /// waits (see [`Mind::Returning`]). What ailed it is gone.
    fn withdraw(&mut self, events: &mut Vec<Event>) {
        self.mind = Mind::Returning { t: 0.0 };
        self.alarm = false;
        self.spent = false;
        self.after = None;
        self.quarrel = None;
        self.lost = 0.0;
        self.knock = Vec2::ZERO;
        self.knock_left = 0.0;
        self.ails = crate::poison::Ails::default();
        events.push(Event::EnemyWithdrew {
            kind: self.kind,
            pos: self.pos,
        });
    }

    /// Its health is gone: it falls, or swells to burst if it is of a kind
    /// that does, and is announced dead.
    pub fn fall(&mut self, events: &mut Vec<Event>) {
        self.health = 0.0;
        self.mind = match self.kind.burst() {
            Some(_) => Mind::Swelling { t: 0.0 },
            None => Mind::Dying { t: 0.0 },
        };
        events.push(Event::EnemyDied {
            kind: self.kind,
            elite: self.elite,
            pos: self.pos,
            loot_seed: self.loot_seed,
        });
    }

    /// How far it is through swelling up to burst, 0 to 1, or `None` when
    /// it is not (see [`Mind::Swelling`]).
    pub fn swell_progress(&self) -> Option<f32> {
        match (self.mind, self.kind.burst()) {
            (Mind::Swelling { t }, Some(burst)) => Some((t / burst.fuse).clamp(0.0, 1.0)),
            _ => None,
        }
    }

    /// How far through its blow it is, 0 to 1, or `None` when not swinging.
    pub fn windup_progress(&self) -> Option<f32> {
        match self.mind {
            Mind::WindingUp { t } => Some((t / self.blow().windup).clamp(0.0, 1.0)),
            _ => None,
        }
    }

    /// How far through gathering itself for a charge it is, 0 to 1, or
    /// `None` when it is not (see [`Mind::Bracing`]).
    pub fn brace_progress(&self) -> Option<f32> {
        match (self.mind, self.kind.charge()) {
            (Mind::Bracing { t }, Some(charge)) => Some((t / charge.brace).clamp(0.0, 1.0)),
            _ => None,
        }
    }

    /// Tiles per second it is making for the player at: its run or its
    /// fighting pace (see [`Enemy::running`]).
    pub fn pace(&self) -> f32 {
        if self.running {
            self.stats.run.max(self.stats.speed)
        } else {
            self.stats.speed
        }
    }

    /// Wakes it to the chase. A pack roused together does not charge as
    /// one: each holds its charge back a little, as its own seed has it.
    fn rouse(&mut self) {
        self.mind = Mind::Chasing;
        let own = self.own_share();
        self.charge_wait = own * CHARGE_STAGGER;
        // It has to have seen them a moment before it throws anything.
        self.lob_wait = self.lob_wait.max(FIRST_THROW + own * CHARGE_STAGGER);
        self.hook_wait = self.hook_wait.max(FIRST_THROW + own * CHARGE_STAGGER);
        for wait in [
            &mut self.keen_wait,
            &mut self.burrow_wait,
            &mut self.breath_wait,
        ] {
            *wait = wait.max(FIRST_THROW + own * CHARGE_STAGGER);
        }
        if let Some(skirmish) = self.kind.skirmish() {
            self.dart_wait = self.dart_after(skirmish) * (0.3 + 0.7 * own);
        }
    }

    /// One that skirmishes has struck at whoever stands `offset` from it,
    /// and springs straight back from them whether the blow landed or not
    /// (see [`Skirmish::back`]), unless that blow was its undoing. It is
    /// told as a spring aside is.
    fn spring_back(&mut self, offset: Vec2, events: &mut Vec<Event>) {
        let Some(skirmish) = self.kind.skirmish() else {
            return;
        };
        if !self.is_alive() || self.is_staggered() {
            return;
        }
        let away = (-offset).try_normalize().unwrap_or(-self.facing());
        self.shove(away * skirmish.back);
        self.dart_wait = self.dart_after(skirmish);
        events.push(Event::EnemySidestepped {
            kind: self.kind,
            pos: self.pos,
        });
    }

    /// Its charge is over, however it ended: it is spent for
    /// [`Charge::recover`] (unless something has already thrown it off
    /// balance or killed it) and cannot make another for [`Charge::wait`].
    fn end_charge(&mut self, charge: Charge) {
        self.spent = false;
        self.charge_wait = charge.wait;
        if self.is_alive() && !self.is_staggered() {
            // A recovery that starts early runs that much longer.
            self.mind = Mind::Recovering {
                t: self.stats.recover - charge.recover,
            };
        }
    }

    pub(crate) fn face(&mut self, dir: Vec2) {
        if dir.length_squared() > 1e-8 {
            self.yaw = dir.x.atan2(-dir.y);
        }
    }

    /// Its blow was parried (see [`Outcome::Parried`]). An ordinary enemy or
    /// an elite is thrown off balance outright, for [`PARRY_STAGGER`]; a
    /// sub-boss or boss loses [`PARRY_POISE`] and staggers only if that
    /// breaks it.
    fn parried(&mut self, events: &mut Vec<Event>) {
        if !self.is_alive() || self.is_staggered() {
            return;
        }
        self.since_hit = 0.0;
        if self.kind.is_boss_tier() {
            self.poise -= PARRY_POISE;
            if self.poise <= 0.0 {
                self.stagger(self.stagger_time(), events);
            }
        } else {
            self.stagger(PARRY_STAGGER, events);
        }
    }

    /// Its blow passed through the player's dodge, and Feint makes `share`
    /// of a parry's work of that: it comes off the footing of an ordinary
    /// enemy or an elite as that share of all it has, for a parry takes it
    /// all, and off a sub-boss's or a boss's as that share of
    /// [`PARRY_POISE`]. If that breaks it, it reels as from any blow. One
    /// already reeling, or beyond harm, is left as it is.
    fn feinted(&mut self, share: f32, events: &mut Vec<Event>) {
        if !self.is_alive() || self.is_staggered() || self.is_beyond_harm() {
            return;
        }
        self.since_hit = 0.0;
        self.poise -= share
            * if self.kind.is_boss_tier() {
                PARRY_POISE
            } else {
                self.stats.poise
            };
        if self.poise <= 0.0 {
            self.stagger(self.stagger_time(), events);
        }
        events.push(Event::Proc {
            enchant: Enchant::Feint,
        });
    }

    /// A War Cry reached it. An ordinary enemy or an elite reels for
    /// [`WAR_CRY_STAGGER`], whatever it was doing; a sub-boss or boss loses
    /// [`WAR_CRY_POISE`] and staggers only if that breaks it. One already
    /// reeling is left as it is. One that had not noticed the player has
    /// now, and those near it will hear of it.
    fn cowed(&mut self, events: &mut Vec<Event>) {
        if !self.is_alive() || self.is_staggered() || self.is_beyond_harm() {
            return;
        }
        let unawares = self.mind == Mind::Idle;
        self.alarm |= unawares;
        self.since_hit = 0.0;
        if self.kind.is_boss_tier() {
            if unawares {
                self.rouse();
            }
            self.poise -= WAR_CRY_POISE;
            if self.poise <= 0.0 {
                self.stagger(self.stagger_time(), events);
            }
        } else {
            self.stagger(WAR_CRY_STAGGER, events);
        }
    }
}

/// A chest standing on the floor. Solid, open or shut.
#[derive(Debug, Clone, PartialEq)]
pub struct Chest {
    /// Its centre, in the middle of its tile.
    pub pos: Vec2,
    /// The tile it stands on.
    pub tile: (i32, i32),
    /// The way its front faces, as for enemies: 0 is north, positive turns
    /// east. See [`chest_facing`].
    pub yaw: f32,
    /// Seconds since it was opened, or `None` while it is still shut.
    pub opened: Option<f32>,
    /// Fixed when the floor is populated: what it holds is rolled from this,
    /// whatever order chests are opened in.
    pub loot_seed: u64,
}

impl Chest {
    /// A shut chest in the middle of `tile`.
    pub fn new(tile: (i32, i32), loot_seed: u64) -> Self {
        Self {
            pos: tile_centre(tile),
            tile,
            yaw: 0.0,
            opened: None,
            loot_seed,
        }
    }

    pub fn is_open(&self) -> bool {
        self.opened.is_some()
    }

    /// How far its lid has swung back, 0 (shut) to 1 (thrown right back).
    pub fn open_amount(&self) -> f32 {
        self.opened
            .map_or(0.0, |t| (t / CHEST_OPEN_TIME).clamp(0.0, 1.0))
    }

    /// Opens it. Returns false, changing nothing, if it was open already.
    pub fn open(&mut self) -> bool {
        if self.is_open() {
            return false;
        }
        self.opened = Some(0.0);
        true
    }
}

/// The way a chest on `tile` should face: out over the longest run of open
/// floor beside it, and with its back to a wall where it can, so its lid
/// opens towards the room and not into the stone.
pub fn chest_facing(grid: &impl TileGrid, tile: (i32, i32)) -> f32 {
    use std::f32::consts::FRAC_PI_2;
    /// How far ahead open floor is counted.
    const LOOK: i32 = 4;
    // North, east, south, west: each a quarter turn on from the last.
    let ways = [(0, -1), (1, 0), (0, 1), (-1, 0)];
    let score = |(dx, dy): (i32, i32)| {
        let open = (1..=LOOK)
            .take_while(|&n| !grid.blocks(tile.0 + dx * n, tile.1 + dy * n))
            .count() as i32;
        if open == 0 {
            return -1;
        }
        2 * open + i32::from(grid.blocks(tile.0 - dx, tile.1 - dy))
    };
    let mut best = 0;
    for (i, &way) in ways.iter().enumerate() {
        if score(way) > score(ways[best]) {
            best = i;
        }
    }
    best as f32 * FRAC_PI_2
}

/// How a weapon attacks (spec 4.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Attack {
    /// A swing that hits what is in reach and in front.
    Melee,
    /// Looses an arrow.
    Ranged,
    /// Casts a bolt, for mana.
    Magic,
}

/// The weapon in the player's hand, as combat sees it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Weapon {
    pub attack: Attack,
    pub damage: f32,
    /// Melee: reach from the player's centre to the edge of the target.
    pub reach: f32,
    /// Melee: half the width of the swing, in radians either side of straight ahead.
    pub half_arc: f32,
    /// Seconds from starting an attack to it landing, or the shot leaving.
    pub windup: f32,
    /// Seconds after that before the next attack can start.
    pub recover: f32,
    /// Tiles an ordinary enemy is pushed back by a hit.
    pub knockback: f32,
    /// How hard a hit lands against an enemy's footing (see [`Blow`]).
    pub impact: f32,
    /// Ranged and magic: the shot's speed in tiles per second.
    pub shot_speed: f32,
    /// Ranged and magic: how far the shot flies before it is spent.
    pub shot_range: f32,
    /// Magic: radius of the blast where the bolt lands, 0 for none.
    pub splash: f32,
    /// Magic: mana spent per cast.
    pub mana_cost: f32,
}

/// The starting sword.
pub const SWORD: Weapon = Weapon {
    damage: 14.0,
    ..WeaponKind::Sword.def().handling
};

/// Bare hands: short, quick and weak.
pub const FISTS: Weapon = Weapon {
    damage: 1.5,
    reach: 0.85,
    windup: 0.1,
    recover: 0.25,
    knockback: 0.1,
    impact: 4.0,
    ..SWORD
};

impl Weapon {
    /// How a weapon of `kind` handles, dealing `damage` per hit. Damage comes
    /// from the item; everything else from the kind of weapon it is.
    pub fn of(kind: WeaponKind, damage: f32) -> Weapon {
        Weapon {
            damage,
            ..kind.def().handling
        }
    }
}

impl Weapon {
    /// The blow a swing of `stroke` with this weapon deals to an enemy it
    /// drives along `dir`: the weapon's damage, knockback and impact, each
    /// scaled by the stroke.
    pub fn blow(&self, stroke: Stroke, dir: Vec2) -> Blow {
        Blow {
            damage: self.damage * stroke.damage(),
            dir,
            knockback: self.knockback * stroke.knockback(),
            impact: self.impact * stroke.impact(),
        }
    }
}

/// What kind of thing is flying.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShotKind {
    Arrow,
    Bolt,
    /// The Swashbuckler's flintlock's (see [`crate::flintlock`]).
    Bullet,
    /// A dart trap's (see [`crate::traps`]).
    Dart,
}

/// Whose shot it is, and so what it can hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Side {
    /// The player's: it strikes enemies.
    #[default]
    Player,
    /// An enemy's: it strikes the player and flies past other enemies.
    Enemy,
    /// A trap's, and so nobody's: it strikes whoever is first in its way.
    Trap,
}

/// Whose blow the player takes, for telling what slew them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slayer {
    /// By its [`Enemy::name`].
    Enemy {
        name: &'static str,
        elite: bool,
    },
    DartTrap,
    SpikeTrap,
    FlameJet,
    GasVent,
    BurningGround,
}

impl Slayer {
    fn of(enemy: &Enemy) -> Self {
        Self::Enemy {
            name: enemy.name(),
            elite: enemy.elite,
        }
    }
}

impl std::fmt::Display for Slayer {
    /// As a list says it: "Elite Ghoul".
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Enemy { name, elite } => {
                let elite = if *elite { "Elite " } else { "" };
                write!(f, "{elite}{name}")
            }
            Self::DartTrap => f.write_str("Dart trap"),
            Self::SpikeTrap => f.write_str("Spike trap"),
            Self::FlameJet => f.write_str("Flame jet"),
            Self::GasVent => f.write_str("Gas vent"),
            Self::BurningGround => f.write_str("Burning ground"),
        }
    }
}

/// An arrow or a bolt in flight. Shots fly level, along the ground plane.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shot {
    pub kind: ShotKind,
    pub side: Side,
    /// An enemy's shot, or a trap's, that has flown through the player's
    /// dodge: it can no longer hit them. Or an arrow of the player's that
    /// has flown on past one it killed ([`Twist::CarryThrough`]).
    pub passed: bool,
    pub pos: Vec2,
    /// Position before the last tick, for smooth rendering between ticks.
    pub prev_pos: Vec2,
    /// Unit direction of flight.
    pub dir: Vec2,
    pub speed: f32,
    pub damage: f32,
    pub knockback: f32,
    /// How hard it lands (see [`Blow`]).
    pub impact: f32,
    /// Blast radius on landing, 0 for none.
    pub splash: f32,
    /// Tiles it can still fly.
    pub left: f32,
    /// 0 for a shot that is spent on the first thing it strikes. Otherwise
    /// it flies on through every enemy in its way, striking each once, and
    /// this is its own number, which each enemy it strikes keeps
    /// ([`Enemy::pierced`]). Walls, chests and props still stop it.
    pub pierce: u32,
    /// An ordinary shot of the weapon its bearer has made their own, which
    /// by striking an enemy may hurry the Master Stroke
    /// ([`Fighter::hurry_master_stroke`]).
    pub practised: bool,
    /// The skill that loosed it, if one did.
    pub skill: Option<Skill>,
    /// Loosed by a rule and not by the player's own hand
    /// ([`rules::Does::Loose`]): nothing it does sets off another.
    pub unbidden: bool,
    /// On its way back to the player ([`crate::relics::Relic::Homeward`]).
    pub homeward: bool,
    /// Whom a death by it is put down to. `None` for one the player loosed.
    pub by: Option<Slayer>,
}

impl Shot {
    /// Whether, flying on as it is, it passes within `near` tiles of `p`
    /// before it is spent.
    fn passes(&self, p: Vec2, near: f32) -> bool {
        let to = p - self.pos;
        let along = to.dot(self.dir);
        along > 0.0 && along <= self.left + near && (to - self.dir * along).length() <= near
    }
}

// ----- the player's kit: stamina, the chain, the heavy, the dodge, the guard ---

/// The player's stamina when rested.
pub const MAX_STAMINA: f32 = 80.0;
/// Stamina regained each second once rested; half that while guarding,
/// none while a melee swing is under way.
pub const STAMINA_REGEN: f32 = 19.0;
/// Seconds after the last spend before stamina starts coming back.
pub const STAMINA_DELAY: f32 = 0.6;
/// Stamina sprinting costs each second.
pub const SPRINT_COST: f32 = 12.0;
/// Stamina it takes to start sprinting; once going, it runs to empty.
pub const SPRINT_MIN: f32 = 10.0;
/// Stamina a dodge costs.
pub const DODGE_COST: f32 = 25.0;
/// ...and this many times that in a Winterhem.
pub const HEM_COST: f32 = 1.2;
/// Stamina a heavy swing costs, paid as it is loosed.
pub const HEAVY_COST: f32 = 28.0;
/// Stamina a light melee swing costs, paid as it starts; on less it still swings.
pub const LIGHT_COST: f32 = 6.0;
/// Stamina the chain's finisher costs, in place of a light's.
pub const FINISHER_COST: f32 = 12.0;
/// Stamina an arrow costs, paid as the draw starts; on less it is still
/// drawn and loosed. A dozen in a row empty a starting Ranger.
pub const ARROW_COST: f32 = 7.0;
/// A bow drawn on less stamina than an arrow costs takes this many times as
/// long to draw: a winded arm. However quick the bow, the bar sets how many
/// arrows can be loosed in a rush before the archer has to stop and breathe.
pub const WINDED_DRAW: f32 = 2.0;
/// A blocked blow costs this much stamina for each point of its damage...
pub const BLOCK_COST: f32 = 1.35;
/// ...and never less than this.
pub const BLOCK_COST_MIN: f32 = 9.0;

/// Seconds after a swing's recovery in which a press carries the chain on.
pub const CHAIN_WINDOW: f32 = 0.35;
/// A press made during a swing is kept for this many seconds, so one made
/// just before the swing ends starts the next.
pub const PRESS_BUFFER: f32 = 0.3;
/// Holding attack from rest this long starts charging a heavy swing.
pub const CHARGE_START: f32 = 0.35;
/// Holding attack from rest this long looses the heavy at full charge.
pub const CHARGE_FULL: f32 = 0.9;

/// The share of full speed left while a melee swing is committed: its
/// windup and the first half of its recovery.
pub const SWING_PACE: f32 = 0.7;
/// The share of full speed left while charging a heavy or guarding.
pub const BRACED_PACE: f32 = 0.5;
/// The share of full speed left while a bow is drawn or a spell cast, and
/// all through its recovery: slower, backing away, than a skeleton walks.
pub const SHOT_PACE: f32 = 0.55;

/// Seconds a dodge lasts.
pub const DODGE_TIME: f32 = 0.28;
/// Tiles a dodge covers on open floor.
pub const DODGE_DISTANCE: f32 = 1.6;
/// Seconds from the start of a dodge in which a blow passes through.
pub const DODGE_INVULNERABLE: f32 = 0.2;
/// Seconds after a dodge ends before the next can start.
pub const DODGE_COOLDOWN: f32 = 0.15;

/// Half the arc a raised guard covers, either side of where the player looks.
pub const GUARD_ARC: f32 = 60.0 * std::f32::consts::PI / 180.0;
/// A blow that arrives within this many seconds of the guard going up is
/// parried.
pub const PARRY_WINDOW: f32 = 0.18;
/// Seconds a broken guard leaves the player unable to attack, guard or dodge.
pub const GUARD_BREAK_TIME: f32 = 0.4;
/// The share of a blocked blow's damage that still gets through: on a
/// weapon, on a shield, on bare arms.
pub const WEAPON_BLOCK: f32 = 0.3;
pub const SHIELD_BLOCK: f32 = 0.1;
pub const BARE_BLOCK: f32 = 0.6;
/// Seconds a blow taken on the guard is remembered, for the weapon's recoil.
pub const RECOIL_TIME: f32 = 0.25;
/// Seconds the guard takes to come up, or to go down again, as drawn.
pub const GUARD_EASE: f32 = 0.1;

/// The share of a blocked blow that gets through for a player holding a
/// weapon (or bare-handed) and a shield (or not).
pub fn block_share(bare_handed: bool, shield: bool) -> f32 {
    if shield {
        SHIELD_BLOCK
    } else if bare_handed {
        BARE_BLOCK
    } else {
        WEAPON_BLOCK
    }
}

/// How many points of armour it takes to turn half of a blow of one point:
/// the weight of a blow against the armour it meets (see [`turned`]).
pub const ARMOUR_WEIGHT: f32 = 2.7;
/// The most of any blow that armour turns, however much is worn.
pub const ARMOUR_CAP: f32 = 0.75;

/// The share of a blow of `blow` damage that `armour` points of armour
/// turn aside (spec 4.3): `armour / (armour + ARMOUR_WEIGHT x blow)`, never
/// more than [`ARMOUR_CAP`].
///
/// Armour is measured against the blow it meets: it turns more of a light
/// blow than of a heavy one. A kit kept up through a layer turns about two
/// fifths of a ghoul's claws and about a sixth of a lord's greatsword,
/// which is still best dodged or parried. Both sides of the measure grow
/// alike with depth (enemy damage, [`DAMAGE_DEPTH`], and the armour gear
/// carries), so a kit that keeps pace with the floor keeps turning the same
/// share.
///
/// Nothing is turned without armour, nor of a blow that does no damage.
pub fn turned(armour: f32, blow: f32) -> f32 {
    let sound = |v: f32| v.is_finite() && v > 0.0;
    if !sound(armour) || !sound(blow) {
        return 0.0;
    }
    (armour / (armour + ARMOUR_WEIGHT * blow)).min(ARMOUR_CAP)
}

/// What the player asks of their kit this tick, already read from the
/// input devices.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Controls {
    /// The attack button went down since the last tick.
    pub attack_pressed: bool,
    /// The attack button is down. A press and release within one tick is
    /// pressed but not held: a quick click.
    pub attack_held: bool,
    /// The guard button is down.
    pub guard: bool,
    /// The dodge key went down since the last tick.
    pub dodge: bool,
    /// The way the movement keys point on the ground, as a unit vector, or
    /// zero when none is held.
    pub move_dir: Vec2,
    /// The player is sprinting this tick (see [`Fighter::can_sprint`]).
    pub sprint: bool,
    /// The skill key that went down since the last tick, as the slot it is
    /// the key of (see [`Fighter::skills`]).
    pub skill: Option<usize>,
}

impl Controls {
    /// A quick click of attack and nothing else: what a player pressing
    /// whenever the weapon is ready does.
    #[cfg(test)]
    pub fn tap(attack: bool) -> Self {
        Self {
            attack_pressed: attack,
            ..Self::default()
        }
    }
}

/// Where the player's weapon is in its swing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Swing {
    Ready,
    WindingUp { t: f32 },
    Recovering { t: f32 },
}

/// Which blow a melee swing is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Stroke {
    /// A light swing: the first or second step of a chain, or the third when
    /// there was no stamina for the finisher.
    Light { step: u8 },
    /// The third step of a chain: bigger, wider and a little slower.
    Finisher,
    /// A charged swing; `charge` runs from 0 (released as charging began)
    /// to 1 (held to the end).
    Heavy { charge: f32 },
}

impl Stroke {
    /// The weapon's damage is multiplied by this.
    pub fn damage(self) -> f32 {
        match self {
            Stroke::Light { .. } => 1.0,
            Stroke::Finisher => 1.5,
            Stroke::Heavy { charge } => 1.7 + 0.5 * charge.clamp(0.0, 1.0),
        }
    }

    /// The weapon's knockback is multiplied by this.
    pub fn knockback(self) -> f32 {
        match self {
            Stroke::Light { .. } => 1.0,
            Stroke::Finisher => 2.0,
            Stroke::Heavy { .. } => 2.5,
        }
    }

    /// The weapon's impact is multiplied by this.
    pub fn impact(self) -> f32 {
        match self {
            Stroke::Light { .. } => 1.0,
            Stroke::Finisher => 1.8,
            Stroke::Heavy { .. } => 3.0,
        }
    }

    /// Radians added to the weapon's half-arc.
    pub fn extra_arc(self) -> f32 {
        match self {
            Stroke::Finisher => 15.0 * std::f32::consts::PI / 180.0,
            _ => 0.0,
        }
    }

    /// The weapon's windup and recovery are multiplied by these. A heavy's
    /// draw-back was its charge, so it comes through at the weapon's own
    /// pace, but takes longer to recover from.
    pub fn pace(self) -> (f32, f32) {
        match self {
            Stroke::Light { .. } => (1.0, 1.0),
            Stroke::Finisher => (1.25, 1.25),
            Stroke::Heavy { .. } => (1.0, 1.35),
        }
    }
}

/// What the player's body is doing besides swinging.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Stance {
    /// Free to swing, guard or dodge.
    Open,
    /// The guard went up `t` seconds ago.
    Guarding { t: f32 },
    /// `t` seconds into a dodge along the unit vector `dir`.
    Dodging { t: f32, dir: Vec2 },
    /// The guard was broken: `t` seconds left of being unable to attack,
    /// guard or dodge.
    Broken { t: f32 },
}

/// The player's fighting state. Lasts the whole run, across floors.
#[derive(Debug, Clone, PartialEq)]
pub struct Fighter {
    /// Whose hands they are, for what the fight asks of a race alone.
    pub race: Race,
    pub health: f32,
    pub max_health: f32,
    /// What dealt the blow they are dead of. `None` while they live, or if
    /// it was no blow.
    pub slain_by: Option<Slayer>,
    pub swing: Swing,
    /// Which blow the swing in progress is; the last one, at rest.
    pub stroke: Stroke,
    /// How many swings and shots have been begun this run. Only for the
    /// look of them: a weapon with more than one way of making a stroke
    /// takes them in turn (see [`crate::moves::turn_of`]).
    pub strokes: u32,
    /// Seconds of hurt flash left.
    pub hurt: f32,
    /// The gas they have breathed in, still at its work (see
    /// [`crate::traps::Cloud`]).
    pub ails: crate::poison::Ails,
    pub weapon: Weapon,
    pub mana: f32,
    pub max_mana: f32,
    pub stamina: f32,
    pub max_stamina: f32,
    /// Seconds since stamina was last spent.
    pub rested: f32,
    /// Whether the player sprinted last tick.
    pub sprinting: bool,
    pub stance: Stance,
    /// The share of a blocked blow's damage that gets through (see
    /// [`block_share`]).
    pub block_share: f32,
    /// The armour worn, in points: every blow that lands or is blocked
    /// loses the share of itself that this turns (see [`turned`]).
    pub armour: f32,
    /// The chain step the next light swing is, 1 to 3, while
    /// [`Fighter::combo_window`] is open.
    pub combo: u8,
    /// Seconds left to carry the chain on. At 0 the next swing is step 1.
    pub combo_window: f32,
    /// A press made during a swing (or a dodge): how many seconds ago, and
    /// whether the button is still down.
    pub queued: Option<(f32, bool)>,
    /// How many seconds the attack button has been held since it went down
    /// with the weapon at rest: a light swing waiting on the release, or a
    /// heavy charging. A press still down as the weapon comes free starts
    /// here with the time it was already held, up to [`CHARGE_START`].
    pub held: Option<f32>,
    /// Seconds before another dodge can start.
    pub dodge_cooldown: f32,
    /// The last blow taken on the guard (blocked or parried), and seconds
    /// since. For the weapon's recoil.
    pub recoil: Option<(Outcome, f32)>,
    /// How far up the guard is as drawn, 0 (down) to 1 (up).
    pub guard_ease: f32,
    /// How far a dodge carried the player in the last tick.
    pub dashed: Vec2,
    /// Stamina comes back this many times as fast as [`STAMINA_REGEN`]
    /// (trained perks; 1 without).
    pub stamina_regen: f32,
    /// Mana comes back this many times as fast as [`MANA_REGEN`] (trained
    /// perks; 1 without).
    pub mana_regen: f32,
    /// Health that comes back each second while the player lives
    /// ([`HEALTH_REGEN`] as Vitality has it; 0 without a character).
    pub health_regen: f32,
    /// All that gives the player health back gives this many times as much:
    /// potions, rests, what blows and rules return (a relic; 1 without).
    /// [`Fighter::health_regen`] has it counted already.
    pub healing: f32,
    /// What gets past the guard and the armour is multiplied by this (a
    /// bargain; 1 without).
    pub harm: f32,
    /// The share of damage the coin carried adds to every blow (a relic's,
    /// [`crate::purse::toll`]; 0 without).
    pub toll: f32,
    /// The share of the damage the player's blows deal that comes back to
    /// them as health (a trait, see [`crate::traits::life_steal`]; 0
    /// without).
    pub life_steal: f32,
    /// What the player's blows are multiplied by against elites, sub-bosses
    /// and bosses (a trait, see [`crate::traits::big_game`]; 1 without).
    pub big_game: f32,
    /// From how many times as far off they are noticed, by Dexterity (see
    /// [`crate::derived::stealth`]).
    pub stealth: f32,
    /// How much light is on them, 0 (none) to 1 (see [`crate::stealth`]).
    pub lit: f32,
    /// What the worn enchants do in the fight (see [`crate::enchants`];
    /// nothing without).
    pub gear: Gear,
    /// Flurry: hits landed in a row, up to [`crate::enchants::FLURRY_MAX`].
    pub flurry: u8,
    /// Flurry: seconds left before the count lapses.
    pub flurry_left: f32,
    /// Whether the bow being drawn was drawn without the stamina for it,
    /// and so takes [`WINDED_DRAW`] times as long.
    pub winded: bool,
    /// The share of its recovery a light blow or a finisher saves by landing
    /// on an enemy (a class's passive, see [`crate::mastery::flow`]; 0
    /// without).
    pub flow: f32,
    /// Whether the stamina for the blow in progress was all there: only one
    /// paid for in full can save anything by [`Fighter::flow`].
    pub fresh: bool,
    /// Whether the blow in progress has landed on an enemy and is saving
    /// that share now.
    pub flowing: bool,
    /// Riposte: seconds left in which the next blow lands harder; 0 when
    /// there is no parry to answer.
    pub riposte: f32,
    /// Steady: seconds the player has stood still, up to
    /// [`crate::enchants::STEADY_TIME`].
    pub still: f32,
    /// Slipstream: the dodge in progress has already given its stamina
    /// back.
    pub slipped: bool,
    /// Resolve: seconds before another block takes anything off the skills'
    /// waits.
    pub resolved: f32,
    /// Practised: seconds before another skill gives an Edge.
    pub honed: f32,
    /// Rimed: seconds before another attacker is chilled.
    pub frosted: f32,
    /// The active skills the character has trained, one to a slot (a key
    /// each, see [`Controls::skill`]). Set with [`Fighter::learn`].
    pub skills: [Option<Skill>; SLOTS],
    /// Seconds before each slot's skill can be used again; 0 when ready.
    pub cooldowns: [f32; SLOTS],
    /// How long the cooldown now running in each slot was when it began,
    /// for showing how far through it is; 0 when none is running.
    pub cooldown_lengths: [f32; SLOTS],
    /// A skill's cooldown runs this many times as long as its row says
    /// (Wisdom and what they wear, see [`crate::derived::cooldown`]; 1
    /// without a character).
    pub cooldown_scale: f32,
    /// The skill the swing in progress is, when it is one and not an
    /// attack with the weapon: [`Fighter::swing`] is its windup and then
    /// its recovery, at the skill's own times.
    pub acting: Option<Skill>,
    /// A skill key pressed while the weapon was busy: its slot, and how
    /// many seconds ago.
    pub skill_queued: Option<(usize, f32)>,
    /// How many piercing shots have been loosed this run: the last one's
    /// number (see [`Shot::pierce`]).
    pub pierces: u32,
    /// What the player's kills may bring back to fight for them (a
    /// Necromancer's, see [`crate::traits::raising`]).
    pub raises: Option<Raising>,
    /// Those just slain by the player's own blows that may yet get up.
    pub slain: Vec<Slain>,
    /// A Captain's deckhand fights beside the player: the floor it is
    /// matched to. `None` for anyone else, and in [Town].
    pub captain: Option<u32>,
    /// The blows of the raised and of a deckhand are multiplied by this
    /// (what the player wears; 1 without). An Unbind's bursts are the
    /// player's own blasts, and are not.
    pub companions: f32,
    /// Health a second that each hit with the weapon in hand poisons an
    /// enemy for (the Rogue's passive, see [`crate::poison::venom`]; 0
    /// without).
    pub venom: f32,
    /// Hits left in which a Venom Vial's coat makes the poison stronger
    /// (see [`crate::poison::COATING`]).
    pub coated: u8,
    /// Hits left in which Barbed Oil has the weapon in hand cause bleeding.
    pub oiled: u8,
    /// What is in the main hand, so that oil is wiped off with a change of
    /// weapon and with nothing else that is put on.
    pub hand: Option<ItemId>,
    /// Whether the weapon in hand is a one-handed blade, a sword or a
    /// dagger ([`crate::weapons::WeaponDef::blade`]).
    pub blade: bool,
    /// Whether the weapon in hand is the kind the character has made their
    /// own (an Apprentice's, [`crate::items::Character::specialty`]).
    pub own: bool,
    // The Monk's.
    /// Iron Body: seconds of it left; 0 when it is not up.
    pub iron: f32,
    /// Iron Body: the damage it kept off, held for the next blow to land.
    pub pent: f32,
    /// Iron Body: seconds what is held is still held for.
    pub pent_left: f32,
    // The Apprentice's.
    /// Second Nature: seconds of it left; 0 when it is not up.
    pub nature: f32,
    // The Swashbuckler's.
    /// Lunge: the way the dash under way carries the player, as a unit
    /// vector.
    pub lunge: Option<Vec2>,
    // The Rogue's.
    /// Shadowstep: seconds left in which the next blow to land leaves more
    /// poison than any other (see [`Fighter::doses`]); 0 once it has.
    pub unseen: f32,
    /// Shadowstep: the way the player is left looking, as a unit vector,
    /// until whoever holds the view has turned it (it is no part of the
    /// fight).
    pub turned: Option<Vec2>,
    /// Second Grave has kept them up once on this floor (see
    /// [`crate::relics::Relic`]). The floor's save tells of it.
    pub grave_spent: bool,
    /// It is a shot that is being met, and not a blow.
    pub shot_at: bool,
    /// What the trained passives do in the fight, and what they have at
    /// work on the player (see [`rules`]).
    pub knack: Knack,
}

impl Default for Fighter {
    fn default() -> Self {
        Self {
            health: PLAYER_MAX_HEALTH,
            max_health: PLAYER_MAX_HEALTH,
            slain_by: None,
            swing: Swing::Ready,
            stroke: Stroke::Light { step: 1 },
            strokes: 0,
            hurt: 0.0,
            ails: Default::default(),
            race: Race::Human,
            weapon: SWORD,
            mana: 30.0,
            max_mana: 30.0,
            stamina: MAX_STAMINA,
            max_stamina: MAX_STAMINA,
            rested: STAMINA_DELAY,
            sprinting: false,
            stance: Stance::Open,
            block_share: WEAPON_BLOCK,
            armour: 0.0,
            combo: 1,
            combo_window: 0.0,
            queued: None,
            held: None,
            dodge_cooldown: 0.0,
            recoil: None,
            guard_ease: 0.0,
            dashed: Vec2::ZERO,
            stamina_regen: 1.0,
            mana_regen: 1.0,
            health_regen: 0.0,
            healing: 1.0,
            toll: 0.0,
            harm: 1.0,
            life_steal: 0.0,
            big_game: 1.0,
            stealth: 1.0,
            lit: 1.0,
            gear: Gear::NONE,
            flurry: 0,
            flurry_left: 0.0,
            winded: false,
            flow: 0.0,
            fresh: false,
            flowing: false,
            riposte: 0.0,
            still: 0.0,
            slipped: false,
            resolved: 0.0,
            honed: 0.0,
            frosted: 0.0,
            skills: [None; SLOTS],
            cooldowns: [0.0; SLOTS],
            cooldown_lengths: [0.0; SLOTS],
            cooldown_scale: 1.0,
            acting: None,
            skill_queued: None,
            pierces: 0,
            raises: None,
            slain: Vec::new(),
            captain: None,
            companions: 1.0,
            venom: 0.0,
            coated: 0,
            oiled: 0,
            hand: None,
            blade: false,
            own: false,
            // The Monk's.
            iron: 0.0,
            pent: 0.0,
            pent_left: 0.0,
            // The Apprentice's.
            nature: 0.0,
            // The Swashbuckler's.
            lunge: None,
            // The Rogue's.
            unseen: 0.0,
            turned: None,
            grave_spent: false,
            shot_at: false,
            knack: Knack::default(),
        }
    }
}

impl Fighter {
    pub fn is_dead(&self) -> bool {
        self.health <= 0.0
    }

    /// Up again after a fall that was not the end of them (see
    /// [`crate::revive`]): whole, with nothing in hand part done and
    /// nothing of the fight they fell in still at work on them. What they
    /// have trained, and what waits to be used again, is as it was.
    pub fn rise(&mut self) {
        self.health = self.max_health;
        self.slain_by = None;
        self.mana = self.max_mana;
        self.stamina = self.max_stamina;
        self.rested = STAMINA_DELAY;
        self.swing = Swing::Ready;
        self.stance = Stance::Open;
        self.acting = None;
        self.skill_queued = None;
        self.queued = None;
        self.held = None;
        self.hurt = 0.0;
        self.sprinting = false;
        self.winded = false;
        self.combo = 1;
        self.combo_window = 0.0;
        self.dodge_cooldown = 0.0;
        self.recoil = None;
        self.guard_ease = 0.0;
        self.dashed = Vec2::ZERO;
        self.flurry = 0;
        self.flurry_left = 0.0;
        self.fresh = false;
        self.flowing = false;
        self.riposte = 0.0;
        self.still = 0.0;
        self.slipped = false;
        self.resolved = 0.0;
        self.honed = 0.0;
        self.frosted = 0.0;
        self.slain.clear();
        self.iron = 0.0;
        self.pent = 0.0;
        self.pent_left = 0.0;
        self.nature = 0.0;
        self.lunge = None;
        self.unseen = 0.0;
        self.turned = None;
        (self.coated, self.oiled) = (0, 0);
        self.knack.settle();
    }

    /// Spends `cost` stamina, which then waits [`STAMINA_DELAY`] to return.
    fn spend(&mut self, cost: f32) {
        self.stamina = (self.stamina - cost).max(0.0);
        self.rested = 0.0;
    }

    /// What is in hand, as a skill asks about it ([`Needs::met_by`]).
    pub fn in_hand(&self) -> InHand {
        InHand {
            weapon: self.weapon,
            blade: self.blade,
            own: self.own,
        }
    }

    /// From how far a `kind` notices them, as a multiple of what it does
    /// anyone: what they wear's, their race's and their Dexterity's.
    pub fn noticed_by(&self, kind: EnemyKind) -> f32 {
        let race = self.race.def();
        let dead = if kind.is_undead() {
            race.noticed_by_dead
        } else {
            1.0
        };
        (1.0 - self.gear.muffle).max(0.0) * race.noticed * dead * self.stealth
    }

    /// The same by sight, which the light on them has a say in too.
    pub fn seen_by(&self, kind: EnemyKind) -> f32 {
        self.noticed_by(kind) * crate::stealth::seen_from(self.lit, kind)
    }

    /// Whether the weapon in hand swings (and so chains, charges and guards).
    pub fn is_melee(&self) -> bool {
        self.weapon.attack == Attack::Melee
    }

    /// How charged the heavy being held is, 0 to 1, or `None` when not
    /// charging.
    pub fn charge(&self) -> Option<f32> {
        let held = self.held?;
        (held >= CHARGE_START)
            .then(|| ((held - CHARGE_START) / (CHARGE_FULL - CHARGE_START)).clamp(0.0, 1.0))
    }

    /// The windup and recovery of the swing in progress, in seconds: the
    /// weapon's, as the stroke paces them, quickened by Flurry's count, and
    /// the recovery cut short by a blow that landed ([`Fighter::flow`]).
    pub fn swing_times(&self) -> (f32, f32) {
        // A skill keeps its own time, measured against the weapon's where
        // its row says so.
        if let Some(skill) = self.acting {
            let def = skill.def();
            let haste = self.haste();
            return (
                def.windup.seconds(self.weapon.windup / haste),
                self.skill_recovery(skill, def.recover.seconds(self.weapon.recover / haste)),
            );
        }
        let (w, r) = if self.is_melee() {
            self.stroke.pace()
        } else {
            (1.0, 1.0)
        };
        let haste = self.haste();
        let draw = if self.winded && self.weapon.attack == Attack::Ranged {
            WINDED_DRAW
        } else {
            1.0
        };
        (
            self.weapon.windup * w * draw / haste,
            self.weapon.recover * r / haste * self.saved(),
        )
    }

    /// What the recovery of the blow in progress is multiplied by: less
    /// than 1 for one that flows into the next.
    fn saved(&self) -> f32 {
        if self.flowing {
            1.0 - self.flow.clamp(0.0, 0.9)
        } else {
            1.0
        }
    }

    /// What Flurry's count and being Quickened ([`Fighter::quickness`])
    /// divide the swing's times by: 1 without either.
    pub fn haste(&self) -> f32 {
        1.0 + self.gear.flurry.max(0.0) * f32::from(self.flurry.min(FLURRY_MAX)) + self.quickness()
    }

    /// The share of damage Steady adds now: all of it once the player has
    /// stood still for [`STEADY_TIME`], none of it on the move.
    pub fn steadiness(&self) -> f32 {
        self.gear.steady * (self.still / STEADY_TIME).clamp(0.0, 1.0)
    }

    /// Whether Steady is worn and at its full share.
    pub fn is_steady(&self) -> bool {
        self.gear.steady > 0.0 && self.still >= STEADY_TIME
    }

    /// The share of damage Berserk adds now: nothing at full health, all of
    /// it at [`BERSERK_FLOOR`] of health and below.
    pub fn fury(&self) -> f32 {
        if self.max_health <= 0.0 {
            return 0.0;
        }
        let lost = 1.0 - (self.health / self.max_health).clamp(0.0, 1.0);
        self.gear.berserk * (lost / (1.0 - BERSERK_FLOOR)).clamp(0.0, 1.0)
    }

    /// The share of damage Defiant adds now: all of it while a Ward holds.
    pub fn defiance(&self) -> f32 {
        if self.knack.ward > 0.0 {
            self.gear.defiant
        } else {
            0.0
        }
    }

    /// Flurry: a blow of the player's reached an enemy. One more on the
    /// count, and the count holds a while longer. A Shadowstep's moment is
    /// spent by it too, Flurry or no Flurry.
    fn flurry_hit(&mut self, events: &mut Vec<Event>) {
        self.unseen = 0.0;
        self.connected(events);
        self.flow_on(events);
        if self.gear.flurry <= 0.0 {
            return;
        }
        if self.flurry < FLURRY_MAX {
            self.flurry += 1;
            if self.flurry == FLURRY_MAX {
                events.push(Event::Proc {
                    enchant: Enchant::Flurry,
                });
            }
        }
        self.flurry_left = FLURRY_WINDOW;
    }

    /// Flurry: a swing or a shot reached nothing at all.
    fn flurry_miss(&mut self) {
        self.knack.streak = 0;
        self.flurry = 0;
        self.flurry_left = 0.0;
    }

    /// Resolve: a blow was taken on the guard, and every skill still waited
    /// for is ready sooner by a share of its whole wait. One block in
    /// [`RESOLVE_EVERY`] seconds counts, or a pack at the shield would have
    /// everything ready at once; and none while Iron Body is up, when blocks
    /// are free and would bring it straight back, nor while Second Nature
    /// is, which lasts so long that it would be ready again before it ran
    /// out.
    fn hold_firm(&mut self, events: &mut Vec<Event>) {
        let waiting = self.cooldowns.iter().any(|&left| left > 0.0);
        let strengthened = self.iron > 0.0 || self.nature > 0.0;
        if self.gear.resolve <= 0.0 || self.resolved > 0.0 || strengthened || !waiting {
            return;
        }
        self.resolved = RESOLVE_EVERY;
        for slot in 0..SLOTS {
            let less = self.gear.resolve * self.cooldown_lengths[slot];
            self.cooldowns[slot] = (self.cooldowns[slot] - less).max(0.0);
            if self.cooldowns[slot] <= 0.0 {
                self.cooldown_lengths[slot] = 0.0;
            }
        }
        events.push(Event::Proc {
            enchant: Enchant::Resolve,
        });
    }

    /// Practised: a skill was used, and the next blow has an Edge for it,
    /// the skill's own if it deals one. One skill in [`PRACTISED_EVERY`]
    /// seconds counts, or a Whirl that Avalanche has ready again in two would
    /// bring its own Edge with it each time.
    fn practise(&mut self, events: &mut Vec<Event>) {
        if self.gear.practised <= 0.0 || self.honed > 0.0 {
            return;
        }
        self.honed = PRACTISED_EVERY;
        self.sharpen(self.gear.practised);
        events.push(Event::Proc {
            enchant: Enchant::Practised,
        });
    }

    /// The clocks the worn enchants run on: Riposte's window closing,
    /// Resolve's second, Practised's and Rimed's waits passing, Flurry's count lapsing,
    /// and how long the player has stood still.
    fn tick_gear(&mut self, moving: bool, dt: f32) {
        self.tick_knack(dt);
        self.riposte = (self.riposte - dt).max(0.0);
        self.resolved = (self.resolved - dt).max(0.0);
        self.honed = (self.honed - dt).max(0.0);
        self.frosted = (self.frosted - dt).max(0.0);
        if self.flurry > 0 {
            self.flurry_left -= dt;
            if self.flurry_left <= 0.0 {
                self.flurry = 0;
                self.flurry_left = 0.0;
            }
        }
        let carried = matches!(self.stance, Stance::Dodging { .. }) || self.is_lunging();
        self.still = if moving || carried {
            0.0
        } else {
            (self.still + dt).min(STEADY_TIME)
        };
        self.knack.stood = if self.still > 0.0 {
            self.knack.stood + dt
        } else {
            0.0
        };
    }

    /// What a kill gives back: Reaver's stamina and Siphoning's mana, or
    /// for one of a pack its `share` of them (see
    /// [`EnemyKind::kill_share`]). A kill by the chain's finisher or a heavy
    /// (`plunder`) is marked for the purse, which pays Plunder's share.
    pub fn reap(&mut self, share: f32, plunder: bool, events: &mut Vec<Event>) {
        if self.is_dead() {
            return;
        }
        let gear = self.gear;
        if plunder && gear.plunder > 0.0 {
            events.push(Event::Proc {
                enchant: Enchant::Plunder,
            });
        }
        if gear.reaver > 0.0 {
            self.stamina =
                (self.stamina + gear.reaver * share).min(self.max_stamina.max(self.stamina));
            events.push(Event::Proc {
                enchant: Enchant::Reaver,
            });
        }
        if gear.siphon > 0.0 {
            self.mana = (self.mana + gear.siphon * share).min(self.max_mana.max(self.mana));
            events.push(Event::Proc {
                enchant: Enchant::Siphoning,
            });
        }
    }

    /// Whether a blow reaching the player now would pass through a dodge.
    pub fn is_invulnerable(&self) -> bool {
        matches!(self.stance, Stance::Dodging { t, .. } if t <= DODGE_INVULNERABLE + 1e-4)
    }

    /// The share of their full speed the player may move at: slowed while a
    /// melee swing is committed, while a bow is drawn or a spell cast and
    /// through its recovery, while charging and while guarding, and none at
    /// all of their own while a dodge or a Lunge carries them.
    pub fn move_scale(&self) -> f32 {
        let mut scale: f32 = self.poised_pace();
        match self.stance {
            Stance::Dodging { .. } => return 0.0,
            Stance::Guarding { .. } => scale = scale.min(BRACED_PACE),
            _ => {}
        }
        if !self.is_melee() {
            if self.swing != Swing::Ready {
                scale = scale.min(SHOT_PACE);
            }
            return scale;
        }
        if self.charge().is_some() {
            scale = scale.min(BRACED_PACE);
        }
        let (_, recover) = self.swing_times();
        match self.swing {
            Swing::WindingUp { .. } => scale = scale.min(SWING_PACE),
            Swing::Recovering { t } if t < recover * 0.5 => scale = scale.min(SWING_PACE),
            _ => {}
        }
        scale
    }

    /// Whether the player may sprint this tick: nothing slows them, nothing
    /// they wear forbids it ([`Fighter::only_walks`]), and there is stamina
    /// for it (enough to start, or any at all to keep going).
    pub fn can_sprint(&self) -> bool {
        if self.move_scale() < 1.0 || self.stance != Stance::Open || self.only_walks() {
            return false;
        }
        if self.sprinting {
            self.stamina > 0.0
        } else {
            self.stamina >= SPRINT_MIN
        }
    }

    /// An enemy's blow of `damage` has reached the player. `from` is the
    /// unit vector from the player to the attacker and `facing` the way the
    /// player looks. Decides how it turns out, takes whatever health and
    /// stamina it costs and says so in `events`.
    ///
    /// Early in a dodge it passes through, or with Hollow Hands is parried
    /// (see [`Fighter::dodge_parries`]). On a raised guard, from within
    /// [`GUARD_ARC`] of the facing, it is parried if the guard went up no
    /// more than [`PARRY_WINDOW`] ago, and otherwise blocked: a share of its
    /// damage gets through and it costs stamina. With too little stamina to
    /// block it the guard breaks and the blow lands in full. En Garde parries
    /// whatever comes from in front, whenever it comes (see
    /// [`Fighter::turns_aside`]).
    ///
    /// Whatever lands, on the guard or past it, first loses the share the
    /// armour worn turns ([`turned`], measured against the whole blow). What
    /// a block costs in stamina is the whole blow's: the arm takes the
    /// weight whatever the mail does. Iron Body then keeps its share of what
    /// is left ([`Fighter::withstand`]), and no guard breaks under it.
    pub fn receive(
        &mut self,
        damage: f32,
        from: Vec2,
        facing: Vec2,
        events: &mut Vec<Event>,
    ) -> Outcome {
        if self.dodge_parries(events) {
            return self.parry(events);
        }
        if self.is_invulnerable() {
            events.push(Event::Evaded);
            if !std::mem::replace(&mut self.slipped, true) {
                let told = Told {
                    from,
                    ..Told::ALONE
                };
                self.moment(When::Slipped, told, events);
                if self.gear.slipstream > 0.0 {
                    let back = self.stamina + self.gear.slipstream;
                    self.stamina = back.min(self.max_stamina.max(self.stamina));
                    events.push(Event::Proc {
                        enchant: Enchant::Slipstream,
                    });
                }
            }
            return Outcome::Dodged;
        }
        if self.turns_aside(from, facing) {
            return self.parry(events);
        }
        if let Stance::Guarding { t } = self.stance {
            let facing = facing.try_normalize().unwrap_or(Vec2::NEG_Y);
            let from = from.try_normalize().unwrap_or(facing);
            if from.dot(facing) >= GUARD_ARC.cos() - 1e-5 {
                if t <= PARRY_WINDOW + 1e-4 {
                    return self.parry(events);
                }
                let rooted = self.is_rooted();
                let share = if rooted { ROOTED_COST } else { 1.0 };
                let cost = self.mirror_cost((BLOCK_COST * damage).max(BLOCK_COST_MIN));
                let cost = if self.has(Twist::Unbowed) {
                    cost.min(rules::UNBOWED_COST * self.max_stamina)
                } else {
                    cost
                } * share;
                if self.stamina >= cost || self.iron > 0.0 {
                    self.spend(cost);
                    if rooted {
                        self.tell(Twist::Rooted, None, events);
                    }
                    let taken = self.armoured(damage) * self.block_share;
                    let taken = self.withstand(taken);
                    let taken = self.suffer(taken, events);
                    if taken > 0.0 {
                        self.hurt = self.hurt.max(HURT_TIME * 0.4);
                    }
                    self.recoil = Some((Outcome::Blocked, 0.0));
                    events.push(Event::Blocked { damage: taken });
                    self.hold_firm(events);
                    let told = Told {
                        damage,
                        from,
                        ..Told::ALONE
                    };
                    self.moment(When::Blocked, told, events);
                    return Outcome::Blocked;
                }
                self.break_guard();
                events.push(Event::GuardBroken);
            }
        }
        let damage = self.armoured(damage);
        let damage = self.withstand(damage);
        let damage = self.suffer(damage, events);
        self.hurt = HURT_TIME;
        events.push(Event::PlayerHit { damage });
        if damage > 0.0 && !self.is_dead() {
            let told = || Told {
                damage,
                from,
                ..Told::ALONE
            };
            self.moment(When::Hurt, told(), events);
            if damage >= 0.1 * self.max_health {
                self.moment(When::HardHit, told(), events);
            }
        }
        Outcome::Hit
    }

    /// The blow the living player has just met was `by`'s: if they are now
    /// dead, and nothing got them up again, it is what slew them.
    pub(crate) fn blame(&mut self, by: Option<Slayer>) {
        if self.is_dead() {
            self.slain_by = by;
        }
    }

    /// A blow is turned aside, and Riposte's window opens.
    fn parry(&mut self, events: &mut Vec<Event>) -> Outcome {
        self.recoil = Some((Outcome::Parried, 0.0));
        events.push(Event::Parried);
        if self.gear.riposte > 0.0 {
            self.riposte = RIPOSTE_WINDOW;
        }
        self.moment(When::Parried, Told::ALONE, events);
        Outcome::Parried
    }

    /// What is left of a blow of `damage` once the armour worn has turned
    /// its share.
    pub fn armoured(&self, damage: f32) -> f32 {
        damage * (1.0 - turned(self.armour, damage))
    }

    /// The guard gives way: no stamina left, and nothing to be done for
    /// [`GUARD_BREAK_TIME`].
    fn break_guard(&mut self) {
        self.spend(self.stamina);
        self.stance = Stance::Broken {
            t: GUARD_BREAK_TIME,
        };
        self.swing = Swing::Ready;
        self.acting = None;
        self.skill_queued = None;
        self.held = None;
        self.queued = None;
        self.combo = 1;
        self.combo_window = 0.0;
    }

    /// How far through the whole swing (windup then recovery) the weapon is,
    /// 0 to 1, or `None` when at rest. For animating the held weapon.
    #[cfg(test)]
    pub fn swing_progress(&self) -> Option<f32> {
        let (windup, recover) = self.swing_times();
        let total = windup + recover;
        match self.swing {
            Swing::Ready => None,
            Swing::WindingUp { t } => Some((t / total).clamp(0.0, 1.0)),
            Swing::Recovering { t } => Some(((windup + t) / total).clamp(0.0, 1.0)),
        }
    }
}

// How the kit runs, tick by tick. Called from [`Combat::tick`] in this order:
// stamina, then the stance (dodge and guard), then the swing.
impl Fighter {
    /// Sprinting drains stamina; once rested it comes back, slower while
    /// guarding, and not at all while a melee swing is under way: the rest
    /// is counted through the swing, but nothing comes back until the
    /// weapon is free again, however slow the weapon. Holding a bow drawn
    /// is no rest: the wait starts again as the arrow is loosed. An attack
    /// that costs nothing ([`Fighter::attacks_are_free`]) is no exertion
    /// either, and stamina comes back through it.
    fn tick_stamina(&mut self, sprint: bool, dt: f32) {
        self.sprinting = sprint && self.stamina > 0.0;
        if self.sprinting {
            self.spend(SPRINT_COST * dt);
        } else if self.weapon.attack == Attack::Ranged
            && matches!(self.swing, Swing::WindingUp { .. })
            && !self.attacks_are_free()
        {
            self.rested = 0.0;
        } else {
            self.rested += dt;
        }
        let swinging = self.is_melee() && self.swing != Swing::Ready && !self.attacks_are_free();
        if self.rested >= STAMINA_DELAY && !swinging {
            let rate = match self.stance {
                Stance::Guarding { .. } => STAMINA_REGEN * 0.5,
                _ => STAMINA_REGEN,
            } * self.stamina_regen;
            self.stamina = (self.stamina + rate * dt).min(self.max_stamina);
        }
    }

    /// The stance's clocks, then a dodge if one is asked for and allowed,
    /// then the guard going up or down. A dodge carries `player_pos` along
    /// with it, stopping at walls.
    fn tick_stance(
        &mut self,
        grid: &impl TileGrid,
        player_pos: &mut Vec2,
        forward: Vec2,
        controls: Controls,
        dt: f32,
        events: &mut Vec<Event>,
    ) {
        self.dodge_cooldown = (self.dodge_cooldown - dt).max(0.0);
        if let Some((_, t)) = &mut self.recoil {
            *t += dt;
            if *t >= RECOIL_TIME {
                self.recoil = None;
            }
        }
        match &mut self.stance {
            Stance::Broken { t } => {
                *t -= dt;
                if *t <= 0.0 {
                    self.stance = Stance::Open;
                }
            }
            Stance::Guarding { t } => *t += dt,
            Stance::Open | Stance::Dodging { .. } => {}
        }

        if controls.dodge {
            self.try_dodge(controls.move_dir, forward, events);
        }
        if let Stance::Dodging { t, dir } = self.stance {
            let left = (DODGE_TIME - t).max(0.0);
            let step = dir * (DODGE_DISTANCE / DODGE_TIME) * dt.min(left);
            let before = *player_pos;
            *player_pos = collision::move_circle(grid, *player_pos, step, player::RADIUS);
            self.dashed = *player_pos - before;
            let t = t + dt;
            if t >= DODGE_TIME - 1e-4 {
                self.stance = Stance::Open;
                self.dodge_cooldown = DODGE_COOLDOWN;
            } else {
                self.stance = Stance::Dodging { t, dir };
            }
        }

        let can_guard = self.can_guard() && !matches!(self.swing, Swing::WindingUp { .. });
        match self.stance {
            Stance::Open if controls.guard && can_guard => {
                self.stance = Stance::Guarding { t: 0.0 };
                // Raising the guard lets go of a heavy being charged.
                self.held = None;
            }
            Stance::Guarding { .. } if !controls.guard || !self.can_guard() => {
                self.stance = Stance::Open;
            }
            _ => {}
        }
        let up = matches!(self.stance, Stance::Guarding { .. });
        let ease = dt / GUARD_EASE;
        self.guard_ease = if up {
            (self.guard_ease + ease).min(1.0)
        } else {
            (self.guard_ease - ease).max(0.0)
        };
    }

    /// Starts a dodge along `move_dir` (straight back from `forward` if
    /// that is zero), if one is allowed now and there is the stamina.
    fn try_dodge(&mut self, move_dir: Vec2, forward: Vec2, events: &mut Vec<Event>) {
        let free = matches!(self.stance, Stance::Open | Stance::Guarding { .. })
            && self.dodge_cooldown <= 0.0
            && !matches!(self.swing, Swing::WindingUp { .. });
        if !free {
            return;
        }
        let cost = self.dodge_cost();
        if self.stamina < cost {
            events.push(Event::OutOfStamina);
            return;
        }
        self.spend(cost);
        self.slipped = false;
        let back = -forward.try_normalize().unwrap_or(Vec2::NEG_Y);
        let dir = move_dir.try_normalize().unwrap_or(back);
        self.stance = Stance::Dodging { t: 0.0, dir };
        // It drops a charge, or a press held towards one, and cuts a
        // recovery short.
        self.held = None;
        if matches!(self.queued, Some((_, true))) {
            self.queued = None;
        }
        if matches!(self.swing, Swing::Recovering { .. }) {
            self.swing = Swing::Ready;
            let skill = self.acting.take().is_some();
            if self.has(Twist::SeaLegs) {
                self.keep_chain(skill, events);
            } else {
                self.combo = 1;
                self.combo_window = 0.0;
            }
        }
        events.push(Event::DodgeStarted);
        self.moment(When::Dodged, Told::ALONE, events);
    }

    /// A swing's recovery is over: after a light swing early in the chain,
    /// the window for the next step opens; after anything else the chain
    /// starts again.
    fn swing_done(&mut self) {
        match self.stroke {
            Stroke::Light { step } if step < 3 && self.is_melee() => {
                self.combo = step + 1;
                self.combo_window = CHAIN_WINDOW;
            }
            _ => {
                self.combo = 1;
                self.combo_window = 0.0;
            }
        }
    }

    /// Starts a swing of `stroke`. Swinging drops the guard.
    fn begin(&mut self, stroke: Stroke, events: &mut Vec<Event>) {
        if matches!(self.stance, Stance::Guarding { .. }) {
            self.stance = Stance::Open;
        }
        self.swing = Swing::WindingUp { t: 0.0 };
        self.stroke = stroke;
        self.strokes = self.strokes.wrapping_add(1);
        self.combo_window = 0.0;
        self.queued = None;
        self.held = None;
        self.flowing = false;
        events.push(Event::SwingStarted);
        match stroke {
            Stroke::Finisher => events.push(Event::Finisher),
            Stroke::Heavy { charge } => events.push(Event::HeavySwing { charge }),
            Stroke::Light { .. } => {}
        }
    }

    /// Starts the next light swing of the chain: the step after the last
    /// while its window is open, else the first. The third step is the
    /// finisher when there is the stamina for it. A light costs
    /// [`LIGHT_COST`] but is never refused: short of that, it takes what
    /// stamina is left.
    fn swing_light(&mut self, events: &mut Vec<Event>) {
        let step = if self.combo_window > 0.0 {
            self.combo.clamp(1, 3)
        } else {
            1
        };
        self.fresh = self.has_stamina_for(LIGHT_COST);
        let stroke = if step == 3 && self.has_stamina_for(FINISHER_COST) {
            self.spend_on_attack(FINISHER_COST);
            Stroke::Finisher
        } else {
            self.spend_on_attack(LIGHT_COST);
            Stroke::Light { step }
        };
        self.begin(stroke, events);
    }

    /// Looses the heavy that was held for `held` seconds, or the chain's
    /// next light swing (at a light's cost) if there is not the stamina for
    /// it.
    fn loose_heavy(&mut self, held: f32, events: &mut Vec<Event>) {
        if !self.has_stamina_for(HEAVY_COST) {
            events.push(Event::OutOfStamina);
            self.swing_light(events);
            return;
        }
        self.spend_on_attack(HEAVY_COST);
        let charge = ((held - CHARGE_START) / (CHARGE_FULL - CHARGE_START)).clamp(0.0, 1.0);
        self.begin(Stroke::Heavy { charge }, events);
    }

    /// The attack button with a melee weapon. A press at rest, or while the
    /// chain's window is open, waits on its release: let go before
    /// [`CHARGE_START`] it is the chain's next light swing (a click goes on
    /// the tick it was made), held past it a heavy charges, loosed on release
    /// or at [`CHARGE_FULL`]; the window stays open while it is held. A press
    /// from a raised guard (which it drops) swings at once. A press during a
    /// swing or a dodge is kept: let go by the time the weapon is free, it
    /// starts the next swing then if made no more than [`PRESS_BUFFER`]
    /// before; still down, it carries on as a press made then, the time
    /// already held counting towards [`CHARGE_START`].
    fn melee_input(&mut self, controls: Controls, dt: f32, events: &mut Vec<Event>) {
        match self.stance {
            Stance::Broken { .. } => {
                self.held = None;
                self.queued = None;
                return;
            }
            Stance::Dodging { .. } => {
                self.held = None;
                if controls.attack_pressed {
                    self.queued = Some((0.0, controls.attack_held));
                } else if let Some((age, down)) = &mut self.queued {
                    *age += dt;
                    *down &= controls.attack_held;
                }
                return;
            }
            Stance::Open | Stance::Guarding { .. } => {}
        }
        if let Some((age, down)) = &mut self.queued {
            *age += dt;
            *down &= controls.attack_held;
        }
        if let Some(held) = &mut self.held {
            *held += dt;
        }
        if self.swing == Swing::Ready && self.combo_window > 0.0 && self.held.is_none() {
            self.combo_window -= dt;
            if self.combo_window <= 0.0 {
                self.combo_window = 0.0;
                self.combo = 1;
            }
        }

        if controls.attack_pressed && self.held.is_none() {
            let from_guard = matches!(self.stance, Stance::Guarding { .. });
            if from_guard {
                self.stance = Stance::Open;
            }
            if self.swing != Swing::Ready {
                self.queued = Some((0.0, controls.attack_held));
            } else if from_guard {
                self.swing_light(events);
                return;
            } else {
                self.held = Some(0.0);
            }
        }

        if self.swing == Swing::Ready
            && let Some((age, down)) = self.queued.take()
        {
            if down && self.stance == Stance::Open {
                // Held through the swing: on towards a heavy, as if pressed
                // now, but at most ready to charge, not already charging.
                self.held = Some(age.min(CHARGE_START));
            } else if age <= PRESS_BUFFER + 1e-4 {
                self.swing_light(events);
                return;
            }
        }

        if let Some(held) = self.held {
            if !controls.attack_held {
                if held < CHARGE_START {
                    self.swing_light(events);
                } else {
                    self.loose_heavy(held, events);
                }
            } else if held >= CHARGE_FULL - 1e-4 {
                self.loose_heavy(CHARGE_FULL, events);
            }
        }
    }

    /// Makes `skills` the ones on the keys. A slot whose skill has changed
    /// starts ready; one that keeps its skill keeps what is left of its
    /// cooldown.
    pub fn learn(&mut self, skills: [Option<Skill>; SLOTS]) {
        for slot in 0..SLOTS {
            if self.skills[slot] != skills[slot] {
                self.skills[slot] = skills[slot];
                self.cooldowns[slot] = 0.0;
                self.cooldown_lengths[slot] = 0.0;
            }
        }
    }

    /// How far through its cooldown `slot`'s skill is: 0 as it is used, 1
    /// when it is ready again (and for a slot with nothing in it).
    pub fn cooldown_progress(&self, slot: usize) -> f32 {
        let (Some(&left), Some(&length)) =
            (self.cooldowns.get(slot), self.cooldown_lengths.get(slot))
        else {
            return 1.0;
        };
        if left <= 0.0 || length <= 0.0 {
            1.0
        } else {
            (1.0 - left / length).clamp(0.0, 1.0)
        }
    }

    /// Why `slot`'s skill would be refused if its key were pressed with the
    /// weapon free, or `None` if it would start (or the slot is empty).
    /// The cooldown is said first, then the weapon, then the cost, if there
    /// is one ([`Fighter::skills_are_free`]). Whether there is anyone to do
    /// it to is the floor's to say and not asked here (see
    /// [`Combat::lacking`]).
    pub fn skill_refusal(&self, slot: usize) -> Option<Refusal> {
        let def = self.skills.get(slot).copied().flatten()?.def();
        if self.cooldowns[slot] > 0.0 {
            return Some(Refusal::Cooldown);
        }
        if !def.needs.met_by(&self.in_hand()) {
            return Some(Refusal::Weapon);
        }
        if self.skills_are_free() {
            return None;
        }
        match def.cost {
            Cost::Stamina(cost) if self.stamina < cost => Some(Refusal::Stamina),
            Cost::Mana(cost) if !self.affords(cost) => Some(Refusal::Mana),
            _ => None,
        }
    }

    /// As [`Fighter::skill_refusal`], with what the floor says of it:
    /// `lacking` is whether the skill has no one to be done to. That is
    /// said after the weapon and before the cost.
    fn skill_refused(&self, slot: usize, lacking: bool) -> Option<Refusal> {
        match self.skill_refusal(slot) {
            Some(why @ (Refusal::Cooldown | Refusal::Weapon)) => Some(why),
            _ if lacking => Some(Refusal::Target),
            other => other,
        }
    }

    /// The skills' clocks: every cooldown runs down, whatever else is going
    /// on.
    fn tick_cooldowns(&mut self, dt: f32) {
        for slot in 0..SLOTS {
            self.cooldowns[slot] = (self.cooldowns[slot] - dt).max(0.0);
            if self.cooldowns[slot] <= 0.0 {
                self.cooldown_lengths[slot] = 0.0;
            }
        }
    }

    /// The skill keys. A press with the weapon free and the body the
    /// player's own (not mid-dodge, not with the guard broken) starts the
    /// slot's skill if it is ready, the right thing is in hand and there is
    /// the stamina or mana for it; otherwise it is refused and says why. A
    /// press while the weapon is busy or a dodge carries the player is
    /// kept, and tried as the weapon comes free if made no more than
    /// [`PRESS_BUFFER`] before. A press on a slot with nothing in it is
    /// nothing at all. `lacking` says of each slot whether its skill has no
    /// one to be done to just now (see [`Combat::lacking`]).
    fn skill_input(
        &mut self,
        controls: Controls,
        lacking: [bool; SLOTS],
        dt: f32,
        events: &mut Vec<Event>,
    ) {
        if let Some((_, age)) = &mut self.skill_queued {
            *age += dt;
        }
        if let Some(slot) = controls.skill
            && self.skills.get(slot).copied().flatten().is_some()
        {
            self.skill_queued = Some((slot, 0.0));
        }
        let Some((slot, age)) = self.skill_queued else {
            return;
        };
        if matches!(self.stance, Stance::Broken { .. }) || age > PRESS_BUFFER + 1e-4 {
            self.skill_queued = None;
            return;
        }
        let free = self.swing == Swing::Ready
            && matches!(self.stance, Stance::Open | Stance::Guarding { .. });
        if !free {
            return;
        }
        self.skill_queued = None;
        let Some(skill) = self.skills[slot] else {
            return;
        };
        if let Some(why) = self.skill_refused(slot, lacking[slot]) {
            match why {
                Refusal::Stamina => events.push(Event::OutOfStamina),
                Refusal::Mana => events.push(Event::OutOfMana),
                Refusal::Cooldown | Refusal::Weapon | Refusal::Target => {}
            }
            events.push(Event::SkillRefused { skill, why });
            return;
        }
        let def = skill.def();
        match def.cost {
            _ if self.skills_are_free() => self.tell(Twist::BloodPrice, None, events),
            Cost::Stamina(cost) => self.spend(cost),
            Cost::Mana(cost) => _ = self.pay_mana(cost, events),
        }
        let length = def.cooldown * self.cooldown_scale.max(0.0);
        self.cooldowns[slot] = length;
        self.cooldown_lengths[slot] = length;
        // It takes the weapon as a swing does: the guard drops, and a
        // charge, a press kept for later and the chain are let go.
        self.stance = Stance::Open;
        self.held = None;
        self.queued = None;
        self.combo = 1;
        self.combo_window = 0.0;
        self.winded = false;
        self.acting = Some(skill);
        self.swing = Swing::WindingUp { t: 0.0 };
        events.push(Event::SkillStarted { skill });
        self.moment(When::Used, Told::ALONE, events);
        // A Shadowstep may yet be given back: it sharpens as it lands.
        if skill != Skill::Shadowstep {
            self.practise(events);
        }
    }

    /// The attack button with a bow, staff or wand: held (or pressed), it
    /// draws or casts whenever the weapon is ready, as long as the mana
    /// lasts. An arrow costs [`ARROW_COST`] stamina as the draw starts, but
    /// like a light swing it is never refused: short of that, it takes what
    /// stamina is left.
    fn shooting_input(&mut self, controls: Controls, events: &mut Vec<Event>) {
        self.held = None;
        self.queued = None;
        let wants = controls.attack_held || controls.attack_pressed;
        if !wants || self.swing != Swing::Ready || self.stance != Stance::Open {
            return;
        }
        match self.weapon.attack {
            Attack::Magic => {
                if !self.pay_for_bolt(events) {
                    // A dry cast: nothing happens, and it costs the recovery.
                    self.swing = Swing::Recovering { t: 0.0 };
                    events.push(Event::OutOfMana);
                    return;
                }
            }
            Attack::Ranged => {
                // Winded, the arrow is still drawn, slowly, and the bar
                // says why.
                self.winded = !self.has_stamina_for(ARROW_COST);
                self.spend_on_attack(ARROW_COST);
                if self.winded {
                    events.push(Event::OutOfStamina);
                }
            }
            Attack::Melee => {}
        }
        self.stroke = Stroke::Light { step: 1 };
        self.strokes = self.strokes.wrapping_add(1);
        self.swing = Swing::WindingUp { t: 0.0 };
        events.push(Event::SwingStarted);
    }
}

/// Something that happened this tick, for sound, screen effects and the HUD.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    /// A trained passive did its work: whose sigil it is, and where, if
    /// anywhere but at the player.
    Perk {
        sigil: crate::sigils::Sigil,
        pos: Option<Vec2>,
    },
    /// A blast a passive set off, this wide. An [`Event::Struck`] for each
    /// enemy it caught comes before it.
    Blast {
        pos: Vec2,
        radius: f32,
    },
    /// An enemy at `pos` lost a little more blood to its Bleeding.
    Bled {
        kind: EnemyKind,
        pos: Vec2,
    },
    /// The player began an attack: a swing, a draw or a cast. A finisher or
    /// a heavy says so straight after.
    SwingStarted,
    /// The swing landed on at least one enemy, dealing `damage` to each.
    SwingHit {
        damage: f32,
        stroke: Stroke,
    },
    /// The swing landed on nothing.
    SwingMissed,
    /// An enemy at `pos` noticed the player.
    EnemyNoticed {
        kind: EnemyKind,
        pos: Vec2,
    },
    /// An enemy at `pos` took a blow: a swing, a shot or a blast. Comes
    /// before the [`Event::SwingHit`], [`Event::ShotHit`] or
    /// [`Event::ShotSpent`] that dealt it, and before any death it caused.
    Struck {
        kind: EnemyKind,
        pos: Vec2,
    },
    /// An enemy at `pos` drew back to strike the player.
    EnemyWindup {
        kind: EnemyKind,
        pos: Vec2,
    },
    /// An enemy at `pos` stopped turning to follow the player: its blow is
    /// on its way down and goes where it now points (see [`TRACKING`]).
    EnemyCommitted {
        kind: EnemyKind,
        pos: Vec2,
    },
    /// An enemy's blow came down at the end of its windup. `reached` says
    /// whether the player was in its reach, arc and sight; if so, the
    /// player's own events that follow say how it turned out.
    EnemyBlow {
        kind: EnemyKind,
        pos: Vec2,
        reached: bool,
    },
    /// An enemy at `pos` loosed an arrow or cast a bolt at the end of its
    /// windup, in place of an [`Event::EnemyBlow`].
    EnemyShot {
        kind: EnemyKind,
        shot: ShotKind,
        pos: Vec2,
    },
    /// An enemy at `pos` gathered itself to charge the player (see
    /// [`Charge`]): the warning, [`Charge::brace`] seconds before it goes.
    EnemyBraced {
        kind: EnemyKind,
        pos: Vec2,
    },
    /// An enemy at `pos` set off on its charge. If it reaches the player an
    /// [`Event::EnemyBlow`] follows from where it does, as for any blow.
    EnemyCharged {
        kind: EnemyKind,
        pos: Vec2,
    },
    /// An enemy's charge ran into a wall at `pos`. If that leaves it
    /// reeling (see [`Charge::crash`]) its [`Event::EnemyStaggered`]
    /// follows.
    EnemyCrashed {
        kind: EnemyKind,
        pos: Vec2,
    },
    /// An enemy at `pos` sprang aside from a shot of the player's.
    EnemySidestepped {
        kind: EnemyKind,
        pos: Vec2,
    },
    /// An enemy at `pos` was thrown off balance: its poise broke or its blow
    /// was parried. When a blow broke it, this comes just before that blow's
    /// [`Event::Struck`].
    EnemyStaggered {
        kind: EnemyKind,
        pos: Vec2,
    },
    /// The boss at `pos` let the player go, who had left its lair, and
    /// turned for where it waits (see [`Mind::Returning`]).
    EnemyWithdrew {
        kind: EnemyKind,
        pos: Vec2,
    },
    /// The boss at `pos` is back where it waits and whole again, the fight
    /// with it as if it had never been.
    EnemyRestored {
        kind: EnemyKind,
        pos: Vec2,
    },
    /// A blow reached the boss at `pos` and did nothing to it (see
    /// [`Enemy::is_beyond_harm`]).
    Unharmed {
        kind: EnemyKind,
        pos: Vec2,
    },
    /// An enemy at `pos` began to work up to a feat: the warning, its
    /// windup before it comes.
    EnemyFeat {
        kind: EnemyKind,
        feat: Feat,
        pos: Vec2,
    },
    /// An enemy at `pos` brought its feat off. What came of it follows: the
    /// player's own events for a slam, an [`Event::EnemyShot`] for a spell.
    EnemyFeatDone {
        kind: EnemyKind,
        feat: Feat,
        pos: Vec2,
    },
    /// A blow, a shot or a blast was turned by the shield of an enemy at
    /// `pos` (see [`Guard`]). It comes where the blow's [`Event::Struck`]
    /// would, and in its place, unless what got through was the death of
    /// it: then it is struck and slain as by any blow.
    EnemyGuarded {
        kind: EnemyKind,
        pos: Vec2,
    },
    /// A blow on its shield broke the footing of an enemy at `pos`, and
    /// its guard with it. Its [`Event::EnemyStaggered`] comes just before,
    /// and the blow's [`Event::EnemyGuarded`] just after.
    EnemyGuardBroken {
        kind: EnemyKind,
        pos: Vec2,
    },
    /// A gob of fire came down at `pos` and lit the floor `radius` round it
    /// (see [`Lob`]). What it landed on follows: the player's own events,
    /// then an [`Event::Struck`] for each enemy caught.
    LobLanded {
        kind: EnemyKind,
        pos: Vec2,
        radius: f32,
    },
    /// A burning floor took its toll of the player (see [`Blaze`]):
    /// `damage` of it got past their armour.
    Burned {
        damage: f32,
    },
    /// An enemy's hook bit into the player, who stood at `pos` (see
    /// [`Hook`]). The player's own events for the blow come just before.
    Hooked {
        kind: EnemyKind,
        pos: Vec2,
    },
    /// An enemy's hook fell at `pos`: blocked, parried, stopped by a wall,
    /// or at the end of its chain with nothing caught.
    HookFell {
        kind: EnemyKind,
        pos: Vec2,
    },
    /// The hooked player came free at `pos`: hauled all the way in, torn
    /// loose by a dodge, or let go by a thrower that reeled or fell.
    HookFreed {
        kind: EnemyKind,
        pos: Vec2,
    },
    /// An enemy already slain burst at `pos` (see [`Burst`]). What it did
    /// follows: the player's own events, then an [`Event::Struck`] for each
    /// enemy caught.
    EnemyBurst {
        kind: EnemyKind,
        pos: Vec2,
    },
    /// A blow of the player's left poison in an enemy at `pos` (see
    /// [`crate::poison`]); `share` is how strong it now is there, 0 to 1.
    /// After the blow's own [`Event::Struck`].
    Poisoned {
        kind: EnemyKind,
        pos: Vec2,
        share: f32,
    },
    /// The poison in an enemy at `pos` took its toll, twice a second. Any
    /// death it causes follows.
    PoisonBit {
        kind: EnemyKind,
        pos: Vec2,
    },
    /// The player burst a smoke bomb at `pos` (see [`crate::smoke`]).
    SmokeBurst {
        pos: Vec2,
    },
    /// A frost flask burst at `pos`, or a Winterhem's cold did (see
    /// [`crate::frost`]).
    FrostBurst {
        pos: Vec2,
    },
    /// A Second Grave Ring got the player up from a killing blow.
    GraveRefused,
    /// An enemy was slain at `pos`. Its loot is rolled from `loot_seed`.
    EnemyDied {
        kind: EnemyKind,
        elite: bool,
        pos: Vec2,
        loot_seed: u64,
    },
    /// A blow landed on the player; `damage` of it got past their armour.
    PlayerHit {
        damage: f32,
    },
    PlayerDied,
    /// The chain's finisher began (straight after its [`Event::SwingStarted`]).
    Finisher,
    /// A heavy swing was loosed, `charge` 0 to 1 (straight after its
    /// [`Event::SwingStarted`]).
    HeavySwing {
        charge: f32,
    },
    /// The player began a dodge.
    DodgeStarted,
    /// A blow passed through the player early in a dodge.
    Evaded,
    /// A blow was taken on the guard; `damage` of it got through the
    /// guard and the armour both.
    Blocked {
        damage: f32,
    },
    /// A blow was parried: it did nothing, and left its attacker open.
    Parried,
    /// The guard gave way under a blow there was no stamina left to hold;
    /// the blow's [`Event::PlayerHit`] follows.
    GuardBroken,
    /// Too winded to dodge or to loose a heavy.
    OutOfStamina,
    /// An arrow was loosed or a bolt cast.
    ShotFired {
        kind: ShotKind,
    },
    /// The player fired their flintlock (see [`crate::flintlock`]): where
    /// its muzzle was, and the way it pointed, one tile long. It leaves in
    /// place of a [`Event::ShotFired`].
    Gunshot {
        pos: Vec2,
        dir: Vec2,
    },
    /// A shot struck an enemy at `pos`.
    ShotHit {
        kind: ShotKind,
        pos: Vec2,
    },
    /// A shot hit a wall or a chest, or ran out of range, at `pos`; or an
    /// enemy's shot reached the player there (the player's own events,
    /// just before, say how that turned out).
    ShotSpent {
        kind: ShotKind,
        pos: Vec2,
    },
    /// Tried to cast without the mana for it.
    OutOfMana,
    /// The player began a skill: its cost is paid, its cooldown has begun
    /// and its windup starts (see [`Fighter::acting`]). In place of an
    /// [`Event::SwingStarted`].
    SkillStarted {
        skill: Skill,
    },
    /// A skill took effect, at the end of its windup, with the player at
    /// `pos` (for Blink, where they stepped from: they are at the far end
    /// by now). It comes first; what the skill struck or loosed follows in
    /// the same tick, as it would for any blow or shot: Whirl's
    /// [`Event::Struck`]s and its [`Event::SwingHit`] or
    /// [`Event::SwingMissed`], War Cry's [`Event::EnemyStaggered`]s,
    /// Volley's three [`Event::ShotFired`] and Piercing Shot's one, Nova's
    /// [`Event::Struck`]s.
    SkillLanded {
        skill: Skill,
        pos: Vec2,
    },
    /// A skill key was pressed and the skill did not start. For want of
    /// stamina or mana, an [`Event::OutOfStamina`] or [`Event::OutOfMana`]
    /// comes just before.
    SkillRefused {
        skill: Skill,
        why: Refusal,
    },
    /// A prop at `pos` took a blow and still stands. Comes before the
    /// [`Event::SwingHit`], [`Event::ShotHit`] or [`Event::ShotSpent`] that
    /// dealt it.
    PropStruck {
        kind: PropKind,
        pos: Vec2,
    },
    /// A prop at `pos` was smashed. Comes where [`Event::PropStruck`]
    /// would. What it held, if anything, is rolled from `loot_seed`.
    PropBroken {
        kind: PropKind,
        pos: Vec2,
        loot_seed: u64,
    },
    /// A worn enchant did its work on something that just happened: Riposte
    /// on the blow after a parry, Thorns on an attacker, Slipstream and
    /// Feint on a blow dodged (Feint after the [`Event::EnemyStaggered`], if
    /// it broke the attacker's footing), Resolve on a block, Practised on a
    /// skill used (a Shadowstep, once it has landed), Bracing on a potion
    /// drunk (told by the world, before the fight's own), Ambush on the
    /// unaware, Flurry on reaching its full count, and Reaver, Siphoning and
    /// Plunder on a kill, straight after its [`Event::EnemyDied`]. The steady
    /// ones that had a hand in a blow (Leeching, Cruel and the like: see
    /// [`strike_as`]) are told after its [`Event::Struck`] too, for the eye
    /// alone: they make no sound. Steady is also told as a shot takes its
    /// full share, after its [`Event::ShotFired`].
    Proc {
        enchant: Enchant,
    },
    /// One on the player's side got up out of the floor at `pos` (see
    /// [`crate::allies`]).
    AllyRose {
        kind: EnemyKind,
        pos: Vec2,
    },
    /// An ally's blow came down at `pos`. If it `landed` the
    /// [`Event::Struck`] of what it hit follows.
    AllyBlow {
        kind: EnemyKind,
        pos: Vec2,
        landed: bool,
    },
    /// An ally at `pos` took a blow.
    AllyStruck {
        kind: EnemyKind,
        pos: Vec2,
    },
    /// An ally at `pos` was slain, or its time was up.
    AllyFell {
        kind: EnemyKind,
        pos: Vec2,
    },
    /// What a skill left behind it has run out or been used up: Iron Body's
    /// few breaths, Second Nature's while, a Shadowstep's moment unseen. And
    /// a Nova's blast has struck the last of those it caught.
    SkillEnded {
        skill: Skill,
    },
    /// The Monk's. An enemy a Palm Strike drove back was stopped short at
    /// `pos`, by a wall or by another in its way. Its [`Event::Struck`]
    /// follows.
    Slammed {
        kind: EnemyKind,
        pos: Vec2,
    },
    /// The Monk's. What Iron Body held went out in a blow: `damage` more
    /// than the blow's own. Just before that blow's [`Event::Struck`].
    ForceLoosed {
        damage: f32,
    },
    /// The Necromancer's. A Death Mark settled on the enemy at `pos`.
    Marked {
        kind: EnemyKind,
        pos: Vec2,
    },
    /// The Necromancer's. One of the raised burst at `pos`, unbound. An
    /// [`Event::Struck`] for each enemy it caught follows.
    AllyBurst {
        kind: EnemyKind,
        pos: Vec2,
    },
    /// The Swashbuckler's. En Garde turned a blow and answered it with a
    /// thrust at the enemy at `pos`. The blow's [`Event::Parried`] comes
    /// just before, and the thrust's [`Event::Struck`] follows.
    Countered {
        kind: EnemyKind,
        pos: Vec2,
    },
    /// The Rogue's. Coup de Grace took at once what the poison in the
    /// enemy at `pos` had still to take; `share` is how strong that poison
    /// was, 0 to 1. Just before the stab's [`Event::Struck`].
    PoisonSpent {
        kind: EnemyKind,
        pos: Vec2,
        share: f32,
    },
    /// An enemy went from `from` and came out at `to` that instant (see
    /// [`Blink`]). Its [`Event::EnemyFeatDone`] comes just before; one of
    /// those with none of these after it found nowhere to go, and stayed.
    EnemyBlinked {
        kind: EnemyKind,
        from: Vec2,
        to: Vec2,
    },
    /// Somebody stepped on the plate of a trap (see [`crate::traps`]),
    /// the middle of whose slab is at `pos`: it has clicked and sunk.
    PlateSprung {
        pos: Vec2,
    },
    /// A dart left a trap's slit, whose mouth is at `pos`, along the unit
    /// vector `dir`. One comes for every dart.
    DartLoosed {
        pos: Vec2,
        dir: Vec2,
    },
    /// The plate at `pos` has come up again, armed.
    PlateReset {
        pos: Vec2,
    },
    /// Spikes have come up through the plate at `pos`. An [`Event::Struck`]
    /// for each enemy on them follows.
    SpikesUp {
        pos: Vec2,
    },
    /// A trap's nozzle, whose mouth is at `pos`, has begun to throw fire
    /// along the unit vector `dir`.
    JetLit {
        pos: Vec2,
        dir: Vec2,
    },
    /// The plate at `pos` has let out a cloud of gas.
    GasVented {
        pos: Vec2,
    },
    /// Fire has reached the gas that hung `radius` round `pos`, and it has
    /// gone up. An [`Event::Struck`] for each enemy in it follows.
    GasLit {
        pos: Vec2,
        radius: f32,
    },
    /// The gas the player breathed in took its toll, twice a second:
    /// `damage` of their health.
    Choked {
        damage: f32,
    },
}

/// Walking distance to the player from every tile, for enemies that cannot
/// see them. Rebuilt only when the player changes tile, or the ground does.
/// A tile some are wary of is further than it looks.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Flow {
    origin: Option<(i32, i32)>,
    width: i32,
    height: i32,
    dist: Vec<u16>,
}

const UNREACHABLE: u16 = u16::MAX;

impl Flow {
    /// Measures the way to `origin` from everywhere, no way through what the
    /// grid or `blocked` closes, and each tile of `wary`
    /// [`crate::traps::WARY`] steps further off than it lies: gone round
    /// where the way round is not so much longer, and crossed where it is or
    /// there is none.
    fn rebuild(
        &mut self,
        grid: &impl TileGrid,
        blocked: &[(i32, i32)],
        wary: &[(i32, i32)],
        origin: (i32, i32),
    ) {
        let (w, h) = grid.size();
        self.width = w as i32;
        self.height = h as i32;
        self.origin = Some(origin);
        self.dist.clear();
        self.dist.resize((w * h) as usize, UNREACHABLE);
        if origin.0 < 0 || origin.1 < 0 || origin.0 >= self.width || origin.1 >= self.height {
            return;
        }
        let index = |x: i32, y: i32| (y * w as i32 + x) as usize;
        self.dist[index(origin.0, origin.1)] = 0;
        // The nearest first, so that each tile is measured once and for
        // all when it is first reached.
        let mut queue = std::collections::BinaryHeap::from([Reverse((0, origin))]);
        while let Some(Reverse((d, (x, y)))) = queue.pop() {
            if d >= UNREACHABLE - 1 - crate::traps::WARY || d > self.dist[index(x, y)] {
                continue;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 || nx >= self.width || ny >= self.height {
                    continue;
                }
                if grid.blocks(nx, ny) || blocked.contains(&(nx, ny)) {
                    continue;
                }
                // A plate's tile is itself the further off, and not the way
                // on from it: every step is then to a nearer tile, whoever
                // stands where.
                let on_plate = wary.contains(&(nx, ny));
                let far = d + 1 + if on_plate { crate::traps::WARY } else { 0 };
                let slot = &mut self.dist[index(nx, ny)];
                if far < *slot {
                    *slot = far;
                    queue.push(Reverse((far, (nx, ny))));
                }
            }
        }
    }

    /// Measures the way to `origin` ([`Flow::rebuild`]), unless that is
    /// where it leads already.
    pub(crate) fn lead_to(
        &mut self,
        grid: &impl TileGrid,
        blocked: &[(i32, i32)],
        wary: &[(i32, i32)],
        origin: (i32, i32),
    ) {
        if self.origin != Some(origin) {
            self.rebuild(grid, blocked, wary, origin);
        }
    }

    fn at(&self, x: i32, y: i32) -> u16 {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            return UNREACHABLE;
        }
        self.dist[(y * self.width + x) as usize]
    }

    /// The neighbouring tile one step closer to the player for a body of
    /// `radius` at `from`, if there is one: one it can walk straight to
    /// past `solids`, if any is. (Beside a prop, on the prop's own tile, the
    /// nearest may lie behind it.)
    pub(crate) fn next_step(
        &self,
        solids: &[(Vec2, f32)],
        from: Vec2,
        radius: f32,
    ) -> Option<(i32, i32)> {
        let tile = tile_of(from);
        let here = self.at(tile.0, tile.1);
        [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .into_iter()
            .map(|(dx, dy)| (tile.0 + dx, tile.1 + dy))
            .filter(|&(x, y)| self.at(x, y) < here)
            .min_by_key(|&next| {
                let shut = solid_in_the_way(solids, from, tile_centre(next), radius);
                (shut, self.at(next.0, next.1))
            })
    }
}

pub(crate) fn tile_of(p: Vec2) -> (i32, i32) {
    (p.x.floor() as i32, p.y.floor() as i32)
}

pub(crate) fn tile_centre(t: (i32, i32)) -> Vec2 {
    Vec2::new(t.0 as f32 + 0.5, t.1 as f32 + 0.5)
}

/// Whether nothing solid lies on the straight line from `a` to `b`.
pub fn line_of_sight(grid: &impl TileGrid, a: Vec2, b: Vec2) -> bool {
    let d = b - a;
    let len = d.length();
    if len < 1e-5 {
        return true;
    }
    if grid.blocks(tile_of(a).0, tile_of(a).1) {
        return false;
    }
    interact::facing_tile(grid, a, d, len).is_none()
}

/// Whether a body of `radius` can walk straight from `a` to `b`: both of its
/// shoulders have a clear line.
pub(crate) fn clear_walk(grid: &impl TileGrid, a: Vec2, b: Vec2, radius: f32) -> bool {
    let Some(dir) = (b - a).try_normalize() else {
        return true;
    };
    let side = dir.perp() * radius;
    line_of_sight(grid, a + side, b + side) && line_of_sight(grid, a - side, b - side)
}

/// Whether a body of `radius` walking straight from `a` to `b` would run
/// into one of `solids` (each a centre and a radius) on the way. One it is
/// already beside or has passed is not in its way.
pub(crate) fn solid_in_the_way(solids: &[(Vec2, f32)], a: Vec2, b: Vec2, radius: f32) -> bool {
    /// How far into a solid's edge a body may brush and still be past it.
    const BRUSH: f32 = 0.03;
    let along = b - a;
    let len2 = along.length_squared();
    if len2 < 1e-9 {
        return false;
    }
    solids.iter().any(|&(centre, r)| {
        let t = (centre - a).dot(along) / len2;
        t > 0.0 && (a + along * t.min(1.0)).distance(centre) < r + radius - BRUSH
    })
}

/// Whether a shot of the player's, flying as it is, will reach the body of
/// `e` within `seconds`.
fn shot_coming(shots: &[Shot], e: &Enemy, seconds: f32) -> bool {
    let near = e.stats.radius + SHOT_RADIUS + SIDESTEP_MARGIN;
    shots.iter().any(|s| {
        s.side == Side::Player
            && s.passes(e.pos, near)
            && (e.pos - s.pos).dot(s.dir) - near <= s.speed * seconds
    })
}

/// Whoever one that blinks is getting away from (see [`blink_spot`]).
#[derive(Debug, Clone, Copy)]
struct Fled {
    /// Where they stand.
    pos: Vec2,
    /// The way they face, if that is known: the player's, and not an
    /// ally's.
    forward: Option<Vec2>,
    /// Where the player stands, who may not be the one it flees.
    player: Vec2,
}

/// Every living enemy and everyone who stands with the player, as a middle
/// and a radius.
fn bodies(enemies: &[Enemy], standing: &[allies::Standing]) -> Vec<(Vec2, f32)> {
    let enemies = enemies
        .iter()
        .filter(|e| e.is_alive())
        .map(|e| (e.pos, e.stats.radius));
    enemies
        .chain(standing.iter().map(|a| (a.pos, a.radius)))
        .collect()
}

/// Where `e`, blinking, comes out (see [`Blink`]), if there is anywhere. The
/// places tried are three rings of sixteen round the one it flees, from
/// [`Blink::nearest`] to [`Blink::furthest`] tiles off. One will do if it
/// is open floor with room for its body, clear of every one of `solids` and
/// `bodies`, in sight of the one it flees, somewhere the player could walk
/// to (so never behind a locked door, or in a room nobody has found), no
/// nearer the player than [`Blink::nearest`], [`BLINK_HOP`] or more from
/// where it stands, and out of the way of every shot of the player's still
/// flying (it does not come out in front of the arrow it went from). Of
/// those that will do it takes one behind the back of
/// the one it flees, if any is and the way they face is known, and which
/// of them is for its own seed and how often it has blinked to say: the
/// same fight goes the same way twice.
fn blink_spot(
    grid: &impl TileGrid,
    flow: &Flow,
    solids: &[(Vec2, f32)],
    bodies: &[(Vec2, f32)],
    shots: &[Shot],
    blink: Blink,
    e: &Enemy,
    fled: Fled,
) -> Option<Vec2> {
    const RINGS: usize = 3;
    const SPOKES: usize = 16;
    let radius = e.stats.radius + BLINK_ROOM;
    let clear = e.stats.radius + SHOT_RADIUS + BLINK_ASIDE;
    let clear_of = |p: Vec2, others: &[(Vec2, f32)]| {
        others.iter().all(|&(at, r)| p.distance(at) >= r + radius)
    };
    let mut open: Vec<(Vec2, bool)> = Vec::new();
    for ring in 0..RINGS {
        let share = ring as f32 / (RINGS - 1) as f32;
        let off = blink.nearest + (blink.furthest - blink.nearest) * share;
        for spoke in 0..SPOKES {
            // Each ring half a spoke round from the last.
            let turn = (spoke as f32 + 0.5 * ring as f32) / SPOKES as f32 * std::f32::consts::TAU;
            let out = Vec2::from_angle(turn);
            let p = fled.pos + out * off;
            let (x, y) = tile_of(p);
            let fits = p.distance(e.pos) >= BLINK_HOP
                && p.distance(fled.player) >= blink.nearest - 1e-3
                && !grid.blocks(x, y)
                && !collision::overlaps_wall(grid, p, radius)
                && flow.at(x, y) != UNREACHABLE
                && line_of_sight(grid, fled.pos, p)
                && clear_of(p, solids)
                && clear_of(p, bodies)
                && !shots
                    .iter()
                    .any(|s| s.side == Side::Player && s.passes(p, clear));
            if fits {
                let behind = fled.forward.is_some_and(|f| out.dot(f) <= BLINK_BEHIND);
                open.push((p, behind));
            }
        }
    }
    if open.iter().any(|&(_, behind)| behind) {
        open.retain(|&(_, behind)| behind);
    }
    if open.is_empty() {
        return None;
    }
    let mut rng = Rng::for_floor(e.loot_seed, e.blinked, BLINK_SALT);
    Some(open[rng.below(open.len())].0)
}

/// One blow against an enemy: a swing, a shot or the edge of a blast. The
/// player's side decides what goes into it; [`strike`] decides what it does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Blow {
    pub damage: f32,
    /// The way it drives the enemy: a unit vector on the ground.
    pub dir: Vec2,
    /// Tiles it pushes an ordinary enemy back.
    pub knockback: f32,
    /// How hard it lands against the enemy's footing: it comes off the
    /// enemy's poise, and a blow that empties it staggers the enemy.
    pub impact: f32,
}

/// How a blow that reached the player turned out (see [`Fighter::receive`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Outcome {
    /// It landed in full.
    Hit,
    /// Taken on a raised guard.
    Blocked,
    /// Turned aside at the last moment, leaving the attacker open.
    Parried,
    /// It passed through where the player had been.
    Dodged,
}

/// What a shot struck directly as it landed, which its blast then spares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direct {
    /// A wall, a chest or nothing at all.
    Nothing,
    /// The enemy at this index.
    Enemy(usize),
    Player,
}

/// Lands `blow` on `enemy`. A blow wakes an idle enemy and kills one out of
/// health. Its impact comes off the enemy's poise. While the poise holds,
/// the blow does not interrupt it: it keeps chasing or follows its own blow
/// through, and is knocked back only [`STEADY_KNOCKBACK`] as far. A blow
/// that empties it staggers the enemy (see [`Mind::Staggered`]) and knocks
/// it back in full. Blows that land on a staggered enemy deal
/// [`STAGGERED_DAMAGE`] times as much but shove it no further than a steady
/// one, so it stays within reach to be punished. Knockback carries the enemy back over
/// the next few ticks (see [`KNOCK_TIME`]); a sub-boss or boss is never
/// moved. The killing blow shoves the body back in full, and sets one that
/// bursts swelling (see [`Burst`]).
///
/// A stagger it causes is announced just before its [`Event::Struck`], so
/// the struck event still comes straight before the hit that dealt it.
/// `_grid` is unused: walls are met as the knockback carries the enemy.
///
/// One that is beyond harm (see [`Enemy::is_beyond_harm`]) is not harmed,
/// moved or roused by any blow: all that is told of it is that the blow did
/// nothing ([`Event::Unharmed`]).
///
/// Returns the health the blow took: its damage, or what the enemy had
/// left if that was less.
pub(crate) fn strike(
    _grid: &impl TileGrid,
    enemy: &mut Enemy,
    blow: Blow,
    events: &mut Vec<Event>,
) -> f32 {
    if enemy.is_beyond_harm() {
        events.push(Event::Unharmed {
            kind: enemy.kind,
            pos: enemy.pos,
        });
        return 0.0;
    }
    let reeling = enemy.is_staggered();
    // Struck unawares, it cries out (or falls loudly), killed or not.
    let unawares = enemy.mind == Mind::Idle;
    enemy.alarm |= unawares;
    // A shield that is up turns what comes at its front.
    let turned = enemy.kind.guard().filter(|g| enemy.turns(g, blow.dir));
    let damage = match turned {
        Some(guard) => blow.damage * guard.through,
        None if reeling => blow.damage * STAGGERED_DAMAGE,
        None => blow.damage,
    } * enemy.marked_harm();
    if turned.is_some() {
        enemy.blocked = BLOCKED_TIME;
    }
    let dealt = damage.min(enemy.health).max(0.0);
    enemy.health -= damage;
    enemy.hurt = HURT_TIME;
    enemy.since_hit = 0.0;
    // What the shield took draws no blood, unless it is the death of it.
    if turned.is_none() || enemy.health <= 0.0 {
        let share = enemy.wound.map_or(0.0, |w| w.share);
        enemy.wound = Some(Wound {
            dir: blow.dir,
            share: share + dealt / enemy.stats.max_health.max(1.0),
        });
    }
    // Whoever struck it is right there, smoke or no smoke.
    enemy.lost = 0.0;
    let push = blow.dir * blow.knockback;
    let mut struck = Event::Struck {
        kind: enemy.kind,
        pos: enemy.pos,
    };
    if enemy.health <= 0.0 {
        enemy.shove(push);
        events.push(struck);
        enemy.fall(events);
        return dealt;
    }
    if unawares {
        enemy.rouse();
    }
    // A blow the shield turned is told as that, and not as a blow on the
    // body.
    if turned.is_some() {
        struck = Event::EnemyGuarded {
            kind: enemy.kind,
            pos: enemy.pos,
        };
    }
    let mut broken = false;
    if !reeling {
        enemy.poise -= blow.impact.max(0.0) * turned.map_or(1.0, |g| g.impact);
        if enemy.poise <= 0.0 {
            // A guard that breaks leaves it open for longer than a blow
            // that only unsteadies it.
            let length = turned.map_or(enemy.stagger_time(), |g| g.broken);
            enemy.stagger(length, events);
            if turned.is_some() {
                events.push(Event::EnemyGuardBroken {
                    kind: enemy.kind,
                    pos: enemy.pos,
                });
            }
            broken = true;
        }
    }
    events.push(struck);
    enemy.shove(if broken {
        push
    } else {
        push * STEADY_KNOCKBACK
    });
    dealt
}

/// The share of all it can add at which Berserk has a hand in a blow worth
/// telling of: more than half way down to where it is at its full.
const FURY_TOLD: f32 = 0.5;

/// How a blow of the player's reached its enemy, which decides what the
/// worn enchants make of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Hit {
    /// The weapon itself, swung with this stroke.
    Swing(Stroke),
    /// An arrow or a bolt, striking the enemy it met.
    Shot,
    /// The edge of a bolt's blast.
    Blast,
}

/// Lands a blow of the player's own on `enemy` (see [`strike`]), with what
/// the player's trait and worn enchants ([`Fighter::gear`]) make of it. One
/// that is beyond harm (see [`Enemy::is_beyond_harm`]) is beyond that too.
///
/// The enchants' shares of damage add together: Cruel's against the
/// staggered (who reel for longer too, see [`Mind::Staggered`]), Ambush's
/// against one that has not noticed the player, Giant-slayer's against big game (an elite, a sub-boss or a boss),
/// Berserk's as health falls, Defiant's while a Ward holds, and for a swing
/// Steady's and, in a parry's wake, Riposte's (a shot took Steady's as it was
/// loosed, and cannot answer a parry). Magic on hit is added to a swing or a
/// shot, not to a blast, whatever the stroke. The impact is more by what is
/// worn, and by Brittle against the chilled. Then, against big game, the
/// damage is multiplied by [`Fighter::big_game`]. Last of all
/// a swing takes with it whatever Iron Body has held back
/// ([`Fighter::loose_force`]).
///
/// Of the health the blow takes, [`Fighter::life_steal`] and Leeching's
/// share come back to the player, up to their maximum; Leeching gives
/// [`LEECH_SHOT_SHARE`] as much from a shot or a blast. The dead are given
/// nothing back. A kill gives what [`Fighter::reap`] does.
///
/// Rending leaves a dose of bleeding in one that was staggered already and
/// lived, off a direct hit alone, and not off a shot that a rule loosed.
/// Barbed Oil ([`Fighter::oiled`]) leaves one in anyone who lived through
/// such a hit, and has one hit fewer left for it.
///
/// Each enchant that had a hand in the blow is told of with an
/// [`Event::Proc`]: Cruel, Ambush and Giant-slayer when they added to it,
/// Brittle when it broke the enemy's footing, Steady at its full share,
/// Berserk from [`FURY_TOLD`] of its own, Defiant while a Ward holds,
/// Leeching when there was health to give back and Rending when it drew
/// blood.
fn strike_as(
    fighter: &mut Fighter,
    grid: &impl TileGrid,
    enemy: &mut Enemy,
    mut blow: Blow,
    how: Hit,
    events: &mut Vec<Event>,
) {
    // No enchant has a hand in a blow that does nothing.
    if enemy.is_beyond_harm() {
        strike(grid, enemy, blow, events);
        return;
    }
    let gear = fighter.gear;
    let big = enemy.elite || enemy.kind.is_boss_tier();
    let mut foe = Foe::of(enemy, blow.dir);
    let unaware = foe.unaware || fighter.knack.opening > 0.0;
    let reeling = foe.staggered;
    let swung = matches!(how, Hit::Swing(_));
    let raging = gear.berserk > 0.0 && fighter.fury() >= FURY_TOLD * gear.berserk;
    let defiance = fighter.defiance();
    let mut share = fighter.fury() + defiance + fighter.more(&foe, how);
    if reeling {
        share += gear.cruel;
    }
    if unaware {
        share += gear.ambush;
    }
    if big {
        share += gear.giant;
    }
    if let Hit::Swing(_) = how {
        share += fighter.steadiness();
        if fighter.riposte > 0.0 {
            share += gear.riposte;
        }
    }
    blow.damage *= 1.0 + share.max(0.0);
    if how != Hit::Blast && !fighter.strikes_in_part() {
        blow.damage += gear.runed.max(0.0);
    }
    let brittle = if foe.chilled { gear.brittle } else { 0.0 };
    blow.impact *= (1.0 + gear.sunder).max(0.0) * (1.0 + brittle);
    if big {
        blow.damage *= fighter.big_game.max(0.0);
    }
    if swung {
        blow.damage += fighter.loose_force(enemy, blow.dir, events);
    }
    let slain_by = fighter.slays(enemy, &foe, how);
    if slain_by.is_some() {
        // Past any shield.
        blow.damage += 1.0e6;
    }
    let dealt = strike(grid, enemy, blow, events);
    let broke = !reeling && enemy.is_staggered();
    if let Some(sigil) = slain_by {
        events.push(Event::Perk {
            sigil,
            pos: Some(enemy.pos),
        });
    }
    let leech = match how {
        Hit::Swing(_) => gear.leech,
        Hit::Shot | Hit::Blast => gear.leech * LEECH_SHOT_SHARE,
    };
    let back = (fighter.life_steal.max(0.0) + leech.max(0.0)) * fighter.healing;
    let hurt = fighter.health < fighter.max_health && !fighter.is_dead();
    if back > 0.0 && !fighter.is_dead() {
        fighter.health = (fighter.health + dealt * back).min(fighter.max_health);
    }
    if let Hit::Swing(_) = how {
        crate::poison::envenom(fighter, enemy, events);
        foe.steeped = Foe::of(enemy, blow.dir).steeped;
    }
    if !enemy.is_alive() {
        if foe.unaware && fighter.has(Twist::SoftSoles) {
            enemy.alarm = false;
            fighter.tell(Twist::SoftSoles, Some(enemy.pos), events);
        }
        let plunder = matches!(how, Hit::Swing(Stroke::Finisher | Stroke::Heavy { .. }));
        fighter.reap(enemy.kind.kill_share(enemy.elite), plunder, events);
        if fighter.raises.is_some() {
            fighter.slain.extend(Slain::of(enemy));
        }
    }
    for (when, so) in [
        (When::Landed, true),
        (When::Broke, broke),
        (When::Slew, !enemy.is_alive()),
    ] {
        if so {
            let told = Told {
                foe: Some((&mut *enemy, foe)),
                how: Some(how),
                damage: dealt,
                ..Told::ALONE
            };
            fighter.moment(when, told, events);
        }
    }
    if unaware && gear.ambush > 0.0 {
        events.push(Event::Proc {
            enchant: Enchant::Ambush,
        });
    }
    // After the rules have answered, so that none answers this.
    let bleed = crate::poison::Lasting::Bleed;
    let direct = how != Hit::Blast && !fighter.knack.hushed;
    let rent = direct && reeling && fighter.lace(enemy, bleed, 1, gear.rending, events);
    if direct && fighter.oiled > 0 && fighter.lace(enemy, bleed, 1, 1.0, events) {
        fighter.oiled -= 1;
    }
    for (worked, enchant) in [
        (gear.leech > 0.0 && dealt > 0.0 && hurt, Enchant::Leeching),
        (gear.cruel > 0.0 && reeling, Enchant::Cruel),
        (rent, Enchant::Rending),
        (brittle > 0.0 && broke, Enchant::Brittle),
        (gear.giant > 0.0 && big, Enchant::GiantSlayer),
        (swung && fighter.is_steady(), Enchant::Steady),
        (raging, Enchant::Berserk),
        (defiance > 0.0, Enchant::Defiant),
    ] {
        if worked {
            events.push(Event::Proc { enchant });
        }
    }
}

/// `enemy`'s blow or charge of `damage` has reached the player, who stands
/// `offset` from it and looks along `player_forward`: the player takes it
/// as [`Fighter::receive`] decides, a parry throws the enemy off (see
/// [`Enemy::parried`]) and may be answered (see [`Fighter::answer`]), Feint
/// unsteadies it for a blow dodged (see [`Enemy::feinted`]), and Thorns
/// costs it a share of a blow that landed or was taken on the guard. That
/// does not shove or unsteady it, and can be the death of it. One that such
/// a blow leaves standing is chilled by Rimed, once in [`RIMED_EVERY`]
/// seconds.
fn land_on_player(
    grid: &impl TileGrid,
    enemy: &mut Enemy,
    fighter: &mut Fighter,
    damage: f32,
    offset: Vec2,
    player_forward: Vec2,
    events: &mut Vec<Event>,
) -> Outcome {
    let from = (-offset).try_normalize().unwrap_or(Vec2::NEG_Y);
    let foe = Foe::of(enemy, -from);
    let outcome = fighter.receive(damage, from, player_forward, events);
    fighter.blame(Some(Slayer::of(enemy)));
    if matches!(outcome, Outcome::Hit | Outcome::Blocked) {
        let told = Told {
            foe: Some((&mut *enemy, foe)),
            damage,
            from,
            ..Told::ALONE
        };
        fighter.moment(When::Struck, told, events);
    }
    if outcome == Outcome::Parried {
        enemy.parried(events);
        fighter.unfooted(enemy, foe, events);
        fighter.answer(grid, enemy, offset, events);
    }
    if outcome == Outcome::Dodged && fighter.gear.feint > 0.0 {
        enemy.feinted(fighter.gear.feint, events);
        fighter.unfooted(enemy, foe, events);
    }
    let thorns = fighter.gear.thorns;
    if thorns > 0.0 && matches!(outcome, Outcome::Hit | Outcome::Blocked) {
        let blow = Blow {
            damage: damage * thorns,
            dir: -from,
            knockback: 0.0,
            impact: 0.0,
        };
        events.push(Event::Proc {
            enchant: Enchant::Thorns,
        });
        strike(grid, enemy, blow, events);
        if !enemy.is_alive() {
            fighter.reap(enemy.kind.kill_share(enemy.elite), false, events);
        }
    }
    let rimed = fighter.gear.rimed;
    if rimed > enemy.chilled
        && fighter.frosted <= 0.0
        && matches!(outcome, Outcome::Hit | Outcome::Blocked)
        && enemy.is_alive()
    {
        fighter.frosted = RIMED_EVERY;
        enemy.chilled = rimed;
        events.push(Event::Proc {
            enchant: Enchant::Rimed,
        });
    }
    outcome
}

/// The room a floor's boss keeps to, and where in it the boss waits. The
/// boss never leaves it, and a player who does is let go (see
/// [`Mind::Returning`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lair {
    /// The room's north-west tile.
    pub tile: (i32, i32),
    /// How many tiles wide and deep the room is.
    pub size: (i32, i32),
    /// Where the boss stood when the floor was made.
    pub home: Vec2,
}

impl Lair {
    /// Whether `p` is on one of the room's own tiles: a doorway is not one.
    pub fn holds(&self, p: Vec2) -> bool {
        self.has(tile_of(p))
    }

    /// Whether the tile `(x, y)` is one of the room's own.
    pub fn has(&self, (x, y): (i32, i32)) -> bool {
        x >= self.tile.0
            && y >= self.tile.1
            && x < self.tile.0 + self.size.0
            && y < self.tile.1 + self.size.1
    }
}

/// The floor as one held to a room finds it: whatever is not the room's own
/// is wall to it, its doorways too. With no room to hold to, the floor as
/// it is.
struct Pen<'a, G> {
    grid: &'a G,
    lair: Option<Lair>,
}

impl<G: TileGrid> TileGrid for Pen<'_, G> {
    fn size(&self) -> (u32, u32) {
        self.grid.size()
    }

    fn tile(&self, x: i32, y: i32) -> dungeon::Tile {
        match self.lair {
            Some(lair) if !lair.has((x, y)) => dungeon::Tile::Wall,
            _ => self.grid.tile(x, y),
        }
    }
}

/// Everything that fights on one floor, and the player's own fighting state.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Combat {
    /// Those that have gone under the floor (see [`Burrow`]), out of
    /// [`Combat::enemies`] until they come up: nothing sees or strikes them
    /// there.
    pub under: Vec<Enemy>,
    pub enemies: Vec<Enemy>,
    /// Chests on this floor, open or shut: solid either way.
    pub chests: Vec<Chest>,
    /// The altars on this floor (see [`crate::altars`]), spent or not:
    /// solid either way. Put here with the props.
    pub altars: Vec<crate::altars::Altar>,
    /// Barrels, furniture and the like on this floor (see [`crate::decor`]):
    /// solid while they stand, and smashed by the player's blows. Put here
    /// by whoever furnishes the floor, after [`Combat::populate`].
    pub props: Vec<Prop>,
    /// What else stands on this floor and is solid, for good: each a centre
    /// and a radius. [Town]'s people and fixtures (see [`crate::town`]); a
    /// floor of the dungeon has none. Put here by whoever lays the place
    /// out, after [`Combat::populate`].
    pub fixed: Vec<(Vec2, f32)>,
    pub fighter: Fighter,
    /// Arrows and bolts in flight.
    pub shots: Vec<Shot>,
    /// Gobs of fire in the air (see [`Lob`]).
    pub lobs: Vec<Lobbed>,
    /// Patches of floor on fire.
    pub blazes: Vec<Blaze>,
    /// This floor's traps (see [`crate::traps`]), each with its kind, what
    /// its plate is doing and whether the player knows of it. Set by
    /// [`Combat::populate`].
    pub traps: Vec<Trap>,
    /// Clouds of gas hanging on the floor.
    pub clouds: Vec<Cloud>,
    /// Where torches burn that gas would catch from: those on the walls and
    /// the one in the player's hand. Set by the world each tick there is gas.
    pub flames: Vec<Vec2>,
    /// Those who fight on the player's side (see [`crate::allies`]).
    pub crew: Crew,
    /// Elites are this share more common than the depth makes them (a
    /// trait, see [`crate::traits::more_elites`]; 0 without). Set before
    /// [`Combat::populate`].
    pub more_elites: f32,
    /// The room this floor's boss keeps to (see [`Lair`]); `None` on a
    /// floor with no boss. Set by [`Combat::populate`].
    pub lair: Option<Lair>,
    /// Seconds the player has now been out of that room (see
    /// [`LAIR_GRACE`]); 0 while they are in it, or there is none.
    pub away: f32,
    pub(crate) flow: Flow,
    /// The way back to where the boss waits, from every tile (see
    /// [`Lair::home`]). Worked out when it is first wanted and again when
    /// the ground changes.
    way_home: Flow,
}

impl Combat {
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes away everything that is the floor's (its enemies, living and
    /// dead, its chests and props, its traps, what stands on it, what is in
    /// the air)
    /// and leaves the fight with none of it. The player's own state stays
    /// where it is. What is returned goes back with [`Combat::put_floor`].
    pub fn take_floor(&mut self) -> Combat {
        let mut floor = std::mem::take(self);
        std::mem::swap(&mut self.fighter, &mut floor.fighter);
        floor
    }

    /// Puts back what [`Combat::take_floor`] took, exactly as it was, in
    /// place of whatever floor the fight has now. The player's own state
    /// stays as it is now.
    pub fn put_floor(&mut self, mut floor: Combat) {
        std::mem::swap(&mut self.fighter, &mut floor.fighter);
        *self = floor;
    }

    /// Replaces this floor's enemies and chests with the ones `floor` calls
    /// for, and clears away the last floor's props. The player's own state
    /// carries over. Which ordinary enemy stands
    /// where, and which are elite, is rolled from `seed` and the floor's depth,
    /// and so is the loot seed of every enemy and chest. The one a secret
    /// room seals in ([`SpawnKind::Elite`]) is always an elite, and never of
    /// a kind that comes in packs: it has to be a match by itself.
    ///
    /// A kind that comes in packs ([`bestiary::Pack`]) stands where the
    /// floor puts it with the rest of its pack about it, each on a free tile
    /// of the same room that the floor's own rules allow an enemy
    /// ([`Floor::prowl`]). Only the first of a pack can be an elite. Where
    /// there is no room for a whole pack, one enemy stands alone instead
    /// ([`bestiary::loner`]).
    pub fn populate(&mut self, floor: &Floor, seed: u64) {
        let depth = floor.depth.max(1);
        let stratum = crate::strata::Stratum::at(depth);
        let mut rng = Rng::for_floor(seed, depth, 0xE1E);
        let mut loot = Rng::for_floor(seed, depth, LOOT_SEED_SALT);
        let mut arms = Rng::for_floor(seed, depth, ARMS_SALT);
        let mut packs = Rng::for_floor(seed, depth, PACK_SALT);
        // The rest of every pack, and the tiles they start on.
        let mut rest: Vec<Enemy> = Vec::new();
        let mut packed: Vec<(u32, u32)> = Vec::new();
        self.enemies.clear();
        self.under.clear();
        self.chests.clear();
        self.altars.clear();
        self.props.clear();
        self.fixed.clear();
        self.shots.clear();
        self.lobs.clear();
        self.blazes.clear();
        self.clouds.clear();
        self.fighter.ails = Default::default();
        self.traps = traps::lay(floor, seed);
        self.crew.dismiss();
        self.fighter.slain.clear();
        // A blow put off on the last floor does not land on this one.
        self.fighter.knack.deeds.clear();
        self.flow = Flow::default();
        self.way_home = Flow::default();
        self.lair = None;
        self.away = 0.0;
        for spawn in &floor.spawns {
            let pos = Vec2::new(spawn.x as f32 + 0.5, spawn.y as f32 + 0.5);
            let loot_seed = loot.next_u64();
            let enemy = match spawn.kind {
                SpawnKind::Enemy | SpawnKind::Elite => {
                    let mut kind = bestiary::spawn(Rank::Ordinary, stratum, &mut rng);
                    // What a secret room seals in is always an elite; out
                    // on the floor it is the luck of the depth.
                    let odds = elite_chance(depth) * (1.0 + self.more_elites);
                    let elite = spawn.kind == SpawnKind::Elite || rng.chance(odds);
                    if let Some(pack) = kind.def().pack {
                        let mut near = floor.prowl(spawn.x, spawn.y);
                        near.retain(|tile| {
                            !packed.contains(tile) && floor.traps.iter().all(|t| t.plate != *tile)
                        });
                        let lever = |tile| floor.gates.iter().any(|g| g.lever.at == tile);
                        let free = near.iter().filter(|&&tile| !lever(tile)).count();
                        if spawn.kind == SpawnKind::Elite || free + 1 < pack.least {
                            kind = bestiary::loner(Rank::Ordinary);
                        } else {
                            let more = pack.size(&mut packs) - 1;
                            near.truncate(PACK_SPREAD.max(more));
                            packs.shuffle(&mut near);
                            // Passed over only now, so that a pack that never
                            // drew a lever's tile stands where it always did.
                            for &(x, y) in near.iter().filter(|&&t| !lever(t)).take(more) {
                                let at = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                                packed.push((x, y));
                                rest.push(Enemy {
                                    loot_seed: packs.next_u64(),
                                    yaw: packs.range(0.0, std::f32::consts::TAU),
                                    ..Enemy::new(kind, false, depth, at)
                                });
                            }
                        }
                    }
                    // One that passes for a chest stands where one would.
                    let mut pos = pos;
                    if kind.ambush().is_some() {
                        let (x, y) = arrivals::lurk(floor, (spawn.x, spawn.y), &packed);
                        packed.push((x, y));
                        pos = tile_centre((x as i32, y as i32));
                    }
                    let enemy = Enemy::new(kind, elite, depth, pos);
                    match enemy_weapon(kind, elite, depth, &mut arms) {
                        Some(weapon) => enemy.wielding(weapon),
                        None => enemy,
                    }
                }
                SpawnKind::SubBoss => Enemy::new(
                    bestiary::spawn(Rank::SubBoss, stratum, &mut rng),
                    false,
                    depth,
                    pos,
                ),
                SpawnKind::Boss => {
                    self.lair = floor.room_at(spawn.x, spawn.y).map(|room| Lair {
                        tile: (room.x as i32, room.y as i32),
                        size: (room.w as i32, room.h as i32),
                        home: pos,
                    });
                    Enemy::new(
                        bestiary::spawn(Rank::Boss, stratum, &mut rng),
                        false,
                        depth,
                        pos,
                    )
                }
                SpawnKind::Chest => {
                    let tile = (spawn.x as i32, spawn.y as i32);
                    self.chests.push(Chest {
                        yaw: chest_facing(floor, tile),
                        ..Chest::new(tile, loot_seed)
                    });
                    continue;
                }
            };
            self.enemies.push(Enemy { loot_seed, ..enemy });
        }
        for e in self.enemies.iter_mut().chain(&mut rest) {
            e.practised();
        }
        // Give each a facing so a room of idle enemies is not a parade.
        for e in &mut self.enemies {
            e.yaw = rng.range(0.0, std::f32::consts::TAU);
            if e.disguised() {
                e.yaw = chest_facing(floor, tile_of(e.pos));
            }
        }
        self.enemies.append(&mut rest);
    }

    /// The tiles where whatever [`Combat::populate`] puts on `floor` starts,
    /// packs and all: what the furnishing leaves clear.
    pub fn starts(floor: &Floor, seed: u64) -> Vec<(i32, i32)> {
        let mut combat = Combat::new();
        combat.populate(floor, seed);
        combat.enemies.iter().map(|e| tile_of(e.pos)).collect()
    }

    /// The floor's tiles have changed (a secret door was found): what the
    /// enemies know of the way to the player is worked out afresh on the
    /// next tick, without waiting for the player to move.
    pub fn ground_changed(&mut self) {
        self.flow.origin = None;
        self.way_home.origin = None;
        self.crew.ground_changed();
    }

    /// Every enemy on the floor that can come to the player does, whether or
    /// not it could have seen or heard them. As with a cry
    /// ([`Combat::raise_alarms`]), one lying in wait keeps still, one lost in
    /// smoke hears nothing, and a boss heeds nobody out of its room; and one
    /// with no way to the player stays where it is shut in.
    pub fn rouse_everyone(
        &mut self,
        grid: &impl TileGrid,
        player_pos: Vec2,
        events: &mut Vec<Event>,
    ) {
        let (blocked, wary) = (self.blocked(), self.wary_of());
        let origin = tile_of(player_pos);
        self.flow.lead_to(grid, &blocked, &wary, origin);
        let deaf = self.lair.is_some_and(|lair| !lair.holds(player_pos));
        for e in &mut self.enemies {
            if e.mind != Mind::Idle || e.lost > 0.0 || e.disguised() || (deaf && e.kind.is_boss()) {
                continue;
            }
            let shut_in = self.flow.next_step(&[], e.pos, e.stats.radius).is_none();
            if shut_in && !line_of_sight(grid, e.pos, player_pos) {
                continue;
            }
            e.rouse();
            events.push(Event::EnemyNoticed {
                kind: e.kind,
                pos: e.pos,
            });
        }
    }

    /// The fight on this floor is over, the player gone from it (fallen,
    /// and not for good: see [`crate::revive`]): every enemy still up
    /// forgets them and waits where it stands as one that never noticed
    /// them, as hurt as it was, and the floor's boss is back where it
    /// waits and whole (as [`Mind::Returning`] leaves it). Nothing is left
    /// in the air or burning, and every trap is armed again.
    pub fn stand_down(&mut self) {
        let home = self.lair.map(|lair| lair.home);
        self.enemies.append(&mut self.under);
        for e in self.enemies.iter_mut().filter(|e| e.is_alive()) {
            e.mind = Mind::Idle;
            e.sprung = false;
            e.quickened = 0.0;
            e.alarm = false;
            e.running = false;
            e.spent = false;
            e.after = None;
            e.quarrel = None;
            e.chain = None;
            e.lost = 0.0;
            e.sidle = 0.0;
            e.knock = Vec2::ZERO;
            e.knock_left = 0.0;
            e.warded = false;
            if let Some(home) = home
                && e.kind.is_boss()
            {
                e.pos = home;
                e.health = e.stats.max_health;
                e.poise = e.stats.poise;
                e.ails = crate::poison::Ails::default();
                e.charge_wait = 0.0;
                e.slam_wait = 0.0;
                e.spell_wait = 0.0;
                e.breath_wait = 0.0;
            }
            e.prev_pos = e.pos;
        }
        self.shots.clear();
        self.lobs.clear();
        self.blazes.clear();
        self.clouds.clear();
        self.fighter.ails = Default::default();
        for trap in &mut self.traps {
            trap.reset();
        }
        self.away = 0.0;
        self.ground_changed();
    }

    /// Whether the floor's boss still stands. The way down stays sealed until
    /// it falls.
    pub fn boss_alive(&self) -> bool {
        self.enemies
            .iter()
            .any(|e| e.kind.is_boss() && e.is_alive())
    }

    /// Enemies still fighting.
    #[cfg(test)]
    pub fn alive(&self) -> usize {
        self.under.len() + self.enemies.iter().filter(|e| e.is_alive()).count()
    }

    /// One simulation tick.
    ///
    /// `player_pos` is where the player's own movement has put them this
    /// tick; a dodge carries them further (see [`Fighter::dashed`]), and
    /// they may be nudged so they do not stand inside an enemy or a chest.
    /// `controls` is what the player asks of their kit.
    pub fn tick(
        &mut self,
        grid: &impl TileGrid,
        player_pos: &mut Vec2,
        player_forward: Vec2,
        controls: Controls,
        dt: f32,
        events: &mut Vec<Event>,
    ) {
        self.fighter.dashed = Vec2::ZERO;
        self.fighter.knack.dealing = None;
        if !dt.is_finite() || dt <= 0.0 || !player_pos.is_finite() {
            return;
        }
        for e in self.enemies.iter_mut().chain(&mut self.under) {
            e.prev_pos = e.pos;
            e.hurt = (e.hurt - dt).max(0.0);
            e.wound = None;
        }
        self.fighter.hurt = (self.fighter.hurt - dt).max(0.0);
        for shot in &mut self.shots {
            shot.prev_pos = shot.pos;
        }

        // Bodies finish dying whatever else is going on.
        for e in &mut self.enemies {
            if let Mind::Dying { t } = &mut e.mind {
                *t += dt;
            }
        }
        self.enemies
            .retain(|e| !matches!(e.mind, Mind::Dying { t } if t >= DEATH_TIME));
        self.crew.settle(dt);
        // Opened lids finish swinging back the same way.
        for chest in &mut self.chests {
            if let Some(t) = &mut chest.opened {
                *t = (*t + dt).min(CHEST_OPEN_TIME);
            }
        }

        if self.fighter.is_dead() {
            return;
        }

        let regen = MANA_REGEN * self.fighter.mana_regen;
        self.fighter.mana = (self.fighter.mana + regen * dt).min(self.fighter.max_mana);
        // Health trickles back too, never past full (nor down to it, should
        // something have left it above).
        // Vigil quickens it while nothing on the floor has noticed them.
        let mut regen = self.fighter.health_regen;
        if self.fighter.gear.vigil > 0.0 && self.unnoticed() {
            regen *= 1.0 + self.fighter.gear.vigil;
        }
        let mended = self.fighter.health + regen * dt;
        self.fighter.health = mended.min(self.fighter.max_health.max(self.fighter.health));
        self.fighter.tick_stamina(controls.sprint, dt);
        self.fighter.tick_cooldowns(dt);
        self.look_about(*player_pos, dt);
        self.fighter.tick_iron(dt, events);
        self.fighter.tick_second_nature(dt, events);
        let from = *player_pos;
        self.fighter
            .tick_stance(grid, player_pos, player_forward, controls, dt, events);
        self.leave_cold(grid, from, dt, events);
        self.fighter.tick_gear(controls.move_dir != Vec2::ZERO, dt);
        self.tick_lunge(grid, player_pos, player_forward, dt);
        self.push_player_out(grid, player_pos);
        // Where the player now stands is where they are for this tick. Out
        // of the room of the floor's boss, nothing of theirs harms it.
        let out = self.lair.is_some_and(|lair| !lair.holds(*player_pos));
        self.away = if out { self.away + dt } else { 0.0 };
        for e in &mut self.enemies {
            e.warded = out && e.kind.is_boss();
        }
        let told = events.len();
        self.tick_swing(grid, player_pos, player_forward, controls, dt, events);
        let swung = |e: &Event| matches!(e, Event::SwingHit { .. });
        let struck = |e: &Event| matches!(e, Event::Struck { .. } | Event::EnemyGuarded { .. });
        let new = &events[told..];
        if new.iter().any(swung) && new.iter().any(struck) {
            self.crew.inspire();
        }
        self.tick_shots(grid, *player_pos, player_forward, dt, events);
        self.fighter.tick_unseen(dt, events);
        crate::poison::pass_on(&mut self.enemies, &self.fighter, grid, events);
        crate::poison::tick(&mut self.enemies, &mut self.fighter, dt, events);
        self.tick_marks(dt);

        let origin = tile_of(*player_pos);
        if self.flow.origin != Some(origin) {
            let (blocked, wary) = (self.blocked(), self.wary_of());
            self.flow.rebuild(grid, &blocked, &wary, origin);
        }
        if let Some(home) = self.lair.map(|lair| tile_of(lair.home))
            && self.way_home.origin != Some(home)
        {
            let (blocked, wary) = (self.blocked(), self.wary_of());
            self.way_home.rebuild(grid, &blocked, &wary, home);
        }
        self.tick_crew(grid, *player_pos, player_forward, dt, events);
        let haul = self.tick_enemies(grid, *player_pos, player_forward, dt, events);
        self.tick_under(grid, *player_pos, player_forward, dt, events);
        // En Garde's answer is a landed swing too.
        let answered = |e: &Event| matches!(e, Event::Countered { .. });
        if events[told..].iter().any(answered) {
            self.crew.inspire();
        }
        if haul != Vec2::ZERO {
            // Hooked, and hauled across the floor whatever their own feet
            // are doing: along walls, and not into anything solid.
            *player_pos = collision::move_circle(grid, *player_pos, haul, player::RADIUS);
            self.push_player_out(grid, player_pos);
        }
        self.separate(grid);
        // Nothing answers the fall of one that a rule itself felled.
        let own = events.len();
        self.do_deeds(grid, *player_pos, player_forward, dt, events);
        let own = own..events.len();
        self.settle_marks();
        self.tick_bursts(grid, *player_pos, player_forward, dt, events);
        self.tick_lobs(grid, *player_pos, player_forward, dt, events);
        self.tick_blazes(grid, *player_pos, dt, events);
        self.tick_traps(grid, *player_pos, player_forward, dt, events);
        let fallen: Vec<Vec2> = (told..events.len())
            .filter(|i| !own.contains(i))
            .filter_map(|i| match events[i] {
                Event::AllyFell { pos, .. } if self.fighter.raises.is_some() => Some(pos),
                _ => None,
            })
            .collect();
        for pos in fallen {
            let told = Told {
                at: Some(pos),
                ..Told::ALONE
            };
            self.fighter.moment(When::RaisedFell, told, events);
        }

        if self.fighter.is_dead() {
            self.fighter.health = 0.0;
            self.fighter.swing = Swing::Ready;
            self.fighter.acting = None;
            self.fighter.skill_queued = None;
            self.fighter.stance = Stance::Open;
            self.fighter.held = None;
            self.fighter.queued = None;
            events.push(Event::PlayerDied);
        }
    }

    /// The tiles that chests, altars, standing props and whatever is
    /// [`Combat::fixed`] close to whoever walks.
    pub(crate) fn blocked(&self) -> Vec<(i32, i32)> {
        // A portal opens anywhere, not on the middle of a tile: it closes
        // each whose middle it leaves no room to stand on.
        let fixed = self.fixed.iter().flat_map(|&(centre, radius)| {
            let (x, y) = tile_of(centre);
            (-1..=1)
                .flat_map(move |dy| (-1..=1).map(move |dx| (x + dx, y + dy)))
                .filter(move |&t| tile_centre(t).distance(centre) < radius + player::RADIUS)
        });
        self.chests
            .iter()
            .map(|c| c.tile)
            .chain(self.altars.iter().map(|a| tile_of(a.pos)))
            .chain(self.props.iter().filter(|p| p.stands()).map(|p| p.tile))
            .chain(fixed)
            .collect()
    }

    /// What one that blinks does not come out on, as [`Combat::solids`] and
    /// as many circles: everything solid, and the plates of the traps.
    fn no_landing(&self) -> Vec<(Vec2, f32)> {
        self.solids()
            .chain(self.traps.iter().map(|t| (t.slab(), traps::PLATE_HALF)))
            .collect()
    }

    /// Whether no living enemy on the floor has noticed the player: all of
    /// them idle, or none there at all. A boss that has let them go (see
    /// [`Mind::Returning`]) has them in mind no longer.
    pub fn unnoticed(&self) -> bool {
        self.under.is_empty()
            && self
                .enemies
                .iter()
                .filter(|e| e.is_alive())
                .all(|e| e.mind == Mind::Idle || e.is_returning())
    }

    /// Everything that stands on the floor and is solid, as a centre and a
    /// radius: the chests, the altars, the props not yet smashed, and
    /// whatever is [`Combat::fixed`].
    pub fn solids(&self) -> impl Iterator<Item = (Vec2, f32)> + '_ {
        self.chests
            .iter()
            .map(|c| (c.pos, CHEST_RADIUS))
            .chain(self.altars.iter().map(|a| (a.pos, ALTAR_RADIUS)))
            .chain(
                self.props
                    .iter()
                    .filter(|p| p.stands())
                    .map(|p| (p.pos, p.radius())),
            )
            .chain(self.fixed.iter().copied())
    }

    /// Lands `blows` of the player's on the prop at `index`: it is smashed,
    /// or takes the blow and stands. Says which in `events`. Does nothing to
    /// a prop already smashed.
    fn strike_prop(&mut self, index: usize, blows: u8, events: &mut Vec<Event>) {
        let prop = &mut self.props[index];
        if !prop.stands() {
            return;
        }
        let (kind, pos) = (prop.kind, prop.pos);
        if prop.strike(blows) {
            events.push(Event::PropBroken {
                kind,
                pos,
                loot_seed: prop.loot_seed,
            });
            // Its tile is open ground again.
            self.ground_changed();
        } else {
            events.push(Event::PropStruck { kind, pos });
        }
    }

    /// Keeps the player out of enemies, chests and standing props.
    ///
    /// A wall may undo part of a push, so solids push again until the player
    /// is clear of them. One who is in the corner behind a chest, whom no
    /// push gets out, is let walk out through it.
    fn push_player_out(&self, grid: &impl TileGrid, player_pos: &mut Vec2) {
        /// How far inside a solid still counts as clear of it.
        const BRUSH: f32 = 1e-3;
        /// How far inside one the player is with it and a corner either
        /// side of them, at the least.
        const SHUT_IN: f32 = 0.1;
        // How far inside the solid the player was.
        let push = |p: &mut Vec2, (centre, radius): (Vec2, f32)| {
            let offset = *p - centre;
            let inside = radius + player::RADIUS - offset.length();
            if inside > 0.0 {
                // Standing dead centre has no direction to leave by; pick one.
                let away = offset.try_normalize().unwrap_or(Vec2::X);
                // Walked, not set down there: that may be past a wall.
                *p = collision::move_circle(grid, *p, away * inside, player::RADIUS);
            }
            inside
        };
        let mut p = *player_pos;
        for e in self.enemies.iter().filter(|e| e.is_alive()) {
            push(&mut p, (e.pos, e.stats.radius));
        }
        let mut inside = 0.0f32;
        for _ in 0..16 {
            inside = 0.0;
            for solid in self.solids() {
                inside = inside.max(push(&mut p, solid));
            }
            if inside <= BRUSH {
                break;
            }
        }
        if inside < SHUT_IN {
            *player_pos = p;
        }
    }

    /// The weapon's own clock, then what the attack button asks of it.
    fn tick_swing(
        &mut self,
        grid: &impl TileGrid,
        player_pos: &mut Vec2,
        forward: Vec2,
        controls: Controls,
        dt: f32,
        events: &mut Vec<Event>,
    ) {
        let weapon = self.fighter.weapon;
        let (windup, recover) = self.fighter.swing_times();
        match self.fighter.swing {
            Swing::Ready => {}
            Swing::WindingUp { t } => {
                let t = t + dt;
                if t >= windup {
                    match (self.fighter.acting, weapon.attack) {
                        (Some(skill), _) => {
                            self.land_skill(grid, skill, player_pos, forward, controls, events)
                        }
                        (None, Attack::Melee) => {
                            self.land_swing(grid, *player_pos, forward, events)
                        }
                        (None, Attack::Ranged) => {
                            self.fire(grid, ShotKind::Arrow, *player_pos, forward, events)
                        }
                        (None, Attack::Magic) => {
                            self.fire(grid, ShotKind::Bolt, *player_pos, forward, events);
                            self.fighter.echo(events);
                        }
                    }
                    self.fighter.knack.dealing = None;
                    self.fighter.swing = Swing::Recovering { t: 0.0 };
                } else {
                    self.fighter.swing = Swing::WindingUp { t };
                }
            }
            Swing::Recovering { t } => {
                let t = t + dt;
                if t >= recover {
                    self.fighter.swing = Swing::Ready;
                    if self.fighter.acting.take().is_some() {
                        self.fighter.carry_chain();
                    } else {
                        self.fighter.swing_done();
                    }
                } else {
                    self.fighter.swing = Swing::Recovering { t };
                }
            }
        }
        let lacking = self
            .fighter
            .skills
            .map(|skill| skill.is_some_and(|s| self.lacking(grid, s, *player_pos, forward)));
        self.fighter.skill_input(controls, lacking, dt, events);
        if self.fighter.acting.is_some() && self.fighter.swing == (Swing::WindingUp { t: 0.0 }) {
            // A skill began this tick: the attack button waits its turn.
            self.fighter.held = None;
            if controls.attack_pressed {
                self.fighter.queued = Some((0.0, controls.attack_held));
            }
            return;
        }
        if self.fighter.is_melee() {
            self.fighter.melee_input(controls, dt, events);
        } else {
            self.fighter.shooting_input(controls, events);
        }
    }

    /// The moment the player's swing connects: every enemy inside the arc
    /// and reach, and in plain sight, takes a blow of the weapon's damage,
    /// knockback and impact, each scaled by the stroke (see [`Stroke`]).
    /// Props in the same arc and reach are struck too, and a swing that
    /// lands only on props still counts as a hit.
    fn land_swing(
        &mut self,
        grid: &impl TileGrid,
        player_pos: Vec2,
        forward: Vec2,
        events: &mut Vec<Event>,
    ) {
        let weapon = self.fighter.weapon;
        let stroke = self.fighter.stroke;
        let half_arc = weapon.half_arc + stroke.extra_arc();
        let blow = weapon.blow(stroke, Vec2::ZERO);
        self.sweep(grid, player_pos, forward, half_arc, blow, stroke, events);
    }

    /// A swing of the weapon through `half_arc` radians either side of
    /// `forward` (a half turn or more is all the way round): every enemy
    /// within the weapon's reach and that arc, and in plain sight, takes
    /// `blow`, driven straight away from the player. `stroke` says what
    /// kind of swing it counts as, to the worn enchants and to whatever
    /// hears of it. Props are struck as [`Combat::land_swing`] says.
    #[allow(clippy::too_many_arguments)]
    fn sweep(
        &mut self,
        grid: &impl TileGrid,
        player_pos: Vec2,
        forward: Vec2,
        half_arc: f32,
        blow: Blow,
        stroke: Stroke,
        events: &mut Vec<Event>,
    ) {
        let weapon = self.fighter.weapon;
        let first = self.fighter.thirds(blow);
        let forward = forward.try_normalize().unwrap_or(Vec2::NEG_Y);
        let all_round = half_arc >= std::f32::consts::PI - 1e-4;
        let cos_arc = if all_round { -1.0 } else { half_arc.cos() };
        let damage = first.damage;
        let mut hit_any = false;
        let mut hit_enemy = false;
        for e in self.enemies.iter_mut().filter(|e| e.is_alive()) {
            let offset = e.pos - player_pos;
            let dist = offset.length();
            if dist - e.stats.radius > weapon.reach {
                continue;
            }
            // Something pressed right against the player is hit wherever
            // they are looking within a half circle; otherwise it must be
            // inside the swing's arc.
            let toward = offset.try_normalize().unwrap_or(forward);
            let facing = forward.dot(toward);
            let point_blank = dist <= e.stats.radius + player::RADIUS + 0.1;
            if !(all_round || facing >= cos_arc || (point_blank && facing >= 0.0)) {
                continue;
            }
            if !line_of_sight(grid, player_pos, e.pos) {
                continue;
            }
            hit_any = true;
            // A blow that does nothing is no hit to Flurry or to Riposte,
            // and no miss either.
            hit_enemy |= !e.is_beyond_harm();
            strike_as(
                &mut self.fighter,
                grid,
                e,
                Blow {
                    dir: toward,
                    ..first
                },
                Hit::Swing(stroke),
                events,
            );
        }
        // One swing is one hit to Flurry, however many it reached, and it
        // spends the edge a parry gave, on all of them alike.
        if hit_enemy {
            let f = &mut self.fighter;
            f.flowing = f.flow > 0.0 && f.fresh && !matches!(stroke, Stroke::Heavy { .. });
            f.flurry_hit(events);
            f.falls_again(blow, half_arc, forward);
            if f.acting.is_none() {
                f.hurry_master_stroke();
            }
            if self.fighter.riposte > 0.0 && self.fighter.gear.riposte > 0.0 {
                events.push(Event::Proc {
                    enchant: Enchant::Riposte,
                });
            }
            self.fighter.riposte = 0.0;
        }
        // Whatever stands in the swing's way is smashed with them: a
        // finisher or a heavy counts double.
        let blows = match stroke {
            Stroke::Light { .. } => 1,
            _ => 2,
        };
        for i in 0..self.props.len() {
            let prop = &self.props[i];
            if !prop.stands() {
                continue;
            }
            let offset = prop.pos - player_pos;
            let dist = offset.length();
            if dist - prop.radius() > weapon.reach {
                continue;
            }
            let toward = offset.try_normalize().unwrap_or(forward);
            let facing = forward.dot(toward);
            let point_blank = dist <= prop.radius() + player::RADIUS + 0.1;
            if !(all_round || facing >= cos_arc || (point_blank && facing >= 0.0)) {
                continue;
            }
            if !line_of_sight(grid, player_pos, prop.pos) {
                continue;
            }
            hit_any = true;
            self.strike_prop(i, blows, events);
        }
        // A swing at the air loses the count; one that only broke a barrel
        // neither adds to it nor loses it.
        if !hit_any {
            self.fighter.flurry_miss();
        }
        events.push(if hit_any {
            Event::SwingHit { damage, stroke }
        } else {
            Event::SwingMissed
        });
    }

    /// The moment a skill takes effect, at the end of its windup: it says
    /// so, and then does what it does. If what it needs is no longer in
    /// hand (the weapon was changed while it wound up) it comes to nothing.
    ///
    /// - **Whirl**: a swing all the way round. Everything in the weapon's
    ///   reach, on any side and in plain sight, takes the weapon's blow
    ///   scaled by [`WHIRL_DAMAGE`], [`WHIRL_KNOCKBACK`] and
    ///   [`WHIRL_IMPACT`]. To the worn enchants it is a heavy swing.
    /// - **War Cry**: every enemy within [`WAR_CRY_RADIUS`] and in plain
    ///   sight is thrown off its footing (see [`Enemy::cowed`]). It deals no
    ///   damage.
    /// - **Volley**: [`VOLLEY_ARROWS`] arrows at once, each a whole arrow,
    ///   [`VOLLEY_SPREAD`] apart, the middle one straight ahead.
    /// - **Piercing Shot**: one arrow, its damage, impact and knockback
    ///   scaled by [`PIERCE_DAMAGE`], [`PIERCE_IMPACT`] and
    ///   [`PIERCE_KNOCKBACK`], that flies on through every enemy in its
    ///   line (see [`Shot::pierce`]).
    /// - **Nova**: every enemy within [`NOVA_RADIUS`] and in plain sight
    ///   takes what [`NOVA_CASTING`] seconds of casting with the weapon in
    ///   hand would deal, and is driven straight away from the player. To
    ///   the worn enchants it is a blast, as the edge of a bolt's is.
    /// - **Blink**: the player is put down up to [`BLINK_DISTANCE`] away,
    ///   the way the movement keys point (the way they look if none is
    ///   held), past enemies, chests and props but never past a wall, and
    ///   never inside anything solid.
    ///
    /// What the skills of the five classes that came later do is told where
    /// each is written, a file to a class: the Monk's Palm Strike and Iron
    /// Body in [`monk`], the Apprentice's Master Stroke and Second Nature in
    /// [`apprentice`], the Necromancer's Death Mark and Unbind in
    /// [`necromancer`], the Swashbuckler's Lunge and En Garde in
    /// [`swashbuckler`], and the Rogue's Shadowstep and Coup de Grace in
    /// [`rogue`].
    fn land_skill(
        &mut self,
        grid: &impl TileGrid,
        skill: Skill,
        player_pos: &mut Vec2,
        forward: Vec2,
        controls: Controls,
        events: &mut Vec<Event>,
    ) {
        let weapon = self.fighter.weapon;
        if !skill.def().needs.met_by(&self.fighter.in_hand()) {
            return;
        }
        let from = *player_pos;
        let forward = forward.try_normalize().unwrap_or(Vec2::NEG_Y);
        events.push(Event::SkillLanded { skill, pos: from });
        self.fighter.knack.dealing = Some(skill);
        match skill {
            Skill::Whirl => {
                let blow = Blow {
                    damage: weapon.damage * WHIRL_DAMAGE,
                    dir: Vec2::ZERO,
                    knockback: weapon.knockback * WHIRL_KNOCKBACK,
                    impact: weapon.impact * WHIRL_IMPACT,
                };
                let stroke = Stroke::Heavy { charge: 0.0 };
                let all_round = std::f32::consts::PI;
                let told = events.len();
                self.sweep(grid, from, forward, all_round, blow, stroke, events);
                self.fighter.whirled(told, events);
            }
            Skill::WarCry => {
                for e in self.enemies.iter_mut().filter(|e| e.is_alive()) {
                    if e.pos.distance(from) - e.stats.radius <= WAR_CRY_RADIUS
                        && line_of_sight(grid, from, e.pos)
                    {
                        let foe = Foe::of(e, e.pos - from);
                        e.cowed(events);
                        self.fighter.unfooted(e, foe, events);
                    }
                }
            }
            Skill::Volley => {
                let arrows = self.fighter.volley_arrows(events);
                let middle = arrows / 2;
                // The middle one first: it is the one Stillness is for.
                for k in (0..arrows).map(|k| (k + middle) % arrows) {
                    let turn = Vec2::from_angle((k as f32 - middle as f32) * VOLLEY_SPREAD);
                    self.fire(grid, ShotKind::Arrow, from, turn.rotate(forward), events);
                }
            }
            Skill::PiercingShot => {
                let mut shot = self.shot_along(grid, ShotKind::Arrow, from, forward);
                self.fighter.pierces = self.fighter.pierces.wrapping_add(1).max(1);
                shot.pierce = self.fighter.pierces;
                shot.damage *= PIERCE_DAMAGE;
                shot.impact *= PIERCE_IMPACT;
                shot.knockback *= PIERCE_KNOCKBACK;
                self.shots.push(shot);
                self.shot_fired(ShotKind::Arrow, events);
            }
            Skill::Nova => {
                let cast = (weapon.windup + weapon.recover).max(0.05);
                let damage = weapon.damage / cast * NOVA_CASTING;
                let mut caught = false;
                for e in self.enemies.iter_mut().filter(|e| e.is_alive()) {
                    let offset = e.pos - from;
                    if offset.length() - e.stats.radius > NOVA_RADIUS
                        || !line_of_sight(grid, from, e.pos)
                    {
                        continue;
                    }
                    let blow = Blow {
                        damage,
                        dir: offset.try_normalize().unwrap_or(forward),
                        knockback: NOVA_KNOCKBACK,
                        impact: NOVA_IMPACT,
                    };
                    caught |= !e.is_beyond_harm();
                    strike_as(&mut self.fighter, grid, e, blow, Hit::Blast, events);
                }
                // One blast is one hit to Flurry, however many it caught;
                // one that caught nobody is no miss.
                if caught {
                    self.fighter.flurry_hit(events);
                    events.push(Event::SkillEnded { skill });
                }
                for i in 0..self.props.len() {
                    let prop = &self.props[i];
                    if prop.stands()
                        && prop.pos.distance(from) - prop.radius() <= NOVA_RADIUS
                        && line_of_sight(grid, from, prop.pos)
                    {
                        self.strike_prop(i, 1, events);
                    }
                }
            }
            Skill::Blink => {
                let dir = controls.move_dir.try_normalize().unwrap_or(forward);
                // Short steps, so no wall is thin enough to step through,
                // and the last place with room to stand is where it ends.
                const STEP: f32 = 0.05;
                let steps = (BLINK_DISTANCE / STEP).round() as usize;
                let mut to = from;
                for k in 1..=steps {
                    let p = from + dir * (k as f32 * STEP);
                    if collision::overlaps_wall(grid, p, player::RADIUS) {
                        break;
                    }
                    if !self.crowded(p) {
                        to = p;
                    }
                }
                *player_pos = to;
                self.leave_afterimage(grid, from, events);
            }
            Skill::PalmStrike => self.palm_strike(grid, from, forward, events),
            Skill::IronBody => self.fighter.iron_body(),
            Skill::MasterStroke => self.land_master_stroke(grid, from, forward, events),
            Skill::SecondNature => self.fighter.begin_second_nature(),
            Skill::DeathMark => self.death_mark(grid, from, forward, events),
            Skill::Unbind => self.unbind(grid, events),
            Skill::Lunge => self.land_lunge(grid, from, forward, events),
            // Its second has passed with nothing turned: all that is left of
            // it is the long recovery.
            Skill::EnGarde => {}
            Skill::Shadowstep => self.shadowstep(grid, player_pos, forward, events),
            Skill::CoupDeGrace => self.coup_de_grace(grid, from, forward, events),
        }
    }

    /// Whether `skill` has no one to be done to just now, with the player
    /// at `from` looking along `forward`: a skill done to one enemy with
    /// none in its way, or one done to the raised with none standing. A
    /// skill that needs no one is never lacking.
    pub fn lacking(&self, grid: &impl TileGrid, skill: Skill, from: Vec2, forward: Vec2) -> bool {
        match skill {
            Skill::Whirl
            | Skill::WarCry
            | Skill::Volley
            | Skill::PiercingShot
            | Skill::Nova
            | Skill::Blink => false,
            Skill::PalmStrike => false,
            Skill::IronBody => false,
            Skill::MasterStroke => false,
            Skill::SecondNature => false,
            Skill::DeathMark => self.death_mark_lacking(grid, from, forward),
            Skill::Unbind => self.unbind_lacking(),
            Skill::Lunge => false,
            Skill::EnGarde => false,
            Skill::Shadowstep => self.behind(grid, from, forward).is_none(),
            Skill::CoupDeGrace => false,
        }
    }

    /// The enemy a skill done to one enemy falls on, with the player at
    /// `from` looking along `forward`: of those alive, within harm's reach,
    /// in plain sight, no further than `range` (to their edge) and within
    /// [`AIM_ARC`] of the way the player looks, the one most nearly looked
    /// at, a nearer one before a further where there is little in it. One
    /// pressed right against the player counts anywhere in front of them.
    pub fn aimed_at(
        &self,
        grid: &impl TileGrid,
        from: Vec2,
        forward: Vec2,
        range: f32,
    ) -> Option<usize> {
        let forward = forward.try_normalize().unwrap_or(Vec2::NEG_Y);
        self.enemies
            .iter()
            .enumerate()
            .filter(|(_, e)| e.is_alive() && !e.is_beyond_harm() && !e.disguised())
            .filter_map(|(i, e)| {
                let offset = e.pos - from;
                let dist = offset.length();
                if dist - e.stats.radius > range {
                    return None;
                }
                let facing = forward.dot(offset.try_normalize().unwrap_or(forward));
                let point_blank = dist <= e.stats.radius + player::RADIUS + 0.1;
                if facing < AIM_ARC.cos() && !(point_blank && facing >= 0.0) {
                    return None;
                }
                line_of_sight(grid, from, e.pos).then_some((i, facing - AIM_NEARER * dist))
            })
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    /// Whether the player, standing at `p`, would be inside an enemy, a
    /// chest, a standing prop or anything else solid on the floor.
    fn crowded(&self, p: Vec2) -> bool {
        self.enemies
            .iter()
            .filter(|e| e.is_alive())
            .map(|e| (e.pos, e.stats.radius))
            .chain(self.solids())
            .any(|(centre, radius)| centre.distance(p) < radius + player::RADIUS)
    }

    /// Whether `shot` of the player's has gone through someone, still on the
    /// floor if it is a piercing one: spent on a wall after that, it is no
    /// miss.
    fn pierced_any(&self, shot: &Shot) -> bool {
        shot.passed
            || shot.pierce != 0
                && self
                    .enemies
                    .iter()
                    .any(|e| e.pierced.contains(&shot.pierce))
    }

    /// Looses a shot of `kind` from the player along `forward`.
    fn fire(
        &mut self,
        grid: &impl TileGrid,
        kind: ShotKind,
        player_pos: Vec2,
        forward: Vec2,
        events: &mut Vec<Event>,
    ) {
        let mut shot = Shot {
            practised: self.fighter.own,
            ..self.shot_along(grid, kind, player_pos, forward)
        };
        self.fighter.still_arrow(&mut shot, events);
        self.fighter.still_bolt(&mut shot, events);
        self.shots.push(shot);
        self.shot_fired(kind, events);
    }

    /// Says that a shot of `kind` has just left the player's hand, and
    /// whether it took all that Steady gives with it.
    fn shot_fired(&self, kind: ShotKind, events: &mut Vec<Event>) {
        events.push(Event::ShotFired { kind });
        if self.fighter.is_steady() {
            events.push(Event::Proc {
                enchant: Enchant::Steady,
            });
        }
    }

    /// The shot of `kind` the weapon in hand looses from the player along
    /// `forward`, as it leaves.
    fn shot_along(
        &self,
        grid: &impl TileGrid,
        kind: ShotKind,
        player_pos: Vec2,
        forward: Vec2,
    ) -> Shot {
        let weapon = self.fighter.weapon;
        let dir = forward.try_normalize().unwrap_or(Vec2::NEG_Y);
        // Start a little ahead of the body, unless a wall is that close.
        let ahead = player_pos + dir * MUZZLE;
        let start = if line_of_sight(grid, player_pos, ahead) {
            ahead
        } else {
            player_pos
        };
        Shot {
            kind,
            side: Side::Player,
            passed: false,
            pos: start,
            prev_pos: start,
            dir,
            speed: weapon.shot_speed.max(0.1),
            // Steady's share is the archer's stillness as the shot leaves,
            // not as it lands.
            damage: weapon.damage * (1.0 + self.fighter.steadiness()),
            knockback: weapon.knockback,
            impact: weapon.impact * SHOT_IMPACT,
            splash: weapon.splash.max(0.0),
            left: weapon.shot_range.max(0.0),
            pierce: 0,
            practised: false,
            skill: self.fighter.knack.dealing,
            unbidden: false,
            homeward: false,
            by: None,
        }
    }

    /// Whether a wall, a shut door, a chest or an altar stops what flies as
    /// high as a shot at `p`.
    pub(crate) fn stops_a_shot(&self, grid: &impl TileGrid, p: Vec2) -> bool {
        let tile = tile_of(p);
        let by = |at: Vec2, radius: f32| at.distance(p) <= radius + SHOT_RADIUS;
        grid.blocks(tile.0, tile.1)
            || self.chests.iter().any(|c| by(c.pos, CHEST_RADIUS))
            || self.altars.iter().any(|a| by(a.pos, ALTAR_RADIUS))
    }

    /// Flies every shot forward, landing those that meet what they can hit
    /// (an enemy or a standing prop for the player's shots, the player for
    /// an enemy's, whoever is first in its way for a trap's), a wall, a
    /// chest or an altar, or run out of range. An enemy's shot, or a trap's,
    /// reaches the player as a blow does (see [`Fighter::receive`]): it can be
    /// dodged through, blocked or parried.
    fn tick_shots(
        &mut self,
        grid: &impl TileGrid,
        player_pos: Vec2,
        player_forward: Vec2,
        dt: f32,
        events: &mut Vec<Event>,
    ) {
        let player = (player_pos, player_forward);
        // Short steps, so a fast shot cannot skip through a thin target.
        const STEP: f32 = 0.1;
        let mut shots = std::mem::take(&mut self.shots);
        shots.retain_mut(|shot| {
            self.fighter.knack.dealing = shot.skill;
            self.fighter.knack.hushed = shot.unbidden;
            if shot.homeward && shot.steer_home(player_pos) {
                return false;
            }
            let mut budget = (shot.speed * dt).min(shot.left);
            shot.left -= budget;
            while budget > 0.0 {
                let step = budget.min(STEP);
                budget -= step;
                let next = shot.pos + shot.dir * step;
                let blocked = self.stops_a_shot(grid, next);
                // The player's shot smashes the prop it meets. An enemy's or
                // a trap's flies over them: none stands as high as a shot
                // flies.
                let prop = (!blocked && shot.side == Side::Player)
                    .then(|| {
                        self.props.iter().position(|p| {
                            p.stands() && p.pos.distance(next) <= p.radius() + SHOT_RADIUS
                        })
                    })
                    .flatten();
                if let Some(i) = prop {
                    self.strike_prop(i, 1, events);
                }
                if blocked || prop.is_some() {
                    // It stops where it was, just short of the obstacle.
                    let caught = self.burst(grid, shot, Direct::Nothing, player, events);
                    // The player's shot spent on a wall, its blast on no
                    // one, is a miss to Flurry; one that broke a barrel is
                    // neither a hit nor a miss.
                    if shot.side == Side::Player
                        && prop.is_none()
                        && caught == 0
                        && !shot.unbidden
                        && !self.pierced_any(shot)
                    {
                        self.fighter.flurry_miss();
                    }
                    events.push(Event::ShotSpent {
                        kind: shot.kind,
                        pos: shot.pos,
                    });
                    return self.turns_home(shot, shot.pos, player_pos, events);
                }
                shot.pos = next;
                if shot.side == Side::Trap {
                    if self.dart_meets(grid, shot, player, events) {
                        return false;
                    }
                    continue;
                }
                if shot.side == Side::Enemy {
                    // An ally in its way takes it.
                    let met = self
                        .crew
                        .standing()
                        .into_iter()
                        .find(|a| a.pos.distance(next) <= a.radius + SHOT_RADIUS);
                    if let Some(ally) = met {
                        let wound = Harm {
                            id: ally.id,
                            damage: shot.damage,
                        };
                        self.crew.wound(wound, events);
                        self.burst(grid, shot, Direct::Nothing, player, events);
                        events.push(Event::ShotSpent {
                            kind: shot.kind,
                            pos: shot.pos,
                        });
                        return false;
                    }
                    let reaches = !shot.passed
                        && !self.fighter.is_dead()
                        && player_pos.distance(next) <= player::RADIUS + SHOT_RADIUS;
                    if !reaches {
                        continue;
                    }
                    let outcome = self.fighter.receive_shot(shot, player_forward, events);
                    self.fighter.blame(shot.by);
                    if outcome == Outcome::Dodged {
                        // Through where they had been, and on its way.
                        shot.passed = true;
                        continue;
                    }
                    if self.fighter.returns(outcome, shot, events) {
                        continue;
                    }
                    self.burst(grid, shot, Direct::Player, player, events);
                    events.push(Event::ShotSpent {
                        kind: shot.kind,
                        pos: shot.pos,
                    });
                    return false;
                }
                let struck = self
                    .enemies
                    .iter()
                    .enumerate()
                    .filter(|(_, e)| e.is_alive())
                    // A piercing shot has already been through some.
                    .filter(|(_, e)| shot.pierce == 0 || !e.pierced.contains(&shot.pierce))
                    .map(|(i, e)| (i, e.pos.distance(next) - e.stats.radius))
                    .filter(|&(_, gap)| gap <= SHOT_RADIUS)
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|(i, _)| i);
                if let Some(i) = struck {
                    let blow = Blow {
                        damage: shot.damage
                            * self.gone_through(shot, events)
                            * self.fighter.unsplit(shot),
                        dir: shot.dir,
                        knockback: shot.knockback,
                        impact: shot.impact,
                    };
                    strike_as(
                        &mut self.fighter,
                        grid,
                        &mut self.enemies[i],
                        blow,
                        Hit::Shot,
                        events,
                    );
                    // One a rule loosed is no attack of the player's.
                    if !self.enemies[i].is_beyond_harm() && !shot.unbidden {
                        self.fighter.flurry_hit(events);
                        if shot.practised {
                            self.fighter.hurry_master_stroke();
                        }
                    }
                    if shot.pierce != 0 {
                        // Through it and on: this one will not be struck
                        // again, and the next in line may be.
                        let through = &mut self.enemies[i].pierced;
                        through.rotate_right(1);
                        through[0] = shot.pierce;
                        events.push(Event::ShotHit {
                            kind: shot.kind,
                            pos: shot.pos,
                        });
                        continue;
                    }
                    if self.carries_through(grid, shot, i, events) {
                        events.push(Event::ShotHit {
                            kind: shot.kind,
                            pos: shot.pos,
                        });
                        continue;
                    }
                    self.burst(grid, shot, Direct::Enemy(i), player, events);
                    events.push(Event::ShotHit {
                        kind: shot.kind,
                        pos: shot.pos,
                    });
                    self.split(grid, shot, i, events);
                    // From the middle of it, and so back through it.
                    let from = self.enemies[i].pos;
                    return self.turns_home(shot, from, player_pos, events);
                }
            }
            if shot.left <= 0.0 {
                let caught = self.burst(grid, shot, Direct::Nothing, player, events);
                if shot.side == Side::Player
                    && caught == 0
                    && !shot.unbidden
                    && !self.pierced_any(shot)
                {
                    self.fighter.flurry_miss();
                }
                events.push(Event::ShotSpent {
                    kind: shot.kind,
                    pos: shot.pos,
                });
                return self.turns_home(shot, shot.pos, player_pos, events);
            }
            true
        });
        self.fighter.knack.dealing = None;
        self.fighter.knack.hushed = false;
        // Anything fired while these were flying is kept.
        shots.append(&mut self.shots);
        self.shots = shots;
    }

    /// A blast where `shot` landed: every enemy in its splash radius and in
    /// plain sight of the landing point, other than the one it struck
    /// directly, takes a share of its damage. An enemy's shot blasts the
    /// player instead, if it did not strike them directly: `player` is
    /// where they stand and the way they look. Returns how many enemies
    /// the blast caught.
    fn burst(
        &mut self,
        grid: &impl TileGrid,
        shot: &Shot,
        direct: Direct,
        player: (Vec2, Vec2),
        events: &mut Vec<Event>,
    ) -> usize {
        if shot.splash <= 0.0 {
            return 0;
        }
        if shot.side == Side::Enemy {
            let (player_pos, player_forward) = player;
            let offset = shot.pos - player_pos;
            if direct != Direct::Player
                && !self.fighter.is_dead()
                && offset.length() - player::RADIUS <= shot.splash
                && line_of_sight(grid, shot.pos, player_pos)
            {
                let from = offset.try_normalize().unwrap_or(-shot.dir);
                self.fighter
                    .receive(shot.damage * SPLASH_SHARE, from, player_forward, events);
                self.fighter.blame(shot.by);
            }
            return 0;
        }
        let mut caught = 0;
        for (i, e) in self.enemies.iter_mut().enumerate() {
            if Direct::Enemy(i) == direct || !e.is_alive() {
                continue;
            }
            let offset = e.pos - shot.pos;
            if offset.length() - e.stats.radius > shot.splash {
                continue;
            }
            if !line_of_sight(grid, shot.pos, e.pos) {
                continue;
            }
            let away = offset.try_normalize().unwrap_or(shot.dir);
            let blow = Blow {
                damage: shot.damage * SPLASH_SHARE,
                dir: away,
                knockback: shot.knockback,
                impact: shot.impact * SPLASH_SHARE,
            };
            strike_as(&mut self.fighter, grid, e, blow, Hit::Blast, events);
            caught += 1;
        }
        // The blast smashes what stands in it, too.
        for i in 0..self.props.len() {
            let prop = &self.props[i];
            if prop.stands()
                && prop.pos.distance(shot.pos) - prop.radius() <= shot.splash
                && line_of_sight(grid, shot.pos, prop.pos)
            {
                self.strike_prop(i, 1, events);
            }
        }
        caught
    }

    /// Carries every enemy that has been knocked back a little further: the
    /// rest of its knockback eases out over what is left of [`KNOCK_TIME`].
    /// It slides along walls and stops dead against another enemy's body.
    fn tick_knockback(&mut self, grid: &impl TileGrid, dt: f32) {
        for i in 0..self.enemies.len() {
            let e = &self.enemies[i];
            // One a Palm Strike drives goes its own way (see
            // [`Combat::tick_hurled`]).
            if e.knock_left <= 0.0 || e.hurled > 0.0 {
                continue;
            }
            // Slowing evenly to a stop: the share of the way still to go
            // falls with the square of the time still to go.
            let left = (e.knock_left - dt).max(0.0);
            let still = (left / e.knock_left).powi(2);
            let step = e.knock * (1.0 - still);
            let from = e.pos;
            let to = collision::move_circle(grid, from, step, e.stats.radius);
            // A living body is not driven into another; a falling one is.
            let blocked = e.is_alive()
                && self.enemies.iter().enumerate().any(|(j, other)| {
                    if j == i || !other.is_alive() {
                        return false;
                    }
                    let min = e.stats.radius + other.stats.radius;
                    let d = to.distance(other.pos);
                    d < min && d < from.distance(other.pos)
                });
            let e = &mut self.enemies[i];
            if blocked || left <= 0.0 {
                e.knock = Vec2::ZERO;
                e.knock_left = 0.0;
            } else {
                e.knock *= still;
                e.knock_left = left;
            }
            if !blocked {
                e.pos = to;
            }
        }
    }

    fn tick_enemies(
        &mut self,
        grid: &impl TileGrid,
        player_pos: Vec2,
        player_forward: Vec2,
        dt: f32,
        events: &mut Vec<Event>,
    ) -> Vec2 {
        self.tick_knockback(grid, dt);
        self.tick_hurled(grid, dt, events);
        self.raise_alarms(grid, player_pos, events);
        self.spring_aside(grid, events);
        self.blink_from_shots(grid, player_pos, player_forward, events);
        let solids: Vec<(Vec2, f32)> = self.solids().collect();
        let landings = self.no_landing();
        // The plates they know to keep off.
        let wary = self.wary_of();
        let lair = self.lair;
        let gone = self.away >= LAIR_GRACE;
        let way_home = &self.way_home;
        let flow = &self.flow;
        let fighter = &mut self.fighter;
        let shots = &mut self.shots;
        // The way a body of `radius` at `from` sets off for where the boss
        // waits: straight there if nothing is in the way, else round it;
        // or, with no way round to be found, straight on.
        let homeward = |from: Vec2, radius: f32| {
            let home = lair?.home;
            let clear = clear_walk(grid, from, home, radius)
                && !solid_in_the_way(&solids, from, home, radius)
                && !traps::crosses(&wary, from, home);
            let round = (!clear)
                .then(|| way_home.next_step(&solids, from, radius))
                .flatten()
                .and_then(|next| (tile_centre(next) - from).try_normalize());
            round.or_else(|| (home - from).try_normalize())
        };
        let lobs = &mut self.lobs;
        let blazes = &mut self.blazes;
        // Whom a mourner has to keen for, and who has just keened, gone
        // under the floor or breathed fire.
        let hunting = arrivals::hunting(&self.enemies);
        let mut keened: Vec<usize> = Vec::new();
        let mut divers: Vec<usize> = Vec::new();
        let mut breaths: Vec<arrivals::Gout> = Vec::new();
        // How far the hooked player is hauled this tick.
        let mut haul = Vec2::ZERO;
        // Which of them have just called others up.
        let mut callers: Vec<usize> = Vec::new();
        // Who stands with the player, and what is done to them.
        let standing = self.crew.standing();
        let mut wounds: Vec<Harm> = Vec::new();
        // Every body on the floor as this tick finds it, for one that
        // blinks to come out clear of.
        let bodies = bodies(&self.enemies, &standing);
        let the_player = player_pos;
        for (index, e) in self.enemies.iter_mut().enumerate() {
            let volley = e.volley();
            e.quickened = (e.quickened - dt).max(0.0);
            // Chilled, less of the tick passes for it, and quickened, more.
            let dt = dt * e.wakefulness() * e.haste();
            // The floor's boss keeps to its room (see [`Lair`]). A player
            // out of it for [`LAIR_GRACE`] is gone: if they left it in the
            // fight, or hurt, it lets them go and makes for where it waits;
            // and so does one that is somehow out of the room itself.
            let bound = lair.filter(|_| e.kind.is_boss() && e.is_alive());
            let out = bound.is_some_and(|lair| !lair.holds(player_pos));
            if let Some(lair) = bound
                && !e.is_returning()
            {
                let astray = !lair.holds(e.pos);
                let unsettled = e.mind != Mind::Idle || e.health < e.stats.max_health;
                if astray || (out && gone && unsettled) {
                    e.withdraw(events);
                }
            }
            // Where it may walk: its room and no further, while it is in it.
            let pen = Pen {
                grid,
                lair: bound.filter(|lair| lair.holds(e.pos)),
            };
            // It goes for the nearer of the player and any ally it can see,
            // and once it has begun a blow it sees that blow through. A
            // charge or a feat is always for the player.
            let player_dist = player_pos.distance(e.pos);
            match e.mind {
                // With the player out of its room a boss has no eyes for
                // their allies, and it never goes for one it cannot reach,
                // out of the room it keeps to.
                Mind::Idle | Mind::Chasing if !out => {
                    let notice = e.stats.notice.min(ALLY_NOTICE);
                    let within: Vec<allies::Standing>;
                    let about = match bound {
                        Some(lair) => {
                            within = standing
                                .iter()
                                .copied()
                                .filter(|a| lair.holds(a.pos))
                                .collect();
                            &within
                        }
                        None => &standing,
                    };
                    e.quarrel = allies::nearest_ally(grid, about, e.pos, notice, player_dist - 0.4)
                        .map(|a| a.id);
                }
                Mind::WindingUp { .. } | Mind::Recovering { .. } => {}
                _ => e.quarrel = None,
            }
            let rival = standing.iter().find(|a| Some(a.id) == e.quarrel).copied();
            // A hook is out only while its thrower holds the chain, flying
            // or hauling, and lies where it fell only while it is dragged
            // back in: one that reels, falls or loses the player lets it
            // go, and one that has it home has it in hand again.
            let holds = matches!(e.mind, Mind::Hauling { .. });
            let drags = matches!(e.mind, Mind::Recovering { .. }) && e.after == Some(Feat::Hook);
            if !holds
                && !(drags && e.chain.is_some_and(|c| c.down))
                && let Some(chain) = e.chain.take()
                && !chain.down
            {
                events.push(if chain.caught {
                    Event::HookFreed {
                        kind: e.kind,
                        pos: player_pos,
                    }
                } else {
                    Event::HookFell {
                        kind: e.kind,
                        pos: chain.tip,
                    }
                });
            }
            let (player_pos, target_radius) = match rival {
                Some(ally) => (ally.pos, ally.radius),
                None => (player_pos, player::RADIUS),
            };
            let offset = player_pos - e.pos;
            let dist = offset.length();
            let touching = e.stats.radius + target_radius;
            e.charge_wait = (e.charge_wait - dt).max(0.0);
            e.sidestep_wait = (e.sidestep_wait - dt).max(0.0);
            e.slam_wait = (e.slam_wait - dt).max(0.0);
            e.spell_wait = (e.spell_wait - dt).max(0.0);
            e.lob_wait = (e.lob_wait - dt).max(0.0);
            e.keen_wait = (e.keen_wait - dt).max(0.0);
            e.burrow_wait = (e.burrow_wait - dt).max(0.0);
            e.breath_wait = (e.breath_wait - dt).max(0.0);
            e.hook_wait = (e.hook_wait - dt).max(0.0);
            e.blink_wait = (e.blink_wait - dt).max(0.0);
            e.dart_wait = (e.dart_wait - dt).max(0.0);
            e.blocked = (e.blocked - dt).max(0.0);
            e.rising = (e.rising - dt).max(0.0);
            if e.mind != Mind::Chasing {
                e.sidle = 0.0;
            }
            if !matches!(e.mind, Mind::Recovering { .. }) {
                e.after = None;
                e.struck = None;
            }
            // A run lasts through the blow it ends in, and all the way home.
            if !matches!(
                e.mind,
                Mind::Chasing | Mind::WindingUp { .. } | Mind::Returning { .. }
            ) {
                e.running = false;
            }
            if e.is_alive() {
                // Footing comes back once it has been left alone a while.
                e.since_hit += dt;
                if e.since_hit >= POISE_DELAY && !e.is_staggered() {
                    let max = e.stats.poise;
                    e.poise = (e.poise + POISE_REGEN * max * dt).min(max);
                }
            }
            // Lost in the smoke it stands where it is, whatever it was at.
            e.lost = (e.lost - dt).max(0.0);
            if e.lost > 0.0 && e.is_alive() && !e.is_staggered() {
                e.mind = Mind::Idle;
                continue;
            }
            match e.mind {
                // Out of the fight: see [`Combat::tick_bursts`].
                Mind::Swelling { .. } | Mind::Dying { .. } => {}
                Mind::Returning { t } => {
                    let Some(lair) = bound else {
                        e.mind = Mind::Idle;
                        continue;
                    };
                    e.ails = crate::poison::Ails::default();
                    let t = t + dt;
                    let step = e.stats.run.max(e.stats.speed) * LAIR_HASTE * dt;
                    if e.pos.distance(lair.home) > step && t < LAIR_RETURN_LIMIT {
                        if let Some(dir) = homeward(e.pos, e.stats.radius) {
                            e.face(dir);
                            e.pos = collision::move_circle(grid, e.pos, dir * step, e.stats.radius);
                        }
                        e.running = true;
                        e.mind = Mind::Returning { t };
                        continue;
                    }
                    // There, or put there: it mends until it is whole, and
                    // then waits as it did before anyone came.
                    e.pos = lair.home;
                    e.running = false;
                    let whole = e.stats.max_health;
                    e.health = (e.health + LAIR_MEND * whole * dt).min(whole);
                    if e.health < whole {
                        e.mind = Mind::Returning { t };
                        continue;
                    }
                    e.mind = Mind::Idle;
                    e.poise = e.stats.poise;
                    e.charge_wait = 0.0;
                    e.slam_wait = 0.0;
                    e.spell_wait = 0.0;
                    e.breath_wait = 0.0;
                    events.push(Event::EnemyRestored {
                        kind: e.kind,
                        pos: e.pos,
                    });
                }
                // With the player out of its room it heeds nobody. One that
                // waits and is whole, but not where it waits (shoved off
                // its spot, or given up on a player it could not reach),
                // walks back there with nothing to tell of.
                Mind::Idle if out => {
                    if let Some(lair) = bound {
                        let step = e.stats.speed * dt;
                        if e.pos.distance(lair.home) <= step {
                            e.pos = lair.home;
                        } else if let Some(dir) = homeward(e.pos, e.stats.radius) {
                            e.face(dir);
                            e.pos = collision::move_circle(&pen, e.pos, dir * step, e.stats.radius);
                        }
                    }
                }
                Mind::Idle => {
                    // Quiet gear brings both how far it sees and how far it
                    // hears the player from nearer, and so may their race
                    // and Dexterity; the dark, only how far it sees. One
                    // lying in wait goes by touch.
                    let near = fighter.noticed_by(e.kind);
                    let seen = if e.disguised() {
                        near
                    } else {
                        fighter.seen_by(e.kind)
                    };
                    let sees =
                        dist <= e.stats.notice * seen && line_of_sight(grid, e.pos, player_pos);
                    // One lying in wait gives no sign it has heard them.
                    let hears = dist <= HEARING * near && !e.disguised();
                    if sees || hears || rival.is_some() {
                        e.sprung = e.disguised();
                        e.rouse();
                        e.alarm = true;
                        events.push(Event::EnemyNoticed {
                            kind: e.kind,
                            pos: e.pos,
                        });
                    }
                }
                Mind::Chasing => {
                    let in_sight = line_of_sight(grid, e.pos, player_pos);
                    // One that blinks is gone from under whoever closes
                    // with it, the player or one of theirs, if there is
                    // anywhere to go.
                    let blinks = e.kind.blink().is_some_and(|blink| {
                        let closed = in_sight
                            && dist <= blink.within
                            && e.blink_wait <= 0.0
                            && e.knock_left <= 0.0;
                        let fled = Fled {
                            pos: player_pos,
                            forward: rival.is_none().then_some(player_forward),
                            player: the_player,
                        };
                        let room = closed
                            && blink_spot(grid, flow, &landings, &bodies, shots, blink, e, fled)
                                .is_some();
                        if closed && !room {
                            e.blink_wait = BLINK_RETRY;
                        }
                        room
                    });
                    // What it can do beside striking comes first, when it
                    // is ready to.
                    let company = arrivals::has_company(grid, e, index, &hunting);
                    let feat = if blinks {
                        Some(Feat::Blink)
                    } else if company && e.keen_wait <= 0.0 {
                        Some(Feat::Keen)
                    } else if rival.is_some() {
                        None
                    } else if e.calls_now() {
                        Some(Feat::Summons)
                    } else if e.kind.slam().is_some_and(|s| {
                        in_sight
                            && e.slam_wait <= 0.0
                            && dist - player::RADIUS <= s.radius * SLAM_FROM
                    }) {
                        Some(Feat::Slam)
                    } else if e.kind.breath().is_some_and(|b| {
                        in_sight && !out && e.breath_wait <= 0.0 && dist <= b.furthest
                    }) {
                        Some(Feat::Breath)
                    } else if e.kind.burrow().is_some_and(|b| {
                        in_sight
                            && e.burrow_wait <= 0.0
                            && e.knock_left <= 0.0
                            && (b.nearest..=b.furthest).contains(&dist)
                    }) {
                        Some(Feat::Dive)
                    } else if e.kind.spell().is_some_and(|s| {
                        in_sight
                            && e.spell_wait <= 0.0
                            && (s.nearest..=s.furthest).contains(&dist)
                            && clear_walk(grid, e.pos, player_pos, SHOT_RADIUS)
                    }) {
                        Some(Feat::Spell)
                    } else if e.kind.lob().is_some_and(|l| {
                        // Over whatever stands between: it needs only to
                        // see them.
                        in_sight && e.lob_wait <= 0.0 && (l.nearest..=l.furthest).contains(&dist)
                    }) {
                        Some(Feat::Lob)
                    } else if e.kind.hook().is_some_and(|h| {
                        in_sight
                            && e.hook_wait <= 0.0
                            && (h.nearest..=h.furthest).contains(&dist)
                            && clear_walk(grid, e.pos, player_pos, SHOT_RADIUS)
                    }) {
                        Some(Feat::Hook)
                    } else {
                        None
                    };
                    if let Some(feat) = feat {
                        e.face(offset);
                        e.mind = Mind::Performing { feat, t: 0.0 };
                        events.push(Event::EnemyFeat {
                            kind: e.kind,
                            feat,
                            pos: e.pos,
                        });
                        continue;
                    }
                    // A blow starts in reach; a shot from as far off as the
                    // weapon carries, once the way is clear the whole width
                    // of the shot.
                    let ready = match volley {
                        Some(v) => {
                            dist <= v.range && clear_walk(grid, e.pos, player_pos, SHOT_RADIUS)
                        }
                        None => dist <= touching + e.begins_at(),
                    };
                    if in_sight && ready {
                        e.face(offset);
                        e.settle_on(dist - touching);
                        e.mind = Mind::WindingUp { t: 0.0 };
                        events.push(Event::EnemyWindup {
                            kind: e.kind,
                            pos: e.pos,
                        });
                        continue;
                    }
                    // A blow its footing held shoves it a little (see
                    // [`STEADY_KNOCKBACK`]) and does not stop it coming:
                    // it walks on against the shove.
                    // A player who stands off is charged, by a kind that
                    // has a charge, given a clear run at them.
                    // One held to its room does not charge at a doorway.
                    if let Some(charge) = e.kind.charge()
                        && e.charge_wait <= 0.0
                        && rival.is_none()
                        && !out
                        && in_sight
                        && (charge.nearest..=charge.furthest).contains(&dist)
                        && clear_walk(grid, e.pos, player_pos, e.stats.radius)
                        && !solid_in_the_way(&solids, e.pos, player_pos, e.stats.radius)
                    {
                        e.face(offset);
                        e.spent = false;
                        e.mind = Mind::Bracing { t: 0.0 };
                        events.push(Event::EnemyBraced {
                            kind: e.kind,
                            pos: e.pos,
                        });
                        continue;
                    }
                    // One that lobs and is shy of the player keeps its
                    // distance: it backs away from whoever closes with it,
                    // facing them, and with them in sight comes no nearer
                    // than it need. Backed against a wall it is in reach
                    // soon enough, and claws. So does a mourner with
                    // anyone to fight for her.
                    let lobs_from = e.kind.lob().filter(|lob| lob.aloof);
                    let keeps_off = lobs_from
                        .map(|lob| (lob.nearest + LOB_SHY, lob.furthest * LOB_NEAR))
                        .or(company.then_some(arrivals::KEENS_FROM));
                    if let Some((least, most)) = keeps_off
                        && in_sight
                    {
                        if dist < least {
                            e.running = false;
                            if let Some(away) = (-offset).try_normalize() {
                                let step = away * e.stats.speed * dt;
                                e.pos = collision::move_circle(grid, e.pos, step, e.stats.radius);
                            }
                            e.face(offset);
                            continue;
                        }
                        if dist <= most {
                            e.running = false;
                            e.face(offset);
                            continue;
                        }
                    }
                    // One that skirmishes circles until its next dart is
                    // due: sideways round them, facing them, closing only
                    // as far as its ring. Where a wall stops it going
                    // round it turns back the other way, and where there
                    // is no going round either way it stands its ground. A
                    // plate it has not yet stepped on is a wall to it.
                    // It does not back off: whoever walks up to it is
                    // bitten there and then.
                    if let Some(skirmish) = e.kind.skirmish() {
                        let waiting = e.dart_wait > 0.0 && in_sight && dist <= skirmish.ring + 1.0;
                        if waiting && let Some(toward) = offset.try_normalize() {
                            e.running = false;
                            if e.sidle == 0.0 {
                                e.sidle = if e.loot_seed & 1 == 0 { 1.0 } else { -1.0 };
                            }
                            let pull = ((dist - skirmish.ring) / 0.5).clamp(0.0, 1.0) * RING_PULL;
                            let pace = e.stats.speed * dt;
                            // Where a step round them `way` would leave it,
                            // if there is room to go on that way a while.
                            let (from, radius) = (e.pos, e.stats.radius);
                            let round = |way: f32| {
                                let across = Vec2::new(-toward.y, toward.x) * way;
                                let ahead = across * ROUND_ROOM;
                                let far = collision::move_circle(grid, from, ahead, radius);
                                let step = (across + toward * pull).normalize_or_zero() * pace;
                                ((far - from).dot(across) >= 0.5 * ROUND_ROOM)
                                    .then(|| collision::move_circle(grid, from, step, radius))
                                    .filter(|&to| {
                                        let on = |p| wary.contains(&tile_of(p));
                                        on(from) || !on(to)
                                    })
                            };
                            if let Some(to) = round(e.sidle) {
                                e.pos = to;
                            } else if let Some(to) = round(-e.sidle) {
                                e.sidle = -e.sidle;
                                e.pos = to;
                            } else {
                                let step = toward * pull * pace;
                                e.pos = collision::move_circle(grid, from, step, radius);
                            }
                            e.face(offset);
                            continue;
                        }
                        e.sidle = 0.0;
                        // The dart itself is made at a run, and told as a
                        // charge setting off is.
                        if e.dart_wait <= 0.0 && !e.running && in_sight {
                            e.running = true;
                            events.push(Event::EnemyCharged {
                                kind: e.kind,
                                pos: e.pos,
                            });
                        }
                    }
                    // One that fights hand to hand breaks into a run at a
                    // player who stands off, and keeps it up until it has
                    // struck at them; one that shoots runs only to get
                    // within range.
                    match volley {
                        Some(v) => e.running = dist > v.range,
                        None => e.running |= dist > RUN_FROM,
                    }
                    let step = e.pace() * dt;
                    // Straight at them, stopping at arm's length.
                    let straight = || {
                        let room = (dist - touching).max(0.0);
                        offset.try_normalize().map(|d| d * step.min(room))
                    };
                    let clear = in_sight && clear_walk(grid, e.pos, player_pos, e.stats.radius);
                    // Where that would bring it, and whether over a plate.
                    let stop = e.pos + offset.normalize_or_zero() * (dist - touching).max(0.0);
                    let sprung = || traps::crosses(&wary, e.pos, stop);
                    let heading = if rival.is_some() {
                        // The field leads to the player and not to an ally.
                        traps::way_round(grid, &wary, e.pos, stop, e.stats.radius)
                            .and_then(|way| way.try_normalize().map(|d| d * step))
                            .or_else(straight)
                    } else if clear
                        && !solid_in_the_way(&solids, e.pos, player_pos, e.stats.radius)
                        && !sprung()
                    {
                        straight()
                    } else {
                        // Round the walls, the chests, whatever stands in
                        // the way and any armed plate, or over the plate if
                        // that is much the shorter; or, when there is no way
                        // round to be found, straight on and shouldering
                        // past it.
                        flow.next_step(&solids, e.pos, e.stats.radius)
                            .and_then(|next| {
                                (tile_centre(next) - e.pos)
                                    .try_normalize()
                                    .map(|d| d * step)
                            })
                            .or_else(|| clear.then(straight).flatten())
                    };
                    match heading {
                        Some(delta) => {
                            e.face(delta);
                            e.pos = collision::move_circle(&pen, e.pos, delta, e.stats.radius);
                        }
                        // No way to the player from here: give up for now.
                        None if !in_sight => e.mind = Mind::Idle,
                        None => {}
                    }
                }
                Mind::WindingUp { t } => {
                    // It tracks the player early on; then its facing locks
                    // and the blow goes where it points.
                    if !e.committed() {
                        e.face(offset);
                        // It steps into its blow for as long as it follows
                        // them, at the pace it came in at, so backing off
                        // in a straight line does not carry the player out
                        // of a blow that has only just begun.
                        if volley.is_none()
                            && let Some(toward) = offset.try_normalize()
                        {
                            let room = (dist - touching).max(0.0);
                            let step = toward * (e.pace() * dt).min(room);
                            e.pos = collision::move_circle(&pen, e.pos, step, e.stats.radius);
                        }
                    } else if let Some(pace) = e.carried() {
                        // A lunge carries it on along the way it has locked
                        // on, up against them and no further.
                        let way = e.facing();
                        let ahead = offset.dot(way);
                        let clear = (offset - way * ahead).length() >= touching;
                        let room = if clear { f32::MAX } else { ahead - touching };
                        let step = way * (pace * dt).min(room.max(0.0));
                        e.pos = collision::move_circle(&pen, e.pos, step, e.stats.radius);
                    }
                    let blow = e.blow();
                    // From where that has brought it.
                    let offset = player_pos - e.pos;
                    let dist = offset.length();
                    let tracking = !e.committed();
                    let t = t + dt;
                    if t < blow.windup {
                        e.mind = Mind::WindingUp { t };
                        // A shot's aim locking is silent: its loosing is
                        // what the player hears.
                        if tracking && e.committed() && volley.is_none() {
                            events.push(Event::EnemyCommitted {
                                kind: e.kind,
                                pos: e.pos,
                            });
                        }
                        continue;
                    }
                    // Spent for as long as that blow leaves it so.
                    e.mind = Mind::Recovering {
                        t: e.stats.recover - blow.recover,
                    };
                    e.running = false;
                    let damage = blow.damage * e.springs();
                    if let Some(v) = volley {
                        // The shot goes the way it faces, from just ahead
                        // of its body unless a wall is that close.
                        let dir = e.facing();
                        let ahead = e.pos + dir * (e.stats.radius + SHOT_RADIUS);
                        let start = if line_of_sight(grid, e.pos, ahead) {
                            ahead
                        } else {
                            e.pos
                        };
                        shots.push(Shot {
                            kind: v.shot,
                            side: Side::Enemy,
                            passed: false,
                            pos: start,
                            prev_pos: start,
                            dir,
                            speed: v.speed,
                            damage: e.stats.damage,
                            knockback: 0.0,
                            impact: 0.0,
                            splash: v.splash,
                            left: v.range + OVERSHOOT,
                            pierce: 0,
                            practised: false,
                            skill: None,
                            unbidden: false,
                            homeward: false,
                            by: Some(Slayer::of(e)),
                        });
                        events.push(Event::EnemyShot {
                            kind: e.kind,
                            shot: v.shot,
                            pos: e.pos,
                        });
                        continue;
                    }
                    if let Some(ally) = rival {
                        // One of the player's side is caught as the player
                        // would be, and has no guard to raise.
                        let toward = offset.try_normalize();
                        let caught = toward
                            .is_none_or(|d| e.facing().dot(d) >= blow.half_arc.cos())
                            && dist <= touching + e.stats.reach + LUNGE
                            && line_of_sight(grid, e.pos, ally.pos);
                        events.push(Event::EnemyBlow {
                            kind: e.kind,
                            pos: e.pos,
                            reached: false,
                        });
                        if caught {
                            wounds.push(Harm {
                                id: ally.id,
                                damage,
                            });
                        }
                        e.follow_up(dist - touching, offset, events);
                        continue;
                    }
                    let toward = offset.try_normalize();
                    let in_arc = toward.is_none_or(|d| e.facing().dot(d) >= blow.half_arc.cos());
                    let reached = dist <= touching + e.stats.reach + LUNGE
                        && in_arc
                        && line_of_sight(grid, e.pos, player_pos)
                        && !fighter.is_dead();
                    events.push(Event::EnemyBlow {
                        kind: e.kind,
                        pos: e.pos,
                        reached,
                    });
                    if reached {
                        land_on_player(grid, e, fighter, damage, offset, player_forward, events);
                    }
                    e.follow_up(dist - touching, offset, events);
                }
                Mind::Recovering { t } => {
                    // One that shoots gives ground to a player who closes
                    // in, facing them still, while it readies the next.
                    if volley.is_some()
                        && dist < KEEP_AWAY
                        && e.knock_left <= 0.0
                        && let Some(away) = (-offset).try_normalize()
                    {
                        let step = away * e.stats.speed * BACKPEDAL * dt;
                        e.pos = collision::move_circle(&pen, e.pos, step, e.stats.radius);
                        e.face(offset);
                    }
                    let t = t + dt;
                    e.mind = if t >= e.stats.recover {
                        Mind::Chasing
                    } else {
                        Mind::Recovering { t }
                    };
                }
                Mind::Bracing { t } => {
                    let Some(charge) = e.kind.charge() else {
                        e.mind = Mind::Chasing;
                        continue;
                    };
                    // As with a blow, it follows the player early on and
                    // then its facing locks: the charge goes where it
                    // points.
                    if t < charge.brace * TRACKING {
                        e.face(offset);
                    }
                    let t = t + dt;
                    if t < charge.brace {
                        e.mind = Mind::Bracing { t };
                        continue;
                    }
                    e.mind = Mind::Charging { gone: 0.0 };
                    events.push(Event::EnemyCharged {
                        kind: e.kind,
                        pos: e.pos,
                    });
                }
                Mind::Charging { gone } => {
                    let Some(charge) = e.kind.charge() else {
                        e.mind = Mind::Chasing;
                        continue;
                    };
                    let dir = e.facing();
                    let step = (charge.speed * dt).min((charge.distance - gone).max(0.0));
                    let from = e.pos;
                    let to = collision::move_circle(&pen, from, dir * step, e.stats.radius);
                    let advanced = (to - from).dot(dir).max(0.0);
                    // Where along this step it passes nearest the player.
                    let ahead = offset.dot(dir);
                    let aside = (offset - dir * ahead).length();
                    let gap = (offset - dir * ahead.clamp(0.0, advanced)).length();
                    let reaches = !e.spent
                        && !fighter.is_dead()
                        && gap <= touching + CHARGE_REACH
                        && line_of_sight(grid, from, player_pos);
                    e.pos = to;
                    if reaches {
                        // It pulls up against them, not inside them.
                        let short = (touching * touching - aside * aside).max(0.0).sqrt();
                        let stop = (ahead - short).clamp(0.0, advanced);
                        e.pos = collision::move_circle(&pen, from, dir * stop, e.stats.radius);
                        events.push(Event::EnemyBlow {
                            kind: e.kind,
                            pos: e.pos,
                            reached: true,
                        });
                        let damage = e.stats.damage * charge.damage;
                        let offset = player_pos - e.pos;
                        let outcome = land_on_player(
                            grid,
                            e,
                            fighter,
                            damage,
                            offset,
                            player_forward,
                            events,
                        );
                        // Dodged, it is stopped only by a Feint that broke
                        // its footing.
                        if outcome != Outcome::Dodged || e.is_staggered() {
                            e.end_charge(charge);
                            continue;
                        }
                        // Through where they had been: it carries on, with
                        // no second chance at them.
                        e.spent = true;
                        e.pos = to;
                    }
                    let gone = gone + advanced;
                    // A wall, a chest or whatever else stands in its way
                    // stops it dead.
                    let stopped = step > 0.0
                        && (advanced < step * 0.5
                            || solids
                                .iter()
                                .any(|&(c, r)| c.distance(e.pos) < e.stats.radius + r));
                    if stopped {
                        events.push(Event::EnemyCrashed {
                            kind: e.kind,
                            pos: e.pos,
                        });
                        if charge.crash > 0.0 {
                            e.stagger(charge.crash, events);
                        }
                        e.end_charge(charge);
                    } else if gone >= charge.distance - 1e-4 {
                        e.end_charge(charge);
                    } else {
                        e.mind = Mind::Charging { gone };
                    }
                }
                Mind::Performing { feat, t } => {
                    let windup = e.kind.feat_windup(feat).unwrap_or(0.0);
                    let follows = match feat {
                        Feat::Slam => TRACKING,
                        Feat::Spell | Feat::Lob | Feat::Hook => AIMING,
                        Feat::Summons => 0.0,
                        // Its eyes on them until it is gone.
                        Feat::Blink => 1.0,
                        Feat::Keen | Feat::Dive | Feat::Erupt => 0.0,
                        Feat::Breath => AIMING,
                    };
                    if t < windup * follows {
                        e.face(offset);
                    }
                    let t = t + dt;
                    // One that blinks does not wait for a shot that is all
                    // but on it, once it has gathered itself enough to go.
                    let hurried = feat == Feat::Blink
                        && e.kind.blink().is_some_and(|blink| t >= blink.least)
                        && shot_coming(shots, e, BLINK_CLOSE);
                    if t < windup && !hurried {
                        e.mind = Mind::Performing { feat, t };
                        continue;
                    }
                    events.push(Event::EnemyFeatDone {
                        kind: e.kind,
                        feat,
                        pos: e.pos,
                    });
                    match feat {
                        Feat::Slam => {
                            let Some(slam) = e.kind.slam() else {
                                e.mind = Mind::Chasing;
                                continue;
                            };
                            e.slam_wait = slam.wait;
                            for ally in &standing {
                                if ally.pos.distance(e.pos) - ally.radius <= slam.radius
                                    && line_of_sight(grid, e.pos, ally.pos)
                                {
                                    wounds.push(Harm {
                                        id: ally.id,
                                        damage: e.stats.damage * slam.damage,
                                    });
                                }
                            }
                            if dist - player::RADIUS <= slam.radius
                                && !fighter.is_dead()
                                && line_of_sight(grid, e.pos, player_pos)
                            {
                                let damage = e.stats.damage * slam.damage;
                                land_on_player(
                                    grid,
                                    e,
                                    fighter,
                                    damage,
                                    offset,
                                    player_forward,
                                    events,
                                );
                            }
                            if let Some(embers) = slam.embers {
                                blazes.push(Blaze {
                                    kind: e.kind,
                                    pos: e.pos,
                                    radius: embers.radius,
                                    lasts: embers.lasts,
                                    left: embers.lasts,
                                    burn: e.stats.damage * embers.burn,
                                    beat: BLAZE_BEAT,
                                });
                            }
                            e.end_feat(feat, slam.recover);
                        }
                        Feat::Spell => {
                            let Some(spell) = e.kind.spell() else {
                                e.mind = Mind::Chasing;
                                continue;
                            };
                            e.spell_wait = spell.wait;
                            let middle = (spell.bolts as f32 - 1.0) / 2.0;
                            for i in 0..spell.bolts {
                                let turn = Vec2::from_angle((i as f32 - middle) * spell.spread);
                                let dir = turn.rotate(e.facing());
                                let ahead = e.pos + dir * (e.stats.radius + SHOT_RADIUS);
                                let start = if line_of_sight(grid, e.pos, ahead) {
                                    ahead
                                } else {
                                    e.pos
                                };
                                shots.push(Shot {
                                    kind: ShotKind::Bolt,
                                    side: Side::Enemy,
                                    passed: false,
                                    pos: start,
                                    prev_pos: start,
                                    dir,
                                    speed: spell.speed,
                                    damage: e.stats.damage * spell.damage,
                                    knockback: 0.0,
                                    impact: 0.0,
                                    splash: 0.0,
                                    left: spell.furthest + OVERSHOOT,
                                    pierce: 0,
                                    practised: false,
                                    skill: None,
                                    unbidden: false,
                                    homeward: false,
                                    by: Some(Slayer::of(e)),
                                });
                            }
                            // One release, however many bolts leave by it.
                            events.push(Event::EnemyShot {
                                kind: e.kind,
                                shot: ShotKind::Bolt,
                                pos: e.pos,
                            });
                            e.end_feat(feat, spell.recover);
                        }
                        Feat::Summons => {
                            let Some(summons) = e.kind.summons() else {
                                e.mind = Mind::Chasing;
                                continue;
                            };
                            callers.push(index);
                            e.end_feat(feat, summons.recover);
                        }
                        Feat::Lob => {
                            let Some(lob) = e.kind.lob() else {
                                e.mind = Mind::Chasing;
                                continue;
                            };
                            e.lob_wait = lob.wait;
                            // Along the way it faces, as far off as they
                            // now are, and down on open floor: short of
                            // any wall on the way.
                            let dir = e.facing();
                            let far = offset.dot(dir).clamp(0.5 * lob.nearest, lob.furthest);
                            let steps = (far / 0.1).ceil().max(1.0) as usize;
                            let to = (1..=steps)
                                .map(|i| e.pos + dir * (far * i as f32 / steps as f32))
                                .take_while(|&p| line_of_sight(grid, e.pos, p))
                                .last()
                                .unwrap_or(e.pos);
                            lobs.push(Lobbed {
                                kind: e.kind,
                                elite: e.elite,
                                from: e.pos,
                                to,
                                flight: lob.flight,
                                t: 0.0,
                                radius: lob.radius,
                                damage: e.stats.damage * lob.damage,
                                burn: e.stats.damage * lob.burn,
                                lasts: lob.lasts,
                            });
                            e.end_feat(feat, lob.recover);
                        }
                        Feat::Blink => {
                            let Some(blink) = e.kind.blink() else {
                                e.mind = Mind::Chasing;
                                continue;
                            };
                            // Out wherever there is room now, for they
                            // have moved since it began.
                            let fled = Fled {
                                pos: player_pos,
                                forward: rival.is_none().then_some(player_forward),
                                player: the_player,
                            };
                            let Some(to) =
                                blink_spot(grid, flow, &landings, &bodies, shots, blink, e, fled)
                            else {
                                e.blink_wait = BLINK_RETRY;
                                e.mind = Mind::Chasing;
                                continue;
                            };
                            let from = e.pos;
                            // There at once, and not carried there: nothing
                            // of it is seen on the way.
                            e.pos = to;
                            e.prev_pos = to;
                            e.knock = Vec2::ZERO;
                            e.knock_left = 0.0;
                            e.face(player_pos - to);
                            e.blinked += 1;
                            e.blink_wait = blink.wait;
                            e.lob_wait = e.lob_wait.min(blink.lob_after);
                            events.push(Event::EnemyBlinked {
                                kind: e.kind,
                                from,
                                to,
                            });
                            e.end_feat(feat, blink.recover);
                        }
                        Feat::Hook => {
                            let Some(hook) = e.kind.hook() else {
                                e.mind = Mind::Chasing;
                                continue;
                            };
                            e.hook_wait = hook.wait;
                            let dir = e.facing();
                            let tip = e.pos + dir * e.stats.radius;
                            e.chain = Some(Chain {
                                tip,
                                prev_tip: tip,
                                dir,
                                out: 0.0,
                                caught: false,
                                spent: false,
                                down: false,
                            });
                            e.mind = Mind::Hauling { t: 0.0 };
                        }
                        Feat::Keen => {
                            let Some(keen) = e.kind.keen() else {
                                e.mind = Mind::Chasing;
                                continue;
                            };
                            e.keen_wait = keen.wait;
                            keened.push(index);
                            e.end_feat(feat, keen.recover);
                        }
                        Feat::Dive => {
                            divers.push(index);
                            e.mind = Mind::Tunnelling { t: 0.0 };
                        }
                        Feat::Breath => {
                            let Some(breath) = e.kind.breath() else {
                                e.mind = Mind::Chasing;
                                continue;
                            };
                            // From here on, so that one staggered out of it
                            // does not begin another at once.
                            e.breath_wait = breath.lasts + breath.wait;
                            e.mind = Mind::Breathing { t: 0.0 };
                        }
                        // Only one in [`Combat::under`] is ever at this.
                        Feat::Erupt => e.mind = Mind::Chasing,
                    }
                }
                Mind::Breathing { t } => {
                    let Some(breath) = e.kind.breath() else {
                        e.mind = Mind::Chasing;
                        continue;
                    };
                    e.turn_toward(offset, breath.turn * dt);
                    let beats = |t: f32| (t / BREATH_BEAT + 1e-3).floor();
                    let now = t + dt;
                    if beats(now) > beats(t) {
                        breaths.push(arrivals::Gout::of(e, breath));
                    }
                    if now < breath.lasts {
                        e.mind = Mind::Breathing { t: now };
                    } else {
                        e.end_feat(Feat::Breath, breath.recover);
                    }
                }
                // Out of [`Combat::enemies`] from the tick it gets here:
                // see [`Combat::tick_under`].
                Mind::Tunnelling { .. } => {}
                Mind::Hauling { t } => {
                    let (Some(hook), Some(mut chain)) = (e.kind.hook(), e.chain) else {
                        e.chain = None;
                        e.mind = Mind::Chasing;
                        continue;
                    };
                    let mut t = t + dt;
                    chain.prev_tip = chain.tip;
                    if !chain.caught {
                        // Flying: straight along the way it was thrown,
                        // until it meets the player, a wall or the end of
                        // its chain.
                        let step = hook.speed * dt;
                        let from = chain.tip;
                        let to = from + chain.dir * step;
                        let rel = player_pos - from;
                        let ahead = rel.dot(chain.dir).clamp(0.0, step);
                        let gap = (rel - chain.dir * ahead).length();
                        let reaches = !chain.spent
                            && !fighter.is_dead()
                            && gap <= player::RADIUS + SHOT_RADIUS
                            && line_of_sight(grid, e.pos, player_pos);
                        let mut fell = None;
                        if reaches {
                            chain.tip = from + chain.dir * ahead;
                            let damage = e.stats.damage * hook.damage;
                            match land_on_player(
                                grid,
                                e,
                                fighter,
                                damage,
                                offset,
                                player_forward,
                                events,
                            ) {
                                Outcome::Hit => {
                                    chain.caught = true;
                                    chain.tip = player_pos;
                                    t = 0.0;
                                    events.push(Event::Hooked {
                                        kind: e.kind,
                                        pos: player_pos,
                                    });
                                }
                                // Through where they had been: it flies on,
                                // with no second chance at them.
                                Outcome::Dodged => chain.spent = true,
                                Outcome::Blocked | Outcome::Parried => fell = Some(chain.tip),
                            }
                            // The blow may have been its own undoing (a
                            // parry, Feint or Thorns): the chain is let go
                            // at the top of the next tick.
                            if !e.is_alive() || e.is_staggered() {
                                e.chain = Some(chain);
                                continue;
                            }
                        }
                        if !chain.caught && fell.is_none() {
                            chain.out += step;
                            if !line_of_sight(grid, from, to) {
                                fell = Some(from);
                            } else {
                                chain.tip = to;
                                if chain.out >= hook.furthest + HOOK_OVERSHOOT {
                                    fell = Some(to);
                                }
                            }
                        }
                        if let Some(at) = fell {
                            // Nothing caught: it lies where it fell, and he
                            // is left dragging the chain back in.
                            e.chain = Some(Chain {
                                tip: at,
                                prev_tip: at,
                                down: true,
                                ..chain
                            });
                            events.push(Event::HookFell {
                                kind: e.kind,
                                pos: at,
                            });
                            e.end_feat(Feat::Hook, hook.recover);
                            continue;
                        }
                        e.chain = Some(chain);
                        e.mind = Mind::Hauling { t };
                        continue;
                    }
                    // Hauling them in. A dodge tears them free, and so does
                    // a wall coming between; at its feet it lets the chain
                    // go and strikes.
                    let free = fighter.is_dead()
                        || fighter.is_invulnerable()
                        || !line_of_sight(grid, e.pos, player_pos);
                    let arrived = dist <= touching + HAUL_TO || t >= HAUL_MAX;
                    if free || arrived {
                        e.chain = None;
                        events.push(Event::HookFreed {
                            kind: e.kind,
                            pos: player_pos,
                        });
                        if free {
                            // Torn out of them, it lies where they were.
                            e.chain = Some(Chain {
                                tip: player_pos,
                                prev_tip: player_pos,
                                caught: false,
                                down: true,
                                ..chain
                            });
                            e.end_feat(Feat::Hook, hook.recover);
                        } else {
                            e.face(offset);
                            e.settle_on(0.0);
                            e.mind = Mind::WindingUp { t: 0.0 };
                            events.push(Event::EnemyWindup {
                                kind: e.kind,
                                pos: e.pos,
                            });
                        }
                        continue;
                    }
                    if let Some(toward) = (-offset).try_normalize() {
                        let room = (dist - touching).max(0.0);
                        haul += toward * (hook.drag * dt).min(room);
                    }
                    e.face(offset);
                    chain.tip = player_pos;
                    e.chain = Some(chain);
                    e.mind = Mind::Hauling { t };
                }
                Mind::Staggered { t, length } => {
                    let cruel = if e.kind.is_boss_tier() {
                        0.0
                    } else {
                        fighter.gear.cruel
                    };
                    let t = t + dt / (1.0 + cruel);
                    e.mind = if t >= length {
                        e.poise = e.stats.poise;
                        // It finds its feet before it thinks of charging.
                        e.charge_wait = e.charge_wait.max(AFTER_STAGGER);
                        Mind::Chasing
                    } else {
                        Mind::Staggered { t, length }
                    };
                }
            }
        }
        for wound in wounds {
            self.crew.wound(wound, events);
        }
        for index in callers {
            self.call_up(grid, index, player_pos);
        }
        for index in keened {
            self.hearten(grid, index);
        }
        for gout in breaths {
            self.scorch(grid, gout, player_pos, events);
        }
        // The last of them first, so that no index is out by one.
        for index in divers.into_iter().rev() {
            self.under.push(self.enemies.remove(index));
        }
        haul
    }

    /// Carries every gob of fire in the air a little further, and brings
    /// down each whose flight is over (see [`Lob`]): it bursts over
    /// whatever its fire reaches in plain sight of where it lands, the
    /// player, their allies and enemies alike bar those no fire harms,
    /// and leaves that floor burning (see [`Blaze`]). The player meets the
    /// landing as they do a bolt's blast: it can be dodged through, blocked
    /// or parried, and armour turns its share. Walls stop it.
    fn tick_lobs(
        &mut self,
        grid: &impl TileGrid,
        player_pos: Vec2,
        player_forward: Vec2,
        dt: f32,
        events: &mut Vec<Event>,
    ) {
        let mut landed = Vec::new();
        self.lobs.retain_mut(|lob| {
            lob.t += dt;
            let down = lob.t >= lob.flight;
            if down {
                landed.push(*lob);
            }
            !down
        });
        for lob in landed {
            let pos = lob.to;
            events.push(Event::LobLanded {
                kind: lob.kind,
                pos,
                radius: lob.radius,
            });
            let offset = pos - player_pos;
            if offset.length() - player::RADIUS <= lob.radius
                && !self.fighter.is_dead()
                && line_of_sight(grid, pos, player_pos)
            {
                let from = offset.try_normalize().unwrap_or(-player_forward);
                self.fighter
                    .receive(lob.damage, from, player_forward, events);
                self.fighter.blame(Some(Slayer::Enemy {
                    name: lob.kind.def().name,
                    elite: lob.elite,
                }));
            }
            for ally in self.crew.standing() {
                if ally.pos.distance(pos) - ally.radius <= lob.radius
                    && line_of_sight(grid, pos, ally.pos)
                {
                    let wound = Harm {
                        id: ally.id,
                        damage: lob.damage,
                    };
                    self.crew.wound(wound, events);
                }
            }
            for e in self.enemies.iter_mut().filter(|e| e.is_alive()) {
                let offset = e.pos - pos;
                if e.kind.is_fireproof()
                    || offset.length() - e.stats.radius > lob.radius
                    || !line_of_sight(grid, pos, e.pos)
                {
                    continue;
                }
                let blow = Blow {
                    damage: lob.damage,
                    dir: offset.try_normalize().unwrap_or(Vec2::X),
                    knockback: 0.0,
                    impact: LOB_IMPACT,
                };
                strike(grid, e, blow, events);
            }
            self.blazes.push(Blaze {
                kind: lob.kind,
                pos,
                radius: lob.radius,
                lasts: lob.lasts,
                left: lob.lasts,
                burn: lob.burn,
                beat: BLAZE_BEAT,
            });
        }
    }

    /// Burns every patch of floor on fire a little lower, and at each beat
    /// (see [`BLAZE_BEAT`]) takes its toll of whatever stands on it in
    /// plain sight of its middle: the player, their allies and enemies
    /// alike, bar those no fire harms. It is no blow: no guard meets it
    /// and nothing answers it, it shoves and unsteadies no one, and it
    /// passes a player early in a dodge; armour turns its share. What it
    /// kills is slain as by any blow, though by no weapon.
    fn tick_blazes(
        &mut self,
        grid: &impl TileGrid,
        player_pos: Vec2,
        dt: f32,
        events: &mut Vec<Event>,
    ) {
        let mut beats = Vec::new();
        self.blazes.retain_mut(|blaze| {
            blaze.left -= dt;
            blaze.beat -= dt;
            // Its last beat would fall as it goes out, and does not come.
            let lit = blaze.left > 1e-3;
            if lit && blaze.beat <= 1e-4 {
                blaze.beat += BLAZE_BEAT;
                beats.push(*blaze);
            }
            lit
        });
        for blaze in beats {
            let on_it = |at: Vec2, radius: f32| {
                at.distance(blaze.pos) - radius <= blaze.radius
                    && line_of_sight(grid, blaze.pos, at)
            };
            if on_it(player_pos, player::RADIUS) {
                self.fighter.burn(blaze.burn, Slayer::BurningGround, events);
            }
            for ally in self.crew.standing() {
                if on_it(ally.pos, ally.radius) {
                    let wound = Harm {
                        id: ally.id,
                        damage: blaze.burn,
                    };
                    self.crew.wound(wound, events);
                }
            }
            for e in self.enemies.iter_mut().filter(|e| e.is_alive()) {
                if e.kind.is_fireproof() || !on_it(e.pos, e.stats.radius) {
                    continue;
                }
                let blow = Blow {
                    damage: blaze.burn,
                    dir: (e.pos - blaze.pos).try_normalize().unwrap_or(Vec2::X),
                    knockback: 0.0,
                    impact: 0.0,
                };
                strike(grid, e, blow, events);
            }
        }
    }

    /// Brings up what the enemy at `index` calls this time (see
    /// [`Summons`]): round it, each on open ground it can see, clear of
    /// everything solid, of each other and of the player. One there is no
    /// room for does not come.
    fn call_up(&mut self, grid: &impl TileGrid, index: usize, player_pos: Vec2) {
        /// How far from the caller's middle they may come up, in tiles, the
        /// likeliest first, and how many ways round are tried.
        const OUT: [f32; 4] = [1.4, 1.9, 1.0, 2.5];
        const WAYS: usize = 12;
        let caller = &mut self.enemies[index];
        let Some(summons) = caller.kind.summons() else {
            return;
        };
        let first = caller.called * summons.count;
        caller.called += 1;
        let (from, yaw) = (caller.pos, caller.yaw);
        let due = caller.could_call();
        for (n, mut e) in due.into_iter().skip(first).take(summons.count).enumerate() {
            let radius = e.stats.radius;
            let start = n * WAYS / summons.count;
            let spot =
                OUT.into_iter()
                    .flat_map(|out| (0..WAYS).map(move |i| (out, (start + i) % WAYS)))
                    .map(|(out, way)| {
                        let a = yaw + std::f32::consts::TAU * way as f32 / WAYS as f32;
                        from + Vec2::new(a.sin(), -a.cos()) * out
                    })
                    .find(|&p| {
                        !collision::overlaps_wall(grid, p, radius)
                            && line_of_sight(grid, from, p)
                            && p.distance(player_pos) > radius + player::RADIUS + 0.3
                            && !self.solids().any(|(c, r)| c.distance(p) < r + radius)
                            && !self.enemies.iter().any(|o| {
                                o.is_alive() && o.pos.distance(p) < o.stats.radius + radius
                            })
                            && !self.on_a_slab(p)
                    });
            let Some(pos) = spot else {
                continue;
            };
            e.pos = pos;
            e.prev_pos = pos;
            e.face(player_pos - pos);
            e.rouse();
            e.rising = RISE_TIME;
            e.mind = Mind::Recovering {
                t: e.stats.recover - RISE_TIME,
            };
            e.practised();
            self.enemies.push(e);
        }
    }

    /// Swells every slain enemy that is to burst a little further, and
    /// bursts each whose fuse has run out (see [`Burst`]). It reaches the
    /// player as a bolt's blast does (see [`Fighter::receive`]): it can be
    /// dodged through, blocked or parried, and it is no blow for Thorns to
    /// answer. It is no blow of the player's either, so what it does to
    /// other enemies owes nothing to what they wear; but whatever it slays
    /// is slain as by any blow, and one that bursts itself starts to swell.
    /// Walls stop it, and props stand through it.
    fn tick_bursts(
        &mut self,
        grid: &impl TileGrid,
        player_pos: Vec2,
        player_forward: Vec2,
        dt: f32,
        events: &mut Vec<Event>,
    ) {
        let mut bursting = Vec::new();
        for e in &mut self.enemies {
            let Mind::Swelling { t } = e.mind else {
                continue;
            };
            let t = t + dt;
            match e.kind.burst() {
                Some(burst) if t < burst.fuse => e.mind = Mind::Swelling { t },
                burst => {
                    e.mind = Mind::Dying { t: 0.0 };
                    bursting.extend(burst.map(|b| (b, e.kind, e.pos, e.stats, Slayer::of(e))));
                }
            }
        }
        for (burst, kind, pos, stats, by) in bursting {
            events.push(Event::EnemyBurst { kind, pos });
            let damage = stats.damage * burst.damage;
            let offset = pos - player_pos;
            let share = burst.share(offset.length() - player::RADIUS, stats.radius);
            if share > 0.0 && !self.fighter.is_dead() && line_of_sight(grid, pos, player_pos) {
                let from = offset.try_normalize().unwrap_or(-player_forward);
                self.fighter
                    .receive(damage * share, from, player_forward, events);
                self.fighter.blame(Some(by));
            }
            for ally in self.crew.standing() {
                let share = burst.share(ally.pos.distance(pos) - ally.radius, stats.radius);
                if share > 0.0 && line_of_sight(grid, pos, ally.pos) {
                    let wound = Harm {
                        id: ally.id,
                        damage: damage * share,
                    };
                    self.crew.wound(wound, events);
                }
            }
            for e in self.enemies.iter_mut().filter(|e| e.is_alive()) {
                let offset = e.pos - pos;
                let share = burst.share(offset.length() - e.stats.radius, stats.radius);
                if share <= 0.0 || !line_of_sight(grid, pos, e.pos) {
                    continue;
                }
                let blow = Blow {
                    damage: damage * share,
                    dir: offset.try_normalize().unwrap_or(Vec2::X),
                    knockback: burst.knockback * share,
                    impact: burst.impact * share,
                };
                strike(grid, e, blow, events);
            }
        }
    }

    /// Every enemy that has just noticed the player, or been struck
    /// unawares (killed outright or not), rouses the idle ones within
    /// [`ALARM`] that it can see, quiet gear bringing that nearer as it does
    /// their own notice. Those roused this way do not pass it on, so one
    /// cry wakes a room and not the floor. A boss whose room the player is
    /// out of (see [`Lair`]) is not roused.
    fn raise_alarms(&mut self, grid: &impl TileGrid, player_pos: Vec2, events: &mut Vec<Event>) {
        let mut cries: Vec<Vec2> = Vec::new();
        for e in &mut self.enemies {
            if std::mem::take(&mut e.alarm) {
                cries.push(e.pos);
            }
        }
        if cries.is_empty() {
            return;
        }
        // A boss whose room the player is out of hears no cry.
        let deaf = self.lair.is_some_and(|lair| !lair.holds(player_pos));
        for e in &mut self.enemies {
            if e.mind != Mind::Idle || e.lost > 0.0 || e.disguised() || (deaf && e.kind.is_boss()) {
                continue;
            }
            let near = ALARM * self.fighter.noticed_by(e.kind);
            let hears =
                |&cry: &Vec2| cry.distance(e.pos) <= near && line_of_sight(grid, cry, e.pos);
            if cries.iter().any(hears) {
                e.rouse();
                events.push(Event::EnemyNoticed {
                    kind: e.kind,
                    pos: e.pos,
                });
            }
        }
    }

    /// A nimble enemy (see [`EnemyKind::sidestep`]) closing on the player
    /// springs aside from a shot of theirs about to reach it: [`SIDESTEP`]
    /// tiles off the shot's path, to the side it already stands on unless
    /// there is more room on the other, [`SIDESTEP_WARNING`] before the
    /// shot arrives. It does so only while it is making for the player
    /// (not mid-blow, mid-charge or reeling), only once every so often, and
    /// only with room to: in a narrow passage it has to take the shot.
    fn spring_aside(&mut self, grid: &impl TileGrid, events: &mut Vec<Event>) {
        for e in &mut self.enemies {
            let Some(wait) = e.kind.sidestep() else {
                continue;
            };
            if e.mind != Mind::Chasing || e.sidestep_wait > 0.0 || e.knock_left > 0.0 {
                continue;
            }
            let near = e.stats.radius + SHOT_RADIUS + SIDESTEP_MARGIN;
            let threat = self
                .shots
                .iter()
                .filter(|s| s.side == Side::Player)
                .find_map(|s| {
                    let to = e.pos - s.pos;
                    let along = to.dot(s.dir);
                    let off = to - s.dir * along;
                    let coming = along > 0.0
                        && along <= s.left + near
                        && along <= s.speed * SIDESTEP_WARNING
                        && off.length() <= near;
                    coming.then_some((s.dir, off))
                });
            let Some((dir, off)) = threat else {
                continue;
            };
            let across = Vec2::new(-dir.y, dir.x);
            let lean = off.dot(across);
            let own = if lean > 0.0 || (lean == 0.0 && e.loot_seed & 1 == 0) {
                across
            } else {
                -across
            };
            let room = |way: Vec2| {
                let to = collision::move_circle(grid, e.pos, way * SIDESTEP, e.stats.radius);
                (to - e.pos).dot(way)
            };
            let (here, there) = (room(own), room(-own));
            let way = if here >= SIDESTEP_ROOM || here >= there {
                own
            } else {
                -own
            };
            if here.max(there) < SIDESTEP_ROOM {
                continue;
            }
            e.sidestep_wait = wait;
            e.shove(way * SIDESTEP);
            events.push(Event::EnemySidestepped {
                kind: e.kind,
                pos: e.pos,
            });
        }
    }

    /// One that blinks (see [`Blink`]) and is free to begins to, with a
    /// shot of the player's [`BLINK_WARNING`] from reaching it: it is gone
    /// before the shot arrives, unless that was loosed from nearer than it
    /// takes to go. Like a spring aside, only while it is making for the
    /// player, and only with somewhere to come out.
    fn blink_from_shots(
        &mut self,
        grid: &impl TileGrid,
        player_pos: Vec2,
        player_forward: Vec2,
        events: &mut Vec<Event>,
    ) {
        let ready = |e: &Enemy| {
            e.kind.blink().is_some()
                && e.mind == Mind::Chasing
                && e.blink_wait <= 0.0
                && e.knock_left <= 0.0
                && e.lost <= 0.0
        };
        if !self.enemies.iter().any(ready) {
            return;
        }
        let solids = self.no_landing();
        let bodies = bodies(&self.enemies, &self.crew.standing());
        let fled = Fled {
            pos: player_pos,
            forward: Some(player_forward),
            player: player_pos,
        };
        for e in &mut self.enemies {
            let Some(blink) = e.kind.blink().filter(|_| ready(e)) else {
                continue;
            };
            let coming = shot_coming(&self.shots, e, BLINK_WARNING);
            if !coming {
                continue;
            }
            if blink_spot(
                grid,
                &self.flow,
                &solids,
                &bodies,
                &self.shots,
                blink,
                e,
                fled,
            )
            .is_none()
            {
                e.blink_wait = BLINK_RETRY;
                continue;
            }
            e.face(player_pos - e.pos);
            e.running = false;
            e.quarrel = None;
            e.mind = Mind::Performing {
                feat: Feat::Blink,
                t: 0.0,
            };
            events.push(Event::EnemyFeat {
                kind: e.kind,
                feat: Feat::Blink,
                pos: e.pos,
            });
        }
    }

    /// Keeps living enemies from standing inside each other, inside chests
    /// or inside standing props.
    fn separate(&mut self, grid: &impl TileGrid) {
        let n = self.enemies.len();
        for i in 0..n {
            if !self.enemies[i].is_alive() || self.enemies[i].disguised() {
                continue;
            }
            let mut push = Vec2::ZERO;
            let (pos, radius) = (self.enemies[i].pos, self.enemies[i].stats.radius);
            for (j, other) in self.enemies.iter().enumerate() {
                if i == j || !other.is_alive() {
                    continue;
                }
                let min = radius + other.stats.radius;
                let offset = pos - other.pos;
                let d = offset.length();
                // A chest gives no ground: whoever is against it does.
                let share = if other.disguised() { 1.0 } else { 0.5 };
                if d < min {
                    // Two on the same spot part along a direction that
                    // differs for each, so they do not stay stacked.
                    let away =
                        offset
                            .try_normalize()
                            .unwrap_or(if i < j { Vec2::X } else { Vec2::NEG_X });
                    push += away * (min - d) * share;
                }
            }
            for (centre, solid) in self.solids() {
                let min = radius + solid;
                let offset = pos - centre;
                let d = offset.length();
                if d < min {
                    push += offset.try_normalize().unwrap_or(Vec2::X) * (min - d);
                }
            }
            if push != Vec2::ZERO {
                let e = &mut self.enemies[i];
                // A boss is not jostled out of its room either.
                let pen = Pen {
                    grid,
                    lair: self
                        .lair
                        .filter(|lair| e.kind.is_boss() && lair.holds(e.pos)),
                };
                e.pos = collision::move_circle(&pen, e.pos, push, e.stats.radius);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::AsciiGrid;

    const DT: f32 = 1.0 / 60.0;
    const NORTH: Vec2 = Vec2::NEG_Y;

    fn open_room() -> AsciiGrid {
        AsciiGrid::new(&[
            "############",
            "#..........#",
            "#..........#",
            "#..........#",
            "#..........#",
            "#..........#",
            "############",
        ])
    }

    fn with_enemy(kind: EnemyKind, pos: Vec2) -> Combat {
        let mut c = Combat::new();
        c.enemies.push(Enemy::new(kind, false, 1, pos));
        c
    }

    /// Runs `seconds` of combat with the player standing at `player`, facing
    /// `forward`, and returns every event. With `attack`, the player clicks
    /// attack whenever the weapon is ready, as holding the button used to:
    /// a plain light swing each time (the chain is never carried on, so no
    /// finisher), or a draw or a cast.
    fn run(
        c: &mut Combat,
        grid: &AsciiGrid,
        player: &mut Vec2,
        forward: Vec2,
        attack: bool,
        seconds: f32,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        for _ in 0..(seconds / DT).round() as u32 {
            let ready = c.fighter.swing == Swing::Ready;
            if attack && ready {
                c.fighter.combo_window = 0.0;
                c.fighter.combo = 1;
            }
            let controls = Controls::tap(attack && ready);
            c.tick(grid, player, forward, controls, DT, &mut events);
            for e in c.enemies.iter().filter(|e| e.is_alive()) {
                assert!(
                    !collision::overlaps_wall(grid, e.pos, e.stats.radius),
                    "{:?} is in a wall at {}",
                    e.kind,
                    e.pos
                );
            }
        }
        events
    }

    fn count(events: &[Event], f: impl Fn(&Event) -> bool) -> usize {
        events.iter().filter(|e| f(e)).count()
    }

    #[test]
    fn deeper_and_elite_enemies_are_stronger() {
        for kind in EnemyKind::ALL {
            let a = enemy_stats(kind, false, 1);
            let b = enemy_stats(kind, false, 6);
            let elite = enemy_stats(kind, true, 1);
            assert_eq!(a, kind.base());
            assert!(b.max_health > a.max_health && b.damage > a.damage);
            assert_eq!(b.speed, a.speed);
            assert!(elite.max_health > a.max_health * 2.0 && elite.damage > a.damage);
            assert_eq!(enemy_stats(kind, false, 0), a);
        }
        assert!(elite_chance(1) < elite_chance(10));
        assert!(elite_chance(10_000) <= 0.35);
        assert!(EnemyKind::Lord.base().max_health > EnemyKind::Brute.base().max_health);
    }

    #[test]
    fn sight_is_blocked_by_walls() {
        let g = AsciiGrid::new(&["#####", "#.#.#", "#...#", "#####"]);
        let (a, b, c) = (
            Vec2::new(1.5, 1.5),
            Vec2::new(3.5, 1.5),
            Vec2::new(1.5, 2.5),
        );
        assert!(!line_of_sight(&g, a, b));
        assert!(line_of_sight(&g, a, c));
        assert!(line_of_sight(&g, c, Vec2::new(3.5, 2.5)));
        assert!(line_of_sight(&g, a, a));
    }

    #[test]
    fn an_enemy_out_of_sight_stays_idle_until_seen() {
        // Two rooms joined by a gap at the bottom.
        let g = AsciiGrid::new(&[
            "#########",
            "#...#...#",
            "#...#...#",
            "#...#...#",
            "#.......#",
            "#########",
        ]);
        let mut c = with_enemy(EnemyKind::Skeleton, Vec2::new(6.5, 1.5));
        let mut player = Vec2::new(1.5, 1.5);
        let events = run(&mut c, &g, &mut player, NORTH, false, 2.0);
        assert_eq!(c.enemies[0].mind, Mind::Idle);
        assert!(events.is_empty());
        assert_eq!(c.enemies[0].pos, Vec2::new(6.5, 1.5));

        // Step into the gap, in plain view.
        player = Vec2::new(5.5, 4.5);
        let events = run(&mut c, &g, &mut player, NORTH, false, 0.1);
        assert_eq!(
            count(&events, |e| matches!(e, Event::EnemyNoticed { .. })),
            1
        );
        assert_ne!(c.enemies[0].mind, Mind::Idle);
    }

    #[test]
    fn an_enemy_hears_a_player_right_behind_a_corner() {
        let g = AsciiGrid::new(&["#####", "#.#.#", "#...#", "#####"]);
        let mut c = with_enemy(EnemyKind::Skeleton, Vec2::new(1.5, 1.5));
        // Out of sight, but only a step and a half away through the wall.
        let mut player = Vec2::new(2.5, 2.5);
        run(&mut c, &g, &mut player, NORTH, false, 0.05);
        assert_ne!(c.enemies[0].mind, Mind::Idle);
    }

    #[test]
    fn a_chasing_enemy_finds_its_way_round_walls_and_strikes() {
        // The enemy must go down, along and back up to reach the player.
        let g = AsciiGrid::new(&[
            "###########",
            "#...#.#...#",
            "#...#.#...#",
            "#...#.#...#",
            "#.........#",
            "###########",
        ]);
        let mut c = with_enemy(EnemyKind::Skeleton, Vec2::new(1.5, 1.5));
        c.enemies[0].mind = Mind::Chasing;
        // Enough health to take every blow it lands in the time.
        let full = 10.0 * PLAYER_MAX_HEALTH;
        (c.fighter.max_health, c.fighter.health) = (full, full);
        let mut player = Vec2::new(9.0, 1.5);
        let start = player;
        let events = run(&mut c, &g, &mut player, NORTH, false, 14.0);
        let hits = count(&events, |e| matches!(e, Event::PlayerHit { .. }));
        assert!(hits >= 1, "never reached the player: {:?}", c.enemies[0]);
        assert!(c.fighter.health < full);
        assert_eq!(
            c.fighter.health,
            full - hits as f32 * EnemyKind::Skeleton.base().damage
        );
        // It stops at arm's length rather than walking into the player.
        let e = &c.enemies[0];
        assert!(e.pos.distance(player) >= e.stats.radius + player::RADIUS - 0.02);
        assert!(player.distance(start) < 0.05);
    }

    #[test]
    fn a_blow_takes_time_and_can_be_stepped_away_from() {
        let g = open_room();
        let mut c = with_enemy(EnemyKind::Brute, Vec2::new(5.5, 2.5));
        c.enemies[0].mind = Mind::Chasing;
        let mut player = Vec2::new(5.5, 3.8);
        // It commits to a blow, and nothing has landed just before it would.
        let windup = EnemyKind::Brute.base().windup;
        let events = run(&mut c, &g, &mut player, NORTH, false, windup - 0.1);
        assert!(c.enemies[0].windup_progress().is_some());
        assert!(events.iter().all(|e| !matches!(e, Event::PlayerHit { .. })));

        // Back well out of reach before it lands: it misses.
        player = Vec2::new(5.5, 5.4);
        let events = run(&mut c, &g, &mut player, NORTH, false, 0.3);
        assert!(events.iter().all(|e| !matches!(e, Event::PlayerHit { .. })));
        assert_eq!(c.fighter.health, PLAYER_MAX_HEALTH);
        assert!(matches!(c.enemies[0].mind, Mind::Recovering { .. }));
    }

    #[test]
    fn three_sword_blows_fell_a_skeleton() {
        let g = open_room();
        let mut c = with_enemy(EnemyKind::Skeleton, Vec2::new(5.5, 2.0));
        let mut player = Vec2::new(5.5, 3.0);
        let mut events = Vec::new();
        let mut swings = 0;
        for _ in 0..600 {
            let before = events.len();
            c.tick(&g, &mut player, NORTH, Controls::tap(true), DT, &mut events);
            swings += count(&events[before..], |e| matches!(e, Event::SwingHit { .. }));
            if c.alive() == 0 {
                break;
            }
            // Follow it as it is knocked back, as a player would.
            let e = &c.enemies[0];
            player = e.pos + Vec2::new(0.0, e.stats.radius + player::RADIUS + 0.2);
        }
        assert_eq!(swings, 3);
        assert_eq!(count(&events, |e| matches!(e, Event::EnemyDied { .. })), 1);
        // The body lingers, harmless, then is gone.
        assert_eq!(c.enemies.len(), 1);
        let health = c.fighter.health;
        run(&mut c, &g, &mut player, NORTH, false, DEATH_TIME + 0.1);
        assert!(c.enemies.is_empty());
        assert_eq!(c.fighter.health, health);
    }

    #[test]
    fn swings_miss_behind_the_player_out_of_reach_and_through_walls() {
        let g = open_room();
        let player = Vec2::new(5.5, 3.5);
        let swing_at = |enemy: Vec2, forward: Vec2, grid: &AsciiGrid| {
            let mut c = with_enemy(EnemyKind::Lord, enemy);
            // Keep it from walking about: it is only a target here.
            c.enemies[0].mind = Mind::Recovering { t: -100.0 };
            let mut p = player;
            let events = run(&mut c, grid, &mut p, forward, true, SWORD.windup + 0.05);
            (
                count(&events, |e| matches!(e, Event::SwingHit { .. })),
                count(&events, |e| matches!(e, Event::SwingMissed)),
            )
        };
        // In front and close: hit.
        assert_eq!(swing_at(Vec2::new(5.5, 2.5), NORTH, &g), (1, 0));
        // Same spot, but facing away.
        assert_eq!(swing_at(Vec2::new(5.5, 2.5), Vec2::Y, &g), (0, 1));
        // In front but too far.
        assert_eq!(swing_at(Vec2::new(5.5, 1.45), NORTH, &g), (0, 1));
        // Off to the side, outside the arc.
        assert_eq!(swing_at(Vec2::new(6.8, 3.5), NORTH, &g), (0, 1));
        // Within the arc, off-centre.
        assert_eq!(swing_at(Vec2::new(6.1, 2.6), NORTH, &g), (1, 0));

        // Close enough, but with a wall between.
        let walled = AsciiGrid::new(&["#####", "#...#", "#####", "#...#", "#####"]);
        let mut c = with_enemy(EnemyKind::Skeleton, Vec2::new(2.5, 1.7));
        // A weapon long enough to span the wall, so only sight stops it.
        c.fighter.weapon.reach = 2.0;
        c.enemies[0].mind = Mind::Recovering { t: -100.0 };
        let mut p = Vec2::new(2.5, 3.3);
        let events = run(&mut c, &walled, &mut p, NORTH, true, SWORD.windup + 0.05);
        assert_eq!(count(&events, |e| matches!(e, Event::SwingHit { .. })), 0);
        assert_eq!(c.enemies[0].health, c.enemies[0].stats.max_health);
    }

    #[test]
    fn pressing_whenever_ready_swings_at_the_weapon_s_pace() {
        let g = open_room();
        let mut c = Combat::new();
        let mut player = Vec2::new(5.5, 3.5);
        let events = run(&mut c, &g, &mut player, NORTH, true, 4.5);
        let started = count(&events, |e| matches!(e, Event::SwingStarted));
        let cycle = SWORD.windup + SWORD.recover;
        let expected = 4.5 / cycle;
        assert!(
            (started as f32 - expected).abs() <= 1.5,
            "{started} swings in 4.5 s, expected about {expected}"
        );
        // Every swing that had time to land hit nothing.
        let missed = count(&events, |e| matches!(e, Event::SwingMissed));
        assert!(missed == started || missed + 1 == started);
    }

    #[test]
    fn notices_windups_and_blows_are_announced_where_they_happen() {
        let g = open_room();
        let at = Vec2::new(5.5, 2.6);
        let mut c = with_enemy(EnemyKind::Skeleton, at);
        c.enemies[0].health = 1000.0;
        let mut player = Vec2::new(5.5, 3.4);
        let events = run(&mut c, &g, &mut player, NORTH, true, 0.6);
        assert!(events.iter().any(|e| matches!(
            e,
            Event::EnemyNoticed { kind: EnemyKind::Skeleton, pos } if pos.distance(at) < 1e-4
        )));
        assert!(count(&events, |e| matches!(e, Event::EnemyWindup { .. })) >= 1);
        // Each landed swing comes straight after the blow it dealt.
        let hits: Vec<usize> = (0..events.len())
            .filter(|&i| matches!(events[i], Event::SwingHit { .. }))
            .collect();
        assert!(!hits.is_empty());
        for i in hits {
            assert!(matches!(
                events[i - 1],
                Event::Struck {
                    kind: EnemyKind::Skeleton,
                    ..
                }
            ));
        }
    }

    #[test]
    fn what_slew_the_player_is_named() {
        let g = open_room();
        // What slays one with a breath of health left, stood below `at`.
        let named = |c: &mut Combat| {
            c.fighter.health = 1.0;
            run(c, &g, &mut Vec2::new(5.5, 3.5), NORTH, false, 6.0);
            assert!(c.fighter.is_dead());
            c.fighter.slain_by.expect("something did").to_string()
        };
        let at = Vec2::new(5.5, 2.5);
        for (kind, elite, name) in [
            (EnemyKind::Ghoul, false, "Ghoul"),
            (EnemyKind::Ghoul, true, "Elite Ghoul"),
            (EnemyKind::Lord, false, "Lord of the Layer"),
        ] {
            let mut c = with_enemy(kind, at);
            c.enemies[0].elite = elite;
            assert_eq!(named(&mut c), name);
        }
        // An arrow is its archer's, though they fall while it flies.
        let mut c = with_enemy(EnemyKind::Skeleton, Vec2::new(1.5, 3.5));
        c.enemies[0] = c.enemies[0].clone().wielding(WeaponKind::Bow);
        c.enemies[0].elite = true;
        while c.shots.is_empty() {
            run(&mut c, &g, &mut Vec2::new(5.5, 3.5), NORTH, false, DT);
        }
        c.enemies.clear();
        assert_eq!(named(&mut c), "Elite Skeleton Archer");
        // What bursts is dead already.
        let mut c = with_enemy(EnemyKind::Bloat, at);
        c.enemies[0].health = 0.0;
        c.enemies[0].mind = Mind::Swelling { t: 0.0 };
        assert_eq!(named(&mut c), "Bloat");
        // A gob of fire is its thrower's, and the fire it leaves nobody's.
        let mut c = Combat::new();
        c.lobs.push(Lobbed {
            kind: EnemyKind::Imp,
            elite: true,
            from: at,
            to: Vec2::new(5.5, 3.5),
            flight: 0.1,
            t: 0.0,
            radius: 1.0,
            damage: 5.0,
            burn: 5.0,
            lasts: 3.0,
        });
        let mut stepped_in = c.clone();
        assert_eq!(named(&mut c), "Elite Imp");
        run(
            &mut stepped_in,
            &g,
            &mut Vec2::new(9.5, 3.5),
            NORTH,
            false,
            0.2,
        );
        assert_eq!(named(&mut stepped_in), "Burning ground");
    }

    #[test]
    fn a_blow_survived_is_not_what_slew_the_player() {
        let g = open_room();
        let mut player = Vec2::new(5.5, 3.5);
        let mut c = with_enemy(EnemyKind::Ghoul, Vec2::new(5.5, 2.5));
        c.fighter
            .take_rules(crate::training::rules_of("last-stand"));
        c.fighter.health = 0.5;
        while c.fighter.health < 1.0 {
            run(&mut c, &g, &mut player, NORTH, false, DT);
        }
        assert_eq!((c.fighter.health, c.fighter.slain_by), (1.0, None));
        // Up again, and then a fire has them.
        c.enemies.clear();
        c.blazes.push(Blaze {
            kind: EnemyKind::Imp,
            pos: player,
            radius: 1.0,
            lasts: 3.0,
            left: 3.0,
            burn: 500.0,
            beat: BLAZE_BEAT,
        });
        run(&mut c, &g, &mut player, NORTH, false, 1.0);
        assert!(c.fighter.is_dead());
        assert_eq!(c.fighter.slain_by, Some(Slayer::BurningGround));
        // Nor is it still, once they have woken from it.
        c.fighter.rise();
        assert_eq!(c.fighter.slain_by, None);
    }

    #[test]
    fn the_player_dies_once_and_the_fight_stops() {
        let g = open_room();
        let mut c = with_enemy(EnemyKind::Lord, Vec2::new(5.5, 2.5));
        c.fighter.health = 20.0;
        let mut player = Vec2::new(5.5, 3.5);
        let events = run(&mut c, &g, &mut player, NORTH, false, 6.0);
        assert!(c.fighter.is_dead());
        assert_eq!(c.fighter.health, 0.0);
        assert_eq!(count(&events, |e| matches!(e, Event::PlayerDied)), 1);
        assert_eq!(count(&events, |e| matches!(e, Event::PlayerHit { .. })), 1);
        // The dead cannot swing.
        let events = run(&mut c, &g, &mut player, NORTH, true, 1.0);
        assert!(events.is_empty());
        assert!(c.fighter.is_dead());
    }

    #[test]
    fn enemies_do_not_stack_and_the_player_is_not_inside_them() {
        let g = open_room();
        let mut c = Combat::new();
        for i in 0..5 {
            let mut e = Enemy::new(
                EnemyKind::Ghoul,
                false,
                1,
                Vec2::new(2.0 + i as f32 * 0.1, 1.5),
            );
            e.mind = Mind::Chasing;
            c.enemies.push(e);
        }
        let mut player = Vec2::new(9.5, 4.5);
        run(&mut c, &g, &mut player, NORTH, false, 5.0);
        for (i, a) in c.enemies.iter().enumerate() {
            for b in &c.enemies[i + 1..] {
                let gap = a.pos.distance(b.pos) - (a.stats.radius + b.stats.radius);
                assert!(gap > -0.08, "enemies overlap by {}", -gap);
            }
            let gap = a.pos.distance(player) - (a.stats.radius + player::RADIUS);
            assert!(gap > -0.05, "enemy inside the player by {}", -gap);
        }
        assert!(!collision::overlaps_wall(&g, player, player::RADIUS));
    }

    #[test]
    fn chests_face_the_room_with_their_backs_to_the_wall() {
        use std::f32::consts::FRAC_PI_2;
        // In the north-west corner the room lies south and east: east is the
        // longer run here.
        let g = AsciiGrid::new(&["#######", "#.....#", "#.....#", "#######"]);
        assert_eq!(chest_facing(&g, (1, 1)), FRAC_PI_2);
        // Against the south wall it faces north, against the east wall west.
        let g = AsciiGrid::new(&["#####", "#...#", "#...#", "#...#", "#...#", "#####"]);
        assert_eq!(chest_facing(&g, (2, 4)), 0.0);
        let g = AsciiGrid::new(&["######", "#....#", "#....#", "#....#", "######"]);
        assert_eq!(chest_facing(&g, (4, 2)), 3.0 * FRAC_PI_2);
        // Walled in on every side, it still faces somewhere.
        let g = AsciiGrid::new(&["###", "#.#", "###"]);
        assert_eq!(chest_facing(&g, (1, 1)), 0.0);

        // On real floors no chest faces a wall.
        for seed in 1..=12 {
            let floor = dungeon::generate(seed, &dungeon::GenParams::default());
            let mut c = Combat::new();
            c.populate(&floor, seed);
            for chest in &c.chests {
                let ahead = chest.pos + Vec2::new(chest.yaw.sin(), -chest.yaw.cos());
                let (x, y) = tile_of(ahead);
                assert!(
                    !floor.blocks(x, y),
                    "seed {seed}: the chest at {:?} faces a wall",
                    chest.tile
                );
            }
        }
    }

    #[test]
    fn nobody_shoves_the_player_through_the_corner_of_a_room() {
        // Past the rock at that corner's back lies somewhere else.
        let g = AsciiGrid::new(&["#####", "#...#", "#####", "#.###", "#####"]);
        let mut c = with_enemy(EnemyKind::CaveTroll, Vec2::new(1.5, 3.5));
        let mut player = Vec2::new(1.72, 3.28);
        run(&mut c, &g, &mut player, NORTH, false, DT);
        assert_eq!(tile_of(player), (1, 3), "{player}");
    }

    #[test]
    fn nobody_is_shut_in_the_corner_behind_a_chest() {
        let g = open_room();
        let mut c = Combat::new();
        c.chests.push(Chest::new((1, 1), 0));
        let chest = c.chests[0].pos;
        let clear = |p: Vec2| p.distance(chest) > CHEST_RADIUS + player::RADIUS - 0.01;
        let mut walk = |player: &mut Vec2, step: Vec2| {
            *player = collision::move_circle(&g, *player, step, player::RADIUS);
            run(&mut c, &g, player, NORTH, false, DT);
        };
        // At a dodge's pace, along the wall, they stop at the chest.
        let mut player = Vec2::new(3.5, 1.28);
        for _ in 0..60 {
            walk(&mut player, Vec2::NEG_X * DODGE_DISTANCE / DODGE_TIME * DT);
            assert!(clear(player), "{player}");
        }
        // And whoever a crowd did press in there walks out again.
        for way in [Vec2::X, Vec2::Y] {
            let mut player = Vec2::new(1.28, 1.28);
            for _ in 0..60 {
                walk(&mut player, way * player::WALK_SPEED * DT);
            }
            assert!(clear(player), "{player}");
        }
    }

    #[test]
    fn chests_are_solid() {
        let g = open_room();
        let mut c = Combat::new();
        c.chests.push(Chest::new((5, 3), 0));
        let mut player = Vec2::new(5.6, 3.5);
        run(&mut c, &g, &mut player, NORTH, false, 0.1);
        assert!(player.distance(Vec2::new(5.5, 3.5)) >= CHEST_RADIUS + player::RADIUS - 1e-3);

        // Open, it is just as solid.
        assert!(c.chests[0].open());
        let mut player = Vec2::new(5.4, 3.5);
        run(&mut c, &g, &mut player, NORTH, false, 0.1);
        assert!(player.distance(Vec2::new(5.5, 3.5)) >= CHEST_RADIUS + player::RADIUS - 1e-3);
    }

    fn altar(pos: Vec2, spent: bool) -> crate::altars::Altar {
        crate::altars::Altar {
            pos,
            yaw: 0.0,
            seed: 1,
            spent,
        }
    }

    #[test]
    fn altars_are_solid_spent_or_not() {
        let g = open_room();
        for spent in [false, true] {
            let mut c = Combat::new();
            c.altars.push(altar(Vec2::new(5.5, 3.2), spent));
            assert_eq!(c.blocked(), [(5, 3)], "enemies walk round it");
            let mut player = Vec2::new(5.6, 3.4);
            run(&mut c, &g, &mut player, NORTH, false, 0.1);
            let clear = ALTAR_RADIUS + player::RADIUS - 1e-3;
            assert!(player.distance(c.altars[0].pos) >= clear, "{player}");
        }
    }

    #[test]
    fn a_chest_opens_once_and_its_lid_swings_back() {
        let g = open_room();
        let mut c = Combat::new();
        c.chests.push(Chest::new((5, 3), 7));
        assert_eq!(c.chests[0].pos, Vec2::new(5.5, 3.5));
        assert!(!c.chests[0].is_open());
        assert_eq!(c.chests[0].open_amount(), 0.0);
        assert!(c.chests[0].open());
        assert!(!c.chests[0].open(), "opened twice");
        let mut player = Vec2::new(2.5, 2.5);
        run(&mut c, &g, &mut player, NORTH, false, CHEST_OPEN_TIME / 2.0);
        let half = c.chests[0].open_amount();
        assert!(half > 0.3 && half < 0.7, "{half}");
        run(&mut c, &g, &mut player, NORTH, false, CHEST_OPEN_TIME);
        assert_eq!(c.chests[0].open_amount(), 1.0);
        assert!(c.chests[0].is_open());
    }

    #[test]
    fn swing_progress_runs_from_start_to_rest() {
        let mut f = Fighter::default();
        assert_eq!(f.swing_progress(), None);
        f.swing = Swing::WindingUp { t: 0.0 };
        assert_eq!(f.swing_progress(), Some(0.0));
        f.swing = Swing::Recovering { t: SWORD.recover };
        assert_eq!(f.swing_progress(), Some(1.0));
        f.swing = Swing::Recovering { t: 0.0 };
        let mid = f.swing_progress().unwrap();
        assert!(mid > 0.0 && mid < 1.0);
    }

    #[test]
    fn no_fire_comes_along_to_the_next_floor() {
        let mut c = Combat::new();
        c.lobs.push(Lobbed {
            kind: EnemyKind::Imp,
            elite: false,
            from: Vec2::ZERO,
            to: Vec2::ONE,
            flight: 1.0,
            t: 0.0,
            radius: 1.0,
            damage: 5.0,
            burn: 1.0,
            lasts: 3.0,
        });
        c.blazes.push(Blaze {
            kind: EnemyKind::Imp,
            pos: Vec2::ONE,
            radius: 1.0,
            lasts: 3.0,
            left: 3.0,
            burn: 1.0,
            beat: BLAZE_BEAT,
        });
        c.populate(&crate::run::Run::new(11).generate_floor(), 11);
        assert!(c.lobs.is_empty() && c.blazes.is_empty());
    }

    #[test]
    fn floors_are_populated_from_their_placements() {
        for (depth, boss_kind) in [
            (1, None),
            (2, Some(EnemyKind::Brute)),
            (5, Some(EnemyKind::Lord)),
            (7, Some(EnemyKind::TombGuardian)),
            (10, Some(EnemyKind::BoneAbbot)),
            (14, Some(EnemyKind::Broodmother)),
            (15, Some(EnemyKind::CaveTroll)),
            (17, Some(EnemyKind::SlagGolem)),
            (20, Some(EnemyKind::CinderDrake)),
        ] {
            let floor = dungeon::generate(
                11,
                &dungeon::GenParams {
                    depth,
                    ..Default::default()
                },
            );
            let mut c = Combat::new();
            c.fighter.health = 37.0;
            c.populate(&floor, 11);
            let hostile = floor.spawns.iter().filter(|s| s.kind.is_hostile()).count();
            let chests = floor.spawns_of(SpawnKind::Chest).count();
            // Every spawn's own enemy first, in the floor's order; after
            // them only the rest of the packs.
            for (e, s) in c
                .enemies
                .iter()
                .zip(floor.spawns.iter().filter(|s| s.kind.is_hostile()))
            {
                // But for one that stands where a chest would instead.
                if !e.disguised() {
                    assert_eq!(e.pos, Vec2::new(s.x as f32 + 0.5, s.y as f32 + 0.5));
                }
            }
            assert!(c.enemies.len() >= hostile);
            assert!(
                c.enemies[hostile..]
                    .iter()
                    .all(|e| e.kind.def().pack.is_some())
            );
            assert_eq!(c.chests.len(), chests);
            assert!(hostile > 0 && chests > 0);
            assert_eq!(c.fighter.health, 37.0, "the player's state carries over");
            for e in &c.enemies {
                assert_eq!(e.mind, Mind::Idle);
                assert_eq!(e.health, e.stats.max_health);
                assert!(!collision::overlaps_wall(&floor, e.pos, e.stats.radius));
            }
            let bosses: Vec<_> = c.enemies.iter().filter(|e| e.kind.is_boss_tier()).collect();
            match boss_kind {
                None => assert!(bosses.is_empty()),
                Some(kind) => {
                    assert_eq!(bosses.len(), 1);
                    assert_eq!(bosses[0].kind, kind);
                }
            }
            assert_eq!(c.boss_alive(), boss_kind.is_some_and(EnemyKind::is_boss));
            // Every enemy and chest has its own loot seed, all shut to begin.
            let mut seeds: Vec<u64> = c.enemies.iter().map(|e| e.loot_seed).collect();
            seeds.extend(c.chests.iter().map(|ch| ch.loot_seed));
            seeds.sort_unstable();
            seeds.dedup();
            assert_eq!(seeds.len(), c.enemies.len() + chests);
            assert!(c.chests.iter().all(|ch| !ch.is_open()));

            // The same run gives the same enemies; another run differs.
            let mut again = Combat::new();
            again.fighter.health = 37.0;
            again.populate(&floor, 11);
            assert_eq!(c, again);
            let mut other = Combat::new();
            other.populate(&floor, 12);
            assert_ne!(c.enemies, other.enemies);

            // Populating again replaces rather than adds.
            c.populate(&floor, 11);
            assert_eq!(c.enemies.len(), again.enemies.len());
        }
    }

    #[test]
    fn a_sub_boss_starts_with_nothing_else_near_it() {
        const CLEARANCE: i32 = dungeon::SUB_BOSS_CLEARANCE as i32;
        let (mut others, mut packed) = (0, 0);
        for depth in [2, 4, 7, 9, 12, 14, 17, 19] {
            for seed in 0..60 {
                let params = dungeon::GenParams {
                    depth,
                    ..Default::default()
                };
                let floor = dungeon::generate(seed, &params);
                let mut c = Combat::new();
                c.populate(&floor, seed);
                let ctx = format!("seed {seed} depth {depth}");
                let (bosses, rest): (Vec<&Enemy>, Vec<&Enemy>) =
                    c.enemies.iter().partition(|e| e.kind.is_boss_tier());
                assert_eq!(bosses.len(), 1, "{ctx}");
                let (bx, by) = tile_of(bosses[0].pos);
                let room = floor.sub_boss_room.expect("a sub-boss's room");
                assert!(floor.rooms[room].contains(bx as u32, by as u32), "{ctx}");
                for e in &rest {
                    let (x, y) = tile_of(e.pos);
                    assert!(
                        !floor.rooms[room].contains(x as u32, y as u32),
                        "{ctx}: a {:?} in its room",
                        e.kind
                    );
                    assert!(
                        (x - bx).pow(2) + (y - by).pow(2) >= CLEARANCE.pow(2),
                        "{ctx}: a {:?} close by",
                        e.kind
                    );
                    packed += usize::from(e.kind.def().pack.is_some());
                }
                others += rest.len();
            }
        }
        // The floors are not empty, and packs were among what kept away.
        assert!(others > 5000 && packed > 500, "{others} {packed}");
    }

    #[test]
    fn a_whole_floor_of_enemies_runs_without_trouble() {
        let floor = dungeon::generate(
            3,
            &dungeon::GenParams {
                depth: 4,
                ..Default::default()
            },
        );
        let mut c = Combat::new();
        c.populate(&floor, 3);
        // Wake everything and let it all hunt a player standing at the entrance.
        for e in &mut c.enemies {
            e.mind = Mind::Chasing;
        }
        let mut player = Vec2::new(floor.entrance.0 as f32 + 0.5, floor.entrance.1 as f32 + 0.5);
        c.fighter.health = 1.0e9;
        c.fighter.max_health = 1.0e9;
        let mut events = Vec::new();
        for _ in 0..(40.0 / DT) as u32 {
            c.tick(
                &floor,
                &mut player,
                NORTH,
                Controls::tap(true),
                DT,
                &mut events,
            );
            assert!(player.is_finite());
            for e in &c.enemies {
                assert!(e.pos.is_finite());
                assert!(!collision::overlaps_wall(&floor, e.pos, e.stats.radius));
            }
        }
        // They got there and fought.
        assert!(count(&events, |e| matches!(e, Event::PlayerHit { .. })) > 0);
        assert!(count(&events, |e| matches!(e, Event::EnemyDied { .. })) > 0);
    }

    #[test]
    fn none_of_a_pack_starts_where_a_lever_is_pulled() {
        let mut floor = Floor::from_ascii(&[
            "##########",
            "#@.......#",
            "########.#",
            "#....#...#",
            "#....+...#",
            "#....#####",
            "##########",
        ]);
        floor.rooms = vec![dungeon::Room {
            x: 1,
            y: 3,
            w: 4,
            h: 3,
            secret: false,
        }];
        floor.spawns = vec![dungeon::Spawn {
            x: 2,
            y: 4,
            kind: SpawnKind::Enemy,
        }];
        floor.gates = vec![dungeon::Gate {
            door: (0, 0),
            lever: dungeon::Lever {
                at: (2, 3),
                face: (0, -1),
            },
            vault: None,
        }];
        let mut packs = 0;
        for seed in 0..200 {
            let mut c = Combat::new();
            c.populate(&floor, seed);
            let Some(pack) = c.enemies[0].kind.def().pack else {
                continue;
            };
            packs += 1;
            assert!((pack.least..=pack.most).contains(&c.enemies.len()));
            for e in &c.enemies {
                assert_ne!(e.pos, tile_centre((2, 3)), "seed {seed}: {:?}", e.kind);
            }
        }
        assert!(packs > 20, "{packs}");
    }

    #[test]
    fn a_pack_starts_together_on_free_tiles_with_at_most_one_elite() {
        let (mut packs, mut elites, mut fours) = (0, 0, 0);
        // How many of them were spiders' nests, and how many rats' packs.
        let mut kinds = [0u32; 2];
        for seed in 0..60 {
            for depth in [1, 2, 5, 9] {
                let params = dungeon::GenParams {
                    depth,
                    ..Default::default()
                };
                let floor = dungeon::generate(seed, &params);
                let mut c = Combat::new();
                c.populate(&floor, seed);
                let mut again = Combat::new();
                again.populate(&floor, seed);
                assert_eq!(c.enemies, again.enemies, "seed {seed}: not the same twice");

                let ctx = format!("seed {seed} depth {depth}");
                let tile = |e: &Enemy| (e.pos.x as u32, e.pos.y as u32);
                let mut tiles: Vec<_> = c.enemies.iter().map(tile).collect();
                tiles.sort_unstable();
                tiles.dedup();
                assert_eq!(tiles.len(), c.enemies.len(), "{ctx}: two on a tile");
                let mut seeds: Vec<_> = c.enemies.iter().map(|e| e.loot_seed).collect();
                seeds.sort_unstable();
                seeds.dedup();
                assert_eq!(seeds.len(), c.enemies.len(), "{ctx}: loot seeds shared");

                let hostile = floor.spawns.iter().filter(|s| s.kind.is_hostile()).count();
                let (first, rest) = c.enemies.split_at(hostile);
                // The rest come in the order of the packs' firsts.
                let mut rest = rest.iter().peekable();
                // How many packs of `kind` start in the room at a tile, and
                // how many of the kind are in it.
                let per_room = |kind: EnemyKind, x, y| {
                    let room = floor.room_index_at(x, y);
                    let here = |e: &&Enemy| {
                        let (x, y) = tile(e);
                        e.kind == kind && floor.room_index_at(x, y) == room
                    };
                    (
                        first.iter().filter(here).count(),
                        c.enemies.iter().filter(here).count(),
                    )
                };
                for one in first {
                    let Some(pack) = one.kind.def().pack else {
                        continue;
                    };
                    let (x, y) = tile(one);
                    let (packs_here, all_here) = per_room(one.kind, x, y);
                    assert!(
                        (pack.least * packs_here..=pack.most * packs_here).contains(&all_here),
                        "{ctx}: {all_here} of {:?} in {packs_here} packs",
                        one.kind
                    );
                    packs += 1;
                    elites += u32::from(one.elite);
                    fours += u32::from(all_here > pack.least * packs_here);
                    kinds[usize::from(one.kind == EnemyKind::Rat)] += 1;
                }
                for e in rest.by_ref() {
                    let (x, y) = tile(e);
                    let packed = e.kind.def().pack.is_some();
                    assert!(packed && !e.elite && e.weapon.is_none(), "{ctx}");
                    assert_eq!(e.health, e.stats.max_health);
                    assert_eq!(e.mind, Mind::Idle);
                    // In a room some pack's first stands in, on bare floor
                    // that is nobody else's, out of every way in or out.
                    let room = floor.room_at(x, y).expect("in a room");
                    assert!(!room.secret, "{ctx}");
                    assert!(!room.contains(floor.entrance.0, floor.entrance.1), "{ctx}");
                    assert!(per_room(e.kind, x, y).0 > 0, "{ctx}: strays from its pack");
                    assert_eq!(floor.tile(x as i32, y as i32), dungeon::Tile::Floor);
                    assert!(floor.spawn_at(x, y).is_none(), "{ctx}");
                    let far = x.abs_diff(floor.entrance.0) + y.abs_diff(floor.entrance.1);
                    assert!(far > 1, "{ctx}: beside the entrance");
                    assert!(!collision::overlaps_wall(&floor, e.pos, e.stats.radius));
                }
            }
        }
        assert!(
            packs > 100 && elites > 0 && fours > 0,
            "{packs} {elites} {fours}"
        );
        // Nests of spiders among them, as well as packs of rats.
        assert!(kinds[0] > 10 && kinds[1] > 10, "{kinds:?}");
    }

    #[test]
    fn one_of_a_pack_gives_back_its_share_of_reaver_and_siphoning() {
        let gained = |kind: EnemyKind, elite| {
            let mut c = Combat::new();
            c.fighter.gear.reaver = 10.0;
            c.fighter.gear.siphon = 7.0;
            c.fighter.stamina = 1.0;
            c.fighter.mana = 1.0;
            c.fighter
                .reap(kind.kill_share(elite), false, &mut Vec::new());
            (c.fighter.stamina - 1.0, c.fighter.mana - 1.0)
        };
        let near = |a: (f32, f32), b: (f32, f32)| {
            assert!((a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3);
        };
        near(gained(EnemyKind::Skeleton, false), (10.0, 7.0));
        near(gained(EnemyKind::Rat, true), (10.0, 7.0));
        near(gained(EnemyKind::Rat, false), (20.0 / 7.0, 2.0));
    }

    #[test]
    fn what_a_secret_room_seals_in_is_always_an_elite() {
        let mut sealed = 0;
        for seed in 0..40 {
            let floor = dungeon::generate(seed, &dungeon::GenParams::default());
            let mut c = Combat::new();
            c.populate(&floor, seed);
            for spawn in floor.spawns_of(SpawnKind::Elite) {
                let at = Vec2::new(spawn.x as f32 + 0.5, spawn.y as f32 + 0.5);
                let e = c.enemies.iter().find(|e| e.pos == at).expect("an enemy");
                assert!(e.elite, "seed {seed}");
                assert!(!e.kind.is_boss_tier(), "seed {seed}");
                // A match by itself, never one of a pack.
                assert!(e.kind.def().pack.is_none(), "seed {seed}");
                assert_eq!(e.mind, Mind::Idle);
                sealed += 1;
            }
            // Out on the first floor elites stay rare.
            let open = floor.spawns_of(SpawnKind::Enemy).count();
            let elites = c.enemies.iter().filter(|e| e.elite).count();
            let sealed_here = floor.spawns_of(SpawnKind::Elite).count();
            assert!(elites - sealed_here <= open / 3, "seed {seed}");
        }
        assert!(sealed >= 10, "only {sealed} sealed in");
    }

    #[test]
    fn bad_input_is_ignored() {
        let g = open_room();
        let mut c = with_enemy(EnemyKind::Skeleton, Vec2::new(5.5, 2.5));
        let before = c.clone();
        let mut events = Vec::new();
        let mut player = Vec2::new(5.5, 3.5);
        c.tick(
            &g,
            &mut player,
            NORTH,
            Controls::tap(true),
            0.0,
            &mut events,
        );
        c.tick(
            &g,
            &mut player,
            NORTH,
            Controls::tap(true),
            f32::NAN,
            &mut events,
        );
        let mut nowhere = Vec2::new(f32::NAN, 1.0);
        c.tick(
            &g,
            &mut nowhere,
            NORTH,
            Controls::tap(true),
            DT,
            &mut events,
        );
        assert_eq!(c, before);
        assert!(events.is_empty());
        // A zero facing still swings, straight north.
        c.tick(
            &g,
            &mut player,
            Vec2::ZERO,
            Controls::tap(true),
            DT,
            &mut events,
        );
        assert!(events.contains(&Event::SwingStarted));
    }

    // ----- poise, stagger and the enemies' blows -----------------------------

    /// A blow driving north with `impact` and no damage.
    fn blow(impact: f32) -> Blow {
        Blow {
            damage: 0.0,
            dir: NORTH,
            knockback: 0.3,
            impact,
        }
    }

    /// An enemy of `kind` that stands still: it is only a target.
    fn target(kind: EnemyKind, elite: bool, pos: Vec2) -> Combat {
        let mut c = Combat::new();
        let mut e = Enemy::new(kind, elite, 1, pos);
        e.mind = Mind::Recovering { t: -1000.0 };
        e.health = 1000.0;
        c.enemies.push(e);
        c
    }

    fn hit(c: &mut Combat, grid: &AsciiGrid, b: Blow) -> Vec<Event> {
        let mut events = Vec::new();
        strike(grid, &mut c.enemies[0], b, &mut events);
        events
    }

    const FAR: Vec2 = Vec2::new(10.5, 5.5);

    #[test]
    fn every_kind_has_poise_and_elites_have_more() {
        let expected = [
            (EnemyKind::Skeleton, 20.0, 55.0),
            (EnemyKind::Ghoul, 12.0, 45.0),
            (EnemyKind::Bloat, 30.0, 60.0),
            (EnemyKind::Brute, 90.0, 75.0),
            (EnemyKind::Lord, 140.0, 80.0),
        ];
        for (kind, poise, arc) in expected {
            let base = kind.base();
            assert_eq!(base.poise, poise, "{kind:?}");
            assert!((base.half_arc.to_degrees() - arc).abs() < 1e-3, "{kind:?}");
            assert_eq!(enemy_stats(kind, true, 1).poise, poise * 1.8);
            // Depth makes it hit harder, not stand firmer.
            assert_eq!(enemy_stats(kind, false, 9).poise, poise);
            assert_eq!(enemy_stats(kind, true, 9).poise, poise * 1.8);
            let e = Enemy::new(kind, false, 3, Vec2::ZERO);
            assert_eq!(e.poise, poise);
            assert_eq!((e.knock, e.knock_left), (Vec2::ZERO, 0.0));
        }
    }

    #[test]
    fn a_hit_that_leaves_poise_does_not_stop_a_blow() {
        let g = open_room();
        let mut c = with_enemy(EnemyKind::Skeleton, Vec2::new(5.5, 2.6));
        c.enemies[0].health = 1000.0;
        c.enemies[0].mind = Mind::WindingUp { t: 0.0 };
        let mut player = Vec2::new(5.5, 3.4);
        run(&mut c, &g, &mut player, NORTH, false, 0.1);
        // A sword's worth of impact against a skeleton's 20.
        let events = hit(&mut c, &g, blow(10.0));
        assert_eq!(c.enemies[0].poise, 10.0);
        assert!(matches!(c.enemies[0].mind, Mind::WindingUp { .. }));
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, Event::EnemyStaggered { .. }))
        );
        assert_eq!(c.enemies[0].hurt, HURT_TIME, "it still flinches");
        let events = run(&mut c, &g, &mut player, NORTH, false, 0.4);
        assert_eq!(count(&events, |e| matches!(e, Event::PlayerHit { .. })), 1);
        assert!(matches!(c.enemies[0].mind, Mind::Recovering { .. }));

        // A chasing one keeps coming.
        let mut c = with_enemy(EnemyKind::Skeleton, Vec2::new(2.5, 2.5));
        c.enemies[0].mind = Mind::Chasing;
        hit(&mut c, &g, blow(5.0));
        assert_eq!(c.enemies[0].mind, Mind::Chasing);
    }

    #[test]
    fn breaking_poise_staggers_for_as_long_as_the_tier_says() {
        let g = open_room();
        for (kind, elite, length) in [
            (EnemyKind::Skeleton, false, 0.5),
            (EnemyKind::Ghoul, false, 0.5),
            (EnemyKind::Skeleton, true, 0.4),
            (EnemyKind::Ghoul, true, 0.4),
            (EnemyKind::Brute, false, 0.8),
            (EnemyKind::Lord, false, 0.8),
        ] {
            let at = Vec2::new(5.5, 3.0);
            let mut c = target(kind, elite, at);
            c.enemies[0].mind = Mind::WindingUp { t: 0.1 };
            let poise = c.enemies[0].stats.poise;
            // Short of breaking it, then over the edge.
            hit(&mut c, &g, blow(poise - 1.0));
            assert!(matches!(c.enemies[0].mind, Mind::WindingUp { .. }));
            let events = hit(&mut c, &g, blow(1.0));
            assert_eq!(
                c.enemies[0].mind,
                Mind::Staggered { t: 0.0, length },
                "{kind:?} elite {elite}"
            );
            assert_eq!(c.enemies[0].poise, 0.0);
            // Announced where it stands, just before the blow that did it.
            assert!(matches!(
                events[..],
                [
                    Event::EnemyStaggered { kind: k, pos },
                    Event::Struck { .. }
                ] if k == kind && pos == at
            ));

            let mut player = FAR;
            let events = run(&mut c, &g, &mut player, NORTH, false, length - 0.05);
            assert!(c.enemies[0].is_staggered(), "{kind:?} recovered early");
            assert!(!events.iter().any(|e| matches!(e, Event::EnemyBlow { .. })));
            run(&mut c, &g, &mut player, NORTH, false, 0.1);
            assert_eq!(c.enemies[0].mind, Mind::Chasing, "{kind:?}");
            assert_eq!(c.enemies[0].poise, poise, "{kind:?} poise not restored");
        }
    }

    #[test]
    fn cruel_keeps_all_but_the_great_reeling_for_its_share_longer() {
        let g = open_room();
        for (kind, elite, times) in [
            (EnemyKind::Skeleton, false, 1.5),
            (EnemyKind::Skeleton, true, 1.5),
            (EnemyKind::Brute, false, 1.0),
            (EnemyKind::Lord, false, 1.0),
        ] {
            let mut c = target(kind, elite, Vec2::new(5.5, 3.0));
            c.fighter.gear.cruel = 0.5;
            hit(&mut c, &g, blow(1000.0));
            let length = c.enemies[0].stagger_time() * times;
            let mut player = FAR;
            run(&mut c, &g, &mut player, NORTH, false, length - 0.05);
            assert!(c.enemies[0].is_staggered(), "{kind:?} recovered early");
            run(&mut c, &g, &mut player, NORTH, false, 0.1);
            assert!(!c.enemies[0].is_staggered(), "{kind:?} reels on");
        }
    }

    #[test]
    fn a_staggered_enemy_takes_harder_blows_and_is_not_staggered_again() {
        let g = open_room();
        let mut c = target(EnemyKind::Skeleton, false, Vec2::new(5.5, 3.0));
        let hard = |damage| Blow {
            damage,
            ..blow(25.0)
        };
        // The blow that breaks it lands at its plain weight...
        hit(&mut c, &g, hard(10.0));
        assert_eq!(c.enemies[0].health, 990.0);
        assert!(c.enemies[0].is_staggered());
        // ...and the ones after it harder.
        let mut player = FAR;
        run(&mut c, &g, &mut player, NORTH, false, 0.2);
        let events = hit(&mut c, &g, hard(10.0));
        assert!((c.enemies[0].health - (990.0 - 13.0)).abs() < 1e-3);
        // It reels on as it was: a stagger does not start over.
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, Event::EnemyStaggered { .. }))
        );
        assert!(matches!(c.enemies[0].mind, Mind::Staggered { t, .. } if t > 0.15));
        // Once it has found its feet, blows are plain again.
        run(&mut c, &g, &mut player, NORTH, false, 0.4);
        assert!(!c.enemies[0].is_staggered());
        let before = c.enemies[0].health;
        hit(
            &mut c,
            &g,
            Blow {
                damage: 10.0,
                ..blow(0.0)
            },
        );
        assert_eq!(c.enemies[0].health, before - 10.0);
    }

    #[test]
    fn poise_comes_back_after_a_quiet_spell() {
        let g = open_room();
        let mut c = target(EnemyKind::Brute, false, Vec2::new(5.5, 3.0));
        let mut player = FAR;
        hit(&mut c, &g, blow(50.0));
        assert_eq!(c.enemies[0].poise, 40.0);
        // Nothing comes back during the delay.
        run(&mut c, &g, &mut player, NORTH, false, POISE_DELAY - 0.1);
        assert_eq!(c.enemies[0].poise, 40.0);
        // Then 40% of 90 a second.
        run(&mut c, &g, &mut player, NORTH, false, 0.6);
        let p = c.enemies[0].poise;
        assert!((p - (40.0 + 36.0 * 0.5)).abs() < 1.0, "{p}");
        // A fresh hit resets the delay.
        hit(&mut c, &g, blow(1.0));
        let p = c.enemies[0].poise;
        run(&mut c, &g, &mut player, NORTH, false, 1.0);
        assert_eq!(c.enemies[0].poise, p);
        // And it never passes full.
        run(&mut c, &g, &mut player, NORTH, false, 5.0);
        assert_eq!(c.enemies[0].poise, 90.0);
    }

    #[test]
    fn knockback_is_cut_while_poise_holds_and_never_moves_a_boss() {
        let g = open_room();
        let at = Vec2::new(5.5, 3.5);
        let pushed = |kind: EnemyKind, impact: f32| {
            let mut c = target(kind, false, at);
            hit(&mut c, &g, blow(impact));
            let mut player = FAR;
            run(&mut c, &g, &mut player, NORTH, false, 0.4);
            at.y - c.enemies[0].pos.y
        };
        let steady = pushed(EnemyKind::Skeleton, 5.0);
        assert!((steady - 0.3 * STEADY_KNOCKBACK).abs() < 1e-3, "{steady}");
        let broken = pushed(EnemyKind::Skeleton, 20.0);
        assert!((broken - 0.3).abs() < 1e-3, "{broken}");
        for kind in [EnemyKind::Brute, EnemyKind::Lord] {
            assert_eq!(pushed(kind, 5.0), 0.0);
            assert_eq!(pushed(kind, 500.0), 0.0, "{kind:?} broken but moved");
        }
        // The killing blow throws the body back in full.
        let mut c = target(EnemyKind::Ghoul, false, at);
        c.enemies[0].health = 1.0;
        hit(
            &mut c,
            &g,
            Blow {
                damage: 5.0,
                ..blow(0.0)
            },
        );
        let mut player = FAR;
        run(&mut c, &g, &mut player, NORTH, false, 0.3);
        assert!((at.y - c.enemies[0].pos.y - 0.3).abs() < 1e-3);
    }

    #[test]
    fn knockback_carries_an_enemy_over_time_and_stops_at_walls() {
        let g = open_room();
        let at = Vec2::new(5.5, 3.5);
        let mut c = target(EnemyKind::Skeleton, false, at);
        let mut player = FAR;
        hit(&mut c, &g, blow(100.0));
        // Not moved by the blow itself...
        assert_eq!(c.enemies[0].pos, at);
        // ...but carried back over the next ticks, fastest at first.
        run(&mut c, &g, &mut player, NORTH, false, DT);
        let first = at.y - c.enemies[0].pos.y;
        run(&mut c, &g, &mut player, NORTH, false, DT);
        let second = at.y - c.enemies[0].pos.y - first;
        assert!(
            first > 0.0 && second > 0.0 && second < first,
            "{first} {second}"
        );
        assert!(first + second < 0.3 * 0.6);
        run(
            &mut c,
            &g,
            &mut player,
            NORTH,
            false,
            KNOCK_TIME - 2.0 * DT + 0.02,
        );
        assert!((at.y - c.enemies[0].pos.y - 0.3).abs() < 1e-3);
        assert_eq!(c.enemies[0].knock_left, 0.0);

        // Driven at a wall, it stops against it (run checks it is never inside).
        let mut c = target(EnemyKind::Skeleton, false, Vec2::new(5.5, 1.6));
        hit(
            &mut c,
            &g,
            Blow {
                knockback: 2.0,
                ..blow(100.0)
            },
        );
        run(&mut c, &g, &mut player, NORTH, false, 0.3);
        let y = c.enemies[0].pos.y;
        assert!(
            y < 1.6 && y >= 1.0 + c.enemies[0].stats.radius - 0.01,
            "{y}"
        );

        // Driven into another enemy, it stops at its body.
        let mut c = target(EnemyKind::Skeleton, false, Vec2::new(5.5, 3.5));
        let mut other = Enemy::new(EnemyKind::Skeleton, false, 1, Vec2::new(5.5, 2.6));
        other.mind = Mind::Recovering { t: -1000.0 };
        c.enemies.push(other);
        hit(
            &mut c,
            &g,
            Blow {
                knockback: 1.0,
                ..blow(100.0)
            },
        );
        run(&mut c, &g, &mut player, NORTH, false, 0.3);
        let (a, b) = (&c.enemies[0], &c.enemies[1]);
        let gap = a.pos.distance(b.pos) - (a.stats.radius + b.stats.radius);
        assert!(gap > -0.05, "driven into the other by {}", -gap);
        assert!(b.pos.y > 2.0, "the other was shoved aside: {}", b.pos);

        // While it is carried back it does not walk forward.
        let mut c = with_enemy(EnemyKind::Ghoul, Vec2::new(5.5, 2.5));
        c.enemies[0].mind = Mind::Chasing;
        c.enemies[0].health = 1000.0;
        // Pushed away from a player to the south.
        hit(
            &mut c,
            &g,
            Blow {
                knockback: 0.4,
                ..blow(100.0)
            },
        );
        let mut player = Vec2::new(5.5, 4.5);
        run(&mut c, &g, &mut player, NORTH, false, KNOCK_TIME);
        assert!((c.enemies[0].pos.y - (2.5 - 0.4)).abs() < 1e-3);
    }

    #[test]
    fn a_parry_staggers_the_ordinary_and_drains_the_great() {
        let mut events = Vec::new();
        for elite in [false, true] {
            let mut e = Enemy::new(EnemyKind::Skeleton, elite, 1, Vec2::new(2.0, 2.0));
            e.mind = Mind::Recovering { t: 0.0 };
            e.parried(&mut events);
            assert_eq!(
                e.mind,
                Mind::Staggered {
                    t: 0.0,
                    length: 0.9
                }
            );
            assert_eq!(e.poise, 0.0);
        }
        assert_eq!(
            count(&events, |e| matches!(
                e,
                Event::EnemyStaggered {
                    kind: EnemyKind::Skeleton,
                    ..
                }
            )),
            2
        );
        for (kind, poise) in [(EnemyKind::Brute, 90.0), (EnemyKind::Lord, 140.0)] {
            let mut events = Vec::new();
            let mut e = Enemy::new(kind, false, 1, Vec2::new(2.0, 2.0));
            e.mind = Mind::Recovering { t: 0.0 };
            e.parried(&mut events);
            assert_eq!(e.poise, poise - 60.0);
            assert!(matches!(e.mind, Mind::Recovering { .. }));
            assert!(events.is_empty());
            // Parried again, it breaks: the brute's 30 and the lord's 80
            // are both gone after a third.
            e.parried(&mut events);
            if !e.is_staggered() {
                e.parried(&mut events);
            }
            assert_eq!(
                e.mind,
                Mind::Staggered {
                    t: 0.0,
                    length: 0.8
                }
            );
            assert_eq!(
                count(&events, |e| matches!(e, Event::EnemyStaggered { .. })),
                1
            );
        }
    }

    #[test]
    fn its_facing_locks_part_way_through_the_windup() {
        let g = open_room();
        let mut c = with_enemy(EnemyKind::Brute, Vec2::new(5.5, 2.5));
        c.enemies[0].mind = Mind::Chasing;
        let mut player = Vec2::new(5.5, 3.8);
        let windup = EnemyKind::Brute.base().windup;
        run(&mut c, &g, &mut player, NORTH, false, DT);
        assert!(c.enemies[0].windup_progress().is_some());
        let south = c.enemies[0].yaw;
        // Early on it follows the player round.
        run(&mut c, &g, &mut player, NORTH, false, windup * 0.3);
        player = Vec2::new(6.5, 3.4);
        run(&mut c, &g, &mut player, NORTH, false, DT);
        let followed = c.enemies[0].yaw;
        assert!((followed - south).abs() > 0.3, "{south} {followed}");
        assert!(!c.enemies[0].committed());
        // Past the lock it does not.
        let p = c.enemies[0].windup_progress().unwrap();
        run(
            &mut c,
            &g,
            &mut player,
            NORTH,
            false,
            windup * (TRACKING - p) + DT,
        );
        assert!(c.enemies[0].committed());
        let locked = c.enemies[0].yaw;
        player = Vec2::new(4.5, 3.4);
        run(&mut c, &g, &mut player, NORTH, false, windup * 0.2);
        assert_eq!(c.enemies[0].yaw, locked);
        assert!(c.enemies[0].windup_progress().is_some());
    }

    #[test]
    fn a_committed_blow_misses_a_player_outside_its_arc() {
        let g = open_room();
        let at = Vec2::new(5.5, 2.5);
        // Committed and facing due south, its blow about to fall.
        let swing_at = |player: Vec2| {
            let mut c = with_enemy(EnemyKind::Skeleton, at);
            let windup = c.enemies[0].stats.windup;
            c.enemies[0].mind = Mind::WindingUp { t: windup - 0.05 };
            c.enemies[0].face(Vec2::Y);
            let mut p = player;
            let events = run(&mut c, &g, &mut p, NORTH, false, 0.1);
            let blows: Vec<bool> = events
                .iter()
                .filter_map(|e| match *e {
                    Event::EnemyBlow {
                        kind: EnemyKind::Skeleton,
                        pos,
                        reached,
                    } if pos == at => Some(reached),
                    _ => None,
                })
                .collect();
            let hits = count(&events, |e| matches!(e, Event::PlayerHit { .. }));
            // The blow is announced before what it did to the player.
            if hits > 0 {
                let blow = events
                    .iter()
                    .position(|e| matches!(e, Event::EnemyBlow { .. }));
                let hit = events
                    .iter()
                    .position(|e| matches!(e, Event::PlayerHit { .. }));
                assert!(blow < hit);
            }
            (blows, hits)
        };
        // Straight ahead, and off-centre within the arc: it lands.
        assert_eq!(swing_at(Vec2::new(5.5, 3.4)), (vec![true], 1));
        assert_eq!(swing_at(Vec2::new(5.9, 3.3)), (vec![true], 1));
        // Stepped aside out of the arc, though still in reach: it misses.
        assert_eq!(swing_at(Vec2::new(6.4, 2.7)), (vec![false], 0));
        assert_eq!(swing_at(Vec2::new(4.6, 2.7)), (vec![false], 0));
        // Behind it: it misses.
        assert_eq!(swing_at(Vec2::new(5.5, 1.7)), (vec![false], 0));
        // Ahead but out of reach: it misses.
        assert_eq!(swing_at(Vec2::new(5.5, 4.5)), (vec![false], 0));
    }

    #[test]
    fn holding_on_a_skeleton_does_not_lock_it_down() {
        // Sword blows at the sword's pace, as fast as a held button gives.
        let g = open_room();
        let mut c = with_enemy(EnemyKind::Skeleton, Vec2::new(5.5, 2.6));
        c.enemies[0].mind = Mind::Chasing;
        c.enemies[0].health = 1.0e6;
        c.fighter.health = 1.0e6;
        let mut player = Vec2::new(5.5, 3.4);
        let mut events = Vec::new();
        let cycle = ((SWORD.windup + SWORD.recover) / DT).round() as u32;
        for tick in 0..(8.0 / DT) as u32 {
            if tick % cycle == 0 {
                let b = Blow {
                    damage: SWORD.damage,
                    dir: NORTH,
                    knockback: SWORD.knockback,
                    impact: SWORD.impact,
                };
                strike(&g, &mut c.enemies[0], b, &mut events);
            }
            events.extend(run(&mut c, &g, &mut player, NORTH, false, DT));
            // Follow it as it is knocked back, as a player would.
            let e = &c.enemies[0];
            player = e.pos + Vec2::new(0.0, e.stats.radius + player::RADIUS + 0.2);
        }
        let staggers = count(&events, |e| matches!(e, Event::EnemyStaggered { .. }));
        let landed = count(&events, |e| matches!(e, Event::PlayerHit { .. }));
        assert!(staggers >= 3, "{staggers} staggers");
        assert!(landed >= 3, "only {landed} blows got in");
    }

    // ----- ranged and magic -------------------------------------------------

    fn long_hall() -> AsciiGrid {
        AsciiGrid::new(&[
            "#####", "#...#", "#...#", "#...#", "#...#", "#...#", "#...#", "#...#", "#...#",
            "#...#", "#...#", "#####",
        ])
    }

    /// An enemy that stands still and soaks up damage.
    fn dummy(pos: Vec2) -> Enemy {
        let mut e = Enemy::new(EnemyKind::Skeleton, false, 1, pos);
        e.mind = Mind::Recovering { t: -1000.0 };
        e.health = 1000.0;
        e
    }

    fn armed(kind: WeaponKind, damage: f32) -> Combat {
        let mut c = Combat::new();
        c.fighter.weapon = Weapon::of(kind, damage);
        c
    }

    /// Presses attack just long enough to start one attack, then lets go and
    /// runs on for `seconds` in all.
    fn one_attack(
        c: &mut Combat,
        grid: &AsciiGrid,
        player: &mut Vec2,
        forward: Vec2,
        seconds: f32,
    ) -> Vec<Event> {
        let mut events = run(c, grid, player, forward, true, DT);
        events.extend(run(c, grid, player, forward, false, seconds - DT));
        events
    }

    #[test]
    fn weapon_kinds_attack_the_way_their_items_say() {
        use crate::items::AttackKind;
        for kind in WeaponKind::ALL {
            let w = Weapon::of(kind, 10.0);
            assert_eq!(w.damage, 10.0);
            assert!(w.windup > 0.0 && w.recover > 0.0);
            let expected = match kind.attack() {
                AttackKind::Melee => Attack::Melee,
                AttackKind::Ranged => Attack::Ranged,
                AttackKind::Magic => Attack::Magic,
            };
            assert_eq!(w.attack, expected, "{kind:?}");
            match w.attack {
                Attack::Melee => {
                    assert!(w.reach > 0.5 && w.half_arc > 0.3);
                    assert_eq!(w.mana_cost, 0.0);
                }
                Attack::Ranged => {
                    assert!(w.shot_speed > 0.0 && w.shot_range > 0.0);
                    assert_eq!((w.mana_cost, w.splash), (0.0, 0.0));
                }
                Attack::Magic => {
                    assert!(w.shot_speed > 0.0 && w.shot_range > 0.0 && w.mana_cost > 0.0);
                }
            }
        }
        assert_eq!(Weapon::of(WeaponKind::Sword, SWORD.damage), SWORD);
        // The two-hander out-reaches and out-waits the one-handers.
        let great = Weapon::of(WeaponKind::Greataxe, 1.0);
        assert!(great.reach > SWORD.reach && great.windup > SWORD.windup);
        // The staff bursts; the wand is the quick, cheap one.
        let (staff, wand) = (
            Weapon::of(WeaponKind::Staff, 1.0),
            Weapon::of(WeaponKind::Wand, 1.0),
        );
        assert!(staff.splash > 0.0 && wand.splash == 0.0);
        assert!(wand.mana_cost < staff.mana_cost && wand.windup < staff.windup);
        assert!(FISTS.damage < SWORD.damage && FISTS.attack == Attack::Melee);
    }

    #[test]
    fn an_arrow_flies_down_the_hall_and_strikes() {
        let g = long_hall();
        let mut c = armed(WeaponKind::Bow, 9.0);
        c.enemies.push(dummy(Vec2::new(2.5, 2.5)));
        let mut player = Vec2::new(2.5, 9.5);
        let bow = c.fighter.weapon;

        // Nothing leaves the bow until the draw is done.
        let events = run(&mut c, &g, &mut player, NORTH, true, bow.windup - 0.05);
        assert_eq!(count(&events, |e| matches!(e, Event::ShotFired { .. })), 0);
        assert!(c.shots.is_empty());

        // Then one arrow is in the air, heading north from just ahead of the player.
        let events = run(&mut c, &g, &mut player, NORTH, false, 0.1);
        assert_eq!(
            count(&events, |e| *e
                == Event::ShotFired {
                    kind: ShotKind::Arrow
                }),
            1
        );
        assert_eq!(c.shots.len(), 1);
        let shot = c.shots[0];
        assert_eq!(shot.dir, NORTH);
        assert!(shot.pos.y < 9.5 && (shot.pos.x - 2.5).abs() < 1e-4);
        assert_eq!(c.enemies[0].health, 1000.0);

        // It crosses the hall and lands on the dummy, once.
        let events = run(&mut c, &g, &mut player, NORTH, false, 1.0);
        let hits: Vec<_> = events
            .iter()
            .filter_map(|e| match e {
                Event::ShotHit { kind, pos } => Some((*kind, *pos)),
                _ => None,
            })
            .collect();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].0, ShotKind::Arrow);
        assert!(hits[0].1.distance(Vec2::new(2.5, 2.5)) < 0.5);
        assert_eq!(c.enemies[0].health, 1000.0 - 9.0);
        assert!(c.shots.is_empty());
        assert_eq!(count(&events, |e| matches!(e, Event::ShotSpent { .. })), 0);
    }

    #[test]
    fn a_shot_stops_at_a_wall_and_never_passes_through() {
        // The target stands in the next room, straight ahead through a wall.
        let g = AsciiGrid::new(&[
            "#####", "#...#", "#...#", "#####", "#...#", "#...#", "#...#", "#####",
        ]);
        let mut c = armed(WeaponKind::Bow, 9.0);
        c.fighter.weapon.shot_speed = 60.0;
        c.enemies.push(dummy(Vec2::new(2.5, 2.0)));
        let mut player = Vec2::new(2.5, 6.0);
        let events = one_attack(&mut c, &g, &mut player, NORTH, 1.5);
        assert_eq!(count(&events, |e| matches!(e, Event::ShotFired { .. })), 1);
        assert_eq!(count(&events, |e| matches!(e, Event::ShotHit { .. })), 0);
        let spent: Vec<Vec2> = events
            .iter()
            .filter_map(|e| match e {
                Event::ShotSpent { pos, .. } => Some(*pos),
                _ => None,
            })
            .collect();
        assert_eq!(spent.len(), 1);
        // It stopped on the near side of the wall (the wall is row 3).
        assert!(spent[0].y >= 4.0 && spent[0].y < 4.2, "{}", spent[0]);
        assert_eq!(c.enemies[0].health, 1000.0);
        assert!(c.shots.is_empty());
    }

    #[test]
    fn a_shot_runs_out_of_range() {
        let g = long_hall();
        let mut c = armed(WeaponKind::Bow, 9.0);
        c.fighter.weapon.shot_range = 3.0;
        let mut player = Vec2::new(2.5, 10.0);
        let events = one_attack(&mut c, &g, &mut player, NORTH, 2.0);
        let spent: Vec<Vec2> = events
            .iter()
            .filter_map(|e| match e {
                Event::ShotSpent { pos, .. } => Some(*pos),
                _ => None,
            })
            .collect();
        assert_eq!(spent.len(), 1);
        let flown = 10.0 - spent[0].y;
        assert!((flown - (3.0 + MUZZLE)).abs() < 0.05, "flew {flown}");
        assert!(c.shots.is_empty());
    }

    /// A hall three tiles wide with `rows` rows of floor, walled all round.
    fn hall(rows: usize) -> AsciiGrid {
        let mut lines = vec!["#####"];
        lines.extend(std::iter::repeat_n("#...#", rows));
        lines.push("#####");
        AsciiGrid::new(&lines)
    }

    #[test]
    fn the_players_shots_carry_to_the_edge_of_a_room() {
        let range = |kind| Weapon::of(kind, 1.0).shot_range;
        let (bow, staff, wand) = (
            range(WeaponKind::Bow),
            range(WeaponKind::Staff),
            range(WeaponKind::Wand),
        );
        assert_eq!((bow, staff, wand), (11.0, 9.0, 8.0));
        // The bow carries a little further than an enemy archer's, and
        // further than the staff, which carries further than the wand.
        let archer = Arms::of(WeaponKind::Bow).volley.unwrap().range;
        assert!(bow > archer && bow <= archer + 4.0);
        assert!(bow > staff && staff > wand);

        // Down a long hall: a target a little inside the range is struck, one
        // well past it (past a staff's blast) is not touched.
        let g = hall(30);
        for kind in [WeaponKind::Bow, WeaponKind::Staff, WeaponKind::Wand] {
            for (past, struck) in [(-0.5, true), (2.0, false)] {
                let mut c = armed(kind, 5.0);
                let mut player = Vec2::new(2.5, 29.5);
                let far = c.fighter.weapon.shot_range + MUZZLE + past;
                c.enemies.push(dummy(player - Vec2::new(0.0, far)));
                one_attack(&mut c, &g, &mut player, NORTH, 3.0);
                assert_eq!(c.enemies[0].health < 1000.0, struck, "{kind:?} at {far}");
            }
        }
    }

    /// The fight that was cheese: an archer holds attack and backs straight
    /// away down a long hall, at whatever pace the fight allows (moved, as
    /// the world moves them, before each tick of the fight), from a
    /// skeleton chasing them from as far off as the bow carries. It soaks up
    /// every arrow, and the arrows neither shove nor unsteady it, so what is
    /// measured is the walk against the backing off: the stop a real arrow's
    /// knockback costs and the stagger its impact builds to are the
    /// enemies' business, and the kill the weapon's. Returns the seconds
    /// until the skeleton came within reach and wound up a blow (`None` if
    /// it never did within `limit`), the arrows drawn by then, the archer's
    /// stamina then and where they stood.
    fn chase(limit: f32) -> (Option<f32>, usize, f32, Vec2) {
        chase_with(limit, false)
    }

    /// [`chase`], with arrows that shove and unsteady the skeleton as a
    /// real bow's do if `real`.
    fn chase_with(limit: f32, real: bool) -> (Option<f32>, usize, f32, Vec2) {
        let g = hall(40);
        let mut c = armed(WeaponKind::Bow, 1.0);
        if !real {
            c.fighter.weapon.knockback = 0.0;
            c.fighter.weapon.impact = 0.0;
        }
        let start = Vec2::new(2.5, 2.5);
        let mut e = Enemy::new(EnemyKind::Skeleton, false, 1, start);
        e.health = 1.0e6;
        e.mind = Mind::Chasing;
        c.enemies.push(e);
        let mut player = start + Vec2::new(0.0, c.fighter.weapon.shot_range);
        let mut events = Vec::new();
        for tick in 0..(limit / DT) as u32 {
            let step = Vec2::Y * player::WALK_SPEED * c.fighter.move_scale() * DT;
            player = collision::move_circle(&g, player, step, player::RADIUS);
            let controls = if tick == 0 {
                press_and_hold()
            } else {
                holding()
            };
            c.tick(&g, &mut player, NORTH, controls, DT, &mut events);
            if events
                .iter()
                .any(|e| matches!(e, Event::EnemyWindup { .. }))
            {
                let caught = (tick + 1) as f32 * DT;
                return (Some(caught), started(&events), c.fighter.stamina, player);
            }
        }
        (None, started(&events), c.fighter.stamina, player)
    }

    #[test]
    fn a_skeleton_that_only_walks_catches_an_archer_backing_off_as_they_shoot() {
        // Before, the archer backed off at the full walk, a little quicker
        // than a skeleton, and could shoot it for ever. Now they back off at
        // the shooting pace, which a walking skeleton outpaces.
        let stats = EnemyKind::Skeleton.base();
        assert!(player::WALK_SPEED > stats.speed);
        let backing = player::WALK_SPEED * SHOT_PACE;
        assert!(backing < stats.speed);
        let (caught, arrows, stamina, player) = chase(120.0);
        let caught = caught.expect("the skeleton never caught the archer");
        // It closed the gap from the bow's range to its reach at no less
        // than the difference in pace (a skeleton that runs closes it
        // sooner), and not with the far wall's help.
        let reach = stats.radius + player::RADIUS + stats.reach;
        let gap = Weapon::of(WeaponKind::Bow, 1.0).shot_range - reach;
        let expected = gap / (stats.speed - backing);
        assert!(caught <= expected + 0.5, "{caught} s for {expected} s");
        assert!(
            player.y < 40.0,
            "backed into the end of the hall at {player}"
        );
        // Every arrow drawn was paid for, and none of it came back: the bar
        // is empty by the time it arrives, with nothing for a dodge.
        assert_eq!(
            stamina,
            (MAX_STAMINA - ARROW_COST * arrows as f32).max(0.0),
            "{arrows} arrows"
        );
        assert!(stamina < DODGE_COST, "{stamina} left after {arrows} arrows");
    }

    #[test]
    fn arrows_that_shove_and_unsteady_it_do_not_hold_a_skeleton_off() {
        // A real bow's arrows, every one of them landing: each shoves it a
        // little and every so often its footing breaks, and still it is on
        // the archer in a few seconds, because it runs, walks on against a
        // shove its footing held, and an arrow wears that footing down only
        // half as fast as steel in the hand.
        let stats = EnemyKind::Skeleton.base();
        let bow = Weapon::of(WeaponKind::Bow, 1.0);
        assert!(
            (stats.poise / (bow.impact * SHOT_IMPACT)).ceil() >= 5.0,
            "an arrow or two should not break a skeleton's footing"
        );
        let (caught, arrows, _, _) = chase_with(60.0, true);
        let caught = caught.expect("the skeleton never caught the archer");
        // Unhindered, running the whole way, it would take this long...
        let reach = stats.radius + player::RADIUS + stats.reach;
        let backing = player::WALK_SPEED * SHOT_PACE;
        let unhindered = (bow.shot_range - reach) / (stats.run - backing);
        // ...and the arrows, staggering it every fifth or so, cost it less
        // than as long again. (Measured: 11.1 s against 7.0.)
        assert!(
            caught <= unhindered * 2.0,
            "{caught} s under {arrows} arrows, {unhindered} s unhindered"
        );
    }

    #[test]
    fn a_fast_shot_does_not_skip_through_its_target() {
        let g = long_hall();
        let mut c = armed(WeaponKind::Bow, 9.0);
        c.fighter.weapon.shot_speed = 500.0;
        c.enemies.push(dummy(Vec2::new(2.5, 5.0)));
        let mut player = Vec2::new(2.5, 10.0);
        let events = one_attack(&mut c, &g, &mut player, NORTH, 1.0);
        assert_eq!(count(&events, |e| matches!(e, Event::ShotHit { .. })), 1);
        assert_eq!(c.enemies[0].health, 1000.0 - 9.0);
    }

    #[test]
    fn a_shot_hits_only_what_is_in_its_path() {
        let g = long_hall();
        let mut c = armed(WeaponKind::Bow, 9.0);
        // One to the side of the line of fire, one further along it.
        c.enemies.push(dummy(Vec2::new(1.4, 6.0)));
        c.enemies.push(dummy(Vec2::new(2.5, 3.0)));
        let mut player = Vec2::new(2.5, 10.0);
        one_attack(&mut c, &g, &mut player, NORTH, 1.5);
        assert_eq!(c.enemies[0].health, 1000.0);
        assert_eq!(c.enemies[1].health, 1000.0 - 9.0);
    }

    #[test]
    fn a_chest_stops_a_shot() {
        let g = long_hall();
        let mut c = armed(WeaponKind::Bow, 9.0);
        c.chests.push(Chest::new((2, 6), 0));
        c.enemies.push(dummy(Vec2::new(2.5, 3.0)));
        let mut player = Vec2::new(2.5, 10.0);
        let events = one_attack(&mut c, &g, &mut player, NORTH, 1.5);
        assert_eq!(count(&events, |e| matches!(e, Event::ShotSpent { .. })), 1);
        assert_eq!(c.enemies[0].health, 1000.0);
    }

    #[test]
    fn an_altar_stops_a_shot() {
        let g = long_hall();
        let mut c = armed(WeaponKind::Bow, 9.0);
        c.altars.push(altar(Vec2::new(2.5, 6.5), false));
        c.enemies.push(dummy(Vec2::new(2.5, 3.0)));
        let mut player = Vec2::new(2.5, 10.0);
        let events = one_attack(&mut c, &g, &mut player, NORTH, 1.5);
        assert_eq!(count(&events, |e| matches!(e, Event::ShotSpent { .. })), 1);
        assert_eq!(c.enemies[0].health, 1000.0);
    }

    #[test]
    fn a_shot_loosed_against_a_wall_goes_nowhere() {
        let g = long_hall();
        let mut c = armed(WeaponKind::Bow, 9.0);
        // Nose to the north wall.
        let mut player = Vec2::new(2.5, 1.0 + player::RADIUS);
        let events = one_attack(&mut c, &g, &mut player, NORTH, 1.0);
        assert_eq!(count(&events, |e| matches!(e, Event::ShotFired { .. })), 1);
        let spent: Vec<Vec2> = events
            .iter()
            .filter_map(|e| match e {
                Event::ShotSpent { pos, .. } => Some(*pos),
                _ => None,
            })
            .collect();
        assert_eq!(spent.len(), 1);
        assert!(spent[0].y >= 1.0, "ended inside the wall at {}", spent[0]);
    }

    #[test]
    fn casting_costs_mana_and_an_empty_pool_fizzles() {
        let g = long_hall();
        let mut c = armed(WeaponKind::Wand, 5.0);
        let wand = c.fighter.weapon;
        // A pool of two casts and a half, and mana coming back at three
        // quarters of a cast a second.
        let pool = 2.5 * wand.mana_cost;
        c.fighter.max_mana = pool;
        c.fighter.mana = pool;
        c.fighter.mana_regen = 0.75 * wand.mana_cost / MANA_REGEN;
        let mut player = Vec2::new(2.5, 10.0);

        // Hold the button: it casts while the mana lasts, then fizzles.
        let events = run(&mut c, &g, &mut player, NORTH, true, 1.6);
        let fired = count(&events, |e| {
            *e == Event::ShotFired {
                kind: ShotKind::Bolt,
            }
        });
        let fizzled = count(&events, |e| *e == Event::OutOfMana);
        // The pool and the trickle pay for two or three casts.
        assert!((2..=3).contains(&fired), "{fired} casts");
        assert!(fizzled >= 1);
        assert!(c.fighter.mana < wand.mana_cost);
        assert!(c.fighter.mana >= 0.0);

        // Resting brings it back, never past full.
        run(&mut c, &g, &mut player, NORTH, false, 10.0);
        assert_eq!(c.fighter.mana, pool);

        // Weapons that are not magic spend none.
        let mut bow = armed(WeaponKind::Bow, 5.0);
        bow.fighter.mana = 0.0;
        let events = run(&mut bow, &g, &mut player, NORTH, true, 1.0);
        assert!(count(&events, |e| matches!(e, Event::ShotFired { .. })) >= 1);
        assert_eq!(count(&events, |e| *e == Event::OutOfMana), 0);
    }

    #[test]
    fn a_staff_bolt_bursts_among_a_pack_but_not_through_walls() {
        // A hall with a side chamber walled off on the right.
        let g = AsciiGrid::new(&[
            "#######", "#...#.#", "#...#.#", "#...#.#", "#...#.#", "#...#.#", "#...#.#", "#######",
        ]);
        let mut c = armed(WeaponKind::Staff, 20.0);
        let staff = c.fighter.weapon;
        assert!(staff.splash >= 1.0);
        c.fighter.mana = 100.0;
        c.fighter.max_mana = 100.0;
        c.enemies.push(dummy(Vec2::new(2.5, 2.5))); // struck directly
        c.enemies.push(dummy(Vec2::new(1.6, 2.4))); // beside it
        c.enemies.push(dummy(Vec2::new(3.3, 2.2))); // beside it
        c.enemies.push(dummy(Vec2::new(1.5, 5.5))); // well away
        c.enemies.push(dummy(Vec2::new(5.5, 2.6))); // close, but behind the wall
        let mut player = Vec2::new(2.5, 6.5);
        let events = one_attack(&mut c, &g, &mut player, NORTH, 1.5);
        assert_eq!(count(&events, |e| matches!(e, Event::ShotHit { .. })), 1);
        // One cast was paid for; a little has trickled back since.
        assert!(c.fighter.mana < 100.0 && c.fighter.mana > 100.0 - staff.mana_cost);
        let lost: Vec<f32> = c.enemies.iter().map(|e| 1000.0 - e.health).collect();
        assert_eq!(lost[0], 20.0);
        assert_eq!(lost[1], 20.0 * SPLASH_SHARE);
        assert_eq!(lost[2], 20.0 * SPLASH_SHARE);
        assert_eq!(lost[3], 0.0);
        assert_eq!(lost[4], 0.0);
    }

    #[test]
    fn a_bolt_bursts_where_it_meets_a_wall() {
        let g = long_hall();
        let mut c = armed(WeaponKind::Staff, 20.0);
        c.fighter.mana = 100.0;
        c.fighter.max_mana = 100.0;
        // Standing by the far wall, out of the bolt's direct path.
        c.enemies.push(dummy(Vec2::new(1.5, 1.5)));
        let mut player = Vec2::new(2.6, 10.0);
        let events = one_attack(&mut c, &g, &mut player, NORTH, 2.5);
        assert_eq!(count(&events, |e| matches!(e, Event::ShotSpent { .. })), 1);
        assert_eq!(c.enemies[0].health, 1000.0 - 20.0 * SPLASH_SHARE);
    }

    #[test]
    fn shots_kill_wake_and_are_cleared_with_the_floor() {
        let g = long_hall();
        let mut c = armed(WeaponKind::Bow, EnemyKind::Skeleton.base().max_health);
        c.enemies.push(Enemy::new(
            EnemyKind::Skeleton,
            false,
            1,
            Vec2::new(2.5, 2.5),
        ));
        // Facing away at the far end, it has not noticed the player...
        let mut player = Vec2::new(2.5, 10.4);
        c.enemies[0].stats.notice = 1.0;
        let events = one_attack(&mut c, &g, &mut player, NORTH, 1.2);
        // ...and one arrow is enough.
        assert_eq!(count(&events, |e| matches!(e, Event::EnemyDied { .. })), 1);

        // A wounded sleeper wakes.
        let mut c = armed(WeaponKind::Bow, 5.0);
        let mut sleeper = Enemy::new(EnemyKind::Skeleton, false, 1, Vec2::new(2.5, 2.5));
        sleeper.stats.notice = 1.0;
        c.enemies.push(sleeper);
        one_attack(&mut c, &g, &mut player, NORTH, 0.9);
        assert_ne!(c.enemies[0].mind, Mind::Idle);

        // Shots in flight do not follow the player to the next floor.
        let mut c = armed(WeaponKind::Bow, 5.0);
        run(&mut c, &g, &mut player, NORTH, true, 0.45);
        assert_eq!(c.shots.len(), 1);
        let floor = dungeon::generate(1, &dungeon::GenParams::default());
        c.populate(&floor, 1);
        assert!(c.shots.is_empty());
    }

    // ----- the player's kit ---------------------------------------------------

    /// Runs `seconds` of combat with the same `controls` every tick.
    fn drive(
        c: &mut Combat,
        grid: &AsciiGrid,
        player: &mut Vec2,
        forward: Vec2,
        controls: Controls,
        seconds: f32,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        for _ in 0..(seconds / DT).round() as u32 {
            c.tick(grid, player, forward, controls, DT, &mut events);
        }
        events
    }

    /// Nothing pressed for `seconds`, standing still facing north.
    fn idle(c: &mut Combat, player: &mut Vec2, seconds: f32) -> Vec<Event> {
        drive(c, &open_room(), player, NORTH, Controls::default(), seconds)
    }

    /// One quick click of attack, facing north.
    fn click(c: &mut Combat, player: &mut Vec2) -> Vec<Event> {
        drive(c, &open_room(), player, NORTH, Controls::tap(true), DT)
    }

    /// The attack button going down this tick and staying down.
    fn press_and_hold() -> Controls {
        Controls {
            attack_pressed: true,
            attack_held: true,
            ..Controls::default()
        }
    }

    /// The attack button down, not newly.
    fn holding() -> Controls {
        Controls {
            attack_held: true,
            ..Controls::default()
        }
    }

    /// Attack pressed and held for `seconds`, then let go (one more tick),
    /// facing north.
    fn hold_attack(c: &mut Combat, player: &mut Vec2, seconds: f32) -> Vec<Event> {
        let g = open_room();
        let mut events = drive(c, &g, player, NORTH, press_and_hold(), DT);
        events.extend(drive(c, &g, player, NORTH, holding(), seconds - DT));
        events.extend(drive(c, &g, player, NORTH, Controls::default(), DT));
        events
    }

    fn guard() -> Controls {
        Controls {
            guard: true,
            ..Controls::default()
        }
    }

    fn dodge(dir: Vec2) -> Controls {
        Controls {
            dodge: true,
            move_dir: dir,
            ..Controls::default()
        }
    }

    fn started(events: &[Event]) -> usize {
        count(events, |e| matches!(e, Event::SwingStarted))
    }

    fn close(a: f32, b: f32, tolerance: f32) -> bool {
        (a - b).abs() <= tolerance
    }

    #[test]
    fn sprinting_spends_stamina_which_comes_back_after_a_rest() {
        let g = open_room();
        let mut c = Combat::new();
        let mut player = Vec2::new(5.5, 3.5);
        let sprint = Controls {
            sprint: true,
            ..Controls::default()
        };
        drive(&mut c, &g, &mut player, NORTH, sprint, 3.0);
        assert!(close(
            c.fighter.stamina,
            MAX_STAMINA - 3.0 * SPRINT_COST,
            0.1
        ));
        // Nothing comes back until the delay is out...
        let spent = c.fighter.stamina;
        idle(&mut c, &mut player, STAMINA_DELAY - 0.1);
        assert_eq!(c.fighter.stamina, spent);
        // ...then it comes back at its rate, and never past full.
        idle(&mut c, &mut player, 1.1);
        assert!(close(c.fighter.stamina, spent + STAMINA_REGEN, 0.6));
        idle(&mut c, &mut player, 5.0);
        assert_eq!(c.fighter.stamina, MAX_STAMINA);

        // Guarding, it comes back at half the rate.
        c.fighter.stamina = 50.0;
        drive(&mut c, &g, &mut player, NORTH, guard(), 1.0);
        assert!(close(c.fighter.stamina, 50.0 + STAMINA_REGEN * 0.5, 0.3));
    }

    #[test]
    fn health_trickles_back_to_the_living_and_never_past_full() {
        let mut player = Vec2::new(5.5, 3.5);
        // Without a character behind it, a fighter mends nothing.
        let mut c = Combat::new();
        c.fighter.health = 40.0;
        idle(&mut c, &mut player, 5.0);
        assert_eq!(c.fighter.health, 40.0);
        // At its rate, second by second...
        c.fighter.health_regen = 0.5;
        idle(&mut c, &mut player, 10.0);
        assert!(close(c.fighter.health, 45.0, 0.01), "{}", c.fighter.health);
        // ...up to full and no further...
        c.fighter.health = c.fighter.max_health - 0.2;
        idle(&mut c, &mut player, 2.0);
        assert_eq!(c.fighter.health, c.fighter.max_health);
        // ...and health already over the top is left where it is.
        c.fighter.health = c.fighter.max_health + 7.0;
        idle(&mut c, &mut player, 2.0);
        assert_eq!(c.fighter.health, c.fighter.max_health + 7.0);
        // The dead stay dead.
        for health in [0.0, -3.0] {
            c.fighter.health = health;
            idle(&mut c, &mut player, 60.0);
            assert_eq!(c.fighter.health, health);
            assert!(c.fighter.is_dead());
        }
    }

    #[test]
    fn sprint_needs_stamina_to_start_and_stops_when_it_runs_out() {
        let g = open_room();
        let mut c = Combat::new();
        let mut player = Vec2::new(5.5, 3.5);
        assert!(c.fighter.can_sprint());
        c.fighter.stamina = SPRINT_MIN - 1.0;
        assert!(!c.fighter.can_sprint(), "too little to start");
        // Once going it runs right down, then stops.
        c.fighter.stamina = SPRINT_MIN + 1.0;
        let sprint = Controls {
            sprint: true,
            ..Controls::default()
        };
        drive(&mut c, &g, &mut player, NORTH, sprint, 0.5);
        assert!(c.fighter.sprinting && c.fighter.can_sprint());
        drive(&mut c, &g, &mut player, NORTH, sprint, 1.0);
        assert_eq!(c.fighter.stamina, 0.0);
        assert!(!c.fighter.can_sprint());
        // Swinging, charging and guarding all stop it.
        let swinging = Fighter {
            swing: Swing::WindingUp { t: 0.0 },
            ..Fighter::default()
        };
        assert!(!swinging.can_sprint());
        let charging = Fighter {
            held: Some(CHARGE_START + 0.1),
            ..Fighter::default()
        };
        assert!(!charging.can_sprint());
        assert!(!guarding(0.5).can_sprint());
    }

    #[test]
    fn a_dodge_or_a_heavy_without_the_stamina_is_refused() {
        let g = open_room();
        let mut c = Combat::new();
        let mut player = Vec2::new(5.5, 3.5);
        c.fighter.stamina = DODGE_COST - 1.0;
        let events = drive(&mut c, &g, &mut player, NORTH, dodge(Vec2::X), DT);
        assert_eq!(events, [Event::OutOfStamina]);
        assert_eq!(c.fighter.stance, Stance::Open);
        assert_eq!(player, Vec2::new(5.5, 3.5));

        // A heavy without the stamina comes out as a light, which takes
        // what little is left.
        c.fighter.stamina = LIGHT_COST - 1.0;
        c.fighter.rested = 0.0;
        let events = hold_attack(&mut c, &mut player, 0.6);
        assert!(events.contains(&Event::OutOfStamina));
        assert_eq!(started(&events), 1);
        assert_eq!(c.fighter.stroke, Stroke::Light { step: 1 });
        assert!(!events.iter().any(|e| matches!(e, Event::HeavySwing { .. })));
        assert_eq!(c.fighter.stamina, 0.0);
    }

    #[test]
    fn a_light_swing_costs_stamina_and_holds_it_back() {
        let mut c = Combat::new();
        let mut player = Vec2::new(5.5, 3.5);
        let events = click(&mut c, &mut player);
        assert_eq!(events, [Event::SwingStarted]);
        assert_eq!(c.fighter.stroke, Stroke::Light { step: 1 });
        assert_eq!(c.fighter.stamina, MAX_STAMINA - LIGHT_COST);
        assert_eq!(
            c.fighter.rested, 0.0,
            "a light let stamina come straight back"
        );
        // It comes back after the usual rest.
        idle(&mut c, &mut player, STAMINA_DELAY + 1.0);
        assert_eq!(c.fighter.stamina, MAX_STAMINA);
    }

    #[test]
    fn stamina_does_not_come_back_until_the_weapon_is_free() {
        // A greataxe's swing outlasts the rest that stamina waits for.
        let mut c = armed(WeaponKind::Greataxe, 10.0);
        let (windup, recover) = c.fighter.swing_times();
        assert!(windup + recover > STAMINA_DELAY + 0.2);
        let mut player = Vec2::new(5.5, 3.5);
        click(&mut c, &mut player);
        let spent = MAX_STAMINA - LIGHT_COST;
        assert_eq!(c.fighter.stamina, spent);
        // Rested long enough, but the axe is still coming round: nothing
        // back yet.
        idle(&mut c, &mut player, STAMINA_DELAY + 0.1);
        assert_ne!(c.fighter.swing, Swing::Ready);
        assert!(c.fighter.rested >= STAMINA_DELAY);
        assert_eq!(c.fighter.stamina, spent);
        // The rest was counted through the swing, so it comes back the
        // moment the weapon is free, with no second wait.
        while c.fighter.swing != Swing::Ready {
            idle(&mut c, &mut player, DT);
            assert_eq!(c.fighter.stamina, spent, "came back mid-swing");
        }
        idle(&mut c, &mut player, 3.0 * DT);
        assert!(c.fighter.stamina > spent);

        // A cast is no swing: what a dodge cost comes back through it.
        let mut c = armed(WeaponKind::Staff, 10.0);
        c.fighter.stamina = MAX_STAMINA - DODGE_COST;
        c.fighter.rested = STAMINA_DELAY;
        click(&mut c, &mut player);
        assert_ne!(c.fighter.swing, Swing::Ready);
        idle(&mut c, &mut player, 3.0 * DT);
        assert_ne!(c.fighter.swing, Swing::Ready);
        assert!(c.fighter.stamina > MAX_STAMINA - DODGE_COST);
    }

    #[test]
    fn a_light_on_less_than_its_cost_still_swings_and_empties_the_bar() {
        let mut c = Combat::new();
        let mut player = Vec2::new(5.5, 3.5);
        c.fighter.stamina = LIGHT_COST - 2.0;
        c.fighter.rested = 0.0;
        let events = click(&mut c, &mut player);
        assert_eq!(events, [Event::SwingStarted], "a light was refused");
        assert_eq!(c.fighter.swing, Swing::WindingUp { t: 0.0 });
        assert_eq!(c.fighter.stamina, 0.0);
        // On empty it still swings, and the stamina stays away while it does.
        until_free(&mut c, &mut player, Controls::default());
        let events = click(&mut c, &mut player);
        assert_eq!(events, [Event::SwingStarted]);
        assert_eq!(c.fighter.stroke, Stroke::Light { step: 2 });
        assert_eq!((c.fighter.stamina, c.fighter.rested), (0.0, 0.0));
    }

    #[test]
    fn a_full_chain_costs_two_lights_and_a_finisher() {
        let mut c = Combat::new();
        let mut player = Vec2::new(5.5, 3.5);
        let mut events = Vec::new();
        for _ in 0..3 {
            events.extend(click(&mut c, &mut player));
            until_free(&mut c, &mut player, Controls::default());
        }
        assert_eq!(started(&events), 3);
        assert!(events.contains(&Event::Finisher));
        assert_eq!(
            c.fighter.stamina,
            MAX_STAMINA - (2.0 * LIGHT_COST + FINISHER_COST)
        );
    }

    #[test]
    fn casting_costs_no_stamina_and_an_arrow_its_own() {
        let hall = long_hall();
        let mut player = Vec2::new(2.5, 9.5);
        for kind in [WeaponKind::Bow, WeaponKind::Staff, WeaponKind::Wand] {
            let mut c = armed(kind, 5.0);
            let mut events = drive(&mut c, &hall, &mut player, NORTH, press_and_hold(), DT);
            events.extend(drive(&mut c, &hall, &mut player, NORTH, holding(), 1.0));
            let shots = started(&events);
            assert!(shots >= 1, "{kind:?} never shot");
            let cost = match kind {
                WeaponKind::Bow => ARROW_COST * shots as f32,
                _ => 0.0,
            };
            assert_eq!(c.fighter.stamina, MAX_STAMINA - cost, "{kind:?}");
        }
    }

    #[test]
    fn clicks_chain_two_lights_into_a_finisher_then_start_again() {
        let mut c = Combat::new();
        let mut player = Vec2::new(5.5, 3.5);
        let cycle = |s: Stroke| {
            let (w, r) = s.pace();
            SWORD.windup * w + SWORD.recover * r
        };
        let events = click(&mut c, &mut player);
        assert_eq!(started(&events), 1);
        assert_eq!(c.fighter.stroke, Stroke::Light { step: 1 });
        assert_eq!(c.fighter.stamina, MAX_STAMINA - LIGHT_COST);

        idle(&mut c, &mut player, cycle(Stroke::Light { step: 1 }) + DT);
        assert_eq!(c.fighter.swing, Swing::Ready);
        assert!(c.fighter.combo_window > 0.0 && c.fighter.combo == 2);
        click(&mut c, &mut player);
        assert_eq!(c.fighter.stroke, Stroke::Light { step: 2 });
        assert_eq!(c.fighter.stamina, MAX_STAMINA - 2.0 * LIGHT_COST);

        idle(&mut c, &mut player, cycle(Stroke::Light { step: 2 }) + DT);
        let events = click(&mut c, &mut player);
        assert_eq!(c.fighter.stroke, Stroke::Finisher);
        assert_eq!(events, [Event::SwingStarted, Event::Finisher]);
        // The finisher costs its own price, not a light's on top.
        assert_eq!(
            c.fighter.stamina,
            MAX_STAMINA - 2.0 * LIGHT_COST - FINISHER_COST
        );

        // After the finisher the chain starts again.
        idle(&mut c, &mut player, cycle(Stroke::Finisher) + DT);
        assert_eq!(c.fighter.combo_window, 0.0);
        click(&mut c, &mut player);
        assert_eq!(c.fighter.stroke, Stroke::Light { step: 1 });
    }

    #[test]
    fn the_chain_lapses_if_the_next_click_comes_too_late() {
        let mut c = Combat::new();
        let mut player = Vec2::new(5.5, 3.5);
        click(&mut c, &mut player);
        idle(&mut c, &mut player, SWORD.windup + SWORD.recover + DT);
        // Still open just inside the window...
        idle(&mut c, &mut player, CHAIN_WINDOW - 0.1);
        assert!(c.fighter.combo_window > 0.0);
        // ...and shut just past it.
        idle(&mut c, &mut player, 0.15);
        assert_eq!(c.fighter.combo_window, 0.0);
        assert_eq!(c.fighter.combo, 1);
        click(&mut c, &mut player);
        assert_eq!(c.fighter.stroke, Stroke::Light { step: 1 });
    }

    #[test]
    fn a_click_just_before_a_swing_ends_is_kept_and_an_early_one_is_not() {
        // The great axe is slow enough to tell them apart.
        let axe = Weapon::of(WeaponKind::Greataxe, 10.0);
        let whole = axe.windup + axe.recover;
        assert!(whole > PRESS_BUFFER + 0.3);
        let mut c = armed(WeaponKind::Greataxe, 10.0);
        let mut player = Vec2::new(5.5, 3.5);

        // Clicked again early in the windup: too early, so it is dropped.
        click(&mut c, &mut player);
        idle(&mut c, &mut player, 0.05);
        click(&mut c, &mut player);
        let events = idle(&mut c, &mut player, whole + 0.1);
        assert_eq!(started(&events), 0, "an early click swung");
        assert_eq!(c.fighter.swing, Swing::Ready);
        assert_eq!(c.fighter.queued, None);

        // Clicked a little before the end: the next step starts the moment
        // the swing is over.
        let mut c = armed(WeaponKind::Greataxe, 10.0);
        click(&mut c, &mut player);
        idle(&mut c, &mut player, whole - (PRESS_BUFFER - 0.1));
        click(&mut c, &mut player);
        let mut waited = 0.0;
        while started(&idle(&mut c, &mut player, DT)) == 0 {
            assert_ne!(c.fighter.swing, Swing::Ready, "the kept click was lost");
            waited += DT;
            assert!(waited < 1.0);
        }
        assert_eq!(c.fighter.swing, Swing::WindingUp { t: 0.0 });
        assert_eq!(c.fighter.stroke, Stroke::Light { step: 2 });
    }

    #[test]
    fn the_finisher_without_stamina_is_a_plain_third_swing_and_the_chain_resets() {
        let mut c = Combat::new();
        let mut player = Vec2::new(5.5, 3.5);
        c.fighter.combo = 3;
        c.fighter.combo_window = 0.2;
        c.fighter.stamina = FINISHER_COST - 1.0;
        c.fighter.rested = 0.0;
        let events = click(&mut c, &mut player);
        assert_eq!(c.fighter.stroke, Stroke::Light { step: 3 });
        assert_eq!(events, [Event::SwingStarted]);
        // It costs what a light does.
        assert_eq!(c.fighter.stamina, FINISHER_COST - 1.0 - LIGHT_COST);
        idle(&mut c, &mut player, SWORD.windup + SWORD.recover + DT);
        assert_eq!((c.fighter.combo, c.fighter.combo_window), (1, 0.0));
    }

    #[test]
    fn strokes_scale_the_blow() {
        let dir = Vec2::X;
        let light = SWORD.blow(Stroke::Light { step: 2 }, dir);
        assert_eq!(
            light,
            Blow {
                damage: SWORD.damage,
                dir,
                knockback: SWORD.knockback,
                impact: SWORD.impact,
            }
        );
        let fin = SWORD.blow(Stroke::Finisher, dir);
        assert!(close(fin.damage, SWORD.damage * 1.5, 1e-4));
        assert!(close(fin.knockback, SWORD.knockback * 2.0, 1e-4));
        assert!(close(fin.impact, SWORD.impact * 1.8, 1e-4));
        let least = SWORD.blow(Stroke::Heavy { charge: 0.0 }, dir);
        let most = SWORD.blow(Stroke::Heavy { charge: 1.0 }, dir);
        assert!(close(least.damage, SWORD.damage * 1.7, 1e-4));
        assert!(close(most.damage, SWORD.damage * 2.2, 1e-4));
        assert!(close(most.knockback, SWORD.knockback * 2.5, 1e-4));
        assert!(close(most.impact, SWORD.impact * 3.0, 1e-4));
        // The finisher is wider and slower; a heavy is slower to recover.
        assert!(close(
            Stroke::Finisher.extra_arc(),
            15f32.to_radians(),
            1e-5
        ));
        assert_eq!(Stroke::Finisher.pace(), (1.25, 1.25));
        assert!(Stroke::Heavy { charge: 1.0 }.pace().1 > 1.0);
    }

    #[test]
    fn a_finisher_lands_harder_and_wider_than_a_light() {
        let g = open_room();
        let me = Vec2::new(5.5, 3.5);
        // Off to the side: outside a light's arc, inside the finisher's.
        let aside = me + bearing(57.0) * 0.95;
        let swing_at = |enemy: Vec2, finisher: bool| {
            let mut c = Combat::new();
            c.enemies.push(dummy(enemy));
            if finisher {
                c.fighter.combo = 3;
                c.fighter.combo_window = 0.2;
            }
            let mut player = me;
            let mut events = drive(&mut c, &g, &mut player, NORTH, Controls::tap(true), DT);
            events.extend(idle(&mut c, &mut player, 0.25));
            (1000.0 - c.enemies[0].health, events)
        };
        let (light, _) = swing_at(aside, false);
        assert_eq!(light, 0.0, "a light reached that far round");
        let (fin, events) = swing_at(aside, true);
        assert!(close(fin, SWORD.damage * 1.5, 1e-3), "{fin}");
        assert!(events.contains(&Event::SwingHit {
            damage: SWORD.damage * 1.5,
            stroke: Stroke::Finisher
        }));
        // Straight ahead, a light deals the weapon's damage.
        let (light, _) = swing_at(Vec2::new(5.5, 2.6), false);
        assert!(close(light, SWORD.damage, 1e-3));
    }

    #[test]
    fn holding_charges_a_heavy_and_a_short_press_is_a_light() {
        let g = open_room();
        let mut player = Vec2::new(5.5, 3.5);

        // Let go before the charge starts: a light, on the release.
        let mut c = Combat::new();
        let events = hold_attack(&mut c, &mut player, CHARGE_START - 0.1);
        assert_eq!(started(&events), 1);
        assert_eq!(c.fighter.stroke, Stroke::Light { step: 1 });
        assert_eq!(c.fighter.stamina, MAX_STAMINA - LIGHT_COST);

        // Held past it, a heavy charges and comes out on the release, paid
        // for then.
        let mut c = Combat::new();
        c.enemies.push(dummy(Vec2::new(5.5, 2.6)));
        let mut events = drive(&mut c, &g, &mut player, NORTH, press_and_hold(), DT);
        events.extend(drive(
            &mut c,
            &g,
            &mut player,
            NORTH,
            holding(),
            CHARGE_START - 0.05,
        ));
        assert_eq!(c.fighter.charge(), None, "charging too soon");
        events.extend(drive(&mut c, &g, &mut player, NORTH, holding(), 0.2));
        let charge = c.fighter.charge().expect("not charging");
        assert!(charge > 0.1 && charge < 0.5, "{charge}");
        assert_eq!(started(&events), 0);
        assert_eq!(c.fighter.stamina, MAX_STAMINA);
        events.extend(idle(&mut c, &mut player, 0.6));
        let loosed: Vec<f32> = events
            .iter()
            .filter_map(|e| match e {
                Event::HeavySwing { charge } => Some(*charge),
                _ => None,
            })
            .collect();
        assert_eq!(loosed.len(), 1);
        assert!(close(loosed[0], charge, 0.05));
        assert!(matches!(c.fighter.stroke, Stroke::Heavy { .. }));
        assert!(c.fighter.stamina <= MAX_STAMINA - HEAVY_COST + 1.0);
        let dealt = 1000.0 - c.enemies[0].health;
        let expected = SWORD.damage * (1.7 + 0.5 * loosed[0]);
        assert!(close(dealt, expected, 1e-3), "{dealt} vs {expected}");

        // Held right through, it looses itself at full charge, once.
        let mut c = Combat::new();
        let mut events = drive(&mut c, &g, &mut player, NORTH, press_and_hold(), DT);
        events.extend(drive(&mut c, &g, &mut player, NORTH, holding(), 3.0));
        assert_eq!(started(&events), 1, "holding repeated the swing");
        assert!(events.contains(&Event::HeavySwing { charge: 1.0 }));
    }

    #[test]
    fn holding_attack_with_a_melee_weapon_swings_once_and_no_more() {
        let g = open_room();
        let mut c = Combat::new();
        let mut player = Vec2::new(5.5, 3.5);
        // Held without ever going down: nothing.
        let events = drive(&mut c, &g, &mut player, NORTH, holding(), 2.0);
        assert_eq!(started(&events), 0, "held without a press swung");
        // Pressed and held a long time: the one heavy, never repeated.
        let events = hold_attack(&mut c, &mut player, 4.0);
        assert_eq!(started(&events), 1);
        // A bow still looses arrow after arrow while held.
        let mut bow = armed(WeaponKind::Bow, 5.0);
        let hall = long_hall();
        let mut events = drive(&mut bow, &hall, &mut player, NORTH, press_and_hold(), DT);
        events.extend(drive(&mut bow, &hall, &mut player, NORTH, holding(), 2.0));
        assert!(count(&events, |e| matches!(e, Event::ShotFired { .. })) >= 3);
    }

    /// Runs on with `controls` until the weapon is free, facing north, and
    /// returns the events and how many ticks it took.
    fn until_free(c: &mut Combat, player: &mut Vec2, controls: Controls) -> (Vec<Event>, u32) {
        let g = open_room();
        let mut events = Vec::new();
        let mut ticks = 0;
        while c.fighter.swing != Swing::Ready {
            events.extend(drive(c, &g, player, NORTH, controls, DT));
            ticks += 1;
            assert!(ticks < 200, "the swing never ended");
        }
        (events, ticks)
    }

    fn heavies(events: &[Event]) -> Vec<f32> {
        events
            .iter()
            .filter_map(|e| match e {
                Event::HeavySwing { charge } => Some(*charge),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn holding_in_the_chain_charges_a_heavy_instead_of_the_next_step() {
        let g = open_room();
        let mut player = Vec2::new(5.5, 3.5);
        // Straight out of the first light, and out of the second where the
        // finisher would be.
        for lights in [1, 2] {
            let mut c = Combat::new();
            for _ in 0..lights {
                click(&mut c, &mut player);
                until_free(&mut c, &mut player, Controls::default());
            }
            assert_eq!(c.fighter.combo, lights + 1);
            assert!(c.fighter.combo_window > 0.0);
            assert_eq!(
                c.fighter.stamina,
                MAX_STAMINA - f32::from(lights) * LIGHT_COST
            );
            // Topped up and kept from coming back, so the heavy's price
            // reads plainly.
            c.fighter.stamina = MAX_STAMINA;
            c.fighter.rested = 0.0;
            // Pressed in the window and held: nothing swings yet...
            let mut events = drive(&mut c, &g, &mut player, NORTH, press_and_hold(), DT);
            events.extend(drive(
                &mut c,
                &g,
                &mut player,
                NORTH,
                holding(),
                CHARGE_START + 0.2,
            ));
            assert_eq!(started(&events), 0, "after {lights}: swung on the press");
            let charge = c.fighter.charge().expect("not charging");
            assert!(charge > 0.3 && charge < 0.5, "{charge}");
            assert_eq!(c.fighter.move_scale(), BRACED_PACE);
            // ...and the release looses the same heavy as one from rest.
            let events = idle(&mut c, &mut player, DT);
            assert_eq!(events.len(), 2, "{events:?}");
            assert_eq!(events[0], Event::SwingStarted);
            assert!(close(heavies(&events)[0], charge, 0.05));
            assert!(matches!(c.fighter.stroke, Stroke::Heavy { .. }));
            assert_eq!(c.fighter.stamina, MAX_STAMINA - HEAVY_COST);
            // After it the chain starts again.
            until_free(&mut c, &mut player, Controls::default());
            assert_eq!((c.fighter.combo, c.fighter.combo_window), (1, 0.0));
            click(&mut c, &mut player);
            assert_eq!(c.fighter.stroke, Stroke::Light { step: 1 });
        }
    }

    #[test]
    fn a_click_in_the_chain_still_swings_on_the_tick_it_is_made() {
        let mut player = Vec2::new(5.5, 3.5);
        // In the window: on the click's own tick, the finisher too.
        let mut c = Combat::new();
        click(&mut c, &mut player);
        until_free(&mut c, &mut player, Controls::default());
        let events = click(&mut c, &mut player);
        assert_eq!(events, [Event::SwingStarted]);
        assert_eq!(c.fighter.swing, Swing::WindingUp { t: 0.0 });
        assert_eq!(c.fighter.stroke, Stroke::Light { step: 2 });
        until_free(&mut c, &mut player, Controls::default());
        let events = click(&mut c, &mut player);
        assert_eq!(events, [Event::SwingStarted, Event::Finisher]);

        // Made during the recovery: on the tick the weapon comes free, which
        // is when a swing left alone comes to rest.
        let mut alone = Combat::new();
        let mut clicked = Combat::new();
        click(&mut alone, &mut player);
        click(&mut clicked, &mut player);
        idle(&mut alone, &mut player, 0.2);
        idle(&mut clicked, &mut player, 0.2);
        assert!(matches!(clicked.fighter.swing, Swing::Recovering { .. }));
        idle(&mut alone, &mut player, DT);
        assert!(click(&mut clicked, &mut player).is_empty());
        while alone.fighter.swing != Swing::Ready {
            idle(&mut alone, &mut player, DT);
            let events = idle(&mut clicked, &mut player, DT);
            if alone.fighter.swing == Swing::Ready {
                assert_eq!(events, [Event::SwingStarted]);
            } else {
                assert!(events.is_empty(), "swung before the weapon was free");
            }
        }
        assert_eq!(clicked.fighter.swing, Swing::WindingUp { t: 0.0 });
        assert_eq!(clicked.fighter.stroke, Stroke::Light { step: 2 });
    }

    #[test]
    fn letting_go_of_a_chained_hold_early_swings_the_next_step() {
        let g = open_room();
        let mut player = Vec2::new(5.5, 3.5);
        let mut c = Combat::new();
        click(&mut c, &mut player);
        until_free(&mut c, &mut player, Controls::default());
        // Pressed late in the window and held past its end, but let go
        // before the charge: the second step, on the release.
        idle(&mut c, &mut player, CHAIN_WINDOW - 0.1);
        let mut events = drive(&mut c, &g, &mut player, NORTH, press_and_hold(), DT);
        events.extend(drive(&mut c, &g, &mut player, NORTH, holding(), 0.2));
        assert_eq!(started(&events), 0);
        assert_eq!(c.fighter.charge(), None);
        assert_eq!(c.fighter.move_scale(), 1.0, "slowed before charging");
        let events = idle(&mut c, &mut player, DT);
        assert_eq!(events, [Event::SwingStarted]);
        assert_eq!(c.fighter.swing, Swing::WindingUp { t: 0.0 });
        assert_eq!(c.fighter.stroke, Stroke::Light { step: 2 });
        // Paid for as a light, not a heavy (some of the first light's cost
        // may have come back during the wait).
        let s = c.fighter.stamina;
        let paid = MAX_STAMINA - 2.0 * LIGHT_COST..=MAX_STAMINA - LIGHT_COST;
        assert!(paid.contains(&s), "{s}");

        // At the third step it is the finisher.
        until_free(&mut c, &mut player, Controls::default());
        let mut events = drive(&mut c, &g, &mut player, NORTH, press_and_hold(), DT);
        events.extend(drive(&mut c, &g, &mut player, NORTH, holding(), 3.0 * DT));
        assert_eq!(started(&events), 0);
        let events = idle(&mut c, &mut player, DT);
        assert_eq!(events, [Event::SwingStarted, Event::Finisher]);

        // Pressed during the recovery and let go just after the weapon is
        // free: the next step, on the release.
        let mut c = Combat::new();
        click(&mut c, &mut player);
        idle(&mut c, &mut player, SWORD.windup + SWORD.recover - 0.1);
        drive(&mut c, &g, &mut player, NORTH, press_and_hold(), DT);
        let (events, _) = until_free(&mut c, &mut player, holding());
        assert_eq!(started(&events), 0);
        let events = drive(&mut c, &g, &mut player, NORTH, holding(), 2.0 * DT);
        assert_eq!(started(&events), 0);
        let events = idle(&mut c, &mut player, DT);
        assert_eq!(events, [Event::SwingStarted]);
        assert_eq!(c.fighter.stroke, Stroke::Light { step: 2 });
    }

    #[test]
    fn a_chained_heavy_without_the_stamina_is_the_next_step() {
        let mut player = Vec2::new(5.5, 3.5);
        let mut c = Combat::new();
        click(&mut c, &mut player);
        until_free(&mut c, &mut player, Controls::default());
        c.fighter.stamina = LIGHT_COST - 1.0;
        c.fighter.rested = 0.0;
        let events = hold_attack(&mut c, &mut player, 0.6);
        assert_eq!(events, [Event::OutOfStamina, Event::SwingStarted]);
        assert_eq!(c.fighter.stroke, Stroke::Light { step: 2 });
        // It costs a light, here all that was left.
        assert_eq!(c.fighter.stamina, 0.0);

        // Where the finisher would be, with the stamina for it but not for
        // the heavy: the finisher.
        until_free(&mut c, &mut player, Controls::default());
        c.fighter.stamina = FINISHER_COST + 2.0;
        c.fighter.rested = 0.0;
        let events = hold_attack(&mut c, &mut player, 0.6);
        assert_eq!(
            events,
            [Event::OutOfStamina, Event::SwingStarted, Event::Finisher]
        );
        assert_eq!(c.fighter.stroke, Stroke::Finisher);
    }

    #[test]
    fn holding_through_a_recovery_charges_as_soon_as_the_weapon_is_free() {
        let g = open_room();
        let mut player = Vec2::new(5.5, 3.5);
        // Pressed again early in the windup (longer ago than a click is
        // kept) and held right through.
        let mut c = Combat::new();
        click(&mut c, &mut player);
        idle(&mut c, &mut player, DT);
        drive(&mut c, &g, &mut player, NORTH, press_and_hold(), DT);
        let (events, ticks) = until_free(&mut c, &mut player, holding());
        assert_eq!(started(&events), 0);
        assert!(ticks as f32 * DT > PRESS_BUFFER.max(CHARGE_START));
        // Charging at once, from nothing: the time held during the swing
        // counts towards the start of the charge, not its level (so the
        // weapon eases back from rest, as from a fresh press).
        assert_eq!(c.fighter.held, Some(CHARGE_START));
        assert_eq!(c.fighter.charge(), Some(0.0));
        assert_eq!(c.fighter.move_scale(), BRACED_PACE);
        let to_fill = CHARGE_FULL - CHARGE_START;
        let events = drive(&mut c, &g, &mut player, NORTH, holding(), to_fill - 0.1);
        assert_eq!(started(&events), 0);
        let charge = c.fighter.charge().unwrap();
        assert!(charge > 0.7 && charge < 0.9, "{charge}");
        // Held on, it looses itself at full charge, once.
        let events = drive(&mut c, &g, &mut player, NORTH, holding(), 0.1);
        assert_eq!(started(&events), 1);
        assert_eq!(heavies(&events), [1.0]);
        let events = drive(&mut c, &g, &mut player, NORTH, holding(), 1.0);
        assert_eq!(started(&events), 0);

        // Pressed late in the recovery: the time it was held counts, and
        // the charge starts that much sooner than from a fresh press.
        let mut c = Combat::new();
        click(&mut c, &mut player);
        idle(&mut c, &mut player, SWORD.windup + SWORD.recover - 0.1);
        drive(&mut c, &g, &mut player, NORTH, press_and_hold(), DT);
        let (_, ticks) = until_free(&mut c, &mut player, holding());
        let held = c.fighter.held.expect("the held press was lost");
        assert!(close(held, ticks as f32 * DT, 1e-4), "{held}");
        assert!(held > 0.05 && held < CHARGE_START);
        assert_eq!(c.fighter.charge(), None);
        let mut more = 0;
        while c.fighter.charge().is_none() {
            drive(&mut c, &g, &mut player, NORTH, holding(), DT);
            more += 1;
            assert!(more < 60);
        }
        assert!(close(held + more as f32 * DT, CHARGE_START, DT + 1e-4));
    }

    #[test]
    fn the_guard_and_a_dodge_drop_a_chained_charge() {
        let g = open_room();
        let mut player = Vec2::new(5.5, 3.5);
        let guard_holding = Controls {
            guard: true,
            ..holding()
        };
        let dodge_holding = Controls {
            dodge: true,
            ..holding()
        };
        // Charging out of the chain, then the guard or a dodge: the charge
        // is gone, and letting go then swings nothing.
        for drop in [guard_holding, dodge_holding] {
            let mut c = Combat::new();
            click(&mut c, &mut player);
            until_free(&mut c, &mut player, Controls::default());
            drive(&mut c, &g, &mut player, NORTH, press_and_hold(), DT);
            drive(
                &mut c,
                &g,
                &mut player,
                NORTH,
                holding(),
                CHARGE_START + 0.1,
            );
            assert!(c.fighter.charge().is_some());
            drive(&mut c, &g, &mut player, NORTH, drop, DT);
            assert_eq!(c.fighter.charge(), None);
            let events = idle(&mut c, &mut player, 0.5);
            assert_eq!(started(&events), 0);
        }

        // A press held into the recovery is dropped by a dodge that cuts it
        // short: still held afterwards, nothing charges or swings.
        let mut c = Combat::new();
        click(&mut c, &mut player);
        idle(&mut c, &mut player, SWORD.windup + DT);
        drive(&mut c, &g, &mut player, NORTH, press_and_hold(), DT);
        let events = drive(&mut c, &g, &mut player, NORTH, dodge_holding, DT);
        assert!(events.contains(&Event::DodgeStarted));
        let mut events = drive(&mut c, &g, &mut player, NORTH, holding(), 1.0);
        assert_eq!(c.fighter.charge(), None);
        events.extend(idle(&mut c, &mut player, 0.5));
        assert_eq!(started(&events), 0);

        // Held into the recovery under a raised guard, it is what attacking
        // from the guard is: a light the moment the weapon is free.
        let mut c = Combat::new();
        click(&mut c, &mut player);
        idle(&mut c, &mut player, SWORD.windup + SWORD.recover - 0.2);
        let mut events = drive(&mut c, &g, &mut player, NORTH, press_and_hold(), DT);
        events.extend(drive(&mut c, &g, &mut player, NORTH, guard_holding, 0.25));
        assert_eq!(started(&events), 1);
        assert!(matches!(c.fighter.swing, Swing::WindingUp { .. }));
        assert_eq!(c.fighter.stroke, Stroke::Light { step: 2 });
        assert_eq!(c.fighter.held, None);
    }

    #[test]
    fn swinging_charging_and_guarding_slow_the_player() {
        let mut f = Fighter::default();
        assert_eq!(f.move_scale(), 1.0);
        let (_, recover) = f.swing_times();
        f.swing = Swing::WindingUp { t: 0.05 };
        assert_eq!(f.move_scale(), SWING_PACE);
        f.swing = Swing::Recovering { t: recover * 0.3 };
        assert_eq!(f.move_scale(), SWING_PACE);
        f.swing = Swing::Recovering { t: recover * 0.7 };
        assert_eq!(f.move_scale(), 1.0);
        f.swing = Swing::Ready;
        f.held = Some(CHARGE_START - 0.1);
        assert_eq!(f.move_scale(), 1.0, "a press not yet charging");
        f.held = Some(CHARGE_START + 0.1);
        assert_eq!(f.move_scale(), BRACED_PACE);
        f.held = None;
        f.stance = Stance::Guarding { t: 0.5 };
        assert_eq!(f.move_scale(), BRACED_PACE);
        f.stance = Stance::Dodging {
            t: 0.1,
            dir: Vec2::X,
        };
        assert_eq!(f.move_scale(), 0.0);
        assert_eq!((SWING_PACE, BRACED_PACE), (0.7, 0.5));
    }

    #[test]
    fn drawing_and_casting_slow_the_player_until_the_recovery_ends() {
        for kind in [WeaponKind::Bow, WeaponKind::Staff, WeaponKind::Wand] {
            let mut f = Fighter {
                weapon: Weapon::of(kind, 5.0),
                ..Fighter::default()
            };
            assert_eq!(f.move_scale(), 1.0, "{kind:?} at rest");
            assert!(f.can_sprint());
            let (windup, recover) = f.swing_times();
            let slowed = [
                Swing::WindingUp { t: 0.0 },
                Swing::WindingUp { t: windup * 0.9 },
                Swing::Recovering { t: 0.0 },
                Swing::Recovering { t: recover * 0.5 },
                Swing::Recovering { t: recover * 0.95 },
            ];
            for swing in slowed {
                f.swing = swing;
                assert_eq!(f.move_scale(), SHOT_PACE, "{kind:?} {swing:?}");
                assert!(!f.can_sprint(), "{kind:?} sprints in {swing:?}");
            }
            f.swing = Swing::Ready;
            assert_eq!(f.move_scale(), 1.0);
            // A dodge still carries them at its own pace.
            f.stance = Stance::Dodging {
                t: 0.1,
                dir: Vec2::X,
            };
            assert_eq!(f.move_scale(), 0.0);
        }
        assert_eq!(SHOT_PACE, 0.55);
    }

    #[test]
    fn held_attack_with_a_bow_or_staff_keeps_the_player_slowed_and_letting_go_frees_them() {
        let g = open_room();
        for kind in [WeaponKind::Bow, WeaponKind::Staff, WeaponKind::Wand] {
            let mut c = armed(kind, 5.0);
            c.fighter.max_mana = 1000.0;
            c.fighter.mana = 1000.0;
            let mut player = Vec2::new(5.5, 3.5);
            drive(&mut c, &g, &mut player, NORTH, press_and_hold(), DT);
            // Shot after shot, every tick of it is at the shooting pace: the
            // next draw starts the tick the last recovery ends.
            for _ in 0..(3.0 / DT) as u32 {
                assert_eq!(c.fighter.move_scale(), SHOT_PACE, "{kind:?}");
                assert!(!c.fighter.can_sprint());
                drive(&mut c, &g, &mut player, NORTH, holding(), DT);
            }
            // Let go: full pace once the shot in hand has been loosed and
            // recovered from, and not a tick later.
            let (windup, recover) = c.fighter.swing_times();
            let mut ticks = 0;
            while c.fighter.move_scale() < 1.0 {
                drive(&mut c, &g, &mut player, NORTH, Controls::default(), DT);
                ticks += 1;
                assert!(ticks as f32 * DT <= windup + recover + 2.0 * DT, "{kind:?}");
            }
            assert_eq!(c.fighter.swing, Swing::Ready);
            assert!(c.fighter.can_sprint());
        }
        // Melee keeps its own paces.
        let mut c = Combat::new();
        let mut player = Vec2::new(5.5, 3.5);
        click(&mut c, &mut player);
        assert_eq!(c.fighter.move_scale(), SWING_PACE);
    }

    #[test]
    fn backing_off_while_shooting_is_slower_than_any_enemy_walks() {
        // Walking, the player outpaces a skeleton; shooting as they back
        // away, they are slower than every enemy there is.
        let skeleton = EnemyKind::Skeleton.base().speed;
        assert!(player::WALK_SPEED > skeleton);
        for kind in EnemyKind::ALL {
            let speed = kind.base().speed;
            assert!(
                player::WALK_SPEED * SHOT_PACE < speed,
                "{kind:?} at {speed}"
            );
        }
    }

    #[test]
    fn an_arrow_costs_stamina_as_the_draw_starts_and_is_never_refused() {
        let g = open_room();
        let mut c = armed(WeaponKind::Bow, 5.0);
        let mut player = Vec2::new(5.5, 3.5);
        let events = drive(&mut c, &g, &mut player, NORTH, Controls::tap(true), DT);
        assert_eq!(events, [Event::SwingStarted]);
        assert_eq!(c.fighter.stamina, MAX_STAMINA - ARROW_COST);
        assert_eq!(c.fighter.rested, 0.0);
        assert!(!c.fighter.winded);
        let windup = c.fighter.weapon.windup;
        assert_eq!(c.fighter.swing_times().0, windup);
        idle(&mut c, &mut player, 1.0);

        // Short of the cost, it is drawn and loosed all the same, and takes
        // what is left; but a winded arm draws slowly, and the bar says so.
        let loosed = |events: &[Event]| {
            count(events, |e| {
                *e == Event::ShotFired {
                    kind: ShotKind::Arrow,
                }
            })
        };
        for left in [ARROW_COST - 2.0, 0.0] {
            c.fighter.stamina = left;
            let mut events = drive(&mut c, &g, &mut player, NORTH, Controls::tap(true), DT);
            assert_eq!(
                events,
                [Event::OutOfStamina, Event::SwingStarted],
                "on {left}"
            );
            assert_eq!(c.fighter.stamina, 0.0);
            assert!(c.fighter.winded);
            assert_eq!(c.fighter.swing_times().0, windup * WINDED_DRAW);
            events.extend(idle(&mut c, &mut player, windup + 0.1));
            assert_eq!(loosed(&events), 0, "on {left}: loosed as if rested");
            events.extend(idle(&mut c, &mut player, windup * (WINDED_DRAW - 1.0)));
            assert_eq!(loosed(&events), 1, "on {left}");
            idle(&mut c, &mut player, 0.5);
        }
        // Rested again, it draws as quickly as ever.
        c.fighter.stamina = MAX_STAMINA;
        drive(&mut c, &g, &mut player, NORTH, Controls::tap(true), DT);
        assert!(!c.fighter.winded);
        assert_eq!(c.fighter.swing_times().0, windup);
        idle(&mut c, &mut player, 1.0);

        // Staves and wands cost mana and no stamina.
        for kind in [WeaponKind::Staff, WeaponKind::Wand] {
            let mut c = armed(kind, 5.0);
            let mana = c.fighter.mana;
            drive(&mut c, &g, &mut player, NORTH, Controls::tap(true), DT);
            assert!(matches!(c.fighter.swing, Swing::WindingUp { .. }));
            assert_eq!(c.fighter.stamina, MAX_STAMINA, "{kind:?}");
            assert_eq!(c.fighter.mana, mana - c.fighter.weapon.mana_cost);
        }
    }

    #[test]
    fn a_held_bow_empties_the_bar_and_keeps_it_empty() {
        let g = open_room();
        let mut c = armed(WeaponKind::Bow, 5.0);
        let mut player = Vec2::new(5.5, 3.5);
        let mut events = drive(&mut c, &g, &mut player, NORTH, press_and_hold(), DT);
        // Hold until the bar is empty, then for as long again.
        let mut ticks = 1;
        while c.fighter.stamina > 0.0 {
            events.extend(drive(&mut c, &g, &mut player, NORTH, holding(), DT));
            ticks += 1;
            assert!(ticks < 6000, "the bar never emptied");
        }
        let drawn = started(&events);
        assert_eq!(drawn, (MAX_STAMINA / ARROW_COST).ceil() as usize);
        // Every arrow was paid for in full until the last, and nothing came
        // back between them.
        assert!(c.fighter.stamina == 0.0);
        let mut more = Vec::new();
        for _ in 0..ticks {
            more.extend(drive(&mut c, &g, &mut player, NORTH, holding(), DT));
            assert_eq!(c.fighter.stamina, 0.0, "came back while held");
        }
        // It kept shooting, each arrow drawn at a winded arm's pace: over
        // as long again, clearly fewer than with a full bar.
        let slow = started(&more);
        assert!(
            slow >= drawn / 2 && slow < drawn - 2,
            "{slow} after {drawn}"
        );
        assert_eq!(count(&more, |e| *e == Event::OutOfStamina), slow);
        // With nothing left, there is no dodge out of the next recovery.
        while !matches!(c.fighter.swing, Swing::Recovering { .. }) {
            drive(&mut c, &g, &mut player, NORTH, holding(), DT);
        }
        let out = Controls {
            attack_held: true,
            ..dodge(Vec2::X)
        };
        let tried = drive(&mut c, &g, &mut player, NORTH, out, DT);
        assert!(tried.contains(&Event::OutOfStamina));
        assert!(!matches!(c.fighter.stance, Stance::Dodging { .. }));
        // Let go, and it comes back once the last shot is done and rested.
        let (windup, recover) = c.fighter.swing_times();
        idle(&mut c, &mut player, windup + recover + STAMINA_DELAY + 0.5);
        assert!(c.fighter.stamina > 0.0);
    }

    #[test]
    fn a_dozen_arrows_empty_a_starting_ranger() {
        let ranger = crate::items::Character::new("Test", crate::items::Class::Ranger);
        let stamina = crate::derived::max_stamina(&ranger);
        let arrows = (stamina / ARROW_COST).ceil();
        assert!((11.0..=13.0).contains(&arrows), "{arrows} from {stamina}");
        // A Ranger's held bow is never at rest long enough for the bar to
        // start coming back, even before the rule that a draw is no rest.
        let deft = crate::derived::Derived::of(&ranger.attributes());
        let bow = deft.weapon(Weapon::of(WeaponKind::Bow, 5.0));
        assert!(bow.windup + bow.recover < STAMINA_DELAY);
    }

    #[test]
    fn a_dodge_dashes_its_distance_along_the_keys_or_straight_back() {
        let g = open_room();
        let mut c = Combat::new();
        let start = Vec2::new(2.5, 3.5);
        let mut player = start;
        let events = drive(&mut c, &g, &mut player, NORTH, dodge(Vec2::X), DT);
        assert_eq!(events, [Event::DodgeStarted]);
        assert_eq!(c.fighter.stamina, MAX_STAMINA - DODGE_COST);
        let mut dashed = c.fighter.dashed;
        for _ in 0..30 {
            idle(&mut c, &mut player, DT);
            dashed += c.fighter.dashed;
        }
        assert!(close(player.x - start.x, DODGE_DISTANCE, 0.02), "{player}");
        assert!(close(player.y, start.y, 1e-4));
        assert!((dashed - (player - start)).length() < 1e-4);
        assert_eq!(c.fighter.stance, Stance::Open);

        // No keys: straight back from the facing.
        let mut c = Combat::new();
        let mut player = Vec2::new(5.5, 1.6);
        drive(&mut c, &g, &mut player, NORTH, dodge(Vec2::ZERO), DT);
        idle(&mut c, &mut player, 0.5);
        assert!(close(player.y - 1.6, DODGE_DISTANCE, 0.02), "{player}");
    }

    #[test]
    fn a_dodge_stops_at_a_wall() {
        let g = open_room();
        let mut c = Combat::new();
        let mut player = Vec2::new(10.0, 3.5);
        drive(&mut c, &g, &mut player, NORTH, dodge(Vec2::X), DT);
        idle(&mut c, &mut player, 0.5);
        assert!(!collision::overlaps_wall(&g, player, player::RADIUS));
        assert!(player.x > 10.6 && player.x < 11.0, "{player}");
    }

    #[test]
    fn a_dodge_passes_through_blows_early_on_and_takes_a_breath_after() {
        let g = open_room();
        let mut c = Combat::new();
        let mut player = Vec2::new(2.5, 3.5);
        drive(&mut c, &g, &mut player, NORTH, dodge(Vec2::X), DT);
        let mut events = Vec::new();
        let outcome = c.fighter.receive(10.0, NORTH, NORTH, &mut events);
        assert_eq!(outcome, Outcome::Dodged);
        assert_eq!(events, [Event::Evaded]);
        assert_eq!(c.fighter.health, PLAYER_MAX_HEALTH);
        // Still safe at 0.2 s in; not after.
        idle(&mut c, &mut player, DODGE_INVULNERABLE - 2.0 * DT);
        assert!(c.fighter.is_invulnerable());
        idle(&mut c, &mut player, 2.0 * DT);
        assert!(!c.fighter.is_invulnerable());
        assert!(matches!(c.fighter.stance, Stance::Dodging { .. }));
        let outcome = c.fighter.receive(10.0, NORTH, NORTH, &mut events);
        assert_eq!(outcome, Outcome::Hit);

        // Straight after it ends, another is refused; a moment later it goes.
        while c.fighter.stance != Stance::Open {
            idle(&mut c, &mut player, DT);
        }
        c.fighter.stamina = MAX_STAMINA;
        let events = drive(&mut c, &g, &mut player, NORTH, dodge(Vec2::X), DT);
        assert!(events.is_empty(), "{events:?}");
        idle(&mut c, &mut player, DODGE_COOLDOWN);
        let events = drive(&mut c, &g, &mut player, NORTH, dodge(Vec2::NEG_X), DT);
        assert_eq!(events, [Event::DodgeStarted]);
    }

    #[test]
    fn a_dodge_waits_out_a_windup_but_cuts_a_recovery_and_a_charge_short() {
        let g = open_room();
        let mut player = Vec2::new(5.5, 3.5);
        let mut c = Combat::new();
        click(&mut c, &mut player);
        assert!(matches!(c.fighter.swing, Swing::WindingUp { .. }));
        let events = drive(&mut c, &g, &mut player, NORTH, dodge(Vec2::X), DT);
        assert!(!events.contains(&Event::DodgeStarted));
        idle(&mut c, &mut player, SWORD.windup);
        assert!(matches!(c.fighter.swing, Swing::Recovering { .. }));
        let events = drive(&mut c, &g, &mut player, NORTH, dodge(Vec2::X), DT);
        assert!(events.contains(&Event::DodgeStarted));
        assert_eq!(c.fighter.swing, Swing::Ready);

        // A charge is dropped, and letting go then swings nothing.
        let mut c = Combat::new();
        drive(&mut c, &g, &mut player, NORTH, press_and_hold(), DT);
        drive(
            &mut c,
            &g,
            &mut player,
            NORTH,
            holding(),
            CHARGE_START + 0.1,
        );
        assert!(c.fighter.charge().is_some());
        let dodge_holding = Controls {
            dodge: true,
            ..holding()
        };
        drive(&mut c, &g, &mut player, NORTH, dodge_holding, DT);
        assert_eq!(c.fighter.charge(), None);
        let events = idle(&mut c, &mut player, 0.5);
        assert_eq!(started(&events), 0);

        // From a raised guard it goes too.
        let mut c = Combat::new();
        drive(&mut c, &g, &mut player, NORTH, guard(), 0.2);
        let events = drive(&mut c, &g, &mut player, NORTH, dodge(Vec2::X), DT);
        assert!(events.contains(&Event::DodgeStarted));
    }

    /// A fighter whose guard has been up `t` seconds.
    fn guarding(t: f32) -> Fighter {
        Fighter {
            stance: Stance::Guarding { t },
            ..Fighter::default()
        }
    }

    /// The unit vector `degrees` round from north, towards the east.
    fn bearing(degrees: f32) -> Vec2 {
        let r = degrees.to_radians();
        Vec2::new(r.sin(), -r.cos())
    }

    #[test]
    fn the_guard_holds_blows_from_in_front_and_not_from_the_side() {
        for (degrees, outcome) in [
            (0.0, Outcome::Blocked),
            (55.0, Outcome::Blocked),
            (-55.0, Outcome::Blocked),
            (65.0, Outcome::Hit),
            (-65.0, Outcome::Hit),
            (180.0, Outcome::Hit),
        ] {
            let mut f = guarding(1.0);
            let mut events = Vec::new();
            assert_eq!(
                f.receive(10.0, bearing(degrees), NORTH, &mut events),
                outcome,
                "{degrees} degrees"
            );
        }
        // The arc turns with the player.
        let mut f = guarding(1.0);
        let mut events = Vec::new();
        assert_eq!(
            f.receive(10.0, Vec2::X, Vec2::X, &mut events),
            Outcome::Blocked
        );
    }

    #[test]
    fn a_block_lets_through_a_share_and_costs_stamina() {
        for (share, bare, shield) in [
            (WEAPON_BLOCK, false, false),
            (SHIELD_BLOCK, false, true),
            (SHIELD_BLOCK, true, true),
            (BARE_BLOCK, true, false),
        ] {
            assert_eq!(block_share(bare, shield), share);
            let mut f = Fighter {
                block_share: share,
                ..guarding(1.0)
            };
            let mut events = Vec::new();
            assert_eq!(f.receive(10.0, NORTH, NORTH, &mut events), Outcome::Blocked);
            assert!(close(f.health, PLAYER_MAX_HEALTH - 10.0 * share, 1e-4));
            assert_eq!(
                events,
                [Event::Blocked {
                    damage: 10.0 * share
                }]
            );
            assert!(close(f.stamina, MAX_STAMINA - 10.0 * BLOCK_COST, 1e-4));
            assert_eq!(f.rested, 0.0);
            assert_eq!(f.recoil, Some((Outcome::Blocked, 0.0)));
        }
        assert_eq!((WEAPON_BLOCK, SHIELD_BLOCK, BARE_BLOCK), (0.3, 0.1, 0.6));
        // A light blow still costs the least a block can.
        let mut f = guarding(1.0);
        f.receive(2.0, NORTH, NORTH, &mut Vec::new());
        assert!(close(f.stamina, MAX_STAMINA - BLOCK_COST_MIN, 1e-4));
    }

    #[test]
    fn a_blow_too_heavy_to_hold_breaks_the_guard() {
        let g = open_room();
        let mut c = Combat::new();
        let mut player = Vec2::new(5.5, 3.5);
        c.fighter.stance = Stance::Guarding { t: 1.0 };
        c.fighter.stamina = 10.0;
        let mut events = Vec::new();
        let outcome = c.fighter.receive(20.0, NORTH, NORTH, &mut events);
        assert_eq!(outcome, Outcome::Hit);
        assert_eq!(
            events,
            [Event::GuardBroken, Event::PlayerHit { damage: 20.0 }]
        );
        assert_eq!(c.fighter.health, PLAYER_MAX_HEALTH - 20.0);
        assert_eq!(c.fighter.stamina, 0.0);
        assert!(matches!(c.fighter.stance, Stance::Broken { .. }));
        // Nothing can be done until it passes: no swing, guard or dodge.
        c.fighter.stamina = MAX_STAMINA;
        let everything = Controls {
            attack_pressed: true,
            guard: true,
            dodge: true,
            ..Controls::default()
        };
        let events = drive(
            &mut c,
            &g,
            &mut player,
            NORTH,
            everything,
            GUARD_BREAK_TIME - 0.05,
        );
        assert!(events.is_empty(), "{events:?}");
        assert!(matches!(c.fighter.stance, Stance::Broken { .. }));
        idle(&mut c, &mut player, 0.1);
        assert_eq!(c.fighter.stance, Stance::Open);
        drive(&mut c, &g, &mut player, NORTH, guard(), DT);
        assert!(matches!(c.fighter.stance, Stance::Guarding { .. }));
    }

    #[test]
    fn a_blow_just_as_the_guard_goes_up_is_parried() {
        let g = open_room();
        let mut c = Combat::new();
        let mut player = Vec2::new(5.5, 3.5);
        drive(&mut c, &g, &mut player, NORTH, guard(), PARRY_WINDOW - 0.03);
        let mut events = Vec::new();
        let outcome = c.fighter.receive(10.0, NORTH, NORTH, &mut events);
        assert_eq!(outcome, Outcome::Parried);
        assert_eq!(events, [Event::Parried]);
        assert_eq!(c.fighter.health, PLAYER_MAX_HEALTH);
        assert_eq!(c.fighter.stamina, MAX_STAMINA, "a parry is free");
        assert_eq!(c.fighter.recoil, Some((Outcome::Parried, 0.0)));
        // A moment later it is only a block.
        drive(&mut c, &g, &mut player, NORTH, guard(), 0.1);
        let outcome = c.fighter.receive(10.0, NORTH, NORTH, &mut events);
        assert_eq!(outcome, Outcome::Blocked);
        // From the side, even a fresh guard does not parry.
        let mut f = guarding(0.0);
        assert_eq!(f.receive(10.0, Vec2::X, NORTH, &mut events), Outcome::Hit);
    }

    /// A skeleton in the player's face, about to start a blow, and the
    /// player looking at it.
    fn duel() -> (Combat, Vec2) {
        let mut c = with_enemy(EnemyKind::Skeleton, Vec2::new(5.5, 2.6));
        c.enemies[0].mind = Mind::Chasing;
        (c, Vec2::new(5.5, 3.4))
    }

    #[test]
    fn a_guard_raised_as_the_blow_falls_parries_it_and_staggers_the_attacker() {
        let g = open_room();
        let windup = EnemyKind::Skeleton.base().windup;
        let (mut c, mut player) = duel();
        // Stand open until just before the blow lands, then raise the guard.
        let lead = PARRY_WINDOW - 0.06;
        let mut events = idle(&mut c, &mut player, windup - lead);
        assert!(c.enemies[0].committed(), "its blow is on the way down");
        events.extend(drive(&mut c, &g, &mut player, NORTH, guard(), lead + 0.1));
        // It committed, came down, was turned aside, and reels for it.
        let at = |f: fn(&Event) -> bool| events.iter().position(f);
        let committed = at(|e| matches!(e, Event::EnemyCommitted { .. })).unwrap();
        let blow = at(|e| matches!(e, Event::EnemyBlow { reached: true, .. })).unwrap();
        let parried = at(|e| *e == Event::Parried).unwrap();
        let reeling = at(|e| matches!(e, Event::EnemyStaggered { .. })).unwrap();
        assert!(committed < blow && blow < parried && parried < reeling);
        assert_eq!(
            count(&events, |e| matches!(e, Event::EnemyCommitted { .. })),
            1
        );
        assert!(c.enemies[0].is_staggered());
        assert_eq!(c.fighter.health, PLAYER_MAX_HEALTH);
        assert!(!events.iter().any(|e| matches!(e, Event::PlayerHit { .. })));

        // The same guard raised early is only a block: some of it gets
        // through, and the skeleton is not thrown.
        let (mut c, mut player) = duel();
        let events = drive(&mut c, &g, &mut player, NORTH, guard(), windup + 0.1);
        assert!(events.iter().any(|e| matches!(e, Event::Blocked { .. })));
        assert!(!c.enemies[0].is_staggered());
        assert!(c.fighter.health < PLAYER_MAX_HEALTH);
    }

    #[test]
    fn a_dash_as_the_blow_falls_takes_the_player_clear_of_it() {
        let g = open_room();
        let windup = EnemyKind::Skeleton.base().windup;
        for dir in [Vec2::Y, Vec2::X, Vec2::NEG_X] {
            let (mut c, mut player) = duel();
            let mut events = idle(&mut c, &mut player, windup - 0.1);
            events.extend(drive(&mut c, &g, &mut player, NORTH, dodge(dir), DT));
            events.extend(idle(&mut c, &mut player, 0.3));
            assert!(
                events.iter().any(|e| matches!(e, Event::EnemyBlow { .. })),
                "{dir}: the blow never came"
            );
            assert_eq!(c.fighter.health, PLAYER_MAX_HEALTH, "{dir}");
        }
        // Standing still, the same blow lands.
        let (mut c, mut player) = duel();
        idle(&mut c, &mut player, windup + 0.2);
        assert!(c.fighter.health < PLAYER_MAX_HEALTH);
    }

    #[test]
    fn blows_on_a_reeling_enemy_do_not_drive_it_out_of_reach() {
        let g = open_room();
        let mut c = with_enemy(EnemyKind::Skeleton, Vec2::new(5.5, 2.5));
        c.enemies[0].health = 1000.0;
        let blow = Blow {
            damage: 1.0,
            dir: NORTH,
            knockback: 0.3,
            impact: 100.0,
        };
        let mut events = Vec::new();
        // The blow that breaks its poise throws it back in full.
        strike(&g, &mut c.enemies[0], blow, &mut events);
        assert!(c.enemies[0].is_staggered());
        let mut far = Vec2::new(5.5, 6.0);
        idle(&mut c, &mut far, KNOCK_TIME + 0.05);
        let thrown = 2.5 - c.enemies[0].pos.y;
        assert!(close(thrown, 0.3, 0.01), "{thrown}");
        // The next, while it reels, only nudges it.
        let before = c.enemies[0].pos.y;
        strike(&g, &mut c.enemies[0], blow, &mut events);
        idle(&mut c, &mut far, KNOCK_TIME + 0.05);
        let nudged = before - c.enemies[0].pos.y;
        assert!(close(nudged, 0.3 * STEADY_KNOCKBACK, 0.01), "{nudged}");
    }

    #[test]
    fn every_way_a_blow_can_turn_out() {
        let hit = Fighter::default().receive(5.0, NORTH, NORTH, &mut Vec::new());
        let blocked = guarding(1.0).receive(5.0, NORTH, NORTH, &mut Vec::new());
        let parried = guarding(0.05).receive(5.0, NORTH, NORTH, &mut Vec::new());
        let dodged = Fighter {
            stance: Stance::Dodging {
                t: 0.05,
                dir: Vec2::X,
            },
            ..Fighter::default()
        }
        .receive(5.0, NORTH, NORTH, &mut Vec::new());
        assert_eq!(
            [hit, blocked, parried, dodged],
            [
                Outcome::Hit,
                Outcome::Blocked,
                Outcome::Parried,
                Outcome::Dodged
            ]
        );
    }

    #[test]
    fn the_guard_goes_up_only_with_a_melee_weapon_and_not_mid_windup() {
        let g = open_room();
        let mut player = Vec2::new(5.5, 3.5);
        let mut c = Combat::new();
        click(&mut c, &mut player);
        drive(&mut c, &g, &mut player, NORTH, guard(), DT);
        assert_eq!(c.fighter.stance, Stance::Open, "guarded mid-windup");
        // Once the blow is out it can come up, the recovery running on.
        drive(
            &mut c,
            &g,
            &mut player,
            NORTH,
            guard(),
            SWORD.windup + 2.0 * DT,
        );
        assert!(matches!(c.fighter.stance, Stance::Guarding { .. }));
        assert!(matches!(c.fighter.swing, Swing::Recovering { .. }));
        // Letting go lowers it.
        idle(&mut c, &mut player, DT);
        assert_eq!(c.fighter.stance, Stance::Open);

        // Bows and staves have no guard.
        let mut bow = armed(WeaponKind::Bow, 5.0);
        drive(&mut bow, &g, &mut player, NORTH, guard(), 0.5);
        assert_eq!(bow.fighter.stance, Stance::Open);
    }

    #[test]
    fn attacking_from_the_guard_drops_it_and_swings_at_once() {
        let g = open_room();
        let mut player = Vec2::new(5.5, 3.5);
        let mut c = Combat::new();
        drive(&mut c, &g, &mut player, NORTH, guard(), 0.5);
        let strike = Controls {
            guard: true,
            ..press_and_hold()
        };
        let events = drive(&mut c, &g, &mut player, NORTH, strike, DT);
        assert_eq!(started(&events), 1);
        assert_eq!(c.fighter.stance, Stance::Open);
        assert_eq!(c.fighter.stroke, Stroke::Light { step: 1 });

        // Raising the guard lets go of a charge.
        let mut c = Combat::new();
        drive(&mut c, &g, &mut player, NORTH, press_and_hold(), DT);
        drive(
            &mut c,
            &g,
            &mut player,
            NORTH,
            holding(),
            CHARGE_START + 0.1,
        );
        assert!(c.fighter.charge().is_some());
        let guard_holding = Controls {
            guard: true,
            ..holding()
        };
        drive(&mut c, &g, &mut player, NORTH, guard_holding, DT);
        assert_eq!(c.fighter.charge(), None);
        let events = idle(&mut c, &mut player, 0.5);
        assert_eq!(started(&events), 0);
    }

    #[test]
    fn a_skeleton_s_blow_on_the_guard_is_blocked() {
        let g = open_room();
        let mut c = with_enemy(EnemyKind::Skeleton, Vec2::new(5.5, 2.7));
        c.enemies[0].mind = Mind::Chasing;
        let mut player = Vec2::new(5.5, 3.5);
        let events = drive(&mut c, &g, &mut player, NORTH, guard(), 1.0);
        let blocked: Vec<f32> = events
            .iter()
            .filter_map(|e| match e {
                Event::Blocked { damage } => Some(*damage),
                _ => None,
            })
            .collect();
        assert!(!blocked.is_empty(), "{events:?}");
        let expected = EnemyKind::Skeleton.base().damage * WEAPON_BLOCK;
        assert!(close(blocked[0], expected, 1e-4));
        assert_eq!(count(&events, |e| matches!(e, Event::PlayerHit { .. })), 0);
    }

    // ----- enemies with weapons ---------------------------------------------

    /// A skeleton carrying `weapon` at `pos`, already after the player.
    fn skeleton_with(weapon: WeaponKind, pos: Vec2) -> Combat {
        let mut c = Combat::new();
        let mut e = Enemy::new(EnemyKind::Skeleton, false, 1, pos).wielding(weapon);
        e.mind = Mind::Chasing;
        c.enemies.push(e);
        c
    }

    fn shots_loosed(events: &[Event]) -> usize {
        count(events, |e| matches!(e, Event::EnemyShot { .. }))
    }

    fn hits(events: &[Event]) -> Vec<f32> {
        events
            .iter()
            .filter_map(|e| match e {
                Event::PlayerHit { damage } => Some(*damage),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn only_skeletons_take_up_weapons_and_each_changes_the_fight() {
        let bare = EnemyKind::Skeleton.base();
        for weapon in WeaponKind::ALL {
            let e = Enemy::new(EnemyKind::Skeleton, false, 1, Vec2::ZERO).wielding(weapon);
            assert_eq!(e.weapon, Some(weapon));
            assert_eq!(e.stats, Arms::of(weapon).apply(bare));
            // Health, speed, size and footing are the skeleton's own.
            assert_eq!(
                (
                    e.stats.max_health,
                    e.stats.speed,
                    e.stats.radius,
                    e.stats.poise
                ),
                (bare.max_health, bare.speed, bare.radius, bare.poise)
            );
            // A weapon is never a handicap in the hand: it reaches further
            // or it shoots.
            assert!(
                e.volley().is_some() || e.stats.reach > bare.reach,
                "{weapon:?}"
            );
            // Armed once: a second weapon does not stack on the first.
            assert_eq!(e.clone().wielding(WeaponKind::Greataxe), e);
            for kind in [
                EnemyKind::Ghoul,
                EnemyKind::Bloat,
                EnemyKind::Brute,
                EnemyKind::Lord,
            ] {
                let other = Enemy::new(kind, false, 1, Vec2::ZERO);
                assert_eq!(other.clone().wielding(weapon), other, "{kind:?}");
                assert_eq!(other.volley(), None);
            }
        }
        // The heavier the weapon, the harder it hits and the longer the
        // warning before it does.
        let of = |w| Arms::of(w).apply(bare);
        let order = [
            WeaponKind::Sword,
            WeaponKind::Axe,
            WeaponKind::Mace,
            WeaponKind::Greataxe,
        ];
        assert!(of(order[0]).damage > bare.damage);
        for pair in order.windows(2) {
            let (light, heavy) = (of(pair[0]), of(pair[1]));
            assert!(heavy.damage > light.damage, "{pair:?}");
            assert!(heavy.windup > light.windup, "{pair:?}");
            assert!(heavy.recover > light.recover, "{pair:?}");
        }
        // Bows, crossbows, staves and wands shoot; nothing else does.
        for weapon in WeaponKind::ALL {
            let shoots = matches!(
                weapon,
                WeaponKind::Bow | WeaponKind::Staff | WeaponKind::Wand | WeaponKind::Crossbow
            );
            assert_eq!(Arms::of(weapon).volley.is_some(), shoots, "{weapon:?}");
        }
        let arrow = Arms::of(WeaponKind::Bow).volley.unwrap();
        let burst = Arms::of(WeaponKind::Staff).volley.unwrap();
        assert_eq!((arrow.shot, burst.shot), (ShotKind::Arrow, ShotKind::Bolt));
        assert!(burst.splash > 0.0 && arrow.splash == 0.0);
        // Slower than the player's own, to be seen coming.
        assert!(arrow.speed < Weapon::of(WeaponKind::Bow, 1.0).shot_speed);
        assert!(burst.speed < Weapon::of(WeaponKind::Staff, 1.0).shot_speed);
    }

    #[test]
    fn a_sword_reaches_where_a_bare_hand_does_not() {
        let g = open_room();
        // Just outside a bare skeleton's reach, inside a sword's.
        let bare = EnemyKind::Skeleton.base();
        let gap = bare.radius + player::RADIUS + bare.reach + 0.2;
        let at = Vec2::new(5.5, 2.0);
        let mut player = at + Vec2::new(0.0, gap);

        let mut c = with_enemy(EnemyKind::Skeleton, at);
        c.enemies[0].mind = Mind::Chasing;
        let events = run(&mut c, &g, &mut player, NORTH, false, 0.1);
        assert_eq!(
            count(&events, |e| matches!(e, Event::EnemyWindup { .. })),
            0
        );

        let mut c = skeleton_with(WeaponKind::Sword, at);
        let mut player = at + Vec2::new(0.0, gap);
        let events = run(&mut c, &g, &mut player, NORTH, false, 0.1);
        assert_eq!(
            count(&events, |e| matches!(e, Event::EnemyWindup { .. })),
            1
        );
        let events = run(&mut c, &g, &mut player, NORTH, false, 1.0);
        let expected = bare.damage * Arms::of(WeaponKind::Sword).damage;
        assert_eq!(hits(&events).first().copied(), Some(expected));
        assert!(c.shots.is_empty());
    }

    #[test]
    fn an_archer_shoots_from_across_the_room_and_the_arrow_lands() {
        let g = open_room();
        let mut c = skeleton_with(WeaponKind::Bow, Vec2::new(2.5, 3.5));
        let mut player = Vec2::new(8.5, 3.5);
        let stats = c.enemies[0].stats;
        // It draws where it stands, rather than closing in.
        let events = run(
            &mut c,
            &g,
            &mut player,
            Vec2::NEG_X,
            false,
            stats.windup - 0.05,
        );
        assert_eq!(
            count(&events, |e| matches!(e, Event::EnemyWindup { .. })),
            1
        );
        assert_eq!(c.enemies[0].pos, Vec2::new(2.5, 3.5));
        assert!(c.shots.is_empty() && shots_loosed(&events) == 0);
        // Its aim locks without a sound: no whoosh of a blade.
        assert_eq!(
            count(&events, |e| matches!(e, Event::EnemyCommitted { .. })),
            0
        );
        assert!(c.enemies[0].committed());

        let events = run(&mut c, &g, &mut player, Vec2::NEG_X, false, 0.1);
        assert_eq!(shots_loosed(&events), 1);
        assert_eq!(count(&events, |e| matches!(e, Event::EnemyBlow { .. })), 0);
        assert_eq!(c.shots.len(), 1);
        let shot = c.shots[0];
        assert_eq!((shot.kind, shot.side), (ShotKind::Arrow, Side::Enemy));
        assert!(shot.dir.dot(Vec2::X) > 0.999);
        assert!(hits(&events).is_empty(), "an arrow takes time to fly");

        // It flies the room and lands, once.
        let events = run(&mut c, &g, &mut player, Vec2::NEG_X, false, 0.7);
        assert_eq!(hits(&events), [stats.damage]);
        assert_eq!(
            count(&events, |e| matches!(
                e,
                Event::ShotSpent {
                    kind: ShotKind::Arrow,
                    ..
                }
            )),
            1
        );
        assert!(c.shots.is_empty());
        assert_eq!(c.fighter.health, PLAYER_MAX_HEALTH - stats.damage);
    }

    #[test]
    fn an_arrow_goes_where_it_was_aimed_so_a_step_aside_dodges_it() {
        let g = open_room();
        let mut c = skeleton_with(WeaponKind::Bow, Vec2::new(2.5, 3.5));
        let mut player = Vec2::new(8.5, 3.5);
        let windup = c.enemies[0].stats.windup;
        run(&mut c, &g, &mut player, Vec2::NEG_X, false, windup + 0.03);
        assert_eq!(c.shots.len(), 1);
        // Step well aside while it is in the air.
        player = Vec2::new(8.5, 1.5);
        let events = run(&mut c, &g, &mut player, Vec2::NEG_X, false, 1.2);
        assert!(hits(&events).is_empty());
        assert_eq!(c.fighter.health, PLAYER_MAX_HEALTH);
        // It struck the far wall instead.
        let spent: Vec<Vec2> = events
            .iter()
            .filter_map(|e| match e {
                Event::ShotSpent { pos, .. } => Some(*pos),
                _ => None,
            })
            .collect();
        assert_eq!(spent.len(), 1);
        assert!(
            spent[0].x > 10.5 && (spent[0].y - 3.5).abs() < 0.2,
            "{spent:?}"
        );
    }

    #[test]
    fn an_archer_does_not_shoot_what_it_cannot_see() {
        // Two rooms joined by a gap at the bottom.
        let g = AsciiGrid::new(&[
            "#########",
            "#...#...#",
            "#...#...#",
            "#...#...#",
            "#.......#",
            "#########",
        ]);
        let mut c = skeleton_with(WeaponKind::Bow, Vec2::new(6.5, 1.5));
        let mut player = Vec2::new(1.5, 1.5);
        let events = run(&mut c, &g, &mut player, NORTH, false, 1.0);
        // It comes looking instead.
        assert_eq!(shots_loosed(&events), 0);
        assert!(c.shots.is_empty());
        assert_ne!(c.enemies[0].pos, Vec2::new(6.5, 1.5));
        // And shoots once it has come round into the open.
        let events = run(&mut c, &g, &mut player, NORTH, false, 8.0);
        assert!(shots_loosed(&events) >= 1);
        assert!(!hits(&events).is_empty());
    }

    #[test]
    fn an_arrow_can_be_blocked_parried_or_dodged_through() {
        let g = open_room();
        let from = Vec2::new(2.5, 3.5);
        // One arrow in the air, about to arrive from the west.
        let incoming = |c: &mut Combat| {
            c.shots.push(Shot {
                kind: ShotKind::Arrow,
                side: Side::Enemy,
                passed: false,
                pos: Vec2::new(7.0, 3.5),
                prev_pos: Vec2::new(7.0, 3.5),
                dir: Vec2::X,
                speed: 11.0,
                damage: 10.0,
                knockback: 0.0,
                impact: 0.0,
                splash: 0.0,
                left: 6.0,
                pierce: 0,
                practised: false,
                skill: None,
                unbidden: false,
                homeward: false,
                by: None,
            });
        };
        let quiet = |weapon| {
            let mut c = skeleton_with(weapon, from);
            // Busy for the length of the test, so only the one arrow flies.
            c.enemies[0].mind = Mind::Recovering { t: -5.0 };
            c
        };
        let west = Vec2::NEG_X;

        // On a guard held a while: blocked, and the arrow is spent.
        let mut c = quiet(WeaponKind::Bow);
        let mut player = Vec2::new(8.5, 3.5);
        drive(&mut c, &g, &mut player, west, guard(), 0.5);
        incoming(&mut c);
        let events = drive(&mut c, &g, &mut player, west, guard(), 0.5);
        assert_eq!(count(&events, |e| matches!(e, Event::Blocked { .. })), 1);
        assert!(hits(&events).is_empty());
        assert!(c.shots.is_empty());

        // On a guard just raised: parried. The archer, far off, is not
        // thrown off balance by it.
        let mut c = quiet(WeaponKind::Bow);
        incoming(&mut c);
        let events = drive(&mut c, &g, &mut player, west, guard(), 0.5);
        assert_eq!(count(&events, |e| matches!(e, Event::Parried)), 1);
        assert_eq!(c.fighter.health, PLAYER_MAX_HEALTH);
        assert!(!c.enemies[0].is_staggered());
        assert!(c.shots.is_empty());

        // A guard turned the wrong way does nothing for it.
        let mut c = quiet(WeaponKind::Bow);
        drive(&mut c, &g, &mut player, Vec2::X, guard(), 0.5);
        incoming(&mut c);
        let events = drive(&mut c, &g, &mut player, Vec2::X, guard(), 0.5);
        assert_eq!(hits(&events), [10.0]);

        // Dodged through: it passes once, flies on and hits the wall.
        let mut c = quiet(WeaponKind::Bow);
        let mut player = Vec2::new(8.5, 3.5);
        incoming(&mut c);
        let mut events = drive(&mut c, &g, &mut player, west, Controls::default(), 0.1);
        assert!(events.is_empty());
        // Straight at the archer, through the arrow.
        events.extend(drive(&mut c, &g, &mut player, west, dodge(west), DT));
        events.extend(drive(
            &mut c,
            &g,
            &mut player,
            west,
            Controls::default(),
            0.6,
        ));
        assert_eq!(count(&events, |e| matches!(e, Event::Evaded)), 1);
        assert!(hits(&events).is_empty());
        assert_eq!(count(&events, |e| matches!(e, Event::ShotSpent { .. })), 1);
        assert_eq!(c.fighter.health, PLAYER_MAX_HEALTH);
    }

    #[test]
    fn enemy_shots_fly_past_other_enemies() {
        let g = open_room();
        let mut c = skeleton_with(WeaponKind::Bow, Vec2::new(2.5, 3.5));
        // A ghoul standing right in the line of fire, kept where it is.
        let mut ghoul = Enemy::new(EnemyKind::Ghoul, false, 1, Vec2::new(5.5, 3.5));
        ghoul.mind = Mind::Recovering { t: -60.0 };
        c.enemies.push(ghoul);
        let mut player = Vec2::new(9.5, 3.5);
        let events = run(&mut c, &g, &mut player, Vec2::NEG_X, false, 2.0);
        assert!(shots_loosed(&events) >= 1);
        assert_eq!(count(&events, |e| matches!(e, Event::Struck { .. })), 0);
        assert_eq!(c.enemies[1].health, c.enemies[1].stats.max_health);
        assert!(!hits(&events).is_empty());
    }

    #[test]
    fn a_staff_bolt_bursts_and_catches_a_player_beside_where_it_lands() {
        let g = open_room();
        let mut c = skeleton_with(WeaponKind::Staff, Vec2::new(2.5, 3.5));
        let stats = c.enemies[0].stats;
        let volley = c.enemies[0].volley().unwrap();
        let mut player = Vec2::new(8.5, 3.5);
        run(
            &mut c,
            &g,
            &mut player,
            Vec2::NEG_X,
            false,
            stats.windup + 0.03,
        );
        assert_eq!(c.shots.len(), 1);
        assert_eq!(c.shots[0].kind, ShotKind::Bolt);
        // Step off its line and against the far wall, within its blast.
        player = Vec2::new(10.4, 3.5 + player::RADIUS + SHOT_RADIUS + 0.3);
        c.enemies[0].mind = Mind::Recovering { t: -5.0 };
        let events = run(&mut c, &g, &mut player, Vec2::NEG_X, false, 2.0);
        assert!(volley.splash > player::RADIUS + SHOT_RADIUS + 0.3);
        assert_eq!(hits(&events), [stats.damage * SPLASH_SHARE]);
        assert_eq!(
            count(&events, |e| matches!(
                e,
                Event::ShotSpent {
                    kind: ShotKind::Bolt,
                    ..
                }
            )),
            1
        );
        // A direct hit is the bolt's full damage, and no blast on top.
        let mut c = skeleton_with(WeaponKind::Staff, Vec2::new(2.5, 3.5));
        let mut player = Vec2::new(8.5, 3.5);
        let events = run(
            &mut c,
            &g,
            &mut player,
            Vec2::NEG_X,
            false,
            stats.windup + 1.2,
        );
        assert_eq!(hits(&events), [stats.damage]);
    }

    // ----- a slain bloat bursting ---------------------------------------------

    /// What a bloat of the first floor bursts for against a body touching
    /// its own.
    fn full_burst() -> f32 {
        EnemyKind::Bloat.base().damage * EnemyKind::Bloat.burst().unwrap().damage
    }

    /// A fight with a bloat at `pos` that has just been slain, and what its
    /// death announced.
    fn slain_bloat(g: &AsciiGrid, pos: Vec2) -> (Combat, Vec<Event>) {
        let mut c = with_enemy(EnemyKind::Bloat, pos);
        let mut events = Vec::new();
        let killing = Blow {
            damage: 1000.0,
            dir: Vec2::X,
            knockback: 0.0,
            impact: 0.0,
        };
        strike(g, &mut c.enemies[0], killing, &mut events);
        (c, events)
    }

    fn bursts(events: &[Event]) -> usize {
        count(events, |e| matches!(e, Event::EnemyBurst { .. }))
    }

    #[test]
    fn a_slain_bloat_swells_then_bursts_once_and_is_gone() {
        let g = open_room();
        let burst = EnemyKind::Bloat.burst().unwrap();
        let (mut c, events) = slain_bloat(&g, Vec2::new(8.5, 3.5));
        // Dead at the blow, and said so then: what a kill pays comes at once.
        assert_eq!(count(&events, |e| matches!(e, Event::EnemyDied { .. })), 1);
        assert!(!c.enemies[0].is_alive());
        assert_eq!(c.enemies[0].swell_progress(), Some(0.0));
        let mut player = Vec2::new(2.5, 3.5);
        // It does nothing but swell until its fuse is out.
        let quiet = run(&mut c, &g, &mut player, NORTH, false, burst.fuse - 0.05);
        assert!(quiet.is_empty(), "{quiet:?}");
        assert!(c.enemies[0].swell_progress().unwrap() > 0.9);
        let events = run(&mut c, &g, &mut player, NORTH, false, 5.0);
        assert_eq!(
            events,
            [Event::EnemyBurst {
                kind: EnemyKind::Bloat,
                pos: Vec2::new(8.5, 3.5)
            }]
        );
        assert!(c.enemies.is_empty());
    }

    #[test]
    fn a_burst_hurts_a_player_in_reach_but_not_out_of_it_or_behind_a_wall() {
        let g = open_room();
        let at = Vec2::new(5.5, 3.5);
        let body = EnemyKind::Bloat.base().radius;
        let burst = EnemyKind::Bloat.burst().unwrap();
        let taken = |g: &AsciiGrid, player: Vec2| {
            let (mut c, _) = slain_bloat(g, at);
            let mut player = player;
            hits(&run(&mut c, g, &mut player, NORTH, false, 1.0))
        };
        let beside = |gap: f32| at + Vec2::new(player::RADIUS + gap, 0.0);
        // Against it, in full; half as much at the edge; nothing past that.
        let near = taken(&g, beside(body));
        assert!((near[0] - full_burst()).abs() < 1e-2, "{near:?}");
        assert_eq!(near.len(), 1);
        let far = taken(&g, beside(burst.radius - 0.01));
        assert!(
            (far[0] / full_burst() - burst.edge).abs() < 0.02 && far.len() == 1,
            "{far:?}"
        );
        assert!(taken(&g, beside(burst.radius + 0.05)).is_empty());
        // A tile of wall is thicker than the burst reaches, so this is at a
        // corner, where the two are close and cannot see each other.
        let corner = AsciiGrid::new(&["######", "#...##", "#...##", "####.#", "####.#", "######"]);
        let (at, mut player) = (Vec2::new(3.6, 2.6), Vec2::new(4.6, 3.4));
        assert!(at.distance(player) - player::RADIUS < burst.radius);
        assert!(!line_of_sight(&corner, at, player));
        let (mut c, _) = slain_bloat(&corner, at);
        let events = run(&mut c, &corner, &mut player, NORTH, false, 1.0);
        assert_eq!((bursts(&events), hits(&events)), (1, vec![]));
    }

    #[test]
    fn a_burst_is_dodged_blocked_and_turned_by_armour_as_a_blast_is() {
        let g = open_room();
        let at = Vec2::new(5.5, 3.5);
        let body = EnemyKind::Bloat.base().radius;
        let mut player = at + Vec2::new(0.0, body + player::RADIUS);
        // Just about to go.
        let ready = || {
            let (mut c, _) = slain_bloat(&g, at);
            c.enemies[0].mind = Mind::Swelling {
                t: EnemyKind::Bloat.burst().unwrap().fuse - DT / 2.0,
            };
            c
        };
        let tick = |c: &mut Combat, player: &mut Vec2, controls| {
            let mut events = Vec::new();
            c.tick(&g, player, NORTH, controls, DT, &mut events);
            assert_eq!(bursts(&events), 1);
            events
        };
        // Worn armour turns a share of it.
        let mut c = ready();
        c.fighter.armour = 30.0;
        let hit = hits(&tick(&mut c, &mut player, Controls::default()));
        let left = full_burst() * (1.0 - turned(30.0, full_burst()));
        assert!((hit[0] - left).abs() < 1e-2, "{hit:?} against {left}");
        // A guard raised a while ago blocks it, for stamina.
        let mut c = ready();
        let mind = c.enemies[0].mind;
        c.enemies[0].mind = Mind::Swelling { t: 0.0 };
        let guard = Controls {
            guard: true,
            ..Controls::default()
        };
        let mut events = Vec::new();
        for _ in 0..30 {
            c.tick(&g, &mut player, NORTH, guard, DT, &mut events);
        }
        c.enemies[0].mind = mind;
        let events = tick(&mut c, &mut player, guard);
        assert!(hits(&events).is_empty(), "{events:?}");
        assert_eq!(count(&events, |e| matches!(e, Event::Blocked { .. })), 1);
        // A dodge goes through it.
        let mut c = ready();
        let away = Controls {
            dodge: true,
            move_dir: Vec2::X,
            ..Controls::default()
        };
        let events = tick(&mut c, &mut player, away);
        assert_eq!(count(&events, |e| matches!(e, Event::Evaded)), 1);
        assert_eq!(c.fighter.health, c.fighter.max_health);
    }

    #[test]
    fn a_burst_hurts_the_pack_round_it() {
        let g = open_room();
        let at = Vec2::new(5.5, 3.5);
        let (mut c, _) = slain_bloat(&g, at);
        let burst = EnemyKind::Bloat.burst().unwrap();
        let body = EnemyKind::Bloat.base().radius;
        let gap = |e: &Enemy| e.pos.distance(at) - e.stats.radius;
        for x in [-0.8, 1.2, 3.5] {
            c.enemies.push(dummy(at + Vec2::new(x, 0.0)));
        }
        let gaps: Vec<f32> = c.enemies[1..].iter().map(gap).collect();
        assert!(gaps[1] < burst.radius && gaps[2] > burst.radius);
        c.enemies[0].mind = Mind::Swelling { t: burst.fuse };
        let mut player = Vec2::new(1.5, 1.5);
        let events = run(&mut c, &g, &mut player, NORTH, false, DT);
        let lost: Vec<f32> = c.enemies[1..].iter().map(|e| 1000.0 - e.health).collect();
        for (lost, gap) in lost.iter().zip(&gaps) {
            let due = full_burst() * burst.share(*gap, body);
            assert!((lost - due).abs() < 1e-2, "{lost} for {due}");
        }
        assert!(lost[0] > lost[1] && lost[1] > 0.0 && lost[2] == 0.0);
        assert_eq!(count(&events, |e| matches!(e, Event::Struck { .. })), 2);
        // Enough to matter: a third of a skeleton's health and more.
        assert!(full_burst() > EnemyKind::Skeleton.base().max_health / 3.0);
        // Thrown away from it.
        c.enemies[0].mind = Mind::Dying { t: 0.0 };
        run(&mut c, &g, &mut player, NORTH, false, 0.3);
        assert!(c.enemies[1].pos.x < at.x - 0.85, "{}", c.enemies[1].pos);
    }

    #[test]
    fn one_burst_sets_off_the_next_bloat_and_each_kill_counts_once() {
        let g = open_room();
        let (mut c, _) = slain_bloat(&g, Vec2::new(3.5, 3.5));
        // Three more coming up behind it, each into reach of the burst of
        // the one before: two worn down and the last whole.
        for (x, health) in [(4.9, 5.0), (6.9, 5.0), (9.0, 85.0)] {
            let mut e = Enemy::new(EnemyKind::Bloat, false, 1, Vec2::new(x, 3.5));
            e.health = health;
            e.mind = Mind::Chasing;
            c.enemies.push(e);
        }
        let mut player = Vec2::new(1.5, 1.5);
        let events = run(&mut c, &g, &mut player, NORTH, false, 3.0);
        assert_eq!(bursts(&events), 3);
        assert_eq!(count(&events, |e| matches!(e, Event::EnemyDied { .. })), 2);
        // One after another, not all at once.
        let order: Vec<bool> = events
            .iter()
            .filter_map(|e| match e {
                Event::EnemyBurst { .. } => Some(true),
                Event::EnemyDied { .. } => Some(false),
                _ => None,
            })
            .collect();
        assert_eq!(order, [true, false, true, false, true]);
        assert_eq!(c.enemies.len(), 1);
        assert!(c.enemies[0].is_alive() && c.enemies[0].health < c.enemies[0].stats.max_health);
    }

    #[test]
    fn one_that_shoots_gives_ground_between_shots() {
        let g = open_room();
        let start = Vec2::new(5.5, 3.5);
        let mut c = skeleton_with(WeaponKind::Bow, start);
        c.enemies[0].mind = Mind::Recovering { t: 0.0 };
        // Right on top of it.
        let mut player = start + Vec2::new(1.0, 0.0);
        run(&mut c, &g, &mut player, Vec2::NEG_X, false, 0.5);
        let e = &c.enemies[0];
        assert!(e.pos.x < start.x - 0.3, "it stood its ground: {}", e.pos);
        assert!((e.pos.y - start.y).abs() < 1e-3);
        // Still facing the player as it goes.
        assert!(e.facing().dot(Vec2::X) > 0.99);
        // A swordsman in the same spot does not back off.
        let mut c = skeleton_with(WeaponKind::Sword, start);
        c.enemies[0].mind = Mind::Recovering { t: 0.0 };
        run(&mut c, &g, &mut player, Vec2::NEG_X, false, 0.5);
        assert_eq!(c.enemies[0].pos, start);
        // Nor does an archer the player keeps away from.
        let mut c = skeleton_with(WeaponKind::Bow, start);
        c.enemies[0].mind = Mind::Recovering { t: 0.0 };
        let mut player = start + Vec2::new(KEEP_AWAY + 0.5, 0.0);
        run(&mut c, &g, &mut player, Vec2::NEG_X, false, 0.5);
        assert_eq!(c.enemies[0].pos, start);
    }

    #[test]
    fn floors_arm_their_skeletons_the_same_way_every_time() {
        let mut seen = std::collections::HashSet::new();
        let (mut armed, mut skeletons) = (0, 0);
        for seed in 1..=12u64 {
            for depth in [1, 3] {
                let floor = dungeon::generate(
                    seed,
                    &dungeon::GenParams {
                        depth,
                        ..Default::default()
                    },
                );
                let mut c = Combat::new();
                c.populate(&floor, seed);
                let mut again = Combat::new();
                again.populate(&floor, seed);
                assert_eq!(c.enemies, again.enemies);
                for e in &c.enemies {
                    match e.weapon {
                        Some(weapon) => {
                            assert_eq!(e.kind, EnemyKind::Skeleton);
                            let bare = enemy_stats(e.kind, e.elite, depth);
                            assert_eq!(e.stats, Arms::of(weapon).apply(bare));
                            // The first floor keeps magic out of their hands.
                            assert!(depth >= weapon.def().spawn.from_depth, "{weapon:?}");
                            seen.insert(weapon);
                            armed += 1;
                        }
                        None => assert_eq!(e.stats, enemy_stats(e.kind, e.elite, depth)),
                    }
                    skeletons += usize::from(e.kind == EnemyKind::Skeleton);
                }
            }
        }
        // Most skeletons carry something, but far from all; and every kind
        // of weapon an enemy may carry turns up somewhere, and no other.
        let share = armed as f32 / skeletons as f32;
        assert!((0.5..0.85).contains(&share), "{armed} of {skeletons}");
        let carried = WeaponKind::ALL
            .into_iter()
            .filter(|k| k.def().spawn.ordinary + k.def().spawn.elite > 0.0)
            .collect::<std::collections::HashSet<_>>();
        assert_eq!(seen, carried);
        // The Monk's quarterstaff is one no enemy carries.
        assert!(!carried.contains(&WeaponKind::Quarterstaff));
    }

    // ----- props: solid while they stand, smashed by the player's blows ----

    fn smashed(events: &[Event]) -> Vec<PropKind> {
        events
            .iter()
            .filter_map(|e| match e {
                Event::PropBroken { kind, .. } => Some(*kind),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_standing_prop_is_solid_and_a_smashed_one_is_not() {
        let g = open_room();
        let barrel = Vec2::new(5.5, 3.5);
        let mut c = Combat::new();
        c.props.push(Prop::new(PropKind::Barrel, barrel));
        c.enemies.push(dummy(Vec2::new(5.4, 3.5)));
        let mut player = Vec2::new(5.6, 3.5);
        run(&mut c, &g, &mut player, NORTH, false, 0.1);
        let r = PropKind::Barrel.radius();
        assert!(player.distance(barrel) >= r + player::RADIUS - 1e-3);
        let e = &c.enemies[0];
        assert!(e.pos.distance(barrel) >= r + e.stats.radius - 1e-3);
        assert_eq!(c.solids().count(), 1);

        // Smashed, it is in nobody's way.
        c.enemies.clear();
        assert!(c.props[0].strike(1));
        assert_eq!(c.solids().count(), 0);
        let mut player = barrel;
        run(&mut c, &g, &mut player, NORTH, false, 0.1);
        assert_eq!(player, barrel);
    }

    #[test]
    fn a_swing_smashes_what_stands_in_its_arc_and_counts_as_a_hit() {
        let g = open_room();
        let mut c = armed(WeaponKind::Sword, 10.0);
        let mut player = Vec2::new(5.5, 3.5);
        c.props
            .push(Prop::new(PropKind::Barrel, player + NORTH * 0.75));
        // Behind the player, and in reach all the same.
        c.props
            .push(Prop::new(PropKind::Crate, player - NORTH * 0.75));
        let events = one_attack(&mut c, &g, &mut player, NORTH, 1.0);
        assert_eq!(smashed(&events), [PropKind::Barrel]);
        assert!(!c.props[0].stands() && c.props[1].stands());
        // It is a hit, said after the smash, and no miss is heard.
        let broke = events
            .iter()
            .position(|e| matches!(e, Event::PropBroken { .. }));
        let hit = events
            .iter()
            .position(|e| matches!(e, Event::SwingHit { .. }));
        assert!(broke.is_some() && broke < hit);
        assert_eq!(count(&events, |e| matches!(e, Event::SwingMissed)), 0);

        // With nothing left in front, the next swing misses.
        let events = one_attack(&mut c, &g, &mut player, NORTH, 1.0);
        assert!(smashed(&events).is_empty());
        assert_eq!(count(&events, |e| matches!(e, Event::SwingMissed)), 1);
    }

    #[test]
    fn a_swing_reaches_no_prop_through_a_wall_or_past_its_reach() {
        let g = AsciiGrid::new(&[
            "#####", "#...#", "#####", "#...#", "#...#", "#...#", "#####",
        ]);
        let mut c = armed(WeaponKind::Greataxe, 10.0);
        let reach = c.fighter.weapon.reach;
        let mut player = Vec2::new(2.5, 3.3);
        // Within the axe's reach, on the far side of the wall.
        let hidden = Vec2::new(2.5, 1.8);
        assert!(player.distance(hidden) - PropKind::Urn.radius() < reach);
        c.props.push(Prop::new(PropKind::Urn, hidden));
        let events = one_attack(&mut c, &g, &mut player, NORTH, 1.5);
        assert!(smashed(&events).is_empty() && c.props[0].stands());

        // In plain sight behind the player's back turned round, but too far.
        c.props.push(Prop::new(PropKind::Urn, Vec2::new(2.5, 5.6)));
        let events = one_attack(&mut c, &g, &mut player, -NORTH, 1.5);
        assert!(smashed(&events).is_empty() && c.props[1].stands());
    }

    #[test]
    fn a_table_takes_two_light_blows_or_one_heavy() {
        let g = open_room();
        let mut c = armed(WeaponKind::Sword, 10.0);
        let mut player = Vec2::new(5.5, 3.5);
        let table = player + NORTH * 0.9;
        c.props.push(Prop::new(PropKind::Table, table));
        let first = one_attack(&mut c, &g, &mut player, NORTH, 1.0);
        assert_eq!(
            count(&first, |e| matches!(
                e,
                Event::PropStruck { kind: PropKind::Table, pos } if *pos == table
            )),
            1
        );
        assert!(smashed(&first).is_empty() && c.props[0].stands());
        // Struck and standing is still a hit, not a miss.
        assert_eq!(count(&first, |e| matches!(e, Event::SwingHit { .. })), 1);
        let second = one_attack(&mut c, &g, &mut player, NORTH, 1.0);
        assert_eq!(smashed(&second), [PropKind::Table]);

        // A heavy does it in one.
        let mut c = armed(WeaponKind::Sword, 10.0);
        c.props.push(Prop::new(PropKind::Table, table));
        let mut events = hold_attack(&mut c, &mut player, CHARGE_START + 0.2);
        events.extend(idle(&mut c, &mut player, 1.0));
        assert_eq!(heavies(&events).len(), 1);
        assert_eq!(smashed(&events), [PropKind::Table]);
    }

    #[test]
    fn the_player_s_shot_smashes_the_prop_it_meets_and_stops_there() {
        let g = long_hall();
        let mut c = armed(WeaponKind::Bow, 9.0);
        c.props
            .push(Prop::new(PropKind::Barrel, Vec2::new(2.5, 6.5)));
        c.enemies.push(dummy(Vec2::new(2.5, 3.0)));
        let mut player = Vec2::new(2.5, 10.0);
        let events = one_attack(&mut c, &g, &mut player, NORTH, 1.5);
        assert_eq!(smashed(&events), [PropKind::Barrel]);
        assert_eq!(count(&events, |e| matches!(e, Event::ShotSpent { .. })), 1);
        assert_eq!(count(&events, |e| matches!(e, Event::ShotHit { .. })), 0);
        assert_eq!(c.enemies[0].health, 1000.0);
        // The next one flies over what is left of it.
        let events = one_attack(&mut c, &g, &mut player, NORTH, 1.5);
        assert_eq!(count(&events, |e| matches!(e, Event::ShotHit { .. })), 1);
        assert!(c.enemies[0].health < 1000.0);
    }

    #[test]
    fn an_enemy_s_shot_flies_over_a_prop() {
        let g = long_hall();
        let mut c = skeleton_with(WeaponKind::Bow, Vec2::new(2.5, 2.5));
        c.props
            .push(Prop::new(PropKind::Barrel, Vec2::new(2.5, 5.5)));
        let mut player = Vec2::new(2.5, 9.5);
        let events = run(&mut c, &g, &mut player, NORTH, false, 4.0);
        assert!(shots_loosed(&events) >= 1);
        assert!(!hits(&events).is_empty(), "the arrow never arrived");
        assert!(c.props[0].stands());
    }

    #[test]
    fn a_staff_bolt_s_blast_smashes_what_stands_in_it() {
        let g = long_hall();
        let mut c = armed(WeaponKind::Staff, 20.0);
        c.fighter.mana = 100.0;
        c.fighter.max_mana = 100.0;
        c.enemies.push(dummy(Vec2::new(2.5, 2.5))); // struck directly
        c.props.push(Prop::new(PropKind::Urn, Vec2::new(1.8, 2.3))); // beside it
        c.props
            .push(Prop::new(PropKind::Table, Vec2::new(3.2, 2.2))); // beside it
        c.props.push(Prop::new(PropKind::Urn, Vec2::new(1.5, 6.5))); // well away
        let mut player = Vec2::new(2.5, 9.5);
        let events = one_attack(&mut c, &g, &mut player, NORTH, 1.5);
        assert_eq!(smashed(&events), [PropKind::Urn]);
        // The table takes it and stands; the far urn never knew.
        assert_eq!(c.props[1].blows_left, 1);
        assert!(c.props[2].stands());
        // The smashes come before the shot that dealt them.
        let landed = events
            .iter()
            .position(|e| matches!(e, Event::ShotHit { .. }))
            .expect("the bolt struck the dummy");
        let broke = events
            .iter()
            .position(|e| matches!(e, Event::PropBroken { .. }))
            .expect("the urn broke");
        assert!(broke < landed);
    }

    #[test]
    fn an_enemy_finds_its_way_round_a_prop() {
        let g = AsciiGrid::new(&[
            "#########",
            "#.......#",
            "#.......#",
            "#.......#",
            "#.......#",
            "#.......#",
            "#########",
        ]);
        let mut c = with_enemy(EnemyKind::Skeleton, Vec2::new(4.5, 1.5));
        // A row of barrels between them, with a gap at the east end.
        for x in 1..7 {
            c.props
                .push(Prop::new(PropKind::Barrel, Vec2::new(x as f32 + 0.5, 3.5)));
        }
        let mut player = Vec2::new(2.5, 5.5);
        let events = run(&mut c, &g, &mut player, NORTH, false, 12.0);
        assert!(
            count(&events, |e| matches!(
                e,
                Event::EnemyBlow { reached: true, .. }
            )) >= 1,
            "the skeleton never got round: it is at {}",
            c.enemies[0].pos
        );
        // Nothing of the enemy's breaks them.
        assert!(c.props.iter().all(|p| p.stands()));
    }

    #[test]
    fn an_enemy_on_a_prop_s_own_tile_leaves_it_on_its_own_side() {
        let g = open_room();
        // In the corner between a table and the chair at its north side,
        // west of both, the way round as short by the east.
        let mut c = with_enemy(EnemyKind::Spider, Vec2::new(5.219, 2.094));
        c.enemies[0].mind = Mind::Chasing;
        for (kind, y) in [
            (PropKind::Table, 2.5),
            (PropKind::Chair, 1.897),
            (PropKind::Chair, 3.111),
        ] {
            c.props.push(Prop::new(kind, Vec2::new(5.5, y)));
        }
        let mut player = Vec2::new(5.6, 5.4);
        let events = run(&mut c, &g, &mut player, NORTH, false, 6.0);
        let struck = |e: &Event| matches!(e, Event::EnemyBlow { .. });
        assert!(count(&events, struck) > 0, "stuck at {}", c.enemies[0].pos);
    }

    #[test]
    fn an_enemy_finds_its_way_round_a_portal() {
        let g = open_room();
        for x in [5.5, 5.9, 6.0] {
            let mut c = with_enemy(EnemyKind::Skeleton, Vec2::new(x, 1.5));
            c.enemies[0].mind = Mind::Chasing;
            c.fixed
                .push((Vec2::new(x, 2.7), crate::town::PORTAL_RADIUS));
            let mut player = Vec2::new(x, 5.5);
            let events = run(&mut c, &g, &mut player, NORTH, false, 6.0);
            let struck = |e: &Event| matches!(e, Event::EnemyBlow { .. });
            assert!(count(&events, struck) > 0, "stuck at {}", c.enemies[0].pos);
        }
    }

    #[test]
    fn smashing_a_prop_opens_its_tile_to_those_who_cannot_see_the_player() {
        // Two rooms joined by a doorway that a crate fills.
        let g = AsciiGrid::new(&["#######", "#..#..#", "#.....#", "#..#..#", "#######"]);
        let mut c = with_enemy(EnemyKind::Skeleton, Vec2::new(1.5, 1.5));
        c.enemies[0].mind = Mind::Chasing;
        c.props
            .push(Prop::new(PropKind::Crate, Vec2::new(3.5, 2.5)));
        let mut player = Vec2::new(5.5, 3.5);
        run(&mut c, &g, &mut player, NORTH, false, 1.0);
        // No way through: it comes no nearer.
        assert!(c.enemies[0].pos.x < 3.0);
        let mut events = Vec::new();
        c.strike_prop(0, 1, &mut events);
        assert_eq!(smashed(&events), [PropKind::Crate]);
        c.enemies[0].mind = Mind::Chasing;
        run(&mut c, &g, &mut player, NORTH, false, 6.0);
        assert!(
            c.enemies[0].pos.x > 4.0,
            "still at {} with the way open",
            c.enemies[0].pos
        );
    }

    #[test]
    fn populating_a_floor_clears_the_last_one_s_props() {
        let floor = dungeon::generate(3, &dungeon::GenParams::default());
        let mut c = Combat::new();
        c.props
            .push(Prop::new(PropKind::Chair, Vec2::new(1.5, 1.5)));
        c.populate(&floor, 3);
        assert!(c.props.is_empty());
    }

    // ----- what a trait makes of the player's blows ---------------------------

    /// The health one attack with a `weapon` of 10 damage takes off an enemy
    /// standing in front of the player, with the player's blows multiplied
    /// by `big_game` against big game.
    fn taken(weapon: WeaponKind, kind: EnemyKind, elite: bool, big_game: f32) -> f32 {
        let g = open_room();
        let mut player = Vec2::new(5.5, 4.5);
        let mut c = armed(weapon, 10.0);
        c.fighter.big_game = big_game;
        let mut e = Enemy::new(kind, elite, 1, player + NORTH);
        e.mind = Mind::Recovering { t: -1000.0 };
        e.health = 1000.0;
        c.enemies.push(e);
        one_attack(&mut c, &g, &mut player, NORTH, 1.5);
        1000.0 - c.enemies[0].health
    }

    #[test]
    fn big_game_takes_harder_blows_and_small_game_the_same() {
        for weapon in [WeaponKind::Sword, WeaponKind::Bow, WeaponKind::Staff] {
            for (kind, elite, big) in [
                (EnemyKind::Skeleton, false, false),
                (EnemyKind::Ghoul, false, false),
                (EnemyKind::Skeleton, true, true),
                (EnemyKind::Ghoul, true, true),
                (EnemyKind::Brute, false, true),
                (EnemyKind::Lord, false, true),
            ] {
                let plain = taken(weapon, kind, elite, 1.0);
                let hunted = taken(weapon, kind, elite, 1.25);
                assert!(plain > 0.0, "{weapon:?} missed the {kind:?}");
                let want = if big { plain * 1.25 } else { plain };
                assert!(
                    (hunted - want).abs() < 1e-3,
                    "{weapon:?} on {kind:?} (elite {elite}): {hunted}, not {want}"
                );
            }
        }
    }

    #[test]
    fn a_blast_counts_big_game_too() {
        // A staff's bolt bursts beside an elite it did not strike.
        let g = open_room();
        let burst_on = |big_game: f32| {
            let mut player = Vec2::new(5.5, 4.5);
            let mut c = armed(WeaponKind::Staff, 10.0);
            c.fighter.big_game = big_game;
            c.enemies.push(dummy(player + NORTH));
            let mut beside = dummy(player + NORTH + Vec2::new(0.7, 0.0));
            beside.elite = true;
            c.enemies.push(beside);
            one_attack(&mut c, &g, &mut player, NORTH, 1.5);
            (1000.0 - c.enemies[0].health, 1000.0 - c.enemies[1].health)
        };
        let (direct, splashed) = burst_on(1.0);
        let (same, harder) = burst_on(1.25);
        assert!(direct > 0.0 && splashed > 0.0, "{direct}, {splashed}");
        assert_eq!(same, direct);
        assert!((harder - splashed * 1.25).abs() < 1e-3, "{harder}");
    }

    #[test]
    fn life_steal_gives_back_a_share_of_the_health_a_blow_takes() {
        let g = open_room();
        let attack = |weapon: WeaponKind, steal: f32, health: f32, target: f32| {
            let mut player = Vec2::new(5.5, 4.5);
            let mut c = armed(weapon, 10.0);
            c.fighter.life_steal = steal;
            c.fighter.health = health;
            let mut e = dummy(player + NORTH);
            e.health = target;
            c.enemies.push(e);
            one_attack(&mut c, &g, &mut player, NORTH, 1.5);
            let left = c.enemies.first().map_or(0.0, |e| e.health);
            (c.fighter.health, target - left)
        };
        for weapon in [WeaponKind::Sword, WeaponKind::Bow, WeaponKind::Wand] {
            // A quarter of what the blow took comes back.
            let (health, dealt) = attack(weapon, 0.25, 40.0, 1000.0);
            assert!(dealt > 0.0, "{weapon:?} missed");
            assert!(
                (health - (40.0 + 0.25 * dealt)).abs() < 1e-3,
                "{weapon:?}: {health} after dealing {dealt}"
            );
            // Nothing without it.
            assert_eq!(attack(weapon, 0.0, 40.0, 1000.0).0, 40.0);
            // Never past full.
            let full = Fighter::default().max_health;
            assert_eq!(attack(weapon, 0.25, full - 0.5, 1000.0).0, full);
            // A killing blow gives back a share of what was left to take.
            let (health, dealt) = attack(weapon, 0.5, 40.0, 2.0);
            assert_eq!(dealt, 2.0);
            assert!((health - 41.0).abs() < 1e-3, "{weapon:?}: {health}");
        }
    }

    #[test]
    fn a_blow_reports_the_health_it_took() {
        let g = open_room();
        let blow = Blow {
            damage: 30.0,
            dir: NORTH,
            knockback: 0.0,
            impact: 0.0,
        };
        let mut events = Vec::new();
        let mut e = dummy(Vec2::new(5.5, 3.5));
        assert_eq!(strike(&g, &mut e, blow, &mut events), 30.0);
        e.health = 12.0;
        assert_eq!(strike(&g, &mut e, blow, &mut events), 12.0);
        assert!(!e.is_alive());
        // The dead can give nothing more.
        assert_eq!(strike(&g, &mut e, blow, &mut events), 0.0);
        // Nor can the player's own trait bring them back with a blow.
        let mut fighter = Fighter {
            health: 0.0,
            life_steal: 1.0,
            ..Fighter::default()
        };
        let mut e = dummy(Vec2::new(5.5, 3.5));
        strike_as(&mut fighter, &g, &mut e, blow, Hit::Shot, &mut events);
        assert_eq!(fighter.health, 0.0);
    }
    // ----- worn enchants (spec 4.5) ----------------------------------------

    /// A fighter at full health wearing `gear`.
    fn wearing(gear: Gear) -> Fighter {
        Fighter {
            gear,
            ..Fighter::default()
        }
    }

    /// A light swing of the weapon, as [`strike_as`] is told of one.
    const LIGHT: Hit = Hit::Swing(Stroke::Light { step: 1 });

    fn proc(enchant: Enchant) -> Event {
        Event::Proc { enchant }
    }

    fn nearly(got: f32, want: f32) {
        assert!((got - want).abs() < 1e-3, "{got}, not {want}");
    }

    /// The health a blow of 10 takes from a fresh dummy, landed `how` by
    /// `fighter` once `prepare` has had its way with the dummy, and what
    /// was said of it.
    fn landed(fighter: &mut Fighter, how: Hit, prepare: impl Fn(&mut Enemy)) -> (f32, Vec<Event>) {
        let g = open_room();
        let mut e = dummy(Vec2::new(5.5, 3.5));
        prepare(&mut e);
        let blow = Blow {
            damage: 10.0,
            dir: NORTH,
            knockback: 0.0,
            impact: 0.0,
        };
        let before = e.health;
        let mut events = Vec::new();
        strike_as(fighter, &g, &mut e, blow, how, &mut events);
        (before - e.health, events)
    }

    #[test]
    fn enchants_shares_of_damage_add_together_and_the_trait_multiplies_them() {
        let reeling = |e: &mut Enemy| {
            e.mind = Mind::Staggered {
                t: 0.0,
                length: 1.0,
            }
        };
        let unaware = |e: &mut Enemy| e.mind = Mind::Idle;
        let elite = |e: &mut Enemy| e.elite = true;
        assert_eq!(landed(&mut Fighter::default(), LIGHT, |_| {}).0, 10.0);

        // Cruel: only against the staggered, on top of what a stagger gives.
        let cruel = Gear {
            cruel: 0.3,
            ..Gear::NONE
        };
        assert_eq!(landed(&mut wearing(cruel), LIGHT, |_| {}).0, 10.0);
        nearly(
            landed(&mut wearing(cruel), LIGHT, reeling).0,
            10.0 * 1.3 * STAGGERED_DAMAGE,
        );

        // Ambush: only against one that has not noticed the player, and it
        // says so.
        let ambush = Gear {
            ambush: 0.5,
            ..Gear::NONE
        };
        let (dealt, events) = landed(&mut wearing(ambush), Hit::Shot, unaware);
        nearly(dealt, 15.0);
        assert_eq!(count(&events, |e| *e == proc(Enchant::Ambush)), 1);
        let (dealt, events) = landed(&mut wearing(ambush), Hit::Shot, |_| {});
        assert_eq!(dealt, 10.0);
        assert!(!events.contains(&proc(Enchant::Ambush)));
        // An unaware enemy is nothing special to one without it.
        let (dealt, events) = landed(&mut Fighter::default(), Hit::Shot, unaware);
        assert_eq!(dealt, 10.0);
        assert!(!events.iter().any(|e| matches!(e, Event::Proc { .. })));

        // Giant-slayer: only against big game.
        let giant = Gear {
            giant: 0.2,
            ..Gear::NONE
        };
        assert_eq!(landed(&mut wearing(giant), LIGHT, |_| {}).0, 10.0);
        nearly(landed(&mut wearing(giant), LIGHT, elite).0, 12.0);

        // Together they add, and the Big Game Hunter's share multiplies
        // the sum.
        let both = Gear {
            cruel: 0.3,
            giant: 0.2,
            ..Gear::NONE
        };
        let reeling_elite = |e: &mut Enemy| {
            reeling(e);
            elite(e);
        };
        nearly(
            landed(&mut wearing(both), LIGHT, reeling_elite).0,
            10.0 * 1.5 * STAGGERED_DAMAGE,
        );
        let mut hunter = wearing(both);
        hunter.big_game = 1.25;
        nearly(
            landed(&mut hunter, LIGHT, reeling_elite).0,
            10.0 * 1.5 * 1.25 * STAGGERED_DAMAGE,
        );
    }

    #[test]
    fn magic_on_hit_worn_lands_with_a_swing_by_wisdom() {
        use crate::{
            items::{self, Attribute, Character, Class, ItemKind, Place, Slot},
            modifiers::{Modification, Modifier},
        };
        // A light swing by someone holding an axe with these on it.
        let swing = |on_hit: u32| {
            let mut ch = Character::new("Test", Class::Barbarian);
            ch.base.set(Attribute::Wisdom, 20);
            let axe = items::Item {
                id: items::ItemId(1),
                name: "Test axe".to_string(),
                rarity: items::Rarity::Rare,
                kind: ItemKind::Weapon {
                    kind: WeaponKind::Axe,
                    min_damage: 4,
                    max_damage: 8,
                },
                bonuses: items::Attributes::ZERO,
                item_level: 1,
                enchants: Vec::new(),
                modifiers: vec![Modification {
                    kind: Modifier::MagicOnHit,
                    power: on_hit,
                }],
            };
            assert!(ch.inventory.restore(Place::Equipped(Slot::MainHand), axe));
            landed(&mut wearing(Gear::of(&ch)), LIGHT, |_| {}).0
        };
        nearly(swing(0), 10.0);
        // By Wisdom: a fifth more at 20.
        nearly(swing(3), 10.0 + 3.0 * 1.2);
    }

    #[test]
    fn magic_on_hit_adds_its_points_to_a_hit_whatever_the_stroke_and_not_to_a_blast() {
        let runed = Gear {
            runed: 4.0,
            ..Gear::NONE
        };
        for how in [
            LIGHT,
            Hit::Swing(Stroke::Finisher),
            Hit::Swing(Stroke::Heavy { charge: 1.0 }),
            Hit::Shot,
        ] {
            nearly(landed(&mut wearing(runed), how, |_| {}).0, 14.0);
        }
        nearly(landed(&mut wearing(runed), Hit::Blast, |_| {}).0, 10.0);
        // The shares of the enchants do not grow its points.
        let slayer = Gear {
            giant: 0.5,
            ..runed
        };
        nearly(
            landed(&mut wearing(slayer), LIGHT, |e| e.elite = true).0,
            19.0,
        );
    }

    #[test]
    fn impact_lands_harder_on_an_enemys_footing() {
        let g = open_room();
        let land = |gear: Gear| {
            let mut e = dummy(Vec2::new(5.5, 3.5));
            let blow = Blow {
                damage: 1.0,
                dir: NORTH,
                knockback: 0.0,
                impact: e.stats.poise * 0.5,
            };
            strike_as(&mut wearing(gear), &g, &mut e, blow, LIGHT, &mut Vec::new());
            e
        };
        let plain = land(Gear::NONE);
        assert!(!plain.is_staggered());
        nearly(plain.poise, plain.stats.poise * 0.5);
        // Twice the impact: half its footing in one blow becomes all of it.
        let sundered = land(Gear {
            sunder: 1.0,
            ..Gear::NONE
        });
        assert!(sundered.is_staggered());
    }

    #[test]
    fn brittle_multiplies_the_impact_against_the_chilled_and_is_told_of_as_footing_breaks() {
        // The share of its footing a blow worth half of it leaves, and how
        // often Brittle was told of.
        let land = |gear: Gear, chilled: f32| {
            let mut e = dummy(Vec2::new(5.5, 3.5));
            e.chilled = chilled;
            let blow = Blow {
                damage: 1.0,
                dir: NORTH,
                knockback: 0.0,
                impact: e.stats.poise * 0.5,
            };
            let mut events = Vec::new();
            let g = open_room();
            strike_as(&mut wearing(gear), &g, &mut e, blow, LIGHT, &mut events);
            let left = if e.is_staggered() {
                0.0
            } else {
                e.poise / e.stats.poise
            };
            (left, count(&events, |e| *e == proc(Enchant::Brittle)))
        };
        let worn = |brittle: f32, sunder: f32| Gear {
            brittle,
            sunder,
            ..Gear::NONE
        };
        for (gear, chilled, left, told) in [
            // A sound footing is no more brittle than ever.
            (worn(1.0, 0.0), 0.0, 0.5, 0),
            (worn(0.5, 0.0), 2.0, 0.25, 0),
            // On top of what a modifier adds.
            (worn(0.2, 0.5), 2.0, 0.1, 0),
            (worn(1.0, 0.0), 2.0, 0.0, 1),
            // One broken without its help is none of its doing.
            (worn(1.0, 1.0), 0.0, 0.0, 0),
        ] {
            let got = land(gear, chilled);
            nearly(got.0, left);
            assert_eq!(got.1, told, "{gear:?}");
        }
    }

    #[test]
    fn rending_draws_blood_from_the_staggered_with_a_direct_hit_alone() {
        use crate::{combat::rules::BLEED_DOSE, poison::Lasting};
        let reeling = |e: &mut Enemy| {
            e.mind = Mind::Staggered {
                t: 0.0,
                length: 1.0,
            }
        };
        // How hard it bleeds after one blow, which would break any footing.
        let bled = |how: Hit, unbidden: bool, prepare: &dyn Fn(&mut Enemy)| {
            let mut f = wearing(Gear {
                rending: 0.5,
                ..Gear::NONE
            });
            (f.knack.bleed, f.knack.hushed) = (20.0, unbidden);
            let mut e = dummy(Vec2::new(5.5, 3.5));
            prepare(&mut e);
            let blow = Blow {
                damage: 10.0,
                dir: NORTH,
                knockback: 0.0,
                impact: e.stats.poise,
            };
            let mut events = Vec::new();
            strike_as(&mut f, &open_room(), &mut e, blow, how, &mut events);
            let bleeds = e.ails.get(Lasting::Bleed).map_or(0.0, |on| on.strength);
            // It is told of when it drew blood, and only then.
            let told = count(&events, |e| *e == proc(Enchant::Rending));
            assert_eq!(told, usize::from(bleeds > 0.0));
            bleeds
        };
        for how in [LIGHT, Hit::Shot] {
            nearly(bled(how, false, &reeling), 0.5 * 20.0 * BLEED_DOSE);
        }
        // Not off a blast, nor a shot a rule loosed, nor from one that the
        // blow itself staggers or kills.
        assert_eq!(bled(Hit::Blast, false, &reeling), 0.0);
        assert_eq!(bled(Hit::Shot, true, &reeling), 0.0);
        assert_eq!(bled(LIGHT, false, &|_| {}), 0.0);
        let dying = |e: &mut Enemy| {
            reeling(e);
            e.health = 1.0;
        };
        assert_eq!(bled(LIGHT, false, &dying), 0.0);
    }

    #[test]
    fn barbed_oil_draws_blood_with_every_direct_hit_until_it_is_spent() {
        use crate::{combat::rules::BLEED_DOSE, poison::Lasting};
        let mut f = Fighter {
            oiled: 3,
            coated: 2,
            venom: 1.0,
            ..Fighter::default()
        };
        f.knack.bleed = 20.0;
        let blow = Blow {
            damage: 1.0,
            dir: NORTH,
            knockback: 0.0,
            impact: 0.0,
        };
        let mut hit = |how: Hit, unbidden: bool, prepare: &dyn Fn(&mut Enemy)| {
            f.knack.hushed = unbidden;
            let mut e = dummy(Vec2::new(5.5, 3.5));
            prepare(&mut e);
            strike_as(&mut f, &open_room(), &mut e, blow, how, &mut Vec::new());
            let bleeds = e.ails.get(Lasting::Bleed).map_or(0.0, |on| on.strength);
            (bleeds, f.oiled, f.coated)
        };
        let dose = 20.0 * BLEED_DOSE;
        // Not off a blast's edge, nor a shot a rule loosed, nor on the dead,
        // and none of those costs any.
        assert_eq!(hit(Hit::Blast, false, &|_| {}), (0.0, 3, 2));
        assert_eq!(hit(Hit::Shot, true, &|_| {}), (0.0, 3, 2));
        let dying = |e: &mut Enemy| e.health = 0.5;
        assert_eq!(hit(LIGHT, false, &dying), (0.0, 3, 2));
        // It shares a blade with venom, and each counts its own hits.
        assert_eq!(hit(Hit::Shot, false, &|_| {}), (dose, 2, 2));
        assert_eq!(hit(LIGHT, false, &|_| {}), (dose, 1, 1));
        assert_eq!(
            hit(Hit::Swing(Stroke::Finisher), false, &|_| {}),
            (dose, 0, 0)
        );
        assert_eq!(hit(LIGHT, false, &|_| {}), (0.0, 0, 0));
    }

    #[test]
    fn leeching_gives_back_health_from_a_blow_and_half_as_much_from_a_shot() {
        let leech = Gear {
            leech: 0.1,
            ..Gear::NONE
        };
        let hurt = |gear: Gear| {
            let mut f = wearing(gear);
            f.health = 40.0;
            f
        };
        for (how, back) in [(LIGHT, 1.0), (Hit::Shot, 0.5), (Hit::Blast, 0.5)] {
            let mut f = hurt(leech);
            landed(&mut f, how, |_| {});
            nearly(f.health, 40.0 + back);
        }
        // It adds to what the Bloodinfused's frenzy gives.
        let mut f = hurt(leech);
        f.life_steal = 0.25;
        landed(&mut f, LIGHT, |_| {});
        nearly(f.health, 43.5);
        // Never past full, and nothing for the dead.
        let mut f = wearing(leech);
        f.health = f.max_health - 0.2;
        landed(&mut f, LIGHT, |_| {});
        assert_eq!(f.health, f.max_health);
        let mut f = wearing(leech);
        f.health = 0.0;
        landed(&mut f, LIGHT, |_| {});
        assert_eq!(f.health, 0.0);
    }

    #[test]
    fn berserk_rises_evenly_as_health_falls_to_a_quarter() {
        let mut f = wearing(Gear {
            berserk: 0.3,
            ..Gear::NONE
        });
        let full = f.max_health;
        assert_eq!(f.fury(), 0.0);
        for (share, fury) in [(0.625, 0.15), (0.25, 0.3), (0.1, 0.3), (0.0, 0.3)] {
            f.health = full * share;
            nearly(f.fury(), fury);
        }
        f.health = full * 0.25;
        nearly(landed(&mut f, LIGHT, |_| {}).0, 13.0);
        nearly(landed(&mut f, Hit::Blast, |_| {}).0, 13.0);
        // Nothing without it, however hurt.
        let mut f = Fighter::default();
        f.health = 1.0;
        assert_eq!(f.fury(), 0.0);
    }

    #[test]
    fn defiant_hits_harder_while_a_ward_holds_and_no_longer() {
        let mut f = wearing(Gear {
            defiant: 0.2,
            berserk: 0.3,
            ..Gear::NONE
        });
        let hit = |f: &mut Fighter, how| {
            let (dealt, events) = landed(f, how, |_| {});
            (dealt, events.contains(&proc(Enchant::Defiant)))
        };
        assert_eq!(hit(&mut f, LIGHT), (10.0, false));
        f.ward(0.1);
        for how in [LIGHT, Hit::Shot, Hit::Blast] {
            assert_eq!(hit(&mut f, how), (12.0, true), "{how:?}");
        }
        // It adds with the others, and is gone with the last of the Ward,
        // soaked up or run out.
        f.health = 0.25 * f.max_health;
        nearly(hit(&mut f, LIGHT).0, 15.0);
        f.health = f.max_health;
        f.suffer(f.knack.ward, &mut Vec::new());
        assert_eq!(f.health, f.max_health);
        assert_eq!(hit(&mut f, LIGHT), (10.0, false));
        f.ward(0.1);
        f.tick_gear(false, rules::WARD_TIME);
        assert_eq!(hit(&mut f, LIGHT), (10.0, false));
        // A Ward alone is nothing to a blow.
        let mut f = Fighter::default();
        f.ward(0.1);
        assert_eq!(hit(&mut f, LIGHT), (10.0, false));
    }

    #[test]
    fn steady_builds_while_standing_still_and_a_shot_takes_it_as_it_is_loosed() {
        let g = open_room();
        let steady = Gear {
            steady: 0.2,
            ..Gear::NONE
        };
        let moving = Controls {
            move_dir: Vec2::X,
            ..Controls::default()
        };
        let mut player = Vec2::new(5.5, 4.5);
        let mut c = armed(WeaponKind::Bow, 10.0);
        c.fighter.gear = steady;
        assert_eq!(c.fighter.steadiness(), 0.0);
        idle(&mut c, &mut player, STEADY_TIME / 2.0);
        nearly(c.fighter.steadiness(), 0.1);
        idle(&mut c, &mut player, STEADY_TIME);
        nearly(c.fighter.steadiness(), 0.2);
        // A step loses it at once, and so does a dodge.
        drive(&mut c, &g, &mut player, NORTH, moving, DT);
        assert_eq!(c.fighter.steadiness(), 0.0);
        idle(&mut c, &mut player, STEADY_TIME);
        drive(&mut c, &g, &mut player, NORTH, dodge(Vec2::ZERO), 2.0 * DT);
        assert_eq!(c.fighter.steadiness(), 0.0);

        // An arrow loosed from a standstill carries the whole share.
        let shoot = |gear: Gear, controls: Controls| {
            let mut player = Vec2::new(5.5, 4.5);
            let mut c = armed(WeaponKind::Bow, 10.0);
            c.fighter.gear = gear;
            c.enemies.push(dummy(player + NORTH * 3.0));
            drive(&mut c, &g, &mut player, NORTH, Controls::default(), 2.0);
            drive(&mut c, &g, &mut player, NORTH, controls, 1.0);
            1000.0 - c.enemies[0].health
        };
        let held = Controls {
            attack_held: true,
            ..Controls::default()
        };
        let loosed = shoot(steady, held);
        let arrows = (loosed / 12.0).round();
        assert!(arrows >= 1.0);
        nearly(loosed, arrows * 12.0);
        // Loosed on the move, none of it; and none without the enchant.
        let strafing = Controls {
            attack_held: true,
            ..moving
        };
        nearly(shoot(steady, strafing), arrows * 10.0);
        nearly(shoot(Gear::NONE, held), arrows * 10.0);

        // A swing takes it as it lands.
        let mut f = wearing(steady);
        f.still = STEADY_TIME;
        nearly(landed(&mut f, LIGHT, |_| {}).0, 12.0);
        // A shot has had its share already.
        nearly(landed(&mut f, Hit::Shot, |_| {}).0, 10.0);
    }

    #[test]
    fn a_blow_that_lands_flows_into_the_next_and_one_that_misses_does_not() {
        let g = open_room();
        let mut player = Vec2::new(5.5, 4.5);
        // The recovery of the first blow, as it goes on from landing.
        let mut recovery = |set: &dyn Fn(&mut Combat)| {
            let mut c = armed(WeaponKind::Sword, 1.0);
            c.fighter.flow = 0.3;
            c.enemies.push(dummy(Vec2::new(5.5, 3.6)));
            set(&mut c);
            let (windup, full) = c.fighter.swing_times();
            one_attack(&mut c, &g, &mut player, NORTH, windup + 0.05);
            assert!(matches!(c.fighter.swing, Swing::Recovering { .. }));
            (c.fighter.swing_times().1 / full, c)
        };
        let nearly = |a: f32, b: f32| (a - b).abs() < 1e-4;
        let (share, mut c) = recovery(&|_| {});
        assert!(nearly(share, 0.7), "{share}");
        // The next blow has its whole windup, and earns its own.
        let mut at = Vec2::new(5.5, 4.5);
        run(&mut c, &g, &mut at, NORTH, false, 0.5);
        assert_eq!(c.fighter.swing, Swing::Ready);
        c.enemies.clear();
        run(&mut c, &g, &mut at, NORTH, true, DT);
        assert!(!c.fighter.flowing);
        // At the air, nothing is saved; nor by breaking a barrel.
        assert!(nearly(recovery(&|c| c.enemies.clear()).0, 1.0));
        // Nor with less stamina than the blow costs: an arm that is spent.
        let spent = |c: &mut Combat| c.fighter.stamina = LIGHT_COST - 1.0;
        assert!(nearly(recovery(&spent).0, 1.0));
        // Nor by anyone without the passive.
        assert!(nearly(recovery(&|c| c.fighter.flow = 0.0).0, 1.0));
    }

    #[test]
    fn a_heavy_that_lands_takes_as_long_to_recover_from_as_ever() {
        let g = open_room();
        let mut player = Vec2::new(5.5, 4.5);
        let mut c = armed(WeaponKind::Sword, 1.0);
        c.fighter.flow = 0.3;
        c.enemies.push(dummy(Vec2::new(5.5, 3.6)));
        let mut events = Vec::new();
        let mut held = Controls {
            attack_pressed: true,
            attack_held: true,
            ..Controls::default()
        };
        while count(&events, |e| matches!(e, Event::SwingHit { .. })) == 0 {
            c.tick(&g, &mut player, NORTH, held, DT, &mut events);
            held.attack_pressed = false;
            assert!(events.len() < 50);
        }
        assert!(matches!(c.fighter.stroke, Stroke::Heavy { .. }));
        assert!(!c.fighter.flowing);
    }

    #[test]
    fn flurry_counts_hits_in_a_row_quickens_the_swing_and_is_lost_to_a_miss() {
        let g = open_room();
        let mut player = Vec2::new(5.5, 4.5);
        let mut c = armed(WeaponKind::Sword, 1.0);
        c.fighter.gear = Gear {
            flurry: 0.05,
            ..Gear::NONE
        };
        // Two in reach of one swing.
        c.enemies.push(dummy(Vec2::new(5.1, 3.6)));
        c.enemies.push(dummy(Vec2::new(5.9, 3.6)));
        let (windup, recover) = c.fighter.swing_times();
        let mut events = Vec::new();
        for n in 1..=FLURRY_MAX + 1 {
            events.extend(one_attack(&mut c, &g, &mut player, NORTH, 0.6));
            // One swing is one hit, though it reached both.
            assert_eq!(c.fighter.flurry, n.min(FLURRY_MAX));
            assert!(c.enemies.iter().all(|e| e.health < 1000.0));
        }
        // It says so once, on reaching its full count.
        assert_eq!(count(&events, |e| *e == proc(Enchant::Flurry)), 1);
        let (w, r) = c.fighter.swing_times();
        nearly(w, windup / 1.25);
        nearly(r, recover / 1.25);
        nearly(c.fighter.haste(), 1.25);

        // A swing at the air loses the lot.
        c.enemies.clear();
        one_attack(&mut c, &g, &mut player, NORTH, 0.6);
        assert_eq!(c.fighter.flurry, 0);
        assert_eq!(c.fighter.swing_times(), (windup, recover));

        // And it lapses if no hit follows the last in time.
        c.enemies.push(dummy(player + NORTH));
        one_attack(&mut c, &g, &mut player, NORTH, 0.6);
        assert_eq!(c.fighter.flurry, 1);
        idle(&mut c, &mut player, FLURRY_WINDOW - 0.6);
        assert_eq!(c.fighter.flurry, 1, "the window runs from the hit");
        idle(&mut c, &mut player, 0.6);
        assert_eq!(c.fighter.flurry, 0);

        // Arrows count as they strike, and one spent on a wall is a miss.
        let mut c = armed(WeaponKind::Bow, 1.0);
        c.fighter.gear = Gear {
            flurry: 0.05,
            ..Gear::NONE
        };
        c.enemies.push(dummy(player + NORTH * 2.0));
        one_attack(&mut c, &g, &mut player, NORTH, 1.0);
        one_attack(&mut c, &g, &mut player, NORTH, 1.0);
        assert_eq!(c.fighter.flurry, 2);
        c.enemies.clear();
        one_attack(&mut c, &g, &mut player, NORTH, 1.5);
        assert_eq!(c.fighter.flurry, 0);

        // Without the enchant nothing is counted.
        let mut c = armed(WeaponKind::Sword, 1.0);
        c.enemies.push(dummy(player + NORTH));
        let events = one_attack(&mut c, &g, &mut player, NORTH, 0.6);
        assert_eq!(c.fighter.flurry, 0);
        assert!(!events.iter().any(|e| matches!(e, Event::Proc { .. })));
    }

    #[test]
    fn riposte_answers_a_parry_with_one_harder_swing() {
        let g = open_room();
        let windup = EnemyKind::Skeleton.base().windup;
        let lead = PARRY_WINDOW - 0.06;
        let parry = |gear: Gear| {
            let (mut c, mut player) = duel();
            c.fighter.gear = gear;
            c.fighter.weapon = Weapon::of(WeaponKind::Sword, 10.0);
            c.enemies[0].health = 1000.0;
            idle(&mut c, &mut player, windup - lead);
            let events = drive(&mut c, &g, &mut player, NORTH, guard(), lead + DT);
            assert!(events.contains(&Event::Parried));
            (c, player)
        };
        let riposte = Gear {
            riposte: 0.5,
            ..Gear::NONE
        };
        let (mut c, mut player) = parry(riposte);
        assert!(c.fighter.riposte > RIPOSTE_WINDOW - 0.1);
        assert!(c.enemies[0].is_staggered());
        let events = one_attack(&mut c, &g, &mut player, NORTH, 0.5);
        // Half as much again, on top of what its stagger gives.
        nearly(1000.0 - c.enemies[0].health, 10.0 * 1.5 * STAGGERED_DAMAGE);
        assert_eq!(count(&events, |e| *e == proc(Enchant::Riposte)), 1);
        assert_eq!(c.fighter.riposte, 0.0);
        // The swing after it is an ordinary one.
        c.enemies[0] = dummy(c.enemies[0].pos);
        let events = one_attack(&mut c, &g, &mut player, NORTH, 0.5);
        nearly(1000.0 - c.enemies[0].health, 10.0);
        assert!(!events.contains(&proc(Enchant::Riposte)));

        // Left unanswered, the opening closes.
        let (mut c, mut player) = parry(riposte);
        c.enemies[0] = dummy(c.enemies[0].pos);
        idle(&mut c, &mut player, RIPOSTE_WINDOW + DT);
        assert_eq!(c.fighter.riposte, 0.0);
        one_attack(&mut c, &g, &mut player, NORTH, 0.5);
        nearly(1000.0 - c.enemies[0].health, 10.0);

        // A parry arms nothing for one without it.
        let (c, _) = parry(Gear::NONE);
        assert_eq!(c.fighter.riposte, 0.0);
    }

    #[test]
    fn thorns_cost_an_attacker_a_share_of_a_blow_that_lands_or_is_blocked() {
        let g = open_room();
        let stats = EnemyKind::Skeleton.base();
        let thorns = Gear {
            thorns: 0.5,
            ..Gear::NONE
        };
        let fight = |gear: Gear, controls: Controls| {
            let (mut c, mut player) = duel();
            c.fighter.gear = gear;
            let events = drive(&mut c, &g, &mut player, NORTH, controls, stats.windup + 0.1);
            (c, events)
        };
        // A blow that lands.
        let (c, events) = fight(thorns, Controls::default());
        assert!(events.iter().any(|e| matches!(e, Event::PlayerHit { .. })));
        nearly(stats.max_health - c.enemies[0].health, stats.damage * 0.5);
        assert_eq!(count(&events, |e| *e == proc(Enchant::Thorns)), 1);
        // It is not shoved or unsteadied by them.
        assert!(!c.enemies[0].is_staggered());
        assert_eq!(c.enemies[0].poise, stats.poise);
        assert_eq!(c.enemies[0].knock, Vec2::ZERO);

        // A blow taken on the guard: the same share of the whole blow.
        let (c, events) = fight(thorns, guard());
        assert!(events.iter().any(|e| matches!(e, Event::Blocked { .. })));
        nearly(stats.max_health - c.enemies[0].health, stats.damage * 0.5);

        // Nothing without them.
        let (c, events) = fight(Gear::NONE, Controls::default());
        assert_eq!(c.enemies[0].health, stats.max_health);
        assert!(!events.iter().any(|e| matches!(e, Event::Proc { .. })));

        // A parried blow never reached them.
        let (mut c, mut player) = duel();
        c.fighter.gear = thorns;
        let lead = PARRY_WINDOW - 0.06;
        idle(&mut c, &mut player, stats.windup - lead);
        let events = drive(&mut c, &g, &mut player, NORTH, guard(), lead + DT);
        assert!(events.contains(&Event::Parried));
        assert_eq!(c.enemies[0].health, stats.max_health);
        assert!(!events.contains(&proc(Enchant::Thorns)));

        // They can be the death of it, and that is a kill like any other.
        let (mut c, mut player) = duel();
        c.fighter.gear = Gear {
            reaver: 10.0,
            ..thorns
        };
        c.enemies[0].health = 1.0;
        let events = idle(&mut c, &mut player, stats.windup + 0.1);
        let at = |f: &dyn Fn(&Event) -> bool| events.iter().position(f).unwrap();
        let pricked = at(&|e| *e == proc(Enchant::Thorns));
        let died = at(&|e| matches!(e, Event::EnemyDied { .. }));
        let reaped = at(&|e| *e == proc(Enchant::Reaver));
        assert!(pricked < died && died < reaped, "{events:?}");
        assert!(!c.enemies.iter().any(|e| e.is_alive()));
    }

    #[test]
    fn rimed_chills_whoever_s_blow_lands_or_is_blocked() {
        // How long an enemy of `kind`, chilled already for `was` seconds, is
        // chilled for by its blow at one in `stance`.
        let struck = |kind: EnemyKind, thorns: f32, stance: Stance, was: f32| {
            let mut f = wearing(Gear {
                rimed: 2.0,
                thorns,
                ..Gear::NONE
            });
            f.stance = stance;
            let mut e = Enemy::new(kind, false, 1, Vec2::new(5.5, 2.6));
            e.chilled = was;
            let (g, offset, mut events) = (open_room(), -NORTH * 0.8, Vec::new());
            let outcome = land_on_player(&g, &mut e, &mut f, 5.0, offset, NORTH, &mut events);
            let told = count(&events, |e| *e == proc(Enchant::Rimed));
            assert_eq!(f.frosted > 0.0, told > 0);
            // The next to strike is chilled only once the wait is over.
            if told > 0 && stance == Stance::Open {
                for (wait, chilled) in [(0.0, 0.0), (RIMED_EVERY, 2.0)] {
                    f.tick_gear(false, wait);
                    let mut next = Enemy::new(kind, false, 1, Vec2::new(5.5, 2.6));
                    let mut events = Vec::new();
                    land_on_player(&g, &mut next, &mut f, 5.0, offset, NORTH, &mut events);
                    assert_eq!(next.chilled, chilled);
                }
            }
            (outcome, e.chilled, told)
        };
        let guarding = |t: f32| Stance::Guarding { t };
        let dodging = Stance::Dodging { t: 0.0, dir: NORTH };
        let skeleton = |stance, was| struck(EnemyKind::Skeleton, 0.0, stance, was);
        assert_eq!(skeleton(Stance::Open, 0.0), (Outcome::Hit, 2.0, 1));
        assert_eq!(skeleton(guarding(1.0), 0.0), (Outcome::Blocked, 2.0, 1));
        assert_eq!(skeleton(guarding(0.0), 0.0), (Outcome::Parried, 0.0, 0));
        assert_eq!(skeleton(dodging, 0.0), (Outcome::Dodged, 0.0, 0));
        // One chilled for longer already is left as it is.
        assert_eq!(skeleton(Stance::Open, 0.5), (Outcome::Hit, 2.0, 1));
        assert_eq!(skeleton(Stance::Open, 4.0), (Outcome::Hit, 4.0, 0));
        // A boss is no exception; the dead are.
        let boss = struck(EnemyKind::Lord, 0.0, Stance::Open, 0.0);
        assert_eq!(boss, (Outcome::Hit, 2.0, 1));
        let slain = struck(EnemyKind::Skeleton, 1.0e3, Stance::Open, 0.0);
        assert_eq!(slain, (Outcome::Hit, 0.0, 0));
    }

    #[test]
    fn slipstream_gives_stamina_back_for_a_blow_dodged_once_a_dodge() {
        let g = open_room();
        let mut c = Combat::new();
        c.fighter.gear = Gear {
            slipstream: 15.0,
            ..Gear::NONE
        };
        let mut player = Vec2::new(2.5, 3.5);
        drive(&mut c, &g, &mut player, NORTH, dodge(Vec2::X), DT);
        let spent = c.fighter.stamina;
        assert_eq!(spent, MAX_STAMINA - DODGE_COST);
        let mut events = Vec::new();
        assert_eq!(
            c.fighter.receive(10.0, NORTH, NORTH, &mut events),
            Outcome::Dodged
        );
        assert_eq!(events, [Event::Evaded, proc(Enchant::Slipstream)]);
        assert_eq!(c.fighter.stamina, spent + 15.0);
        // A second blow through the same dodge gives nothing more.
        events.clear();
        c.fighter.receive(10.0, NORTH, NORTH, &mut events);
        assert_eq!(events, [Event::Evaded]);
        assert_eq!(c.fighter.stamina, spent + 15.0);

        // The next dodge pays again, and never past full.
        while c.fighter.stance != Stance::Open {
            idle(&mut c, &mut player, DT);
        }
        idle(&mut c, &mut player, DODGE_COOLDOWN);
        c.fighter.stamina = MAX_STAMINA;
        c.fighter.rested = 0.0;
        drive(&mut c, &g, &mut player, NORTH, dodge(Vec2::NEG_X), DT);
        c.fighter.stamina = MAX_STAMINA - 5.0;
        events.clear();
        c.fighter.receive(10.0, NORTH, NORTH, &mut events);
        assert_eq!(events, [Event::Evaded, proc(Enchant::Slipstream)]);
        assert_eq!(c.fighter.stamina, MAX_STAMINA);

        // Nothing without it.
        let mut c = Combat::new();
        drive(&mut c, &g, &mut player, NORTH, dodge(Vec2::X), DT);
        events.clear();
        c.fighter.receive(10.0, NORTH, NORTH, &mut events);
        assert_eq!(events, [Event::Evaded]);
        assert_eq!(c.fighter.stamina, MAX_STAMINA - DODGE_COST);
    }

    /// `kind` goes for a player who stands `far` east of it, wearing `gear`,
    /// and dodges at it once `arrives` says its blow is all but on them.
    /// Its footing is then what `left` makes of its full poise. Returns the
    /// fight a moment after the blow, and what happened from the dodge on.
    fn dodged(
        kind: EnemyKind,
        far: f32,
        gear: Gear,
        left: f32,
        arrives: impl Fn(&Enemy, Vec2) -> bool,
    ) -> (Combat, Vec<Event>) {
        let g = arena();
        let mut c = hardy(kind, Vec2::new(4.5, 6.0));
        c.fighter.gear = gear;
        let mut player = Vec2::new(4.5 + far, 6.0);
        let mut ticks = 0;
        while !arrives(&c.enemies[0], player) {
            run(&mut c, &g, &mut player, Vec2::NEG_X, false, DT);
            ticks += 1;
            assert!(ticks < 600, "{kind:?} never struck");
        }
        c.enemies[0].poise = left * c.enemies[0].stats.poise;
        c.enemies[0].since_hit = 0.0;
        let west = Vec2::NEG_X;
        let mut events = drive(&mut c, &g, &mut player, west, dodge(west), DT);
        events.extend(run(&mut c, &g, &mut player, west, false, 0.15));
        assert_eq!(count(&events, |e| *e == Event::Evaded), 1, "{kind:?}");
        assert_eq!(harms(&events), 0, "{kind:?}");
        (c, events)
    }

    /// [`dodged`] for each kind of blow an enemy lands in person: a swing,
    /// one that springs back after it, a charge, a slam and a hook.
    fn each_blow_dodged(gear: Gear, left: f32, check: impl Fn(EnemyKind, Combat, Vec<Event>)) {
        let swing = |e: &Enemy, _: Vec2| e.windup_progress().is_some_and(|p| p > 0.93);
        for (kind, far) in [(EnemyKind::Skeleton, 0.9), (EnemyKind::Spider, 0.8)] {
            let (c, events) = dodged(kind, far, gear, left, swing);
            check(kind, c, events);
        }
        let kind = EnemyKind::Ghoul;
        let (c, events) = dodged(kind, 3.0, gear, left, |e, player| {
            matches!(e.mind, Mind::Charging { .. })
                && e.pos.distance(player) < e.stats.radius + player::RADIUS + CHARGE_REACH + 0.5
        });
        check(kind, c, events);
        let kind = EnemyKind::TombGuardian;
        let (c, events) = dodged(kind, 1.2, gear, left, |e, _| {
            e.feat_progress()
                .is_some_and(|(feat, p)| feat == Feat::Slam && p > 0.95)
        });
        check(kind, c, events);
        let kind = EnemyKind::Gaoler;
        let (c, events) = dodged(kind, 5.0, gear, left, |e, player| {
            e.chain
                .is_some_and(|c| c.tip.distance(player) < player::RADIUS + 0.6)
        });
        check(kind, c, events);
    }

    #[test]
    fn feint_wears_at_the_footing_of_whoever_struck_and_says_so() {
        let feint = Gear {
            feint: 0.5,
            ..Gear::NONE
        };
        each_blow_dodged(feint, 1.0, |kind, c, events| {
            let e = &c.enemies[0];
            let parry = if kind.is_boss_tier() {
                PARRY_POISE
            } else {
                e.stats.poise
            };
            nearly(e.poise, e.stats.poise - 0.5 * parry);
            assert!(!e.is_staggered(), "{kind:?}");
            assert!(e.since_hit < 0.2, "{kind:?}");
            let at = events.iter().position(|e| *e == Event::Evaded).unwrap();
            assert_eq!(events[at + 1], proc(Enchant::Feint), "{kind:?}");
            assert_eq!(count(&events, |e| *e == proc(Enchant::Feint)), 1);
        });
        // Nothing without it, however unsteady they are.
        each_blow_dodged(Gear::NONE, 0.01, |kind, c, events| {
            let e = &c.enemies[0];
            nearly(e.poise, 0.01 * e.stats.poise);
            assert!(!e.is_staggered(), "{kind:?}");
            assert!(!events.iter().any(|e| matches!(e, Event::Proc { .. })));
        });
        // Nor for what does not come from an enemy in person.
        let mut c = Combat::new();
        c.fighter.gear = feint;
        let mut player = Vec2::new(5.5, 3.5);
        drive(&mut c, &open_room(), &mut player, NORTH, dodge(Vec2::X), DT);
        let mut events = Vec::new();
        c.fighter.receive(10.0, NORTH, NORTH, &mut events);
        assert_eq!(events, [Event::Evaded]);
    }

    #[test]
    fn a_footing_broken_by_feint_stops_whatever_kind_of_blow_it_was() {
        let feint = Gear {
            feint: 0.5,
            ..Gear::NONE
        };
        each_blow_dodged(feint, 0.25, |kind, mut c, events| {
            let at = events.iter().position(|e| *e == Event::Evaded).unwrap();
            // Told of after the stagger; and before it all, but for a hook
            // in the air, the blow itself.
            assert!(
                matches!(events[at + 1], Event::EnemyStaggered { kind: k, .. } if k == kind),
                "{events:?}"
            );
            assert_eq!(events[at + 2], proc(Enchant::Feint), "{kind:?}");
            let blow = |e: &Event| {
                matches!(
                    e,
                    Event::EnemyBlow { reached: true, .. } | Event::EnemyFeatDone { .. }
                )
            };
            assert!(
                kind == EnemyKind::Gaoler || blow(&events[at - 1]),
                "{events:?}"
            );
            // It reels for as long as a blow would have it, where it was
            // stopped: no spring back, no flying on, no chain in hand.
            let e = &c.enemies[0];
            assert!(
                matches!(e.mind, Mind::Staggered { length, .. } if length == e.stagger_time()),
                "{kind:?}: {:?}",
                e.mind
            );
            assert_eq!(sidesteps(&events), 0, "{kind:?}");
            assert!(!e.spent && e.chain.is_none() && e.knock == Vec2::ZERO);
            let stopped = e.pos;
            let mut player = Vec2::new(14.5, 6.0);
            run(&mut c, &arena(), &mut player, Vec2::NEG_X, false, 0.1);
            assert!(c.enemies[0].is_staggered(), "{kind:?}");
            assert_eq!(c.enemies[0].pos, stopped, "{kind:?}");
        });
    }

    #[test]
    fn feint_leaves_alone_the_reeling_the_dead_and_those_beyond_harm() {
        let fresh = || dummy(Vec2::new(5.5, 3.5));
        let reeling = Mind::Staggered {
            t: 0.2,
            length: 0.5,
        };
        let mut told = Vec::new();
        for prepare in [
            &(|e: &mut Enemy| e.mind = reeling) as &dyn Fn(&mut Enemy),
            &|e| e.mind = Mind::Dying { t: 0.0 },
            &|e| e.warded = true,
        ] {
            let mut e = fresh();
            prepare(&mut e);
            let before = e.clone();
            e.feinted(1.0, &mut told);
            assert_eq!(e, before);
        }
        assert!(told.is_empty(), "{told:?}");
    }

    /// A guard up long enough not to parry, worn with Resolve at `share`,
    /// with both skills waited for.
    fn resolute(share: f32) -> Fighter {
        Fighter {
            gear: Gear {
                resolve: share,
                ..Gear::NONE
            },
            cooldowns: [6.0, 1.0],
            cooldown_lengths: [8.0, 20.0],
            ..guarding(1.0)
        }
    }

    #[test]
    fn resolve_takes_a_share_of_each_whole_wait_off_what_is_left_and_says_so() {
        let mut f = resolute(0.1);
        let mut events = Vec::new();
        f.receive(10.0, NORTH, NORTH, &mut events);
        assert!(matches!(events[0], Event::Blocked { .. }));
        assert_eq!(events[1..], [proc(Enchant::Resolve)]);
        // Never below nothing, and one that is over is over.
        nearly(f.cooldowns[0], 5.2);
        assert_eq!((f.cooldowns[1], f.cooldown_lengths), (0.0, [8.0, 0.0]));

        // Nothing without it, nor for a blow parried, too heavy for the
        // guard, or that comes from behind it.
        let tired = Fighter {
            stamina: 1.0,
            ..resolute(0.1)
        };
        let parrying = Fighter {
            stance: Stance::Guarding { t: 0.0 },
            ..resolute(0.1)
        };
        for (mut f, from, outcome) in [
            (resolute(0.0), NORTH, Outcome::Blocked),
            (parrying, NORTH, Outcome::Parried),
            (tired, NORTH, Outcome::Hit),
            (resolute(0.1), -NORTH, Outcome::Hit),
        ] {
            let mut events = Vec::new();
            assert_eq!(f.receive(10.0, from, NORTH, &mut events), outcome);
            assert!(!events.contains(&proc(Enchant::Resolve)), "{outcome:?}");
            assert_eq!(f.cooldowns, [6.0, 1.0], "{outcome:?}");
        }
    }

    #[test]
    fn resolve_counts_one_block_a_second_and_only_one_with_a_skill_to_hurry() {
        let blocked = |f: &mut Fighter| {
            let mut events = Vec::new();
            assert_eq!(f.receive(1.0, NORTH, NORTH, &mut events), Outcome::Blocked);
            events.contains(&proc(Enchant::Resolve))
        };
        let mut f = resolute(0.1);
        assert!(blocked(&mut f));
        assert!(!blocked(&mut f));
        nearly(f.cooldowns[0], 5.2);
        f.tick_gear(false, RESOLVE_EVERY - DT);
        assert!(!blocked(&mut f));
        f.tick_gear(false, 2.0 * DT);
        assert!(blocked(&mut f));
        nearly(f.cooldowns[0], 4.4);

        // With no skill waited for it is silent, and the second is not
        // spent.
        let mut f = Fighter {
            cooldowns: [0.0; SLOTS],
            cooldown_lengths: [0.0; SLOTS],
            ..resolute(0.1)
        };
        assert!(!blocked(&mut f));
        assert_eq!(f.resolved, 0.0);

        // Nor does it work while Iron Body is up.
        let mut f = Fighter {
            iron: 1.0,
            ..resolute(0.1)
        };
        assert!(!blocked(&mut f));
        assert_eq!((f.cooldowns, f.resolved), ([6.0, 1.0], 0.0));
        f.iron = 0.0;
        assert!(blocked(&mut f));
    }

    #[test]
    fn a_kill_gives_back_what_reaver_and_siphoning_promise_and_marks_plunder() {
        let gear = Gear {
            reaver: 10.0,
            siphon: 4.0,
            plunder: 0.5,
            ..Gear::NONE
        };
        let tired = || {
            let mut f = wearing(gear);
            f.stamina = 20.0;
            f.mana = 5.0;
            f
        };
        let dying = |e: &mut Enemy| e.health = 1.0;
        let mut f = tired();
        let (_, events) = landed(&mut f, Hit::Swing(Stroke::Finisher), dying);
        // The death, then what it gave, plunder first.
        assert!(matches!(events[0], Event::Struck { .. }));
        assert!(matches!(events[1], Event::EnemyDied { .. }));
        assert_eq!(
            events[2..],
            [
                proc(Enchant::Plunder),
                proc(Enchant::Reaver),
                proc(Enchant::Siphoning)
            ]
        );
        assert_eq!((f.stamina, f.mana), (30.0, 9.0));

        // Only the finisher and the heavy plunder.
        for (how, plunders) in [
            (Hit::Swing(Stroke::Heavy { charge: 0.0 }), true),
            (LIGHT, false),
            (Hit::Shot, false),
            (Hit::Blast, false),
        ] {
            let (_, events) = landed(&mut tired(), how, dying);
            assert_eq!(
                events.contains(&proc(Enchant::Plunder)),
                plunders,
                "{how:?}"
            );
            assert!(events.contains(&proc(Enchant::Reaver)), "{how:?}");
        }

        // A blow that does not kill gives nothing; nor does a kill past full.
        let mut f = tired();
        let (_, events) = landed(&mut f, Hit::Swing(Stroke::Finisher), |_| {});
        assert!(!events.iter().any(|e| matches!(e, Event::Proc { .. })));
        assert_eq!((f.stamina, f.mana), (20.0, 5.0));
        let mut f = wearing(gear);
        let (stamina, mana) = (f.max_stamina, f.max_mana);
        f.stamina = stamina - 1.0;
        f.mana = mana - 1.0;
        landed(&mut f, LIGHT, dying);
        assert_eq!((f.stamina, f.mana), (stamina, mana));

        // And nothing is said by one who wears none of them.
        let (_, events) = landed(&mut Fighter::default(), Hit::Swing(Stroke::Finisher), dying);
        assert_eq!(events.len(), 2);
    }

    #[test]
    fn the_steady_enchants_are_told_of_when_they_had_a_hand_in_a_blow() {
        let reeling = |e: &mut Enemy| {
            e.mind = Mind::Staggered {
                t: 0.0,
                length: 1.0,
            }
        };
        let elite = |e: &mut Enemy| e.elite = true;
        let plain = |_: &mut Enemy| {};
        let told = |f: &mut Fighter, how, prepare: &dyn Fn(&mut Enemy)| {
            let (_, events) = landed(f, how, prepare);
            // After the blow they had a hand in.
            let at = |f: &dyn Fn(&Event) -> bool| events.iter().position(f);
            let blow = at(&|e| matches!(e, Event::Struck { .. }));
            let first = at(&|e| matches!(e, Event::Proc { .. }));
            assert!(blow.is_some() && first.is_none_or(|i| Some(i) > blow));
            events
                .into_iter()
                .filter_map(|e| match e {
                    Event::Proc { enchant } => Some(enchant),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        let all = Gear {
            leech: 0.1,
            runed: 2.0,
            sunder: 0.5,
            cruel: 0.3,
            giant: 0.2,
            steady: 0.2,
            berserk: 0.3,
            ..Gear::NONE
        };
        // Whole, on the move and against a sound and ordinary enemy, none
        // has anything to do.
        assert_eq!(told(&mut wearing(all), LIGHT, &plain), []);
        assert_eq!(told(&mut wearing(all), Hit::Blast, &plain), []);
        // Against big game, and against the staggered.
        assert_eq!(
            told(&mut wearing(all), LIGHT, &elite),
            [Enchant::GiantSlayer]
        );
        assert_eq!(told(&mut wearing(all), LIGHT, &reeling), [Enchant::Cruel]);
        // Badly hurt, health comes back and the blood is up; a scratch is
        // only healed.
        for (share, want) in [
            (0.3, vec![Enchant::Leeching, Enchant::Berserk]),
            (0.9, vec![Enchant::Leeching]),
        ] {
            let mut f = wearing(all);
            f.health = share * f.max_health;
            assert_eq!(told(&mut f, LIGHT, &plain), want);
        }
        // Stood still long enough: with a swing, but with a shot as it was
        // loosed and not as it lands.
        let mut f = wearing(all);
        f.still = STEADY_TIME;
        assert_eq!(told(&mut f, LIGHT, &plain), [Enchant::Steady]);
        assert_eq!(told(&mut f, Hit::Shot, &plain), []);
        let mut c = armed(WeaponKind::Bow, 10.0);
        c.fighter.gear = all;
        for (still, count) in [(0.0, 1), (STEADY_TIME, 2)] {
            c.fighter.still = still;
            let mut events = Vec::new();
            let from = Vec2::new(5.5, 4.5);
            c.fire(&open_room(), ShotKind::Arrow, from, NORTH, &mut events);
            assert_eq!(events.len(), count);
            assert_eq!(events.contains(&proc(Enchant::Steady)), count == 2);
        }
        // And nothing of what is not worn.
        let mut f = Fighter {
            health: 1.0,
            still: STEADY_TIME,
            ..Fighter::default()
        };
        assert_eq!(told(&mut f, LIGHT, &elite), []);
    }

    #[test]
    fn quiet_brings_an_enemys_notice_nearer() {
        let notice = EnemyKind::Skeleton.base().notice;
        let watch = |muffle: f32, dist: f32| {
            let mut c = with_enemy(EnemyKind::Skeleton, Vec2::new(1.5, 3.5));
            c.fighter.gear = Gear {
                muffle,
                ..Gear::NONE
            };
            let mut player = Vec2::new(1.5 + dist, 3.5);
            idle(&mut c, &mut player, 0.2);
            c.enemies[0].mind != Mind::Idle
        };
        assert!(notice > 5.0 && notice * 0.5 < 5.0);
        assert!(watch(0.0, 5.0));
        assert!(!watch(0.5, 5.0));
        assert!(watch(0.5, notice * 0.5 - 0.1));
        // It is heard from nearer too: right behind it is too near either way.
        assert!(watch(0.5, HEARING * 0.5 - 0.1));
    }

    #[test]
    fn vigil_quickens_healths_return_only_while_no_enemy_has_noticed() {
        let mended = |enemy: Option<Enemy>| {
            let mut c = Combat::new();
            c.fighter.gear = Gear {
                vigil: 2.0,
                ..Gear::NONE
            };
            c.fighter.health_regen = 1.0;
            c.fighter.health = 10.0;
            c.enemies.extend(enemy);
            // Far across the room from where any enemy is put.
            let mut player = Vec2::new(10.5, 5.5);
            idle(&mut c, &mut player, 1.0);
            c.fighter.health - 10.0
        };
        let far = Vec2::new(1.5, 1.5);
        // An empty floor, or one whose enemies stand unaware: three times
        // as fast.
        assert!((mended(None) - 3.0).abs() < 1e-2);
        let unaware = Enemy::new(EnemyKind::Skeleton, false, 1, far);
        assert_eq!(unaware.mind, Mind::Idle);
        assert!((mended(Some(unaware)) - 3.0).abs() < 1e-2);
        // One that has noticed: as fast as ever.
        assert!((mended(Some(dummy(far))) - 1.0).abs() < 1e-2);
        // A body on its way down no longer counts.
        let mut dying = dummy(far);
        dying.mind = Mind::Dying { t: 0.0 };
        assert!((mended(Some(dying)) - 3.0).abs() < 1e-2);
    }
    // ----- armour (spec 4.3) -------------------------------------------------

    #[test]
    fn armour_turns_more_of_a_light_blow_than_of_a_heavy_one() {
        // None worn, none turned; nor of a blow that is no blow.
        assert_eq!(turned(0.0, 8.0), 0.0);
        assert_eq!(turned(-5.0, 8.0), 0.0);
        assert_eq!(turned(27.0, 0.0), 0.0);
        for junk in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(turned(junk, 8.0), 0.0);
            assert_eq!(turned(27.0, junk), 0.0);
        }
        // A whole plain kit against a skeleton's bare hand: about three
        // parts in ten.
        let bare = EnemyKind::Skeleton.base().damage;
        nearly(turned(27.0, bare), 27.0 / (27.0 + ARMOUR_WEIGHT * bare));
        assert!((0.25..0.4).contains(&turned(27.0, bare)));
        // As many points as the blow weighs turn half of it.
        nearly(turned(ARMOUR_WEIGHT * bare, bare), 0.5);
        // More armour turns more, a heavier blow loses less, and no amount
        // turns it all.
        let blows = [
            EnemyKind::Ghoul,
            EnemyKind::Skeleton,
            EnemyKind::Brute,
            EnemyKind::Lord,
        ]
        .map(|kind| kind.base().damage);
        for armour in [8.0, 27.0, 68.0] {
            for pair in blows.windows(2) {
                assert!(pair[0] < pair[1]);
                assert!(turned(armour, pair[0]) > turned(armour, pair[1]));
            }
            for blow in blows {
                assert!(turned(armour, blow) < turned(armour + 10.0, blow));
                assert!(turned(armour, blow) < ARMOUR_CAP);
            }
        }
        assert_eq!(turned(1.0e9, 8.0), ARMOUR_CAP);
        // A kit that keeps pace with the floor turns the same share: both
        // grow alike with depth.
        for depth in [1, 5, 20] {
            let deeper = enemy_stats(EnemyKind::Skeleton, false, depth).damage / bare;
            nearly(turned(27.0 * deeper, bare * deeper), turned(27.0, bare));
        }
    }

    #[test]
    fn a_blow_that_lands_or_is_blocked_loses_what_the_armour_turns() {
        let armoured = |stance: Stance| Fighter {
            armour: 27.0,
            stance,
            ..Fighter::default()
        };
        // A skeleton's bare hand.
        let blow = EnemyKind::Skeleton.base().damage;
        let through = blow * (1.0 - turned(27.0, blow));

        // A blow that lands: less of it, and the event says how much.
        let mut f = armoured(Stance::Open);
        let mut events = Vec::new();
        assert_eq!(f.receive(blow, NORTH, NORTH, &mut events), Outcome::Hit);
        nearly(PLAYER_MAX_HEALTH - f.health, through);
        nearly(f.armoured(blow), through);
        assert!(
            matches!(events[..], [Event::PlayerHit { damage }] if (damage - through).abs() < 1e-4)
        );
        // The boss's heavier blow loses the smaller share.
        let mut f = armoured(Stance::Open);
        let heavy = EnemyKind::Lord.base().damage;
        f.receive(heavy, NORTH, NORTH, &mut events);
        let lost = 1.0 - (PLAYER_MAX_HEALTH - f.health) / heavy;
        assert!(lost > 0.0 && lost < turned(27.0, blow) / 2.0, "{lost}");

        // A blow on the guard: the guard's share of what the armour let by,
        // for the whole blow's cost in stamina.
        let mut f = armoured(Stance::Guarding { t: 1.0 });
        let mut bare = guarding(1.0);
        events.clear();
        assert_eq!(f.receive(blow, NORTH, NORTH, &mut events), Outcome::Blocked);
        bare.receive(blow, NORTH, NORTH, &mut Vec::new());
        nearly(PLAYER_MAX_HEALTH - f.health, through * WEAPON_BLOCK);
        assert!(
            matches!(events[..], [Event::Blocked { damage }] if (damage - through * WEAPON_BLOCK).abs() < 1e-4)
        );
        assert_eq!(f.stamina, bare.stamina);
        nearly(PLAYER_MAX_HEALTH - bare.health, blow * WEAPON_BLOCK);

        // A broken guard lets the blow land, on the armour still.
        let mut f = armoured(Stance::Guarding { t: 1.0 });
        f.stamina = 0.0;
        assert_eq!(f.receive(blow, NORTH, NORTH, &mut events), Outcome::Hit);
        nearly(PLAYER_MAX_HEALTH - f.health, through);

        // A parry and a dodge need none of it.
        let mut f = armoured(Stance::Guarding { t: 0.0 });
        assert_eq!(f.receive(blow, NORTH, NORTH, &mut events), Outcome::Parried);
        assert_eq!(f.health, PLAYER_MAX_HEALTH);

        // Without armour a blow is what it was.
        let mut f = Fighter::default();
        f.receive(blow, NORTH, NORTH, &mut events);
        assert_eq!(f.health, PLAYER_MAX_HEALTH - blow);
    }

    #[test]
    fn armour_meets_an_enemys_blow_shot_and_blast_and_thorns_answer_the_whole_blow() {
        let g = open_room();
        let stats = EnemyKind::Skeleton.base();
        let through = |blow: f32| blow * (1.0 - turned(27.0, blow));
        // A skeleton's bare hand.
        let (mut c, mut player) = duel();
        c.fighter.armour = 27.0;
        c.fighter.gear = Gear {
            thorns: 0.5,
            ..Gear::NONE
        };
        idle(&mut c, &mut player, stats.windup + 0.1);
        nearly(PLAYER_MAX_HEALTH - c.fighter.health, through(stats.damage));
        // Thorns cost it a share of the blow as it was swung, not as it
        // was felt.
        nearly(stats.max_health - c.enemies[0].health, stats.damage * 0.5);

        // An arrow, and the edge of a staff's blast.
        for (kind, splash, aside) in [(ShotKind::Arrow, 0.0, 0.0), (ShotKind::Bolt, 0.9, 0.6)] {
            let mut c = Combat::new();
            c.fighter.armour = 27.0;
            // Against the far wall, where a bolt that passes them bursts.
            let mut player = Vec2::new(5.5, 5.5);
            let from = player + NORTH * 3.0 + Vec2::X * aside;
            c.shots.push(Shot {
                kind,
                side: Side::Enemy,
                passed: false,
                pos: from,
                prev_pos: from,
                dir: -NORTH,
                speed: 9.0,
                damage: 12.0,
                knockback: 0.0,
                impact: 0.0,
                splash,
                left: 20.0,
                pierce: 0,
                practised: false,
                skill: None,
                unbidden: false,
                homeward: false,
                by: None,
            });
            drive(&mut c, &g, &mut player, NORTH, Controls::default(), 2.0);
            let hurt = PLAYER_MAX_HEALTH - c.fighter.health;
            let blow = if aside > 0.0 {
                12.0 * SPLASH_SHARE
            } else {
                12.0
            };
            nearly(hurt, through(blow));
        }
    }

    // ----- enemies that close the distance: the run, the charges, the alarm, the sidestep ---

    /// A hall fourteen tiles long and three wide, running west to east.
    fn gallery() -> AsciiGrid {
        AsciiGrid::new(&[
            "################",
            "#..............#",
            "#..............#",
            "#..............#",
            "################",
        ])
    }

    /// One enemy of `kind` at `pos` that has already noticed the player.
    fn awake(kind: EnemyKind, pos: Vec2) -> Combat {
        let mut c = with_enemy(kind, pos);
        c.enemies[0].mind = Mind::Chasing;
        c
    }

    /// Runs `seconds` with the player moving `pace` tiles a second along
    /// `way`, stopped by walls, and looking along `forward`.
    fn retreat(
        c: &mut Combat,
        grid: &AsciiGrid,
        player: &mut Vec2,
        forward: Vec2,
        way: Vec2,
        pace: f32,
        seconds: f32,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        for _ in 0..(seconds / DT).round() as u32 {
            *player = collision::move_circle(grid, *player, way * pace * DT, player::RADIUS);
            c.tick(grid, player, forward, Controls::default(), DT, &mut events);
        }
        events
    }

    fn braced(events: &[Event]) -> usize {
        count(events, |e| matches!(e, Event::EnemyBraced { .. }))
    }

    /// Ticks until the first enemy's mind satisfies `is`, for at most
    /// `limit` seconds, and returns what happened meanwhile.
    fn until(
        c: &mut Combat,
        grid: &AsciiGrid,
        player: &mut Vec2,
        forward: Vec2,
        limit: f32,
        is: impl Fn(&Enemy) -> bool,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        for _ in 0..(limit / DT).round() as u32 {
            if is(&c.enemies[0]) {
                return events;
            }
            c.tick(grid, player, forward, Controls::default(), DT, &mut events);
        }
        assert!(
            is(&c.enemies[0]),
            "never got there: {:?}",
            c.enemies[0].mind
        );
        events
    }

    #[test]
    fn it_runs_at_a_player_standing_off_and_does_not_slow_until_it_has_struck() {
        let g = gallery();
        for kind in [EnemyKind::Skeleton, EnemyKind::Brute, EnemyKind::Lord] {
            let start = Vec2::new(1.5, 2.5);
            let mut c = awake(kind, start);
            // The run alone: no charge.
            c.enemies[0].charge_wait = 1000.0;
            let stats = c.enemies[0].stats;
            assert!(stats.run > stats.speed, "{kind:?}");
            assert!(
                stats.run < player::RUN_SPEED,
                "a sprint gets clear of a {kind:?}"
            );
            assert!(stats.run > player::WALK_SPEED, "a walk does not");
            let mut player = Vec2::new(13.5, 2.5);
            run(&mut c, &g, &mut player, Vec2::NEG_X, false, 1.0);
            assert!(c.enemies[0].running, "{kind:?}");
            assert_eq!(c.enemies[0].pace(), stats.run);
            let covered = c.enemies[0].pos.x - start.x;
            assert!(close(covered, stats.run, 0.05), "{kind:?} ran {covered}");

            // Nearer than it started running from, it runs on...
            let from = c.enemies[0].pos;
            player = from + Vec2::new(RUN_FROM - 0.6, 0.0);
            run(&mut c, &g, &mut player, Vec2::NEG_X, false, 0.2);
            assert!(c.enemies[0].running, "{kind:?}");
            let covered = c.enemies[0].pos.x - from.x;
            assert!(
                close(covered, stats.run * 0.2, 0.03),
                "{kind:?} ran {covered}"
            );
            // ...until it has struck at them.
            until(&mut c, &g, &mut player, Vec2::NEG_X, 4.0, |e| {
                matches!(e.mind, Mind::Recovering { .. })
            });
            assert!(!c.enemies[0].running, "{kind:?}");
            until(&mut c, &g, &mut player, Vec2::NEG_X, 4.0, |e| {
                e.mind == Mind::Chasing
            });
            // Then, with them close by, it comes on at its fighting pace.
            let from = c.enemies[0].pos;
            player = from + Vec2::new(RUN_FROM - 0.6, 0.0);
            run(&mut c, &g, &mut player, Vec2::NEG_X, false, 0.2);
            assert!(!c.enemies[0].running, "{kind:?}");
            let covered = c.enemies[0].pos.x - from.x;
            assert!(
                close(covered, stats.speed * 0.2, 0.03),
                "{kind:?} walked {covered}"
            );
        }
        // A ghoul is as fast as it gets already.
        let ghoul = EnemyKind::Ghoul.base();
        assert_eq!(ghoul.run, ghoul.speed);
        // One that shoots runs only to get within range, then stands and
        // draws.
        let mut c = skeleton_with(WeaponKind::Bow, Vec2::new(1.5, 2.5));
        let range = c.enemies[0].volley().unwrap().range;
        let mut player = Vec2::new(1.5 + range + 3.0, 2.5);
        run(&mut c, &g, &mut player, Vec2::NEG_X, false, 0.5);
        assert!(c.enemies[0].running);
        until(&mut c, &g, &mut player, Vec2::NEG_X, 3.0, |e| {
            matches!(e.mind, Mind::WindingUp { .. })
        });
        assert!(c.enemies[0].pos.distance(player) > range - 0.2);
    }

    #[test]
    fn backing_away_at_a_walk_does_not_shake_a_skeleton_off_but_a_sprint_does() {
        let g = gallery();
        let fight = |pace: f32, seconds: f32| {
            let mut c = awake(EnemyKind::Skeleton, Vec2::new(2.5, 2.5));
            let mut player = Vec2::new(2.5 + RUN_FROM + 0.2, 2.5);
            let events = retreat(&mut c, &g, &mut player, Vec2::NEG_X, Vec2::X, pace, seconds);
            assert!(player.x < 14.0, "ran out of hall at {pace}");
            hits(&events).len()
        };
        // Straight back at a walk: it runs them down and its blow, stepped
        // into, still reaches.
        assert!(fight(player::WALK_SPEED, 5.0) >= 1);
        // Slower still, as one drawing a bow goes, it is no contest.
        assert!(fight(player::WALK_SPEED * 0.55, 5.0) >= 2);
        // A sprint gets clear.
        assert_eq!(fight(player::RUN_SPEED, 3.0), 0);
    }

    #[test]
    fn a_blow_already_falling_can_still_be_walked_out_of_sideways() {
        // What stepping into a blow did not take away: once its facing has
        // locked, a step out of its arc makes it miss.
        let g = open_room();
        let (mut c, mut player) = duel();
        let windup = c.enemies[0].stats.windup;
        run(
            &mut c,
            &g,
            &mut player,
            NORTH,
            false,
            windup * TRACKING + 0.03,
        );
        assert!(c.enemies[0].committed());
        let at = c.enemies[0].pos;
        player = at + Vec2::new(1.0, 0.0);
        let events = run(&mut c, &g, &mut player, NORTH, false, windup);
        assert_eq!(c.enemies[0].pos, at, "locked, it no longer steps in");
        assert!(hits(&events).is_empty());
    }

    #[test]
    fn only_some_kinds_charge_and_each_gives_fair_warning() {
        assert_eq!(EnemyKind::Skeleton.charge(), None);
        assert_eq!(EnemyKind::Bloat.charge(), None);
        for kind in [EnemyKind::Ghoul, EnemyKind::Brute, EnemyKind::Lord] {
            let charge = kind.charge().unwrap();
            let stats = kind.base();
            // From beyond its own reach, and from no further than it sees.
            assert!(charge.nearest > stats.radius + player::RADIUS + stats.reach + LUNGE);
            assert!(charge.furthest > charge.nearest && charge.furthest <= stats.notice);
            // It can reach what it starts at, far faster than it runs.
            assert!(charge.distance >= charge.furthest, "{kind:?}");
            assert!(charge.speed > 2.0 * stats.run, "{kind:?}");
            // Warning enough to act on, and a cost for missing.
            assert!(charge.brace >= 0.4, "{kind:?}");
            assert!(charge.recover >= stats.recover, "{kind:?}");
            assert!(charge.wait > charge.brace + charge.recover, "{kind:?}");
            assert!(charge.damage > 1.0, "{kind:?}");
        }
        // The heavier it is, the longer the warning and the worse the wall.
        let (ghoul, brute, lord) = (
            EnemyKind::Ghoul.charge().unwrap(),
            EnemyKind::Brute.charge().unwrap(),
            EnemyKind::Lord.charge().unwrap(),
        );
        assert!(brute.brace > lord.brace && lord.brace > ghoul.brace);
        assert!(brute.crash > ghoul.crash && ghoul.crash > 0.0);
        assert_eq!(lord.crash, 0.0);
    }

    #[test]
    fn a_ghoul_pounces_on_a_player_standing_off() {
        let g = gallery();
        let at = Vec2::new(3.5, 2.5);
        let mut c = awake(EnemyKind::Ghoul, at);
        let charge = EnemyKind::Ghoul.charge().unwrap();
        let stats = c.enemies[0].stats;
        let mut player = Vec2::new(6.5, 2.5);
        let west = Vec2::NEG_X;
        // It gathers itself where it stands, and says so.
        let events = run(&mut c, &g, &mut player, west, false, DT);
        assert_eq!(
            events,
            [Event::EnemyBraced {
                kind: EnemyKind::Ghoul,
                pos: at
            }]
        );
        assert_eq!(c.enemies[0].mind, Mind::Bracing { t: 0.0 });
        let events = run(
            &mut c,
            &g,
            &mut player,
            west,
            false,
            charge.brace - 2.0 * DT,
        );
        assert!(events.is_empty(), "{events:?}");
        assert_eq!(c.enemies[0].pos, at);
        assert!(c.enemies[0].brace_progress().unwrap() > 0.9);
        // Then it comes, far faster than it runs, and its blow lands
        // harder than its claws do.
        let events = run(&mut c, &g, &mut player, west, false, 3.0 * DT);
        assert!(events.contains(&Event::EnemyCharged {
            kind: EnemyKind::Ghoul,
            pos: at
        }));
        assert!(matches!(c.enemies[0].mind, Mind::Charging { .. }));
        let flight = (player.x - at.x) / charge.speed;
        let events = run(&mut c, &g, &mut player, west, false, flight);
        let landed = hits(&events);
        assert_eq!(landed.len(), 1, "{events:?}");
        nearly(landed[0], stats.damage * charge.damage);
        assert_eq!(
            count(&events, |e| matches!(
                e,
                Event::EnemyBlow { reached: true, .. }
            )),
            1
        );
        // It pulled up against them, and is spent for a while.
        let gap = c.enemies[0].pos.distance(player);
        let touching = stats.radius + player::RADIUS;
        assert!(
            gap >= touching - 0.01 && gap <= touching + CHARGE_REACH + 0.01,
            "{gap}"
        );
        assert!(matches!(c.enemies[0].mind, Mind::Recovering { .. }));
        let events = run(&mut c, &g, &mut player, west, false, charge.recover - 0.3);
        assert!(matches!(c.enemies[0].mind, Mind::Recovering { .. }));
        assert!(events.is_empty(), "{events:?}");
        run(&mut c, &g, &mut player, west, false, 0.35);
        assert!(!matches!(c.enemies[0].mind, Mind::Recovering { .. }));
    }

    #[test]
    fn a_pounce_goes_where_it_was_aimed_and_is_not_made_again_at_once() {
        let g = gallery();
        let at = Vec2::new(3.5, 1.5);
        let mut c = awake(EnemyKind::Ghoul, at);
        let charge = EnemyKind::Ghoul.charge().unwrap();
        let mut player = Vec2::new(6.5, 1.5);
        let west = Vec2::NEG_X;
        // Its facing locks part way through gathering itself...
        run(
            &mut c,
            &g,
            &mut player,
            west,
            false,
            charge.brace * TRACKING + 0.03,
        );
        // ...so a step aside after that lets it go by, the whole way.
        player = Vec2::new(6.5, 3.5);
        let events = run(&mut c, &g, &mut player, west, false, charge.brace + 1.0);
        assert!(hits(&events).is_empty());
        assert!(!events.iter().any(|e| matches!(e, Event::EnemyBlow { .. })));
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, Event::EnemyCrashed { .. }))
        );
        let e = &c.enemies[0];
        assert!(close(e.pos.x, at.x + charge.distance, 0.01), "{}", e.pos);
        assert!(close(e.pos.y, at.y, 1e-3));
        // It lies spent out there for as long as a pounce costs it.
        assert!(matches!(e.mind, Mind::Recovering { .. }));

        // Back on its feet with them standing off again, it comes on, but
        // does not pounce until it has waited.
        let mut c = awake(EnemyKind::Ghoul, at);
        let mut player = Vec2::new(6.5, 1.5);
        run(
            &mut c,
            &g,
            &mut player,
            west,
            false,
            charge.brace * TRACKING + 0.03,
        );
        player = Vec2::new(6.5, 3.5);
        run(&mut c, &g, &mut player, west, false, charge.brace + 0.7);
        let left = c.enemies[0].charge_wait;
        assert!(left > charge.wait - 0.5 && left < charge.wait, "{left}");
        let mut events = Vec::new();
        let mut waited = 0.0;
        // Keep them three tiles off whatever it does.
        while braced(&events) == 0 && waited < charge.wait + 2.0 {
            player = c.enemies[0].pos + Vec2::new(-3.0, 0.0);
            if player.x < 1.5 {
                player = c.enemies[0].pos + Vec2::new(3.0, 0.0);
            }
            c.tick(&g, &mut player, west, Controls::default(), DT, &mut events);
            waited += DT;
        }
        assert_eq!(braced(&events), 1);
        assert!(close(waited, left, 0.05), "pounced again after {waited}");
    }

    #[test]
    fn a_charge_that_meets_the_player_along_a_wall_ends_clear_of_it() {
        let g = open_room();
        let mut c = with_enemy(EnemyKind::Ghoul, Vec2::new(3.5, 1.27));
        c.enemies[0].face(Vec2::new(1.0, -1.0));
        c.enemies[0].mind = Mind::Charging { gone: 0.0 };
        let mut player = Vec2::new(4.1, 1.29);
        // (That nothing is in a wall is seen to at every tick.)
        let events = run(&mut c, &g, &mut player, Vec2::NEG_X, false, 0.2);
        let struck = |e: &Event| matches!(e, Event::EnemyBlow { reached: true, .. });
        assert_eq!(count(&events, struck), 1);
    }

    #[test]
    fn a_charge_can_be_dodged_through_parried_or_taken_on_the_guard() {
        let g = gallery();
        let charge = EnemyKind::Ghoul.charge().unwrap();
        let west = Vec2::NEG_X;
        // A ghoul in the air, about to arrive.
        let arriving = || {
            let mut c = awake(EnemyKind::Ghoul, Vec2::new(3.5, 2.5));
            c.fighter.weapon = SWORD;
            let mut player = Vec2::new(6.5, 2.5);
            until(&mut c, &g, &mut player, west, 2.0, |e| {
                matches!(e.mind, Mind::Charging { .. })
            });
            let reach = c.enemies[0].stats.radius + player::RADIUS + CHARGE_REACH;
            until(&mut c, &g, &mut player, west, 2.0, |e| {
                e.pos.distance(Vec2::new(6.5, 2.5)) < reach + 0.5
            });
            (c, player)
        };

        // A dodge to the side or straight at it: it passes them by, or
        // through them, once, and goes on to the end of its leap.
        for way in [Vec2::Y, Vec2::NEG_X] {
            let (mut c, mut player) = arriving();
            let mut events = drive(&mut c, &g, &mut player, west, dodge(way), DT);
            events.extend(drive(
                &mut c,
                &g,
                &mut player,
                west,
                Controls::default(),
                0.8,
            ));
            // Straight at it, it goes through them; to the side they may
            // be clear of it before it arrives.
            let evaded = count(&events, |e| *e == Event::Evaded);
            assert!(evaded == 1 || (way == Vec2::Y && evaded == 0), "{way}");
            assert!(hits(&events).is_empty(), "{way}");
            assert_eq!(c.fighter.health, PLAYER_MAX_HEALTH);
            assert!(
                close(c.enemies[0].pos.x, 3.5 + charge.distance, 0.3),
                "{way}"
            );
            assert!(!c.enemies[0].spent, "the next one has its chance again");
        }

        // Straight back is no way out: it flies faster than they dash, and
        // is on them as the dash ends.
        let (mut c, mut player) = arriving();
        let mut events = drive(&mut c, &g, &mut player, west, dodge(Vec2::X), DT);
        events.extend(drive(
            &mut c,
            &g,
            &mut player,
            west,
            Controls::default(),
            0.8,
        ));
        assert_eq!(hits(&events).len(), 1, "{events:?}");

        // The guard going up as it arrives turns it aside and throws it off.
        let (mut c, mut player) = arriving();
        let events = drive(&mut c, &g, &mut player, west, guard(), 0.3);
        assert!(events.contains(&Event::Parried));
        assert!(hits(&events).is_empty());
        assert_eq!(c.fighter.health, PLAYER_MAX_HEALTH);
        assert!(matches!(
            c.enemies[0].mind,
            Mind::Staggered { length, .. } if length == PARRY_STAGGER
        ));

        // A guard already up takes it, at the price of a heavier blow.
        let mut c = awake(EnemyKind::Ghoul, Vec2::new(3.5, 2.5));
        c.fighter.weapon = SWORD;
        let mut player = Vec2::new(6.5, 2.5);
        let stats = c.enemies[0].stats;
        let events = drive(&mut c, &g, &mut player, west, guard(), 1.2);
        let blocked: Vec<f32> = events
            .iter()
            .filter_map(|e| match e {
                Event::Blocked { damage } => Some(*damage),
                _ => None,
            })
            .collect();
        assert_eq!(blocked.len(), 1, "{events:?}");
        nearly(blocked[0], stats.damage * charge.damage * WEAPON_BLOCK);
        assert!(matches!(c.enemies[0].mind, Mind::Recovering { .. }));
    }

    #[test]
    fn a_wall_stops_a_charge_and_leaves_the_heavy_reeling() {
        let g = gallery();
        let east = Vec2::X;
        for kind in [EnemyKind::Ghoul, EnemyKind::Brute, EnemyKind::Lord] {
            let charge = kind.charge().unwrap();
            let at = Vec2::new(14.0 - charge.nearest - 1.2, 1.5);
            let mut c = awake(kind, at);
            let stats = c.enemies[0].stats;
            // Standing with their back to the east wall...
            let mut player = Vec2::new(at.x + charge.nearest + 0.5, 1.5);
            run(
                &mut c,
                &g,
                &mut player,
                -east,
                false,
                charge.brace * TRACKING + 0.03,
            );
            assert!(
                matches!(c.enemies[0].mind, Mind::Bracing { .. }),
                "{kind:?}"
            );
            // ...they step out of its way once it can no longer turn.
            player = Vec2::new(player.x, 3.6);
            let events = run(&mut c, &g, &mut player, -east, false, charge.brace + 0.8);
            assert!(hits(&events).is_empty(), "{kind:?}");
            let crashes: Vec<Vec2> = events
                .iter()
                .filter_map(|e| match e {
                    Event::EnemyCrashed { kind: k, pos } if *k == kind => Some(*pos),
                    _ => None,
                })
                .collect();
            assert_eq!(crashes.len(), 1, "{kind:?}: {events:?}");
            assert!(close(crashes[0].x, 15.0 - stats.radius, 0.02), "{kind:?}");
            let reeled = count(&events, |e| matches!(e, Event::EnemyStaggered { .. }));
            if charge.crash > 0.0 {
                assert_eq!(reeled, 1, "{kind:?}");
                let e = &c.enemies[0];
                assert!(
                    matches!(e.mind, Mind::Staggered { length, .. } if length == charge.crash),
                    "{kind:?}: {:?}",
                    e.mind
                );
                // Open to harder blows while it reels, and whole again
                // after.
                let health = e.health;
                hit(
                    &mut c,
                    &g,
                    Blow {
                        damage: 10.0,
                        ..blow(0.0)
                    },
                );
                nearly(health - c.enemies[0].health, 10.0 * STAGGERED_DAMAGE);
                let e = &c.enemies[0];
                let Mind::Staggered { t, .. } = e.mind else {
                    unreachable!()
                };
                run(
                    &mut c,
                    &g,
                    &mut player,
                    -east,
                    false,
                    charge.crash - t + 0.05,
                );
                assert!(!c.enemies[0].is_staggered(), "{kind:?}");
                assert_eq!(c.enemies[0].poise, stats.poise);
            } else {
                assert_eq!(reeled, 0, "{kind:?}");
                assert!(matches!(c.enemies[0].mind, Mind::Recovering { .. }));
            }
            assert!(c.enemies[0].charge_wait > 0.0);
        }
    }

    #[test]
    fn the_sub_boss_charges_the_length_of_a_hall_and_the_boss_lunges() {
        let g = gallery();
        for kind in [EnemyKind::Brute, EnemyKind::Lord] {
            let charge = kind.charge().unwrap();
            let at = Vec2::new(1.5, 2.5);
            let mut c = awake(kind, at);
            let stats = c.enemies[0].stats;
            let far = charge.furthest - 0.5;
            let mut player = Vec2::new(at.x + far, 2.5);
            let walking = far / stats.run;
            let coming = charge.brace + far / charge.speed + 0.1;
            assert!(coming < walking * 0.75, "{kind:?}");
            let events = run(&mut c, &g, &mut player, Vec2::NEG_X, false, coming);
            assert_eq!(braced(&events), 1, "{kind:?}");
            let landed = hits(&events);
            assert_eq!(landed.len(), 1, "{kind:?}: {events:?}");
            nearly(landed[0], stats.damage * charge.damage);
            // No charge is so long that it cannot be seen coming.
            assert!(charge.brace + far / charge.speed > 1.0, "{kind:?}");
        }
    }

    #[test]
    fn nothing_charges_without_a_clear_run_or_from_the_wrong_distance() {
        let west = Vec2::NEG_X;
        let charge = EnemyKind::Ghoul.charge().unwrap();
        // Too far: it comes on instead.
        let g = gallery();
        let mut c = awake(EnemyKind::Ghoul, Vec2::new(1.5, 2.5));
        let mut player = Vec2::new(1.5 + charge.furthest + 1.0, 2.5);
        assert_eq!(braced(&run(&mut c, &g, &mut player, west, false, 0.2)), 0);
        assert_eq!(c.enemies[0].mind, Mind::Chasing);
        assert!(c.enemies[0].pos.x > 1.5);
        // In reach: it strikes as it always did.
        let mut c = awake(EnemyKind::Ghoul, Vec2::new(5.5, 2.5));
        let mut player = Vec2::new(6.3, 2.5);
        let events = run(&mut c, &g, &mut player, west, false, 0.2);
        assert_eq!(braced(&events), 0);
        assert!(matches!(c.enemies[0].mind, Mind::WindingUp { .. }));
        // A pillar between them: it goes round.
        let pillar = AsciiGrid::new(&[
            "##########",
            "#........#",
            "#...#....#",
            "#........#",
            "##########",
        ]);
        let mut c = awake(EnemyKind::Ghoul, Vec2::new(2.5, 2.5));
        let mut player = Vec2::new(6.0, 2.5);
        assert_eq!(
            braced(&run(&mut c, &pillar, &mut player, west, false, 0.3)),
            0
        );
        // A barrel in the way: the same.
        let mut c = awake(EnemyKind::Ghoul, Vec2::new(2.5, 2.5));
        c.props
            .push(Prop::new(PropKind::Barrel, Vec2::new(4.5, 2.5)));
        let mut player = Vec2::new(6.0, 2.5);
        assert_eq!(braced(&run(&mut c, &g, &mut player, west, false, 0.3)), 0);
        // One that has not noticed them does nothing at all.
        let mut c = with_enemy(EnemyKind::Ghoul, Vec2::new(2.5, 2.5));
        c.fighter.gear.muffle = 1.0;
        let mut player = Vec2::new(5.5, 2.5);
        assert!(run(&mut c, &g, &mut player, west, false, 0.5).is_empty());
    }

    /// A room with a pillar in its top row and a cell at its east end,
    /// sealed off, for a player no one in the room can see or reach.
    fn room_and_cell() -> AsciiGrid {
        AsciiGrid::new(&[
            "################",
            "#..#........#..#",
            "#...........#..#",
            "#...........#..#",
            "################",
        ])
    }

    #[test]
    fn one_struck_unawares_rouses_those_near_that_can_see_it_and_no_further() {
        let g = room_and_cell();
        let pack = || {
            let mut c = Combat::new();
            for pos in [
                // The one struck.
                Vec2::new(4.5, 1.5),
                // Near it and in plain sight.
                Vec2::new(7.5, 1.5),
                // Near it behind the pillar.
                Vec2::new(2.5, 1.5),
                // Out of its earshot, though within the second one's.
                Vec2::new(11.5, 3.5),
            ] {
                c.enemies
                    .push(Enemy::new(EnemyKind::Skeleton, false, 1, pos));
            }
            assert!(c.enemies[3].pos.distance(c.enemies[0].pos) > ALARM);
            assert!(c.enemies[3].pos.distance(c.enemies[1].pos) < ALARM);
            assert!(c.enemies[2].pos.distance(c.enemies[0].pos) < ALARM);
            c
        };
        let noticed = |events: &[Event]| -> Vec<Vec2> {
            events
                .iter()
                .filter_map(|e| match e {
                    Event::EnemyNoticed { pos, .. } => Some(*pos),
                    _ => None,
                })
                .collect()
        };
        let mut player = Vec2::new(13.5, 2.5);
        // Nothing stirs by itself.
        let mut c = pack();
        assert!(run(&mut c, &g, &mut player, NORTH, false, 0.5).is_empty());
        assert!(c.unnoticed());
        // Hurt or killed outright, the one struck brings the one that can
        // see it, and that one brings no one.
        for damage in [1.0, 10_000.0] {
            let mut c = pack();
            hit(
                &mut c,
                &g,
                Blow {
                    damage,
                    ..blow(0.0)
                },
            );
            assert!(c.enemies[0].alarm);
            let events = run(&mut c, &g, &mut player, NORTH, false, 1.0);
            assert_eq!(noticed(&events), [Vec2::new(7.5, 1.5)], "{damage}");
            assert!(!c.enemies.iter().any(|e| e.alarm));
        }
        // Quieter, the cry carries less far.
        let mut c = pack();
        c.fighter.gear.muffle = 0.5;
        hit(
            &mut c,
            &g,
            Blow {
                damage: 1.0,
                ..blow(0.0)
            },
        );
        assert!(noticed(&run(&mut c, &g, &mut player, NORTH, false, 1.0)).is_empty());
    }

    #[test]
    fn one_that_sees_the_player_brings_its_fellows_along() {
        let g = gallery();
        let mut c = Combat::new();
        let (near, far) = (Vec2::new(8.0, 2.5), Vec2::new(12.5, 2.5));
        c.enemies
            .push(Enemy::new(EnemyKind::Skeleton, false, 1, near));
        c.enemies
            .push(Enemy::new(EnemyKind::Skeleton, false, 1, far));
        let mut player = Vec2::new(1.5, 2.5);
        let notice = c.enemies[0].stats.notice;
        assert!(near.distance(player) < notice && far.distance(player) > notice);
        let events = run(&mut c, &g, &mut player, Vec2::X, false, DT);
        assert_eq!(
            events,
            [Event::EnemyNoticed {
                kind: EnemyKind::Skeleton,
                pos: near
            }]
        );
        assert_eq!(c.enemies[1].mind, Mind::Idle);
        let events = run(&mut c, &g, &mut player, Vec2::X, false, DT);
        assert_eq!(
            events,
            [Event::EnemyNoticed {
                kind: EnemyKind::Skeleton,
                pos: far
            }]
        );
        assert_eq!(c.enemies[1].mind, Mind::Chasing);
    }

    /// Looses one shot from `player` straight at the first enemy and runs
    /// `seconds` in all.
    fn loose_at(c: &mut Combat, grid: &AsciiGrid, player: &mut Vec2, seconds: f32) -> Vec<Event> {
        let mut events = Vec::new();
        for i in 0..(seconds / DT).round() as u32 {
            let aim = (c.enemies[0].pos - *player).normalize();
            c.tick(grid, player, aim, Controls::tap(i == 0), DT, &mut events);
        }
        events
    }

    fn sidesteps(events: &[Event]) -> usize {
        count(events, |e| matches!(e, Event::EnemySidestepped { .. }))
    }

    fn shot_hits(events: &[Event]) -> usize {
        count(events, |e| matches!(e, Event::ShotHit { .. }))
    }

    #[test]
    fn a_ghoul_springs_aside_from_a_shot_but_not_from_the_next() {
        let g = gallery();
        let wait = EnemyKind::Ghoul.sidestep().unwrap();
        assert_eq!(EnemyKind::Skeleton.sidestep(), None);
        let mut c = armed(WeaponKind::Bow, 1.0);
        let mut ghoul = Enemy::new(EnemyKind::Ghoul, false, 1, Vec2::new(12.5, 2.5));
        ghoul.mind = Mind::Chasing;
        // The spring alone: no pounce.
        ghoul.charge_wait = 1000.0;
        ghoul.health = 1000.0;
        c.enemies.push(ghoul);
        let mut player = Vec2::new(1.5, 2.5);
        // The first arrow: it springs as the arrow nears...
        let mut events = loose_at(&mut c, &g, &mut player, DT);
        while sidesteps(&events) == 0 {
            assert!(c.shots.len() <= 1 && events.len() < 10, "{events:?}");
            events.extend(drive(
                &mut c,
                &g,
                &mut player,
                Vec2::X,
                Controls::default(),
                DT,
            ));
        }
        assert!(close(c.enemies[0].sidestep_wait, wait, 2.0 * DT));
        // ...and the second, hard on its heels, finds it: the first flies
        // on to the wall behind.
        let events = loose_at(&mut c, &g, &mut player, 1.0);
        assert_eq!(sidesteps(&events), 0);
        assert_eq!(shot_hits(&events), 1, "{events:?}");
        assert_eq!(
            count(&events, |e| matches!(e, Event::ShotSpent { .. })),
            1,
            "{events:?}"
        );
        // It sprang clear of the arrow's path, about its own width and more.
        let stats = c.enemies[0].stats;
        assert!(SIDESTEP > 2.0 * (stats.radius + SHOT_RADIUS));

        // A skeleton never does.
        let mut c = armed(WeaponKind::Bow, 1.0);
        c.enemies.push(dummy(Vec2::new(12.5, 2.5)));
        c.enemies[0].mind = Mind::Chasing;
        let events = loose_at(&mut c, &g, &mut player, 1.3);
        assert_eq!((sidesteps(&events), shot_hits(&events)), (0, 1));
    }

    #[test]
    fn a_ghoul_cannot_spring_aside_in_a_narrow_passage_or_mid_blow() {
        let passage = AsciiGrid::new(&["################", "#..............#", "################"]);
        let ghoul = |mind: Mind| {
            let mut c = armed(WeaponKind::Bow, 1.0);
            let mut e = Enemy::new(EnemyKind::Ghoul, false, 1, Vec2::new(12.5, 1.5));
            e.mind = mind;
            e.charge_wait = 1000.0;
            e.health = 1000.0;
            c.enemies.push(e);
            c
        };
        let mut player = Vec2::new(1.5, 1.5);
        let mut c = ghoul(Mind::Chasing);
        let events = loose_at(&mut c, &passage, &mut player, 1.3);
        assert_eq!((sidesteps(&events), shot_hits(&events)), (0, 1));
        assert_eq!(
            c.enemies[0].sidestep_wait, 0.0,
            "not spent on a spring not made"
        );

        // With all the room in the world, one busy with its own blow or
        // reeling takes the shot too.
        let g = gallery();
        let mut player = Vec2::new(1.5, 2.5);
        for mind in [
            Mind::WindingUp { t: -10.0 },
            Mind::Recovering { t: -10.0 },
            Mind::Staggered {
                t: 0.0,
                length: 10.0,
            },
        ] {
            let mut c = ghoul(mind);
            c.enemies[0].pos = Vec2::new(12.5, 2.5);
            let events = loose_at(&mut c, &g, &mut player, 1.3);
            assert_eq!((sidesteps(&events), shot_hits(&events)), (0, 1), "{mind:?}");
        }
    }

    // ---- what the sub-bosses and bosses do beside striking

    /// An arena sixteen tiles by twelve inside its walls.
    fn arena() -> AsciiGrid {
        let wall = "#".repeat(18);
        let open = format!("#{}#", ".".repeat(16));
        let mut rows = vec![wall.as_str()];
        rows.extend(std::iter::repeat_n(open.as_str(), 12));
        rows.push(wall.as_str());
        AsciiGrid::new(&rows)
    }

    /// Runs until `kind` brings `feat` off, and returns everything that
    /// happened up to then and in that tick.
    fn until_done(c: &mut Combat, player: &mut Vec2, feat: Feat) -> Vec<Event> {
        let grid = arena();
        let mut all = Vec::new();
        for _ in 0..600 {
            let events = run(c, &grid, player, NORTH, false, DT);
            let done = count(
                &events,
                |e| matches!(e, Event::EnemyFeatDone { feat: f, .. } if *f == feat),
            );
            all.extend(events);
            if done > 0 {
                return all;
            }
        }
        panic!("{feat:?} never came");
    }

    fn hardy(kind: EnemyKind, pos: Vec2) -> Combat {
        let mut c = with_enemy(kind, pos);
        c.enemies[0].mind = Mind::Chasing;
        c.fighter.max_health = 10_000.0;
        c.fighter.health = 10_000.0;
        c
    }

    fn harms(events: &[Event]) -> usize {
        count(events, |e| matches!(e, Event::PlayerHit { .. }))
    }

    #[test]
    fn a_slam_reaches_all_round_and_can_be_walked_out_of() {
        for kind in [EnemyKind::TombGuardian, EnemyKind::CaveTroll] {
            let slam = kind.slam().unwrap();
            let at = Vec2::new(8.0, 6.0);
            // Behind it as it lands is no better than in front.
            for side in [Vec2::X, Vec2::NEG_X] {
                let mut c = hardy(kind, at);
                c.enemies[0].charge_wait = 100.0;
                let mut player = at + side * 1.2;
                let grid = arena();
                run(&mut c, &grid, &mut player, NORTH, false, 0.8 * slam.windup);
                assert!(matches!(
                    c.enemies[0].mind,
                    Mind::Performing {
                        feat: Feat::Slam,
                        ..
                    }
                ));
                // Round to the other side of it, still near.
                player = at - side * 1.2;
                let before = c.fighter.health;
                let events = until_done(&mut c, &mut player, Feat::Slam);
                assert_eq!(harms(&events), 1, "{kind:?}");
                let blow = kind.base().damage * slam.damage;
                assert!((before - c.fighter.health - blow).abs() < 0.5, "{kind:?}");
                assert_eq!(c.enemies[0].after, Some(Feat::Slam));
            }
            // Walking straight off from arm's length as it starts gets clear
            // of it, at the player's own walk.
            let mut c = hardy(kind, at);
            c.enemies[0].charge_wait = 100.0;
            let mut player = at + Vec2::X * 1.2;
            let grid = arena();
            let mut events = Vec::new();
            for _ in 0..(1.2 * slam.windup / DT) as u32 {
                player.x += 1.6 * DT;
                events.extend(run(&mut c, &grid, &mut player, NORTH, false, DT));
            }
            let landed = |e: &Event| matches!(e, Event::EnemyFeatDone { .. });
            assert_eq!(count(&events, landed), 1, "{kind:?}");
            assert_eq!(harms(&events), 0, "{kind:?}");
            // And it is a while before it slams again.
            assert!(c.enemies[0].slam_wait > slam.wait - 1.0);
        }
    }

    #[test]
    fn a_wall_stops_a_slam_and_a_stagger_stops_any_feat() {
        let grid = AsciiGrid::new(&["#######", "#..#..#", "#..#..#", "#..#..#", "#######"]);
        let mut c = hardy(EnemyKind::CaveTroll, Vec2::new(2.4, 2.5));
        c.enemies[0].mind = Mind::Performing {
            feat: Feat::Slam,
            t: 1.1,
        };
        let mut player = Vec2::new(4.4, 2.5);
        let events = run(&mut c, &grid, &mut player, NORTH, false, 0.2);
        assert_eq!(
            count(&events, |e| matches!(e, Event::EnemyFeatDone { .. })),
            1
        );
        assert_eq!(harms(&events), 0);

        for kind in EnemyKind::ALL {
            for feat in Feat::ALL {
                if kind.feat_windup(feat).is_none() {
                    continue;
                }
                let mut c = hardy(kind, Vec2::new(8.0, 6.0));
                c.enemies[0].mind = Mind::Performing { feat, t: 0.1 };
                let blow = Blow {
                    damage: 1.0,
                    dir: Vec2::X,
                    knockback: 0.0,
                    impact: 1000.0,
                };
                strike(&arena(), &mut c.enemies[0], blow, &mut Vec::new());
                assert!(c.enemies[0].is_staggered(), "{kind:?} {feat:?}");
                assert_eq!(c.enemies[0].called, 0);
            }
        }
    }

    #[test]
    fn the_abbot_casts_a_fan_that_one_bolt_of_reaches() {
        let kind = EnemyKind::BoneAbbot;
        let spell = kind.spell().unwrap();
        for off in [spell.nearest + 0.1, 4.0, 6.0] {
            let mut c = hardy(kind, Vec2::new(2.5, 6.0));
            let mut player = Vec2::new(2.5 + off, 6.0);
            let events = until_done(&mut c, &mut player, Feat::Spell);
            assert_eq!(c.shots.len(), spell.bolts);
            let loosed = |e: &Event| matches!(e, Event::EnemyShot { .. });
            assert_eq!(count(&events, loosed), 1);
            // Standing still, the middle one and only that one lands.
            c.enemies[0].mind = Mind::Dying { t: 0.0 };
            let events = run(&mut c, &arena(), &mut player, NORTH, false, 3.0);
            assert_eq!(harms(&events), 1, "from {off}");
            assert!(c.shots.is_empty());
        }
        // Too near, it strikes instead.
        let mut c = hardy(kind, Vec2::new(8.0, 6.0));
        let mut player = Vec2::new(9.0, 6.0);
        run(&mut c, &arena(), &mut player, NORTH, false, 0.2);
        assert!(matches!(c.enemies[0].mind, Mind::WindingUp { .. }));
    }

    #[test]
    fn the_abbot_and_the_broodmother_call_so_many_and_no_more() {
        for kind in [EnemyKind::BoneAbbot, EnemyKind::Broodmother] {
            let summons = kind.summons().unwrap();
            let at = Vec2::new(8.0, 6.0);
            let mut c = hardy(kind, at);
            c.enemies[0].loot_seed = 77;
            c.enemies[0].charge_wait = 1e6;
            let mut player = Vec2::new(9.5, 6.0);
            for (n, &share) in summons.at.iter().enumerate() {
                let e = &mut c.enemies[0];
                e.health = share * e.stats.max_health - 1.0;
                until_done(&mut c, &mut player, Feat::Summons);
                assert_eq!(c.enemies.len(), 1 + summons.count * (n + 1), "{kind:?}");
                assert_eq!(c.enemies[0].called, n + 1);
                let new = &c.enemies[1 + summons.count * n..];
                for (i, e) in new.iter().enumerate() {
                    assert_eq!((e.kind, e.elite, e.weapon), (summons.kind, false, None));
                    assert!(e.rising > 0.0 && e.mind != Mind::Idle);
                    assert!(!collision::overlaps_wall(&arena(), e.pos, e.stats.radius));
                    assert!(e.pos.distance(player) > e.stats.radius + player::RADIUS);
                    for o in &new[..i] {
                        assert!(o.pos.distance(e.pos) >= o.stats.radius + e.stats.radius - 1e-3);
                    }
                }
            }
            // As good as dead, it has no more to call.
            c.enemies[0].health = 1.0;
            let events = run(&mut c, &arena(), &mut player, NORTH, false, 8.0);
            let calls = count(&events, |e| {
                matches!(
                    e,
                    Event::EnemyFeat {
                        feat: Feat::Summons,
                        ..
                    }
                )
            });
            assert_eq!(calls, 0, "{kind:?}");
            // Each of them has a loot seed of its own, the same each time.
            let could = c.enemies[0].could_call();
            assert_eq!(could, c.enemies[0].could_call());
            let mut seeds: Vec<u64> = could.iter().map(|e| e.loot_seed).collect();
            seeds.sort_unstable();
            seeds.dedup();
            assert_eq!(seeds.len(), summons.at.len() * summons.count);
            // They come up and join the fight, once they are out.
            assert!(c.enemies[1..].iter().all(|e| e.rising == 0.0));
        }
    }

    #[test]
    fn what_is_called_up_is_as_strong_as_the_floor_it_is_on() {
        let boss = Enemy::new(EnemyKind::BoneAbbot, false, 10, Vec2::ZERO);
        let called = boss.could_call();
        let due = enemy_stats(EnemyKind::Skeleton, false, 10);
        assert!(!called.is_empty() && called.iter().all(|e| e.stats == due));
        assert!(
            Enemy::new(EnemyKind::Lord, false, 5, Vec2::ZERO)
                .could_call()
                .is_empty()
        );
    }
}

/// The gate every active skill goes through before it does anything: its
/// key, its cooldown, what is in hand and what it costs.
#[cfg(test)]
mod skill_gate {
    use super::*;
    use crate::grid::AsciiGrid;

    const DT: f32 = 1.0 / 60.0;
    const NORTH: Vec2 = Vec2::NEG_Y;

    fn room() -> AsciiGrid {
        AsciiGrid::new(&["#######", "#.....#", "#.....#", "#.....#", "#######"])
    }

    /// A fight with no one in it and `skills` on the keys.
    fn knowing(skills: [Option<Skill>; SLOTS]) -> Combat {
        let mut c = Combat::new();
        c.fighter.learn(skills);
        c
    }

    fn press(slot: usize) -> Controls {
        Controls {
            skill: Some(slot),
            ..Controls::default()
        }
    }

    /// One tick with `controls`, then `seconds` more with none.
    fn go(c: &mut Combat, controls: Controls, seconds: f32) -> Vec<Event> {
        let g = room();
        let mut pos = Vec2::new(3.5, 2.5);
        let mut events = Vec::new();
        c.tick(&g, &mut pos, NORTH, controls, DT, &mut events);
        for _ in 0..(seconds / DT).round() as u32 {
            c.tick(&g, &mut pos, NORTH, Controls::default(), DT, &mut events);
        }
        events
    }

    fn started(events: &[Event]) -> Vec<Skill> {
        events
            .iter()
            .filter_map(|e| match e {
                Event::SkillStarted { skill } => Some(*skill),
                _ => None,
            })
            .collect()
    }

    fn refusals(events: &[Event]) -> Vec<Refusal> {
        events
            .iter()
            .filter_map(|e| match e {
                Event::SkillRefused { why, .. } => Some(*why),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_key_with_no_skill_on_it_does_nothing() {
        let mut c = knowing([None, Some(Skill::WarCry)]);
        let before = c.fighter.clone();
        assert!(go(&mut c, press(0), 0.0).is_empty());
        assert_eq!(go(&mut c, press(SLOTS), 0.0), []);
        assert_eq!(c.fighter.swing, before.swing);
        assert_eq!(c.fighter.stamina, before.stamina);
        assert_eq!(c.fighter.skill_queued, None);
        assert_eq!(c.fighter.cooldown_progress(0), 1.0);
        assert_eq!(c.fighter.cooldown_progress(SLOTS), 1.0);
        assert_eq!(c.fighter.skill_refusal(0), None);
    }

    #[test]
    fn a_skill_pays_starts_lands_and_gives_the_weapon_back() {
        let mut c = knowing([Some(Skill::Whirl), Some(Skill::WarCry)]);
        let def = Skill::WarCry.def();
        let (Cost::Stamina(cost), stamina) = (def.cost, c.fighter.stamina) else {
            panic!("War Cry costs stamina");
        };
        let events = go(&mut c, press(1), 0.0);
        assert_eq!(
            events,
            [Event::SkillStarted {
                skill: Skill::WarCry
            }]
        );
        assert_eq!(c.fighter.acting, Some(Skill::WarCry));
        assert_eq!(c.fighter.swing, Swing::WindingUp { t: 0.0 });
        assert_eq!(c.fighter.stamina, stamina - cost);
        assert_eq!(c.fighter.cooldowns, [0.0, def.cooldown]);
        // Its own times, not the weapon's.
        let (windup, recover) = c.fighter.swing_times();
        assert_eq!(
            (windup, recover),
            (def.windup.seconds(0.0), def.recover.seconds(0.0))
        );
        // It lands once, at the end of its windup, and not before.
        let landed = |events: &[Event]| {
            events
                .iter()
                .filter(|e| {
                    matches!(
                        e,
                        Event::SkillLanded {
                            skill: Skill::WarCry,
                            ..
                        }
                    )
                })
                .count()
        };
        assert_eq!(
            landed(&go(&mut c, Controls::default(), windup - 3.0 * DT)),
            0
        );
        assert_eq!(landed(&go(&mut c, Controls::default(), 4.0 * DT)), 1);
        assert!(matches!(c.fighter.swing, Swing::Recovering { .. }));
        assert_eq!(c.fighter.acting, Some(Skill::WarCry));
        let rest = go(&mut c, Controls::default(), recover + 2.0 * DT);
        assert_eq!(landed(&rest), 0);
        assert_eq!((c.fighter.swing, c.fighter.acting), (Swing::Ready, None));
        // No swing was made of it, and the chain starts afresh.
        assert_eq!((c.fighter.combo, c.fighter.combo_window), (1, 0.0));
        // The other key was never touched.
        assert_eq!(c.fighter.cooldown_progress(0), 1.0);
        let p = c.fighter.cooldown_progress(1);
        assert!(p > 0.0 && p < 0.1, "{p}");
    }

    #[test]
    fn a_skill_measured_by_the_weapon_keeps_the_weapon_s_pace() {
        let mut c = knowing([Some(Skill::Whirl), None]);
        let weapon = c.fighter.weapon;
        go(&mut c, press(0), 0.0);
        let (windup, recover) = c.fighter.swing_times();
        let def = Skill::Whirl.def();
        assert_eq!(windup, def.windup.seconds(weapon.windup));
        assert_eq!(recover, def.recover.seconds(weapon.recover));
        assert!(windup > weapon.windup && recover > weapon.recover);
    }

    #[test]
    fn a_cooldown_runs_down_and_wisdom_sets_its_length() {
        for scale in [1.0, 0.6, 1.25] {
            let mut c = knowing([Some(Skill::Whirl), None]);
            c.fighter.cooldown_scale = scale;
            go(&mut c, press(0), 0.0);
            let length = Skill::Whirl.def().cooldown * scale;
            assert_eq!(c.fighter.cooldowns[0], length);
            assert_eq!(c.fighter.cooldown_lengths[0], length);
            go(&mut c, Controls::default(), length / 2.0);
            let half = c.fighter.cooldown_progress(0);
            assert!((half - 0.5).abs() < 0.02, "{half}");
            // Too soon: refused, and nothing is paid.
            c.fighter.stamina = c.fighter.max_stamina;
            let events = go(&mut c, press(0), 0.0);
            assert_eq!(refusals(&events), [Refusal::Cooldown]);
            assert_eq!(c.fighter.skill_refusal(0), Some(Refusal::Cooldown));
            assert_eq!(c.fighter.stamina, c.fighter.max_stamina);
            go(&mut c, Controls::default(), length / 2.0 + 0.1);
            assert_eq!(c.fighter.cooldowns[0], 0.0);
            assert_eq!(c.fighter.cooldown_lengths[0], 0.0);
            assert_eq!(c.fighter.cooldown_progress(0), 1.0);
            assert_eq!(started(&go(&mut c, press(0), 0.0)), [Skill::Whirl]);
        }
    }

    #[test]
    fn the_wrong_weapon_or_an_empty_bar_refuses_and_costs_nothing() {
        // A bow's skill with a sword in hand.
        let mut c = knowing([Some(Skill::Volley), Some(Skill::Blink)]);
        let stamina = c.fighter.stamina;
        let events = go(&mut c, press(0), 0.0);
        assert_eq!(refusals(&events), [Refusal::Weapon]);
        assert_eq!(events.len(), 1);
        assert_eq!((c.fighter.swing, c.fighter.acting), (Swing::Ready, None));
        assert_eq!(c.fighter.stamina, stamina);
        assert_eq!(c.fighter.cooldowns, [0.0; SLOTS]);
        // With the bow, it goes.
        c.fighter.weapon = Weapon::of(WeaponKind::Bow, 5.0);
        assert_eq!(started(&go(&mut c, press(0), 0.0)), [Skill::Volley]);

        // Too winded: the bar is told as well.
        let mut c = knowing([Some(Skill::Whirl), Some(Skill::Blink)]);
        c.fighter.stamina = 5.0;
        c.fighter.rested = 0.0;
        let events = go(&mut c, press(0), 0.0);
        assert_eq!(
            events,
            [
                Event::OutOfStamina,
                Event::SkillRefused {
                    skill: Skill::Whirl,
                    why: Refusal::Stamina
                }
            ]
        );
        assert_eq!((c.fighter.swing, c.fighter.acting), (Swing::Ready, None));
        assert_eq!(c.fighter.cooldowns, [0.0; SLOTS]);
        // Out of mana likewise.
        c.fighter.mana = 1.0;
        let events = go(&mut c, press(1), 0.0);
        assert_eq!(
            events,
            [
                Event::OutOfMana,
                Event::SkillRefused {
                    skill: Skill::Blink,
                    why: Refusal::Mana
                }
            ]
        );
        assert!(c.fighter.mana < 2.0);
        assert_eq!(c.fighter.cooldowns, [0.0; SLOTS]);
        // Mana is what Blink takes, and all of what it costs.
        c.fighter.mana = c.fighter.max_mana;
        let Cost::Mana(cost) = Skill::Blink.def().cost else {
            panic!("Blink costs mana");
        };
        let stamina = c.fighter.stamina;
        assert_eq!(started(&go(&mut c, press(1), 0.0)), [Skill::Blink]);
        assert!((c.fighter.mana - (c.fighter.max_mana - cost)).abs() < 0.1);
        assert!(c.fighter.stamina >= stamina);
    }

    #[test]
    fn a_press_while_the_weapon_is_busy_is_kept_a_moment() {
        // Pressed late in a swing: it goes as the weapon comes free.
        let mut c = knowing([Some(Skill::Whirl), None]);
        go(&mut c, Controls::tap(true), 0.0);
        let (windup, recover) = c.fighter.swing_times();
        let events = go(&mut c, Controls::default(), windup + recover - 0.2);
        assert!(started(&events).is_empty());
        assert_ne!(c.fighter.swing, Swing::Ready);
        let events = go(&mut c, press(0), 0.25);
        assert_eq!(started(&events), [Skill::Whirl]);

        // Pressed early in one: forgotten by the time it ends.
        let mut c = knowing([Some(Skill::Whirl), None]);
        go(&mut c, Controls::tap(true), 0.0);
        let events = go(&mut c, press(0), windup + recover + 0.5);
        assert!(started(&events).is_empty() && refusals(&events).is_empty());
        assert_eq!(c.fighter.skill_queued, None);
        assert_eq!(c.fighter.swing, Swing::Ready);

        // A skill under way takes no second press, of its own key or the
        // other's, until the weapon is free.
        let mut c = knowing([Some(Skill::Whirl), Some(Skill::WarCry)]);
        go(&mut c, press(0), 0.0);
        let events = go(&mut c, press(1), 0.05);
        assert!(started(&events).is_empty());
        assert_eq!(c.fighter.acting, Some(Skill::Whirl));
    }

    #[test]
    fn a_skill_drops_the_guard_and_a_charge_and_a_dodge_cuts_its_recovery() {
        let mut c = knowing([None, Some(Skill::WarCry)]);
        let guard = Controls {
            guard: true,
            ..Controls::default()
        };
        go(&mut c, guard, 0.0);
        assert!(matches!(c.fighter.stance, Stance::Guarding { .. }));
        let events = go(
            &mut c,
            Controls {
                guard: false,
                ..press(1)
            },
            0.0,
        );
        assert_eq!(started(&events), [Skill::WarCry]);
        assert_eq!(c.fighter.stance, Stance::Open);
        assert_eq!((c.fighter.held, c.fighter.queued), (None, None));
        // No dodge out of the windup; out of the recovery, yes, and the
        // skill is over with it.
        let dodge = Controls {
            dodge: true,
            ..Controls::default()
        };
        go(&mut c, dodge, 0.0);
        assert_eq!(c.fighter.stance, Stance::Open);
        let (windup, _) = c.fighter.swing_times();
        go(&mut c, Controls::default(), windup + 2.0 * DT);
        assert!(matches!(c.fighter.swing, Swing::Recovering { .. }));
        go(&mut c, dodge, 0.0);
        assert!(matches!(c.fighter.stance, Stance::Dodging { .. }));
        assert_eq!((c.fighter.swing, c.fighter.acting), (Swing::Ready, None));
        // The cooldown is not given back.
        assert!(c.fighter.cooldowns[1] > 0.0);
    }

    #[test]
    fn learning_keeps_a_cooldown_for_the_same_skill_only() {
        let mut c = knowing([Some(Skill::Whirl), Some(Skill::WarCry)]);
        go(&mut c, press(0), 1.0);
        go(&mut c, press(1), 0.0);
        let running = c.fighter.cooldowns;
        assert!(running[0] > 0.0 && running[1] > 0.0);
        // The same two again (the world does this whenever gear changes).
        c.fighter.learn([Some(Skill::Whirl), Some(Skill::WarCry)]);
        assert_eq!(c.fighter.cooldowns, running);
        // Another in its place starts ready; the one kept goes on waiting.
        c.fighter.learn([Some(Skill::Whirl), Some(Skill::Blink)]);
        assert_eq!(c.fighter.cooldowns, [running[0], 0.0]);
        assert_eq!(c.fighter.cooldown_lengths[1], 0.0);
        c.fighter.learn([None; SLOTS]);
        assert_eq!(c.fighter.cooldowns, [0.0; SLOTS]);
        assert_eq!(c.fighter.skills, [None; SLOTS]);
    }
}

/// What each active skill does as it lands.
#[cfg(test)]
mod skill_landings {
    use super::*;
    use crate::grid::AsciiGrid;

    const DT: f32 = 1.0 / 60.0;
    const NORTH: Vec2 = Vec2::NEG_Y;
    const EAST: Vec2 = Vec2::X;
    /// The middle of the [`hall`].
    const HERE: Vec2 = Vec2::new(6.5, 6.5);

    /// An open hall, eleven tiles each way inside its walls.
    fn hall() -> AsciiGrid {
        let wall = "#############";
        let row = "#...........#";
        let mut rows = vec![wall];
        rows.extend([row; 11]);
        rows.push(wall);
        AsciiGrid::new(&rows)
    }

    fn fight(weapon: Weapon, enemies: &[(EnemyKind, Vec2)]) -> Combat {
        let mut c = Combat::new();
        c.fighter.weapon = weapon;
        for &(kind, pos) in enemies {
            c.enemies.push(Enemy::new(kind, false, 1, pos));
        }
        c
    }

    /// Lands `skill` this instant with the player at `at`, facing north.
    fn land_at(
        c: &mut Combat,
        g: &AsciiGrid,
        skill: Skill,
        at: Vec2,
        controls: Controls,
    ) -> (Vec2, Vec<Event>) {
        let mut pos = at;
        let mut events = Vec::new();
        c.land_skill(g, skill, &mut pos, NORTH, controls, &mut events);
        (pos, events)
    }

    fn land(c: &mut Combat, g: &AsciiGrid, skill: Skill) -> Vec<Event> {
        let (pos, events) = land_at(c, g, skill, HERE, Controls::default());
        assert_eq!(pos, HERE, "{skill:?} moved the player");
        events
    }

    /// `seconds` of the fight with the player standing at [`HERE`] and
    /// touching nothing.
    fn wait(c: &mut Combat, g: &AsciiGrid, seconds: f32) -> Vec<Event> {
        let mut pos = HERE;
        let mut events = Vec::new();
        for _ in 0..(seconds / DT).round() as u32 {
            c.tick(g, &mut pos, NORTH, Controls::default(), DT, &mut events);
        }
        events
    }

    fn count(events: &[Event], f: impl Fn(&Event) -> bool) -> usize {
        events.iter().filter(|e| f(e)).count()
    }

    fn bow() -> Weapon {
        Weapon::of(WeaponKind::Bow, 10.0)
    }

    fn staff() -> Weapon {
        Weapon::of(WeaponKind::Staff, 12.0)
    }

    #[test]
    fn whirl_strikes_everything_in_reach_on_every_side() {
        let g = hall();
        let ring = [NORTH, -NORTH, EAST, -EAST];
        let mut foes: Vec<(EnemyKind, Vec2)> = ring
            .iter()
            .map(|&d| (EnemyKind::Skeleton, HERE + d))
            .collect();
        foes.push((EnemyKind::Skeleton, HERE + NORTH * 2.6));
        let mut c = fight(SWORD, &foes);
        let health = c.enemies[0].health;
        let events = land(&mut c, &g, Skill::Whirl);
        let dealt = SWORD.damage * WHIRL_DAMAGE;
        assert_eq!(
            events[0],
            Event::SkillLanded {
                skill: Skill::Whirl,
                pos: HERE
            }
        );
        for (e, d) in c.enemies.iter().zip(ring) {
            assert!((health - e.health - dealt).abs() < 1e-3, "{}", e.health);
            // Driven straight away from the player.
            assert!(e.knock.dot(d) > 0.0 && e.knock.perp_dot(d).abs() < 1e-4);
        }
        assert_eq!(c.enemies[4].health, health, "out of reach");
        assert_eq!(count(&events, |e| matches!(e, Event::Struck { .. })), 4);
        assert_eq!(
            events.last(),
            Some(&Event::SwingHit {
                damage: dealt,
                stroke: Stroke::Heavy { charge: 0.0 }
            })
        );

        // An ordinary swing from the same place reaches only what is in
        // front.
        let mut plain = fight(SWORD, &foes);
        let mut events = Vec::new();
        plain.land_swing(&g, HERE, NORTH, &mut events);
        assert_eq!(count(&events, |e| matches!(e, Event::Struck { .. })), 1);

        // At the air, it is a miss like any other.
        let mut alone = fight(SWORD, &[]);
        let events = land(&mut alone, &g, Skill::Whirl);
        assert_eq!(events.len(), 2);
        assert_eq!(events[1], Event::SwingMissed);
    }

    #[test]
    fn whirl_is_a_heavy_swing_to_the_worn_enchants_and_smashes_what_stands_near() {
        let g = hall();
        let mut c = fight(SWORD, &[(EnemyKind::Ghoul, HERE - NORTH)]);
        c.enemies[0].health = 1.0;
        c.fighter.gear.plunder = 0.5;
        c.fighter.gear.riposte = 0.5;
        c.fighter.riposte = 1.0;
        let events = land(&mut c, &g, Skill::Whirl);
        let procs = |which: Enchant| count(&events, |e| *e == Event::Proc { enchant: which });
        assert_eq!(procs(Enchant::Plunder), 1);
        assert_eq!(procs(Enchant::Riposte), 1);
        assert_eq!(c.fighter.riposte, 0.0);
        assert!(!c.enemies[0].is_alive());
    }

    #[test]
    fn a_war_cry_staggers_the_ordinary_near_and_wears_at_the_great() {
        let g = hall();
        let mut c = fight(
            SWORD,
            &[
                (EnemyKind::Skeleton, HERE + NORTH * 2.0),
                (EnemyKind::Ghoul, HERE - NORTH * 3.5),
                (EnemyKind::Skeleton, HERE + EAST * 5.0),
                (EnemyKind::Brute, HERE - EAST * 3.0),
            ],
        );
        let before: Vec<f32> = c.enemies.iter().map(|e| e.health).collect();
        let poise = c.enemies[3].stats.poise;
        assert!(c.enemies[3].kind.is_boss_tier() && poise > WAR_CRY_POISE);
        let events = land(&mut c, &g, Skill::WarCry);
        assert_eq!(
            events[0],
            Event::SkillLanded {
                skill: Skill::WarCry,
                pos: HERE
            }
        );
        // No one is hurt by a shout.
        let after: Vec<f32> = c.enemies.iter().map(|e| e.health).collect();
        assert_eq!(after, before);
        let reeling = Mind::Staggered {
            t: 0.0,
            length: WAR_CRY_STAGGER,
        };
        assert_eq!(c.enemies[0].mind, reeling);
        assert_eq!(c.enemies[1].mind, reeling);
        // Out of earshot: it has not so much as noticed.
        assert_eq!(c.enemies[2].mind, Mind::Idle);
        // The great keep their feet the first time, and know who shouted.
        assert_eq!(c.enemies[3].mind, Mind::Chasing);
        assert_eq!(c.enemies[3].poise, poise - WAR_CRY_POISE);
        assert_eq!(
            count(&events, |e| matches!(e, Event::EnemyStaggered { .. })),
            2
        );
        assert_eq!(events.len(), 3);
        // Those it reached unawares will rouse the ones near them.
        assert!(c.enemies[0].alarm && c.enemies[3].alarm && !c.enemies[2].alarm);
        // One already reeling is left as it is; the great break in the end.
        let cries = (poise / WAR_CRY_POISE).ceil() as usize;
        for _ in 1..cries {
            land(&mut c, &g, Skill::WarCry);
        }
        assert_eq!(c.enemies[0].mind, reeling);
        assert!(c.enemies[3].is_staggered());
        // They reel as long as the cry says, and then come on.
        wait(&mut c, &g, WAR_CRY_STAGGER - 0.1);
        assert!(c.enemies[0].is_staggered());
        wait(&mut c, &g, 0.2);
        assert!(!c.enemies[0].is_staggered());
    }

    #[test]
    fn a_war_cry_does_not_carry_through_a_wall() {
        let g = AsciiGrid::new(&["#######", "#..#..#", "#..#..#", "#######"]);
        let at = Vec2::new(1.5, 1.5);
        let mut c = fight(
            SWORD,
            &[
                (EnemyKind::Skeleton, Vec2::new(4.5, 1.5)),
                (EnemyKind::Skeleton, Vec2::new(2.5, 2.5)),
            ],
        );
        let (_, events) = land_at(&mut c, &g, Skill::WarCry, at, Controls::default());
        assert_eq!(c.enemies[0].mind, Mind::Idle);
        assert!(c.enemies[1].is_staggered());
        assert_eq!(events.len(), 2);
    }

    #[test]
    fn a_volley_is_three_whole_arrows_in_a_fan() {
        let g = hall();
        let mut c = fight(bow(), &[]);
        let events = land(&mut c, &g, Skill::Volley);
        let fired = Event::ShotFired {
            kind: ShotKind::Arrow,
        };
        assert_eq!(count(&events, |e| *e == fired), VOLLEY_ARROWS);
        assert_eq!(events.len(), 1 + VOLLEY_ARROWS);
        assert_eq!(c.shots.len(), 3);
        for shot in &c.shots {
            assert_eq!(
                (shot.kind, shot.side, shot.pierce),
                (ShotKind::Arrow, Side::Player, 0)
            );
            assert_eq!(shot.damage, bow().damage);
            assert_eq!(shot.left, bow().shot_range);
            assert!((shot.dir.length() - 1.0).abs() < 1e-5);
        }
        // The middle one straight ahead, the others the same angle either
        // side of it.
        assert!(c.shots[0].dir.distance(NORTH) < 1e-5);
        for side in [1, 2] {
            let angle = c.shots[side].dir.angle_to(NORTH).abs();
            assert!((angle - VOLLEY_SPREAD).abs() < 1e-4, "{angle}");
        }
        assert!(c.shots[1].dir.x * c.shots[2].dir.x < 0.0);

        // Close to, all three find the same mark.
        let mut c = fight(bow(), &[(EnemyKind::Skeleton, HERE + NORTH * 1.2)]);
        let health = c.enemies[0].health;
        land(&mut c, &g, Skill::Volley);
        let events = wait(&mut c, &g, 0.3);
        assert_eq!(count(&events, |e| matches!(e, Event::ShotHit { .. })), 3);
        assert!((health - c.enemies[0].health - 3.0 * bow().damage).abs() < 1e-3);
    }

    #[test]
    fn a_piercing_shot_flies_through_all_it_strikes_and_strikes_each_once() {
        let g = hall();
        let line = [
            (EnemyKind::Skeleton, HERE + NORTH * 2.0),
            (EnemyKind::Skeleton, HERE + NORTH * 3.5),
        ];
        let mut c = fight(bow(), &line);
        let health = c.enemies[0].health;
        let events = land(&mut c, &g, Skill::PiercingShot);
        assert_eq!(events.len(), 2);
        let shot = c.shots[0];
        assert_eq!(c.shots.len(), 1);
        assert_eq!(shot.pierce, 1);
        assert_eq!(shot.damage, bow().damage * PIERCE_DAMAGE);
        assert_eq!(shot.impact, bow().impact * SHOT_IMPACT * PIERCE_IMPACT);
        assert_eq!(shot.knockback, bow().knockback * PIERCE_KNOCKBACK);
        let events = wait(&mut c, &g, 1.5);
        // Both in the line, once each, though the blow drives each along
        // the arrow's own path; then the wall.
        assert_eq!(count(&events, |e| matches!(e, Event::ShotHit { .. })), 2);
        assert_eq!(count(&events, |e| matches!(e, Event::ShotSpent { .. })), 1);
        assert!(c.shots.is_empty());
        for e in &c.enemies {
            assert!(
                (health - e.health - shot.damage).abs() < 1e-3,
                "{}",
                e.health
            );
            assert_eq!(e.pierced[0], 1);
        }
        // The next one is a shot of its own and strikes them again.
        land(&mut c, &g, Skill::PiercingShot);
        assert_eq!(c.shots[0].pierce, 2);

        // A plain arrow is spent on the first.
        let mut c = fight(bow(), &line);
        let mut events = Vec::new();
        c.fire(&g, ShotKind::Arrow, HERE, NORTH, &mut events);
        let events = wait(&mut c, &g, 1.5);
        assert_eq!(count(&events, |e| matches!(e, Event::ShotHit { .. })), 1);
        assert_eq!(c.enemies[1].health, health);
    }

    #[test]
    fn a_piercing_shot_that_struck_someone_is_no_miss_to_flurry() {
        let g = hall();
        let mut c = fight(bow(), &[(EnemyKind::Skeleton, HERE + NORTH * 2.0)]);
        c.fighter.gear.flurry = 0.05;
        land(&mut c, &g, Skill::PiercingShot);
        wait(&mut c, &g, 1.5);
        assert!(c.shots.is_empty());
        assert_eq!(c.fighter.flurry, 1);
        // One that struck no one is.
        let mut c = fight(bow(), &[]);
        c.fighter.gear.flurry = 0.05;
        c.fighter.flurry = 2;
        c.fighter.flurry_left = 10.0;
        land(&mut c, &g, Skill::PiercingShot);
        wait(&mut c, &g, 1.5);
        assert_eq!(c.fighter.flurry, 0);
    }

    #[test]
    fn a_nova_hurts_and_hurls_back_what_is_near() {
        let g = hall();
        let foes = [
            (EnemyKind::Skeleton, HERE + NORTH * 1.5),
            (EnemyKind::Skeleton, HERE - NORTH * 2.0),
            (EnemyKind::Skeleton, HERE + EAST * 3.5),
        ];
        let mut c = fight(staff(), &foes);
        let health = c.enemies[0].health;
        let events = land(&mut c, &g, Skill::Nova);
        let w = staff();
        let dealt = w.damage / (w.windup + w.recover) * NOVA_CASTING;
        assert!(dealt > w.damage && dealt < health);
        assert_eq!(
            events[0],
            Event::SkillLanded {
                skill: Skill::Nova,
                pos: HERE
            }
        );
        for (e, d) in c.enemies.iter().zip([NORTH, -NORTH]) {
            assert!((health - e.health - dealt).abs() < 1e-3, "{}", e.health);
            // Its footing broken, it is thrown the whole way, straight out.
            assert!(e.is_staggered());
            assert!(
                (e.knock - d * NOVA_KNOCKBACK).length() < 1e-4,
                "{}",
                e.knock
            );
        }
        assert_eq!(c.enemies[2].health, health, "out of the blast");
        assert_eq!(c.enemies[2].mind, Mind::Idle);
        assert_eq!(count(&events, |e| matches!(e, Event::Struck { .. })), 2);

        // A wand's is as much casting, of a wand.
        let wand = Weapon::of(WeaponKind::Wand, 5.0);
        let mut c = fight(wand, &foes);
        land(&mut c, &g, Skill::Nova);
        let dealt = wand.damage / (wand.windup + wand.recover) * NOVA_CASTING;
        assert!((health - c.enemies[0].health - dealt).abs() < 1e-3);
    }

    #[test]
    fn a_nova_is_a_blast_to_the_worn_enchants_and_stops_at_walls() {
        let g = AsciiGrid::new(&["#######", "#..#..#", "#..#..#", "#######"]);
        let at = Vec2::new(2.5, 1.5);
        let mut c = fight(
            staff(),
            &[
                (EnemyKind::Skeleton, Vec2::new(4.5, 1.5)),
                (EnemyKind::Skeleton, Vec2::new(1.5, 2.5)),
            ],
        );
        let health = c.enemies[0].health;
        // Magic on hit is for a bolt that strikes, not for a blast.
        c.fighter.gear.runed = 7.0;
        c.fighter.gear.flurry = 0.05;
        let (_, events) = land_at(&mut c, &g, Skill::Nova, at, Controls::default());
        let w = staff();
        let dealt = w.damage / (w.windup + w.recover) * NOVA_CASTING;
        assert_eq!(c.enemies[0].health, health, "behind the wall");
        assert!((health - c.enemies[1].health - dealt).abs() < 1e-3);
        assert_eq!(count(&events, |e| matches!(e, Event::Struck { .. })), 1);
        assert_eq!(c.fighter.flurry, 1);
        // One that catches no one is no miss.
        c.enemies.clear();
        let (_, events) = land_at(&mut c, &g, Skill::Nova, at, Controls::default());
        assert_eq!(events.len(), 1);
        assert_eq!(c.fighter.flurry, 1);
    }

    #[test]
    fn a_blink_steps_the_way_the_keys_point_or_the_way_the_player_looks() {
        let g = hall();
        let mut c = fight(staff(), &[]);
        let (pos, events) = land_at(&mut c, &g, Skill::Blink, HERE, Controls::default());
        assert!(pos.distance(HERE + NORTH * BLINK_DISTANCE) < 1e-3, "{pos}");
        assert_eq!(
            events,
            [Event::SkillLanded {
                skill: Skill::Blink,
                pos: HERE
            }]
        );
        for dir in [EAST, -EAST, -NORTH, Vec2::new(1.0, 1.0)] {
            let keys = Controls {
                move_dir: dir,
                ..Controls::default()
            };
            let (pos, _) = land_at(&mut c, &g, Skill::Blink, HERE, keys);
            let want = HERE + dir.normalize() * BLINK_DISTANCE;
            assert!(pos.distance(want) < 1e-3, "{dir}: {pos}");
        }
        // It needs nothing in hand.
        let mut c = fight(FISTS, &[]);
        let (pos, _) = land_at(&mut c, &g, Skill::Blink, HERE, Controls::default());
        assert!(pos.distance(HERE) > 3.9);
    }

    #[test]
    fn a_blink_goes_past_what_stands_in_the_way_but_never_through_a_wall() {
        let g = hall();
        // Through an enemy, to the far side of it.
        let mut c = fight(staff(), &[(EnemyKind::Skeleton, HERE + NORTH * 2.0)]);
        let (pos, _) = land_at(&mut c, &g, Skill::Blink, HERE, Controls::default());
        assert!(pos.distance(HERE + NORTH * BLINK_DISTANCE) < 1e-3, "{pos}");
        // Never into one: it ends short, clear of the body.
        let mut c = fight(
            staff(),
            &[(EnemyKind::Skeleton, HERE + NORTH * BLINK_DISTANCE)],
        );
        let (pos, _) = land_at(&mut c, &g, Skill::Blink, HERE, Controls::default());
        let e = &c.enemies[0];
        assert!(
            pos.distance(e.pos) >= e.stats.radius + player::RADIUS,
            "{pos}"
        );
        assert!(pos.y < HERE.y - 2.5 && pos.x == HERE.x, "{pos}");
        // A wall ends it where there is still room to stand.
        let near = Vec2::new(6.5, 2.5);
        let (pos, _) = land_at(&mut c, &g, Skill::Blink, near, Controls::default());
        assert!(!collision::overlaps_wall(&g, pos, player::RADIUS));
        assert!(pos.y < 1.0 + player::RADIUS + 0.06 && pos.y >= 1.0 + player::RADIUS - 1e-3);
        // However thin the wall, and whatever lies beyond it.
        let thin = AsciiGrid::new(&["#####", "#...#", "#####", "#...#", "#...#", "#####"]);
        let from = Vec2::new(2.5, 4.5);
        let (pos, _) = land_at(&mut c, &thin, Skill::Blink, from, Controls::default());
        assert!(pos.y >= 3.0 + player::RADIUS - 1e-3, "{pos}");
        assert!(!collision::overlaps_wall(&thin, pos, player::RADIUS));
        // Hemmed in on every side, it goes no further than the cell.
        let cell = AsciiGrid::new(&["###", "#.#", "###"]);
        let at = Vec2::new(1.5, 1.5);
        let (pos, events) = land_at(&mut c, &cell, Skill::Blink, at, Controls::default());
        assert!(pos.distance(at) <= 0.5 - player::RADIUS + 1e-3, "{pos}");
        assert!(!collision::overlaps_wall(&cell, pos, player::RADIUS));
        assert_eq!(events.len(), 1);
    }

    #[test]
    fn a_skill_whose_weapon_has_gone_comes_to_nothing() {
        let g = hall();
        let foes = [(EnemyKind::Skeleton, HERE + NORTH)];
        for (skill, wrong) in [
            (Skill::Whirl, bow()),
            (Skill::Volley, SWORD),
            (Skill::PiercingShot, staff()),
            (Skill::Nova, SWORD),
        ] {
            let mut c = fight(wrong, &foes);
            let before = c.clone();
            assert!(land(&mut c, &g, skill).is_empty(), "{skill:?}");
            assert_eq!(c, before);
        }
    }

    #[test]
    fn each_skill_goes_from_its_key_to_its_landing_in_its_own_time() {
        let g = hall();
        for (skill, weapon) in [
            (Skill::Whirl, SWORD),
            (Skill::WarCry, SWORD),
            (Skill::Volley, bow()),
            (Skill::PiercingShot, bow()),
            (Skill::Nova, staff()),
            (Skill::Blink, staff()),
        ] {
            let def = skill.def();
            let mut c = fight(weapon, &[]);
            c.fighter.max_mana = 100.0;
            c.fighter.mana = 100.0;
            let mut skills = [None; SLOTS];
            skills[def.slot] = Some(skill);
            c.fighter.learn(skills);
            let mut pos = HERE;
            let mut events = Vec::new();
            let press = Controls {
                skill: Some(def.slot),
                ..Controls::default()
            };
            c.tick(&g, &mut pos, NORTH, press, DT, &mut events);
            assert_eq!(events, [Event::SkillStarted { skill }]);
            let (windup, recover) = c.fighter.swing_times();
            let mut ticks = 0;
            while !events
                .iter()
                .any(|e| matches!(e, Event::SkillLanded { .. }))
            {
                c.tick(&g, &mut pos, NORTH, Controls::default(), DT, &mut events);
                ticks += 1;
                assert!(ticks < 200, "{skill:?} never landed");
            }
            let took = ticks as f32 * DT;
            assert!(
                (took - windup).abs() <= 1.5 * DT,
                "{skill:?}: {took} for {windup}"
            );
            // Blink has carried the player off; nothing else moves them.
            assert_eq!(pos != HERE, skill == Skill::Blink, "{skill:?}");
            // A dodge's smear is not for a step through the air.
            assert_eq!(c.fighter.dashed, Vec2::ZERO);
            let mut after = 0;
            while c.fighter.swing != Swing::Ready {
                c.tick(&g, &mut pos, NORTH, Controls::default(), DT, &mut events);
                after += 1;
                assert!(after < 200, "{skill:?} never ended");
            }
            assert!((after as f32 * DT - recover).abs() <= 1.5 * DT, "{skill:?}");
            assert_eq!(c.fighter.acting, None);
        }
    }
}

/// A floor's boss keeps to its room, and lets go of a player who leaves it
/// (see [`Lair`] and [`Mind::Returning`]).
#[cfg(test)]
mod lair {
    use super::*;
    use crate::grid::AsciiGrid;

    const DT: f32 = 1.0 / 60.0;
    /// Where the boss waits.
    const HOME: Vec2 = Vec2::new(5.5, 4.5);
    /// In the room, a tile in from its doorway.
    const INSIDE: Vec2 = Vec2::new(9.5, 4.5);
    /// In the doorway itself, which is not the room's.
    const DOORWAY: Vec2 = Vec2::new(11.5, 4.5);
    /// Down the passage, in plain sight of all the room's middle row.
    const OUTSIDE: Vec2 = Vec2::new(13.5, 4.5);

    /// A room ten tiles by seven with one doorway in its east wall, a
    /// passage beyond it, and a cell nothing leads to.
    fn arena() -> (AsciiGrid, Lair) {
        let grid = AsciiGrid::new(&[
            "##################",
            "#..........#######",
            "#..........#...###",
            "#..........#######",
            "#..........+.....#",
            "#..........#######",
            "#..........#######",
            "#..........#######",
            "##################",
        ]);
        let lair = Lair {
            tile: (1, 1),
            size: (10, 7),
            home: HOME,
        };
        (grid, lair)
    }

    fn bosses() -> impl Iterator<Item = EnemyKind> {
        EnemyKind::ALL.into_iter().filter(|kind| kind.is_boss())
    }

    /// `kind` at `pos` on the fifth floor, the arena its lair, and a player
    /// no blow will kill.
    fn held(kind: EnemyKind, pos: Vec2) -> Combat {
        let mut c = Combat::new();
        c.lair = Some(arena().1);
        c.enemies.push(Enemy::new(kind, false, 5, pos));
        c.fighter.max_health = 1e9;
        c.fighter.health = 1e9;
        c
    }

    /// `seconds` of the fight with the player where `at` puts them at each
    /// moment. The boss, the first of the enemies, is never out of its room
    /// or in a wall.
    fn play(c: &mut Combat, seconds: f32, at: impl Fn(f32) -> Vec2) -> Vec<Event> {
        let (grid, lair) = arena();
        let mut events = Vec::new();
        for k in 0..(seconds / DT).round() as u32 {
            let mut player = at(k as f32 * DT);
            let forward = (c.enemies[0].pos - player)
                .try_normalize()
                .unwrap_or(Vec2::NEG_Y);
            c.tick(
                &grid,
                &mut player,
                forward,
                Controls::default(),
                DT,
                &mut events,
            );
            let boss = &c.enemies[0];
            assert!(
                lair.holds(boss.pos),
                "{:?} left its room: {}",
                boss.kind,
                boss.pos
            );
            assert!(
                !collision::overlaps_wall(&grid, boss.pos, boss.stats.radius),
                "{:?} is in a wall at {}",
                boss.kind,
                boss.pos
            );
        }
        events
    }

    fn withdrew(e: &Event) -> bool {
        matches!(e, Event::EnemyWithdrew { .. })
    }

    fn restored(e: &Event) -> bool {
        matches!(e, Event::EnemyRestored { .. })
    }

    fn count(events: &[Event], f: impl Fn(&Event) -> bool) -> usize {
        events.iter().filter(|e| f(e)).count()
    }

    #[test]
    fn a_floor_with_a_boss_has_its_room_for_a_lair() {
        let at = |seed, depth| {
            let params = dungeon::GenParams {
                depth,
                ..Default::default()
            };
            dungeon::generate(seed, &params)
        };
        for seed in 0..40 {
            for depth in 1..=10 {
                let floor = at(seed, depth);
                let mut c = Combat::new();
                c.populate(&floor, seed);
                let Some(room) = floor.boss_room else {
                    assert_eq!(c.lair, None, "seed {seed} depth {depth}");
                    continue;
                };
                let room = floor.rooms[room];
                let lair = c.lair.expect("a boss floor has a lair");
                assert_eq!(lair.tile, (room.x as i32, room.y as i32));
                assert_eq!(lair.size, (room.w as i32, room.h as i32));
                let boss = c.enemies.iter().find(|e| e.kind.is_boss()).unwrap();
                assert_eq!(lair.home, boss.pos);
                assert!(lair.holds(boss.pos));
                for (x, y) in [(room.x, room.y), (room.x + room.w - 1, room.y + room.h - 1)] {
                    assert!(lair.has((x as i32, y as i32)));
                }
                assert!(!lair.has((room.x as i32 - 1, room.y as i32)));
                assert!(!lair.has((room.x as i32, (room.y + room.h) as i32)));
            }
        }
        // The next floor has none, and forgets the last one's.
        let mut c = Combat::new();
        c.populate(&at(1, 5), 1);
        assert!(c.lair.is_some());
        c.populate(&at(1, 6), 1);
        assert_eq!(c.lair, None);
    }

    #[test]
    fn a_boss_never_follows_the_player_out_of_its_room() {
        for kind in bosses() {
            // The player comes in, lets it close, and backs out through the
            // doorway and down the passage, over and over.
            let mut c = held(kind, HOME);
            let events = play(&mut c, 40.0, |t| {
                let phase = (t % 8.0) / 8.0;
                let x = if phase < 0.5 {
                    INSIDE.x - 2.0 + phase * 12.0
                } else {
                    INSIDE.x + 4.0 - (phase - 0.5) * 12.0
                };
                Vec2::new(x, 4.5)
            });
            assert!(count(&events, withdrew) >= 4, "{kind:?}");
        }
    }

    #[test]
    fn a_charge_stops_at_the_doorway() {
        for kind in bosses().filter(|kind| kind.charge().is_some()) {
            // Already charging, straight at the doorway, the player aside.
            let mut c = held(kind, Vec2::new(6.5, 4.5));
            c.enemies[0].face(Vec2::X);
            c.enemies[0].mind = Mind::Charging { gone: 0.0 };
            let events = play(&mut c, 2.0, |_| Vec2::new(9.5, 1.5));
            let boss = &c.enemies[0];
            assert!(boss.pos.x + boss.stats.radius <= 11.0 + 1e-3, "{kind:?}");
            assert!(
                events
                    .iter()
                    .any(|e| matches!(e, Event::EnemyCrashed { .. })),
                "{kind:?} met the doorway as a wall"
            );
        }
    }

    #[test]
    fn a_boss_lets_go_of_a_player_who_leaves_and_is_soon_whole_again() {
        for kind in bosses() {
            for leave_to in [DOORWAY, OUTSIDE] {
                let mut c = held(kind, Vec2::new(8.5, 5.5));
                let full = c.enemies[0].stats.max_health;
                c.enemies[0].mind = Mind::WindingUp { t: 0.1 };
                c.enemies[0].health = full * 0.1;
                c.enemies[0].poise = 1.0;
                c.enemies[0]
                    .ails
                    .dose(crate::poison::Lasting::Poison, full * 0.5);
                // Out for less than its grace they are not let go, though
                // nothing harms it from the first: the poison on it waits.
                let events = play(&mut c, LAIR_GRACE - 2.0 * DT, |_| leave_to);
                assert_eq!(count(&events, withdrew), 0, "{kind:?}");
                assert!(c.enemies[0].is_after_the_player() && c.enemies[0].warded);
                assert_eq!(c.enemies[0].health, full * 0.1);
                assert!(!events.iter().any(|e| matches!(e, Event::PoisonBit { .. })));
                // Then it lets go.
                let events = play(&mut c, 4.0 * DT, |_| leave_to);
                assert_eq!(count(&events, withdrew), 1, "{kind:?}");
                assert!(c.enemies[0].is_returning());
                assert!(!c.enemies[0].is_after_the_player());
                assert!(c.unnoticed(), "Vigil counts it as gone");
                // Home in a moment, and whole in two seconds more.
                let events = play(&mut c, 0.9 / LAIR_MEND + 1.5, |_| leave_to);
                let boss = &c.enemies[0];
                assert_eq!(boss.mind, Mind::Idle, "{kind:?}");
                assert_eq!(boss.pos, HOME);
                assert_eq!(boss.health, full);
                assert_eq!(boss.poise, boss.stats.poise);
                assert_eq!(boss.ails, crate::poison::Ails::default());
                assert_eq!(count(&events, withdrew), 0);
                assert_eq!(count(&events, restored), 1);
                let hurt = |e: &Event| {
                    matches!(
                        e,
                        Event::PlayerHit { .. } | Event::EnemyBlow { .. } | Event::PoisonBit { .. }
                    )
                };
                assert_eq!(count(&events, hurt), 0, "{kind:?}");
                // And there it stays, with nothing more to tell.
                let events = play(&mut c, 3.0, |_| leave_to);
                assert_eq!(c.enemies[0].mind, Mind::Idle);
                assert_eq!(c.enemies[0].pos, HOME);
                assert!(events.is_empty(), "{kind:?}: {events:?}");
            }
        }
    }

    #[test]
    fn a_boss_sees_nobody_who_is_not_in_its_room() {
        for kind in bosses() {
            // In the doorway, in plain sight and well within its notice.
            let mut c = held(kind, HOME);
            assert!(DOORWAY.distance(HOME) < c.enemies[0].stats.notice);
            let events = play(&mut c, 3.0, |_| DOORWAY);
            assert_eq!(c.enemies[0].mind, Mind::Idle, "{kind:?}");
            assert!(events.is_empty(), "{kind:?}: {events:?}");
            // One step in, and it has them.
            let events = play(&mut c, 0.1, |_| INSIDE);
            assert!(c.enemies[0].is_after_the_player(), "{kind:?}");
            assert_eq!(
                count(&events, |e| matches!(e, Event::EnemyNoticed { .. })),
                1
            );
        }
    }

    #[test]
    fn nothing_harms_a_boss_on_its_way_home_and_it_heeds_nobody() {
        for kind in bosses() {
            let (grid, _) = arena();
            let mut c = held(kind, Vec2::new(9.5, 2.5));
            let full = c.enemies[0].stats.max_health;
            c.enemies[0].mind = Mind::Chasing;
            // Hurt, but not so far that it calls anyone up in its grace.
            c.enemies[0].health = full * 0.9;
            play(&mut c, LAIR_GRACE + 2.0 * DT, |_| OUTSIDE);
            assert!(c.enemies[0].is_returning());
            // The player is back in at once, and everything is thrown at it.
            let mut events = Vec::new();
            let mut least = c.enemies[0].health;
            for _ in 0..600 {
                if !c.enemies[0].is_returning() {
                    break;
                }
                let blow = Blow {
                    damage: full,
                    dir: Vec2::X,
                    knockback: 3.0,
                    impact: 1e6,
                };
                let boss = &mut c.enemies[0];
                assert_eq!(strike(&grid, boss, blow, &mut events), 0.0);
                strike_as(
                    &mut c.fighter,
                    &grid,
                    boss,
                    blow,
                    Hit::Swing(Stroke::Finisher),
                    &mut events,
                );
                boss.cowed(&mut events);
                boss.lose(4.0);
                assert!(boss.is_returning() && boss.is_alive(), "{kind:?}");
                assert!(boss.health >= least, "{kind:?}");
                least = boss.health;
                events.extend(play(&mut c, DT, |_| INSIDE));
            }
            // Nothing was told of all that but that every blow did nothing,
            // and then its getting home whole; and then it sees who is
            // standing in its room.
            let boss = &c.enemies[0];
            assert_eq!((boss.health, boss.pos), (full, HOME), "{kind:?}");
            let unharmed = |e: &Event| matches!(e, Event::Unharmed { .. });
            let blows = count(&events, unharmed);
            assert!(blows >= 2 && blows % 2 == 0, "{kind:?}: {blows}");
            assert_eq!(events.len(), blows + 1, "{kind:?}: {events:?}");
            assert!(restored(events.last().unwrap()));
            assert_eq!(c.fighter.health, 1e9, "nothing was leeched of it");
            let events = play(&mut c, 0.1, |_| INSIDE);
            assert!(c.enemies[0].is_after_the_player(), "{kind:?}");
            assert_eq!(
                count(&events, |e| matches!(e, Event::EnemyNoticed { .. })),
                1
            );
        }
    }

    #[test]
    fn nothing_harms_a_boss_from_outside_its_room() {
        for kind in bosses() {
            for from in [DOORWAY, OUTSIDE] {
                // A bolt down the passage at one that waits, over and over,
                // and a War Cry from the doorway: it is not hurt, roused or
                // shaken, and all that is told is that each bolt did nothing.
                let mut c = held(kind, HOME);
                let full = c.enemies[0].stats.max_health;
                c.fighter.weapon.attack = Attack::Magic;
                c.fighter.weapon.shot_range = 20.0;
                c.fighter.weapon.shot_speed = 20.0;
                c.fighter.weapon.damage = full;
                c.fighter.gear.ambush = 1.0;
                c.fighter.venom = 5.0;
                let (grid, _) = arena();
                let mut events = Vec::new();
                for k in 0..600 {
                    let mut player = from;
                    let controls = Controls::tap(c.fighter.swing == Swing::Ready);
                    c.tick(&grid, &mut player, Vec2::NEG_X, controls, DT, &mut events);
                    if k % 60 == 0 {
                        c.enemies[0].cowed(&mut events);
                    }
                    let boss = &c.enemies[0];
                    assert!(boss.warded && boss.is_beyond_harm(), "{kind:?}");
                    assert_eq!((boss.mind, boss.health), (Mind::Idle, full), "{kind:?}");
                    assert_eq!((boss.pos, boss.poise), (HOME, boss.stats.poise));
                }
                let did_nothing = count(&events, |e| matches!(e, Event::Unharmed { .. }));
                assert!(did_nothing >= 3, "{kind:?}: {did_nothing} bolts reached it");
                let told = |e: &Event| {
                    matches!(
                        e,
                        Event::Struck { .. }
                            | Event::EnemyNoticed { .. }
                            | Event::EnemyWithdrew { .. }
                            | Event::EnemyRestored { .. }
                            | Event::EnemyStaggered { .. }
                            | Event::Poisoned { .. }
                            | Event::Proc { .. }
                    )
                };
                assert_eq!(count(&events, told), 0, "{kind:?}: {events:?}");
                // The same bolt from inside the room is the end of it.
                let mut events = Vec::new();
                for _ in 0..120 {
                    let mut player = INSIDE;
                    let controls = Controls::tap(c.fighter.swing == Swing::Ready);
                    c.tick(&grid, &mut player, Vec2::NEG_X, controls, DT, &mut events);
                }
                assert!(!c.boss_alive(), "{kind:?}");
            }
        }
    }

    #[test]
    fn one_left_hurt_and_at_a_loss_mends_when_the_player_goes() {
        for kind in bosses() {
            // Lost in the smoke it stands idle where it is, hurt; the
            // player slips out, and it goes home and is whole.
            let mut c = held(kind, Vec2::new(7.5, 2.5));
            let full = c.enemies[0].stats.max_health;
            c.enemies[0].health = full * 0.7;
            c.enemies[0].lose(4.0);
            let events = play(&mut c, LAIR_GRACE + 2.0, |_| OUTSIDE);
            let boss = &c.enemies[0];
            assert_eq!((boss.mind, boss.health), (Mind::Idle, full), "{kind:?}");
            assert_eq!(boss.pos, HOME);
            assert_eq!(count(&events, withdrew), 1);
            assert_eq!(count(&events, restored), 1);
        }
    }

    #[test]
    fn it_does_not_call_up_again_those_it_has_called() {
        for kind in bosses() {
            let Some(summons) = kind.summons() else {
                continue;
            };
            let mut c = held(kind, HOME);
            let full = c.enemies[0].stats.max_health;
            c.enemies[0].mind = Mind::Chasing;
            c.enemies[0].health = full * (summons.at[0] - 0.01);
            play(&mut c, 4.0, |_| INSIDE);
            let called = c.enemies[0].called;
            let up = c.enemies.len();
            assert!(called >= 1 && up > 1, "{kind:?}");
            play(&mut c, 10.0, |_| OUTSIDE);
            assert_eq!(c.enemies[0].health, full);
            assert_eq!(c.enemies[0].called, called);
            // Those it called are held to no room, though an imp has no
            // need to leave it.
            let (_, lair) = arena();
            assert!(
                summons.kind.lob().is_some() || c.enemies[1..].iter().any(|e| !lair.holds(e.pos)),
                "{kind:?}"
            );
            // Whole again, it has nobody to call until it is hurt that far
            // once more.
            let events = play(&mut c, 3.0, |_| INSIDE);
            assert!(
                !events.iter().any(|e| matches!(
                    e,
                    Event::EnemyFeat {
                        feat: Feat::Summons,
                        ..
                    }
                )),
                "{kind:?}"
            );
        }
    }

    #[test]
    fn one_with_no_way_home_is_put_there() {
        for kind in bosses() {
            // In the cell nothing leads to, the player in its room.
            let (grid, lair) = arena();
            let mut c = held(kind, Vec2::new(13.5, 2.5));
            c.enemies[0].health *= 0.5;
            let mut events = Vec::new();
            let ticks = ((LAIR_RETURN_LIMIT + 2.0) / DT) as u32;
            for k in 0..ticks {
                let mut player = INSIDE;
                c.tick(
                    &grid,
                    &mut player,
                    Vec2::X,
                    Controls::default(),
                    DT,
                    &mut events,
                );
                let boss = &c.enemies[0];
                if (k as f32) * DT < LAIR_RETURN_LIMIT - 0.1 {
                    assert!(boss.is_returning() && !lair.holds(boss.pos), "{kind:?}");
                }
                assert!(!collision::overlaps_wall(
                    &grid,
                    boss.pos,
                    boss.stats.radius
                ));
            }
            assert!(lair.holds(c.enemies[0].pos), "{kind:?}");
            assert_eq!(c.enemies[0].health, c.enemies[0].stats.max_health);
            assert_eq!(count(&events, withdrew), 1);
            assert_eq!(count(&events, restored), 1);
        }
    }

    #[test]
    fn it_goes_round_what_stands_between_it_and_home() {
        for kind in bosses() {
            // A chest square in its way.
            let mut c = held(kind, Vec2::new(8.5, 4.5));
            c.chests.push(Chest::new((7, 4), 1));
            c.enemies[0].mind = Mind::Chasing;
            c.enemies[0].health *= 0.9;
            let events = play(&mut c, 3.0, |_| OUTSIDE);
            assert_eq!(c.enemies[0].pos, HOME, "{kind:?}");
            assert_eq!(count(&events, restored), 1);
            assert!(c.enemies[0].pos.distance(c.chests[0].pos) > CHEST_RADIUS);
        }
    }

    #[test]
    fn only_a_boss_with_a_lair_is_held() {
        let (grid, lair) = arena();
        // A boss on a floor that gives it no lair, and one of any other
        // kind on a floor that has one, follow the player out as ever. (One
        // that lobs comes no nearer than it need, lair or none: it is not
        // held, it only has no call to follow.)
        let mut loose: Vec<(EnemyKind, bool)> = bosses().map(|kind| (kind, false)).collect();
        loose.extend(
            EnemyKind::ALL
                .into_iter()
                .filter(|kind| !kind.is_boss() && kind.lob().is_none())
                .map(|kind| (kind, true)),
        );
        for (kind, with_lair) in loose {
            let mut c = held(kind, Vec2::new(8.5, 4.5));
            if !with_lair {
                c.lair = None;
            }
            c.enemies[0].mind = Mind::Chasing;
            let mut events = Vec::new();
            let mut out = false;
            for _ in 0..600 {
                let mut player = OUTSIDE + Vec2::X * 2.0;
                c.tick(
                    &grid,
                    &mut player,
                    Vec2::NEG_X,
                    Controls::default(),
                    DT,
                    &mut events,
                );
                out |= c.enemies.first().is_some_and(|e| !lair.holds(e.pos));
            }
            assert!(out, "{kind:?} was held");
            assert_eq!(count(&events, withdrew), 0, "{kind:?}");
        }
    }
}

/// What [`lair`] says of a boss and its room, on the floors the generator
/// makes and with the furniture the game puts on them.
#[cfg(test)]
mod lair_on_real_floors {
    use super::*;
    use crate::{enchants::Gear, player::RUN_SPEED};

    const DT: f32 = 1.0 / 60.0;
    /// Every boss floor of the first four layers: all three bosses.
    const DEPTHS: [u32; 4] = [5, 10, 15, 20];
    /// Seconds after the player is out by which the boss is home and whole
    /// whatever was in its way: it waits out [`LAIR_GRACE`], walks for no
    /// more than [`LAIR_RETURN_LIMIT`], then mends its whole health at
    /// [`LAIR_MEND`] of it a second, and a few ticks go in the turning.
    const HOME_AND_WHOLE: f32 = LAIR_GRACE + LAIR_RETURN_LIMIT + 1.0 / LAIR_MEND + 0.1;

    /// A way into the boss's room.
    #[derive(Clone)]
    struct Doorway {
        /// The middle of the doorway itself, which is not the room's.
        sill: Vec2,
        /// The way into the room from there.
        inward: Vec2,
        /// The middles of the tiles beyond it, going away from the room.
        beyond: Vec<Vec2>,
    }

    impl Doorway {
        /// `tiles` into the room from the doorway.
        fn inside(&self, tiles: f32) -> Vec2 {
            self.sill + self.inward * tiles
        }

        /// The furthest out the script goes by this doorway.
        fn away(&self) -> Vec2 {
            *self.beyond.last().unwrap_or(&self.sill)
        }
    }

    /// A boss floor as the game lays it out, a player who cannot die, and
    /// what the boss has done so far. Every tick is held to the rules.
    struct Stage {
        what: String,
        floor: Floor,
        c: Combat,
        lair: Lair,
        doorways: Vec<Doorway>,
        /// Where the script has the player.
        player: Vec2,
        ticks: u32,
        /// Where the last tick left them, shoved or carried from there.
        stood: Vec2,
        /// Ticks in a row the player has been out of the room.
        out: u32,
        /// Ticks since the player was in the room or the boss was struck.
        quiet: u32,
        /// The ticks the boss let go in, and those it was whole again in.
        withdrew: Vec<u32>,
        restored: Vec<u32>,
    }

    fn doorways_of(floor: &Floor, room: dungeon::Room) -> Vec<Doorway> {
        let (x0, y0) = (room.x as i32, room.y as i32);
        let (x1, y1) = (x0 + room.w as i32, y0 + room.h as i32);
        let sides = (y0..y1)
            .flat_map(|y| [((x0 - 1, y), (1, 0)), ((x1, y), (-1, 0))])
            .chain((x0..x1).flat_map(|x| [((x, y0 - 1), (0, 1)), ((x, y1), (0, -1))]));
        sides
            .filter(|&((x, y), _)| !floor.blocks(x, y))
            .map(|(tile, inward)| {
                // Down the passage, a step at a time, never doubling back.
                let mut trail = vec![(tile.0 + inward.0, tile.1 + inward.1), tile];
                while trail.len() < 6 {
                    let at = trail[trail.len() - 1];
                    let next = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                        .map(|(dx, dy)| (at.0 + dx, at.1 + dy))
                        .into_iter()
                        .find(|&(x, y)| {
                            !floor.blocks(x, y)
                                && !trail.contains(&(x, y))
                                && !room.contains(x as u32, y as u32)
                        });
                    let Some(next) = next else { break };
                    trail.push(next);
                }
                Doorway {
                    sill: tile_centre(tile),
                    inward: Vec2::new(inward.0 as f32, inward.1 as f32),
                    beyond: trail[2..].iter().map(|&t| tile_centre(t)).collect(),
                }
            })
            .collect()
    }

    /// The floor and the fight on it as [`crate::world::World`] makes them,
    /// props and all.
    fn furnished(seed: u64, depth: u32) -> (Floor, Combat) {
        let params = dungeon::GenParams {
            depth,
            ..Default::default()
        };
        let floor = dungeon::generate(seed, &params);
        let mut c = Combat::new();
        c.populate(&floor, seed);
        let torches = crate::torches::place(&floor, seed);
        c.props = crate::decor::place(&floor, &torches, seed).props;
        c.fighter.max_health = 1.0e9;
        c.fighter.health = 1.0e9;
        (floor, c)
    }

    fn count(events: &[Event], f: impl Fn(&Event) -> bool) -> usize {
        events.iter().filter(|e| f(e)).count()
    }

    /// Whether `e` is something `kind` itself does or has done to it.
    fn of_the_boss(e: &Event, kind: EnemyKind) -> bool {
        match *e {
            Event::EnemyNoticed { kind: k, .. }
            | Event::EnemyWindup { kind: k, .. }
            | Event::EnemyCommitted { kind: k, .. }
            | Event::EnemyBlow { kind: k, .. }
            | Event::EnemyBraced { kind: k, .. }
            | Event::EnemyCharged { kind: k, .. }
            | Event::EnemyCrashed { kind: k, .. }
            | Event::EnemyStaggered { kind: k, .. }
            | Event::EnemyFeat { kind: k, .. }
            | Event::EnemyFeatDone { kind: k, .. }
            | Event::EnemyShot { kind: k, .. }
            | Event::Struck { kind: k, .. }
            | Event::Poisoned { kind: k, .. }
            | Event::PoisonBit { kind: k, .. }
            | Event::EnemyDied { kind: k, .. } => k == kind,
            _ => false,
        }
    }

    impl Stage {
        /// The floor of `seed` at `depth`, with everyone on it or with the
        /// boss alone.
        fn new(seed: u64, depth: u32, alone: bool) -> Stage {
            let (floor, mut c) = furnished(seed, depth);
            let what = format!("seed {seed} depth {depth}");
            let room = floor.rooms[floor.boss_room.expect("a boss floor")];
            let lair = c.lair.expect("a boss floor has a lair");
            if alone {
                c.enemies.retain(|e| e.kind.is_boss());
            }
            let doorways = doorways_of(&floor, room);
            assert!(!doorways.is_empty(), "{what}: no way in");
            Stage {
                player: doorways[0].away(),
                stood: doorways[0].away(),
                what,
                floor,
                c,
                lair,
                doorways,
                ticks: 0,
                out: 0,
                quiet: 0,
                withdrew: Vec::new(),
                restored: Vec::new(),
            }
        }

        fn boss(&self) -> &Enemy {
            self.c.enemies.iter().find(|e| e.kind.is_boss()).unwrap()
        }

        fn boss_mut(&mut self) -> &mut Enemy {
            let boss = self.c.enemies.iter_mut().find(|e| e.kind.is_boss());
            boss.unwrap()
        }

        fn settled(&self) -> bool {
            let boss = self.boss();
            boss.mind == Mind::Idle
                && boss.health == boss.stats.max_health
                && tile_of(boss.pos) == tile_of(self.lair.home)
        }

        /// One tick, the player where the script has them and looking at
        /// the boss, and everything that must hold after it.
        fn tick(&mut self, controls: Controls) -> Vec<Event> {
            let before = self.boss().clone();
            let forward = (before.pos - self.player)
                .try_normalize()
                .unwrap_or(Vec2::NEG_Y);
            let mut events = Vec::new();
            let mut player = self.player;
            self.c
                .tick(&self.floor, &mut player, forward, controls, DT, &mut events);
            self.ticks += 1;
            for e in &events {
                match e {
                    Event::EnemyWithdrew { .. } => self.withdrew.push(self.ticks),
                    Event::EnemyRestored { .. } => self.restored.push(self.ticks),
                    _ => {}
                }
            }
            // The fight may have shoved them, or a dodge or a blink carried
            // them: what counts is where the boss found them.
            let outside = !self.lair.holds(player);
            self.stood = player;
            self.out = if outside { self.out + 1 } else { 0 };
            let struck =
                |e: &Event| matches!(*e, Event::Struck { kind, .. } if kind == before.kind);
            let left_alone = outside && !events.iter().any(struck);
            self.quiet = if left_alone { self.quiet + 1 } else { 0 };

            let what = format!("{} tick {}", self.what, self.ticks);
            let (boss, lair) = (self.boss().clone(), self.lair);
            let radius = boss.stats.radius;
            assert!(lair.holds(boss.pos), "{what}: out at {}", boss.pos);
            assert!(
                !collision::overlaps_wall(&self.floor, boss.pos, radius),
                "{what}: in a wall at {}, {:?}",
                boss.pos,
                boss.mind
            );
            let pen = Pen {
                grid: &self.floor,
                lair: Some(lair),
            };
            let in_mouth = collision::overlaps_wall(&pen, boss.pos, radius);
            assert!(
                boss.is_returning() || !in_mouth,
                "{what}: a shoulder in the doorway at {}",
                boss.pos
            );
            assert!(boss.is_alive(), "{what}: slain");
            if before.is_returning() {
                assert!(
                    boss.health >= before.health,
                    "{what}: harmed on its way home, {} to {}",
                    before.health,
                    boss.health
                );
                assert_eq!(boss.poise, boss.poise.max(before.poise), "{what}");
                assert_eq!(boss.ails, crate::poison::Ails::default(), "{what}");
            }
            // (A blink out of the room is found out at the next tick.)
            if self.out >= 2 {
                assert!(boss.is_beyond_harm(), "{what}: open to harm");
            }
            // Out of the room for longer than its grace, they are let go.
            if self.out as f32 * DT > LAIR_GRACE + 3.0 * DT {
                assert_eq!(boss.quarrel, None, "{what}");
                assert!(!boss.is_after_the_player(), "{what}: {:?}", boss.mind);
                if boss.mind == Mind::Idle {
                    assert_eq!(boss.health, boss.stats.max_health, "{what}");
                }
            }
            if self.quiet as f32 * DT > HOME_AND_WHOLE {
                assert!(
                    self.settled(),
                    "{what}: {} s on it is {:?} at {} with {} of {}",
                    self.quiet as f32 * DT,
                    boss.mind,
                    boss.pos,
                    boss.health,
                    boss.stats.max_health
                );
            }
            // It lets go once for every time it is whole again, in turn.
            let (w, r) = (self.withdrew.len(), self.restored.len());
            assert_eq!(w, r + usize::from(boss.is_returning()), "{what}");
            events
        }

        /// `seconds` of standing at `at`.
        fn stand(&mut self, at: Vec2, seconds: f32) -> Vec<Event> {
            self.player = at;
            (0..(seconds / DT).round() as u32)
                .flat_map(|_| self.tick(Controls::default()))
                .collect()
        }

        /// Runs the player straight to `to`.
        fn run_to(&mut self, to: Vec2) {
            while self.player.distance(to) > 1e-3 {
                let step = (to - self.player).clamp_length_max(RUN_SPEED * DT);
                self.player += step;
                self.tick(Controls::default());
            }
        }

        /// From wherever the last doorway left them to the far end of this
        /// one's passage, which is out of the room all the way.
        fn go_round_to(&mut self, door: &Doorway) {
            self.player = door.away();
        }

        fn in_by(&mut self, door: &Doorway, tiles: f32) {
            for &p in door.beyond.iter().rev() {
                self.run_to(p);
            }
            self.run_to(door.inside(tiles));
        }

        fn out_by(&mut self, door: &Doorway) {
            self.run_to(door.sill);
            for &p in &door.beyond {
                self.run_to(p);
            }
        }

        /// Waits outside until the boss is as it was: how long it took from
        /// when the player left, in seconds.
        fn wait_until_settled(&mut self) -> f32 {
            while !self.settled() {
                // The tick's own checks put an end to this.
                self.tick(Controls::default());
            }
            self.out as f32 * DT
        }

        /// The most times it has let go in any one second.
        fn most_a_second(&self) -> usize {
            self.withdrew
                .iter()
                .map(|&t| {
                    let within = |&&u: &&u32| u >= t && u < t + 60;
                    self.withdrew.iter().filter(within).count()
                })
                .max()
                .unwrap_or(0)
        }
    }

    #[test]
    fn by_every_doorway_the_boss_comes_as_far_as_its_room_and_goes_home_whole() {
        let mut met = std::collections::HashSet::new();
        let (mut ways, mut closed) = (0, 0);
        // Seconds from the player's leaving to the boss home and whole.
        let mut longest = 0.0f32;
        for depth in DEPTHS {
            for seed in 0..12 {
                let mut s = Stage::new(seed, depth, seed % 2 == 0);
                met.insert(s.boss().kind);
                let kind = s.boss().kind;
                for door in s.doorways.clone() {
                    ways += 1;
                    s.go_round_to(&door);
                    s.wait_until_settled();
                    // In, until it is upon them, and out the way they came.
                    s.in_by(&door, 2.5);
                    for _ in 0..600 {
                        if s.boss().pos.distance(s.player) < 1.6 {
                            closed += 1;
                            break;
                        }
                        s.tick(Controls::default());
                    }
                    s.boss_mut().health *= 0.05;
                    s.out_by(&door);
                    longest = longest.max(s.wait_until_settled());
                    // Just outside it: in the doorway and the tile beyond.
                    for at in [door.sill, door.beyond.first().copied().unwrap_or(door.sill)] {
                        let events = s.stand(at, 2.0);
                        // (With everyone on the floor there may be a shove
                        // over the line, and then it has seen them.)
                        if s.c.enemies.len() == 1 {
                            assert!(s.settled(), "{}", s.what);
                            assert_eq!(count(&events, |e| of_the_boss(e, kind)), 0);
                        } else {
                            s.wait_until_settled();
                        }
                    }
                    // On the tile inside it, for long enough to be reached.
                    s.stand(door.inside(1.0), 6.0);
                    s.boss_mut().health *= 0.5;
                    s.go_round_to(&door);
                    longest = longest.max(s.wait_until_settled());
                }
                // (A crowd in the doorway shoves the player over the line and
                // back for as long as they stand their ground in it.)
                assert!(
                    s.most_a_second() <= 1 || s.c.enemies.len() > 1,
                    "{}",
                    s.what
                );
            }
        }
        assert_eq!(met.len(), 4, "{met:?}");
        assert!(closed * 10 >= ways * 9, "{closed} of {ways}");
        // Nothing is much in its way in any of them, so it is far quicker
        // than it has to be.
        assert!((3.5..6.5).contains(&longest), "{longest} s");
    }

    /// Every way the player has of doing harm: the weapon, and the skills
    /// that go with it.
    fn arms() -> [(WeaponKind, [Option<Skill>; SLOTS]); 4] {
        [
            (
                WeaponKind::Greataxe,
                [Some(Skill::Whirl), Some(Skill::WarCry)],
            ),
            (
                WeaponKind::Bow,
                [Some(Skill::Volley), Some(Skill::PiercingShot)],
            ),
            (WeaponKind::Staff, [Some(Skill::Nova), Some(Skill::Blink)]),
            (WeaponKind::Dagger, [None, None]),
        ]
    }

    fn arm(c: &mut Combat, kind: WeaponKind, skills: [Option<Skill>; SLOTS]) {
        c.fighter.weapon = Weapon::of(kind, 40.0);
        c.fighter.learn(skills);
        c.fighter.venom = 10.0;
        c.fighter.gear = Gear {
            leech: 0.1,
            runed: 5.0,
            sunder: 0.5,
            flurry: 0.05,
            ambush: 0.5,
            thorns: 0.5,
            ..Gear::NONE
        };
    }

    /// Attack and whichever skill's turn it is, as fast as they will go.
    fn all_out(s: &mut Stage) -> Controls {
        let f = &mut s.c.fighter;
        f.mana = f.max_mana;
        f.stamina = f.max_stamina;
        f.cooldowns = [0.0; SLOTS];
        Controls {
            attack_pressed: s.ticks.is_multiple_of(2),
            skill: s
                .ticks
                .is_multiple_of(23)
                .then_some((s.ticks / 23) as usize % SLOTS),
            ..Controls::default()
        }
    }

    #[test]
    fn nothing_the_player_can_do_harms_it_on_its_way_home() {
        for depth in DEPTHS {
            for seed in 0..4 {
                for (weapon, skills) in arms() {
                    let mut s = Stage::new(seed, depth, true);
                    s.what = format!("{} {weapon:?}", s.what);
                    let kind = s.boss().kind;
                    arm(&mut s.c, weapon, skills);
                    let door = s.doorways[0].clone();
                    s.go_round_to(&door);
                    s.in_by(&door, 1.0);
                    s.stand(door.inside(1.0), 4.0);
                    s.boss_mut().health *= 0.1;
                    s.stand(door.sill, LAIR_GRACE + 2.0 * DT);
                    assert!(s.boss().is_returning(), "{}", s.what);
                    // Back in, and at its heels all the way there.
                    let mut thrown = 0;
                    while s.boss().is_returning() {
                        let boss = s.boss().clone();
                        let gap = boss.stats.radius + player::RADIUS + 0.1;
                        s.player = [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y]
                            .map(|d| boss.pos + d * gap)
                            .into_iter()
                            .find(|&p| s.lair.holds(p))
                            .unwrap();
                        let controls = all_out(&mut s);
                        let events = s.tick(controls);
                        thrown += count(&events, |e| {
                            matches!(e, Event::SwingHit { .. } | Event::ShotHit { .. })
                        });
                        let told = events
                            .iter()
                            .find(|e| of_the_boss(e, kind) && s.boss().is_returning());
                        assert_eq!(told, None, "{}", s.what);
                    }
                    assert!(thrown > 0, "{}: nothing reached it", s.what);
                    assert!(s.settled());
                }
            }
        }
    }

    #[test]
    fn sniped_from_outside_it_never_stirs_from_home_and_is_whole_again() {
        let (mut stands, mut hits, mut most) = (0, 0, 0);
        for depth in DEPTHS {
            for seed in 0..12 {
                for (weapon, skills) in &arms()[1..3] {
                    let mut s = Stage::new(seed, depth, true);
                    s.what = format!("{} {weapon:?}", s.what);
                    arm(&mut s.c, *weapon, *skills);
                    let home = s.lair.home;
                    let reach = s.c.fighter.weapon.shot_range;
                    let stand = s.doorways.clone().into_iter().find_map(|d| {
                        [d.sill].into_iter().chain(d.beyond).find(|&p| {
                            p.distance(home) < reach
                                && clear_walk(&s.floor, p, home, SHOT_RADIUS)
                                && !solid_in_the_way(
                                    &s.c.solids().collect::<Vec<_>>(),
                                    p,
                                    home,
                                    SHOT_RADIUS,
                                )
                        })
                    });
                    let Some(stand) = stand else { continue };
                    stands += 1;
                    s.player = stand;
                    let mut struck = 0;
                    for _ in 0..(12.0 / DT) as u32 {
                        let mut controls = all_out(&mut s);
                        // Not the blink, which would take them in.
                        controls.skill = controls.skill.filter(|&k| k == 0);
                        let events = s.tick(controls);
                        struck += count(&events, |e| matches!(e, Event::Unharmed { .. }));
                        assert_eq!(
                            s.boss().pos,
                            home,
                            "{} {} {:?} {:?}",
                            s.what,
                            s.ticks,
                            s.boss().mind,
                            s.c.solids().find(|(c, r)| c.distance(home) < r + 0.5)
                        );
                    }
                    let events = s.stand(stand, 1.0 / LAIR_MEND + 3.0);
                    struck += count(&events, |e| matches!(e, Event::Unharmed { .. }));
                    assert!(s.settled(), "{}", s.what);
                    // Every one of them did nothing, and it never stirred.
                    assert!(s.withdrew.is_empty(), "{}", s.what);
                    hits += struck;
                    most = most.max(s.most_a_second());
                }
            }
        }
        assert!(stands >= 10 && hits > stands * 5, "{hits} from {stands}");
        assert!(most <= 6, "{most} a second");
    }

    #[test]
    fn the_abbot_leaves_a_player_outside_be_and_only_its_dead_come_after_them() {
        for seed in 0..10 {
            let mut s = Stage::new(seed, 10, true);
            let kind = s.boss().kind;
            assert_eq!(kind, EnemyKind::BoneAbbot);
            let door = s.doorways[0].clone();
            s.go_round_to(&door);
            s.in_by(&door, 3.0);
            s.boss_mut().health *= 0.6;
            for _ in 0..1200 {
                if s.c.enemies.len() > 1 {
                    break;
                }
                s.tick(Controls::default());
            }
            assert!(s.c.enemies.len() > 1, "{}: it called nobody", s.what);
            // Out in the middle of a cast, its bolts in the air behind them.
            for _ in 0..1200 {
                s.tick(Controls::default());
                if s.c.shots.iter().any(|shot| shot.side == Side::Enemy) {
                    break;
                }
            }
            s.player = door.sill;
            s.tick(Controls::default());
            let called = s.boss().called;
            let mut bolts = s.c.shots.len();
            for &p in &door.beyond {
                while s.player.distance(p) > 1e-3 {
                    s.player += (p - s.player).clamp_length_max(RUN_SPEED * DT);
                    let events = s.tick(Controls::default());
                    assert_eq!(count(&events, |e| of_the_boss(e, kind)), 0, "{}", s.what);
                    assert!(s.c.shots.len() <= bolts, "{}: another bolt", s.what);
                    bolts = s.c.shots.len();
                }
            }
            let mut bitten = 0;
            for _ in 0..900 {
                let events = s.tick(Controls::default());
                assert_eq!(count(&events, |e| of_the_boss(e, kind)), 0, "{}", s.what);
                bitten += count(&events, |e| matches!(e, Event::PlayerHit { .. }));
            }
            assert!(s.c.shots.is_empty(), "{}", s.what);
            assert_eq!(s.withdrew.len(), 1, "{}", s.what);
            assert!(s.settled() && s.boss().called == called, "{}", s.what);
            // Those it called have come out after the player.
            let dead: Vec<_> = s.c.enemies.iter().filter(|e| !e.kind.is_boss()).collect();
            assert!(!dead.is_empty());
            for e in &dead {
                assert!(e.is_after_the_player(), "{}: {:?}", s.what, e.mind);
                assert!(!s.lair.holds(e.pos), "{}: at {}", s.what, e.pos);
            }
            assert!(bitten > 0, "{}", s.what);
        }
    }

    #[test]
    fn allies_left_in_the_room_with_it_change_nothing() {
        let (mut blows, mut most, mut floors) = (0, 0, 0);
        for depth in DEPTHS {
            for seed in 0..6 {
                let mut s = Stage::new(seed, depth, true);
                s.c.fighter.captain = Some(depth);
                s.c.fighter.raises = Some(allies::Raising {
                    chance: 1.0,
                    most: 3,
                    life: 30.0,
                    elite: 0.0,
                });
                let door = s.doorways[0].clone();
                s.go_round_to(&door);
                s.in_by(&door, 2.0);
                s.stand(door.inside(2.0), 1.0);
                for k in 0..3 {
                    let turn = Vec2::from_angle(k as f32 * 2.0) * 1.2;
                    s.c.fighter.slain.push(allies::Slain {
                        kind: EnemyKind::Skeleton,
                        depth,
                        weapon: None,
                        pos: s.lair.home + turn,
                        yaw: 0.0,
                        seed: k,
                        certain: false,
                    });
                }
                s.stand(door.inside(2.0), 4.0);
                // Where the boss has already cut them down to fewer than
                // three, there is no crowd left in its room to try it with.
                if s.c.crew.allies.len() < 3 {
                    continue;
                }
                floors += 1;
                let kind = s.boss().kind;
                for at in [door.sill, door.away()] {
                    // It sees through what it had begun, in its grace.
                    s.stand(at, LAIR_GRACE + 1.0);
                    let events = s.stand(at, 12.0);
                    let hit = |e: &Event| matches!(*e, Event::Struck { kind: k, .. } if k == kind);
                    blows += count(&events, hit);
                    assert_eq!(
                        count(&events, |e| {
                            matches!(*e, Event::EnemyBlow { kind: k, .. } if k == kind)
                        }),
                        0,
                        "{}",
                        s.what
                    );
                }
                most = most.max(s.most_a_second());
                s.c.crew.dismiss();
                s.c.fighter.captain = None;
                s.wait_until_settled();
            }
        }
        assert!(
            floors >= 18,
            "only {floors} floors left three allies standing"
        );
        assert_eq!(
            blows, 0,
            "an ally struck it with the player out of its room"
        );
        assert!(most <= 1, "{most} a second");
    }

    #[test]
    fn a_lair_is_nothing_to_anyone_but_the_boss() {
        for depth in DEPTHS {
            for seed in 0..6 {
                let (floor, mut held) = furnished(seed, depth);
                let lair = held.lair.unwrap();
                held.enemies.retain(|e| !e.kind.is_boss());
                let mut free = held.clone();
                free.lair = None;
                let mut rng = Rng::for_floor(seed, depth, 0x1A12);
                let door = doorways_of(&floor, floor.rooms[floor.boss_room.unwrap()])[0].clone();
                let spots = [door.away(), door.sill, door.inside(1.0), lair.home];
                let mut player = spots[0];
                for tick in 0..2400 {
                    if tick % 200 == 0 {
                        player = *rng.pick(&spots);
                    }
                    let controls = Controls::tap(rng.chance(0.3));
                    let mut told = [Vec::new(), Vec::new()];
                    let mut at = [player; 2];
                    for (i, c) in [&mut held, &mut free].into_iter().enumerate() {
                        c.tick(&floor, &mut at[i], Vec2::X, controls, DT, &mut told[i]);
                    }
                    let what = format!("seed {seed} depth {depth} tick {tick}");
                    assert_eq!(held.enemies, free.enemies, "{what}");
                    assert_eq!(told[0], told[1], "{what}");
                    assert_eq!(at[0], at[1], "{what}");
                }
            }
        }
    }

    #[test]
    fn a_floor_put_away_while_it_goes_home_is_come_back_to_as_it_was() {
        for depth in DEPTHS {
            let mut s = Stage::new(3, depth, true);
            let door = s.doorways[0].clone();
            s.go_round_to(&door);
            s.in_by(&door, 2.0);
            s.stand(door.inside(2.0), 5.0);
            s.boss_mut().health *= 0.5;
            s.stand(door.sill, LAIR_GRACE + 0.1);
            assert!(s.boss().is_returning());
            let mut stayed = s.c.clone();
            let away = s.c.take_floor();
            assert_eq!((s.c.lair, &s.c.enemies), (None, &Vec::new()));
            // A moment somewhere else.
            let town = crate::grid::AsciiGrid::new(&["#####", "#...#", "#...#", "#####"]);
            let mut at = Vec2::new(2.5, 1.5);
            s.c.tick(
                &town,
                &mut at,
                Vec2::X,
                Controls::default(),
                DT,
                &mut Vec::new(),
            );
            s.c.put_floor(away);
            stayed.fighter = s.c.fighter.clone();
            assert_eq!(s.c, stayed);
            s.wait_until_settled();
        }
    }

    #[test]
    fn whatever_the_player_does_in_and_about_its_room_the_rules_hold() {
        let (mut most, mut pairs) = (0, 0);
        for depth in DEPTHS {
            for seed in 0..12u64 {
                let mut s = Stage::new(seed + 40, depth, seed % 3 != 0);
                let (weapon, skills) = arms()[seed as usize % 4];
                arm(&mut s.c, weapon, skills);
                if seed % 4 == 1 {
                    s.c.fighter.captain = Some(depth);
                }
                let mut rng = Rng::for_floor(seed, depth, 0xF022);
                let mut way = Vec2::X;
                let mut to = s.doorways[0].sill;
                for tick in 0..(90.0 / DT) as u32 {
                    if tick % 40 == 0 {
                        // In, out, or dithering on the line itself.
                        let i = rng.int(0, s.doorways.len() as u32 - 1) as usize;
                        let near = s.player.distance(s.doorways[i].sill) < 5.0;
                        let door = s.doorways[i].clone();
                        if near {
                            let in_or_out = [0.0, 0.45, 0.55, 1.0, 3.0, 5.0];
                            to = door.inside(*rng.pick(&in_or_out));
                        } else if rng.chance(0.1) {
                            s.player = door.sill;
                        }
                    }
                    let boss = s.boss_mut();
                    if boss.health < 0.3 * boss.stats.max_health && !boss.is_returning() {
                        boss.health = 0.7 * boss.stats.max_health;
                    }
                    if let Some(d) = (to - s.player).try_normalize() {
                        way = d;
                    }
                    s.player = collision::move_circle(
                        &s.floor,
                        s.player,
                        way * RUN_SPEED * DT,
                        player::RADIUS,
                    );
                    let controls = Controls {
                        dodge: rng.chance(0.01),
                        guard: rng.chance(0.1),
                        move_dir: way,
                        ..all_out(&mut s)
                    };
                    s.tick(controls);
                    s.player = s.stood;
                }
                most = most.max(s.most_a_second());
                pairs += s.withdrew.len();
            }
        }
        assert!(pairs > 200, "{pairs}");
        assert!(most <= 4, "let go {most} times in a second");
    }

    #[test]

    fn dithering_in_the_doorway_is_not_a_new_fight_at_every_step() {
        for depth in DEPTHS {
            for seed in 0..12 {
                let mut s = Stage::new(seed, depth, true);
                for door in s.doorways.clone() {
                    s.go_round_to(&door);
                    s.wait_until_settled();
                    // A step over the line and a step back, a tenth of a
                    // tile, some four times a second.
                    for tick in 0..300 {
                        let within = tick / 8 % 2 == 0;
                        s.player = door.inside(if within { 0.55 } else { 0.45 });
                        s.tick(Controls::default());
                    }
                }
                assert!(
                    s.most_a_second() <= 1,
                    "{}: let go {} times in a second",
                    s.what,
                    s.most_a_second()
                );
            }
        }
    }

    #[test]
    fn an_ally_outside_does_not_draw_it_out() {
        let mut drawn = 0;
        for depth in DEPTHS {
            for seed in 0..12 {
                let mut s = Stage::new(seed, depth, true);
                s.c.props.clear();
                s.c.chests.clear();
                // A doorway with a tile of passage straight behind it.
                let door = s.doorways.clone().into_iter().find(|door| {
                    let behind = door.inside(-1.0);
                    door.beyond
                        .first()
                        .is_some_and(|b| b.distance(behind) < 0.1)
                });
                let Some(door) = door else { continue };
                s.c.fighter.captain = Some(depth);
                s.player = door.inside(5.0);
                s.boss_mut().pos = door.inside(1.2);
                for _ in 0..180 {
                    // The deckhand stands where it is put, out of reach and
                    // nearer than the player: it has no eyes for it, and
                    // comes for the player in its room.
                    if let Some(mate) = s.c.crew.allies.first_mut() {
                        mate.body.pos = door.inside(-1.0);
                        mate.body.health = mate.body.stats.max_health;
                        assert_eq!(s.boss().quarrel, None, "{}", s.what);
                        drawn += 1;
                    }
                    s.tick(Controls::default());
                }
                assert!(s.boss().is_after_the_player(), "{}", s.what);
            }
        }
        assert!(drawn > 300, "there was hardly ever one to go for: {drawn}");
    }

    #[test]

    fn a_crowd_going_by_it_is_no_fight_to_let_go_of() {
        for depth in DEPTHS {
            for seed in 0..12 {
                let mut s = Stage::new(seed, depth, true);
                // Six of them about it, after a player it has never seen.
                for k in 0..6 {
                    let by = Vec2::from_angle(k as f32);
                    s.c.enemies.push(Enemy {
                        mind: Mind::Chasing,
                        ..Enemy::new(EnemyKind::Skeleton, false, depth, s.lair.home + by)
                    });
                }
                s.stand(s.doorways[0].sill, 8.0);
                assert!(
                    s.most_a_second() <= 1,
                    "{}: let go {} times in a second",
                    s.what,
                    s.most_a_second()
                );
            }
        }
    }

    #[test]
    fn off_its_spot_and_unhurt_with_the_player_outside_it_walks_back_and_says_nothing() {
        for depth in DEPTHS {
            for seed in 0..6 {
                let mut s = Stage::new(seed, depth, true);
                let door = s.doorways[0].clone();
                s.go_round_to(&door);
                s.boss_mut().pos = door.inside(1.0);
                let mut events = s.tick(Controls::default());
                assert_eq!(s.boss().mind, Mind::Idle, "{}", s.what);
                while !s.settled() || s.boss().pos != s.lair.home {
                    events.extend(s.tick(Controls::default()));
                    assert_eq!(s.boss().mind, Mind::Idle, "{}", s.what);
                }
                assert_eq!(events, [], "{}", s.what);
                assert!(s.withdrew.is_empty(), "{}", s.what);
            }
        }
    }

    #[test]
    fn the_way_home_is_laid_again_as_the_ground_changes() {
        let mut smashed = 0;
        for depth in DEPTHS {
            for seed in 0..12 {
                let mut s = Stage::new(seed, depth, true);
                s.tick(Controls::default());
                let fresh = |s: &Stage| {
                    let mut flow = Flow::default();
                    let wary = crate::traps::armed_tiles(&s.c.traps);
                    flow.rebuild(&s.floor, &s.c.blocked(), &wary, tile_of(s.lair.home));
                    flow
                };
                assert_eq!(s.c.way_home, fresh(&s), "{}", s.what);
                // Every prop in its room broken, one after another.
                for i in 0..s.c.props.len() {
                    if s.lair.holds(s.c.props[i].pos) {
                        smashed += 1;
                        s.c.strike_prop(i, 9, &mut Vec::new());
                        s.tick(Controls::default());
                        assert_eq!(s.c.way_home, fresh(&s), "{}", s.what);
                    }
                }
                // And a secret door found.
                for (x, y) in s.floor.secret_doors() {
                    s.floor.reveal_secret_door(x, y);
                    s.c.ground_changed();
                    s.tick(Controls::default());
                    assert_eq!(s.c.way_home, fresh(&s), "{}", s.what);
                }
            }
        }
        assert!(smashed > 20, "{smashed}");
    }

    #[test]
    fn another_that_cries_out_beside_it_does_not_rouse_it() {
        for depth in DEPTHS {
            for seed in 0..6 {
                let mut s = Stage::new(seed, depth, true);
                let kind = s.boss().kind;
                for side in [Vec2::X, Vec2::NEG_X, Vec2::Y] {
                    s.c.enemies.push(Enemy {
                        alarm: true,
                        mind: Mind::Chasing,
                        ..Enemy::new(EnemyKind::Rat, false, depth, s.lair.home + side)
                    });
                }
                let events = s.stand(s.doorways[0].sill, 1.0);
                let told = events.iter().find(|e| of_the_boss(e, kind));
                assert_eq!(told, None, "{}", s.what);
            }
        }
    }

    /// A doorway of the stage with the wall running on `to` tiles either
    /// side of it, and the way along that wall. What stands in the room is
    /// cleared away.
    fn bare_wall(s: &mut Stage, to: i32) -> Option<(Doorway, Vec2)> {
        s.c.props.clear();
        s.c.chests.clear();
        s.c.ground_changed();
        s.doorways.clone().into_iter().find_map(|door| {
            let along = door.inward.perp();
            let runs = (-to..=to).filter(|&k| k != 0).all(|k| {
                let by = door.sill + along * k as f32;
                let (x, y) = tile_of(by);
                s.floor.blocks(x, y) && s.lair.holds(by + door.inward)
            });
            runs.then_some((door, along))
        })
    }

    #[test]
    fn walking_and_striking_along_the_wall_it_puts_no_shoulder_in_the_doorway() {
        let mut passed = 0;
        for depth in DEPTHS {
            for seed in 0..12 {
                let mut s = Stage::new(seed, depth, true);
                let Some((door, along)) = bare_wall(&mut s, 3) else {
                    continue;
                };
                passed += 1;
                let radius = s.boss().stats.radius;
                // The player pressed to the wall past the doorway: near, so
                // it is stepping into its blow as it comes to it, and far,
                // so it is still walking.
                for (player, start) in [(0.9, -0.6), (1.6, -2.4), (-0.9, 0.6), (-1.6, 2.4)] {
                    let by_wall = |at: f32, r: f32| door.inside(0.5 + r + 0.01) + along * at;
                    let at = by_wall(start, radius);
                    let boss = s.boss_mut();
                    (boss.pos, boss.mind) = (at, Mind::Chasing);
                    s.player = by_wall(player, player::RADIUS);
                    for _ in 0..240 {
                        // On foot, and with its hands.
                        let boss = s.boss_mut();
                        (boss.charge_wait, boss.slam_wait, boss.spell_wait) = (9.0, 9.0, 9.0);
                        boss.breath_wait = 9.0;
                        s.tick(Controls::default());
                    }
                    let gap = s.boss().pos.distance(s.player);
                    assert!(gap < 1.6, "{}: it never got there", s.what);
                }
            }
        }
        assert!(passed >= 12, "{passed}");
    }

    #[test]
    fn a_crowd_at_its_back_does_not_shove_it_into_the_doorway() {
        let mut passed = 0;
        for depth in DEPTHS {
            for seed in 0..12 {
                let mut s = Stage::new(seed, depth, true);
                let Some((door, along)) = bare_wall(&mut s, 2) else {
                    continue;
                };
                passed += 1;
                // Reeling, so it holds its ground, with four pressed up
                // against it from inside and the player beyond them.
                let radius = s.boss().stats.radius;
                let at = door.inside(0.5 + radius + 0.01);
                let boss = s.boss_mut();
                boss.pos = at;
                boss.mind = Mind::Staggered {
                    t: 0.0,
                    length: 2.0,
                };
                for k in 0..4 {
                    let by = along * (k as f32 - 1.5) * 0.2 + door.inward * 0.4;
                    let rat = Enemy::new(EnemyKind::Skeleton, false, depth, at + by);
                    s.c.enemies.push(rat);
                }
                s.stand(door.inside(3.0), 1.0);
            }
        }
        assert!(passed >= 12, "{passed}");
    }

    #[test]
    fn were_it_to_shoot_it_would_give_ground_no_further_than_the_doorway() {
        // No boss carries a weapon, and none that shoots gives ground; one
        // that did would be held like the rest.
        for depth in DEPTHS {
            let mut s = Stage::new(1, depth, true);
            let door = s.doorways[0].clone();
            s.c.props.clear();
            s.c.chests.clear();
            let radius = s.boss().stats.radius;
            let boss = s.boss_mut();
            boss.weapon = Some(WeaponKind::Bow);
            boss.pos = door.inside(0.5 + radius + 0.01);
            boss.mind = Mind::Recovering { t: 0.0 };
            s.stand(door.inside(2.0), 0.5);
        }
    }

    #[test]
    fn it_can_come_at_the_player_everywhere_in_its_room_without_leaving_it() {
        let (mut arenas, mut sealed, mut detours) = (0, Vec::new(), Vec::new());
        for depth in DEPTHS {
            for seed in 0..150 {
                let (floor, c) = furnished(seed, depth);
                let lair = c.lair.unwrap();
                let blocked = c.blocked();
                arenas += 1;
                let pen = Pen {
                    grid: &floor,
                    lair: Some(lair),
                };
                let open: Vec<(i32, i32)> = (0..lair.size.0 * lair.size.1)
                    .map(|i| (lair.tile.0 + i % lair.size.0, lair.tile.1 + i / lair.size.0))
                    .filter(|t| !blocked.contains(t))
                    .collect();
                let froms: Vec<_> = if seed < 20 {
                    open.clone()
                } else {
                    vec![tile_of(lair.home)]
                };
                let (mut within, mut anyhow) = (Flow::default(), Flow::default());
                for from in froms {
                    within.rebuild(&pen, &blocked, &[], from);
                    anyhow.rebuild(&floor, &blocked, &[], from);
                    for &(x, y) in &open {
                        if within.at(x, y) == UNREACHABLE {
                            sealed.push((seed, depth, from, (x, y)));
                        } else if anyhow.at(x, y) < within.at(x, y) {
                            detours.push((seed, depth, from, (x, y)));
                        }
                    }
                }
            }
        }
        assert_eq!(arenas, 600);
        assert_eq!(sealed.first(), None, "{} cut off", sealed.len());
        assert_eq!(detours.first(), None, "{} the long way", detours.len());
    }
}

/// How the wight, the spider, the imp and the gaoler fight.
#[cfg(test)]
mod newcomers;

// What the mimic, the mourner, the grub, the slag golem and the cinder drake
// do.
pub mod arrivals;
use arrivals::BREATH_BEAT;
pub use arrivals::{Ambush, Breath, Burrow, Embers, Keen};

/// The ways the enemies have of striking.
pub mod strikes;
pub use strikes::{Manner, Strike};

/// What the trained passives do.
pub mod rules;
use rules::{Foe, Knack, Twist};
pub use rules::{Told, When};

/// What the relics change.
mod relics;

/// The Barbarian's own of those.
mod barbarian;

/// What the Ranger's passives change.
mod ranger;

/// What the Mage's passives change.
mod mage;

/// The Monk's skills: Palm Strike and Iron Body.
mod monk;
use monk::ROOTED_COST;
pub use monk::{IRON_TIME, PENT_TIME};

/// The Apprentice's skills: Master Stroke and Second Nature.
mod apprentice;
#[cfg(test)]
pub use apprentice::FLOW_MOST;
pub use apprentice::SECOND_NATURE_TIME;

/// The Necromancer's skills: Death Mark and Unbind.
mod necromancer;
pub use necromancer::{DEATH_MARK_RANGE, DEATH_MARK_TIME, UNBIND_RADIUS};

/// The Swashbuckler's skills: Lunge and En Garde.
mod swashbuckler;

/// The Rogue's skills: Shadowstep and Coup de Grace.
mod rogue;
pub use rogue::UNSEEN_TIME;
