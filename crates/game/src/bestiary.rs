//! The bestiary: every kind of enemy, and one row for each that says all
//! there is to say of it.
//!
//! A kind is an [`EnemyKind`] and its [`EnemyDef`]: how it fights, what it
//! is worth, how often it turns up, the body it is drawn with and the voice
//! it has. Everything else that asks about a kind reads its row
//! ([`EnemyKind::def`]), so a new kind is a new variant, a new row, and the
//! art the row asks for: a [`Rig`] in `models` and its sounds. What a kind
//! does that no number says, the way it stands and moves, is in `anim`,
//! where each pose asks every kind in turn and the compiler says which it
//! has yet to hear from.

use crate::{
    combat::{
        Ambush, Blink, Breath, Burrow, Burst, Charge, Embers, EnemyStats, Feat, Guard, Hook, Keen,
        Lob, Manner, Skirmish, Slam, Spell, Strike, Summons,
    },
    growth,
    models::{self, Rig},
    particles::Effect,
    purse::{self, Pay},
    rng::Rng,
    sound::{Call, SoundId, Voice},
    strata::Stratum,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EnemyKind {
    /// The common enemy: slow, sturdy.
    Skeleton,
    /// Small, quick and weak, and never alone: it comes in packs.
    Rat,
    /// Fast and fragile.
    Ghoul,
    /// Slow, fat with gas, and bursts when it is slain.
    Bloat,
    /// The sub-boss of the Cellars and the Burning Deep.
    Brute,
    /// The boss of the Cellars and the Burning Deep.
    Lord,
    /// The Crypt's sub-boss: slow, plated in stone, and slams the floor.
    TombGuardian,
    /// The Crypt's boss: casts bolts and raises the dead.
    BoneAbbot,
    /// The Caves' sub-boss: a huge rat that pounces and calls her brood.
    Broodmother,
    /// The Caves' boss: charges, and slams the floor.
    CaveTroll,
    /// A dead man-at-arms behind a shield that turns what comes at its
    /// front.
    Wight,
    /// Comes in twos and threes, circles, darts in to bite and springs
    /// back out.
    Spider,
    /// Keeps its distance and lobs fire that leaves the floor burning.
    Imp,
    /// Throws a hook on a chain at a player who stands off and hauls them
    /// in to its cleaver.
    Gaoler,
    /// Passes for a chest until somebody comes near enough to bite.
    Mimic,
    /// Keens for the rest of the pack, which mends and quickens them.
    Mourner,
    /// Goes under the floor and comes up beneath the player.
    Grub,
    /// The Burning Deep's sub-boss: throws slag, and leaves the floor
    /// burning where it slams it.
    SlagGolem,
    /// The Burning Deep's boss: breathes fire, swoops, and calls up imps.
    CinderDrake,
}

/// Where a kind stands among the enemies of a layer: what a floor puts it
/// in (see [`spawn`]) and what turns on its death.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Rank {
    /// One of the many: it may be an elite, and can be knocked back and
    /// staggered.
    Ordinary,
    /// The one that guards a layer's middle: too heavy to knock back or
    /// stagger.
    SubBoss,
    /// A layer's boss, as heavy: the stairs stay sealed while it lives and
    /// the way out opens where it falls.
    Boss,
}

/// How many of a kind turn up together where a floor puts one, each on a
/// free tile of its own near the first (see
/// [`crate::combat::Combat::populate`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pack {
    pub least: usize,
    pub most: usize,
}

impl Pack {
    /// How many this one is, any size as likely as another.
    pub fn size(self, rng: &mut Rng) -> usize {
        self.least + rng.below(self.most - self.least + 1)
    }

    /// One member's share of a pack of the usual size: what it counts for
    /// where the whole pack should count as one enemy.
    pub fn share(self) -> f32 {
        2.0 / (self.least + self.most) as f32
    }
}

/// All there is to say of one kind of enemy.
#[derive(Debug, Clone, Copy)]
pub struct EnemyDef {
    /// As the HUD names it.
    pub name: &'static str,
    pub rank: Rank,
    /// Its share of the enemies of its rank, from 0 to 1 (see [`spawn`]),
    /// in each stratum in the order they lie: the Cellars, the Crypt, the
    /// Caves, the Burning Deep. In each, the shares of a rank's kinds add
    /// up to 1. A sub-boss or a boss may have no share of a place at all;
    /// an ordinary kind turns up everywhere.
    pub share: [f32; Stratum::ALL.len()],
    /// The pack it comes in, if it does not come alone. Its share is then
    /// of the places a floor wants an enemy, each of which gets a pack, and
    /// its experience and pay are for one member of it.
    pub pack: Option<Pack>,
    /// Its stats on the first floor, before depth and elite scaling.
    pub stats: EnemyStats,
    /// How else it strikes, beside the plain blow of [`EnemyDef::stats`],
    /// which it has whatever share of its blows these leave it (see
    /// [`Strike`]).
    pub strikes: &'static [Strike],
    /// The rush it makes at a player standing off from it, if it has one.
    pub charge: Option<Charge>,
    /// Seconds between the springs aside it makes from the player's shots
    /// (see [`crate::combat::SIDESTEP`]), if it is nimble enough to make
    /// them.
    pub sidestep: Option<f32>,
    /// How it bursts once it is slain, if it does.
    pub burst: Option<Burst>,
    /// What it can do beside its blow and its charge.
    pub slam: Option<Slam>,
    pub spell: Option<Spell>,
    pub summons: Option<Summons>,
    /// The shield it carries before it, if it has one.
    pub guard: Option<Guard>,
    /// How it circles, darts in and springs back, if it will not stand and
    /// trade blows.
    pub skirmish: Option<Skirmish>,
    /// The fire it lobs, if it does.
    pub lob: Option<Lob>,
    /// The hook it throws, if it has one.
    pub hook: Option<Hook>,
    /// How it blinks out from under whoever closes with it, if it does.
    pub blink: Option<Blink>,
    /// How it lies in wait as something else, if it does.
    pub ambush: Option<Ambush>,
    /// How it keens for the pack, if it does.
    pub keen: Option<Keen>,
    /// How it goes under the floor, if it does.
    pub burrow: Option<Burrow>,
    /// The fire it breathes, if it does.
    pub breath: Option<Breath>,
    /// What a Big Game Hunter's trophy may be taken from it as, for a boss
    /// (see [`crate::loot::trophy`]).
    pub trophies: &'static [&'static str],
    /// Whether it picks weapons up and fights with them.
    pub wields: bool,
    /// Experience for slaying an ordinary one on the first floor.
    pub xp: u64,
    /// What an ordinary one pays on the first floor.
    pub pay: Pay,
    /// How lucky the rarity rolls of what it drops are, before depth: 1 for
    /// an ordinary enemy.
    pub luck: f32,
    /// The body it is drawn with.
    pub rig: &'static Rig,
    /// What comes off it when it is struck, by what it is made of.
    pub sheds: Effect,
    /// The sounds it makes.
    pub voice: Voice,
}

const fn degrees(d: f32) -> f32 {
    d * std::f32::consts::PI / 180.0
}

/// A skeleton has the hands and the habit of weapons, and no rush: it only
/// runs. Should one brace, its jaw chatters.
const SKELETON: EnemyDef = EnemyDef {
    name: "Skeleton",
    rank: Rank::Ordinary,
    share: [0.26, 0.33, 0.10, 0.19],
    pack: None,
    stats: EnemyStats {
        max_health: 53.0,
        damage: 21.0,
        speed: 1.5,
        radius: 0.26,
        reach: 0.45,
        windup: 0.45,
        recover: 0.8,
        notice: 8.0,
        half_arc: degrees(55.0),
        poise: 20.0,
        run: 2.3,
    },
    strikes: &[
        Strike {
            manner: Manner::Lunge,
            share: 0.25,
            damage: 1.1,
            windup: 1.25,
            recover: 1.3,
            arc: 0.5,
            carry: 0.7,
            then: None,
        },
        Strike {
            manner: Manner::Sweep,
            share: 0.25,
            damage: 0.75,
            windup: 1.1,
            recover: 0.9,
            arc: 1.6,
            carry: 0.0,
            then: Some(Manner::Double),
        },
        Strike {
            manner: Manner::Double,
            share: 0.0,
            damage: 0.7,
            windup: 0.8,
            recover: 1.1,
            arc: 1.2,
            carry: 0.0,
            then: None,
        },
    ],
    charge: None,
    sidestep: None,
    burst: None,
    slam: None,
    spell: None,
    summons: None,
    guard: None,
    skirmish: None,
    lob: None,
    hook: None,
    blink: None,
    ambush: None,
    keen: None,
    burrow: None,
    breath: None,
    trophies: &[],
    wields: true,
    xp: growth::SKELETON_XP,
    pay: purse::SKELETON_PAY,
    luck: 1.0,
    rig: &models::SKELETON_RIG,
    sheds: Effect::Bone,
    voice: Voice {
        hit: SoundId::HitBone,
        notice: SoundId::NoticeSkeleton,
        tell: Call::new(SoundId::TellSkeleton),
        death: SoundId::DeathSkeleton,
        swing: Call::new(SoundId::SwingLight).rate(0.62),
        brace: SoundId::NoticeSkeleton,
        rush: Call::new(SoundId::Rush).rate(1.1).gain(0.7),
        blade: None,
        crash: Call::new(SoundId::Crash).rate(1.15).gain(0.6),
        sidestep: Call::new(SoundId::Scrabble).rate(1.1),
        hurt: Call::new(SoundId::HurtSkeleton),
        idle: Call::new(SoundId::IdleSkeleton),
        step: Call::new(SoundId::StepBone),
        stride: 0.62,
    },
};

/// A rat is nothing by itself: a bite that armour mostly turns and health
/// that one good blow takes. It is quick, though, and there are always three
/// or four of it, so what counts is how many a swing reaches. It has no
/// rush: it only runs, no faster than a ghoul, so that a sprint still gets
/// clear of it. A whole pack is worth about a skeleton.
const RAT: EnemyDef = EnemyDef {
    name: "Rat",
    rank: Rank::Ordinary,
    share: [0.11, 0.06, 0.17, 0.05],
    pack: Some(Pack { least: 3, most: 4 }),
    stats: EnemyStats {
        max_health: 14.0,
        damage: 7.0,
        speed: 2.4,
        radius: 0.16,
        reach: 0.3,
        windup: 0.22,
        recover: 0.5,
        notice: 7.0,
        half_arc: degrees(50.0),
        poise: 4.0,
        run: 2.5,
    },
    strikes: &[
        Strike {
            manner: Manner::Lunge,
            share: 0.3,
            damage: 1.25,
            windup: 1.7,
            recover: 1.5,
            arc: 0.8,
            carry: 0.9,
            then: None,
        },
        Strike {
            manner: Manner::Jab,
            share: 0.25,
            damage: 0.6,
            windup: 1.0,
            recover: 0.6,
            arc: 1.0,
            carry: 0.0,
            then: Some(Manner::Double),
        },
        Strike {
            manner: Manner::Double,
            share: 0.0,
            damage: 0.6,
            windup: 1.0,
            recover: 1.1,
            arc: 1.0,
            carry: 0.0,
            then: None,
        },
    ],
    charge: None,
    sidestep: None,
    burst: None,
    slam: None,
    spell: None,
    summons: None,
    guard: None,
    skirmish: None,
    lob: None,
    hook: None,
    blink: None,
    ambush: None,
    keen: None,
    burrow: None,
    breath: None,
    trophies: &[],
    wields: false,
    xp: growth::RAT_XP,
    pay: purse::RAT_PAY,
    luck: 1.0,
    rig: &models::RAT_RIG,
    sheds: Effect::Blood,
    voice: Voice {
        hit: SoundId::HitFlesh,
        notice: SoundId::NoticeRat,
        tell: Call::new(SoundId::TellRat),
        death: SoundId::DeathRat,
        swing: Call::new(SoundId::SwingLight).rate(0.98).gain(0.4),
        brace: SoundId::NoticeRat,
        rush: Call::new(SoundId::Rush).rate(1.2).gain(0.4),
        blade: None,
        crash: Call::new(SoundId::Crash).rate(1.2).gain(0.3),
        sidestep: Call::new(SoundId::Scrabble).rate(1.2).gain(0.6),
        hurt: Call::new(SoundId::HurtRat),
        idle: Call::new(SoundId::IdleRat),
        step: Call::new(SoundId::StepPatter),
        stride: 1.0,
    },
};

/// A ghoul fights with its claws and teeth. It pounces: quick to come,
/// short, and it is left sprawling if it misses. Only it is nimble enough
/// to spring aside from a shot.
const GHOUL: EnemyDef = EnemyDef {
    name: "Ghoul",
    rank: Rank::Ordinary,
    share: [0.22, 0.10, 0.21, 0.16],
    pack: None,
    stats: EnemyStats {
        max_health: 37.0,
        damage: 16.0,
        speed: 2.5,
        radius: 0.26,
        reach: 0.4,
        windup: 0.3,
        recover: 0.6,
        notice: 9.0,
        half_arc: degrees(45.0),
        poise: 12.0,
        run: 2.5,
    },
    strikes: &[
        Strike {
            manner: Manner::Sweep,
            share: 0.25,
            damage: 0.9,
            windup: 1.1,
            recover: 1.1,
            arc: 1.8,
            carry: 0.0,
            then: None,
        },
        Strike {
            manner: Manner::Jab,
            share: 0.3,
            damage: 0.55,
            windup: 0.8,
            recover: 0.6,
            arc: 1.0,
            carry: 0.0,
            then: Some(Manner::Double),
        },
        Strike {
            manner: Manner::Double,
            share: 0.0,
            damage: 0.65,
            windup: 0.75,
            recover: 1.15,
            arc: 1.0,
            carry: 0.0,
            then: None,
        },
    ],
    charge: Some(Charge {
        nearest: 1.6,
        furthest: 4.0,
        brace: 0.45,
        speed: 7.0,
        distance: 4.6,
        damage: 1.25,
        recover: 0.9,
        wait: 4.0,
        crash: 0.7,
    }),
    sidestep: Some(1.2),
    burst: None,
    slam: None,
    spell: None,
    summons: None,
    guard: None,
    skirmish: None,
    lob: None,
    hook: None,
    blink: None,
    ambush: None,
    keen: None,
    burrow: None,
    breath: None,
    trophies: &[],
    wields: false,
    xp: growth::GHOUL_XP,
    pay: purse::GHOUL_PAY,
    luck: 1.0,
    rig: &models::GHOUL_RIG,
    sheds: Effect::Blood,
    voice: Voice {
        hit: SoundId::HitFlesh,
        notice: SoundId::NoticeGhoul,
        tell: Call::new(SoundId::TellGhoul),
        death: SoundId::DeathGhoul,
        swing: Call::new(SoundId::SwingLight).rate(0.9),
        brace: SoundId::BraceGhoul,
        rush: Call::new(SoundId::Rush).rate(1.18).gain(0.75),
        blade: None,
        crash: Call::new(SoundId::Crash).rate(1.18).gain(0.6),
        sidestep: Call::new(SoundId::Scrabble),
        hurt: Call::new(SoundId::HurtGhoul),
        idle: Call::new(SoundId::IdleGhoul),
        step: Call::new(SoundId::StepClaw),
        stride: 0.8,
    },
};

/// A bloat is a corpse blown up with its own gas: slow, sturdier than a
/// skeleton, with one heavy slam it takes its time over. Killing it is the
/// start of the trouble: it swells, and then it bursts over everything
/// near it, its own kind and the rest of the pack as much as the player.
const BLOAT: EnemyDef = EnemyDef {
    name: "Bloat",
    rank: Rank::Ordinary,
    share: [0.10, 0.08, 0.09, 0.20],
    pack: None,
    stats: EnemyStats {
        max_health: 85.0,
        damage: 24.0,
        speed: 1.0,
        radius: 0.34,
        reach: 0.5,
        windup: 0.6,
        recover: 1.0,
        notice: 7.0,
        half_arc: degrees(60.0),
        poise: 30.0,
        run: 1.3,
    },
    strikes: &[
        Strike {
            manner: Manner::Crush,
            share: 0.25,
            damage: 1.4,
            windup: 1.5,
            recover: 1.5,
            arc: 1.2,
            carry: 0.4,
            then: None,
        },
        Strike {
            manner: Manner::Sweep,
            share: 0.3,
            damage: 0.75,
            windup: 0.8,
            recover: 0.8,
            arc: 1.6,
            carry: 0.0,
            then: None,
        },
    ],
    charge: None,
    sidestep: None,
    burst: Some(Burst {
        fuse: 0.7,
        radius: 1.3,
        damage: 1.5,
        edge: 0.5,
        knockback: 0.45,
        impact: 24.0,
        sound: Call::new(SoundId::BurstBloat),
    }),
    slam: None,
    spell: None,
    summons: None,
    guard: None,
    skirmish: None,
    lob: None,
    hook: None,
    blink: None,
    ambush: None,
    keen: None,
    burrow: None,
    breath: None,
    trophies: &[],
    wields: false,
    xp: growth::BLOAT_XP,
    pay: purse::BLOAT_PAY,
    luck: 1.0,
    rig: &models::BLOAT_RIG,
    sheds: Effect::Ichor,
    voice: Voice {
        hit: SoundId::HitFlesh,
        notice: SoundId::NoticeBloat,
        tell: Call::new(SoundId::TellBloat),
        // Not a fall: the swelling, which runs up to the burst.
        death: SoundId::SwellBloat,
        swing: Call::new(SoundId::SwingHeavy).rate(0.95).gain(0.8),
        brace: SoundId::NoticeBloat,
        rush: Call::new(SoundId::Rush).rate(0.9).gain(0.8),
        blade: None,
        crash: Call::new(SoundId::Crash).rate(1.05).gain(0.8),
        sidestep: Call::new(SoundId::Scrabble).rate(0.9),
        hurt: Call::new(SoundId::HurtBloat),
        idle: Call::new(SoundId::IdleBloat),
        step: Call::new(SoundId::StepClaw).rate(0.72).gain(1.3),
        stride: 0.5,
    },
};

/// The sub-boss never puts down the club it is modelled with, which its own
/// stats describe. It lowers its head and charges the length of a hall, and
/// a wall that stops it leaves it reeling.
const BRUTE: EnemyDef = EnemyDef {
    name: "Brute",
    rank: Rank::SubBoss,
    share: [1.0, 0.0, 0.0, 0.0],
    pack: None,
    stats: EnemyStats {
        max_health: 600.0,
        damage: 44.0,
        speed: 1.25,
        radius: 0.4,
        reach: 0.7,
        windup: 0.8,
        recover: 1.2,
        notice: 10.0,
        half_arc: degrees(75.0),
        poise: 90.0,
        run: 1.9,
    },
    strikes: &[
        Strike {
            manner: Manner::Sweep,
            share: 0.3,
            damage: 0.75,
            windup: 0.95,
            recover: 0.8,
            arc: 1.4,
            carry: 0.0,
            then: Some(Manner::Double),
        },
        Strike {
            manner: Manner::Double,
            share: 0.0,
            damage: 0.75,
            windup: 0.65,
            recover: 1.15,
            arc: 1.4,
            carry: 0.0,
            then: None,
        },
        Strike {
            manner: Manner::Crush,
            share: 0.25,
            damage: 1.35,
            windup: 1.3,
            recover: 1.35,
            arc: 0.6,
            carry: 0.0,
            then: None,
        },
    ],
    charge: Some(Charge {
        nearest: 3.0,
        furthest: 9.0,
        brace: 0.9,
        speed: 6.0,
        distance: 10.0,
        damage: 1.25,
        recover: 1.3,
        wait: 7.0,
        crash: 1.6,
    }),
    sidestep: None,
    burst: None,
    slam: None,
    spell: None,
    summons: None,
    guard: None,
    skirmish: None,
    lob: None,
    hook: None,
    blink: None,
    ambush: None,
    keen: None,
    burrow: None,
    breath: None,
    trophies: &[],
    wields: false,
    xp: growth::SUB_BOSS_XP,
    pay: purse::SUB_BOSS_PAY,
    luck: 4.0,
    rig: &models::BRUTE_RIG,
    sheds: Effect::Blood,
    voice: Voice {
        hit: SoundId::HitArmour,
        notice: SoundId::NoticeBrute,
        tell: Call::new(SoundId::TellHeavy),
        death: SoundId::DeathBrute,
        swing: Call::new(SoundId::SwingHeavy).rate(0.82),
        brace: SoundId::BraceBrute,
        rush: Call::new(SoundId::Rush).rate(0.85),
        blade: None,
        crash: Call::new(SoundId::Crash),
        sidestep: Call::new(SoundId::Scrabble).rate(0.85).gain(1.2),
        hurt: Call::new(SoundId::HurtBrute),
        idle: Call::new(SoundId::IdleBrute),
        step: Call::new(SoundId::StepGiant).rate(1.15).gain(0.7),
        stride: 0.75,
    },
};

/// The boss keeps to the greatsword it is modelled with, as the sub-boss
/// does its club. It lunges: little warning, no wall troubles it, and its
/// blade cuts the air ahead of it.
const LORD: EnemyDef = EnemyDef {
    name: "Lord of the Layer",
    rank: Rank::Boss,
    share: [1.0, 0.0, 0.0, 0.0],
    pack: None,
    stats: EnemyStats {
        max_health: 1400.0,
        damage: 56.0,
        speed: 1.6,
        radius: 0.42,
        reach: 0.8,
        windup: 0.7,
        recover: 0.9,
        notice: 12.0,
        half_arc: degrees(80.0),
        poise: 140.0,
        run: 2.3,
    },
    strikes: &[
        Strike {
            manner: Manner::Sweep,
            share: 0.25,
            damage: 0.7,
            windup: 0.95,
            recover: 0.8,
            arc: 1.4,
            carry: 0.0,
            then: Some(Manner::Double),
        },
        Strike {
            manner: Manner::Double,
            share: 0.0,
            damage: 0.75,
            windup: 0.7,
            recover: 1.15,
            arc: 1.4,
            carry: 0.0,
            then: None,
        },
        Strike {
            manner: Manner::Crush,
            share: 0.2,
            damage: 1.35,
            windup: 1.35,
            recover: 1.35,
            arc: 0.5,
            carry: 0.0,
            then: None,
        },
        Strike {
            manner: Manner::Lunge,
            share: 0.2,
            damage: 1.1,
            windup: 1.15,
            recover: 1.3,
            arc: 0.4,
            carry: 1.0,
            then: None,
        },
    ],
    charge: Some(Charge {
        nearest: 2.4,
        furthest: 6.5,
        brace: 0.55,
        speed: 9.0,
        distance: 7.0,
        damage: 1.15,
        recover: 0.9,
        wait: 5.0,
        crash: 0.0,
    }),
    sidestep: None,
    burst: None,
    slam: None,
    spell: None,
    summons: None,
    guard: None,
    skirmish: None,
    lob: None,
    hook: None,
    blink: None,
    ambush: None,
    keen: None,
    burrow: None,
    breath: None,
    trophies: &[
        "Horn",
        "Crown",
        "Burning Eye",
        "Severed Claw",
        "Broken Crown",
        "Gilded Horn",
    ],
    wields: false,
    xp: growth::BOSS_XP,
    pay: purse::BOSS_PAY,
    luck: 5.0,
    rig: &models::LORD_RIG,
    sheds: Effect::Blood,
    voice: Voice {
        hit: SoundId::HitArmour,
        notice: SoundId::NoticeLord,
        tell: Call::new(SoundId::TellLord),
        death: SoundId::DeathLord,
        swing: Call::new(SoundId::SwingHeavy).rate(0.93),
        brace: SoundId::BraceLord,
        rush: Call::new(SoundId::Rush).gain(0.9),
        blade: Some(Call::new(SoundId::SwingHeavy).rate(0.88)),
        crash: Call::new(SoundId::Crash).rate(0.95).gain(0.85),
        sidestep: Call::new(SoundId::Scrabble).rate(0.85).gain(1.2),
        hurt: Call::new(SoundId::HurtLord),
        idle: Call::new(SoundId::IdleLord),
        step: Call::new(SoundId::StepBoot).rate(0.85).gain(1.5),
        stride: 0.75,
    },
};

/// The knight carved on a tomb's lid, got up off it: slower than anything
/// else that hunts here, sure of its footing, and with nothing to say to a
/// player who keeps away but to come on. Close to, it brings its maul down
/// on the floor, and the shock runs out all round it.
const TOMB_GUARDIAN: EnemyDef = EnemyDef {
    name: "Tomb Guardian",
    rank: Rank::SubBoss,
    share: [0.0, 1.0, 0.0, 0.0],
    pack: None,
    stats: EnemyStats {
        max_health: 660.0,
        damage: 46.0,
        speed: 1.1,
        radius: 0.4,
        reach: 0.75,
        windup: 0.95,
        recover: 1.2,
        notice: 9.0,
        half_arc: degrees(70.0),
        poise: 120.0,
        run: 1.8,
    },
    strikes: &[
        Strike {
            manner: Manner::Sweep,
            share: 0.3,
            damage: 0.9,
            windup: 1.05,
            recover: 1.05,
            arc: 1.5,
            carry: 0.0,
            then: None,
        },
        Strike {
            manner: Manner::Jab,
            share: 0.3,
            damage: 0.5,
            windup: 0.6,
            recover: 0.5,
            arc: 0.7,
            carry: 0.0,
            then: Some(Manner::Crush),
        },
        Strike {
            manner: Manner::Crush,
            share: 0.0,
            damage: 1.1,
            windup: 1.0,
            recover: 1.3,
            arc: 0.7,
            carry: 0.0,
            then: None,
        },
    ],
    charge: None,
    sidestep: None,
    burst: None,
    slam: Some(Slam {
        windup: 1.1,
        radius: 2.1,
        damage: 1.15,
        recover: 1.5,
        wait: 6.0,
        embers: None,
        tell: Call::new(SoundId::HeaveGuardian),
        sound: Call::new(SoundId::Slam),
    }),
    spell: None,
    summons: None,
    guard: None,
    skirmish: None,
    lob: None,
    hook: None,
    blink: None,
    ambush: None,
    keen: None,
    burrow: None,
    breath: None,
    trophies: &[],
    wields: false,
    xp: growth::SUB_BOSS_XP,
    pay: purse::SUB_BOSS_PAY,
    luck: 4.0,
    rig: &models::TOMB_GUARDIAN_RIG,
    sheds: Effect::Chip,
    voice: Voice {
        hit: SoundId::HitArmour,
        notice: SoundId::NoticeGuardian,
        tell: Call::new(SoundId::TellGuardian),
        death: SoundId::DeathGuardian,
        swing: Call::new(SoundId::SwingHeavy).rate(0.82),
        brace: SoundId::HeaveGuardian,
        rush: Call::new(SoundId::Rush).rate(0.85),
        blade: None,
        crash: Call::new(SoundId::Crash).rate(0.95),
        sidestep: Call::new(SoundId::Scrabble).rate(0.85).gain(1.2),
        hurt: Call::new(SoundId::HurtGuardian),
        // Its weight easing, as the rest of the place does (which is far
        // off, and so set quieter).
        idle: Call::new(SoundId::Settle).rate(1.1).gain(2.0),
        step: Call::new(SoundId::StepGiant),
        stride: 0.7,
    },
};

/// Whoever kept the Crypt's dead keeps them still. It fights from across
/// the room with a fan of bolts to be stepped between, beats off a player
/// who closes with its crozier, and twice as it fails has the dead up out
/// of the floor to stand between.
const BONE_ABBOT: EnemyDef = EnemyDef {
    name: "Bone Abbot",
    rank: Rank::Boss,
    share: [0.0, 1.0, 0.0, 0.0],
    pack: None,
    stats: EnemyStats {
        max_health: 1300.0,
        damage: 50.0,
        speed: 1.4,
        radius: 0.38,
        reach: 0.85,
        windup: 0.75,
        recover: 1.0,
        notice: 12.0,
        half_arc: degrees(75.0),
        poise: 120.0,
        run: 1.9,
    },
    strikes: &[
        Strike {
            manner: Manner::Sweep,
            share: 0.3,
            damage: 0.9,
            windup: 1.05,
            recover: 1.05,
            arc: 1.6,
            carry: 0.0,
            then: None,
        },
        Strike {
            manner: Manner::Jab,
            share: 0.3,
            damage: 0.55,
            windup: 0.7,
            recover: 0.6,
            arc: 0.6,
            carry: 0.0,
            then: Some(Manner::Double),
        },
        Strike {
            manner: Manner::Double,
            share: 0.0,
            damage: 0.75,
            windup: 0.75,
            recover: 1.1,
            arc: 1.0,
            carry: 0.0,
            then: None,
        },
    ],
    charge: None,
    sidestep: None,
    burst: None,
    slam: None,
    spell: Some(Spell {
        nearest: 2.2,
        furthest: 8.0,
        windup: 0.9,
        bolts: 3,
        spread: degrees(16.0),
        damage: 0.75,
        speed: 6.0,
        recover: 0.8,
        wait: 2.6,
        tell: Call::new(SoundId::GatherAbbot),
    }),
    summons: Some(Summons {
        kind: EnemyKind::Skeleton,
        count: 3,
        at: &[0.66, 0.33],
        windup: 1.4,
        recover: 0.8,
        tell: Call::new(SoundId::TollAbbot),
        sound: Call::new(SoundId::BonesRise),
    }),
    guard: None,
    skirmish: None,
    lob: None,
    hook: None,
    blink: None,
    ambush: None,
    keen: None,
    burrow: None,
    breath: None,
    trophies: &["Skull", "Jaw", "Finger", "Rosary", "Mitre", "Crozier"],
    wields: false,
    xp: growth::BOSS_XP,
    pay: purse::BOSS_PAY,
    luck: 5.0,
    rig: &models::BONE_ABBOT_RIG,
    sheds: Effect::Wisp,
    voice: Voice {
        hit: SoundId::HitBone,
        notice: SoundId::NoticeAbbot,
        tell: Call::new(SoundId::TellAbbot),
        death: SoundId::DeathAbbot,
        swing: Call::new(SoundId::SwingHeavy).rate(0.97),
        brace: SoundId::GatherAbbot,
        rush: Call::new(SoundId::Rush).gain(0.9),
        blade: None,
        crash: Call::new(SoundId::Crash).gain(0.8),
        sidestep: Call::new(SoundId::Scrabble).gain(1.1),
        hurt: Call::new(SoundId::HurtAbbot),
        idle: Call::new(SoundId::IdleAbbot),
        step: Call::new(SoundId::StepBone).rate(0.88).gain(1.3),
        stride: 0.65,
    },
};

/// The mother of every rat in the Caves, grown to the size of a cow. She is
/// lighter than the other sub-bosses and far quicker, springs across a room
/// and lies winded if a wall catches her, and calls her young when hurt.
const BROODMOTHER: EnemyDef = EnemyDef {
    name: "Broodmother",
    rank: Rank::SubBoss,
    share: [0.0, 0.0, 1.0, 0.0],
    pack: None,
    stats: EnemyStats {
        max_health: 540.0,
        damage: 38.0,
        speed: 1.7,
        radius: 0.42,
        reach: 0.6,
        windup: 0.6,
        recover: 0.95,
        notice: 10.0,
        half_arc: degrees(60.0),
        poise: 80.0,
        run: 2.35,
    },
    strikes: &[
        Strike {
            manner: Manner::Jab,
            share: 0.35,
            damage: 0.6,
            windup: 0.8,
            recover: 0.6,
            arc: 1.0,
            carry: 0.0,
            then: Some(Manner::Double),
        },
        Strike {
            manner: Manner::Double,
            share: 0.0,
            damage: 0.65,
            windup: 0.75,
            recover: 1.1,
            arc: 1.0,
            carry: 0.0,
            then: None,
        },
        Strike {
            manner: Manner::Sweep,
            share: 0.25,
            damage: 0.9,
            windup: 1.15,
            recover: 1.1,
            arc: 2.0,
            carry: 0.0,
            then: None,
        },
    ],
    charge: Some(Charge {
        nearest: 2.0,
        furthest: 5.5,
        brace: 0.7,
        speed: 7.5,
        distance: 6.0,
        damage: 1.25,
        recover: 1.1,
        wait: 5.5,
        crash: 1.3,
    }),
    sidestep: None,
    burst: None,
    slam: None,
    spell: None,
    summons: Some(Summons {
        kind: EnemyKind::Rat,
        count: 4,
        at: &[0.7, 0.35],
        windup: 1.0,
        recover: 0.6,
        tell: Call::new(SoundId::CallBrood),
        sound: Call::new(SoundId::Scrabble).rate(0.9).gain(1.5),
    }),
    guard: None,
    skirmish: None,
    lob: None,
    hook: None,
    blink: None,
    ambush: None,
    keen: None,
    burrow: None,
    breath: None,
    trophies: &[],
    wields: false,
    xp: growth::SUB_BOSS_XP,
    pay: purse::SUB_BOSS_PAY,
    luck: 4.0,
    rig: &models::BROODMOTHER_RIG,
    sheds: Effect::Blood,
    voice: Voice {
        hit: SoundId::HitFlesh,
        notice: SoundId::NoticeBroodmother,
        tell: Call::new(SoundId::TellBroodmother),
        death: SoundId::DeathBroodmother,
        swing: Call::new(SoundId::SwingHeavy).rate(0.98),
        brace: SoundId::BraceBroodmother,
        rush: Call::new(SoundId::Rush).rate(0.95),
        blade: None,
        crash: Call::new(SoundId::Crash).rate(1.05),
        sidestep: Call::new(SoundId::Scrabble).rate(0.85).gain(1.2),
        hurt: Call::new(SoundId::HurtBroodmother),
        idle: Call::new(SoundId::IdleBroodmother),
        step: Call::new(SoundId::StepClaw).rate(0.75).gain(1.5),
        stride: 0.6,
    },
};

/// The Caves' own: rock and moss grown over something that eats. It has no
/// tricks, only weight. It runs a player down from across the arena, and a
/// wall stops it as nothing else does; near it, the floor itself is the
/// weapon.
const CAVE_TROLL: EnemyDef = EnemyDef {
    name: "Cave Troll",
    rank: Rank::Boss,
    share: [0.0, 0.0, 1.0, 0.0],
    pack: None,
    stats: EnemyStats {
        max_health: 1500.0,
        damage: 58.0,
        speed: 1.4,
        radius: 0.45,
        reach: 0.8,
        windup: 0.85,
        recover: 1.0,
        notice: 11.0,
        half_arc: degrees(80.0),
        poise: 150.0,
        run: 2.2,
    },
    strikes: &[
        Strike {
            manner: Manner::Sweep,
            share: 0.3,
            damage: 0.75,
            windup: 0.95,
            recover: 0.8,
            arc: 1.5,
            carry: 0.0,
            then: Some(Manner::Double),
        },
        Strike {
            manner: Manner::Double,
            share: 0.0,
            damage: 0.75,
            windup: 0.65,
            recover: 1.15,
            arc: 1.5,
            carry: 0.0,
            then: None,
        },
        Strike {
            manner: Manner::Crush,
            share: 0.25,
            damage: 1.35,
            windup: 1.3,
            recover: 1.35,
            arc: 0.6,
            carry: 0.0,
            then: None,
        },
    ],
    charge: Some(Charge {
        nearest: 3.0,
        furthest: 8.5,
        brace: 0.8,
        speed: 7.0,
        distance: 9.5,
        damage: 1.2,
        recover: 1.1,
        wait: 7.0,
        crash: 1.5,
    }),
    sidestep: None,
    burst: None,
    slam: Some(Slam {
        windup: 1.15,
        radius: 2.4,
        damage: 1.1,
        recover: 1.2,
        wait: 7.0,
        embers: None,
        tell: Call::new(SoundId::HeaveTroll),
        sound: Call::new(SoundId::Slam).rate(0.86).gain(1.1),
    }),
    spell: None,
    summons: None,
    guard: None,
    skirmish: None,
    lob: None,
    hook: None,
    blink: None,
    ambush: None,
    keen: None,
    burrow: None,
    breath: None,
    trophies: &["Tusk", "Tooth", "Knuckle", "Hide", "Ear", "Heart"],
    wields: false,
    xp: growth::BOSS_XP,
    pay: purse::BOSS_PAY,
    luck: 5.0,
    rig: &models::CAVE_TROLL_RIG,
    sheds: Effect::Blood,
    voice: Voice {
        hit: SoundId::HitFlesh,
        notice: SoundId::NoticeTroll,
        tell: Call::new(SoundId::TellTroll),
        death: SoundId::DeathTroll,
        swing: Call::new(SoundId::SwingHeavy).rate(0.85),
        brace: SoundId::BraceTroll,
        rush: Call::new(SoundId::Rush).rate(0.82),
        blade: None,
        crash: Call::new(SoundId::Crash).rate(0.9),
        sidestep: Call::new(SoundId::Scrabble).rate(0.85).gain(1.2),
        hurt: Call::new(SoundId::HurtTroll),
        idle: Call::new(SoundId::IdleTroll),
        step: Call::new(SoundId::StepGiant).rate(0.92).gain(1.2),
        stride: 0.85,
    },
};

/// A dead man-at-arms that has not put its shield down. It comes on slowly
/// behind it, and what strikes the shield mostly glances off and wears its
/// footing instead: it is felled by breaking its guard, by getting behind
/// it, or by striking as it strikes, when the shield swings aside for its
/// one slow heavy cut. It keeps the sword and shield it is modelled with.
const WIGHT: EnemyDef = EnemyDef {
    name: "Wight",
    rank: Rank::Ordinary,
    share: [0.06, 0.18, 0.03, 0.06],
    pack: None,
    stats: EnemyStats {
        max_health: 58.0,
        damage: 25.0,
        speed: 1.2,
        radius: 0.27,
        reach: 0.6,
        windup: 0.65,
        recover: 1.0,
        notice: 8.0,
        half_arc: degrees(55.0),
        poise: 34.0,
        run: 1.6,
    },
    strikes: &[
        Strike {
            manner: Manner::Jab,
            share: 0.3,
            damage: 0.5,
            windup: 0.65,
            recover: 0.5,
            arc: 0.8,
            carry: 0.0,
            then: Some(Manner::Double),
        },
        Strike {
            manner: Manner::Double,
            share: 0.0,
            damage: 0.8,
            windup: 0.7,
            recover: 1.1,
            arc: 0.7,
            carry: 0.0,
            then: None,
        },
        Strike {
            manner: Manner::Lunge,
            share: 0.25,
            damage: 1.1,
            windup: 1.15,
            recover: 1.25,
            arc: 0.5,
            carry: 0.7,
            then: None,
        },
    ],
    charge: None,
    sidestep: None,
    burst: None,
    slam: None,
    spell: None,
    summons: None,
    guard: Some(Guard {
        half_arc: degrees(65.0),
        through: 0.15,
        impact: 1.0,
        broken: 1.1,
        sound: Call::new(SoundId::ShieldKnock),
    }),
    skirmish: None,
    lob: None,
    hook: None,
    blink: None,
    ambush: None,
    keen: None,
    burrow: None,
    breath: None,
    trophies: &[],
    wields: false,
    xp: growth::WIGHT_XP,
    pay: purse::WIGHT_PAY,
    luck: 1.0,
    rig: &models::WIGHT_RIG,
    sheds: Effect::Bone,
    voice: Voice {
        // What gets past the shield is felt to bite.
        hit: SoundId::HitFlesh,
        notice: SoundId::NoticeWight,
        tell: Call::new(SoundId::TellWight),
        death: SoundId::DeathWight,
        swing: Call::new(SoundId::SwingHeavy).rate(0.97).gain(0.85),
        brace: SoundId::NoticeWight,
        rush: Call::new(SoundId::Rush).rate(0.95).gain(0.8),
        blade: None,
        crash: Call::new(SoundId::Crash).rate(1.05).gain(0.8),
        sidestep: Call::new(SoundId::Scrabble).rate(0.9),
        hurt: Call::new(SoundId::HurtWight),
        idle: Call::new(SoundId::IdleWight),
        step: Call::new(SoundId::StepBoot),
        stride: 0.55,
    },
};

/// A cave spider the size of a dog, never alone. It will not stand and
/// trade blows: it circles a couple of tiles off, darts in to bite and
/// springs back out whether the bite lands or not, so it is struck as it
/// comes in or in the moment it is spent afterwards. One blow nearly does
/// for it. A nest is worth a little more than a skeleton.
const SPIDER: EnemyDef = EnemyDef {
    name: "Spider",
    rank: Rank::Ordinary,
    share: [0.04, 0.03, 0.18, 0.03],
    pack: Some(Pack { least: 2, most: 3 }),
    stats: EnemyStats {
        max_health: 24.0,
        damage: 11.0,
        speed: 2.1,
        radius: 0.2,
        reach: 0.35,
        windup: 0.28,
        recover: 0.7,
        notice: 8.0,
        half_arc: degrees(50.0),
        poise: 6.0,
        run: 3.2,
    },
    strikes: &[
        Strike {
            manner: Manner::Lunge,
            share: 0.3,
            damage: 1.2,
            windup: 1.4,
            recover: 1.2,
            arc: 0.8,
            carry: 0.7,
            then: None,
        },
        Strike {
            manner: Manner::Jab,
            share: 0.3,
            damage: 0.6,
            windup: 1.0,
            recover: 0.6,
            arc: 1.0,
            carry: 0.0,
            then: Some(Manner::Double),
        },
        Strike {
            manner: Manner::Double,
            share: 0.0,
            damage: 0.6,
            windup: 0.9,
            recover: 1.0,
            arc: 1.0,
            carry: 0.0,
            then: None,
        },
    ],
    charge: None,
    sidestep: None,
    burst: None,
    slam: None,
    spell: None,
    summons: None,
    guard: None,
    skirmish: Some(Skirmish {
        ring: 2.2,
        wait: 2.6,
        back: 1.5,
    }),
    lob: None,
    hook: None,
    blink: None,
    ambush: None,
    keen: None,
    burrow: None,
    breath: None,
    trophies: &[],
    wields: false,
    xp: growth::SPIDER_XP,
    pay: purse::SPIDER_PAY,
    luck: 1.0,
    rig: &models::SPIDER_RIG,
    sheds: Effect::Ichor,
    voice: Voice {
        hit: SoundId::HitFlesh,
        notice: SoundId::NoticeSpider,
        tell: Call::new(SoundId::TellSpider),
        death: SoundId::DeathSpider,
        swing: Call::new(SoundId::SwingLight).rate(0.96).gain(0.4),
        brace: SoundId::NoticeSpider,
        // Its feet, as it darts in and as it springs back out.
        rush: Call::new(SoundId::DartSpider),
        blade: None,
        crash: Call::new(SoundId::Crash).rate(1.2).gain(0.3),
        sidestep: Call::new(SoundId::DartSpider).rate(1.12).gain(0.85),
        hurt: Call::new(SoundId::HurtSpider),
        idle: Call::new(SoundId::IdleSpider),
        step: Call::new(SoundId::StepPatter).rate(1.12).gain(1.1),
        stride: 0.9,
    },
};

/// A small horned thing out of the fire. It keeps its distance, backs away
/// from a player who closes, and lobs fire over whatever stands between:
/// the gob comes down where the player stood and leaves that floor burning
/// for a while, for the pack as much as for the player. Run down, or shot
/// at, it blinks: gone from where it stood and out again behind their back,
/// laughing, with fire nearly ready. It cannot do that twice in a row, and
/// caught in between it does not last. Cornered it claws. (The blink was
/// Rumpos's idea.)
const IMP: EnemyDef = EnemyDef {
    name: "Imp",
    rank: Rank::Ordinary,
    share: [0.02, 0.02, 0.02, 0.16],
    pack: None,
    stats: EnemyStats {
        max_health: 30.0,
        damage: 15.0,
        speed: 1.9,
        radius: 0.22,
        reach: 0.35,
        windup: 0.35,
        recover: 0.7,
        notice: 9.0,
        half_arc: degrees(50.0),
        poise: 10.0,
        run: 2.2,
    },
    strikes: &[
        Strike {
            manner: Manner::Jab,
            share: 0.35,
            damage: 0.6,
            windup: 0.8,
            recover: 0.6,
            arc: 1.0,
            carry: 0.0,
            then: Some(Manner::Double),
        },
        Strike {
            manner: Manner::Double,
            share: 0.0,
            damage: 0.6,
            windup: 0.75,
            recover: 1.0,
            arc: 1.0,
            carry: 0.0,
            then: None,
        },
        Strike {
            manner: Manner::Sweep,
            share: 0.25,
            damage: 0.9,
            windup: 1.1,
            recover: 1.0,
            arc: 1.8,
            carry: 0.0,
            then: None,
        },
    ],
    charge: None,
    sidestep: None,
    burst: None,
    slam: None,
    spell: None,
    summons: None,
    guard: None,
    skirmish: None,
    lob: Some(Lob {
        nearest: 2.0,
        furthest: 7.5,
        aloof: true,
        windup: 0.8,
        flight: 0.85,
        radius: 0.75,
        damage: 1.0,
        burn: 0.5,
        lasts: 4.0,
        recover: 0.6,
        wait: 3.2,
        tell: Call::new(SoundId::GatherImp),
        sound: Call::new(SoundId::GobLands),
    }),
    hook: None,
    blink: Some(Blink {
        within: 1.8,
        windup: 0.25,
        least: 0.12,
        nearest: 3.5,
        furthest: 6.0,
        recover: 0.35,
        wait: 6.0,
        lob_after: 0.5,
        tell: Call::new(SoundId::DrawInImp),
        sound: Call::new(SoundId::TauntImp),
    }),
    ambush: None,
    keen: None,
    burrow: None,
    breath: None,
    trophies: &[],
    wields: false,
    xp: growth::IMP_XP,
    pay: purse::IMP_PAY,
    luck: 1.0,
    rig: &models::IMP_RIG,
    sheds: Effect::Char,
    voice: Voice {
        hit: SoundId::HitFlesh,
        notice: SoundId::NoticeImp,
        tell: Call::new(SoundId::TellImp),
        death: SoundId::DeathImp,
        swing: Call::new(SoundId::SwingLight).rate(0.98).gain(0.5),
        brace: SoundId::NoticeImp,
        rush: Call::new(SoundId::Rush).rate(1.2).gain(0.5),
        blade: None,
        crash: Call::new(SoundId::Crash).rate(1.2).gain(0.4),
        sidestep: Call::new(SoundId::Scrabble).rate(1.15).gain(0.7),
        hurt: Call::new(SoundId::HurtImp),
        idle: Call::new(SoundId::IdleImp),
        step: Call::new(SoundId::StepClaw).rate(1.15).gain(0.7),
        stride: 0.5,
    },
};

/// The turnkey. Close to he cuts with a cleaver, slow and heavy. At a
/// player who stands off he throws a hook on a chain: it is dodged, blocked
/// or parried as a blow is, and if it bites he hauls them across the floor
/// to his feet and into his cut. A hook that catches nothing leaves him
/// dragging the chain back in, and open.
const GAOLER: EnemyDef = EnemyDef {
    name: "Gaoler",
    rank: Rank::Ordinary,
    share: [0.10, 0.03, 0.02, 0.04],
    pack: None,
    stats: EnemyStats {
        max_health: 70.0,
        damage: 26.0,
        speed: 1.3,
        radius: 0.3,
        reach: 0.55,
        windup: 0.7,
        recover: 1.0,
        notice: 9.0,
        half_arc: degrees(55.0),
        poise: 28.0,
        run: 1.9,
    },
    strikes: &[
        Strike {
            manner: Manner::Crush,
            share: 0.25,
            damage: 1.4,
            windup: 1.35,
            recover: 1.35,
            arc: 0.7,
            carry: 0.0,
            then: None,
        },
        Strike {
            manner: Manner::Sweep,
            share: 0.3,
            damage: 0.8,
            windup: 1.05,
            recover: 1.0,
            arc: 1.7,
            carry: 0.0,
            then: None,
        },
    ],
    charge: None,
    sidestep: None,
    burst: None,
    slam: None,
    spell: None,
    summons: None,
    guard: None,
    skirmish: None,
    lob: None,
    hook: Some(Hook {
        nearest: 2.5,
        furthest: 6.5,
        windup: 0.85,
        speed: 11.0,
        damage: 0.35,
        drag: 7.0,
        recover: 1.5,
        wait: 7.0,
        tell: Call::new(SoundId::HookWhirl),
        sound: Call::new(SoundId::HookThrow),
    }),
    blink: None,
    ambush: None,
    keen: None,
    burrow: None,
    breath: None,
    trophies: &[],
    wields: false,
    xp: growth::GAOLER_XP,
    pay: purse::GAOLER_PAY,
    luck: 1.0,
    rig: &models::GAOLER_RIG,
    sheds: Effect::Blood,
    voice: Voice {
        hit: SoundId::HitFlesh,
        notice: SoundId::NoticeGaoler,
        tell: Call::new(SoundId::TellGaoler),
        death: SoundId::DeathGaoler,
        swing: Call::new(SoundId::SwingHeavy).rate(0.98).gain(0.8),
        brace: SoundId::NoticeGaoler,
        rush: Call::new(SoundId::Rush).rate(0.92).gain(0.8),
        blade: None,
        crash: Call::new(SoundId::Crash).rate(1.0).gain(0.8),
        sidestep: Call::new(SoundId::Scrabble).rate(0.9),
        hurt: Call::new(SoundId::HurtGaoler),
        idle: Call::new(SoundId::IdleGaoler),
        step: Call::new(SoundId::StepBoot).rate(0.94).gain(1.1),
        stride: 0.65,
    },
};

/// A chest that is not one. It stands where a chest might, and nothing gives
/// it away but that it breathes: it lets whoever wants what is in it come to
/// within reach of its teeth. Once up it is a thing on short legs that bounds
/// after them and bites, and it has swallowed enough over the years to be
/// worth the opening.
const MIMIC: EnemyDef = EnemyDef {
    name: "Mimic",
    rank: Rank::Ordinary,
    share: [0.04, 0.02, 0.02, 0.03],
    pack: None,
    stats: EnemyStats {
        max_health: 62.0,
        damage: 24.0,
        speed: 1.5,
        radius: 0.28,
        reach: 0.45,
        windup: 0.5,
        recover: 0.9,
        notice: 1.25,
        half_arc: degrees(55.0),
        poise: 26.0,
        run: 2.4,
    },
    strikes: &[
        Strike {
            manner: Manner::Lunge,
            share: 0.3,
            damage: 1.2,
            windup: 1.3,
            recover: 1.35,
            arc: 0.6,
            carry: 1.0,
            then: None,
        },
        Strike {
            manner: Manner::Jab,
            share: 0.3,
            damage: 0.6,
            windup: 0.75,
            recover: 0.6,
            arc: 1.0,
            carry: 0.0,
            then: Some(Manner::Double),
        },
        Strike {
            manner: Manner::Double,
            share: 0.0,
            damage: 0.65,
            windup: 0.7,
            recover: 1.1,
            arc: 1.0,
            carry: 0.0,
            then: None,
        },
    ],
    charge: None,
    sidestep: None,
    burst: None,
    slam: None,
    spell: None,
    summons: None,
    guard: None,
    skirmish: None,
    lob: None,
    hook: None,
    blink: None,
    ambush: Some(Ambush { damage: 1.4 }),
    keen: None,
    burrow: None,
    breath: None,
    trophies: &[],
    wields: false,
    xp: growth::MIMIC_XP,
    pay: purse::MIMIC_PAY,
    luck: 2.0,
    rig: &models::MIMIC_RIG,
    sheds: Effect::Splinter,
    voice: Voice {
        hit: SoundId::HitFlesh,
        notice: SoundId::NoticeMimic,
        tell: Call::new(SoundId::TellMimic),
        death: SoundId::DeathMimic,
        swing: Call::new(SoundId::SwingLight).rate(0.8).gain(0.7),
        brace: SoundId::NoticeMimic,
        rush: Call::new(SoundId::Rush),
        blade: None,
        crash: Call::new(SoundId::Crash),
        sidestep: Call::new(SoundId::Scrabble),
        hurt: Call::new(SoundId::HurtMimic),
        idle: Call::new(SoundId::IdleMimic),
        step: Call::new(SoundId::StepClaw).rate(0.9),
        stride: 0.55,
    },
};

/// Whoever wept over the Crypt's dead has not stopped. She does not fight if
/// there is anyone to fight for her: she hangs back behind the pack and keens,
/// and what hears it mends and comes on faster. She is slight, and a blow
/// that staggers her stops it, so she is the one to reach first. Left alone she
/// comes on with her nails.
const MOURNER: EnemyDef = EnemyDef {
    name: "Mourner",
    rank: Rank::Ordinary,
    share: [0.03, 0.13, 0.02, 0.04],
    pack: None,
    stats: EnemyStats {
        max_health: 44.0,
        damage: 15.0,
        speed: 1.4,
        radius: 0.24,
        reach: 0.45,
        windup: 0.5,
        recover: 0.9,
        notice: 9.0,
        half_arc: degrees(50.0),
        poise: 12.0,
        run: 2.0,
    },
    strikes: &[
        Strike {
            manner: Manner::Jab,
            share: 0.35,
            damage: 0.6,
            windup: 0.8,
            recover: 0.6,
            arc: 1.0,
            carry: 0.0,
            then: Some(Manner::Double),
        },
        Strike {
            manner: Manner::Double,
            share: 0.0,
            damage: 0.65,
            windup: 0.7,
            recover: 1.1,
            arc: 1.0,
            carry: 0.0,
            then: None,
        },
        Strike {
            manner: Manner::Lunge,
            share: 0.25,
            damage: 1.2,
            windup: 1.3,
            recover: 1.3,
            arc: 0.7,
            carry: 0.8,
            then: None,
        },
    ],
    charge: None,
    sidestep: None,
    burst: None,
    slam: None,
    spell: None,
    summons: None,
    guard: None,
    skirmish: None,
    lob: None,
    hook: None,
    blink: None,
    ambush: None,
    keen: Some(Keen {
        radius: 6.0,
        windup: 1.4,
        mend: 0.25,
        haste: 1.25,
        lasts: 5.0,
        recover: 0.8,
        wait: 7.0,
        tell: Call::new(SoundId::KeenMourner),
        sound: Call::new(SoundId::KeenLoosed),
    }),
    burrow: None,
    breath: None,
    trophies: &[],
    wields: false,
    xp: growth::MOURNER_XP,
    pay: purse::MOURNER_PAY,
    luck: 1.0,
    rig: &models::MOURNER_RIG,
    sheds: Effect::Bone,
    voice: Voice {
        hit: SoundId::HitBone,
        notice: SoundId::NoticeMourner,
        tell: Call::new(SoundId::TellMourner),
        death: SoundId::DeathMourner,
        swing: Call::new(SoundId::SwingLight).rate(0.94).gain(0.6),
        brace: SoundId::NoticeMourner,
        rush: Call::new(SoundId::Rush),
        blade: None,
        crash: Call::new(SoundId::Crash),
        sidestep: Call::new(SoundId::Scrabble),
        hurt: Call::new(SoundId::HurtMourner),
        idle: Call::new(SoundId::IdleMourner),
        step: Call::new(SoundId::StepBone).rate(0.8).gain(0.5),
        stride: 0.6,
    },
};

/// What made the smaller holes in the Caves, as thick as a man and as long. It
/// is slow over the floor and quick under it: from across a room it goes down,
/// follows the player's feet, and comes up where they stand. The stone works
/// before it does, and it lies in the open a good while after, which is when it
/// is killed.
const GRUB: EnemyDef = EnemyDef {
    name: "Grub",
    rank: Rank::Ordinary,
    share: [0.02, 0.02, 0.14, 0.04],
    pack: None,
    stats: EnemyStats {
        max_health: 64.0,
        damage: 22.0,
        speed: 1.1,
        radius: 0.3,
        reach: 0.5,
        windup: 0.55,
        recover: 0.9,
        notice: 8.0,
        half_arc: degrees(50.0),
        poise: 24.0,
        run: 1.6,
    },
    strikes: &[
        Strike {
            manner: Manner::Lunge,
            share: 0.3,
            damage: 1.2,
            windup: 1.3,
            recover: 1.3,
            arc: 0.6,
            carry: 0.6,
            then: None,
        },
        Strike {
            manner: Manner::Sweep,
            share: 0.3,
            damage: 0.8,
            windup: 1.05,
            recover: 1.0,
            arc: 2.2,
            carry: 0.0,
            then: None,
        },
    ],
    charge: None,
    sidestep: None,
    burst: None,
    slam: None,
    spell: None,
    summons: None,
    guard: None,
    skirmish: None,
    lob: None,
    hook: None,
    blink: None,
    ambush: None,
    keen: None,
    burrow: Some(Burrow {
        nearest: 1.8,
        furthest: 8.0,
        windup: 0.6,
        speed: 3.4,
        longest: 2.5,
        warning: 0.7,
        radius: 0.8,
        damage: 1.25,
        recover: 1.4,
        wait: 5.0,
        dive: Call::new(SoundId::DiveGrub),
        tell: Call::new(SoundId::RumbleGrub),
        sound: Call::new(SoundId::EruptGrub),
    }),
    breath: None,
    trophies: &[],
    wields: false,
    xp: growth::GRUB_XP,
    pay: purse::GRUB_PAY,
    luck: 1.0,
    rig: &models::GRUB_RIG,
    sheds: Effect::Ichor,
    voice: Voice {
        hit: SoundId::HitFlesh,
        notice: SoundId::NoticeGrub,
        tell: Call::new(SoundId::TellGrub),
        death: SoundId::DeathGrub,
        swing: Call::new(SoundId::SwingHeavy).rate(0.99).gain(0.7),
        brace: SoundId::NoticeGrub,
        rush: Call::new(SoundId::Rush),
        blade: None,
        crash: Call::new(SoundId::Crash),
        sidestep: Call::new(SoundId::Scrabble),
        hurt: Call::new(SoundId::HurtGrub),
        idle: Call::new(SoundId::IdleGrub),
        step: Call::new(SoundId::Scrabble).rate(0.8).gain(0.4),
        stride: 0.5,
    },
};

/// A furnace somebody gave arms and legs, still stoked. It comes on at a walk
/// and never stops: at a player who stands off it throws what it rakes out of
/// its own belly, and close to it brings both fists down, and the floor round it
/// is alight for a while after. No fire harms it.
const SLAG_GOLEM: EnemyDef = EnemyDef {
    name: "Slag Golem",
    rank: Rank::SubBoss,
    share: [0.0, 0.0, 0.0, 1.0],
    pack: None,
    stats: EnemyStats {
        max_health: 680.0,
        damage: 45.0,
        speed: 1.0,
        radius: 0.42,
        reach: 0.75,
        windup: 0.95,
        recover: 1.2,
        notice: 10.0,
        half_arc: degrees(70.0),
        poise: 130.0,
        run: 1.7,
    },
    strikes: &[
        Strike {
            manner: Manner::Sweep,
            share: 0.3,
            damage: 0.9,
            windup: 1.0,
            recover: 1.0,
            arc: 1.6,
            carry: 0.0,
            then: None,
        },
        Strike {
            manner: Manner::Jab,
            share: 0.3,
            damage: 0.5,
            windup: 0.6,
            recover: 0.5,
            arc: 0.7,
            carry: 0.0,
            then: Some(Manner::Crush),
        },
        Strike {
            manner: Manner::Crush,
            share: 0.0,
            damage: 1.1,
            windup: 1.0,
            recover: 1.3,
            arc: 0.7,
            carry: 0.0,
            then: None,
        },
    ],
    charge: None,
    sidestep: None,
    burst: None,
    slam: Some(Slam {
        windup: 1.15,
        radius: 2.0,
        damage: 1.1,
        recover: 1.5,
        wait: 7.0,
        embers: Some(Embers {
            radius: 1.6,
            burn: 0.25,
            lasts: 3.5,
        }),
        tell: Call::new(SoundId::HeaveGolem),
        sound: Call::new(SoundId::Slam).rate(0.92),
    }),
    spell: None,
    summons: None,
    guard: None,
    skirmish: None,
    lob: Some(Lob {
        nearest: 2.6,
        furthest: 8.0,
        aloof: false,
        windup: 1.0,
        flight: 0.9,
        radius: 0.8,
        damage: 0.8,
        burn: 0.25,
        lasts: 4.0,
        recover: 0.8,
        wait: 4.5,
        tell: Call::new(SoundId::StokeGolem),
        sound: Call::new(SoundId::GobLands).rate(0.88),
    }),
    hook: None,
    blink: None,
    ambush: None,
    keen: None,
    burrow: None,
    breath: None,
    trophies: &[],
    wields: false,
    xp: growth::SUB_BOSS_XP,
    pay: purse::SUB_BOSS_PAY,
    luck: 4.0,
    rig: &models::SLAG_GOLEM_RIG,
    sheds: Effect::Spark,
    voice: Voice {
        hit: SoundId::HitArmour,
        notice: SoundId::NoticeGolem,
        tell: Call::new(SoundId::TellGolem),
        death: SoundId::DeathGolem,
        swing: Call::new(SoundId::SwingHeavy).rate(0.82),
        brace: SoundId::NoticeGolem,
        rush: Call::new(SoundId::Rush),
        blade: None,
        crash: Call::new(SoundId::Crash),
        sidestep: Call::new(SoundId::Scrabble),
        hurt: Call::new(SoundId::HurtGolem),
        idle: Call::new(SoundId::IdleGolem),
        step: Call::new(SoundId::StepGiant).rate(0.95),
        stride: 0.7,
    },
};

/// What the Burning Deep burns round: a wyvern, on two legs and the knuckles
/// of its wings. It draws breath, and then for a second and a half pours fire
/// over a third of the room, turning after the player no faster than they can
/// walk round it. From further off it swoops, and twice as it fails it has imps
/// up out of the fire. No fire harms it.
const CINDER_DRAKE: EnemyDef = EnemyDef {
    name: "Cinder Drake",
    rank: Rank::Boss,
    share: [0.0, 0.0, 0.0, 1.0],
    pack: None,
    stats: EnemyStats {
        max_health: 1450.0,
        damage: 56.0,
        speed: 1.5,
        radius: 0.45,
        reach: 0.85,
        windup: 0.7,
        recover: 0.95,
        notice: 12.0,
        half_arc: degrees(75.0),
        poise: 145.0,
        run: 2.3,
    },
    strikes: &[
        Strike {
            manner: Manner::Sweep,
            share: 0.25,
            damage: 0.85,
            windup: 1.2,
            recover: 1.1,
            arc: 2.4,
            carry: 0.0,
            then: None,
        },
        Strike {
            manner: Manner::Jab,
            share: 0.25,
            damage: 0.55,
            windup: 0.75,
            recover: 0.6,
            arc: 1.0,
            carry: 0.0,
            then: Some(Manner::Double),
        },
        Strike {
            manner: Manner::Double,
            share: 0.0,
            damage: 0.65,
            windup: 0.7,
            recover: 1.1,
            arc: 1.0,
            carry: 0.0,
            then: None,
        },
        Strike {
            manner: Manner::Lunge,
            share: 0.2,
            damage: 1.15,
            windup: 1.2,
            recover: 1.25,
            arc: 0.5,
            carry: 0.9,
            then: None,
        },
    ],
    charge: Some(Charge {
        nearest: 3.4,
        furthest: 8.5,
        brace: 0.75,
        speed: 8.5,
        distance: 9.5,
        damage: 1.2,
        recover: 1.1,
        wait: 7.0,
        crash: 1.2,
    }),
    sidestep: None,
    burst: None,
    slam: None,
    spell: None,
    summons: Some(Summons {
        kind: EnemyKind::Imp,
        count: 2,
        at: &[0.66, 0.33],
        windup: 1.2,
        recover: 0.6,
        tell: Call::new(SoundId::CallDrake),
        sound: Call::new(SoundId::GobLands),
    }),
    guard: None,
    skirmish: None,
    lob: None,
    hook: None,
    blink: None,
    ambush: None,
    keen: None,
    burrow: None,
    breath: Some(Breath {
        nearest: 0.9,
        furthest: 4.0,
        windup: 0.9,
        lasts: 1.6,
        reach: 4.4,
        half_arc: degrees(22.0),
        turn: degrees(28.0),
        burn: 0.22,
        recover: 1.2,
        wait: 6.5,
        tell: Call::new(SoundId::InhaleDrake),
        sound: Call::new(SoundId::BreathDrake),
    }),
    trophies: &["Horn", "Tooth", "Jaw", "Hide", "Heart", "Severed Claw"],
    wields: false,
    xp: growth::BOSS_XP,
    pay: purse::BOSS_PAY,
    luck: 5.0,
    rig: &models::CINDER_DRAKE_RIG,
    sheds: Effect::Blood,
    voice: Voice {
        hit: SoundId::HitFlesh,
        notice: SoundId::NoticeDrake,
        tell: Call::new(SoundId::TellDrake),
        death: SoundId::DeathDrake,
        swing: Call::new(SoundId::SwingHeavy).rate(0.86),
        brace: SoundId::BraceDrake,
        rush: Call::new(SoundId::Rush).rate(0.82),
        blade: None,
        crash: Call::new(SoundId::Crash).rate(0.9),
        sidestep: Call::new(SoundId::Scrabble),
        hurt: Call::new(SoundId::HurtDrake),
        idle: Call::new(SoundId::IdleDrake),
        step: Call::new(SoundId::StepGiant).rate(0.98).gain(1.1),
        stride: 0.8,
    },
};

impl EnemyKind {
    /// Whether it is one of the dead, up and about: they take a Skeleton for
    /// one of their own.
    pub fn is_undead(self) -> bool {
        matches!(
            self,
            EnemyKind::Skeleton
                | EnemyKind::Ghoul
                | EnemyKind::Bloat
                | EnemyKind::TombGuardian
                | EnemyKind::BoneAbbot
                | EnemyKind::Wight
                | EnemyKind::Mourner
        )
    }

    /// Whether no fire harms it: it comes of the fire itself.
    pub fn is_fireproof(self) -> bool {
        matches!(
            self,
            EnemyKind::Imp | EnemyKind::SlagGolem | EnemyKind::CinderDrake
        )
    }

    /// Every kind, in the order they are declared.
    pub const ALL: [EnemyKind; 19] = [
        EnemyKind::Skeleton,
        EnemyKind::Rat,
        EnemyKind::Ghoul,
        EnemyKind::Bloat,
        EnemyKind::Brute,
        EnemyKind::Lord,
        EnemyKind::TombGuardian,
        EnemyKind::BoneAbbot,
        EnemyKind::Broodmother,
        EnemyKind::CaveTroll,
        EnemyKind::Wight,
        EnemyKind::Spider,
        EnemyKind::Imp,
        EnemyKind::Gaoler,
        EnemyKind::Mimic,
        EnemyKind::Mourner,
        EnemyKind::Grub,
        EnemyKind::SlagGolem,
        EnemyKind::CinderDrake,
    ];

    /// The kind's row.
    pub const fn def(self) -> &'static EnemyDef {
        match self {
            EnemyKind::Skeleton => &SKELETON,
            EnemyKind::Rat => &RAT,
            EnemyKind::Ghoul => &GHOUL,
            EnemyKind::Bloat => &BLOAT,
            EnemyKind::Brute => &BRUTE,
            EnemyKind::Lord => &LORD,
            EnemyKind::TombGuardian => &TOMB_GUARDIAN,
            EnemyKind::BoneAbbot => &BONE_ABBOT,
            EnemyKind::Broodmother => &BROODMOTHER,
            EnemyKind::CaveTroll => &CAVE_TROLL,
            EnemyKind::Wight => &WIGHT,
            EnemyKind::Spider => &SPIDER,
            EnemyKind::Imp => &IMP,
            EnemyKind::Gaoler => &GAOLER,
            EnemyKind::Mimic => &MIMIC,
            EnemyKind::Mourner => &MOURNER,
            EnemyKind::Grub => &GRUB,
            EnemyKind::SlagGolem => &SLAG_GOLEM,
            EnemyKind::CinderDrake => &CINDER_DRAKE,
        }
    }

    /// Where it comes in [`EnemyKind::ALL`].
    pub const fn index(self) -> usize {
        self as usize
    }

    /// Stats on the first floor, before depth and elite scaling.
    pub fn base(self) -> EnemyStats {
        self.def().stats
    }

    /// Sub-bosses and bosses: too heavy to knock back or stagger.
    pub fn is_boss_tier(self) -> bool {
        self.def().rank != Rank::Ordinary
    }

    /// A layer's boss.
    pub fn is_boss(self) -> bool {
        self.def().rank == Rank::Boss
    }

    /// Whether this kind picks weapons up and fights with them.
    pub fn can_wield(self) -> bool {
        self.def().wields
    }

    /// The rush this kind makes at a player standing off from it, if it has
    /// one.
    pub fn charge(self) -> Option<Charge> {
        self.def().charge
    }

    /// Seconds between the springs aside this kind makes from the player's
    /// shots (see [`crate::combat::SIDESTEP`]), if it is nimble enough to
    /// make them.
    pub fn sidestep(self) -> Option<f32> {
        self.def().sidestep
    }

    /// How this kind bursts once it is slain, if it does.
    pub fn burst(self) -> Option<Burst> {
        self.def().burst
    }

    pub fn slam(self) -> Option<Slam> {
        self.def().slam
    }

    pub fn spell(self) -> Option<Spell> {
        self.def().spell
    }

    pub fn summons(self) -> Option<Summons> {
        self.def().summons
    }

    /// The shield this kind carries before it, if it has one.
    pub fn guard(self) -> Option<Guard> {
        self.def().guard
    }

    /// How this kind circles, darts in and springs back, if it does.
    pub fn skirmish(self) -> Option<Skirmish> {
        self.def().skirmish
    }

    pub fn lob(self) -> Option<Lob> {
        self.def().lob
    }

    pub fn hook(self) -> Option<Hook> {
        self.def().hook
    }

    /// How this kind blinks out from under whoever closes with it, if it
    /// does.
    pub fn blink(self) -> Option<Blink> {
        self.def().blink
    }

    pub fn ambush(self) -> Option<Ambush> {
        self.def().ambush
    }

    pub fn keen(self) -> Option<Keen> {
        self.def().keen
    }

    pub fn burrow(self) -> Option<Burrow> {
        self.def().burrow
    }

    pub fn breath(self) -> Option<Breath> {
        self.def().breath
    }

    /// Seconds this kind works up to `feat` for, if it has it.
    pub fn feat_windup(self, feat: Feat) -> Option<f32> {
        match feat {
            Feat::Slam => self.slam().map(|s| s.windup),
            Feat::Spell => self.spell().map(|s| s.windup),
            Feat::Summons => self.summons().map(|s| s.windup),
            Feat::Lob => self.lob().map(|l| l.windup),
            Feat::Hook => self.hook().map(|h| h.windup),
            Feat::Blink => self.blink().map(|b| b.windup),
            Feat::Keen => self.keen().map(|k| k.windup),
            Feat::Dive => self.burrow().map(|b| b.windup),
            Feat::Erupt => self.burrow().map(|b| b.warning),
            Feat::Breath => self.breath().map(|b| b.windup),
        }
    }

    /// Seconds this kind is spent after `feat`, if it has it.
    pub fn feat_recover(self, feat: Feat) -> Option<f32> {
        match feat {
            Feat::Slam => self.slam().map(|s| s.recover),
            Feat::Spell => self.spell().map(|s| s.recover),
            Feat::Summons => self.summons().map(|s| s.recover),
            Feat::Lob => self.lob().map(|l| l.recover),
            Feat::Hook => self.hook().map(|h| h.recover),
            Feat::Blink => self.blink().map(|b| b.recover),
            Feat::Keen => self.keen().map(|k| k.recover),
            // It is under the floor, and spent once it is up again.
            Feat::Dive => None,
            Feat::Erupt => self.burrow().map(|b| b.recover),
            Feat::Breath => self.breath().map(|b| b.recover),
        }
    }

    /// What slaying one counts for wherever kills are counted alike
    /// whatever fell (what loot, traits and enchants give for one): 1, or
    /// for a kind that comes in packs its share of a pack, so that a whole
    /// pack counts about as one enemy. An elite always counts whole: a pack
    /// has at most one.
    pub fn kill_share(self, elite: bool) -> f32 {
        match self.def().pack {
            Some(pack) if !elite => pack.share(),
            _ => 1.0,
        }
    }

    /// Whether the slaying of the one with this `loot_seed` is the one of
    /// its pack's that counts, where kills are counted in whole numbers:
    /// always for a kind that comes alone, else as often as its
    /// [`EnemyKind::kill_share`] says. The same enemy always counts or
    /// never does.
    pub fn kill_counts(self, elite: bool, loot_seed: u64) -> bool {
        let share = self.kill_share(elite);
        share >= 1.0 || Rng::for_floor(loot_seed, 0, COUNT_SALT).chance(share)
    }
}

/// Names the stream [`EnemyKind::kill_counts`] rolls from, apart from the
/// enemy's loot and coin.
const COUNT_SALT: u64 = 0xC0_1175;

/// The kind that stands in where a floor has `rank` to put and it must be
/// one enemy alone: the first of the rank that does not come in packs.
pub fn loner(rank: Rank) -> EnemyKind {
    EnemyKind::ALL
        .into_iter()
        .find(|kind| kind.def().rank == rank && kind.def().pack.is_none())
        .expect("every rank has a kind that comes alone")
}

/// The kind a floor in `stratum` puts where it wants an enemy of `rank`.
/// Only kinds with a share of that place come into it. Where there is one,
/// that one, and nothing is rolled. Where there are several, one roll picks
/// between them by their [`EnemyDef::share`]s, counted from the last listed
/// back to the first, which takes what is left. It is one draw however many
/// kinds there are, so a new kind changes which enemy stands in a place and
/// nothing else about a seed's floors.
pub fn spawn(rank: Rank, stratum: Stratum, rng: &mut Rng) -> EnemyKind {
    let share = |kind: EnemyKind| kind.def().share[stratum as usize];
    let mut of_rank = EnemyKind::ALL
        .into_iter()
        .filter(|&kind| kind.def().rank == rank && share(kind) > 0.0);
    let first = of_rank
        .next()
        .expect("every rank has a kind in every stratum");
    let rest: Vec<EnemyKind> = of_rank.collect();
    if rest.is_empty() {
        return first;
    }
    let roll = rng.unit();
    let mut below = 0.0;
    for kind in rest.into_iter().rev() {
        below += share(kind);
        if roll < below {
            return kind;
        }
    }
    first
}

/// The kind of `rank` met most on the floor at `depth`: for a sub-boss or a
/// boss, the one that reigns in that layer.
pub fn reigning(rank: Rank, depth: u32) -> EnemyKind {
    let share = |kind: &EnemyKind| kind.def().share[Stratum::at(depth) as usize];
    EnemyKind::ALL
        .into_iter()
        .filter(|kind| kind.def().rank == rank)
        .max_by(|a, b| share(a).total_cmp(&share(b)))
        .expect("every rank has a kind")
}

#[cfg(test)]
mod tests {
    use super::*;

    const RANKS: [Rank; 3] = [Rank::Ordinary, Rank::SubBoss, Rank::Boss];

    #[test]
    fn every_kind_is_listed_once_in_the_order_it_is_declared() {
        // Counted by a match with no catch-all, so that a kind added to the
        // enum and not to the list fails here before it fails anywhere.
        let count = |kind: EnemyKind| match kind {
            EnemyKind::Skeleton
            | EnemyKind::Rat
            | EnemyKind::Ghoul
            | EnemyKind::Bloat
            | EnemyKind::Brute
            | EnemyKind::Lord
            | EnemyKind::TombGuardian
            | EnemyKind::BoneAbbot
            | EnemyKind::Broodmother
            | EnemyKind::CaveTroll
            | EnemyKind::Wight
            | EnemyKind::Spider
            | EnemyKind::Imp
            | EnemyKind::Gaoler
            | EnemyKind::Mimic
            | EnemyKind::Mourner
            | EnemyKind::Grub
            | EnemyKind::SlagGolem
            | EnemyKind::CinderDrake => 19,
        };
        assert_eq!(EnemyKind::ALL.len(), count(EnemyKind::ALL[0]));
        for (i, kind) in EnemyKind::ALL.into_iter().enumerate() {
            assert_eq!(kind.index(), i, "{kind:?}");
        }
    }

    #[test]
    fn every_kind_has_a_name_of_its_own_and_numbers_that_make_sense() {
        for kind in EnemyKind::ALL {
            let def = kind.def();
            assert!(!def.name.is_empty(), "{kind:?}");
            let named = EnemyKind::ALL
                .into_iter()
                .filter(|k| k.def().name == def.name)
                .count();
            assert_eq!(named, 1, "{kind:?} shares its name");
            assert!(
                def.stats.max_health > 0.0 && def.stats.damage > 0.0,
                "{kind:?}"
            );
            assert!(
                def.stats.run >= def.stats.speed,
                "{kind:?} runs slower than it walks"
            );
            assert!(def.xp > 0 && def.luck >= 1.0, "{kind:?}");
            let everywhere = def.rank == Rank::Ordinary;
            assert!(
                def.share.iter().all(|&s| (0.0..=1.0).contains(&s))
                    && def.share.iter().any(|&s| s > 0.0)
                    && (!everywhere || def.share.iter().all(|&s| s > 0.0)),
                "{kind:?}"
            );
            // Only a boss leaves a trophy.
            assert_eq!(!def.trophies.is_empty(), def.rank == Rank::Boss, "{kind:?}");
            if let Some(slam) = def.slam {
                // Time to walk clear of it from a sword's reach away.
                assert!(slam.radius > def.stats.radius + def.stats.reach, "{kind:?}");
                assert!(1.0 + 1.6 * slam.windup > slam.radius, "{kind:?}");
                assert!(slam.damage > 0.0 && slam.wait > slam.recover, "{kind:?}");
            }
            if let Some(spell) = def.spell {
                assert!(spell.bolts > 0 && spell.windup >= 0.5, "{kind:?}");
                assert!(spell.nearest < spell.furthest, "{kind:?}");
                // Two of the fan never reach the player together.
                let apart = 2.0 * spell.nearest * (spell.spread / 2.0).sin();
                let body = crate::player::RADIUS + crate::combat::SHOT_RADIUS;
                assert!(apart > 0.5 * body, "{kind:?}: {apart}");
            }
            if let Some(summons) = def.summons {
                assert!(summons.count > 0 && summons.windup >= 0.8, "{kind:?}");
                assert!(summons.at.iter().all(|&s| s > 0.0 && s < 1.0), "{kind:?}");
                assert!(summons.at.is_sorted_by(|a, b| a > b), "{kind:?}");
                // What is called up calls nothing up in its turn.
                let called = summons.kind.def();
                assert!(called.summons.is_none() && called.rank == Rank::Ordinary);
            }
            if let Some(burst) = def.burst {
                // Time to see it coming, and further than its own body.
                assert!(burst.fuse >= 0.4, "{kind:?}");
                assert!(burst.radius > def.stats.radius * 1.5, "{kind:?}");
                assert!(burst.damage > 0.0 && burst.impact >= 0.0, "{kind:?}");
                assert!(burst.edge > 0.0 && burst.edge <= 1.0, "{kind:?}");
            }
            if let Some(guard) = def.guard {
                // It covers its front and no more, and is never a wall: a
                // little of every blow gets through, and it can be broken.
                assert!(guard.half_arc > 0.5 && guard.half_arc < 1.4, "{kind:?}");
                assert!(guard.through > 0.0 && guard.through < 0.5, "{kind:?}");
                assert!(guard.impact > 0.0 && def.stats.poise < 60.0, "{kind:?}");
                // Broken, it is open for longer than a stagger, and long
                // enough for a heavy blow to be brought round.
                assert!(guard.broken > 0.9, "{kind:?}");
                // It turns to face whoever it is after only at a walk.
                assert!(def.charge.is_none() && def.sidestep.is_none(), "{kind:?}");
            }
            if let Some(skirmish) = def.skirmish {
                let touching = def.stats.radius + crate::player::RADIUS;
                // It circles well out of a sword's reach, and its spring
                // back carries it most of the way out there again.
                assert!(skirmish.ring > touching + 1.2, "{kind:?}");
                assert!(touching + skirmish.back > 0.8 * skirmish.ring, "{kind:?}");
                assert!(skirmish.back <= skirmish.ring, "{kind:?}");
                // It darts faster than it circles, and is spent after long
                // enough to be reached: a sprint covers the spring back.
                assert!(def.stats.run > 1.2 * def.stats.speed, "{kind:?}");
                assert!(def.stats.recover * 2.6 > skirmish.back, "{kind:?}");
                assert!(skirmish.wait > 2.0 * def.stats.recover, "{kind:?}");
                assert!(def.charge.is_none() && !def.wields, "{kind:?}");
            }
            if let Some(lob) = def.lob {
                assert!(lob.nearest < lob.furthest, "{kind:?}");
                assert!(lob.furthest <= def.stats.notice, "{kind:?}");
                assert!(lob.windup >= 0.5 && lob.flight >= 0.6, "{kind:?}");
                // From the middle of where it will land, a walk gets clear
                // between its aim locking and its landing.
                let warned = lob.flight + (1.0 - crate::combat::AIMING) * lob.windup;
                assert!(
                    lob.radius + crate::player::RADIUS < 1.6 * warned,
                    "{kind:?}"
                );
                assert!(lob.damage > 0.0 && lob.burn > 0.0, "{kind:?}");
                // Standing in it for all it lasts costs more than its
                // landing does, and one thrower keeps one patch alight.
                let beats = lob.lasts / crate::combat::BLAZE_BEAT - 1.0;
                assert!(beats * lob.burn > lob.damage, "{kind:?}");
                assert!(lob.lasts < lob.wait + lob.windup + lob.flight, "{kind:?}");
                assert!(lob.wait > lob.recover, "{kind:?}");
                // It can be run down: a sprint is faster than it backs off.
                assert!(def.stats.speed < 2.6, "{kind:?}");
            }
            if let Some(hook) = def.hook {
                assert!(hook.nearest < hook.furthest, "{kind:?}");
                assert!(hook.furthest <= def.stats.notice, "{kind:?}");
                assert!(hook.windup >= 0.6, "{kind:?}");
                // Thrown from as near as it ever is, a walk aside from the
                // moment its aim locks takes the player out of its path.
                let warned =
                    (1.0 - crate::combat::AIMING) * hook.windup + hook.nearest / hook.speed;
                let aside = crate::player::RADIUS + crate::combat::SHOT_RADIUS;
                assert!(1.6 * warned > aside, "{kind:?}: {warned}");
                // The bite is the least of it, and no feet outrun the haul.
                assert!(hook.damage > 0.0 && hook.damage < 0.6, "{kind:?}");
                assert!(hook.drag > 2.0 * 2.6, "{kind:?}");
                // A miss is a real opening, and it is not thrown at once
                // again.
                assert!(hook.recover >= 1.2, "{kind:?}");
                assert!(hook.wait > 2.0 * (hook.windup + hook.recover), "{kind:?}");
            }
            // One trick to a kind, among the ordinary ones.
            if def.rank == Rank::Ordinary {
                let tricks = [
                    def.charge.is_some(),
                    def.burst.is_some(),
                    def.guard.is_some(),
                    def.skirmish.is_some(),
                    def.lob.is_some(),
                    def.hook.is_some(),
                    def.ambush.is_some(),
                    def.keen.is_some(),
                    def.burrow.is_some(),
                ];
                assert!(tricks.iter().filter(|&&t| t).count() <= 1, "{kind:?}");
            }
            assert_eq!(kind.is_boss_tier(), def.rank != Rank::Ordinary, "{kind:?}");
            assert_eq!(kind.is_boss(), def.rank == Rank::Boss, "{kind:?}");
        }
    }

    #[test]
    fn every_kind_s_body_and_voice_are_ones_the_game_has() {
        for kind in EnemyKind::ALL {
            let def = kind.def();
            assert!(
                models::Model::ALL.contains(&def.rig.model),
                "{kind:?}: its model is not listed"
            );
            let bodies = EnemyKind::ALL
                .into_iter()
                .filter(|k| k.def().rig.model == def.rig.model)
                .count();
            assert_eq!(bodies, 1, "{kind:?} shares its body");
            let v = def.voice;
            assert!(v.stride > 0.2, "{kind:?}");
            let calls = [
                v.tell, v.swing, v.rush, v.crash, v.sidestep, v.hurt, v.step, v.idle,
            ];
            let burst = def.burst.map(|burst| burst.sound);
            let feats: Vec<Call> = [
                def.slam.map(|s| s.tell),
                def.slam.map(|s| s.sound),
                def.spell.map(|s| s.tell),
                def.summons.map(|s| s.tell),
                def.summons.map(|s| s.sound),
                def.guard.map(|g| g.sound),
                def.lob.map(|l| l.tell),
                def.lob.map(|l| l.sound),
                def.hook.map(|h| h.tell),
                def.hook.map(|h| h.sound),
                def.keen.map(|k| k.tell),
                def.keen.map(|k| k.sound),
                def.burrow.map(|b| b.dive),
                def.burrow.map(|b| b.tell),
                def.burrow.map(|b| b.sound),
                def.breath.map(|b| b.tell),
                def.breath.map(|b| b.sound),
            ]
            .into_iter()
            .flatten()
            .collect();
            let ids = [v.hit, v.notice, v.death, v.brace]
                .into_iter()
                .chain(calls.into_iter().chain(v.blade).chain(burst).map(|c| c.id))
                .chain(feats.iter().map(|c| c.id));
            for id in ids {
                assert_eq!(
                    SoundId::ALL.get(id.index()),
                    Some(&id),
                    "{kind:?}: {id:?} is not listed where it is declared"
                );
            }
            // A cue of each: one outside what a voice may be played at
            // fails as it is made.
            for call in calls.into_iter().chain(v.blade).chain(burst).chain(feats) {
                assert!(call.gain > 0.0, "{kind:?}: {:?}", call.id);
                let _ = call.cue();
            }
        }
    }

    #[test]
    fn every_rank_has_a_kind_and_its_shares_add_up_to_the_whole() {
        for (rank, stratum) in RANKS.into_iter().flat_map(|r| Stratum::ALL.map(|s| (r, s))) {
            let total: f32 = EnemyKind::ALL
                .into_iter()
                .filter(|k| k.def().rank == rank)
                .map(|k| k.def().share[stratum as usize])
                .sum();
            assert!((total - 1.0).abs() < 1e-4, "{rank:?} {stratum:?}: {total}");
        }
    }

    #[test]
    fn a_rank_with_one_kind_rolls_nothing_and_the_ordinary_kinds_share_one_draw() {
        for seed in 0..64 {
            let mut rng = Rng::new(seed);
            let untouched = rng.clone();
            assert_eq!(
                spawn(Rank::SubBoss, Stratum::Cellars, &mut rng),
                EnemyKind::Brute
            );
            assert_eq!(
                spawn(Rank::Boss, Stratum::Cellars, &mut rng),
                EnemyKind::Lord
            );
            assert_eq!(rng, untouched, "a lone kind is not rolled for");

            // One draw, as when there were two kinds, from the last listed
            // back to the first, which has what is left.
            let mut was = untouched.clone();
            let expected = match was.unit() {
                roll if roll < 0.02 => EnemyKind::Grub,
                roll if roll < 0.05 => EnemyKind::Mourner,
                roll if roll < 0.09 => EnemyKind::Mimic,
                roll if roll < 0.19 => EnemyKind::Gaoler,
                roll if roll < 0.21 => EnemyKind::Imp,
                roll if roll < 0.25 => EnemyKind::Spider,
                roll if roll < 0.31 => EnemyKind::Wight,
                roll if roll < 0.41 => EnemyKind::Bloat,
                roll if roll < 0.63 => EnemyKind::Ghoul,
                roll if roll < 0.74 => EnemyKind::Rat,
                _ => EnemyKind::Skeleton,
            };
            assert_eq!(
                spawn(Rank::Ordinary, Stratum::Cellars, &mut rng),
                expected,
                "seed {seed}"
            );
            assert_eq!(rng, was, "seed {seed}: one draw, as before");
        }
    }

    #[test]
    fn a_pack_counts_as_one_enemy_and_only_a_loner_stands_in_alone() {
        for kind in EnemyKind::ALL {
            assert_eq!(kind.kill_share(true), 1.0, "{kind:?}: an elite");
            assert!(kind.kill_counts(true, 5));
            let Some(pack) = kind.def().pack else {
                assert_eq!(kind.kill_share(false), 1.0, "{kind:?}");
                assert!((0..100).all(|seed| kind.kill_counts(false, seed)));
                continue;
            };
            assert_eq!(kind.def().rank, Rank::Ordinary, "{kind:?}");
            assert!(pack.least >= 2 && pack.most >= pack.least, "{kind:?}");
            let mut rng = Rng::new(3);
            let n = 20_000u64;
            let (mut members, mut sizes) = (0, vec![0; pack.most + 1]);
            for _ in 0..n {
                let size = pack.size(&mut rng);
                sizes[size] += 1;
                members += size as u64;
            }
            assert!(sizes[..pack.least].iter().all(|&n| n == 0));
            assert!(sizes[pack.least..].iter().all(|&n| n > 0), "{sizes:?}");
            // A pack's shares come to one, and so do its kills that count.
            let whole = members as f32 / n as f32 * kind.kill_share(false);
            assert!((whole - 1.0).abs() < 0.02, "{kind:?}: {whole}");
            let counted = (0..members).filter(|&s| kind.kill_counts(false, s)).count();
            let per_pack = counted as f32 / n as f32;
            assert!((per_pack - 1.0).abs() < 0.03, "{kind:?}: {per_pack}");
        }
        assert_eq!(loner(Rank::Ordinary), EnemyKind::Skeleton);
        assert_eq!(loner(Rank::SubBoss), EnemyKind::Brute);
        assert_eq!(loner(Rank::Boss), EnemyKind::Lord);
    }

    #[test]
    fn the_ordinary_kinds_turn_up_by_their_shares() {
        for stratum in Stratum::ALL {
            let mut rng = Rng::new(7);
            let n = 20_000;
            let mut seen = [0u32; EnemyKind::ALL.len()];
            for _ in 0..n {
                seen[spawn(Rank::Ordinary, stratum, &mut rng).index()] += 1;
            }
            for kind in EnemyKind::ALL {
                let def = kind.def();
                let share = seen[kind.index()] as f32 / n as f32;
                if def.rank == Rank::Ordinary {
                    let due = def.share[stratum as usize];
                    assert!((share - due).abs() < 0.02, "{kind:?} {stratum:?}: {share}");
                } else {
                    assert_eq!(seen[kind.index()], 0, "{kind:?}");
                }
            }
        }
    }

    #[test]
    fn every_stratum_has_a_sub_boss_and_a_boss_of_its_own() {
        for (depth, sub_boss, boss) in [
            (1, EnemyKind::Brute, EnemyKind::Lord),
            (6, EnemyKind::TombGuardian, EnemyKind::BoneAbbot),
            (11, EnemyKind::Broodmother, EnemyKind::CaveTroll),
            (16, EnemyKind::SlagGolem, EnemyKind::CinderDrake),
            (26, EnemyKind::TombGuardian, EnemyKind::BoneAbbot),
        ] {
            let mut rng = Rng::new(1);
            let untouched = rng.clone();
            for depth in depth..depth + 5 {
                let stratum = Stratum::at(depth);
                assert_eq!(spawn(Rank::SubBoss, stratum, &mut rng), sub_boss);
                assert_eq!(spawn(Rank::Boss, stratum, &mut rng), boss);
                assert_eq!(reigning(Rank::SubBoss, depth), sub_boss);
                assert_eq!(reigning(Rank::Boss, depth), boss);
            }
            assert_eq!(rng, untouched, "a lone kind is not rolled for");
        }
    }

    #[test]
    fn no_two_strata_have_the_same_enemies() {
        let mix = |s: Stratum| EnemyKind::ALL.map(|k| k.def().share[s as usize]);
        for a in Stratum::ALL {
            for b in Stratum::ALL.into_iter().filter(|&b| b != a) {
                // Some kind is at least half as common again in one.
                let apart = mix(a)
                    .into_iter()
                    .zip(mix(b))
                    .any(|(x, y)| x.max(y) >= 1.5 * x.min(y));
                assert!(apart, "{a:?} {b:?}");
            }
        }
    }
}
