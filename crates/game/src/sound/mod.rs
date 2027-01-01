//! The game's sound: every effect synthesised in code (see [`library`]),
//! rendered once at startup into a [`Bank`], and played through the engine's
//! [`engine::Audio`] in answer to what happens in the world.
//!
//! What sound to play for what is decided by pure functions
//! ([`cues_for`], [`use_cue`], [`place`]) so it can be tested without a
//! device; [`Sfx`] does the playing. Its jitter has its own seeded generator
//! and never touches the simulation's.
//!
//! Under what happens lies the dungeon's own noise, which never stops, or
//! in [Town] the Town's: see [`ambience`].

pub mod ambience;
pub mod analysis;
pub mod dsp;
pub mod library;
pub mod score;
pub mod wav;

use std::{
    path::Path,
    sync::mpsc::{Receiver, TryRecvError},
};

use engine::{
    Audio,
    audio::{Clip, Mixer, Play},
    glam::Vec2,
};

pub use library::{LOOP_RATE, LoopId, SoundId};

use crate::{
    bestiary::Rank,
    combat::{Chest, EnemyKind, Event, Feat, ShotKind, Stroke, UNBIND_RADIUS},
    decor::{PropKind, Stuff},
    enchants::Enchant,
    gear::{Base, Make},
    items::{BackKind, Consumable, Item, ItemKind, OffHandKind, Rarity, WeaponKind},
    races::Race,
    rng::Rng,
    skills::{Refusal, Skill},
    world::Used,
};

/// Every variant of every sound, rendered and ready, each with the trim
/// that brings it to the common loudness (see [`trim_for`]), and the beds
/// that go round under them, with theirs (see [`bed_trim_for`]).
#[derive(Debug, Clone)]
pub struct Bank {
    clips: Vec<Vec<Clip>>,
    trims: Vec<Vec<f32>>,
    beds: Vec<Vec<Clip>>,
    bed_trims: Vec<Vec<f32>>,
}

/// One thing for the bank to render.
#[derive(Debug, Clone, Copy)]
enum Job {
    Sound(SoundId, usize),
    Bed(LoopId, usize),
}

impl Bank {
    /// Renders everything, spread over the machine's cores. The result is
    /// the same however many there are.
    pub fn render() -> Self {
        // The beds first: they are the longest, and so best spread.
        let jobs: Vec<Job> = LoopId::ALL
            .iter()
            .flat_map(|&id| (0..id.variants()).map(move |v| Job::Bed(id, v)))
            .chain(
                SoundId::ALL
                    .iter()
                    .flat_map(|&id| (0..id.variants()).map(move |v| Job::Sound(id, v))),
            )
            .collect();
        let threads = std::thread::available_parallelism()
            .map_or(4, |n| n.get())
            .clamp(1, 16);
        let next = std::sync::atomic::AtomicUsize::new(0);
        let mut done: Vec<(usize, Vec<f32>)> = std::thread::scope(|s| {
            let workers: Vec<_> = (0..threads)
                .map(|_| {
                    s.spawn(|| {
                        let mut mine = Vec::new();
                        loop {
                            let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            let Some(&job) = jobs.get(i) else { break };
                            mine.push((
                                i,
                                match job {
                                    Job::Sound(id, v) => id.render(v),
                                    Job::Bed(id, v) => id.render(v),
                                },
                            ));
                        }
                        mine
                    })
                })
                .collect();
            workers
                .into_iter()
                .flat_map(|w| w.join().unwrap_or_default())
                .collect()
        });
        done.sort_by_key(|(i, _)| *i);
        let mut clips: Vec<Vec<Clip>> = SoundId::ALL.iter().map(|_| Vec::new()).collect();
        let mut trims: Vec<Vec<f32>> = SoundId::ALL.iter().map(|_| Vec::new()).collect();
        let mut beds: Vec<Vec<Clip>> = LoopId::ALL.iter().map(|_| Vec::new()).collect();
        let mut bed_trims: Vec<Vec<f32>> = LoopId::ALL.iter().map(|_| Vec::new()).collect();
        for (i, samples) in done {
            match jobs[i] {
                Job::Sound(id, _) => {
                    trims[id.index()].push(trim_for(&samples));
                    clips[id.index()].push(Clip::new(samples, dsp::RATE));
                }
                Job::Bed(id, _) => {
                    bed_trims[id.index()].push(bed_trim_for(&samples));
                    beds[id.index()].push(Clip::new(samples, LOOP_RATE));
                }
            }
        }
        Self {
            clips,
            trims,
            beds,
            bed_trims,
        }
    }

    /// The variants of the bed `id`.
    pub fn beds(&self, id: LoopId) -> &[Clip] {
        &self.beds[id.index()]
    }

    /// The gain that brings variant `v` of the bed `id` to the middle
    /// tier, before its own (see [`ambience::bed_tier`]).
    pub fn bed_trim(&self, id: LoopId, v: usize) -> f32 {
        self.bed_trims[id.index()].get(v).copied().unwrap_or(0.0)
    }

    /// The variants of `id`.
    pub fn variants(&self, id: SoundId) -> &[Clip] {
        &self.clips[id.index()]
    }

    /// The gain variant `v` of `id` is played at, on top of its cue's own.
    pub fn trim(&self, id: SoundId, v: usize) -> f32 {
        self.trims[id.index()].get(v).copied().unwrap_or(0.0)
    }

    /// The whole gain variant `v` of `id` plays at from a plain cue, heard
    /// close: its base gain and its trim.
    pub fn play_gain(&self, id: SoundId, v: usize) -> f32 {
        base_gain(id) * self.trim(id, v)
    }
}

/// Where the player hears from: their position and facing (same convention
/// as [`crate::player::Player::yaw`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Listener {
    pub pos: Vec2,
    pub yaw: f32,
}

impl Listener {
    /// Hearing from where `player` stands and looks.
    pub fn of(player: &crate::player::Player) -> Self {
        Self {
            pos: player.pos,
            yaw: player.yaw,
        }
    }
}

/// One sound to play.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cue {
    pub id: SoundId,
    /// Where it happens; `None` for the player's own sounds.
    pub at: Option<Vec2>,
    pub gain: f32,
    pub rate: f32,
    pub delay: f32,
}

impl Cue {
    pub fn new(id: SoundId) -> Self {
        Self {
            id,
            at: None,
            gain: base_gain(id),
            rate: 1.0,
            delay: 0.0,
        }
    }

    pub fn at(self, pos: Vec2) -> Self {
        Self {
            at: Some(pos),
            ..self
        }
    }

    pub fn gain(self, k: f32) -> Self {
        Self {
            gain: self.gain * k,
            ..self
        }
    }

    pub fn rate(self, rate: f32) -> Self {
        debug_assert!(
            rate <= MAX_REPITCH && (!is_voice(self.id) || VOICE_RATES.contains(&rate)),
            "{:?} at {rate}",
            self.id
        );
        Self { rate, ..self }
    }

    pub fn delay(self, delay: f32) -> Self {
        Self { delay, ..self }
    }
}

/// One sound as a kind of enemy makes it: which, how fast and how loud
/// beside the sound's own level. A [`Cue`] waiting to be told where.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Call {
    pub id: SoundId,
    pub rate: f32,
    pub gain: f32,
}

impl Call {
    pub const fn new(id: SoundId) -> Self {
        Self {
            id,
            rate: 1.0,
            gain: 1.0,
        }
    }

    pub const fn rate(self, rate: f32) -> Self {
        Self { rate, ..self }
    }

    pub const fn gain(self, gain: f32) -> Self {
        Self { gain, ..self }
    }

    /// The cue that plays it, yet to be placed.
    pub fn cue(self) -> Cue {
        Cue::new(self.id).rate(self.rate).gain(self.gain)
    }
}

/// The sounds one kind of enemy makes (see [`crate::bestiary::EnemyDef`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Voice {
    /// A blow landing on it.
    pub hit: SoundId,
    /// Noticing the player.
    pub notice: SoundId,
    /// Drawing back to strike: the tell.
    pub tell: Call,
    pub death: SoundId,
    /// Its blow coming down: a whoosh paced to be loudest as it arrives,
    /// the time this kind's blow takes from when its facing locks.
    pub swing: Call,
    /// Gathering itself to charge, in a voice of its own and not its tell.
    pub brace: SoundId,
    /// Setting off on its charge: a rush of air and feet, lighter and
    /// quicker for the small, deeper for the heavy.
    pub rush: Call,
    /// What cuts the air ahead of it as it sets off, if anything does.
    pub blade: Option<Call>,
    /// A wall stopping its charge: a body slammed into stone.
    pub crash: Call,
    /// Springing aside from a shot: claws scrabbling on the stone.
    pub sidestep: Call,
    /// Its cry of pain at a blow (see [`Cries`]); thrown off balance, it
    /// gives the same one deeper and louder.
    pub hurt: Call,
    /// What it mutters to itself while it has not noticed the player.
    pub idle: Call,
    /// Its foot coming down, and the tiles between one footfall and the
    /// next at its fighting pace (see [`ambience`]).
    pub step: Call,
    pub stride: f32,
}

/// The loudness, in dB at the master, a plain cue for a sound of the
/// middle tier (hits, enemy voices) is heard at from close by: what every
/// clip is trimmed to before its tier moves it. Loudness is
/// [`analysis::loudness`]: K-weighted, over the loudest 150 ms.
pub const MID_LOUDNESS: f32 = -20.0;
/// How far a clip's peak may stand over its loudness once trimmed, in dB.
/// A sharp click reads quiet for its peak; this keeps such a clip from being
/// turned up until its peak is what is heard.
pub const MAX_CREST: f32 = 13.0;

/// The gain that brings `samples` to [`MID_LOUDNESS`] at the master, or
/// less if that would stand its peak more than [`MAX_CREST`] over it. This
/// is the rule the mix is staged by: every clip is measured as it is
/// rendered, so the recipes can change without the balance moving, and
/// the tiers in [`tier`] alone set what is louder than what.
pub fn trim_for(samples: &[f32]) -> f32 {
    let loud = analysis::loudness(samples);
    let peak = dsp::peak(samples);
    if peak <= 0.0 {
        return 0.0;
    }
    let by_loudness = 10f32.powf((MID_LOUDNESS - loud) / 20.0);
    let by_peak = 10f32.powf((MID_LOUDNESS + MAX_CREST) / 20.0) / peak;
    by_loudness.min(by_peak) / engine::audio::MASTER
}

/// Seconds of a bed that are measured to trim it: enough to say how loud
/// the whole of it is.
const BED_MEASURED: f32 = 12.0;

/// The gain that brings a bed, `samples` at [`LOOP_RATE`], to
/// [`MID_LOUDNESS`] at the master. A bed has no loudest moment to go by,
/// so it is measured over its length: [`analysis::loudness_mean`].
pub fn bed_trim_for(samples: &[f32]) -> f32 {
    // Measured at the render rate: every other sample is put back.
    let n = samples
        .len()
        .min((BED_MEASURED * LOOP_RATE as f32) as usize);
    let mut full = Vec::with_capacity(2 * n);
    for i in 0..n {
        full.push(samples[i]);
        full.push(0.5 * (samples[i] + samples[(i + 1) % samples.len()]));
    }
    let loud = analysis::loudness_mean(&full);
    if loud <= -119.0 {
        return 0.0;
    }
    10f32.powf((MID_LOUDNESS - loud) / 20.0) / engine::audio::MASTER
}

/// Where each sound sits in the mix: dB above or below the middle tier.
/// Lowest are the steady small sounds of moving about and handling
/// things, then the whoosh of swings, a knock on wood that holds (short
/// and solid, it needs no more to sit just under a smash) and the enemies'
/// tells; hits, smashing a prop, enemy voices, the player's pain and the
/// bell of a new level are the middle (a long, sustained ring needs no more
/// to stand out); the big moments (a lord, a brute dying, the
/// guard broken, the player dying, a bolt bursting) are highest. The
/// dungeon's own small sounds, heard close, sit down among the handling
/// of things; they are seldom heard close (see [`ambience`]). So do
/// [Town]'s far-off sounds.
///
/// An enemy gathering itself to charge is the warning for something
/// coming from across the room, and stands over the middle, above any
/// tell and above the voices: the brute's roar, harsh and peaky, a step
/// higher still to come out as loud. Its setting off rushes a little over
/// a swing, a wall stopping it thuds over the middle, and a spring aside
/// from a shot scrabbles with the swings.
///
/// In [Town]: a few coins clink with the handling of things and a fistful
/// poured sits with the tells; the townsfolk greet the player low, under
/// any of it; a lesson learned rings with the level-up's bell, and going
/// through a portal rushes with a blow. A portal tearing open, the reward
/// for a layer, stands over the middle, just under the lord's death that
/// opens it.
///
/// Coin found climbs with how much it is, a decibel a step: a single coin,
/// which many a kill pays, sits among the handling of things, and a hoard
/// comes out over the tells but under the level-up's bell, its peaks well
/// under a blow's. What makes it a bigger find is mostly that there is more
/// in it.
///
/// Handling a thing sits a little over the coin, for it is felt in the hand;
/// what the screens do of themselves is far under all of it, the choice
/// moving hardly there. A rare find landing is the news the player came for:
/// an epic is as loud as a blow, and a legendary stands over the fight.
///
/// The traits' sounds are the player's own: the rage loosed surges about
/// where a blow lands, a surge taken glitters with the handling of things, under
/// the death cry it follows, and too little rage to loose is the quietest
/// thing in the fight, under even a footstep.
///
/// The enchants' sounds are the player's own too, and ride on what they
/// answer: a parry's next blow, a hit, a dodge, a kill. They are heard
/// time and again, so they sit down by the footsteps, well under the
/// swing and further still under the hit or the death cry they come with:
/// a hint laid over the blow, never a sound that hides it.
///
/// The skills are the player's big moves and sound it. Whirl's whoosh and
/// the strings of a Volley or a Piercing Shot sit a step over a plain
/// swing or release; Piercing Shot's draw a step over a plain draw, and
/// Nova's gathering with a cast. A Blink's clap sits with the tells. The
/// War Cry is bellowed to stagger, and stands with the braces over the
/// middle; a Nova's burst is a bolt's made bigger, and stands a step over
/// it. Over that, and over everything else there is, is the flintlock: it
/// is powder going off indoors, and there is one shot of it at a time.
///
/// Resting is the player's own and quiet: settling down and getting up sit
/// with the handling of things, well under the level-up's bell. What a rest
/// gave wearing off comes at any moment, in a fight as well as out of one,
/// and sits down with the enchants, under any blow.
///
/// The later classes' skills keep to the player's own level: none of them
/// is as loud as the level-up's bell. What strikes or is let go (a Palm
/// Strike's crack, a Master Stroke, a Coup de Grace) sits between the swings
/// and the blows it is heard with, and so do the thrusts; what gathers or
/// settles (a breath, a tone, a whisper, steel brought up) sits with the
/// handling of things. A body driven into stone, a mark's toll, poison
/// spent and the raised bursting happen out in the room, and are the
/// loudest of them; the bursts stand over what they catch and well under a
/// bloat's. What only says that something is over is with the enchants, and
/// a Shadowstep's moment gone by is hardly there at all.
///
/// An altar is touched about as loud as a chest is opened, and a bargain is
/// struck as loud as a new level, for it is as great a thing. A grave that
/// gives the player back has to be heard in the middle of whatever put them
/// there, and stands over the blows.
///
/// Spikes coming up and a jet lighting are blows themselves, a step over a
/// plain one; a cloud going up is bigger than either and still under a slam.
/// Gas let out is a warning that goes on, no louder than a tell, and a torch
/// put out is a small thing by whoever did it.
///
/// The player's feet are the most heard thing there is, and with what is
/// worn over them (barely there, five decibels further down) they keep to
/// the bottom. Their heart, near death, beats under every blow it warns of.
///
/// What the player works by hand (a lever, a bar, a door that will not
/// give) sits about where a chest does. A gate is heard from across the
/// floor or not at all, so close by it is as big as a slam. A trap's plate
/// is a warning, small as it is, and stands with the blows where a click of
/// its size would sit with the handling of things; the darts are let go
/// about as loud as a bow, and strike a step lighter than an arrow; and the
/// plate's coming up again is there for whoever stands and listens.
pub fn tier(id: SoundId) -> f32 {
    use SoundId::*;
    match id {
        Riposte | Ambush => -10.0,
        Thorns | Plunder => -10.5,
        Flurry | Siphon => -11.0,
        Breath => -12.0,
        RageShort => -18.5,
        Surge => -7.0,
        RageLoosed => -2.0,
        // Denser than most small things, so further down for the same place
        // in the ear.
        Footstep => -13.5,
        Settle | Moan | Chain => -12.0 + ambience::LEVEL,
        TownBell | Owl | Shutter => -12.0 + ambience::LEVEL,
        GreetMerchant | GreetTrainer => -7.0,
        CoinClink => -6.0,
        CoinSpill => -3.0,
        FindCoin => -8.0,
        FindPair => -7.0,
        FindFew => -6.0,
        FindHandful => -5.0,
        FindPurse => -4.0,
        FindTrove => -3.0,
        FindHoard => -2.0,
        Train | PortalThrough => 0.0,
        PortalOpen => 2.0,
        Skitter => -9.0 + ambience::LEVEL,
        Drip => -7.0 + ambience::LEVEL,
        IdleSkeleton | IdleGhoul | IdleBrute | IdleBloat => -6.0 + ambience::LEVEL,
        // Small, and several at once: each well under a man-sized thing's.
        IdleRat => -9.0 + ambience::LEVEL,
        TellRat => -7.0,
        NoticeRat | DeathRat => -4.0,
        PickUp | Deny | BowDraw | Fizzle => -6.0,
        SwingLight | SwingHeavy | Miss | Cast | BowRelease | BoltRelease | Thump => -4.0,
        WoodKnock => -4.0,
        TellSkeleton | TellGhoul | ArrowWall | Drink | Stairs | ChestOpen => -3.0,
        TellBloat => -3.0,
        HitBone | HitFlesh | HitArmour | Block | Parry => 0.0,
        ArrowImpact => 0.3,
        WoodSmash | ClaySmash => 0.0,
        NoticeSkeleton | NoticeGhoul | DeathSkeleton | DeathGhoul => 0.0,
        NoticeBloat => 0.0,
        // A warning to get clear, and what it warned of.
        SwellBloat => 2.0,
        BurstBloat => 4.0,
        // A sub-boss seeing the player is heard over anything ordinary doing
        // so, and a boss over that; all of them die as big. Even what they
        // do before a plain blow is a step over what lesser things do.
        TellHeavy | TellGuardian | TellLord | TellAbbot | TellBroodmother | TellTroll => -2.0,
        NoticeBrute | NoticeGuardian | NoticeBroodmother => 3.0,
        NoticeLord | NoticeAbbot | NoticeTroll => 5.0,
        DeathGuardian | DeathAbbot | DeathBroodmother | DeathTroll => 4.0,
        IdleAbbot | IdleLord | IdleBroodmother | IdleTroll => -4.0 + ambience::LEVEL,
        // What they work up to is told as a charge is, over any tell, and a
        // roar a step higher, as the brute's is.
        HeaveGuardian | GatherAbbot | TollAbbot | CallBrood | BraceBroodmother | HeaveTroll => 2.0,
        BraceTroll => 3.0,
        // A slam coming down is as big as anything in a fight; the dead it
        // calls up clatter with the blows.
        Slam => 4.0,
        BonesRise => 0.0,
        PlayerHurt | SecretDoor | LevelUp => 0.0,
        DeathBrute | DeathLord | PlayerDeath | BoltBurst => 4.0,
        // Over the best the player can do to them.
        GuardBreak => 5.0,
        Scrabble => -4.0,
        Rush => -2.0,
        BraceGhoul | BraceLord | Crash => 2.0,
        BraceBrute => 3.0,
        Whirl | PiercingRelease => -2.0,
        VolleyRelease => -3.0,
        PiercingDraw => -5.0,
        NovaGather => -4.0,
        Blink => -3.0,
        WarCry => 2.0,
        NovaBurst => 4.7,
        // The loudest thing there is. Its reload clicks home with the small
        // sounds of the hands.
        Gunshot => 6.0,
        FlintlockReady => -7.0,
        IdleWight => -6.0 + ambience::LEVEL,
        TellWight => -3.0,
        NoticeWight | DeathWight => 0.0,
        // A blow that only knocked stands with the blows; the guard going is
        // what the player has been working for, and carries over them.
        ShieldKnock => 0.0,
        ShieldBreak => 3.0,
        // Small, and two or three at once, as the rats are. A dart is a
        // warning of its own and is heard over a tell.
        IdleSpider => -9.0 + ambience::LEVEL,
        TellSpider => -6.0,
        DartSpider => -5.0,
        NoticeSpider | DeathSpider => -4.0,
        // An imp is small, but it is glad to be heard. Its fire is a warning
        // to move, and the whump of it says where not to stand.
        NoticeImp | DeathImp => -2.0,
        TellImp => -4.0,
        IdleImp => -7.0 + ambience::LEVEL,
        GatherImp => 2.0,
        ThrowImp => -3.0,
        GobLands => 3.0,
        Singe => -3.0,
        // Drawing itself in to blink is a warning as any feat's is; the pop
        // it leaves is small. Its jeer comes from some tiles off, and has to
        // be found by ear from right across a room.
        DrawInImp => 2.0,
        GoneImp => -5.0,
        TauntImp => 4.0,
        // The gaoler: a man-sized thing's voice; his hook told of as any
        // feat is, over any tell, and biting as a crash does.
        IdleGaoler => -6.0 + ambience::LEVEL,
        NoticeMimic => 0.0,
        TellMimic => -3.0,
        DeathMimic => 0.0,
        IdleMimic => -11.0 + ambience::LEVEL,
        HurtMimic => -3.0,
        NoticeMourner => 0.0,
        TellMourner => -3.0,
        DeathMourner => 0.0,
        IdleMourner => -6.0 + ambience::LEVEL,
        HurtMourner => -3.0,
        KeenMourner => 2.0,
        KeenLoosed => 1.0,
        NoticeGrub => 0.0,
        TellGrub => -3.0,
        DeathGrub => 0.0,
        IdleGrub => -7.0 + ambience::LEVEL,
        HurtGrub => -3.0,
        DiveGrub => 2.0,
        RumbleGrub => 3.0,
        EruptGrub => 3.0,
        NoticeGolem => 3.0,
        TellGolem => -2.0,
        DeathGolem => 4.0,
        IdleGolem => -4.0 + ambience::LEVEL,
        HurtGolem => -3.0,
        HeaveGolem => 2.0,
        StokeGolem => 2.0,
        NoticeDrake => 5.0,
        TellDrake => -2.0,
        DeathDrake => 4.0,
        IdleDrake => -4.0 + ambience::LEVEL,
        HurtDrake => -2.0,
        BraceDrake => 3.0,
        InhaleDrake => 3.0,
        BreathDrake => 4.0,
        CallDrake => 2.0,
        TellGaoler => -3.0,
        NoticeGaoler | DeathGaoler => 0.0,
        HookWhirl => 2.0,
        HookThrow => 0.0,
        HookBite => 2.0,
        HookFall => -2.0,
        RestShort | RestLong => -6.0,
        RiseShort => -6.0,
        RiseLong => -5.0,
        FadeShort | FadeLong => -10.0,
        PalmStrike => -3.0,
        PalmCrack => -3.5,
        PalmSlam => -0.5,
        IronBreath => -7.0,
        IronBody => -4.0,
        ForceLoosed => -2.5,
        IronSpent | NatureFades | GuardLowered => -10.0,
        MasterStroke | MasterArrow | MasterBolt => -2.0,
        SecondNature => -6.0,
        DeathMark => -5.0,
        MarkSettles => -2.5,
        UnbindGather => -4.0,
        Unbound => -3.0,
        RaisedBurst => -0.5,
        LungeRush => -4.0,
        LungeThrust => -3.0,
        EnGarde => -6.0,
        Counter => -2.0,
        Shadowstep => -8.0,
        ShadowLapses => -15.0,
        CoupStab => -1.5,
        PoisonSpent => -1.0,
        LeverPull => -2.0,
        GateOpen => 4.0,
        DoorUnbar => -2.0,
        DoorHeld => -4.0,
        PlateSink => -1.5,
        PlateRise => -9.0,
        DartRelease => -3.0,
        DartImpact => -1.0,
        DartWall => -6.0,
        HurtGhoul | HurtBrute | HurtBloat | HurtGuardian | HurtBroodmother | HurtWight
        | HurtGaoler => -3.0,
        HurtLord | HurtAbbot | HurtTroll => -2.0,
        HurtSpider | HandleBlade => -5.0,
        // What a blow is struck with lies over what it struck, which gives
        // way a little for it. The killing blow comes under both.
        BiteAxe | BiteBlunt => -4.0,
        BiteBlade | BiteFist => -4.5,
        BiteKnife => -6.0,
        KillBlow => -1.0,
        HeavyDraw => -7.0,
        HandleCloth | HandleJewel | HandleGlass | PackOpen => -7.0,
        HurtSkeleton | HurtImp | StepGiant => -4.0,
        HurtRat | HandlePlate | HandleMail | HandleLeather | HandleWood => -6.0,
        // A warning, but one that goes on and on: under every blow.
        Heartbeat => -9.0,
        // Something coming: over the player's own feet where it is close by,
        // for it is what has to be heard, and well under any blow. A pack's
        // are many, and each of them slight.
        StepBone | StepBoot => -8.5,
        PackClose | StepClaw => -8.0,
        UiPress => -10.0,
        StepPatter => -12.0,
        UiMove => -16.0,
        DropRare => -3.0,
        DropEpic => 0.0,
        DropLegendary => 3.0,
        StepGrit | StepCinder | StepCobble => -13.5,
        WornPlate | WornMail | WornLeather => -20.5,
        FrostBurst => -1.0,
        // Under the toll of the mark it brings.
        CandleLit => -10.0,
        ChartOpened | OilWiped => -7.0,
        AltarTouched => -3.0,
        BargainStruck => 0.0,
        GraveRefused => 2.0,
        SpikesUp => 1.0,
        JetLit => 2.0,
        GasVented => -3.0,
        GasLit => 3.0,
        TorchSnuffed => -7.0,
    }
}

/// The gain of a sound's tier.
fn base_gain(id: SoundId) -> f32 {
    10f32.powf(tier(id) / 20.0)
}

/// What the player holds, as far as its sound goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hand {
    Fists,
    /// Sword, spear: quick, and sharp.
    Light,
    /// Axe: as quick, but it chops.
    Hatchet,
    /// Quarterstaff: as quick, and blunt.
    Pole,
    /// Mace, warhammer: slow, heavy and blunt.
    Heavy,
    /// Great axe: as slow and heavy, but it chops.
    Cleaver,
    /// Dagger: hardly more than a hand moving.
    Knife,
    Bow,
    Staff,
    Wand,
}

impl Hand {
    /// The sound of `held`, as its row in [`crate::weapons`] says.
    pub fn of(held: Option<WeaponKind>) -> Self {
        held.map_or(Hand::Fists, |k| k.def().hand)
    }
}

/// What `hand` strikes with, heard over the sound of what it struck: an edge,
/// an axe's head, a weight, a point or a fist. `stroke` is how hard: each
/// step of a chain comes a little higher than the last, so that a chain is
/// heard climbing, and a finisher or a heavy lands lower and fuller. Nothing
/// for what shoots.
fn bite_cue(hand: Hand, stroke: Stroke) -> Option<Cue> {
    let (id, rate, gain) = match hand {
        Hand::Fists => (SoundId::BiteFist, 1.0, 0.8),
        Hand::Light => (SoundId::BiteBlade, 1.0, 1.0),
        Hand::Hatchet => (SoundId::BiteAxe, 1.05, 0.9),
        Hand::Pole => (SoundId::BiteBlunt, 1.1, 0.7),
        Hand::Heavy => (SoundId::BiteBlunt, 0.95, 1.0),
        Hand::Cleaver => (SoundId::BiteAxe, 0.88, 1.1),
        Hand::Knife => (SoundId::BiteKnife, 1.0, 1.0),
        Hand::Bow | Hand::Staff | Hand::Wand => return None,
    };
    let (climb, force) = match stroke {
        Stroke::Light { step } => (1.0 + 0.045 * f32::from(step.clamp(1, 3) - 1), 1.0),
        Stroke::Finisher => (0.92, 1.15),
        Stroke::Heavy { charge } => (0.92 - 0.06 * charge.clamp(0.0, 1.0), 1.2),
    };
    Some(Cue::new(id).rate(rate * climb).gain(gain * force))
}

/// How much of itself the sound of what is struck keeps under what struck it:
/// the two together come out about as loud as a blow should.
const UNDER_BITE: f32 = 0.68;
/// Seconds the killing blow's own sound waits on the blow, so that the two
/// cracks do not pile onto one instant; the ear still hears one.
const KILL_AFTER: f32 = 0.012;

/// The blow that felled `kind`, over the blow itself: bigger and lower for an
/// elite and more so for a boss, and small for what comes in packs.
fn kill_cue(kind: EnemyKind, elite: bool, pos: Vec2) -> Cue {
    let def = kind.def();
    let (rate, gain) = match def.rank {
        Rank::SubBoss | Rank::Boss => (0.82, 1.2),
        Rank::Ordinary if elite => (0.9, 1.1),
        Rank::Ordinary if def.pack.is_some() => (1.15, 0.6),
        Rank::Ordinary => (1.0, 1.0),
    };
    Cue::new(SoundId::KillBlow)
        .at(pos)
        .rate(rate)
        .gain(gain)
        .delay(KILL_AFTER)
}

/// The sound of a blow landing on `kind`.
fn hit_of(kind: EnemyKind) -> SoundId {
    kind.def().voice.hit
}

/// The sound of a prop struck: smashed (`broken`) or knocked and still
/// standing, where it stands. Wood tells its kinds apart by pitch and
/// weight: a barrel lower and hollower, a chair lighter, a table or a
/// bookshelf heavier still; a knock on clay is a lighter, higher tock.
fn prop_cue(kind: PropKind, pos: Vec2, broken: bool) -> Cue {
    let (rate, gain) = kind.def().voice;
    let cue = match (kind.stuff(), broken) {
        (Stuff::Wood, true) => Cue::new(SoundId::WoodSmash).rate(rate),
        (Stuff::Clay, true) => Cue::new(SoundId::ClaySmash).rate(rate),
        (Stuff::Wood, false) => Cue::new(SoundId::WoodKnock).rate(rate),
        (Stuff::Clay, false) => Cue::new(SoundId::WoodKnock).rate(1.2).gain(0.7),
    };
    cue.at(pos).gain(gain)
}

/// Blows heard in one go at most: a burst among a pack stays readable.
/// Props struck by one blow are capped the same.
const MAX_BLOWS: usize = 3;
/// Seconds between the blows of one burst, so they land as several and do
/// not pile their peaks onto one instant.
const BLOW_SPREAD: f32 = 0.018;
/// Seconds a death waits after the blow that dealt it: the blow, then the
/// fall, rather than both on top of each other.
const DEATH_AFTER: f32 = 0.07;
/// Seconds between the deaths of one tick (a whirl or a nova felling
/// several): one fall after another, the later ones softer, and no more
/// than [`MAX_BLOWS`] of them heard.
const DEATH_SPREAD: f32 = 0.09;
/// The most a cue speeds a sound up: past this a bright sound folds its top
/// back down into hearing (see the mixer's tests). Voices keep closer
/// still, within [`VOICE_RATES`].
pub const MAX_REPITCH: f32 = 1.2;
/// How far from its own pitch and pace a sound is played, either way, so
/// that no two plays are quite alike: a share of its rate. (Footsteps, heard
/// most of all, stray further.)
pub const SPREAD: f32 = 0.04;
/// The rates a voice (a cry, a groan, a tell) may be played at: outside
/// them it turns into a chipmunk or a slow-motion monster.
pub const VOICE_RATES: std::ops::RangeInclusive<f32> = 0.9..=1.12;

/// Whether `id` is a creature's or the player's voice.
fn is_voice(id: SoundId) -> bool {
    use SoundId::*;
    matches!(
        id,
        NoticeSkeleton
            | NoticeGhoul
            | NoticeBrute
            | NoticeLord
            | TellSkeleton
            | TellGhoul
            | TellHeavy
            | DeathSkeleton
            | DeathGhoul
            | DeathBrute
            | DeathLord
            | PlayerHurt
            | PlayerDeath
            | NoticeRat
            | TellRat
            | DeathRat
            | IdleRat
            | IdleSkeleton
            | IdleGhoul
            | IdleBrute
            | GreetMerchant
            | GreetTrainer
            | BraceGhoul
            | BraceBrute
            | WarCry
            | NoticeBloat
            | TellBloat
            | SwellBloat
            | IdleBloat
            | NoticeAbbot
            | GatherAbbot
            | TollAbbot
            | DeathAbbot
            | IdleAbbot
            | NoticeBroodmother
            | BraceBroodmother
            | CallBrood
            | DeathBroodmother
            | NoticeTroll
            | BraceTroll
            | HeaveTroll
            | DeathTroll
            | NoticeWight
            | TellWight
            | DeathWight
            | IdleWight
            | NoticeSpider
            | TellSpider
            | DeathSpider
            | IdleSpider
            | NoticeImp
            | TellImp
            | DeathImp
            | IdleImp
            | ThrowImp
            | DrawInImp
            | TauntImp
            | NoticeGaoler
            | TellGaoler
            | DeathGaoler
            | IdleGaoler
            | HurtSkeleton
            | HurtGhoul
            | HurtBrute
            | HurtLord
            | HurtBloat
            | HurtRat
            | HurtGuardian
            | HurtAbbot
            | HurtBroodmother
            | HurtTroll
            | HurtWight
            | HurtSpider
            | HurtImp
            | HurtGaoler
            | TellLord
            | IdleLord
            | TellAbbot
            | TellBroodmother
            | IdleBroodmother
            | TellTroll
            | IdleTroll
            | NoticeMimic
            | TellMimic
            | DeathMimic
            | IdleMimic
            | HurtMimic
            | NoticeMourner
            | TellMourner
            | DeathMourner
            | IdleMourner
            | HurtMourner
            | KeenMourner
            | NoticeGrub
            | TellGrub
            | DeathGrub
            | IdleGrub
            | HurtGrub
            | NoticeGolem
            | TellGolem
            | DeathGolem
            | IdleGolem
            | HurtGolem
            | NoticeDrake
            | TellDrake
            | DeathDrake
            | IdleDrake
            | HurtDrake
            | BraceDrake
            | InhaleDrake
            | CallDrake
    )
}

/// Seconds after an enemy that blinks is heard to go that it is heard to
/// come out: enough for the two to be told apart, and the ear to turn from
/// the one to the other.
const OUT_AFTER: f32 = 0.05;

/// The whoosh of a swing starting: light or heavy by the weapon, and a
/// finisher or a heavy (`big`) as heavy as the weapon allows.
fn swing_cue(hand: Hand, big: bool) -> Cue {
    match (hand, big) {
        (Hand::Fists, false) => Cue::new(SoundId::SwingLight).gain(0.55).rate(1.15),
        (Hand::Fists, true) => Cue::new(SoundId::SwingHeavy).gain(0.6).rate(1.2),
        (Hand::Light | Hand::Hatchet | Hand::Pole, false) => Cue::new(SoundId::SwingLight),
        (Hand::Light | Hand::Hatchet | Hand::Pole, true) => {
            Cue::new(SoundId::SwingHeavy).rate(1.12)
        }
        (Hand::Knife, false) => Cue::new(SoundId::SwingLight).gain(0.7).rate(MAX_REPITCH),
        (Hand::Knife, true) => Cue::new(SoundId::SwingLight).gain(1.05).rate(0.95),
        (Hand::Heavy | Hand::Cleaver, false) => Cue::new(SoundId::SwingHeavy),
        (Hand::Heavy | Hand::Cleaver, true) => Cue::new(SoundId::SwingHeavy).gain(1.15).rate(0.85),
        (Hand::Bow, _) => Cue::new(SoundId::BowDraw),
        (Hand::Staff, _) => Cue::new(SoundId::Cast),
        (Hand::Wand, _) => Cue::new(SoundId::Cast).gain(0.6).rate(1.12),
    }
}

/// Seconds between the blows of a whirl: further apart than a plain
/// burst's, so the blade is heard going round through them, yet still one
/// sweep and not a rattle.
const WHIRL_SPREAD: f32 = 0.04;
/// Seconds between the reels of a pack thrown off its feet at once.
const STAGGER_SPREAD: f32 = 0.06;
/// Seconds a pack thrown off its feet by a war cry waits to reel: the
/// bellow is heard first, and they answer it.
const AFTER_CRY: f32 = 0.12;

/// How a creature's cry of pain is played as it is thrown off balance.
const REEL_RATE: f32 = 0.92;
const REEL_GAIN: f32 = 1.25;
/// Seconds a cry of pain waits after the blow that caused it: heard as two
/// things, and still as one act.
const CRY_AFTER: f32 = 0.04;
/// Creatures heard crying out at one blow at most, and the seconds between
/// one and the next, which is softer.
const MAX_CRIES: usize = 2;
const CRY_SPREAD: f32 = 0.07;
/// Seconds before one that has cried out does so again: longer than the
/// cry, and than the gap between the cuts of a quick weapon, so that a
/// flurry draws a cry every few blows and not a yelp at each. A boss, which
/// takes far more of them, is slower to it still.
const CRY_REST: f32 = 0.65;
const BOSS_CRY_REST: f32 = 1.2;
/// Tiles within which one of the same kind struck again is taken for the
/// one that has just cried out: an event says where, and not who.
const CRY_REACH: f32 = 1.5;

/// The creatures' cries of pain. A blow cannot say on its own whether its
/// victim has only just cried out at the last one, so who has lately is
/// kept here, beside [`cues_for`] and not in it.
#[derive(Debug, Clone, Default)]
pub struct Cries {
    /// What cried out, where, and the seconds until it may again.
    lately: Vec<(EnemyKind, Vec2, f32)>,
}

impl Cries {
    /// The cries one tick's `events` draw, `dt` seconds after the last: one
    /// for each creature struck that has not cried out lately, unless its
    /// death or its reel speaks for it (see [`cues_for`]).
    pub fn tick(&mut self, events: &[Event], dt: f32) -> Vec<Cue> {
        for cried in &mut self.lately {
            cried.2 -= dt;
        }
        self.lately.retain(|cried| cried.2 > 0.0);
        let earlier = self.lately.len();
        let mut first = CRY_AFTER;
        for event in events {
            match *event {
                Event::EnemyStaggered { kind, pos } => self.lately.push((kind, pos, rest(kind))),
                // What it strikes is struck once the point is there.
                Event::Countered { .. } => first += COUNTER_LANDS,
                _ => {}
            }
        }
        let mut out: Vec<Cue> = Vec::new();
        for event in events {
            let Event::Struck { kind, pos } = *event else {
                continue;
            };
            let slain = |e: &Event| matches!(*e, Event::EnemyDied { kind: k, pos: p, .. } if k == kind && p == pos);
            // Of the same tick only the very same one counts: a blow
            // through a pack hurts several, side by side.
            let cried = self.lately.iter().enumerate().any(|(i, &(k, p, _))| {
                k == kind && (p == pos || i < earlier && p.distance(pos) < CRY_REACH)
            });
            if out.len() == MAX_CRIES || cried || events.iter().any(slain) {
                continue;
            }
            self.lately.push((kind, pos, rest(kind)));
            let cue = kind.def().voice.hurt.cue().at(pos);
            out.push(if out.is_empty() {
                cue.delay(first)
            } else {
                cue.gain(0.6).delay(first + CRY_SPREAD)
            });
        }
        out
    }
}

/// Seconds a passive's cue keeps the next one waiting, whichever it is of:
/// some work at every blow, and a quick weapon's would be a rattle. And how
/// loud it is: with the enchants, under any blow.
const PERK_REST: f32 = 1.5;
const PERK_GAIN: f32 = 0.5;
/// Seconds between the drips off the bleeding, however many there are and
/// though each bleeds twice a second.
const BLED_REST: f32 = 1.3;
const BLED_GAIN: f32 = 0.4;

/// What the player's passives make heard by themselves, seldom enough to be
/// a hint and not a noise. An event cannot say when the last was heard, so
/// that is kept here, beside [`cues_for`] and not in it.
#[derive(Debug, Clone, Default)]
pub struct Hints {
    /// Seconds until a passive is heard again, and until the bleeding are.
    perk: f32,
    bled: f32,
}

impl Hints {
    /// What is heard of one tick's `events`, `dt` seconds after the last: a
    /// small glitter as a passive does its work, and a wet drop, lower than
    /// poison's, off one that bleeds.
    pub fn tick(&mut self, events: &[Event], dt: f32) -> Vec<Cue> {
        self.perk = (self.perk - dt).max(0.0);
        self.bled = (self.bled - dt).max(0.0);
        let mut out = Vec::new();
        for event in events {
            match *event {
                Event::Perk { .. } if self.perk <= 0.0 => {
                    self.perk = PERK_REST;
                    let cue = Cue::new(SoundId::Surge).gain(PERK_GAIN);
                    out.push(cue.delay(ENCHANT_AFTER_BLOW));
                }
                Event::Bled { pos, .. } if self.bled <= 0.0 => {
                    self.bled = BLED_REST;
                    let cue = Cue::new(SoundId::Drip).gain(BLED_GAIN);
                    out.push(cue.at(pos).rate(0.65));
                }
                _ => {}
            }
        }
        out
    }
}

/// Seconds before one of `kind` that has cried out does so again.
fn rest(kind: EnemyKind) -> f32 {
    if kind.is_boss_tier() {
        BOSS_CRY_REST
    } else {
        CRY_REST
    }
}

/// Seconds between the raised bursting at once, the later ones softer: they
/// go off one after another, each from where it stood.
const RAISED_SPREAD: f32 = 0.07;
/// The damage Iron Body lets go at which its knock is as loud as it gets.
const FULL_FORCE: f32 = 30.0;
/// Seconds En Garde's answer waits: the parry rings first.
const COUNTER_AFTER: f32 = 0.04;
/// Seconds what the answer strikes waits, for the point to get there.
const COUNTER_LANDS: f32 = COUNTER_AFTER + 0.02;
/// Seconds the poison a Coup de Grace spends waits: the stab goes in first.
const SPENT_AFTER: f32 = 0.05;

/// The sound `id` of a skill whose windup is the weapon's own, as it starts
/// with `hand`, paced to be loudest as the blow lands: a Whirl's whoosh, a
/// Palm Strike's breath, a Master Stroke's whistle. Each is made for a
/// sword's windup, so it comes quicker with fists or a knife, and slower
/// and later with a heavy weapon.
fn wound_up_cue(id: SoundId, hand: Hand) -> Cue {
    let cue = Cue::new(id);
    match hand {
        Hand::Fists => cue.gain(0.6).rate(1.15),
        Hand::Knife => cue.gain(0.8).rate(1.2),
        Hand::Heavy | Hand::Cleaver => cue.gain(1.1).rate(0.8).delay(0.08),
        _ => cue,
    }
}

/// A spell's sound as a wand makes it: smaller and a touch higher than a
/// staff's.
fn by_wand(cue: Cue, hand: Hand) -> Cue {
    match hand {
        Hand::Wand => cue.gain(0.75).rate(1.1),
        _ => cue,
    }
}

/// The sound of `skill` starting, holding `hand`: its windup. Whirl's
/// whoosh runs from here through the blow and on round; War Cry hauls in a
/// deep breath to bellow with; Volley draws as any bow does, Piercing Shot
/// longer and tighter; Nova gathers to the moment it bursts. Blink has no
/// windup to hear.
///
/// Palm Strike and a Master Stroke with steel are at their loudest as they
/// land. Iron Body draws a breath and holds it, a Death Mark whispers and an
/// Unbind shakes the bones together, each up to the moment it takes effect,
/// and Lunge is the dash itself. Second Nature's windup is too short to say
/// anything in, and a Shadowstep has none.
pub fn skill_started_cue(skill: Skill, hand: Hand) -> Option<Cue> {
    match skill {
        Skill::Whirl => Some(wound_up_cue(SoundId::Whirl, hand)),
        Skill::WarCry => Some(Cue::new(SoundId::Breath).gain(2.0).rate(0.9)),
        Skill::Volley => Some(swing_cue(Hand::Bow, false)),
        Skill::PiercingShot => Some(Cue::new(SoundId::PiercingDraw)),
        Skill::Nova => Some(by_wand(Cue::new(SoundId::NovaGather), hand)),
        Skill::Blink => None,
        // The breath is as hard with bare hands as with a staff in them.
        Skill::PalmStrike => Some(Cue {
            gain: base_gain(SoundId::PalmStrike),
            ..wound_up_cue(SoundId::PalmStrike, hand)
        }),
        Skill::IronBody => Some(Cue::new(SoundId::IronBreath)),
        Skill::MasterStroke => Some(match hand {
            // The bow is drawn and the bolt gathered as they always are,
            // only quicker: what is the Master Stroke's own is the release.
            Hand::Bow | Hand::Staff | Hand::Wand => swing_cue(hand, false).rate(MAX_REPITCH),
            _ => wound_up_cue(SoundId::MasterStroke, hand),
        }),
        Skill::SecondNature => None,
        Skill::DeathMark => Some(by_wand(Cue::new(SoundId::DeathMark), hand)),
        Skill::Unbind => Some(Cue::new(SoundId::UnbindGather)),
        Skill::Lunge => Some(Cue::new(SoundId::LungeRush)),
        // Bare hands come up with only the sleeves to be heard.
        Skill::EnGarde if hand == Hand::Fists => Some(Cue::new(SoundId::GuardLowered).rate(1.15)),
        Skill::EnGarde => Some(Cue::new(SoundId::EnGarde)),
        Skill::Shadowstep => None,
        // A quick arm and a blade through the air, as in any light swing of
        // it: what makes it a Coup de Grace is heard as it goes in.
        Skill::CoupDeGrace => Some(swing_cue(hand, false)),
    }
}

/// The sound of `skill` taking effect, holding `hand`. Whirl says nothing
/// more: its whoosh is still going round, and its blows speak for
/// themselves. War Cry bellows; Volley's three strings go as one thick
/// release, Piercing Shot's hard and sharp; Nova bursts all round; Blink
/// claps the air shut. All the player's own, heard as they would hear
/// themselves.
///
/// Iron settles as Iron Body takes hold, Second Nature's tone finds its
/// note, Lunge's dash ends in its thrust and Shadowstep is a rush and a
/// foot put down. An En Garde that comes to this has turned nothing, and
/// the blade is let down. An Unbind lets go of the raised, who are heard to
/// burst each where it stands. The rest are told by what they do: a Palm
/// Strike and a Coup de Grace by the blow, a Master Stroke by its blow or
/// its shot and a Death Mark where it settles (see [`cues_for`]).
pub fn skill_landed_cue(skill: Skill, hand: Hand) -> Option<Cue> {
    match skill {
        Skill::Whirl => None,
        Skill::WarCry => Some(Cue::new(SoundId::WarCry)),
        Skill::Volley => Some(Cue::new(SoundId::VolleyRelease)),
        Skill::PiercingShot => Some(Cue::new(SoundId::PiercingRelease)),
        Skill::Nova => Some(by_wand(Cue::new(SoundId::NovaBurst), hand)),
        Skill::Blink => Some(Cue::new(SoundId::Blink)),
        Skill::IronBody => Some(Cue::new(SoundId::IronBody)),
        Skill::SecondNature => Some(Cue::new(SoundId::SecondNature)),
        Skill::Lunge => Some(Cue::new(SoundId::LungeThrust)),
        Skill::EnGarde => Some(Cue::new(SoundId::GuardLowered)),
        Skill::Shadowstep => Some(Cue::new(SoundId::Shadowstep)),
        Skill::Unbind => Some(Cue::new(SoundId::Unbound)),
        Skill::PalmStrike | Skill::MasterStroke | Skill::DeathMark | Skill::CoupDeGrace => None,
    }
}

/// The sound of `skill` running out with the player still under it, for
/// those that last: Iron Body's breath let go, Second Nature's note let
/// down, and next to nothing for a Shadowstep that was not made use of.
pub fn skill_ended_cue(skill: Skill) -> Option<Cue> {
    match skill {
        Skill::IronBody => Some(Cue::new(SoundId::IronSpent)),
        Skill::SecondNature => Some(Cue::new(SoundId::NatureFades)),
        Skill::Shadowstep => Some(Cue::new(SoundId::ShadowLapses)),
        // None of these goes on for a while and then ends.
        Skill::Whirl
        | Skill::WarCry
        | Skill::Volley
        | Skill::PiercingShot
        | Skill::Nova
        | Skill::Blink
        | Skill::PalmStrike
        | Skill::MasterStroke
        | Skill::DeathMark
        | Skill::Unbind
        | Skill::Lunge
        | Skill::EnGarde
        | Skill::CoupDeGrace => None,
    }
}

/// What a skill's own blow sounds of as it goes home at `pos`, over the hit
/// itself: the flat crack of a Palm Strike on whatever stopped it, and a
/// Coup de Grace going into the `body` it was for, if there was one. There
/// is less to turn a blade in where a blow does not land in flesh.
fn skill_blow_cue(skill: Option<Skill>, body: Option<EnemyKind>, pos: Option<Vec2>) -> Option<Cue> {
    let cue = match skill? {
        Skill::PalmStrike => Cue::new(SoundId::PalmCrack),
        Skill::CoupDeGrace => {
            let fleshy = hit_of(body?) == SoundId::HitFlesh;
            Cue::new(SoundId::CoupStab).gain(if fleshy { 1.0 } else { 0.6 })
        }
        _ => return None,
    };
    Some(match pos {
        Some(pos) => cue.at(pos),
        None => cue,
    })
}

/// The sound of a skill key refused: the quiet deny, softly, when it is
/// not ready or the wrong thing is in hand. Want of stamina or mana has
/// already been heard in the bar's own sound, so that says nothing more.
pub fn skill_refused_cue(why: Refusal) -> Option<Cue> {
    match why {
        Refusal::Cooldown | Refusal::Weapon | Refusal::Target => {
            Some(Cue::new(SoundId::Deny).gain(0.5))
        }
        Refusal::Stamina | Refusal::Mana => None,
    }
}

/// How much louder than its muttering a boss is as it lets the player go:
/// over a tell, and well under its notice.
const LET_GO: f32 = 1.6;
/// How loud the knock of a blow is that did nothing to a boss beyond harm,
/// beside that of one the player took on their own guard.
const UNHARMED: f32 = 0.7;

/// The sounds one tick's combat events make, holding `hand`.
pub fn cues_for(events: &[Event], hand: Hand) -> Vec<Cue> {
    let mut out = Vec::new();
    // The skill that took effect this tick, if one did: what follows it
    // (its blows, its arrows, the pack it staggered) is heard its way.
    let mut landed: Option<Skill> = None;
    let mut staggered = 0;
    let mut died = 0;
    // The first thing a blow felled this tick.
    let mut felled: Option<Cue> = None;
    // Blows wait for the swing or shot that dealt them, which says how.
    let mut struck: Vec<(EnemyKind, Vec2)> = Vec::new();
    // Props wait the same way, and are heard after the bodies the blow
    // struck.
    let mut props: Vec<Cue> = Vec::new();
    let mut noticed: Vec<EnemyKind> = Vec::new();
    let mut burst = false;
    let mut raised_burst = 0;
    let mut countered = false;
    let mut enchanted: Vec<SoundId> = Vec::new();
    let blows = |struck: &mut Vec<(EnemyKind, Vec2)>,
                 out: &mut Vec<Cue>,
                 gain: f32,
                 rate: f32,
                 spread: f32| {
        let heard = struck.len().min(MAX_BLOWS);
        for (k, (kind, pos)) in struck.drain(..).take(MAX_BLOWS).enumerate() {
            let g = if k == 0 { gain } else { gain * 0.5 };
            out.push(
                Cue::new(hit_of(kind))
                    .at(pos)
                    .gain(g)
                    .rate(rate)
                    .delay(spread * k as f32),
            );
        }
        heard
    };
    // The props one blow struck, spread on after the `after` bodies it
    // struck, the later ones softer.
    let smashed = |props: &mut Vec<Cue>, out: &mut Vec<Cue>, after: usize| {
        for (k, cue) in props.drain(..).take(MAX_BLOWS).enumerate() {
            let cue = if k == 0 { cue } else { cue.gain(0.5) };
            out.push(cue.delay(BLOW_SPREAD * (after + k) as f32));
        }
    };
    for (i, event) in events.iter().enumerate() {
        match *event {
            Event::SwingStarted => {
                // A finisher or a heavy says so straight after.
                let big = matches!(
                    events.get(i + 1),
                    Some(Event::Finisher | Event::HeavySwing { .. })
                );
                out.push(swing_cue(hand, big));
            }
            Event::Finisher | Event::HeavySwing { .. } | Event::Evaded => {}
            Event::Struck { kind, pos } => struck.push((kind, pos)),
            Event::SwingHit { stroke, .. } => {
                let first = struck
                    .first()
                    .map(|s| s.1)
                    .or_else(|| props.first().and_then(|c| c.at));
                let body = struck.first().map(|s| s.0);
                let big = !matches!(stroke, Stroke::Light { .. });
                // The thump under a blow is for weight: a heavy weapon, or
                // a finisher or a heavy with any; a quick cut has only what
                // is in its bite. A blow that kills has a weight of its own.
                let (gain, rate, weight) = match (hand, big) {
                    (Hand::Fists, false) => (0.5, 1.1, 0.0),
                    (Hand::Fists, true) => (0.65, 1.05, 0.5),
                    (Hand::Knife, false) => (0.8, 1.2, 0.0),
                    (Hand::Knife, true) => (0.95, 1.05, 0.5),
                    (Hand::Heavy | Hand::Cleaver, false) => (1.0, 0.88, 0.8),
                    (Hand::Heavy | Hand::Cleaver, true) => (1.0, 0.8, 1.0),
                    (_, false) => (1.0, 1.0, 0.0),
                    (_, true) => (1.0, 0.9, 0.9),
                };
                // A whirl's blade goes round through what it strikes.
                let spread = if landed == Some(Skill::Whirl) {
                    WHIRL_SPREAD
                } else {
                    BLOW_SPREAD
                };
                let own = skill_blow_cue(landed, body, first);
                let bite = bite_cue(hand, stroke).filter(|_| body.is_some() && own.is_none());
                let gain = if bite.is_some() {
                    gain * UNDER_BITE
                } else {
                    gain
                };
                let after = blows(&mut struck, &mut out, gain, rate, spread);
                smashed(&mut props, &mut out, after);
                out.extend(bite.map(|bite| Cue { at: first, ..bite }));
                if weight > 0.0 && felled.is_none() {
                    let thump = Cue::new(SoundId::Thump).gain(weight);
                    out.push(match first {
                        Some(p) => thump.at(p),
                        None => thump,
                    });
                }
                out.extend(own);
            }
            // A whirl that met nothing is still going round: its own
            // whoosh is the follow-through.
            Event::SwingMissed if landed == Some(Skill::Whirl) => {}
            Event::SwingMissed => out.push(Cue::new(SoundId::Miss)),
            // A skill's arrows were let go in its own release.
            Event::ShotFired {
                kind: ShotKind::Arrow,
            } if matches!(landed, Some(Skill::Volley | Skill::PiercingShot)) => {}
            // A Master Stroke's shot is let go in a release of its own.
            Event::ShotFired {
                kind: ShotKind::Arrow,
            } if landed == Some(Skill::MasterStroke) => {
                out.push(Cue::new(SoundId::MasterArrow));
            }
            Event::ShotFired {
                kind: ShotKind::Bolt,
            } if landed == Some(Skill::MasterStroke) => {
                out.push(by_wand(Cue::new(SoundId::MasterBolt), hand));
            }
            Event::ShotFired {
                kind: ShotKind::Arrow,
            } => out.push(Cue::new(SoundId::BowRelease)),
            Event::ShotFired {
                kind: ShotKind::Bolt,
            } => out.push(match hand {
                Hand::Wand => Cue::new(SoundId::BoltRelease).gain(0.8).rate(1.12),
                _ => Cue::new(SoundId::BoltRelease),
            }),
            // The bullet is told of by the gun's own bang.
            Event::ShotFired {
                kind: ShotKind::Bullet,
            } => {}
            // Nobody looses a dart by hand: see `Event::DartLoosed`.
            Event::ShotFired {
                kind: ShotKind::Dart,
            } => {}
            Event::Gunshot { .. } => out.push(Cue::new(SoundId::Gunshot)),
            // Too quick to be heard coming: the blow itself, and the bang.
            Event::ShotHit {
                kind: ShotKind::Bullet,
                pos,
            } => {
                out.push(Cue::new(SoundId::ArrowImpact).at(pos).rate(1.2));
                let after = blows(&mut struck, &mut out, 0.8, 1.0, BLOW_SPREAD);
                smashed(&mut props, &mut out, after);
            }
            Event::ShotSpent {
                kind: ShotKind::Bullet,
                pos,
            } => {
                let id = if props.is_empty() {
                    SoundId::ArrowWall
                } else {
                    SoundId::ArrowImpact
                };
                out.push(Cue::new(id).at(pos).rate(MAX_REPITCH));
                struck.clear();
                smashed(&mut props, &mut out, 0);
            }
            Event::ShotHit {
                kind: ShotKind::Arrow,
                pos,
            } => {
                out.push(Cue::new(SoundId::ArrowImpact).at(pos));
                let after = blows(&mut struck, &mut out, 0.55, 1.1, BLOW_SPREAD);
                smashed(&mut props, &mut out, after);
            }
            Event::ShotSpent {
                kind: ShotKind::Arrow,
                pos,
            } => {
                // Into wood or clay the shaft thunks home; only on bare
                // stone does it clatter down.
                let id = if props.is_empty() {
                    SoundId::ArrowWall
                } else {
                    SoundId::ArrowImpact
                };
                out.push(Cue::new(id).at(pos));
                struck.clear();
                smashed(&mut props, &mut out, 0);
            }
            Event::ShotHit {
                kind: ShotKind::Bolt,
                pos,
            }
            | Event::ShotSpent {
                kind: ShotKind::Bolt,
                pos,
            } => {
                out.push(match hand {
                    Hand::Wand => Cue::new(SoundId::BoltBurst).at(pos).gain(0.6).rate(1.15),
                    _ => Cue::new(SoundId::BoltBurst).at(pos),
                });
                let after = blows(&mut struck, &mut out, 0.45, 1.0, BLOW_SPREAD);
                smashed(&mut props, &mut out, after);
            }
            // A trap's plate going down under somebody: the click of it, and
            // the warning there is of what comes next.
            Event::PlateSprung { pos } => out.push(Cue::new(SoundId::PlateSink).at(pos)),
            Event::DartLoosed { pos, .. } => out.push(Cue::new(SoundId::DartRelease).at(pos)),
            // STAND-IN: borrowed sounds for the traps that are no dart trap.
            Event::SpikesUp { pos } => {
                out.push(Cue::new(SoundId::DartImpact).at(pos).rate(0.8));
                burst = true;
            }
            Event::JetLit { pos, .. } => out.push(Cue::new(SoundId::GobLands).at(pos)),
            Event::GasVented { pos } => out.push(Cue::new(SoundId::PoisonSpent).at(pos)),
            Event::GasLit { pos, .. } => {
                out.push(Cue::new(SoundId::BurstBloat).at(pos));
                burst = true;
            }
            Event::Choked { .. } => out.push(Cue::new(SoundId::PlayerHurt).gain(0.5)),
            // The plate up again and catching.
            Event::PlateReset { pos } => out.push(Cue::new(SoundId::PlateRise).at(pos)),
            Event::ShotHit {
                kind: ShotKind::Dart,
                pos,
            } => {
                out.push(Cue::new(SoundId::DartImpact).at(pos));
                blows(&mut struck, &mut out, 0.55, 1.1, BLOW_SPREAD);
            }
            // Spent on stone. (One that struck the player or one of theirs
            // is heard as that too.)
            Event::ShotSpent {
                kind: ShotKind::Dart,
                pos,
            } => {
                out.push(Cue::new(SoundId::DartWall).at(pos));
            }
            Event::EnemyNoticed { kind, pos } => {
                // One of each kind per tick: a room waking is one sound.
                if !noticed.contains(&kind) {
                    noticed.push(kind);
                    out.push(
                        Cue::new(kind.def().voice.notice)
                            .at(pos)
                            .delay(0.04 * (noticed.len() - 1) as f32),
                    );
                }
            }
            Event::EnemyWindup { kind, pos } => out.push(kind.def().voice.tell.cue().at(pos)),
            Event::EnemyDied {
                kind, elite, pos, ..
            } => {
                // Poison and time run out are nobody's blow.
                if felled.is_none() && !struck.is_empty() {
                    felled = Some(kill_cue(kind, elite, pos));
                }
                if died < MAX_BLOWS {
                    let cue = Cue::new(kind.def().voice.death)
                        .at(pos)
                        .delay(DEATH_AFTER + DEATH_SPREAD * died as f32);
                    let cue = if died == 0 { cue } else { cue.gain(0.6) };
                    out.push(if elite { cue.rate(0.92).gain(1.1) } else { cue });
                }
                died += 1;
            }
            // The slain thing going off: over everything, and what it caught
            // is heard under it.
            Event::EnemyBurst { kind, pos } => {
                burst = true;
                out.extend(kind.burst().map(|b| b.sound.cue().at(pos)));
            }
            Event::PlayerHit { damage } => {
                let heft = (damage / 20.0).clamp(0.0, 1.0);
                out.push(Cue::new(SoundId::PlayerHurt).gain(0.7 + 0.3 * heft));
                if damage >= 15.0 {
                    out.push(Cue::new(SoundId::Thump).gain(0.6));
                }
            }
            Event::PlayerDied => out.push(Cue::new(SoundId::PlayerDeath)),
            // A wet tick or two where the poison works, under everything:
            // the first dose a little louder than those on top of it.
            Event::Poisoned { pos, share, .. } => {
                let gain = if share < 0.3 { 0.9 } else { 0.5 };
                out.push(Cue::new(SoundId::Drip).at(pos).gain(gain).rate(0.75));
            }
            Event::PoisonBit { pos, .. } => {
                out.push(Cue::new(SoundId::Drip).at(pos).gain(0.45).rate(MAX_REPITCH));
            }
            // Whatever was in the ball broken, and its breath let out.
            Event::SmokeBurst { pos } => {
                out.push(Cue::new(SoundId::ClaySmash).at(pos).gain(0.6).rate(1.15));
                out.push(Cue::new(SoundId::BurstBloat).at(pos).gain(0.35).rate(0.7));
            }
            Event::FrostBurst { pos } => out.push(Cue::new(SoundId::FrostBurst).at(pos)),
            Event::GraveRefused => out.push(Cue::new(SoundId::GraveRefused)),
            Event::OutOfMana => out.push(Cue::new(SoundId::Fizzle)),
            // The blow coming down: a whoosh paced to be loudest as it
            // arrives, the time each kind's blow takes from here.
            Event::EnemyCommitted { kind, pos } => {
                out.push(kind.def().voice.swing.cue().at(pos));
            }
            // How it turned out is told by the player's own events.
            Event::EnemyBlow { .. } => {}
            // A boss letting the player go: what it mutters to itself when
            // it has nobody in mind, but out loud, as it has to be heard
            // from outside its room. Under its cry of having seen them.
            Event::EnemyWithdrew { kind, pos } => {
                out.push(kind.def().voice.idle.cue().at(pos).gain(LET_GO));
            }
            // Whole again it says nothing of its own: it is seen, and from
            // then on it is heard as anything is that waits.
            Event::EnemyRestored { .. } => {}
            // A blow that did nothing to it: the dull knock of one taken on
            // a guard, from where it stands.
            Event::Unharmed { pos, .. } => {
                out.push(Cue::new(SoundId::Block).at(pos).gain(UNHARMED));
            }
            // Those on the player's side: up out of the floor, a blow
            // through the air (what it struck is heard as any blow is),
            // hurt, and down.
            Event::AllyRose { pos, .. } => {
                out.push(Cue::new(SoundId::BonesRise).at(pos).gain(0.8));
            }
            Event::AllyBlow { kind, pos, .. } => {
                out.push(kind.def().voice.swing.cue().at(pos).gain(0.6));
            }
            Event::AllyStruck { kind, pos } => {
                out.push(Cue::new(kind.def().voice.hit).at(pos).gain(0.5));
            }
            Event::AllyFell { kind, pos } => {
                out.push(Cue::new(kind.def().voice.death).at(pos).gain(0.5));
            }
            // A blow turned by a shield: the shield's own sound, over the
            // blow's.
            Event::EnemyGuarded { kind, pos } => {
                out.extend(kind.guard().map(|g| g.sound.cue().at(pos)));
            }
            // Its guard beaten open: the shield giving, over the blow that
            // did it. Its reel is heard under this.
            Event::EnemyGuardBroken { kind, pos } => {
                out.extend(kind.guard().map(|_| Cue::new(SoundId::ShieldBreak).at(pos)));
            }
            // A gob of fire landing.
            Event::LobLanded { kind, pos, .. } => {
                out.extend(kind.lob().map(|l| l.sound.cue().at(pos)));
                // What it catches is heard under it.
                burst = true;
            }
            // The floor burning under the player: the sizzle of it, and a
            // catch of the breath, for it comes twice a second.
            Event::Burned { damage } => {
                let heft = (damage / 20.0).clamp(0.0, 1.0);
                out.push(Cue::new(SoundId::Singe).gain(0.8 + 0.2 * heft));
                out.push(Cue::new(SoundId::PlayerHurt).gain(0.4 + 0.2 * heft));
            }
            // The gaoler's hook going in, over the blow it deals; down on
            // the floor; and its chain dropped slack once it lets go.
            Event::Hooked { pos, .. } => {
                out.push(Cue::new(SoundId::HookBite).at(pos));
            }
            Event::HookFell { pos, .. } => {
                out.push(Cue::new(SoundId::HookFall).at(pos));
            }
            Event::HookFreed { pos, .. } => {
                out.push(Cue::new(SoundId::HookFall).at(pos).gain(0.4).rate(1.1));
            }
            // Gathering itself to charge: the warning a player looking
            // elsewhere gets, in a voice of its own and not its tell, and
            // played louder than any tell so that it carries across a room.
            // A skeleton has no charge; should one brace, its jaw chatters.
            Event::EnemyBraced { kind, pos } => {
                out.push(Cue::new(kind.def().voice.brace).at(pos));
            }
            // Setting off: a rush of air and feet, lighter and quicker for
            // the small, deeper for the brute; the lord's blade cuts the air
            // ahead of it.
            Event::EnemyCharged { kind, pos } => {
                let voice = kind.def().voice;
                out.push(voice.rush.cue().at(pos));
                if let Some(blade) = voice.blade {
                    out.push(blade.cue().at(pos));
                }
            }
            // Working up to a feat, and bringing it off. A spell let go is
            // told by its shot.
            Event::EnemyFeat { kind, feat, pos } => {
                let tell = match feat {
                    Feat::Slam => kind.slam().map(|s| s.tell),
                    Feat::Spell => kind.spell().map(|s| s.tell),
                    Feat::Summons => kind.summons().map(|s| s.tell),
                    Feat::Lob => kind.lob().map(|l| l.tell),
                    Feat::Hook => kind.hook().map(|h| h.tell),
                    Feat::Blink => kind.blink().map(|b| b.tell),
                    Feat::Keen => kind.keen().map(|k| k.tell),
                    Feat::Dive => kind.burrow().map(|b| b.dive),
                    Feat::Erupt => kind.burrow().map(|b| b.tell),
                    Feat::Breath => kind.breath().map(|b| b.tell),
                };
                out.extend(tell.map(|call| call.cue().at(pos)));
            }
            Event::EnemyFeatDone { kind, feat, pos } => {
                let sound = match feat {
                    Feat::Slam => kind.slam().map(|s| s.sound),
                    Feat::Spell => None,
                    Feat::Summons => kind.summons().map(|s| s.sound),
                    // An imp's throw. Its landing is told by its own event.
                    Feat::Lob => kind.lob().map(|_| Call::new(SoundId::ThrowImp)),
                    Feat::Hook => kind.hook().map(|h| h.sound),
                    // Told by its own event, once it is out.
                    Feat::Blink => None,
                    Feat::Keen => kind.keen().map(|k| k.sound),
                    // It is gone: what is heard next is where it comes up.
                    Feat::Dive => None,
                    Feat::Erupt => kind.burrow().map(|b| b.sound),
                    Feat::Breath => kind.breath().map(|b| b.sound),
                };
                out.extend(sound.map(|call| call.cue().at(pos)));
            }
            // An enemy gone from one place and out at another: the air
            // closing where it was, and then its jeer from where it is.
            Event::EnemyBlinked { kind, from, to } => {
                if let Some(blink) = kind.blink() {
                    out.push(Cue::new(SoundId::GoneImp).at(from));
                    out.push(blink.sound.cue().at(to).delay(OUT_AFTER));
                }
            }
            // A wall stopping it: a body slammed into stone, heaviest for
            // the brute. Any reel that follows says so itself.
            Event::EnemyCrashed { kind, pos } => out.push(kind.def().voice.crash.cue().at(pos)),
            // A spring aside from a shot: claws scrabbling on the stone.
            Event::EnemySidestepped { kind, pos } => {
                out.push(kind.def().voice.sidestep.cue().at(pos));
            }
            // The string or the spell let go, over where it stands.
            Event::EnemyShot { shot, pos, .. } => out.push(match shot {
                ShotKind::Arrow => Cue::new(SoundId::BowRelease).at(pos),
                ShotKind::Bolt => Cue::new(SoundId::BoltRelease).at(pos).rate(0.94),
                ShotKind::Bullet => Cue::new(SoundId::Gunshot).at(pos),
                // No enemy throws one: it is heard as a trap's would be.
                ShotKind::Dart => Cue::new(SoundId::DartRelease).at(pos),
            }),
            // Thrown off balance: a heavy jolt, and the thing itself
            // crying out in its own voice, deeper and louder than at a blow
            // that only hurts it. A pack thrown off
            // its feet at once (a war cry, which they answer once its
            // bellow is heard) is a few of them, one after another, the
            // later ones softer.
            Event::EnemyStaggered { kind, pos } => {
                if staggered < MAX_BLOWS {
                    let first = if landed == Some(Skill::WarCry) {
                        AFTER_CRY
                    } else {
                        0.0
                    };
                    let at = first + STAGGER_SPREAD * staggered as f32;
                    let soft = if staggered == 0 { 1.0 } else { 0.6 };
                    out.push(
                        Cue::new(SoundId::Thump)
                            .at(pos)
                            .gain(0.8 * soft)
                            .rate(0.85)
                            .delay(at),
                    );
                    out.push(
                        kind.def()
                            .voice
                            .hurt
                            .rate(REEL_RATE)
                            .cue()
                            .at(pos)
                            .gain(REEL_GAIN * soft)
                            .delay(at + 0.04),
                    );
                }
                staggered += 1;
            }
            // The body thrown through the air: the follow-through, lower.
            Event::DodgeStarted => out.push(Cue::new(SoundId::Miss).gain(0.85).rate(0.8)),
            Event::Blocked { damage } => {
                let heft = (damage / 10.0).clamp(0.0, 1.0);
                out.push(Cue::new(SoundId::Block).gain(0.8 + 0.2 * heft));
            }
            Event::Parried => out.push(Cue::new(SoundId::Parry)),
            Event::GuardBroken => out.push(Cue::new(SoundId::GuardBreak)),
            Event::OutOfStamina => out.push(Cue::new(SoundId::Deny).gain(0.6).rate(0.85)),
            // The skills: in place of a swing as one starts, its own sound
            // as it takes effect, and a soft deny as one is refused.
            Event::SkillStarted { skill } => out.extend(skill_started_cue(skill, hand)),
            Event::SkillLanded { skill, .. } => {
                landed = Some(skill);
                out.extend(skill_landed_cue(skill, hand));
            }
            Event::SkillRefused { why, .. } => out.extend(skill_refused_cue(why)),
            Event::PropStruck { kind, pos } => props.push(prop_cue(kind, pos, false)),
            Event::PropBroken { kind, pos, .. } => props.push(prop_cue(kind, pos, true)),
            // A worn enchant doing its work. Each sound once a tick: a blow
            // through a pack, or a heavy felling three, is one riposte or
            // one coin, and a dodge and a kill both giving stamina back in
            // the same moment are one breath.
            Event::Proc { enchant } => {
                if let Some(cue) = enchant_cue(enchant)
                    && !enchanted.contains(&cue.id)
                {
                    enchanted.push(cue.id);
                    out.push(cue);
                }
            }
            // What the later classes' skills tell of beyond their starting
            // and landing.
            Event::SkillEnded { skill } => out.extend(skill_ended_cue(skill)),
            // Driven into a wall or into another: its own hurt is heard
            // with it, as any blow's is.
            Event::Slammed { pos, .. } => out.push(Cue::new(SoundId::PalmSlam).at(pos)),
            // Under the blow it goes out in, and deeper for more of it.
            Event::ForceLoosed { damage } => {
                let heft = (damage / FULL_FORCE).clamp(0.0, 1.0);
                out.push(
                    Cue::new(SoundId::ForceLoosed)
                        .gain(0.5 + 0.5 * heft)
                        .rate(1.1 - 0.15 * heft),
                );
            }
            Event::Marked { pos, .. } => out.push(Cue::new(SoundId::MarkSettles).at(pos)),
            // These come too often to be heard each time: see [`Hints`].
            Event::Perk { .. } | Event::Bled { .. } => {}
            // A passive's blast: the raised's burst, higher and drier for a
            // small one and as deep for one as wide.
            Event::Blast { pos, radius } => {
                burst = true;
                let size = (radius / UNBIND_RADIUS).clamp(0.0, 1.0);
                out.push(
                    Cue::new(SoundId::RaisedBurst)
                        .at(pos)
                        .gain(0.4 + 0.5 * size)
                        .rate(MAX_REPITCH - (MAX_REPITCH - 1.0) * size)
                        .delay(RAISED_SPREAD * raised_burst as f32),
                );
                raised_burst += 1;
            }
            // The raised going off, one after another and each from where it
            // stood; what they catch is heard under it.
            Event::AllyBurst { pos, .. } => {
                burst = true;
                let soft = if raised_burst == 0 { 1.0 } else { 0.85 };
                out.push(
                    Cue::new(SoundId::RaisedBurst)
                        .at(pos)
                        .gain(soft)
                        .delay(RAISED_SPREAD * raised_burst as f32),
                );
                raised_burst += 1;
            }
            // The thrust, on the heels of the parry's ring.
            Event::Countered { .. } => {
                countered = true;
                out.push(Cue::new(SoundId::Counter).delay(COUNTER_AFTER));
            }
            Event::PoisonSpent { pos, share, .. } => {
                let gain = 0.45 + 0.55 * share.clamp(0.0, 1.0);
                out.push(
                    Cue::new(SoundId::PoisonSpent)
                        .at(pos)
                        .gain(gain)
                        .delay(SPENT_AFTER),
                );
            }
        }
    }
    // Anything struck with nothing after it to say how: a plain blow; or,
    // caught in a nova or a bloat's burst, a blow under it as under a
    // bolt's.
    let gain = if burst || landed == Some(Skill::Nova) {
        0.45
    } else {
        0.8
    };
    let from = out.len();
    let after = blows(&mut struck, &mut out, gain, 1.0, BLOW_SPREAD);
    // What En Garde's answer strikes is struck once the point is there.
    if countered {
        for cue in &mut out[from..] {
            cue.delay += COUNTER_LANDS;
        }
    }
    smashed(&mut props, &mut out, after);
    out.extend(felled);
    out
}

/// The sound of what the use key did, if any.
pub fn use_cue(used: Used, chests: &[Chest]) -> Option<Cue> {
    match used {
        // What was taken is heard as what it is made of: see `handle_cue`.
        // One that was no chest speaks for itself.
        Used::Nothing | Used::Took(_) | Used::Sprung => None,
        Used::PackFull | Used::Sealed => Some(Cue::new(SoundId::Deny)),
        Used::OpenedChest(i) => {
            let cue = Cue::new(SoundId::ChestOpen);
            Some(chests.get(i).map_or(cue, |c| cue.at(c.pos)))
        }
        Used::Altar(_) => Some(Cue::new(SoundId::AltarTouched)),
        Used::Stairs => Some(Cue::new(SoundId::Stairs)),
        // The portal and the townsfolk speak for themselves (see
        // `portal_cue`, `greet_cue` and `turned_away_cue`).
        Used::Portal | Used::Dealt(_) | Used::TurnedAway(_) => None,
        Used::SecretDoor(x, y) => {
            Some(Cue::new(SoundId::SecretDoor).at(Vec2::new(x as f32 + 0.5, y as f32 + 0.5)))
        }
        Used::PulledLever(x, y) => {
            Some(Cue::new(SoundId::LeverPull).at(Vec2::new(x as f32 + 0.5, y as f32 + 0.5)))
        }
        Used::Unbarred(x, y) => {
            Some(Cue::new(SoundId::DoorUnbar).at(Vec2::new(x as f32 + 0.5, y as f32 + 0.5)))
        }
        // STAND-IN: `SoundId::TorchSnuffed`, once there is one.
        Used::Snuffed(_) => Some(Cue::new(SoundId::DoorHeld)),
        // The player's own shoulder to it: heard where they are.
        Used::Held(..) => Some(Cue::new(SoundId::DoorHeld)),
    }
}

/// What is done with a thing in the hand, and so how fully the sound of
/// what it is made of is played.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Handling {
    /// Taken from the floor.
    Taken,
    /// Put on or taken in hand to fight with: the fullest there is.
    PutOn,
    TakenOff,
    /// Put on the belt.
    Belted,
    /// Let fall: lower and duller.
    Dropped,
    /// Bought or sold: a hair after the coin.
    Traded,
    /// Picked up or put down within the pack: hardly there.
    Moved,
}

impl Handling {
    #[cfg(test)]
    const ALL: [Handling; 7] = [
        Self::Taken,
        Self::PutOn,
        Self::TakenOff,
        Self::Belted,
        Self::Dropped,
        Self::Traded,
        Self::Moved,
    ];

    /// How fast it is played, how loud beside the sound's own level, and
    /// after how many seconds.
    const fn played(self) -> (f32, f32, f32) {
        match self {
            Self::Taken => (1.03, 1.0, 0.0),
            Self::PutOn => (1.0, 1.4, 0.0),
            Self::TakenOff => (0.94, 0.8, 0.0),
            Self::Belted => (1.06, 0.85, 0.0),
            Self::Dropped => (0.8, 0.8, 0.0),
            Self::Traded => (1.0, 0.8, 0.09),
            Self::Moved => (1.1, 0.35, 0.0),
        }
    }
}

/// The sound of what `item` is made of, and how fast it plays: heavy iron
/// is a blade's sound, slower.
fn made_of(item: &Item) -> (SoundId, f32) {
    use SoundId::*;
    use WeaponKind as W;
    let id = match item.kind {
        ItemKind::Armour { .. } => match Base::of_item(item).and_then(|b| b.def().make) {
            Some(Make::Plate) => HandlePlate,
            Some(Make::Mail) => HandleMail,
            Some(Make::Cloth) => HandleCloth,
            Some(Make::Leather) | None => HandleLeather,
        },
        ItemKind::Weapon { kind, .. } => match kind {
            W::Sword | W::Axe | W::Dagger | W::Spear => HandleBlade,
            W::Mace | W::Greataxe | W::Warhammer => return (HandleBlade, 0.86),
            W::Bow | W::Crossbow | W::Staff | W::Wand | W::Quarterstaff => HandleWood,
        },
        ItemKind::OffHand { kind, .. } => match kind {
            OffHandKind::Shield | OffHandKind::Focus | OffHandKind::Torch => HandleWood,
        },
        ItemKind::Back { kind, .. } => match kind {
            BackKind::Cloak => HandleCloth,
            BackKind::Quiver => HandleLeather,
        },
        ItemKind::Amulet | ItemKind::Ring | ItemKind::Trinket | ItemKind::Valuable(_) => {
            HandleJewel
        }
        // A horn or a tooth.
        ItemKind::Trophy => HandleWood,
        // Panes in an iron cage: a bottle's sound, bigger.
        ItemKind::Lantern => return (HandleGlass, 0.86),
        ItemKind::Consumable(what) => match what {
            Consumable::HealthPotion(_)
            | Consumable::ManaPotion(_)
            | Consumable::SightElixir
            | Consumable::VenomVial
            | Consumable::FrostFlask => HandleGlass,
            // Stoneware and tin: duller than glass.
            Consumable::FightersTonic | Consumable::BarbedOil => return (HandleGlass, 0.86),
            Consumable::Waystone => HandleWood,
            Consumable::SmokeBomb | Consumable::BlackCandle => HandleLeather,
            Consumable::FloorChart => HandleCloth,
        },
    };
    (id, 1.0)
}

/// `item` handled, heard as what it is made of by the player alone.
pub fn handle_cue(item: &Item, how: Handling) -> Cue {
    let (id, pace) = made_of(item);
    let (rate, gain, delay) = how.played();
    Cue::new(id).rate(rate * pace).gain(gain).delay(delay)
}

/// Something a screen will not do: the deny, softer than in the dungeon.
pub fn refused_cue() -> Cue {
    Cue::new(SoundId::Deny).gain(0.7)
}

/// Seconds a rare find's landing waits after the deed that laid it: clear
/// of the blow and the first of the death cry, or of the chest's lid.
pub const DROP_DELAY: f32 = 0.35;

/// A relic rings as a legendary does, but deeper and a little louder.
const RELIC_RATE: f32 = 0.84;
const RELIC_GAIN: f32 = 1.12;

/// Something of `rarity`, or a `relic`, landing at `pos`, heard by a player at `me`, if it
/// is rare enough to say anything. It is the best news in the dungeon and
/// is not to be missed: like a gate, it is heard from the way it lies and
/// nearer than it is.
pub fn drop_cue(rarity: Rarity, relic: bool, pos: Vec2, me: Vec2) -> Option<Cue> {
    let id = match rarity {
        Rarity::Common | Rarity::Uncommon => return None,
        Rarity::Rare => SoundId::DropRare,
        Rarity::Epic => SoundId::DropEpic,
        Rarity::Legendary => SoundId::DropLegendary,
    };
    let at = drawn_near(pos, me, DROP_NEAR, DROP_FAR);
    let cue = Cue::new(id).at(at).delay(DROP_DELAY);
    Some(if relic {
        cue.rate(RELIC_RATE).gain(RELIC_GAIN)
    } else {
        cue
    })
}

/// Where something at `pos` is heard from by a player at `me` when it is to
/// carry: the way it lies, as far off as it is up to `near` tiles, and past
/// that at `share` of the rest of the way.
fn drawn_near(pos: Vec2, me: Vec2, near: f32, share: f32) -> Vec2 {
    let off = pos - me;
    let far = off.length();
    me + off.normalize_or_zero() * far.min(near + (far - near).max(0.0) * share)
}

/// How a rare find carries (see [`drawn_near`]).
const DROP_NEAR: f32 = 1.8;
const DROP_FAR: f32 = 0.12;

/// A gate is heard from as far off as it is up to the first of these, in
/// tiles, and past it at this share of the rest of the way: a lever may
/// open one at the other end of the floor, and its din is how the player
/// knows which way to look.
const GATE_NEAR: f32 = 4.0;
const GATE_FAR: f32 = 0.15;

/// A gate at `gate` grinding open, heard by a player at `me` from the way
/// it lies, and louder for its distance than anything else would be.
pub fn gate_cue(gate: Vec2, me: Vec2) -> Cue {
    let far = gate.distance(me);
    Cue::new(SoundId::GateOpen)
        .gain(1.0 + (far / 8.0).min(1.0))
        .at(drawn_near(gate, me, GATE_NEAR, GATE_FAR))
}

/// The sound of drinking from the belt, if anything was there.
pub fn drink_cue(drink: &crate::potions::Drink) -> Option<Cue> {
    use crate::potions::Drink;
    match drink {
        Drink::Drank(_) => Some(Cue::new(SoundId::Drink)),
        Drink::Refused(_) => Some(Cue::new(SoundId::Deny)),
        Drink::Nothing => None,
    }
}

/// The sound of using `what` from the belt, as it went. What is not drunk is
/// heard as itself, unless something it does is heard already: a stone as
/// its portal tearing open, a bomb and a frost flask as they burst.
pub fn used_cue(what: Option<Consumable>, drink: &crate::potions::Drink) -> Option<Cue> {
    use crate::potions::Drink;
    let id = match (what, drink) {
        (
            Some(Consumable::Waystone | Consumable::SmokeBomb | Consumable::FrostFlask),
            Drink::Drank(_),
        ) => return None,
        (Some(Consumable::BlackCandle), Drink::Drank(_)) => SoundId::CandleLit,
        (Some(Consumable::FloorChart), Drink::Drank(_)) => SoundId::ChartOpened,
        (Some(Consumable::BarbedOil), Drink::Drank(_)) => SoundId::OilWiped,
        _ => return drink_cue(drink),
    };
    Some(Cue::new(id))
}

// Resting (spec 4.2a), each heard by the player alone.

/// Settling down to a rest of `kind`, as it begins: it is over by the time
/// the player gets up.
pub fn rest_cue(kind: crate::rest::Kind) -> Option<Cue> {
    use crate::rest::Kind;
    Some(Cue::new(match kind {
        Kind::Short => SoundId::RestShort,
        Kind::Long => SoundId::RestLong,
    }))
}

/// Getting up from a rest of `kind`, its buff on.
pub fn rested_cue(kind: crate::rest::Kind) -> Option<Cue> {
    use crate::rest::Kind;
    Some(Cue::new(match kind {
        Kind::Short => SoundId::RiseShort,
        Kind::Long => SoundId::RiseLong,
    }))
}

/// The buff of a rest of `kind` wearing off.
pub fn rest_worn_off_cue(kind: crate::rest::Kind) -> Option<Cue> {
    use crate::rest::Kind;
    Some(Cue::new(match kind {
        Kind::Short => SoundId::FadeShort,
        Kind::Long => SoundId::FadeLong,
    }))
}

/// Seconds a new level's bell waits: the deed that brought it (a death
/// cry, a lid, a door) is heard first, and the bell answers it.
pub const LEVEL_UP_DELAY: f32 = 0.3;

/// The sound of going up a level, if there is one: heard by the player
/// alone, not from anywhere in the world.
pub fn level_up_cue() -> Option<Cue> {
    Some(Cue::new(SoundId::LevelUp).delay(LEVEL_UP_DELAY))
}

// The traits' sounds (spec 4.6), each heard by the player alone.

/// The answer to the trait key, if it has one: the rage loosed, or too
/// little of it to loose. Nothing for a trait that is not loosed.
pub fn loose_cue(loosed: crate::traits::Loosed) -> Option<Cue> {
    use crate::traits::Loosed;
    match loosed {
        Loosed::Frenzy => Some(Cue::new(SoundId::RageLoosed)),
        Loosed::TooLittle => Some(Cue::new(SoundId::RageShort)),
        Loosed::Nothing => None,
    }
}

/// Seconds a surge's shimmer waits after the kill that brought it: the
/// death cry is heard first, and the shimmer glints over its tail.
pub const SURGE_DELAY: f32 = 0.15;

/// A Powersurge taking a kill by magic (its Wisdom and Intelligence
/// added): a brief bright shimmer, once however many fell in the tick.
pub fn surge_cue() -> Option<Cue> {
    Some(Cue::new(SoundId::Surge).delay(SURGE_DELAY))
}

/// The Swashbuckler's flintlock loaded again: its cock drawn back.
pub fn flintlock_ready_cue() -> Cue {
    Cue::new(SoundId::FlintlockReady)
}

/// The trait's key pressed while the flintlock is empty: the quiet deny,
/// as a skill that is not ready has.
pub fn flintlock_dry_cue() -> Cue {
    Cue::new(SoundId::Deny).gain(0.5)
}

// The enchants' sounds (spec 4.5), each heard by the player alone.

/// Seconds an enchant's sound waits after the blow it rode on: the blow's
/// own crack is heard first and the enchant over its tail.
pub const ENCHANT_AFTER_BLOW: f32 = 0.03;
/// Seconds an enchant's sound waits after the kill it rode on: the death
/// cry has begun (see [`DEATH_AFTER`]), and what the kill gave back is
/// heard over it, as a surge is.
pub const ENCHANT_AFTER_KILL: f32 = SURGE_DELAY;

/// What a worn enchant sounds like when it does its work (an
/// [`Event::Proc`]), if it says anything. Riposte rings over the blow after
/// a parry and Ambush knocks deep under a blow on the unaware; Thorns
/// rasps over a blow taken or blocked, as it bites back at whoever dealt
/// it; Flurry's ratchet tightens on the hit that fills its count. Feint
/// borrows Riposte's ring, a little lower, for a dodge that does some of a
/// parry's work, and Resolve borrows the ratchet, a little lower, for a
/// block that winds the skills on. Practised borrows the ring too, a little
/// higher, for a blade made keen as a skill is begun. Brittle borrows
/// Thorns' splintering, higher, for a frozen footing giving way, and Rimed
/// the shimmer of a surge, higher and softer, for frost taking hold. Stamina given back
/// is a breath drawn in, whether a dodge (Slipstream, a little quicker, as
/// the dash is still going) or a kill (Reaver) gave it; and Bracing is a
/// slower one, taken as the cork comes out, before the first swallow. After
/// a kill, mana drawn in
/// (Siphoning) and then a coin flicked (Plunder) follow one another, so a
/// kill that does all three is three small sounds, not one smear. The
/// steady enchants (Leeching, Cruel and the like) say nothing, and nor does
/// Contagion, whose poison or mark is heard taking hold. Two that share a
/// sound are heard as one in a tick, as the first of them.
///
/// Every enchant is named here, so a new one must say whether it makes a
/// sound before the game builds.
pub fn enchant_cue(enchant: Enchant) -> Option<Cue> {
    use SoundId as S;
    Some(match enchant {
        Enchant::Riposte => Cue::new(S::Riposte).delay(ENCHANT_AFTER_BLOW),
        Enchant::Ambush => Cue::new(S::Ambush),
        Enchant::Thorns => Cue::new(S::Thorns).delay(ENCHANT_AFTER_BLOW),
        Enchant::Flurry => Cue::new(S::Flurry).delay(ENCHANT_AFTER_BLOW),
        Enchant::Slipstream => Cue::new(S::Breath).rate(1.08).delay(0.06),
        Enchant::Feint => Cue::new(S::Riposte).rate(0.9).delay(ENCHANT_AFTER_BLOW),
        Enchant::Resolve => Cue::new(S::Flurry).rate(0.9).delay(ENCHANT_AFTER_BLOW),
        Enchant::Practised => Cue::new(S::Riposte).rate(1.12).delay(ENCHANT_AFTER_BLOW),
        Enchant::Bracing => Cue::new(S::Breath).rate(0.9).delay(0.06),
        Enchant::Reaver => Cue::new(S::Breath).delay(ENCHANT_AFTER_KILL),
        Enchant::Brittle => Cue::new(S::Thorns).rate(1.15).delay(ENCHANT_AFTER_BLOW),
        Enchant::Rimed => Cue::new(S::Surge)
            .rate(1.15)
            .gain(0.9)
            .delay(ENCHANT_AFTER_BLOW),
        Enchant::Siphoning => Cue::new(S::Siphon).delay(ENCHANT_AFTER_KILL + 0.05),
        Enchant::Plunder => Cue::new(S::Plunder).delay(ENCHANT_AFTER_KILL + 0.12),
        Enchant::Contagion
        | Enchant::Leeching
        | Enchant::Cruel
        | Enchant::GiantSlayer
        | Enchant::Steady
        | Enchant::Berserk
        | Enchant::Rending
        | Enchant::Defiant
        | Enchant::Pack
        | Enchant::Vigil => return None,
    })
}

// [Town]'s own sounds, and the portals'. Each is heard by the player alone
// unless it says where it is.

/// A portal tearing open at `pos` (a layer's boss has fallen): a rip and a
/// swell, heard from where it opens. Its hum is the ambience's, from then
/// on (see [`ambience::Around::portals`]).
pub fn portal_open_cue(pos: Vec2) -> Option<Cue> {
    Some(Cue::new(SoundId::PortalOpen).at(pos))
}

/// Stepping through a portal: a rush that swells as the view goes black,
/// carries through the dark and falls away as the new place comes in.
/// Played as the player steps in, by the player alone.
pub fn portal_cue() -> Option<Cue> {
    Some(Cue::new(SoundId::PortalThrough))
}

/// Coin up to this is a few coins, a clink; this or more is a fistful
/// poured out.
pub const FEW_COINS: u64 = 20;
/// Coin past this sounds no bigger.
pub const HEAP_OF_COINS: u64 = 200;

/// How far `amount` is from `lo` to `hi`, 0..1, as the ear hears it: twice
/// as much is as big a step wherever it starts.
fn coin_growth(amount: u64, lo: u64, hi: u64) -> f32 {
    let (lo, hi) = (lo as f32, hi as f32);
    ((amount as f32).clamp(lo, hi) / lo).ln() / (hi / lo).ln()
}

/// `amount` coin changing hands in [Town], paid or spent. A few coins
/// clink on the counter; a fistful pours; within each, more is a little
/// louder, so more coin never sounds like less. No coin, no sound. Coin
/// found is another thing, and rings: see [`find_cue`].
pub fn coins_cue(amount: u64) -> Option<Cue> {
    if amount == 0 {
        return None;
    }
    let grow = |lo, hi| coin_growth(amount, lo, hi);
    Some(if amount < FEW_COINS {
        Cue::new(SoundId::CoinClink).gain(0.7 + 0.3 * grow(1, FEW_COINS))
    } else {
        Cue::new(SoundId::CoinSpill).gain(0.8 + 0.2 * grow(FEW_COINS, HEAP_OF_COINS))
    })
}

/// The sizes of a find, smallest first: the least coin of each, and its
/// sound. They fall where the dungeon's deeds do (see [`crate::purse`]). On
/// the first floors an ordinary kill pays a coin or a couple, a chest a few,
/// an elite a few or a handful and a sub-boss a purse; a first layer's boss
/// pays a hoard. Everything pays more further down, and moves up with it.
pub const FINDS: [(u64, SoundId); 7] = [
    (1, SoundId::FindCoin),
    (2, SoundId::FindPair),
    (5, SoundId::FindFew),
    (12, SoundId::FindHandful),
    (35, SoundId::FindPurse),
    (100, SoundId::FindTrove),
    (250, SoundId::FindHoard),
];
/// A find past this sounds no bigger.
pub const GREATEST_FIND: u64 = 1000;
/// Seconds a find waits after the deed that paid it: the blow lands and the
/// death cry begins (or the lid starts up), and the coin answers.
pub const FIND_DELAY: f32 = SURGE_DELAY;
/// The gain of the least coin of a size beside the most: a decibel, the
/// step from one size's tier to the next's, so a find grows louder smoothly.
const FIND_LEAST: f32 = 0.891;

/// `amount` coin found: a coin rings once, a few jingle, a hoard comes down
/// in a long bright cascade. Each size has more coins in it than the one
/// before, lasts longer and is brighter and louder, and within a size more
/// is a little louder, so more coin never sounds like less. No coin, no
/// sound. Everything found in one tick should be asked for at once: several
/// kills together are one bigger find, not several small ones on top of
/// each other.
pub fn find_cue(amount: u64) -> Option<Cue> {
    let size = FINDS.iter().rposition(|&(least, _)| least <= amount)?;
    let (least, id) = FINDS[size];
    let most = FINDS.get(size + 1).map_or(GREATEST_FIND, |next| next.0);
    let gain = FIND_LEAST + (1.0 - FIND_LEAST) * coin_growth(amount, least, most);
    Some(Cue::new(id).gain(gain).delay(FIND_DELAY))
}

/// Something learned from the trainer: a small bronze bell, struck three
/// times, by the player alone.
pub fn train_cue() -> Option<Cue> {
    Some(Cue::new(SoundId::Train))
}

/// One of the townsfolk at `pos` greeting a player who starts to deal with
/// them: the merchant's hum or the trainer's grunt, from where they stand.
pub fn greet_cue(role: crate::town::Role, pos: Vec2) -> Option<Cue> {
    let (id, rate) = match role {
        crate::town::Role::Merchant => (SoundId::GreetMerchant, 1.0),
        crate::town::Role::Trainer => (SoundId::GreetTrainer, 1.0),
        // The jeweller hums a greeting as the merchant does, pitched up:
        // a smaller, brisker voice, until it has one of its own.
        crate::town::Role::Jeweller => (SoundId::GreetMerchant, 1.1),
        // And the smuggler's is lower and slower, under the breath.
        crate::town::Role::Smuggler => (SoundId::GreetMerchant, 0.9),
    };
    Some(Cue::new(id).at(pos).rate(rate))
}

/// One of the townsfolk at `pos` turning a Thief away: a short grunt, with
/// nothing of a greeting in it.
pub fn turned_away_cue(pos: Vec2) -> Option<Cue> {
    Some(Cue::new(SoundId::GreetTrainer).at(pos).rate(1.1))
}

/// How a sound at a place is heard from the listener.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Heard {
    pub gain: f32,
    pub pan: f32,
    pub cutoff: f32,
    pub reverb: f32,
}

/// Distance in tiles inside which a sound is at full level.
const NEAR: f32 = 1.2;
/// Distance past which nothing is heard.
const FAR: f32 = 24.0;
/// Reverb send of the player's own sounds: a hint of the room, some 20 dB
/// under the dry sound.
const OWN_REVERB: f32 = 0.15;
/// The least of a gunshot that goes to the room.
const SHOT_REVERB: f32 = 0.35;
/// How much more of a sound goes to the room as it fades with distance.
const FAR_REVERB: f32 = 0.4;

/// How `at` is heard by `listener`: quieter, darker and wetter with
/// distance, panned by where it lies against the facing, dulled a little
/// from behind and much more through a wall (`occluded`).
pub fn place(listener: Listener, at: Option<Vec2>, occluded: bool) -> Heard {
    let Some(at) = at else {
        return Heard {
            gain: 1.0,
            pan: 0.0,
            cutoff: 20_000.0,
            reverb: OWN_REVERB,
        };
    };
    let offset = at - listener.pos;
    let d = offset.length();
    if !d.is_finite() || d >= FAR {
        return Heard {
            gain: 0.0,
            pan: 0.0,
            cutoff: 20_000.0,
            reverb: 0.0,
        };
    }
    // Inverse distance, eased to nothing at the far edge.
    let edge = 1.0 - (d / FAR).powi(4);
    let mut gain = (NEAR / d.max(NEAR)).powf(1.1) * edge;
    let right = Vec2::new(listener.yaw.cos(), listener.yaw.sin());
    let forward = Vec2::new(listener.yaw.sin(), -listener.yaw.cos());
    let dir = offset.try_normalize().unwrap_or(forward);
    // Close up, a sound is all round the head rather than to one side.
    let pan = 0.8 * dir.dot(right) * (d / 0.4).min(1.0);
    let behind = (-dir.dot(forward)).max(0.0);
    let mut cutoff = 16_000.0 / (1.0 + 0.18 * d) * (1.0 - 0.4 * behind);
    let mut reverb = OWN_REVERB + FAR_REVERB * (1.0 - gain).clamp(0.0, 1.0);
    if occluded {
        gain *= 0.45;
        cutoff *= 0.3;
        reverb += 0.15;
    }
    Heard {
        gain,
        pan,
        cutoff: cutoff.max(300.0),
        reverb: reverb.min(1.0),
    }
}

/// Picks one of `n` variants other than `last`, so the same one never
/// plays twice running.
pub fn pick_variant(rng: &mut Rng, n: usize, last: Option<usize>) -> usize {
    match (n, last) {
        (0, _) => 0,
        (1, _) => 0,
        (n, Some(last)) if last < n => {
            let k = rng.below(n - 1);
            if k >= last { k + 1 } else { k }
        }
        (n, _) => rng.below(n),
    }
}

/// Tiles between footsteps at `speed` tiles per second: longer strides
/// when running, but more of them each second. A walk falls a little under
/// two steps a second, a sprint near three.
fn stride(speed: f32) -> f32 {
    0.65 + 0.12 * speed
}

/// What the player's feet come down on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ground {
    /// Dressed stone: the cellars and the crypt.
    Stone,
    /// The floorboards of rooms people lived in.
    Boards,
    /// Bare earth and living rock, wet and loose: the caves, and rooms whose
    /// paving has gone.
    Grit,
    /// The burning deep's black, burnt stone.
    Cinder,
    /// [Town]'s square, in the open air.
    Cobbles,
}

impl Ground {
    /// A floor of `finish`, by what it is laid with.
    pub fn of(finish: &crate::strata::Finish) -> Self {
        use crate::textures::layer;
        match finish.floors {
            layer::BOARD_SET => Ground::Boards,
            layer::CAVE_FLOORS => Ground::Grit,
            layer::DEEP_FLOORS => Ground::Cinder,
            _ => Ground::Stone,
        }
    }
}

/// What the player is as they go, as far as it is heard.
pub struct Body<'a> {
    /// Tiles walked this tick.
    pub walked: f32,
    /// What is under them, and the make of the armour on their chest if there
    /// is any: looked up only when a foot lands, or in a dodge.
    pub ground: &'a dyn Fn() -> Ground,
    pub worn: &'a dyn Fn() -> Option<Make>,
    /// Their share of health left, from 0 to 1.
    pub health: f32,
    /// Whose voice they have.
    pub race: Race,
}

/// `cue` as one of `race` is heard to make it, if it is the player's own
/// voice: in the race's own pitch. That goes further than [`VOICE_RATES`],
/// for a gnome is meant to squeak. A skeleton has no throat to cry out with,
/// and rattles as the dungeon's do.
fn voiced(cue: Cue, race: Race) -> Cue {
    let id = match (cue.id, race) {
        (SoundId::PlayerHurt, Race::Skeleton) => SoundId::HurtSkeleton,
        (SoundId::PlayerDeath, Race::Skeleton) => SoundId::DeathSkeleton,
        (
            SoundId::PlayerHurt
            | SoundId::PlayerDeath
            | SoundId::Breath
            | SoundId::IronBreath
            | SoundId::WarCry,
            _,
        ) => cue.id,
        _ => return cue,
    };
    Cue {
        id,
        rate: cue.rate * race.def().voice,
        ..cue
    }
}

/// The player's foot landing on `ground` at `speed` tiles per second. A
/// sprint lands harder than a walk and a little higher.
pub fn step_cue(ground: Ground, speed: f32) -> Cue {
    use crate::player::{RUN_SPEED, WALK_SPEED};
    let hurry = ((speed - WALK_SPEED) / (RUN_SPEED - WALK_SPEED)).clamp(0.0, 1.0);
    let cue = match ground {
        Ground::Stone => Cue::new(SoundId::Footstep),
        // The same boot, on something that gives under it: lower, and duller.
        Ground::Boards => Cue::new(SoundId::Footstep).rate(0.78).gain(1.1),
        Ground::Grit => Cue::new(SoundId::StepGrit),
        Ground::Cinder => Cue::new(SoundId::StepCinder),
        Ground::Cobbles => Cue::new(SoundId::StepCobble),
    };
    let rate = cue.rate * (1.0 + 0.06 * hurry);
    cue.gain(1.0 + 0.5 * hurry).rate(rate)
}

/// Seconds what is worn shifts after the foot that shook it.
const WORN_AFTER: f32 = 0.045;

/// What is worn shifting with a step, `right` foot or left: plate and mail
/// with both, one side a little more than the other, and leather only every
/// other. Cloth and bare skin say nothing.
pub fn worn_cue(worn: Option<Make>, right: bool) -> Option<Cue> {
    let id = match worn? {
        Make::Plate => SoundId::WornPlate,
        Make::Mail => SoundId::WornMail,
        Make::Leather if right => SoundId::WornLeather,
        Make::Leather | Make::Cloth => return None,
    };
    let gain = if right { 1.0 } else { 0.75 };
    Some(Cue::new(id).gain(gain).delay(WORN_AFTER))
}

/// All of it thrown sideways at once in a dodge.
pub fn worn_dodge_cue(worn: Option<Make>) -> Option<Cue> {
    let cue = worn_cue(worn, true)?;
    Some(cue.gain(2.6).rate(0.94).delay(0.02))
}

/// The share of health under which the player hears their own heart.
pub const FAINT: f32 = 0.3;

/// The player's heart with `health` of 1 left, and the seconds until it
/// beats again: louder and quicker the less there is. Nothing while there is
/// enough, and nothing for the dead.
pub fn heart_cue(health: f32) -> Option<(Cue, f32)> {
    if health <= 0.0 || health >= FAINT {
        return None;
    }
    let near = 1.0 - health / FAINT;
    let cue = Cue::new(SoundId::Heartbeat).gain(0.55 + 0.45 * near);
    Some((cue.rate(1.0 + 0.1 * near), 1.15 - 0.5 * near))
}

/// Plays the game's sounds. Silent (and nearly free) until [`Sfx::open`];
/// a silent one is what tests and headless runs get.
#[derive(Debug, Default)]
pub struct Sfx {
    audio: Audio,
    bank: Option<Bank>,
    /// The bank, while it is still rendering on another thread.
    pending: Option<Receiver<Bank>>,
    /// Pitch and level jitter, and variant choice. Its own stream.
    dice: Option<Rng>,
    last: Vec<Option<usize>>,
    /// Tiles left to walk before the next footstep.
    to_next_step: f32,
    /// Whether the last foot down was the right one.
    right_foot: bool,
    /// Seconds before the player's heart is heard again.
    to_next_beat: f32,
    /// The volume is all the way down: nothing is played at all.
    muted: bool,
    /// Who has cried out in pain lately.
    cries: Cries,
    /// The passives' own small sounds.
    hints: Hints,
    /// A heavy swing is being held back.
    charging: bool,
    /// The dungeon's own noise, from one tick to the next.
    ambience: ambience::Ambience,
    /// The score, and the gain the player has set for it.
    score: score::Score,
    music: f32,
}

impl Sfx {
    /// Opens the sound output and starts rendering every sound on another
    /// thread; sounds asked for before that is done are skipped. With no
    /// device this is silent until there is one.
    pub fn open() -> Self {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(Bank::render());
        });
        Self {
            audio: Audio::open(),
            pending: Some(rx),
            dice: Some(Rng::for_floor(0x50_0D, 0, 0x5F_C0)),
            music: 1.0,
            ..Self::default()
        }
    }

    /// Sets the master gain everything plays at (see
    /// [`crate::settings::volume_gain`]). At 0 nothing plays at all.
    pub fn set_volume(&mut self, gain: f32) {
        self.muted = gain <= 0.0;
        self.audio.set_master(gain.max(0.0));
    }

    /// Sets the gain the score plays at, under the master's. At 0 none of it
    /// is heard. A change is heard at once, though the world stand still.
    pub fn set_music(&mut self, gain: f32) {
        let gain = gain.max(0.0);
        if gain != self.music {
            self.music = gain;
            self.steer_score();
        }
    }

    /// Sends the score's beds where it last said they should be.
    fn steer_score(&self) {
        let Some(bank) = &self.bank else { return };
        for (slot, clip, play) in score_play(bank, &self.score, self.music) {
            self.audio.bed(slot, clip, play);
        }
    }

    /// Whether anything can be heard.
    fn ready(&mut self) -> bool {
        self.audio.mend();
        if !self.audio.is_live() || self.muted {
            return false;
        }
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(bank) => {
                    self.bank = Some(bank);
                    self.pending = None;
                }
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => self.pending = None,
            }
        }
        self.bank.is_some()
    }

    /// Plays `cue` as heard by `listener`; `occluded` says whether a wall
    /// stands between them.
    pub fn play(&mut self, cue: Cue, listener: Listener, occluded: bool) {
        let mut heard = place(listener, cue.at, occluded);
        // Nothing else fills the halls as powder does.
        if cue.id == SoundId::Gunshot {
            heard.reverb = heard.reverb.max(SHOT_REVERB);
        }
        self.play_heard(cue, heard);
    }

    /// Plays `cue` in the ears and not in the room: the hands on a screen,
    /// the heart. A screen that echoes off dungeon walls is an airy thing.
    pub fn play_close(&mut self, cue: Cue) {
        self.play_heard(
            cue,
            Heard {
                gain: 1.0,
                pan: 0.0,
                cutoff: 20_000.0,
                reverb: 0.0,
            },
        );
    }

    /// Plays `cue` heard as `heard`, wherever it says it is.
    pub fn play_heard(&mut self, cue: Cue, heard: Heard) {
        if !self.ready() {
            return;
        }
        let (Some(bank), Some(dice)) = (&self.bank, &mut self.dice) else {
            return;
        };
        let gain = cue.gain * heard.gain * dice.range(0.89, 1.0);
        if gain < 0.002 {
            return;
        }
        let clips = bank.variants(cue.id);
        if self.last.len() < SoundId::ALL.len() {
            self.last.resize(SoundId::ALL.len(), None);
        }
        let v = pick_variant(dice, clips.len(), self.last[cue.id.index()]);
        self.last[cue.id.index()] = Some(v);
        let gain = gain * bank.trim(cue.id, v);
        let spread = match cue.id {
            SoundId::Footstep | SoundId::StepGrit | SoundId::StepCinder | SoundId::StepCobble => {
                0.07
            }
            // Tuned to one another, and may ring together.
            SoundId::LevelUp | SoundId::DropRare | SoundId::DropEpic | SoundId::DropLegendary => {
                0.004
            }
            _ => SPREAD,
        };
        let Some(clip) = clips.get(v) else { return };
        self.audio.play(
            clip,
            Play {
                gain,
                pan: heard.pan,
                rate: cue.rate * dice.range(1.0 - spread, 1.0 + spread),
                reverb: heard.reverb,
                cutoff: heard.cutoff,
                delay: cue.delay,
            },
        );
    }

    /// One tick of the world, heard: the combat `events`, holding `hand`,
    /// and what `body` makes heard of itself: its feet, what is worn on it
    /// and, near death, its heart. `occluded(p)` says whether a wall stands
    /// between the listener and `p`.
    pub fn hear(
        &mut self,
        events: &[Event],
        hand: Hand,
        listener: Listener,
        body: &Body,
        dt: f32,
        occluded: impl Fn(Vec2) -> bool,
    ) {
        if !self.ready() {
            return;
        }
        let mut apart = self.cries.tick(events, dt);
        apart.extend(self.hints.tick(events, dt));
        for cue in cues_for(events, hand).into_iter().chain(apart) {
            let cue = voiced(cue, body.race);
            let blocked = cue.at.is_some_and(&occluded);
            self.play(cue, listener, blocked);
        }
        if self.footstep(body.walked, dt) {
            self.step(body, dt, listener);
        }
        if events.contains(&Event::DodgeStarted)
            && let Some(cue) = worn_dodge_cue((body.worn)())
        {
            self.play(cue, listener, false);
        }
        if let Some(cue) = self.heartbeat(body.health, dt) {
            self.play_close(cue);
        }
    }

    /// Told each tick whether the player is holding a heavy swing back: it is
    /// heard as they begin to.
    pub fn charging(&mut self, now: bool, listener: Listener) {
        if now && !self.charging {
            self.play(Cue::new(SoundId::HeavyDraw), listener, false);
        }
        self.charging = now;
    }

    /// One tick of the dungeon's own noise, heard from where `around`
    /// says: steers the beds and plays what the place lets fall (see
    /// [`ambience`]). `occluded(p)` says whether a wall stands between the
    /// listener and `p`.
    pub fn ambience(
        &mut self,
        around: &ambience::Around,
        dt: f32,
        occluded: impl Fn(Vec2) -> bool,
    ) {
        if !self.ready() {
            return;
        }
        let Some(dice) = &mut self.dice else { return };
        let orders = self.ambience.tick(around, dt, dice, occluded);
        if let Some(bank) = &self.bank {
            for order in &orders.beds {
                let (clip, play) = bed_play(bank, order);
                self.audio.bed(order.slot, clip, play);
            }
        }
        for spot in orders.spots {
            self.play_heard(spot.cue, spot.heard);
        }
    }

    /// One tick of the score, following `scene` (see [`score`]).
    pub fn score(&mut self, scene: &score::Scene, dt: f32) {
        if self.ready() && !self.score.tick(scene, dt).is_empty() {
            self.steer_score();
        }
    }

    /// A foot landing: the step, and what is worn shifting after it. The
    /// feet take turns, each a touch to its own side and no two alike.
    fn step(&mut self, body: &Body, dt: f32, listener: Listener) {
        self.right_foot = !self.right_foot;
        let side = if self.right_foot { 1.0 } else { -1.0 };
        let ground = (body.ground)();
        let cue = step_cue(ground, body.walked / dt);
        let own = place(listener, None, false);
        let heard = Heard {
            pan: 0.08 * side,
            // No walls in the open to give it back.
            reverb: if ground == Ground::Cobbles {
                0.3 * own.reverb
            } else {
                own.reverb
            },
            ..own
        };
        let rate = cue.rate * (1.0 + 0.015 * side);
        self.play_heard(cue.rate(rate), heard);
        if let Some(cue) = worn_cue((body.worn)(), self.right_foot) {
            self.play_heard(cue, heard);
        }
    }

    /// `dt` seconds of the player's heart with `health` left; the beat, when
    /// there is one to hear.
    fn heartbeat(&mut self, health: f32, dt: f32) -> Option<Cue> {
        let Some((cue, again)) = heart_cue(health) else {
            // The next time it is heard, it is heard at once.
            self.to_next_beat = 0.0;
            return None;
        };
        self.to_next_beat -= dt;
        if self.to_next_beat > 0.0 {
            return None;
        }
        self.to_next_beat = again;
        Some(cue)
    }

    /// Walks `walked` tiles in `dt` seconds; true when a foot lands.
    fn footstep(&mut self, walked: f32, dt: f32) -> bool {
        if walked <= 1e-4 || dt <= 0.0 {
            // Standing: the first step after this comes half a stride in.
            self.to_next_step = stride(0.0) * 0.5;
            return false;
        }
        self.to_next_step -= walked;
        if self.to_next_step <= 0.0 {
            self.to_next_step += stride(walked / dt);
            return true;
        }
        false
    }
}

/// The clip a bed order asks for, if any, and how it is played.
pub fn bed_play<'a>(bank: &'a Bank, order: &ambience::BedOrder) -> (Option<&'a Clip>, Play) {
    let found = order
        .what
        .and_then(|(id, v)| Some((bank.beds(id).get(v)?, bank.bed_trim(id, v))));
    let (clip, trim) = match found {
        Some((clip, trim)) => (Some(clip), trim),
        None => (None, 0.0),
    };
    let play = Play {
        gain: order.gain * trim,
        pan: order.pan,
        rate: order.rate,
        reverb: order.reverb,
        cutoff: order.cutoff,
        delay: clip.map_or(0.0, |c| order.start * c.seconds()),
    };
    (clip, play)
}

/// What the score is played at when it is turned all the way down: far under
/// the last bit of any device, so silence, but not the 0 at which the mixer
/// lets go of a bed. Its loops keep time while they are not heard.
const UNHEARD: f32 = 1e-12;

/// Where the score last said its beds should be, as [`bed_play`] has them,
/// at the gain `music`.
fn score_play<'a>(
    bank: &'a Bank,
    score: &'a score::Score,
    music: f32,
) -> impl Iterator<Item = (usize, Option<&'a Clip>, Play)> {
    score.said().iter().map(move |order| {
        let (clip, mut play) = bed_play(bank, order);
        play.gain *= music.max(UNHEARD);
        (order.slot, clip, play)
    })
}

/// Renders every variant of every sound to a 16-bit WAV in `dir`, plus a
/// short scene played through the real mixer (with its reverb and panning)
/// as `scene.wav`, and returns lines of measurements: one per clip, one per
/// moment of the scene, and the scene as a whole. The beds are written
/// too, once round each, and `ambience.wav` is most of a minute of the
/// dungeon left to itself (see [`hush`]); `score.wav` is the score alone,
/// through a fight and a boss (see [`score_scene`]); `skills.wav` is the
/// active skills among a pack (see [`skill_scene`]) and `later_skills.wav`
/// the later classes' (see [`later_skill_scene`]); `town.wav` is [Town], left to
/// itself and then dealt in and left by its portal (see [`town_scene`]);
/// `coins.wav` is coin found, a little to a hoard (see [`coin_scene`]);
/// `blinks.wav` is imps blinking about the player (see [`blink_scene`]);
/// `hazards.wav` is levers, gates, barred doors and dart traps (see
/// [`hazard_scene`]).
///
/// Levels are in dB. `loud` is a clip's own [`analysis::loudness`]; `m.pk`
/// and `m.ld` are its peak and loudness at the master, as it plays when the
/// listener stands right by it, before the room and the limiter.
pub fn audition(dir: &Path) -> std::io::Result<Vec<String>> {
    std::fs::create_dir_all(dir)?;
    let bank = Bank::render();
    let mut lines = vec![format!(
        "{:<20} {:>6} {:>6} {:>6} {:>7} {:>5} {:>5} {:>5} {:>6} {:>6} {:>6} {:>6}",
        "sound",
        "secs",
        "peak",
        "rms",
        "cent.Hz",
        "low",
        "mid",
        "high",
        "quiet",
        "loud",
        "m.pk",
        "m.ld"
    )];
    for &id in &SoundId::ALL {
        for (v, clip) in bank.variants(id).iter().enumerate() {
            let name = format!("{}_{}.wav", id.name(), v + 1);
            wav::write(&dir.join(&name), clip.samples(), dsp::RATE, 1)?;
            let s = analysis::measure(clip.samples());
            let loud = analysis::loudness(clip.samples());
            let at_master = analysis::db(bank.play_gain(id, v) * engine::audio::MASTER);
            lines.push(format!(
                "{:<20} {:>6.3} {:>6.3} {:>6.3} {:>7.0} {:>5.2} {:>5.2} {:>5.2} {:>6.2} {:>6.1} {:>6.1} {:>6.1}",
                format!("{}_{}", id.name(), v + 1),
                s.seconds,
                s.peak,
                s.rms,
                s.centroid,
                s.low,
                s.mid,
                s.high,
                s.quiet,
                loud,
                analysis::db(s.peak) + at_master,
                loud + at_master,
            ));
        }
    }
    lines.push(String::new());
    lines.push(format!(
        "{:<20} {:>6} {:>7} {:>5} {:>5} {:>5} {:>6}",
        "bed", "secs", "cent.Hz", "low", "mid", "high", "m.ld"
    ));
    for &id in &LoopId::ALL {
        for (v, clip) in bank.beds(id).iter().enumerate() {
            let name = format!("{}_{}", id.name(), v + 1);
            wav::write(
                &dir.join(format!("{name}.wav")),
                clip.samples(),
                LOOP_RATE,
                1,
            )?;
            // Measured at the render rate, each sample twice over.
            let full: Vec<f32> = clip
                .samples()
                .iter()
                .take(10 * LOOP_RATE as usize)
                .flat_map(|&x| [x, x])
                .collect();
            let s = analysis::measure(&full);
            let at_master =
                analysis::db(bank.bed_trim(id, v) * engine::audio::MASTER) + ambience::bed_tier(id);
            lines.push(format!(
                "{:<20} {:>6.1} {:>7.0} {:>5.2} {:>5.2} {:>5.2} {:>6.1}",
                name,
                clip.seconds(),
                s.centroid,
                s.low,
                s.mid,
                s.high,
                analysis::loudness_mean(&full) + at_master,
            ));
        }
    }
    let quiet = hush(&bank, HUSH_SECONDS, 3);
    wav::write(&dir.join("ambience.wav"), &quiet, dsp::RATE, 2)?;
    lines.push(String::new());
    lines.push(format!(
        "ambience.wav: {HUSH_SECONDS:.0} s of the third floor left to itself: \
         {:.1} dB over the whole, loudest {:.0} ms {:.1} dB, peak {:.1} dB",
        analysis::loudness_mean_stereo(&quiet),
        analysis::LOUD_WINDOW * 1000.0,
        analysis::loudness_stereo(&quiet),
        analysis::db(dsp::peak(&quiet)),
    ));
    let music = score_scene(&bank);
    wav::write(&dir.join("score.wav"), &music, dsp::RATE, 2)?;
    lines.push(format!(
        "score.wav: {SCORE_SECONDS:.0} s of the score alone: quiet, hunted from {:.0} s, \
         a pack from {:.0} s, a boss from {:.0} s, over at {:.0} s: \
         {:.1} dB over the whole, loudest {:.0} ms {:.1} dB, peak {:.1} dB",
        SCORE_TURNS[0],
        SCORE_TURNS[1],
        SCORE_TURNS[2],
        SCORE_TURNS[3],
        analysis::loudness_mean_stereo(&music),
        analysis::LOUD_WINDOW * 1000.0,
        analysis::loudness_stereo(&music),
        analysis::db(dsp::peak(&music)),
    ));
    lines.push(String::new());
    let scene = scene(&bank);
    wav::write(&dir.join("scene.wav"), &scene.samples, dsp::RATE, 2)?;
    lines.push(String::new());
    lines.push(format!(
        "{:<6} {:<28} {:>6} {:>6}",
        "at", "moment", "peak", "loud"
    ));
    for m in &scene.moments {
        lines.push(format!(
            "{:<6.2} {:<28} {:>6.1} {:>6.1}",
            m.at, m.label, m.peak_db, m.loudness
        ));
    }
    lines.push(String::new());
    lines.extend(scene.summary());
    for skills in [skill_scene(&bank), later_skill_scene(&bank)] {
        wav::write(&dir.join(skills.name), &skills.samples, dsp::RATE, 2)?;
        lines.push(String::new());
        lines.push(format!(
            "{:<6} {:<28} {:>6} {:>6}",
            "at", "moment", "peak", "loud"
        ));
        for m in &skills.moments {
            lines.push(format!(
                "{:<6.2} {:<28} {:>6.1} {:>6.1}",
                m.at, m.label, m.peak_db, m.loudness
            ));
        }
        lines.push(String::new());
        lines.extend(skills.summary());
    }
    let town = town_scene(&bank);
    wav::write(&dir.join("town.wav"), &town.samples, dsp::RATE, 2)?;
    let calm = &town.samples[2 * dsp::samples(1.0)..2 * dsp::samples(TOWN_ALONE)];
    lines.push(String::new());
    lines.push(format!(
        "town.wav: the Town left to itself {:.1} dB over the whole, loudest {:.0} ms {:.1} dB",
        analysis::loudness_mean_stereo(calm),
        analysis::LOUD_WINDOW * 1000.0,
        analysis::loudness_stereo(calm),
    ));
    lines.push(format!(
        "{:<6} {:<28} {:>6} {:>6}",
        "at", "moment", "peak", "loud"
    ));
    for m in &town.moments {
        lines.push(format!(
            "{:<6.2} {:<28} {:>6.1} {:>6.1}",
            m.at, m.label, m.peak_db, m.loudness
        ));
    }
    lines.push(String::new());
    lines.extend(town.summary());
    let coins = coin_scene(&bank);
    wav::write(&dir.join("coins.wav"), &coins.samples, dsp::RATE, 2)?;
    lines.push(String::new());
    lines.push(format!(
        "{:<6} {:<28} {:>6} {:>6}",
        "at", "moment", "peak", "loud"
    ));
    for m in &coins.moments {
        lines.push(format!(
            "{:<6.2} {:<28} {:>6.1} {:>6.1}",
            m.at, m.label, m.peak_db, m.loudness
        ));
    }
    lines.push(String::new());
    lines.extend(coins.summary());
    let blinks = blink_scene(&bank);
    wav::write(&dir.join(blinks.name), &blinks.samples, dsp::RATE, 2)?;
    lines.push(String::new());
    lines.push(format!(
        "{:<6} {:<28} {:>6} {:>6}",
        "at", "moment", "peak", "loud"
    ));
    for m in &blinks.moments {
        lines.push(format!(
            "{:<6.2} {:<28} {:>6.1} {:>6.1}",
            m.at, m.label, m.peak_db, m.loudness
        ));
    }
    lines.push(String::new());
    lines.extend(blinks.summary());
    let hazards = hazard_scene(&bank);
    wav::write(&dir.join(hazards.name), &hazards.samples, dsp::RATE, 2)?;
    lines.push(String::new());
    lines.push(format!(
        "{:<6} {:<28} {:>6} {:>6}",
        "at", "moment", "peak", "loud"
    ));
    for m in &hazards.moments {
        lines.push(format!(
            "{:<6.2} {:<28} {:>6.1} {:>6.1}",
            m.at, m.label, m.peak_db, m.loudness
        ));
    }
    lines.push(String::new());
    lines.extend(hazards.summary());
    Ok(lines)
}

/// Seconds of [`hush`] the audition writes.
pub const HUSH_SECONDS: f32 = 50.0;

/// The dungeon left to itself for `seconds` on floor `depth`, mixed
/// offline exactly as the game would mix it: the listener stands in a
/// room and turns slowly on the spot. A torch burns close by on the left
/// and another across the room; water drips ahead; a ghoul that has not
/// seen them breathes round a corner, and a skeleton stands behind.
/// Interleaved stereo at the render rate.
pub fn hush(bank: &Bank, seconds: f32, depth: u32) -> Vec<f32> {
    let places = ambience::Places {
        torches: vec![Vec2::new(-1.5, -2.0), Vec2::new(5.0, 1.0)],
        drips: vec![Vec2::new(2.0, -3.5)],
        key: 1,
    };
    let ghoul = Vec2::new(-4.0, -3.0);
    let enemies = [
        crate::combat::Enemy::new(EnemyKind::Ghoul, false, depth, ghoul),
        crate::combat::Enemy::new(EnemyKind::Skeleton, false, depth, Vec2::new(3.0, 5.0)),
    ];
    let mut mixer = Mixer::new(dsp::RATE);
    let mut dice = Rng::for_floor(2, 0, 0x5CE);
    let mut state = ambience::Ambience::default();
    let mut last: Vec<Option<usize>> = vec![None; SoundId::ALL.len()];
    // One tick of the game is 800 frames: 60 a second.
    let frames = dsp::RATE as usize / 60;
    let dt = 1.0 / 60.0;
    let mut buf = vec![0.0f32; 2 * frames];
    let mut out = Vec::with_capacity(2 * dsp::samples(seconds));
    for tick in 0..(seconds * 60.0) as usize {
        let around = ambience::Around {
            listener: Listener {
                pos: Vec2::ZERO,
                yaw: 0.12 * tick as f32 * dt,
            },
            depth,
            places: &places,
            enemies: &enemies,
            town: false,
            portals: &[],
            fires: &[],
        };
        // The ghoul is round a corner; everything else is in the open.
        let orders = state.tick(&around, dt, &mut dice, |p| p == ghoul);
        for order in &orders.beds {
            let (clip, play) = bed_play(bank, order);
            mixer.bed(order.slot, clip.cloned(), play);
        }
        for spot in orders.spots {
            let (cue, heard) = (spot.cue, spot.heard);
            let clips = bank.variants(cue.id);
            let v = pick_variant(&mut dice, clips.len(), last[cue.id.index()]);
            last[cue.id.index()] = Some(v);
            mixer.play(
                clips[v].clone(),
                Play {
                    gain: cue.gain * bank.trim(cue.id, v) * heard.gain,
                    pan: heard.pan,
                    rate: cue.rate,
                    reverb: heard.reverb,
                    cutoff: heard.cutoff,
                    delay: cue.delay,
                },
            );
        }
        mixer.render(&mut buf);
        out.extend_from_slice(&buf);
    }
    out
}

/// Seconds of [`score_scene`], and when in it something notices the player,
/// a pack closes in, a boss wakes, and the last of them falls.
pub const SCORE_SECONDS: f32 = 46.0;
pub const SCORE_TURNS: [f32; 4] = [7.0, 14.0, 23.0, 32.0];

/// The score alone on the third floor, mixed offline as the game would mix
/// it, from a quiet dungeon through a fight and a boss and back: what is
/// heard is the conductor's answer to creatures as the fight would have
/// them. Interleaved stereo at the render rate.
pub fn score_scene(bank: &Bank) -> Vec<f32> {
    use crate::combat::{Enemy, Mind};
    let hunting = |kind, elite, x| {
        let mut enemy = Enemy::new(kind, elite, 3, Vec2::new(x, 0.0));
        enemy.mind = Mind::Chasing;
        enemy
    };
    let idle = [Enemy::new(EnemyKind::Ghoul, false, 3, Vec2::new(9.0, 0.0))];
    let one = [hunting(EnemyKind::Ghoul, false, 9.0)];
    let pack = [false, false, true].map(|elite| hunting(EnemyKind::Skeleton, elite, 2.0));
    let boss = [hunting(EnemyKind::Lord, false, 3.0)];
    let parts: [&[Enemy]; 5] = [&idle, &one, &pack, &boss, &[]];
    let mut mixer = Mixer::new(dsp::RATE);
    let mut state = score::Score::default();
    // One tick of the game is 800 frames: 60 a second.
    let mut buf = vec![0.0f32; 2 * dsp::RATE as usize / 60];
    let mut out = Vec::with_capacity(2 * dsp::samples(SCORE_SECONDS));
    for tick in 0..(SCORE_SECONDS * 60.0) as usize {
        let t = tick as f32 / 60.0;
        let scene = score::Scene {
            place: score::Place::Dungeon,
            depth: 3,
            pos: Vec2::ZERO,
            enemies: parts[SCORE_TURNS.iter().filter(|&&at| t >= at).count()],
            health: 1.0,
        };
        if !state.tick(&scene, 1.0 / 60.0).is_empty() {
            for (slot, clip, play) in score_play(bank, &state, 1.0) {
                mixer.bed(slot, clip.cloned(), play);
            }
        }
        mixer.render(&mut buf);
        out.extend_from_slice(&buf);
    }
    out
}

/// A scene, mixed, with what it measures.
#[derive(Debug, Clone)]
pub struct Scene {
    /// The file it is written to.
    pub name: &'static str,
    /// Interleaved stereo at the render rate.
    pub samples: Vec<f32>,
    /// What the limiter did over the whole of it.
    pub meter: engine::audio::Meter,
    /// Each moment of the script, as it came out.
    pub moments: Vec<Moment>,
}

/// One moment of the scene: what happened, and how loud it came out up to
/// the next moment.
#[derive(Debug, Clone)]
pub struct Moment {
    pub at: f32,
    pub label: &'static str,
    pub peak_db: f32,
    pub loudness: f32,
}

impl Scene {
    /// Its peak in dB.
    pub fn peak_db(&self) -> f32 {
        analysis::db(dsp::peak(&self.samples))
    }

    /// Lines saying how it measures, for the audition.
    pub fn summary(&self) -> Vec<String> {
        let m = &self.meter;
        vec![
            format!(
                "{}: {:.1} s stereo through the mixer",
                self.name,
                self.samples.len() as f32 / 2.0 / dsp::SR
            ),
            format!(
                "  peak {:.1} dB, rms {:.1} dB, loudest {:.0} ms {:.1} dB",
                self.peak_db(),
                analysis::rms_db(&self.samples),
                analysis::LOUD_WINDOW * 1000.0,
                analysis::loudness_stereo(&self.samples)
            ),
            format!(
                "  limiter: deepest {:.2} dB, over 1 dB for {:.2}% of the time",
                m.max_reduction_db(),
                100.0 * m.reducing_share()
            ),
        ]
    }
}

/// A few seconds of a fight, mixed offline exactly as the game would mix
/// it: the player walks in, a skeleton across the room notices them and is
/// cut down; a ghoul to the left lunges, lands a blow and dies; a brute
/// takes a great axe and a new level rings; an arrow and a bolt; then a
/// dodge, a block, a parry, a heavy, and the guard beaten down; and last
/// the furniture: a table knocked and smashed, a barrel and an urn smashed.
pub fn scene(bank: &Bank) -> Scene {
    let ahead = Vec2::new(0.4, -1.0);
    let left = Vec2::new(-1.1, -0.4);
    let far = Vec2::new(3.0, -8.0);
    let struck = |kind, pos| Event::Struck { kind, pos };
    let died = |kind, pos| Event::EnemyDied {
        kind,
        elite: false,
        pos,
        loot_seed: 0,
    };
    let light = |damage| Event::SwingHit {
        damage,
        stroke: Stroke::Light { step: 1 },
    };
    let swing = |hand| cues_for(&[Event::SwingStarted], hand);
    let prop = |kind, pos, broken| {
        if broken {
            Event::PropBroken {
                kind,
                pos,
                loot_seed: 0,
            }
        } else {
            Event::PropStruck { kind, pos }
        }
    };
    let brute = ahead * 1.5;
    let script: Vec<(f32, &'static str, Vec<Cue>)> = vec![
        (0.0, "footstep", vec![Cue::new(SoundId::Footstep)]),
        (0.5, "footstep", vec![Cue::new(SoundId::Footstep)]),
        (
            0.9,
            "skeleton notices, far",
            vec![Cue::new(SoundId::NoticeSkeleton).at(far)],
        ),
        (1.0, "footstep", vec![Cue::new(SoundId::Footstep)]),
        (
            1.6,
            "skeleton draws back",
            vec![Cue::new(SoundId::TellSkeleton).at(ahead)],
        ),
        (1.75, "swing, sword", swing(Hand::Light)),
        (
            1.87,
            "sword hits skeleton",
            cues_for(
                &[struck(EnemyKind::Skeleton, ahead), light(14.0)],
                Hand::Light,
            ),
        ),
        (2.25, "swing, sword", swing(Hand::Light)),
        (
            2.37,
            "sword kills skeleton",
            cues_for(
                &[
                    struck(EnemyKind::Skeleton, ahead),
                    died(EnemyKind::Skeleton, ahead),
                    light(14.0),
                ],
                Hand::Light,
            ),
        ),
        (
            3.4,
            "ghoul notices, left",
            vec![Cue::new(SoundId::NoticeGhoul).at(left)],
        ),
        (
            3.9,
            "ghoul draws back",
            vec![Cue::new(SoundId::TellGhoul).at(left)],
        ),
        (
            4.2,
            "ghoul hurts the player (6)",
            cues_for(&[Event::PlayerHit { damage: 6.0 }], Hand::Light),
        ),
        (4.5, "swing, sword", swing(Hand::Light)),
        (
            4.62,
            "sword misses",
            cues_for(&[Event::SwingMissed], Hand::Light),
        ),
        (5.0, "swing, sword", swing(Hand::Light)),
        (
            5.12,
            "sword kills ghoul",
            cues_for(
                &[
                    struck(EnemyKind::Ghoul, left),
                    died(EnemyKind::Ghoul, left),
                    light(14.0),
                ],
                Hand::Light,
            ),
        ),
        (
            6.3,
            "brute notices",
            vec![Cue::new(SoundId::NoticeBrute).at(ahead * 2.0)],
        ),
        (
            7.4,
            "brute draws back",
            vec![Cue::new(SoundId::TellHeavy).at(brute)],
        ),
        (7.6, "swing, great axe", swing(Hand::Heavy)),
        (
            7.9,
            "great axe hits brute",
            cues_for(&[struck(EnemyKind::Brute, brute), light(30.0)], Hand::Heavy),
        ),
        (
            8.2,
            "brute hurts the player (22)",
            cues_for(&[Event::PlayerHit { damage: 22.0 }], Hand::Heavy),
        ),
        (
            9.2,
            "great axe kills brute",
            cues_for(
                &[
                    struck(EnemyKind::Brute, brute),
                    died(EnemyKind::Brute, brute),
                    light(30.0),
                ],
                Hand::Heavy,
            ),
        ),
        (9.9, "a new level", level_up_cue().into_iter().collect()),
        (11.0, "bow drawn", swing(Hand::Bow)),
        (
            11.35,
            "arrow loosed",
            cues_for(
                &[Event::ShotFired {
                    kind: ShotKind::Arrow,
                }],
                Hand::Bow,
            ),
        ),
        (
            11.75,
            "arrow hits stone, far",
            cues_for(
                &[Event::ShotSpent {
                    kind: ShotKind::Arrow,
                    pos: far,
                }],
                Hand::Bow,
            ),
        ),
        (12.3, "staff gathers a spell", swing(Hand::Staff)),
        (
            12.6,
            "bolt loosed",
            cues_for(
                &[Event::ShotFired {
                    kind: ShotKind::Bolt,
                }],
                Hand::Staff,
            ),
        ),
        (
            13.2,
            "bolt bursts, far",
            cues_for(
                &[Event::ShotSpent {
                    kind: ShotKind::Bolt,
                    pos: far * 0.6,
                }],
                Hand::Staff,
            ),
        ),
        // The guard: a dodge, a block, a parry, a heavy, and the guard
        // beaten down.
        (14.0, "dodge", cues_for(&[Event::DodgeStarted], Hand::Light)),
        (
            14.6,
            "skeleton draws back",
            vec![Cue::new(SoundId::TellSkeleton).at(ahead)],
        ),
        (
            15.05,
            "blocked",
            cues_for(&[Event::Blocked { damage: 2.4 }], Hand::Light),
        ),
        (
            15.8,
            "skeleton draws back",
            vec![Cue::new(SoundId::TellSkeleton).at(ahead)],
        ),
        (16.25, "parried", cues_for(&[Event::Parried], Hand::Light)),
        (
            16.7,
            "heavy swing, sword",
            cues_for(
                &[Event::SwingStarted, Event::HeavySwing { charge: 1.0 }],
                Hand::Light,
            ),
        ),
        (
            16.85,
            "heavy lands on skeleton",
            cues_for(
                &[
                    struck(EnemyKind::Skeleton, ahead),
                    Event::SwingHit {
                        damage: 35.0,
                        stroke: Stroke::Heavy { charge: 1.0 },
                    },
                ],
                Hand::Light,
            ),
        ),
        (
            17.9,
            "brute draws back",
            vec![Cue::new(SoundId::TellHeavy).at(brute)],
        ),
        (
            18.6,
            "guard broken, hurt (22)",
            cues_for(
                &[Event::GuardBroken, Event::PlayerHit { damage: 22.0 }],
                Hand::Light,
            ),
        ),
        // The furniture: a table knocked, then smashed; a barrel to the
        // left and an urn ahead smashed.
        (19.6, "swing at the table", swing(Hand::Light)),
        (
            19.72,
            "sword knocks the table",
            cues_for(
                &[prop(PropKind::Table, ahead, false), light(14.0)],
                Hand::Light,
            ),
        ),
        (20.2, "swing at the table", swing(Hand::Light)),
        (
            20.32,
            "sword smashes the table",
            cues_for(
                &[prop(PropKind::Table, ahead, true), light(14.0)],
                Hand::Light,
            ),
        ),
        (21.1, "swing at a barrel", swing(Hand::Light)),
        (
            21.22,
            "sword smashes a barrel",
            cues_for(
                &[prop(PropKind::Barrel, left, true), light(14.0)],
                Hand::Light,
            ),
        ),
        (21.9, "swing at an urn", swing(Hand::Light)),
        (
            22.02,
            "sword smashes an urn",
            cues_for(
                &[prop(PropKind::Urn, ahead, true), light(14.0)],
                Hand::Light,
            ),
        ),
    ];
    mix_script(bank, "scene.wav", script, 23.0, 1)
}

/// A scripted scene: at each time, what happens and the cues it plays.
type Script = Vec<(f32, &'static str, Vec<Cue>)>;

/// `script` mixed offline exactly as the game would mix it, for `total`
/// seconds, heard by a listener standing still at the origin and facing
/// north; `seed` picks the variants. Saved as `name`.
fn mix_script(bank: &Bank, name: &'static str, script: Script, total: f32, seed: u64) -> Scene {
    let me = Listener {
        pos: Vec2::new(0.0, 0.0),
        yaw: 0.0,
    };
    let mut mixer = Mixer::new(dsp::RATE);
    let mut dice = Rng::for_floor(seed, 0, 0x5CE);
    let mut last: Vec<Option<usize>> = vec![None; SoundId::ALL.len()];
    let block = 480;
    let mut out = Vec::with_capacity(dsp::samples(total) * 2);
    let mut buf = vec![0.0f32; 2 * block];
    let mut starts = Vec::new();
    let mut run_to = |mixer: &mut Mixer, out: &mut Vec<f32>, at: f32| {
        while (out.len() / 2) < dsp::samples(at) {
            mixer.render(&mut buf);
            out.extend_from_slice(&buf);
        }
    };
    for (at, label, cues) in script {
        run_to(&mut mixer, &mut out, at);
        starts.push((out.len() / 2, label));
        for cue in cues {
            let heard = place(me, cue.at, false);
            let clips = bank.variants(cue.id);
            let v = pick_variant(&mut dice, clips.len(), last[cue.id.index()]);
            last[cue.id.index()] = Some(v);
            mixer.play(
                clips[v].clone(),
                Play {
                    gain: cue.gain * bank.trim(cue.id, v) * heard.gain,
                    pan: heard.pan,
                    rate: cue.rate,
                    reverb: heard.reverb,
                    cutoff: heard.cutoff,
                    delay: cue.delay,
                },
            );
        }
    }
    run_to(&mut mixer, &mut out, total);
    let moments = starts
        .iter()
        .enumerate()
        .map(|(i, &(from, label))| {
            let to = starts.get(i + 1).map_or(out.len() / 2, |s| s.0);
            let part = &out[2 * from..2 * to];
            Moment {
                at: from as f32 / dsp::SR,
                label,
                peak_db: analysis::db(dsp::peak(part)),
                loudness: analysis::loudness_stereo(part),
            }
        })
        .collect();
    Scene {
        name,
        meter: mixer.take_meter(),
        samples: out,
        moments,
    }
}

/// Seconds [`skill_scene`] lasts.
pub const SKILL_SECONDS: f32 = 12.0;

/// The skills, mixed offline exactly as the game would mix them, among a
/// pack of five: a Whirl through all five and a War Cry staggering them;
/// a plain arrow, then a Volley and a Piercing Shot; a plain bolt bursting
/// close by, then a Nova among the five; a Blink; and a key pressed for a
/// skill that is not ready.
pub fn skill_scene(bank: &Bank) -> Scene {
    let v = Vec2::new;
    let pack = [
        (EnemyKind::Skeleton, v(0.4, -1.0)),
        (EnemyKind::Ghoul, v(-1.1, -0.4)),
        (EnemyKind::Skeleton, v(1.0, -0.6)),
        (EnemyKind::Brute, v(-0.3, -1.3)),
        (EnemyKind::Ghoul, v(0.2, 1.1)),
    ];
    let struck: Vec<Event> = pack
        .iter()
        .map(|&(kind, pos)| Event::Struck { kind, pos })
        .collect();
    let died = |(kind, pos): (EnemyKind, Vec2)| Event::EnemyDied {
        kind,
        elite: false,
        pos,
        loot_seed: 0,
    };
    let started = |skill| Event::SkillStarted { skill };
    let landed = |skill| Event::SkillLanded {
        skill,
        pos: Vec2::ZERO,
    };
    let arrow = Event::ShotFired {
        kind: ShotKind::Arrow,
    };
    let whirl: Vec<Event> = std::iter::once(landed(Skill::Whirl))
        .chain(struck.iter().copied())
        .chain([
            died(pack[0]),
            died(pack[2]),
            Event::SwingHit {
                damage: 20.0,
                stroke: Stroke::Light { step: 1 },
            },
        ])
        .collect();
    let cry: Vec<Event> = std::iter::once(landed(Skill::WarCry))
        .chain(
            pack.iter()
                .map(|&(kind, pos)| Event::EnemyStaggered { kind, pos }),
        )
        .collect();
    let nova: Vec<Event> = std::iter::once(landed(Skill::Nova))
        .chain(struck.iter().copied())
        .chain([died(pack[1])])
        .collect();
    let script: Script = vec![
        (
            0.0,
            "whirl starts, sword",
            cues_for(&[started(Skill::Whirl)], Hand::Light),
        ),
        (0.15, "whirl through five", cues_for(&whirl, Hand::Light)),
        (
            1.6,
            "war cry drawn",
            cues_for(&[started(Skill::WarCry)], Hand::Light),
        ),
        (1.85, "war cry staggers five", cues_for(&cry, Hand::Light)),
        (
            3.6,
            "bow drawn",
            cues_for(&[Event::SwingStarted], Hand::Bow),
        ),
        (3.95, "one arrow loosed", cues_for(&[arrow], Hand::Bow)),
        (
            4.7,
            "volley drawn",
            cues_for(&[started(Skill::Volley)], Hand::Bow),
        ),
        (
            5.05,
            "volley loosed",
            cues_for(&[landed(Skill::Volley), arrow, arrow, arrow], Hand::Bow),
        ),
        (
            5.8,
            "piercing shot drawn",
            cues_for(&[started(Skill::PiercingShot)], Hand::Bow),
        ),
        (
            6.33,
            "piercing shot loosed",
            cues_for(&[landed(Skill::PiercingShot), arrow], Hand::Bow),
        ),
        (
            7.3,
            "bolt bursts, near",
            cues_for(
                &[Event::ShotHit {
                    kind: ShotKind::Bolt,
                    pos: pack[0].1,
                }],
                Hand::Staff,
            ),
        ),
        (
            8.4,
            "nova gathers",
            cues_for(&[started(Skill::Nova)], Hand::Staff),
        ),
        (8.75, "nova among five", cues_for(&nova, Hand::Staff)),
        (
            10.6,
            "blink",
            cues_for(&[landed(Skill::Blink)], Hand::Staff),
        ),
        (
            11.3,
            "not ready",
            cues_for(
                &[Event::SkillRefused {
                    skill: Skill::Nova,
                    why: Refusal::Cooldown,
                }],
                Hand::Staff,
            ),
        ),
    ];
    mix_script(bank, "skills.wav", script, SKILL_SECONDS, 4)
}

/// Seconds [`later_skill_scene`] lasts.
pub const LATER_SKILL_SECONDS: f32 = 19.0;

/// The later classes' ten skills, mixed offline exactly as the game would
/// mix them, a class after another, each skill from its start to whatever
/// it ends in: a Palm Strike and the wall behind the one it lands on, and an
/// Iron Body with a blow taken on it, let out again and over; a Master
/// Stroke with a sword, a bow and a staff, and a Second Nature; a Death Mark
/// and an Unbind of three among five; a Lunge, an En Garde that is tried and
/// one that is not; a Shadowstep, a Coup de Grace, and a Shadowstep that
/// comes to nothing.
pub fn later_skill_scene(bank: &Bank) -> Scene {
    let v = Vec2::new;
    let ghoul = (EnemyKind::Ghoul, v(0.2, -1.1));
    let struck = |(kind, pos): (EnemyKind, Vec2)| Event::Struck { kind, pos };
    let started = |skill| vec![Event::SkillStarted { skill }];
    let landed = |skill| Event::SkillLanded {
        skill,
        pos: Vec2::ZERO,
    };
    let ended = |skill| vec![Event::SkillEnded { skill }];
    let hit = |stroke| Event::SwingHit {
        damage: 12.0,
        stroke,
    };
    let heavy = Stroke::Heavy { charge: 1.0 };
    let raised = [v(-1.8, -2.0), v(0.3, -2.6), v(2.0, -1.6)];
    let mut unbind = vec![landed(Skill::Unbind)];
    for pos in raised {
        unbind.push(Event::AllyBurst {
            kind: EnemyKind::Skeleton,
            pos,
        });
        unbind.push(struck((EnemyKind::Ghoul, pos + v(0.8, -0.3))));
        unbind.push(struck((EnemyKind::Skeleton, pos + v(-0.7, -0.6))));
    }
    let (kind, pos) = ghoul;
    let moments: Vec<(f32, &'static str, Hand, Vec<Event>)> = vec![
        (
            0.0,
            "palm strike starts",
            Hand::Light,
            started(Skill::PalmStrike),
        ),
        (
            0.14,
            "palm strike lands",
            Hand::Light,
            vec![
                landed(Skill::PalmStrike),
                struck(ghoul),
                hit(Stroke::Heavy { charge: 0.0 }),
            ],
        ),
        (
            0.32,
            "and into the wall",
            Hand::Light,
            vec![Event::Slammed { kind, pos }, struck(ghoul)],
        ),
        (
            1.4,
            "iron body starts",
            Hand::Light,
            started(Skill::IronBody),
        ),
        (
            1.6,
            "iron body takes hold",
            Hand::Light,
            vec![landed(Skill::IronBody)],
        ),
        (
            2.7,
            "a blow taken on it",
            Hand::Light,
            vec![Event::PlayerHit { damage: 9.0 }],
        ),
        (
            3.4,
            "its force let go",
            Hand::Light,
            vec![
                Event::ForceLoosed { damage: 20.0 },
                struck(ghoul),
                hit(Stroke::Light { step: 1 }),
            ],
        ),
        (4.2, "iron body over", Hand::Light, ended(Skill::IronBody)),
        (
            5.0,
            "master stroke, sword",
            Hand::Light,
            started(Skill::MasterStroke),
        ),
        (
            5.1,
            "it lands",
            Hand::Light,
            vec![landed(Skill::MasterStroke), struck(ghoul), hit(heavy)],
        ),
        (
            5.9,
            "master stroke, bow",
            Hand::Bow,
            started(Skill::MasterStroke),
        ),
        (
            6.18,
            "its arrow",
            Hand::Bow,
            vec![
                landed(Skill::MasterStroke),
                Event::ShotFired {
                    kind: ShotKind::Arrow,
                },
            ],
        ),
        (
            6.8,
            "master stroke, staff",
            Hand::Staff,
            started(Skill::MasterStroke),
        ),
        (
            7.04,
            "its bolt",
            Hand::Staff,
            vec![
                landed(Skill::MasterStroke),
                Event::ShotFired {
                    kind: ShotKind::Bolt,
                },
            ],
        ),
        (
            7.8,
            "second nature",
            Hand::Light,
            vec![landed(Skill::SecondNature)],
        ),
        (
            8.9,
            "second nature over",
            Hand::Light,
            ended(Skill::SecondNature),
        ),
        (
            9.8,
            "death mark gathers",
            Hand::Staff,
            started(Skill::DeathMark),
        ),
        (
            10.05,
            "it settles",
            Hand::Staff,
            vec![landed(Skill::DeathMark), Event::Marked { kind, pos }],
        ),
        (11.2, "unbind gathers", Hand::Staff, started(Skill::Unbind)),
        (11.5, "three burst among six", Hand::Staff, unbind),
        (13.0, "lunge", Hand::Light, started(Skill::Lunge)),
        (
            13.25,
            "its thrust",
            Hand::Light,
            vec![
                landed(Skill::Lunge),
                struck(ghoul),
                hit(Stroke::Light { step: 1 }),
            ],
        ),
        (14.0, "en garde", Hand::Light, started(Skill::EnGarde)),
        (
            14.5,
            "a blow turned, answered",
            Hand::Light,
            vec![
                Event::Parried,
                Event::Countered { kind, pos },
                struck(ghoul),
            ],
        ),
        (
            15.7,
            "nothing turned",
            Hand::Light,
            vec![landed(Skill::EnGarde)],
        ),
        (
            16.3,
            "shadowstep",
            Hand::Knife,
            vec![landed(Skill::Shadowstep)],
        ),
        (
            16.9,
            "coup de grace starts",
            Hand::Knife,
            started(Skill::CoupDeGrace),
        ),
        (
            16.98,
            "it goes in",
            Hand::Knife,
            vec![
                landed(Skill::CoupDeGrace),
                Event::PoisonSpent {
                    kind,
                    pos,
                    share: 0.8,
                },
                struck(ghoul),
                hit(Stroke::Finisher),
            ],
        ),
        (
            18.2,
            "a shadowstep unused",
            Hand::Knife,
            ended(Skill::Shadowstep),
        ),
    ];
    let script: Script = moments
        .into_iter()
        .map(|(at, label, hand, events)| (at, label, cues_for(&events, hand)))
        .collect();
    mix_script(bank, "later_skills.wav", script, LATER_SKILL_SECONDS, 5)
}

/// Seconds [`coin_scene`] lasts.
pub const COIN_SECONDS: f32 = 21.0;

/// Coin found, mixed offline exactly as the game would mix it: every size
/// of find on its own, smallest first; then coin as play pays it, a kill, a
/// chest, three kills close behind one another, and a boss with a new
/// level.
pub fn coin_scene(bank: &Bank) -> Scene {
    let ahead = Vec2::new(0.0, -1.6);
    let find = |amount: u64| -> Vec<Cue> { find_cue(amount).into_iter().collect() };
    let kill = |kind: EnemyKind, amount: u64| -> Vec<Cue> {
        let events = [
            Event::Struck { kind, pos: ahead },
            Event::EnemyDied {
                kind,
                elite: false,
                pos: ahead,
                loot_seed: 0,
            },
            Event::SwingHit {
                damage: 14.0,
                stroke: Stroke::Light { step: 0 },
            },
        ];
        let mut cues = cues_for(&events, Hand::Light);
        cues.extend(find_cue(amount));
        cues
    };
    let mut boss = kill(EnemyKind::Lord, 330);
    boss.extend(portal_open_cue(ahead));
    boss.extend(level_up_cue());
    let mut lid = vec![Cue::new(SoundId::ChestOpen).at(ahead)];
    lid.extend(find_cue(9));
    let script: Script = vec![
        (0.2, "1 coin found", find(1)),
        (1.2, "3 coin found", find(3)),
        (2.2, "8 coin found", find(8)),
        (3.4, "20 coin found", find(20)),
        (4.8, "60 coin found", find(60)),
        (6.4, "160 coin found", find(160)),
        (8.2, "1000 coin found", find(1000)),
        (
            10.4,
            "a skeleton slain, 4 coin",
            kill(EnemyKind::Skeleton, 4),
        ),
        (12.0, "a chest, 9 coin", lid),
        (14.0, "a ghoul slain, 2 coin", kill(EnemyKind::Ghoul, 2)),
        (14.15, "another, 3 coin", kill(EnemyKind::Ghoul, 3)),
        (14.3, "and another, 4 coin", kill(EnemyKind::Ghoul, 4)),
        (16.0, "a lord slain, 330 coin", boss),
    ];
    mix_script(bank, "coins.wav", script, COIN_SECONDS, 6)
}

/// Seconds [`blink_scene`] lasts.
pub const BLINK_SECONDS: f32 = 11.0;

/// Imps blinking about the player, mixed offline exactly as the game would
/// mix it: one that notices them, is run down, and is out again behind them
/// on the left with its fire following; the same one shot at from across
/// the room and out behind them on the right; and then three run down
/// together, all of them gone and out at once, near and far.
pub fn blink_scene(bank: &Bank) -> Scene {
    let v = Vec2::new;
    let kind = EnemyKind::Imp;
    let tell = |pos| Event::EnemyFeat {
        kind,
        feat: Feat::Blink,
        pos,
    };
    let gone = |from, to| {
        let done = Event::EnemyFeatDone {
            kind,
            feat: Feat::Blink,
            pos: from,
        };
        [done, Event::EnemyBlinked { kind, from, to }]
    };
    let (near, left, right) = (v(0.4, -1.6), v(-3.0, 3.0), v(4.0, 4.0));
    let lob = |pos| Event::EnemyFeat {
        kind,
        feat: Feat::Lob,
        pos,
    };
    let three = [
        (v(0.2, -1.5), v(-2.5, 2.5)),
        (v(-1.2, -1.0), v(0.5, 4.5)),
        (v(1.3, -0.8), v(5.0, 2.5)),
    ];
    let moments: Vec<(f32, &'static str, Vec<Event>)> = vec![
        (0.75, "run down, it draws in", vec![tell(near)]),
        (1.0, "out behind, left", gone(near, left).to_vec()),
        (2.0, "its fire gathers", vec![lob(left)]),
        (
            2.8,
            "its fire thrown",
            vec![Event::EnemyFeatDone {
                kind,
                feat: Feat::Lob,
                pos: left,
            }],
        ),
        (4.75, "shot at, it draws in", vec![tell(left)]),
        (5.0, "out behind, right", gone(left, right).to_vec()),
        (
            7.75,
            "three draw in",
            three.iter().map(|&(from, _)| tell(from)).collect(),
        ),
        (
            8.0,
            "three out at once",
            three
                .iter()
                .flat_map(|&(from, to)| gone(from, to))
                .collect(),
        ),
    ];
    let mut script: Script = vec![(
        0.0,
        "an imp notices, near",
        vec![Cue::new(SoundId::NoticeImp).at(near)],
    )];
    script.extend(
        moments
            .into_iter()
            .map(|(at, label, events)| (at, label, cues_for(&events, Hand::Bow))),
    );
    mix_script(bank, "blinks.wav", script, BLINK_SECONDS, 7)
}

/// Seconds [`hazard_scene`] lasts.
pub const HAZARD_SECONDS: f32 = 20.0;

/// Levers, doors and traps, mixed offline exactly as the game would mix
/// them: a lever pulled and its gate opening a few tiles off, and another
/// whose gate is right across the floor; a door tried from the wrong side,
/// and unbarred from the right one; and a dart trap, sprung by the player
/// as they walk and all three darts going into them, by an enemy across the
/// room for the first and into the wall for the rest, and up again.
pub fn hazard_scene(bank: &Bank) -> Scene {
    use crate::{doors::LEVER_TIME, traps};
    let v = Vec2::new;
    let one = |event: Event| cues_for(&[event], Hand::Light);
    let used = |used: Used| use_cue(used, &[]).into_iter().collect::<Vec<_>>();
    let step = || vec![Cue::new(SoundId::Footstep)];
    let mut script: Script = vec![
        (0.5, "footstep, near a lever", step()),
        (1.0, "a lever pulled", used(Used::PulledLever(0, 0))),
        (
            1.0 + LEVER_TIME,
            "its gate opens, 6 tiles off",
            vec![gate_cue(v(1.0, -6.0), Vec2::ZERO)],
        ),
        (4.5, "another lever", used(Used::PulledLever(0, 0))),
        (
            4.5 + LEVER_TIME,
            "its gate opens, 30 tiles off",
            vec![gate_cue(v(-24.0, -18.0), Vec2::ZERO)],
        ),
        (8.0, "a barred door tried", used(Used::Held(0, 0))),
        (9.0, "a door unbarred", used(Used::Unbarred(0, 0))),
        (11.5, "footstep, by a trap", step()),
    ];
    let mut sprung =
        |at: f32, label, plate: Vec2, slit: Vec2, darts: [(&'static str, Vec<Event>); 3]| {
            script.push((at, label, one(Event::PlateSprung { pos: plate })));
            let mut flying = Vec::new();
            for (i, (label, lands)) in darts.into_iter().enumerate() {
                let loosed = at + traps::LOOSE_AFTER + i as f32 * traps::DART_SPACING;
                let dir = (plate - slit).normalize();
                let event = Event::DartLoosed { pos: slit, dir };
                flying.push((loosed, "a dart loosed", one(event)));
                let there = loosed + slit.distance(plate) / traps::DART_SPEED;
                flying.push((there, label, cues_for(&lands, Hand::Light)));
            }
            flying.sort_by(|a, b| a.0.total_cmp(&b.0));
            script.extend(flying);
        };
    let dart = ShotKind::Dart;
    let spent = |pos| vec![Event::ShotSpent { kind: dart, pos }];
    let hurt = |damage| [spent(v(0.0, -0.3)), vec![Event::PlayerHit { damage }]].concat();
    sprung(
        12.0,
        "a plate gives underfoot",
        Vec2::ZERO,
        v(1.0, -4.0),
        [
            ("a dart hits the player", hurt(6.0)),
            ("a dart hits the player", hurt(6.0)),
            ("a dart hits the player", hurt(6.0)),
        ],
    );
    let (kind, plate) = (EnemyKind::Skeleton, v(-2.0, -4.0));
    let struck = vec![
        Event::ShotHit {
            kind: dart,
            pos: plate,
        },
        Event::Struck { kind, pos: plate },
    ];
    sprung(
        15.0,
        "a plate gives across the room",
        plate,
        v(1.0, -4.0),
        [
            ("a dart hits a skeleton", struck),
            ("a dart spent on the wall", spent(v(-3.5, -4.0))),
            ("a dart spent on the wall", spent(v(-3.5, -4.0))),
        ],
    );
    script.push((18.0, "footstep, before it is up", step()));
    let pos = v(0.5, -1.0);
    script.push((18.6, "a plate up again", one(Event::PlateReset { pos })));
    mix_script(bank, "hazards.wav", script, HAZARD_SECONDS, 8)
}

/// Seconds [`town_scene`] lasts, and how long the Town is left to itself
/// at its start.
pub const TOWN_SECONDS: f32 = 32.0;
pub const TOWN_ALONE: f32 = 9.0;
/// When in [`town_scene`] the player steps into the portal.
const THROUGH_AT: f32 = 27.0;
/// When in [`town_scene`] the player stands still, the lesson rung out, by
/// the trainer, and then by the portal before stepping in.
const STAND_BY_TRAINER: (f32, f32) = (21.0, 22.0);
const STAND_BY_PORTAL: (f32, f32) = (26.0, THROUGH_AT);
/// Seconds the view takes to go black, and to come back: the place changes
/// in the dark between.
const PORTAL_FADE: f32 = 0.35;

/// [Town], mixed offline exactly as the game would mix it: the player
/// stands in the square by a brazier and listens; walks to the merchant,
/// who greets them, and buys and sells; walks to the trainer, who grunts,
/// and pays for a lesson; then walks up to the portal, its hum growing,
/// and steps through into the dungeon.
pub fn town_scene(bank: &Bank) -> Scene {
    use crate::town::Role;
    let v = Vec2::new;
    let square = ambience::Places {
        torches: vec![v(-2.5, -1.0), v(3.5, -3.5), v(-1.5, -9.5), v(3.0, -12.5)],
        drips: Vec::new(),
        key: 0x70_3E,
    };
    let below = ambience::Places {
        torches: vec![v(1.5, -1.5), v(-3.0, 4.0)],
        drips: vec![v(-2.0, -3.0)],
        key: 0xB_E10,
    };
    let merchant = v(2.6, -2.2);
    let trainer = v(-3.0, -5.6);
    let portal = [v(1.0, -16.0)];
    // Where the listener stands at each moment, and which way they face.
    let face = |from: Vec2, to: Vec2| (to.x - from.x).atan2(from.y - to.y);
    let start = v(0.0, 0.0);
    let at_merchant = v(1.6, -1.3);
    let at_trainer = v(-2.0, -4.5);
    let at_portal = v(1.0, -14.6);
    let path: [(f32, Vec2, f32); 8] = [
        (0.0, start, 0.0),
        (TOWN_ALONE, start, 0.0),
        (10.5, at_merchant, face(at_merchant, merchant)),
        (14.5, at_merchant, face(at_merchant, merchant)),
        (17.0, at_trainer, face(at_trainer, trainer)),
        (STAND_BY_TRAINER.1, at_trainer, face(at_trainer, trainer)),
        (STAND_BY_PORTAL.0, at_portal, face(at_portal, portal[0])),
        (STAND_BY_PORTAL.1, at_portal, face(at_portal, portal[0])),
    ];
    let listener_at = |t: f32| -> Listener {
        let k = path.iter().rposition(|p| p.0 <= t).unwrap_or(0);
        let (t0, p0, y0) = path[k];
        let Some(&(t1, p1, y1)) = path.get(k + 1) else {
            return Listener { pos: p0, yaw: y0 };
        };
        let x = ((t - t0) / (t1 - t0)).clamp(0.0, 1.0);
        Listener {
            pos: p0.lerp(p1, x),
            yaw: y0 + (y1 - y0) * x,
        }
    };
    let one = |cue: Option<Cue>| -> Vec<Cue> { cue.into_iter().collect() };
    let script: Vec<(f32, &'static str, Vec<Cue>)> = vec![
        (0.0, "the Town left to itself", vec![]),
        (TOWN_ALONE, "walking to the merchant", vec![]),
        (
            10.7,
            "the merchant greets",
            one(greet_cue(Role::Merchant, merchant)),
        ),
        (12.3, "a purchase (60 coin)", one(coins_cue(60))),
        (13.6, "a sale (8 coin)", one(coins_cue(8))),
        (14.5, "walking to the trainer", vec![]),
        (
            17.2,
            "the trainer greets",
            one(greet_cue(Role::Trainer, trainer)),
        ),
        (18.8, "a lesson paid (150 coin)", one(coins_cue(150))),
        (19.4, "something learned", one(train_cue())),
        (STAND_BY_TRAINER.1, "walking to the portal", vec![]),
        (STAND_BY_PORTAL.0, "standing by the portal", vec![]),
        (THROUGH_AT, "through the portal", one(portal_cue())),
        (THROUGH_AT + PORTAL_FADE, "the dungeon again", vec![]),
    ];
    let mut mixer = Mixer::new(dsp::RATE);
    let mut dice = Rng::for_floor(3, 0, 0x70_3E);
    let mut state = ambience::Ambience::default();
    let mut last: Vec<Option<usize>> = vec![None; SoundId::ALL.len()];
    let mut play = |mixer: &mut Mixer, dice: &mut Rng, cue: Cue, heard: Heard| {
        let clips = bank.variants(cue.id);
        let v = pick_variant(dice, clips.len(), last[cue.id.index()]);
        last[cue.id.index()] = Some(v);
        mixer.play(
            clips[v].clone(),
            Play {
                gain: cue.gain * bank.trim(cue.id, v) * heard.gain,
                pan: heard.pan,
                rate: cue.rate,
                reverb: heard.reverb,
                cutoff: heard.cutoff,
                delay: cue.delay,
            },
        );
    };
    let frames = dsp::RATE as usize / 60;
    let dt = 1.0 / 60.0;
    let mut buf = vec![0.0f32; 2 * frames];
    let mut out = Vec::with_capacity(2 * dsp::samples(TOWN_SECONDS));
    let mut next = 0;
    let mut starts = Vec::new();
    let mut to_step = 0.0f32;
    let mut was = listener_at(0.0);
    for tick in 0..(TOWN_SECONDS * 60.0) as usize {
        let t = tick as f32 * dt;
        let gone = t >= THROUGH_AT + PORTAL_FADE;
        let me = if gone {
            Listener {
                pos: Vec2::ZERO,
                yaw: 0.0,
            }
        } else {
            listener_at(t)
        };
        while let Some((at, label, cues)) = script.get(next)
            && *at <= t
        {
            starts.push((out.len() / 2, *label));
            for &cue in cues {
                play(&mut mixer, &mut dice, cue, place(me, cue.at, false));
            }
            next += 1;
        }
        // Footsteps while walking, a little under two a second.
        let walked = if gone { 0.0 } else { me.pos.distance(was.pos) };
        was = me;
        if walked > 1e-4 {
            to_step -= walked;
            if to_step <= 0.0 {
                to_step += stride(walked / dt);
                let step = step_cue(Ground::Cobbles, walked / dt);
                play(&mut mixer, &mut dice, step, place(me, None, false));
            }
        } else {
            to_step = stride(0.0) * 0.5;
        }
        let around = if gone {
            ambience::Around {
                listener: me,
                depth: 6,
                places: &below,
                enemies: &[],
                town: false,
                portals: &[],
                fires: &[],
            }
        } else {
            ambience::Around {
                listener: me,
                depth: 6,
                places: &square,
                enemies: &[],
                town: true,
                portals: &portal,
                fires: &[],
            }
        };
        let orders = state.tick(&around, dt, &mut dice, |_| false);
        for order in &orders.beds {
            let (clip, p) = bed_play(bank, order);
            mixer.bed(order.slot, clip.cloned(), p);
        }
        for spot in orders.spots {
            play(&mut mixer, &mut dice, spot.cue, spot.heard);
        }
        mixer.render(&mut buf);
        out.extend_from_slice(&buf);
    }
    let moments = starts
        .iter()
        .enumerate()
        .map(|(i, &(from, label))| {
            let to = starts.get(i + 1).map_or(out.len() / 2, |s| s.0);
            let part = &out[2 * from..2 * to];
            Moment {
                at: from as f32 / dsp::SR,
                label,
                peak_db: analysis::db(dsp::peak(part)),
                loudness: analysis::loudness_stereo(part),
            }
        })
        .collect();
    Scene {
        name: "town.wav",
        meter: mixer.take_meter(),
        samples: out,
        moments,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::OnceLock;

    /// The bank, rendered once for every test that needs it.
    fn bank() -> &'static Bank {
        static BANK: OnceLock<Bank> = OnceLock::new();
        BANK.get_or_init(Bank::render)
    }

    #[test]
    fn every_sound_is_clean() {
        for &id in &SoundId::ALL {
            let clips = bank().variants(id);
            assert_eq!(clips.len(), id.variants(), "{id:?}");
            for (v, clip) in clips.iter().enumerate() {
                let s = clip.samples();
                let at = format!("{}_{}", id.name(), v + 1);
                assert!(s.iter().all(|x| x.is_finite()), "{at}: not finite");
                let st = analysis::measure(s);
                assert!(st.peak <= 0.95 && st.peak > 0.3, "{at}: peak {}", st.peak);
                // The fade-in: silent at the first sample, barely open
                // after a quarter of a millisecond.
                let opening = dsp::peak(&s[..12]);
                assert!(opening < 0.05, "{at}: opens at {opening}");
                assert!(st.end < 0.02 * st.peak, "{at}: ends at {}", st.end);
                assert_eq!(s[0], 0.0, "{at}: first sample");
                assert!(s[s.len() - 1].abs() < 1e-3, "{at}: last sample");
                assert!(st.dc.abs() < 0.01, "{at}: DC {}", st.dc);
                assert!((0.04..=4.0).contains(&st.seconds), "{at}: {} s", st.seconds);
                assert!(st.quiet < 0.6, "{at}: mostly silence ({})", st.quiet);
                assert!(st.rms > 0.01, "{at}: rms {}", st.rms);
            }
        }
    }

    #[test]
    fn sounds_are_deterministic_and_variants_differ() {
        for &id in &SoundId::ALL {
            let clips = bank().variants(id);
            // The same seed renders the same samples, bit for bit.
            assert_eq!(clips[0].samples(), &id.render(0)[..], "{id:?}");
            for a in 0..clips.len() {
                for b in a + 1..clips.len() {
                    assert_ne!(clips[a].samples(), clips[b].samples(), "{id:?} {a} {b}");
                }
            }
        }
    }

    #[test]
    fn variants_never_repeat_back_to_back() {
        let mut rng = Rng::for_floor(1, 0, 2);
        let mut last = None;
        let mut seen = [0; 5];
        for _ in 0..500 {
            let v = pick_variant(&mut rng, 5, last);
            assert!(v < 5);
            assert_ne!(Some(v), last);
            seen[v] += 1;
            last = Some(v);
        }
        assert!(seen.iter().all(|&n| n > 50), "{seen:?}");
        assert_eq!(pick_variant(&mut rng, 1, Some(0)), 0);
        assert_eq!(pick_variant(&mut rng, 0, None), 0);
        assert!(pick_variant(&mut rng, 3, Some(7)) < 3);
    }

    #[test]
    fn distance_side_and_walls_shape_what_is_heard() {
        let me = Listener {
            pos: Vec2::new(5.0, 5.0),
            yaw: 0.0,
        };
        let own = place(me, None, false);
        assert_eq!((own.gain, own.pan), (1.0, 0.0));
        let near = place(me, Some(Vec2::new(5.0, 4.0)), false);
        let far = place(me, Some(Vec2::new(5.0, -5.0)), false);
        assert!(near.gain > 0.9 && far.gain < 0.2 && far.gain > 0.0);
        assert!(far.cutoff < near.cutoff && far.reverb > near.reverb);
        // Facing north, east is to the right.
        let east = place(me, Some(Vec2::new(8.0, 5.0)), false);
        let west = place(me, Some(Vec2::new(2.0, 5.0)), false);
        assert!(east.pan > 0.5 && west.pan < -0.5);
        // Turned to face east, it is straight ahead.
        let turned = Listener {
            yaw: std::f32::consts::FRAC_PI_2,
            ..me
        };
        assert!(place(turned, Some(Vec2::new(8.0, 5.0)), false).pan.abs() < 1e-3);
        // Behind is duller than in front.
        let behind = place(me, Some(Vec2::new(5.0, 8.0)), false);
        let front = place(me, Some(Vec2::new(5.0, 2.0)), false);
        assert!(behind.cutoff < front.cutoff);
        // Through a wall, quieter and much duller.
        let walled = place(me, Some(Vec2::new(5.0, 2.0)), true);
        assert!(walled.gain < front.gain * 0.5 && walled.cutoff < front.cutoff * 0.5);
        // Out of earshot.
        assert_eq!(place(me, Some(Vec2::new(5.0, 40.0)), false).gain, 0.0);
        assert_eq!(place(me, Some(Vec2::new(f32::NAN, 0.0)), false).gain, 0.0);
    }

    fn ids(cues: &[Cue]) -> Vec<SoundId> {
        cues.iter().map(|c| c.id).collect()
    }

    #[test]
    fn combat_events_make_the_right_sounds() {
        let p = Vec2::new(1.0, 2.0);
        let hit = |kind| {
            ids(&cues_for(
                &[
                    Event::Struck { kind, pos: p },
                    Event::SwingHit {
                        damage: 9.0,
                        stroke: Stroke::Light { step: 1 },
                    },
                ],
                Hand::Light,
            ))
        };
        // A quick cut is the blow and the blade that dealt it; weight brings
        // a thump under them.
        assert_eq!(
            hit(EnemyKind::Skeleton),
            [SoundId::HitBone, SoundId::BiteBlade]
        );
        assert_eq!(
            hit(EnemyKind::Ghoul),
            [SoundId::HitFlesh, SoundId::BiteBlade]
        );
        assert_eq!(
            hit(EnemyKind::Bloat),
            [SoundId::HitFlesh, SoundId::BiteBlade]
        );
        assert_eq!(hit(EnemyKind::Imp), [SoundId::HitFlesh, SoundId::BiteBlade]);
        assert_eq!(
            hit(EnemyKind::Gaoler),
            [SoundId::HitFlesh, SoundId::BiteBlade]
        );
        assert_eq!(
            hit(EnemyKind::Brute),
            [SoundId::HitArmour, SoundId::BiteBlade]
        );
        assert_eq!(
            hit(EnemyKind::Lord),
            [SoundId::HitArmour, SoundId::BiteBlade]
        );
        assert_eq!(
            hit(EnemyKind::TombGuardian),
            [SoundId::HitArmour, SoundId::BiteBlade]
        );
        assert_eq!(
            hit(EnemyKind::BoneAbbot),
            [SoundId::HitBone, SoundId::BiteBlade]
        );
        assert_eq!(
            hit(EnemyKind::Broodmother),
            [SoundId::HitFlesh, SoundId::BiteBlade]
        );
        assert_eq!(
            hit(EnemyKind::CaveTroll),
            [SoundId::HitFlesh, SoundId::BiteBlade]
        );
        assert_eq!(
            hit(EnemyKind::Wight),
            [SoundId::HitFlesh, SoundId::BiteBlade]
        );

        // The swing differs between light and heavy weapons, and the hand.
        let swing = |hand| ids(&cues_for(&[Event::SwingStarted], hand));
        assert_eq!(swing(Hand::Light), [SoundId::SwingLight]);
        assert_eq!(swing(Hand::Heavy), [SoundId::SwingHeavy]);
        assert_eq!(swing(Hand::Bow), [SoundId::BowDraw]);
        assert_eq!(swing(Hand::Staff), [SoundId::Cast]);
        assert_eq!(swing(Hand::Wand), [SoundId::Cast]);
        assert_eq!(
            ids(&cues_for(&[Event::SwingMissed], Hand::Light)),
            [SoundId::Miss]
        );
        // A heavy weapon lands harder and lower.
        let heavy = cues_for(
            &[
                Event::Struck {
                    kind: EnemyKind::Skeleton,
                    pos: p,
                },
                Event::SwingHit {
                    damage: 9.0,
                    stroke: Stroke::Light { step: 1 },
                },
            ],
            Hand::Heavy,
        );
        assert_eq!(
            ids(&heavy),
            [SoundId::HitBone, SoundId::BiteBlunt, SoundId::Thump]
        );
        assert!(heavy[0].rate < 1.0 && heavy[2].gain > 0.7 * base_gain(SoundId::Thump));
        assert_eq!(heavy[0].at, Some(p));

        // Arrows and bolts, landing on bodies and on stone.
        let arrow = cues_for(
            &[
                Event::ShotFired {
                    kind: ShotKind::Arrow,
                },
                Event::Struck {
                    kind: EnemyKind::Ghoul,
                    pos: p,
                },
                Event::ShotHit {
                    kind: ShotKind::Arrow,
                    pos: p,
                },
                Event::ShotSpent {
                    kind: ShotKind::Arrow,
                    pos: p,
                },
            ],
            Hand::Bow,
        );
        assert_eq!(
            ids(&arrow),
            [
                SoundId::BowRelease,
                SoundId::ArrowImpact,
                SoundId::HitFlesh,
                SoundId::ArrowWall
            ]
        );
        let bolt = cues_for(
            &[
                Event::ShotFired {
                    kind: ShotKind::Bolt,
                },
                Event::Struck {
                    kind: EnemyKind::Skeleton,
                    pos: p,
                },
                Event::Struck {
                    kind: EnemyKind::Skeleton,
                    pos: p,
                },
                Event::ShotSpent {
                    kind: ShotKind::Bolt,
                    pos: p,
                },
                Event::OutOfMana,
            ],
            Hand::Staff,
        );
        assert_eq!(
            ids(&bolt),
            [
                SoundId::BoltRelease,
                SoundId::BoltBurst,
                SoundId::HitBone,
                SoundId::HitBone,
                SoundId::Fizzle
            ]
        );

        // Enemies: noticing (once per kind per tick), drawing back, dying.
        let room = cues_for(
            &[
                Event::EnemyNoticed {
                    kind: EnemyKind::Skeleton,
                    pos: p,
                },
                Event::EnemyNoticed {
                    kind: EnemyKind::Skeleton,
                    pos: p,
                },
                Event::EnemyNoticed {
                    kind: EnemyKind::Lord,
                    pos: p,
                },
                Event::EnemyWindup {
                    kind: EnemyKind::Brute,
                    pos: p,
                },
                Event::EnemyDied {
                    kind: EnemyKind::Ghoul,
                    elite: true,
                    pos: p,
                    loot_seed: 1,
                },
            ],
            Hand::Light,
        );
        assert_eq!(
            ids(&room),
            [
                SoundId::NoticeSkeleton,
                SoundId::NoticeLord,
                SoundId::TellHeavy,
                SoundId::DeathGhoul
            ]
        );
        assert!(room[1].delay > 0.0);
        assert!(room.iter().all(|c| c.at == Some(p)));

        // An enemy's blow whooshes as it commits, says nothing more as it
        // resolves, and a stagger jolts and cries out, all where it stands.
        for kind in EnemyKind::ALL {
            let blow = cues_for(
                &[
                    Event::EnemyCommitted { kind, pos: p },
                    Event::EnemyBlow {
                        kind,
                        pos: p,
                        reached: false,
                    },
                ],
                Hand::Light,
            );
            assert_eq!(blow.len(), 1, "{kind:?}");
            // The bosses', the bloat's slam, the wight's slow cut, the
            // gaoler's cleaver and the weight of the grub.
            let heavy = kind.is_boss_tier()
                || matches!(
                    kind,
                    EnemyKind::Bloat | EnemyKind::Wight | EnemyKind::Gaoler | EnemyKind::Grub
                );
            assert_eq!(blow[0].id == SoundId::SwingHeavy, heavy, "{kind:?}");
            assert!(blow[0].rate < 1.0 && blow[0].at == Some(p));
            let reel = cues_for(&[Event::EnemyStaggered { kind, pos: p }], Hand::Light);
            assert_eq!(reel.len(), 2, "{kind:?}");
            assert_eq!(reel[0].id, SoundId::Thump);
            assert!(reel.iter().all(|c| c.at == Some(p)));
        }

        // Closing the distance: a brace in a voice of its own, louder than
        // the tell before a blow and not the same sound; a rush as it sets
        // off; a crash against a wall; a scrabble aside from a shot; all
        // where it is.
        for kind in EnemyKind::ALL.into_iter().filter(|k| k.charge().is_some()) {
            let brace = cues_for(&[Event::EnemyBraced { kind, pos: p }], Hand::Bow);
            let tell = cues_for(&[Event::EnemyWindup { kind, pos: p }], Hand::Bow);
            assert_eq!(brace.len(), 1, "{kind:?}");
            assert_ne!(brace[0].id, tell[0].id, "{kind:?}");
            assert!(tier(brace[0].id) > tier(tell[0].id), "{kind:?}");
            assert_eq!(brace[0].at, Some(p));
        }
        for kind in EnemyKind::ALL {
            let one = |e: Event| cues_for(&[e], Hand::Light);
            let rush = one(Event::EnemyCharged { kind, pos: p });
            // A spider's is all feet, both as it darts in and as it springs
            // back out.
            let (off, away) = if kind == EnemyKind::Spider {
                (SoundId::DartSpider, SoundId::DartSpider)
            } else {
                (SoundId::Rush, SoundId::Scrabble)
            };
            assert_eq!(rush[0].id, off, "{kind:?}");
            assert_eq!(rush.len(), if kind == EnemyKind::Lord { 2 } else { 1 });
            let crash = one(Event::EnemyCrashed { kind, pos: p });
            assert_eq!(ids(&crash), [SoundId::Crash], "{kind:?}");
            let aside = one(Event::EnemySidestepped { kind, pos: p });
            assert_eq!(ids(&aside), [away], "{kind:?}");
            assert_eq!(one(Event::EnemyBraced { kind, pos: p }).len(), 1);
            for cue in rush.iter().chain(&crash).chain(&aside) {
                assert_eq!(cue.at, Some(p), "{kind:?}");
            }
        }
        // The brute's is the heaviest crash.
        let crash = |kind| cues_for(&[Event::EnemyCrashed { kind, pos: p }], Hand::Light)[0];
        assert!(crash(EnemyKind::Brute).rate < crash(EnemyKind::Ghoul).rate);

        // The player hurt, hard and soft, and dying.
        assert_eq!(
            ids(&cues_for(&[Event::PlayerHit { damage: 5.0 }], Hand::Light)),
            [SoundId::PlayerHurt]
        );
        assert_eq!(
            ids(&cues_for(&[Event::PlayerHit { damage: 25.0 }], Hand::Light)),
            [SoundId::PlayerHurt, SoundId::Thump]
        );
        assert_eq!(
            ids(&cues_for(&[Event::PlayerDied], Hand::Light)),
            [SoundId::PlayerDeath]
        );

        // The new verbs: a finisher or a heavy whooshes heavier, and lands
        // heavier; a dodge, a block, a parry, a broken guard and being
        // winded each have their sound.
        let big = cues_for(&[Event::SwingStarted, Event::Finisher], Hand::Light);
        assert_eq!(ids(&big), [SoundId::SwingHeavy]);
        let heavy_swing = cues_for(
            &[Event::SwingStarted, Event::HeavySwing { charge: 0.5 }],
            Hand::Heavy,
        );
        assert_eq!(ids(&heavy_swing), [SoundId::SwingHeavy]);
        assert!(heavy_swing[0].rate < 1.0);
        let landed = |stroke| {
            cues_for(
                &[
                    Event::Struck {
                        kind: EnemyKind::Skeleton,
                        pos: p,
                    },
                    Event::SwingHit {
                        damage: 9.0,
                        stroke,
                    },
                ],
                Hand::Light,
            )
        };
        let (light, finisher) = (landed(Stroke::Light { step: 2 }), landed(Stroke::Finisher));
        assert_eq!(ids(&light), [SoundId::HitBone, SoundId::BiteBlade]);
        assert_eq!(
            ids(&finisher),
            [SoundId::HitBone, SoundId::BiteBlade, SoundId::Thump]
        );
        assert!(finisher[0].rate < light[0].rate);
        let one = |e: Event| ids(&cues_for(&[e], Hand::Light));
        assert_eq!(one(Event::DodgeStarted), [SoundId::Miss]);
        assert_eq!(one(Event::Blocked { damage: 3.0 }), [SoundId::Block]);
        assert_eq!(one(Event::Parried), [SoundId::Parry]);
        assert_eq!(one(Event::GuardBroken), [SoundId::GuardBreak]);
        assert_eq!(one(Event::OutOfStamina), [SoundId::Deny]);
        assert!(one(Event::Evaded).is_empty());

        // A blast among a pack is capped.
        let mut pack = vec![
            Event::Struck {
                kind: EnemyKind::Ghoul,
                pos: p,
            };
            8
        ];
        pack.push(Event::ShotHit {
            kind: ShotKind::Bolt,
            pos: p,
        });
        let burst = cues_for(&pack, Hand::Staff);
        assert_eq!(burst.len(), 1 + MAX_BLOWS);
        // Its blows land one after another, the later ones softer, so their
        // peaks do not pile up.
        assert!(burst[1].delay < burst[2].delay && burst[2].delay < burst[3].delay);
        assert!(burst[2].gain < burst[1].gain);
        // A death follows the blow that dealt it.
        let kill = cues_for(
            &[
                Event::Struck {
                    kind: EnemyKind::Ghoul,
                    pos: p,
                },
                Event::EnemyDied {
                    kind: EnemyKind::Ghoul,
                    elite: false,
                    pos: p,
                    loot_seed: 0,
                },
                Event::SwingHit {
                    damage: 9.0,
                    stroke: Stroke::Light { step: 1 },
                },
            ],
            Hand::Light,
        );
        assert_eq!(
            ids(&kill),
            [
                SoundId::DeathGhoul,
                SoundId::HitFlesh,
                SoundId::BiteBlade,
                SoundId::KillBlow
            ]
        );
        assert!(kill[0].delay > kill[1].delay);

        // Props: smashed wood and clay, and a knock on wood that holds, all
        // where the prop stands. A swing that lands only on props is no
        // miss, and a heavy weapon's weight lands on the prop.
        let q = Vec2::new(4.0, 5.0);
        let swung = |prop: Event, hand| {
            cues_for(
                &[
                    prop,
                    Event::SwingHit {
                        damage: 9.0,
                        stroke: Stroke::Light { step: 1 },
                    },
                ],
                hand,
            )
        };
        let broken = |kind| Event::PropBroken {
            kind,
            pos: q,
            loot_seed: 3,
        };
        let knocked = |kind| Event::PropStruck { kind, pos: q };
        for kind in PropKind::ALL {
            let smash = swung(broken(kind), Hand::Light);
            let want = match kind.stuff() {
                Stuff::Wood => SoundId::WoodSmash,
                Stuff::Clay => SoundId::ClaySmash,
            };
            assert_eq!(ids(&smash), [want], "{kind:?}");
            assert_eq!(smash[0].at, Some(q), "{kind:?}");
            let knock = swung(knocked(kind), Hand::Light);
            assert_eq!(ids(&knock), [SoundId::WoodKnock], "{kind:?}");
            assert_eq!(knock[0].at, Some(q), "{kind:?}");
            // A smash is louder than a knock on the same thing.
            assert!(smash[0].gain > knock[0].gain, "{kind:?}");
        }
        // Wood tells its kinds apart: a barrel lower than a crate, a chair
        // lighter and higher, a table and a bookshelf heavier.
        let smash = |kind| swung(broken(kind), Hand::Light)[0];
        let (barrel, crate_, chair) = (
            smash(PropKind::Barrel),
            smash(PropKind::Crate),
            smash(PropKind::Chair),
        );
        let (table, shelf) = (smash(PropKind::Table), smash(PropKind::Shelf));
        assert!(barrel.rate < crate_.rate && chair.rate > crate_.rate);
        assert!(chair.gain < crate_.gain);
        assert!(table.gain > crate_.gain && shelf.gain > crate_.gain);
        assert!(table.rate < crate_.rate && shelf.rate < crate_.rate);
        let heavy = swung(broken(PropKind::Barrel), Hand::Heavy);
        assert_eq!(ids(&heavy), [SoundId::WoodSmash, SoundId::Thump]);
        assert_eq!(heavy[1].at, Some(q));
        // A body and a prop in one blow: the body first, the prop after it.
        let both = cues_for(
            &[
                Event::Struck {
                    kind: EnemyKind::Skeleton,
                    pos: p,
                },
                broken(PropKind::Crate),
                Event::SwingHit {
                    damage: 9.0,
                    stroke: Stroke::Light { step: 1 },
                },
            ],
            Hand::Light,
        );
        assert_eq!(
            ids(&both),
            [SoundId::HitBone, SoundId::WoodSmash, SoundId::BiteBlade]
        );
        assert!(both[1].delay > both[0].delay);
        // A blast among a room of barrels is capped too.
        let mut room = vec![broken(PropKind::Barrel); 6];
        room.push(Event::ShotSpent {
            kind: ShotKind::Bolt,
            pos: q,
        });
        let blast = cues_for(&room, Hand::Staff);
        assert_eq!(blast.len(), 1 + MAX_BLOWS);
        assert!(blast[2].gain < blast[1].gain && blast[2].delay > blast[1].delay);
        // An arrow into a prop thunks home rather than clattering on stone.
        let shot = |events: &[Event]| ids(&cues_for(events, Hand::Bow));
        let spent = Event::ShotSpent {
            kind: ShotKind::Arrow,
            pos: q,
        };
        assert_eq!(
            shot(&[knocked(PropKind::Barrel), spent]),
            [SoundId::ArrowImpact, SoundId::WoodKnock]
        );
        assert_eq!(
            shot(&[broken(PropKind::Urn), spent]),
            [SoundId::ArrowImpact, SoundId::ClaySmash]
        );
        assert_eq!(shot(&[spent]), [SoundId::ArrowWall]);
        // With nothing after to say how, it is still heard.
        assert_eq!(
            ids(&cues_for(&[broken(PropKind::Urn)], Hand::Light)),
            [SoundId::ClaySmash]
        );
    }

    #[test]
    fn a_creature_cries_out_after_the_blow_and_not_at_every_one() {
        let dt = 1.0 / 60.0;
        let kind = EnemyKind::Ghoul;
        let at = |x: f32| Vec2::new(x, 2.0);
        let struck = |x: f32| Event::Struck { kind, pos: at(x) };
        let mut cries = Cries::default();
        // One cry, its own, just behind the blow.
        let first = cries.tick(&[struck(1.0)], dt);
        assert_eq!(ids(&first), [SoundId::HurtGhoul]);
        assert!((0.03..=0.05).contains(&first[0].delay));
        assert_eq!(first[0].at, Some(at(1.0)));
        // A knife at it five times a second, pushing it back as it goes,
        // draws one every few cuts, for as long as that goes on.
        let mut heard = 0;
        for i in 1..=300 {
            let blow = [struck(1.0 + 0.001 * i as f32)];
            let events = if i % 12 == 0 { &blow[..] } else { &[] };
            heard += cries.tick(events, dt).len();
        }
        assert!((5..=8).contains(&heard), "{heard} cries at 25 cuts");
        // One across the room is another, and cries for itself.
        assert_eq!(cries.tick(&[struck(1.3)], 5.0).len(), 1);
        assert_eq!(cries.tick(&[struck(9.0)], dt).len(), 1);
        // A blow through a pack: two of them, the second softer and after.
        let pack: Vec<Event> = (0..5).map(|i| struck(1.0 + 0.4 * i as f32)).collect();
        let two = cries.tick(&pack, 5.0);
        assert_eq!(two.len(), MAX_CRIES);
        assert!(two[1].gain < two[0].gain && two[1].delay > two[0].delay);
        // Slain, its death speaks for it, and thrown off balance its reel
        // does, that tick and just after; the one beside it is still heard.
        let died = Event::EnemyDied {
            kind,
            elite: false,
            pos: at(1.0),
            loot_seed: 0,
        };
        let reeled = Event::EnemyStaggered { kind, pos: at(1.0) };
        assert!(cries.tick(&[struck(1.0), died], 5.0).is_empty());
        assert!(cries.tick(&[reeled, struck(1.0)], 5.0).is_empty());
        assert!(cries.tick(&[struck(1.0)], dt).is_empty());
        let beside = cries.tick(&[struck(1.0), died, struck(1.4)], 5.0);
        assert_eq!(beside.len(), 1);
        assert_eq!(beside[0].at, Some(at(1.4)));
        // Each kind has a cry of its own, and reels with the same, deeper
        // and louder than it takes a blow.
        let mut all: Vec<SoundId> = Vec::new();
        for kind in EnemyKind::ALL {
            let pos = at(0.0);
            let cry = Cries::default().tick(&[Event::Struck { kind, pos }], dt)[0];
            let reel = cues_for(&[Event::EnemyStaggered { kind, pos }], Hand::Light)[1];
            assert_eq!(cry.id, reel.id, "{kind:?}");
            assert!(reel.rate < cry.rate && reel.gain > cry.gain, "{kind:?}");
            assert!(!all.contains(&cry.id), "{kind:?}");
            all.push(cry.id);
        }
    }

    #[test]
    fn a_pack_cut_down_and_closing_in_mixes_clean() {
        // Rats and ghouls all round, struck twice a second by blows that
        // reach three of them, and every foot of them heard.
        let near = |i: usize| Vec2::from_angle(i as f32) * 1.1;
        let mut cries = Cries::default();
        let mut script: Script = Vec::new();
        for i in 0..24 {
            let kind = [EnemyKind::Ghoul, EnemyKind::Rat, EnemyKind::Skeleton][i % 3];
            let mut events: Vec<Event> = (0..3)
                .map(|k| Event::Struck {
                    kind,
                    pos: near(i + k),
                })
                .collect();
            events.push(Event::SwingHit {
                damage: 9.0,
                stroke: Stroke::Light { step: 1 },
            });
            let blow = i % 4 == 0;
            let events = if blow { &events[..] } else { &[] };
            let mut cues = cues_for(events, Hand::Light);
            cues.extend(cries.tick(events, 0.125));
            cues.extend((0..2).map(|k| kind.def().voice.step.cue().at(near(i + k))));
            script.push((0.125 * i as f32, if blow { "blow" } else { "feet" }, cues));
        }
        let scene = mix_script(bank(), "pack.wav", script, 4.0, 3);
        assert!(scene.peak_db() < -3.0, "{:?}", scene.summary());
        assert!(scene.meter.reducing_share() < 0.005);
        // Feet are plainly under the blows.
        let loudest = |label: &str| {
            let of = scene.moments.iter().filter(|m| m.label == label);
            let (n, sum) = of.fold((0.0, 0.0), |(n, s), m| (n + 1.0, s + m.loudness));
            sum / n
        };
        assert!(loudest("feet") < loudest("blow") - 3.0);
        for kind in EnemyKind::ALL {
            let step = kind.def().voice.step.cue().gain;
            assert!(step < 0.8 * base_gain(SoundId::HitFlesh), "{kind:?}");
        }
    }

    #[test]
    fn a_weapon_bites_its_own_way_and_a_chain_climbs() {
        let light = |step| Stroke::Light { step };
        let id = |hand| bite_cue(hand, light(1)).map(|c| c.id);
        assert_eq!(id(Hand::Light), Some(SoundId::BiteBlade));
        assert_eq!(id(Hand::Cleaver), Some(SoundId::BiteAxe));
        assert_eq!(id(Hand::Pole), Some(SoundId::BiteBlunt));
        assert_eq!(id(Hand::Bow), None);
        for hand in every_hand() {
            let Some(first) = bite_cue(hand, light(1)) else {
                continue;
            };
            let (second, last) = (
                bite_cue(hand, light(2)).unwrap(),
                bite_cue(hand, Stroke::Finisher).unwrap(),
            );
            assert!(second.rate > first.rate, "{hand:?}");
            assert!(last.rate < first.rate && last.gain > first.gain, "{hand:?}");
        }
    }

    #[test]
    fn a_killing_blow_is_heard_and_poison_is_not_one() {
        let pos = Vec2::new(1.0, 2.0);
        let kind = EnemyKind::Ghoul;
        let died = |elite| Event::EnemyDied {
            kind,
            elite,
            pos,
            loot_seed: 0,
        };
        let hit = Event::SwingHit {
            damage: 30.0,
            stroke: Stroke::Finisher,
        };
        let kills = |events: &[Event]| -> Vec<Cue> {
            cues_for(events, Hand::Light)
                .into_iter()
                .filter(|c| c.id == SoundId::KillBlow)
                .collect()
        };
        let struck = Event::Struck { kind, pos };
        // One however many fell, in place of the thump, before the fall.
        let two = [struck, died(false), struck, died(false), hit];
        let heard = kills(&two);
        assert_eq!(heard.len(), 1);
        assert!(heard[0].delay < DEATH_AFTER);
        assert!(!ids(&cues_for(&two, Hand::Light)).contains(&SoundId::Thump));
        // An elite's is bigger.
        let elite = kills(&[struck, died(true), hit]);
        assert!(elite[0].gain > heard[0].gain && elite[0].rate < heard[0].rate);
        // Nobody struck what the poison took.
        assert!(kills(&[Event::PoisonBit { kind, pos }, died(false)]).is_empty());
        assert!(kills(&[struck, hit]).is_empty());
    }

    #[test]
    fn a_shield_is_heard_turning_a_blow_and_louder_giving_way() {
        let pos = Vec2::new(3.0, 1.0);
        let kind = EnemyKind::Wight;
        let turned = cues_for(&[Event::EnemyGuarded { kind, pos }], Hand::Light);
        assert_eq!(ids(&turned), [SoundId::ShieldKnock]);
        assert_eq!(turned[0].at, Some(pos));
        let broken = [
            Event::EnemyGuardBroken { kind, pos },
            Event::EnemyStaggered { kind, pos },
        ];
        let broken = cues_for(&broken, Hand::Heavy);
        assert_eq!(broken[0].id, SoundId::ShieldBreak);
        assert_eq!(broken[0].at, Some(pos));
        assert!(tier(SoundId::ShieldBreak) > tier(SoundId::ShieldKnock));
        // What has no shield makes neither.
        let kind = EnemyKind::Ghoul;
        for event in [
            Event::EnemyGuarded { kind, pos },
            Event::EnemyGuardBroken { kind, pos },
        ] {
            assert!(cues_for(&[event], Hand::Light).is_empty());
        }
    }

    #[test]
    fn an_imp_s_fire_is_heard_gathering_thrown_landing_and_burning() {
        let (p, q) = (Vec2::new(3.0, 1.0), Vec2::new(6.0, 1.0));
        let (kind, feat) = (EnemyKind::Imp, Feat::Lob);
        let one = |event| {
            let cues = cues_for(&[event], Hand::Light);
            assert_eq!(cues.len(), 1, "{event:?}");
            cues[0]
        };
        let gather = one(Event::EnemyFeat { kind, feat, pos: p });
        let throw = one(Event::EnemyFeatDone { kind, feat, pos: p });
        assert_eq!((gather.id, gather.at), (SoundId::GatherImp, Some(p)));
        assert_eq!((throw.id, throw.at), (SoundId::ThrowImp, Some(p)));
        let landed = Event::LobLanded {
            kind,
            pos: q,
            radius: 0.75,
        };
        // It comes down over what it catches.
        let struck = Event::Struck {
            kind: EnemyKind::Skeleton,
            pos: q,
        };
        let caught = cues_for(&[landed, struck], Hand::Light);
        assert_eq!(ids(&caught), [SoundId::GobLands, SoundId::HitBone]);
        assert!(caught[0].at == Some(q) && caught[1].gain < caught[0].gain);
        // Standing in it is the player's own, and less than a blow is.
        let burned = cues_for(&[Event::Burned { damage: 5.0 }], Hand::Light);
        assert_eq!(ids(&burned), [SoundId::Singe, SoundId::PlayerHurt]);
        let hit = cues_for(&[Event::PlayerHit { damage: 5.0 }], Hand::Light);
        assert!(burned.iter().all(|c| c.at.is_none()) && burned[1].gain < hit[0].gain);
        // The warnings are louder than what they warn of is told by a swipe.
        assert!(tier(SoundId::GatherImp) > tier(SoundId::TellImp));
        assert!(tier(SoundId::GobLands) > tier(SoundId::GatherImp));
    }

    #[test]
    fn an_imp_that_blinks_is_heard_going_and_then_jeering_where_it_is() {
        let (p, q) = (Vec2::new(1.0, 1.0), Vec2::new(-3.0, 3.0));
        let (kind, feat) = (EnemyKind::Imp, Feat::Blink);
        let tell = cues_for(&[Event::EnemyFeat { kind, feat, pos: p }], Hand::Light);
        assert_eq!(ids(&tell), [SoundId::DrawInImp]);
        assert_eq!(tell[0].at, Some(p));
        // Gone from where it was, and a moment after that out where it is.
        let blinked = [
            Event::EnemyFeatDone { kind, feat, pos: p },
            Event::EnemyBlinked {
                kind,
                from: p,
                to: q,
            },
        ];
        let cues = cues_for(&blinked, Hand::Light);
        assert_eq!(ids(&cues), [SoundId::GoneImp, SoundId::TauntImp]);
        assert_eq!((cues[0].at, cues[1].at), (Some(p), Some(q)));
        assert!(cues[0].delay == 0.0 && cues[1].delay > 0.0 && cues[1].delay < 0.1);
        // With nowhere to go it says nothing more.
        assert!(cues_for(&blinked[..1], Hand::Light).is_empty());
        // Nor does a kind that cannot.
        let ghoul = Event::EnemyBlinked {
            kind: EnemyKind::Ghoul,
            from: p,
            to: q,
        };
        assert!(cues_for(&[ghoul], Hand::Light).is_empty());
        // A voice going in and coming out, and only air between.
        assert!(is_voice(SoundId::DrawInImp) && is_voice(SoundId::TauntImp));
        assert!(!is_voice(SoundId::GoneImp));
        // From as far behind the player as it goes, the jeer is still heard
        // over their own footstep; and it is made a good deal louder than
        // the pop, which is heard from nearer.
        let blink = kind.blink().unwrap();
        let ears = Listener {
            pos: Vec2::ZERO,
            yaw: 0.0,
        };
        let far = place(ears, Some(Vec2::new(0.0, blink.furthest)), false);
        let jeer = heard_db(cues[1]);
        let step = heard_db(Cue::new(SoundId::Footstep));
        assert!(jeer + analysis::db(far.gain) > step + 2.0, "{jeer} {step}");
        assert!(jeer > heard_db(cues[0]) + 5.0);
        // And it stands over the cackle it notices the player with.
        assert!(jeer > heard_db(Cue::new(SoundId::NoticeImp)) + 3.0);
    }

    #[test]
    fn imps_blinking_mix_clean() {
        let scene = blink_scene(bank());
        assert!(scene.samples.iter().all(|x| x.is_finite()));
        let m = scene.meter;
        assert!(m.max_reduction_db() < 1.0, "{:?}", scene.summary());
        for moment in &scene.moments {
            assert!(moment.peak_db < -4.0, "{moment:?}");
        }
        let at = |label: &str| {
            let found = scene.moments.iter().find(|m| m.label == label);
            found
                .unwrap_or_else(|| panic!("no moment {label}"))
                .loudness
        };
        // Three of them are more than one, and still under a blow landing.
        let (one, three) = (at("out behind, left"), at("three out at once"));
        assert!(three > one && three < MID_LOUDNESS, "{one} {three}");
    }

    #[test]
    fn a_trap_is_heard_giving_loosing_landing_and_rising() {
        let pos = Vec2::new(3.0, 1.0);
        let kind = ShotKind::Dart;
        let shot = Event::EnemyShot {
            kind: EnemyKind::Skeleton,
            shot: kind,
            pos,
        };
        for (event, id) in [
            (Event::PlateSprung { pos }, SoundId::PlateSink),
            (
                Event::DartLoosed { pos, dir: Vec2::X },
                SoundId::DartRelease,
            ),
            (shot, SoundId::DartRelease),
            (Event::ShotHit { kind, pos }, SoundId::DartImpact),
            (Event::ShotSpent { kind, pos }, SoundId::DartWall),
            (Event::PlateReset { pos }, SoundId::PlateRise),
        ] {
            // Each at once, at its own pitch, from where it happens.
            let cues = cues_for(&[event], Hand::Light);
            assert_eq!(cues, [Cue::new(id).at(pos)], "{event:?}");
            assert!(!is_voice(id));
        }
        // The click is over before the first dart leaves, and one dart is
        // all but over before the next.
        let seconds = |id: SoundId, v: usize| bank().variants(id)[v].seconds();
        for v in 0..SoundId::PlateSink.variants() {
            let click = seconds(SoundId::PlateSink, v);
            assert!(click < crate::traps::LOOSE_AFTER - 0.05, "{click}");
        }
        for v in 0..SoundId::DartRelease.variants() {
            let dart = seconds(SoundId::DartRelease, v);
            assert!(dart < crate::traps::DART_SPACING + 0.05, "{dart}");
        }
    }

    #[test]
    fn a_plate_giving_is_plainly_heard_over_steps_and_the_dungeon() {
        let plate = heard_db(Cue::new(SoundId::PlateSink));
        // Well over the player's own feet, which it goes with every time.
        let step = heard_db(Cue::new(SoundId::Footstep));
        assert!(plate > step + 8.0, "{plate} dB over a footstep's {step}");
        assert!(peak_db(Cue::new(SoundId::PlateSink)) > peak_db(Cue::new(SoundId::Footstep)) + 8.0);
        // And over the dungeon's own noise, even at its loudest.
        let quiet = hush(bank(), 30.0, 1);
        let settled = &quiet[2 * dsp::samples(1.0)..];
        let (all, most) = (
            analysis::loudness_mean_stereo(settled),
            analysis::loudness_stereo(settled),
        );
        assert!(
            plate > all + 6.0 && plate > most + 3.0,
            "{plate} {all} {most}"
        );
        // But a click, not a blow; and coming up again it cannot be taken
        // for the warning.
        assert!(plate < heard_db(Cue::new(SoundId::HitFlesh)), "{plate}");
        assert!(heard_db(Cue::new(SoundId::PlateRise)) < plate - 7.0);
        // A dart is under an arrow, going in or spent.
        for (dart, arrow) in [
            (SoundId::DartImpact, SoundId::ArrowImpact),
            (SoundId::DartWall, SoundId::ArrowWall),
        ] {
            let (dart, arrow) = (heard_db(Cue::new(dart)), heard_db(Cue::new(arrow)));
            assert!(dart < arrow - 1.0, "{dart} {arrow}");
        }
    }

    #[test]
    fn a_door_s_sound_keeps_time_with_its_leaf() {
        use crate::doors::{LEVER_TIME, SWING_TIME};
        // The arm is heard to stop as it stops, before its gate stirs, and
        // each leaf to come to rest as it does.
        let stop = library::LEVER_DOWN;
        assert!((LEVER_TIME - 0.05..=LEVER_TIME).contains(&stop), "{stop}");
        for home in [library::GATE_HOME, library::UNBARRED_HOME] {
            assert!((home - SWING_TIME).abs() < 0.05, "{home}");
        }
        assert_eq!(gate_cue(Vec2::new(9.0, 2.0), Vec2::ZERO).rate, 1.0);
        assert_eq!(gate_cue(Vec2::new(9.0, 2.0), Vec2::ZERO).delay, 0.0);
    }

    #[test]
    fn a_gate_across_the_floor_is_heard_from_the_way_it_lies() {
        let me = Listener {
            pos: Vec2::ZERO,
            yaw: 0.0,
        };
        // Through the real mixer, as heard past the walls between.
        let heard = |gate: Vec2| {
            let cue = gate_cue(gate, me.pos);
            assert_eq!(cue.id, SoundId::GateOpen);
            let heard = place(me, cue.at, true);
            let n = cue.id.variants();
            let all = (0..n).map(|v| {
                let mut mixer = Mixer::new(dsp::RATE);
                mixer.play(
                    bank().variants(cue.id)[v].clone(),
                    Play {
                        gain: cue.gain * bank().trim(cue.id, v) * heard.gain,
                        pan: heard.pan,
                        rate: cue.rate,
                        reverb: heard.reverb,
                        cutoff: heard.cutoff,
                        delay: cue.delay,
                    },
                );
                let mut out = vec![0.0; 2 * dsp::samples(2.0)];
                mixer.render(&mut out);
                let side = |k: usize| out.iter().skip(k).step_by(2).map(|x| x * x).sum::<f32>();
                (analysis::loudness_stereo(&out), side(1) / side(0))
            });
            let (loud, lean) = all.fold((0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
            (loud / n as f32, lean / n as f32)
        };
        // At the far end of a floor it is as loud as the player's own feet,
        // and lies to the side it is on.
        let step = heard_db(Cue::new(SoundId::Footstep));
        let (east, lean_east) = heard(Vec2::new(20.0, 0.0));
        let (west, lean_west) = heard(Vec2::new(-20.0, 0.0));
        assert!(east > step && west > step, "{east} {west} {step}");
        assert!(
            lean_east > 2.0 && lean_west < 0.5,
            "{lean_east} {lean_west}"
        );
        // Near by it is louder, and never louder than a slam.
        let (near, _) = heard(Vec2::new(5.0, 0.0));
        assert!(near > east + 1.0, "{near} {east}");
        assert!(tier(SoundId::GateOpen) <= tier(SoundId::Slam));
    }

    #[test]
    fn levers_doors_and_traps_mix_clean() {
        let scene = hazard_scene(bank());
        assert!(scene.samples.iter().all(|x| x.is_finite()));
        let m = scene.meter;
        assert!(m.max_reduction_db() < 1.0, "{:?}", scene.summary());
        for moment in &scene.moments {
            assert!(moment.peak_db < -4.0, "{moment:?}");
        }
        let at = |label: &str| {
            let found = scene.moments.iter().find(|m| m.label == label);
            found
                .unwrap_or_else(|| panic!("no moment {label}"))
                .loudness
        };
        // The plate is the plainest thing there is until the darts land,
        // and even across the room it is no less than a footstep.
        let step = at("footstep, by a trap");
        let plate = at("a plate gives underfoot");
        assert!(plate > step + 8.0, "{plate} {step}");
        assert!(plate < at("a dart hits the player"), "{plate}");
        assert!(at("a plate gives across the room") > step - 1.0);
        // The nearer gate over the lever that opened it, the far one near
        // enough as loud, and either over a door that only rattles.
        let (near, far) = (
            at("its gate opens, 6 tiles off"),
            at("its gate opens, 30 tiles off"),
        );
        assert!(near > at("a lever pulled"), "{near}");
        assert!(far > near - 5.0 && far < near, "{far} {near}");
        assert!(far > at("a barred door tried"), "{far}");
    }

    #[test]
    fn a_slain_bloat_is_heard_swelling_then_bursting_over_what_it_catches() {
        let (p, q) = (Vec2::new(3.0, 1.0), Vec2::new(4.0, 1.0));
        let kind = EnemyKind::Bloat;
        let died = Event::EnemyDied {
            kind,
            elite: false,
            pos: p,
            loot_seed: 0,
        };
        let swell = cues_for(&[died], Hand::Light);
        assert_eq!(ids(&swell), [SoundId::SwellBloat]);
        assert_eq!(swell[0].at, Some(p));
        let struck = Event::Struck {
            kind: EnemyKind::Skeleton,
            pos: q,
        };
        let burst = cues_for(&[Event::EnemyBurst { kind, pos: p }, struck], Hand::Heavy);
        assert_eq!(ids(&burst), [SoundId::BurstBloat, SoundId::HitBone]);
        assert_eq!((burst[0].at, burst[1].at), (Some(p), Some(q)));
        assert!(burst[1].gain < burst[0].gain);
        // The warning carries over any tell, and the burst over the warning.
        assert!(tier(SoundId::SwellBloat) > tier(SoundId::TellHeavy));
        assert!(tier(SoundId::BurstBloat) > tier(SoundId::SwellBloat));
        // Nothing else goes off.
        let quiet = Event::EnemyBurst {
            kind: EnemyKind::Ghoul,
            pos: p,
        };
        assert!(cues_for(&[quiet], Hand::Light).is_empty());
    }

    #[test]
    fn a_hook_is_heard_whirled_thrown_and_then_biting_or_falling() {
        let (p, q) = (Vec2::new(3.0, 1.0), Vec2::new(6.0, 1.0));
        let kind = EnemyKind::Gaoler;
        let feat = Feat::Hook;
        for (event, id, at) in [
            (
                Event::EnemyFeat { kind, feat, pos: p },
                SoundId::HookWhirl,
                p,
            ),
            (
                Event::EnemyFeatDone { kind, feat, pos: p },
                SoundId::HookThrow,
                p,
            ),
            (Event::Hooked { kind, pos: q }, SoundId::HookBite, q),
            (Event::HookFell { kind, pos: q }, SoundId::HookFall, q),
            (Event::HookFreed { kind, pos: q }, SoundId::HookFall, q),
        ] {
            let cues = cues_for(&[event], Hand::Light);
            assert_eq!(ids(&cues), [id], "{event:?}");
            assert_eq!(cues[0].at, Some(at), "{event:?}");
        }
        // Let go of, it is only the chain dropping: less than a miss.
        let fell = cues_for(&[Event::HookFell { kind, pos: q }], Hand::Light);
        let freed = cues_for(&[Event::HookFreed { kind, pos: q }], Hand::Light);
        assert!(freed[0].gain < fell[0].gain);
        // The whirl is over as he lets go, or a hair before.
        let windup = kind.hook().unwrap().windup;
        for v in 0..SoundId::HookWhirl.variants() {
            let seconds = SoundId::HookWhirl.render(v).len() as f32 / dsp::RATE as f32;
            assert!(
                (windup - 0.12..=windup + 0.1).contains(&seconds),
                "{seconds}"
            );
        }
    }

    #[test]
    fn a_feat_is_warned_of_and_heard_where_it_happens() {
        let p = Vec2::new(3.0, 1.0);
        let one = |e: Event| cues_for(&[e], Hand::Light);
        let mut seen = 0;
        for kind in EnemyKind::ALL {
            let voice = kind.def().voice;
            for feat in Feat::ALL {
                let tell = one(Event::EnemyFeat { kind, feat, pos: p });
                let done = one(Event::EnemyFeatDone { kind, feat, pos: p });
                if kind.feat_windup(feat).is_none() {
                    assert!(tell.is_empty() && done.is_empty(), "{kind:?} {feat:?}");
                    continue;
                }
                seen += 1;
                assert_eq!(tell.len(), 1, "{kind:?} {feat:?}");
                assert_eq!(tell[0].at, Some(p), "{kind:?} {feat:?}");
                // A warning, as a brace is: not the tell before a blow, and
                // louder than it...
                assert_ne!(tell[0].id, voice.tell.id, "{kind:?} {feat:?}");
                assert!(tier(tell[0].id) >= tier(SoundId::BraceGhoul));
                assert!(tier(tell[0].id) > tier(voice.tell.id));
                // ...and not what it does before a charge, which is met
                // another way.
                if kind.charge().is_some() {
                    assert_ne!(tell[0].id, voice.brace, "{kind:?} {feat:?}");
                }
                // A spell let go is heard as its shot, a blink where it
                // comes out, and what is gone under the floor not at all.
                let silent = matches!(feat, Feat::Spell | Feat::Blink | Feat::Dive);
                let heard = usize::from(!silent);
                assert_eq!(done.len(), heard, "{kind:?} {feat:?}");
                for cue in &done {
                    assert_eq!(cue.at, Some(p), "{kind:?} {feat:?}");
                    assert_ne!(cue.id, tell[0].id, "{kind:?} {feat:?}");
                }
            }
        }
        assert_eq!(seen, 15);
        // The two that slam share the sound of it, the bigger one deeper.
        let slam = |kind| {
            one(Event::EnemyFeatDone {
                kind,
                feat: Feat::Slam,
                pos: p,
            })[0]
        };
        let (guardian, troll) = (slam(EnemyKind::TombGuardian), slam(EnemyKind::CaveTroll));
        assert_eq!((guardian.id, troll.id), (SoundId::Slam, SoundId::Slam));
        assert!(troll.rate < guardian.rate);
        // It lands over anything it was warned of by, and over a crash.
        assert!(tier(SoundId::Slam) > tier(SoundId::HeaveTroll));
        assert!(tier(SoundId::Slam) > tier(SoundId::Crash));
    }

    #[test]
    fn a_boss_that_lets_the_player_go_grumbles_under_its_notice() {
        let pos = Vec2::new(1.0, 2.0);
        for kind in EnemyKind::ALL.into_iter().filter(|k| k.is_boss()) {
            let let_go = cues_for(&[Event::EnemyWithdrew { kind, pos }], Hand::Light);
            let [cue] = let_go[..] else {
                panic!("{kind:?}: {let_go:?}");
            };
            let voice = kind.def().voice;
            assert_eq!((cue.id, cue.at), (voice.idle.id, Some(pos)));
            // Over its muttering and a tell, and well under the cry that
            // says it has seen them.
            assert!(cue.gain > voice.idle.cue().gain, "{kind:?}");
            assert!(cue.gain > base_gain(SoundId::TellHeavy), "{kind:?}");
            assert!(cue.gain < 0.7 * base_gain(voice.notice), "{kind:?}");
            let whole = [Event::EnemyRestored { kind, pos }];
            assert!(cues_for(&whole, Hand::Light).is_empty());
        }
    }

    /// One or more of every variant of an enum, as they are listed: bare
    /// names after a colon, or each with its samples in braces. Leaving a
    /// variant out does not build, so a new one cannot go unheard here.
    macro_rules! every {
        ($kind:ident: $($variant:ident),+ $(,)?) => {
            every!($kind { $($variant: [$kind::$variant],)+ })
        };
        ($kind:ident { $($variant:ident: $samples:expr),+ $(,)? }) => {{
            let named = |x: &$kind| match x {
                $($kind::$variant { .. } => stringify!($variant),)+
            };
            let mut all: Vec<$kind> = Vec::new();
            $(
                let samples: Vec<$kind> = $samples.into_iter().collect();
                assert!(!samples.is_empty(), "no {}", stringify!($variant));
                for x in &samples {
                    assert_eq!(named(x), stringify!($variant), "{x:?} is misfiled");
                }
                all.extend(samples);
            )+
            all
        }};
    }

    /// Whatever is held, as far as its sound goes.
    fn every_hand() -> Vec<Hand> {
        every!(Hand: Fists, Light, Hatchet, Pole, Heavy, Cleaver, Knife, Bow, Staff, Wand)
    }

    /// Every event there is, with every kind of thing it can tell of and
    /// its numbers small and large.
    fn every_event() -> Vec<Event> {
        let pos = Vec2::new(1.0, 2.0);
        let loot_seed = 0;
        let kinds = EnemyKind::ALL;
        let props = every!(PropKind: Barrel, Crate, Urn, Table, Chair, Shelf, Coffer, Reliquary);
        let shots = every!(ShotKind: Arrow, Bolt, Bullet, Dart);
        let feats = every!(Feat: Slam, Spell, Summons, Lob, Hook, Blink, Keen, Dive, Erupt, Breath);
        let refusals = every!(Refusal: Cooldown, Stamina, Mana, Weapon, Target);
        let strokes = every!(Stroke {
            Light: [1, 2, 3].map(|step| Stroke::Light { step }),
            Finisher: [Stroke::Finisher],
            Heavy: [0.0, 0.5, 1.0].map(|charge| Stroke::Heavy { charge }),
        });
        let damages = [0.0, 3.0, 15.0, 1e6];
        let shares = [0.0, 0.2, 0.5, 1.0];
        let featured = || {
            let of = |kind| feats.iter().map(move |&feat| (kind, feat));
            kinds.into_iter().flat_map(of)
        };
        every!(Event {
            SwingStarted: [Event::SwingStarted],
            SwingHit: strokes.iter().map(|&stroke| Event::SwingHit {
                damage: 9.0,
                stroke
            }),
            SwingMissed: [Event::SwingMissed],
            EnemyNoticed: kinds.map(|kind| Event::EnemyNoticed { kind, pos }),
            Struck: kinds.map(|kind| Event::Struck { kind, pos }),
            EnemyWindup: kinds.map(|kind| Event::EnemyWindup { kind, pos }),
            EnemyCommitted: kinds.map(|kind| Event::EnemyCommitted { kind, pos }),
            EnemyBlow: kinds.map(|kind| Event::EnemyBlow {
                kind,
                pos,
                reached: true
            }),
            EnemyShot: shots.iter().map(|&shot| Event::EnemyShot {
                kind: EnemyKind::Skeleton,
                shot,
                pos,
            }),
            EnemyBraced: kinds.map(|kind| Event::EnemyBraced { kind, pos }),
            EnemyCharged: kinds.map(|kind| Event::EnemyCharged { kind, pos }),
            EnemyCrashed: kinds.map(|kind| Event::EnemyCrashed { kind, pos }),
            EnemySidestepped: kinds.map(|kind| Event::EnemySidestepped { kind, pos }),
            EnemyStaggered: kinds.map(|kind| Event::EnemyStaggered { kind, pos }),
            EnemyWithdrew: kinds.map(|kind| Event::EnemyWithdrew { kind, pos }),
            EnemyRestored: kinds.map(|kind| Event::EnemyRestored { kind, pos }),
            Unharmed: kinds.map(|kind| Event::Unharmed { kind, pos }),
            EnemyFeat: featured().map(|(kind, feat)| Event::EnemyFeat { kind, feat, pos }),
            EnemyFeatDone: featured().map(|(kind, feat)| Event::EnemyFeatDone { kind, feat, pos }),
            EnemyBurst: kinds.map(|kind| Event::EnemyBurst { kind, pos }),
            Poisoned: shares.map(|share| Event::Poisoned {
                kind: EnemyKind::Ghoul,
                pos,
                share,
            }),
            PoisonBit: kinds.map(|kind| Event::PoisonBit { kind, pos }),
            SmokeBurst: [Event::SmokeBurst { pos }],
            FrostBurst: [Event::FrostBurst { pos }],
            GraveRefused: [Event::GraveRefused],
            EnemyDied: kinds.into_iter().flat_map(|kind| {
                [false, true].map(|elite| Event::EnemyDied {
                    kind,
                    elite,
                    pos,
                    loot_seed,
                })
            }),
            PlayerHit: damages.map(|damage| Event::PlayerHit { damage }),
            PlayerDied: [Event::PlayerDied],
            Finisher: [Event::Finisher],
            HeavySwing: [0.0, 1.0].map(|charge| Event::HeavySwing { charge }),
            DodgeStarted: [Event::DodgeStarted],
            Evaded: [Event::Evaded],
            Blocked: damages.map(|damage| Event::Blocked { damage }),
            Parried: [Event::Parried],
            GuardBroken: [Event::GuardBroken],
            OutOfStamina: [Event::OutOfStamina],
            ShotFired: shots.iter().map(|&kind| Event::ShotFired { kind }),
            Gunshot: [Event::Gunshot { pos, dir: Vec2::X }],
            ShotHit: shots.iter().map(|&kind| Event::ShotHit { kind, pos }),
            ShotSpent: shots.iter().map(|&kind| Event::ShotSpent { kind, pos }),
            OutOfMana: [Event::OutOfMana],
            SkillStarted: Skill::ALL.map(|skill| Event::SkillStarted { skill }),
            SkillLanded: Skill::ALL.map(|skill| Event::SkillLanded { skill, pos }),
            SkillRefused: Skill::ALL.into_iter().flat_map(|skill| {
                refusals
                    .iter()
                    .map(move |&why| Event::SkillRefused { skill, why })
            }),
            PropStruck: props.iter().map(|&kind| Event::PropStruck { kind, pos }),
            PropBroken: props.iter().map(|&kind| Event::PropBroken {
                kind,
                pos,
                loot_seed
            }),
            Proc: Enchant::ALL.map(|enchant| Event::Proc { enchant }),
            AllyRose: kinds.map(|kind| Event::AllyRose { kind, pos }),
            AllyBlow: kinds.map(|kind| Event::AllyBlow {
                kind,
                pos,
                landed: true
            }),
            AllyStruck: kinds.map(|kind| Event::AllyStruck { kind, pos }),
            AllyFell: kinds.map(|kind| Event::AllyFell { kind, pos }),
            SkillEnded: Skill::ALL.map(|skill| Event::SkillEnded { skill }),
            Slammed: kinds.map(|kind| Event::Slammed { kind, pos }),
            ForceLoosed: damages.map(|damage| Event::ForceLoosed { damage }),
            Marked: kinds.map(|kind| Event::Marked { kind, pos }),
            AllyBurst: kinds.map(|kind| Event::AllyBurst { kind, pos }),
            Perk: [None, Some(pos)].map(|pos| Event::Perk {
                sigil: crate::sigils::Sigil::ThickHide,
                pos
            }),
            Blast: [Event::Blast { pos, radius: 1.5 }],
            Bled: kinds.map(|kind| Event::Bled { kind, pos }),
            Countered: kinds.map(|kind| Event::Countered { kind, pos }),
            PoisonSpent: kinds.iter().flat_map(|&kind| {
                shares.map(move |share| Event::PoisonSpent { kind, pos, share })
            }),
            EnemyGuarded: kinds.map(|kind| Event::EnemyGuarded { kind, pos }),
            EnemyGuardBroken: kinds.map(|kind| Event::EnemyGuardBroken { kind, pos }),
            LobLanded: kinds.map(|kind| Event::LobLanded {
                kind,
                pos,
                radius: 0.75
            }),
            Burned: damages.map(|damage| Event::Burned { damage }),
            Hooked: kinds.map(|kind| Event::Hooked { kind, pos }),
            HookFell: kinds.map(|kind| Event::HookFell { kind, pos }),
            HookFreed: kinds.map(|kind| Event::HookFreed { kind, pos }),
            EnemyBlinked: kinds.map(|kind| Event::EnemyBlinked {
                kind,
                from: pos,
                to: pos + Vec2::new(3.0, 4.0),
            }),
            PlateSprung: [Event::PlateSprung { pos }],
            DartLoosed: [Event::DartLoosed { pos, dir: Vec2::X }],
            PlateReset: [Event::PlateReset { pos }],
            SpikesUp: [Event::SpikesUp { pos }],
            JetLit: [Event::JetLit { pos, dir: Vec2::X }],
            GasVented: [Event::GasVented { pos }],
            GasLit: [Event::GasLit { pos, radius: 1.5 }],
            Choked: damages.map(|damage| Event::Choked { damage }),
        })
    }

    /// That the live game can play `cue`: at a pitch it may have, a level
    /// and a moment that are numbers, and a sound the bank holds. `whence`
    /// says what made it.
    fn assert_playable(cue: Cue, whence: &str) {
        let Cue { id, rate, .. } = cue;
        assert!(rate > 0.0 && rate <= MAX_REPITCH, "{whence}: {cue:?}");
        assert!(
            !is_voice(id) || VOICE_RATES.contains(&rate),
            "{whence}: {cue:?}"
        );
        assert!(cue.gain.is_finite() && cue.gain > 0.0, "{whence}: {cue:?}");
        assert!(
            cue.delay.is_finite() && cue.delay >= 0.0,
            "{whence}: {cue:?}"
        );
        assert_eq!(SoundId::ALL.get(id.index()), Some(&id), "{whence}: {id:?}");
        assert!(id.variants() > 0, "{whence}: {id:?}");
    }

    /// The live game builds its cues only with a sound device open, so this
    /// is where a cue that cannot be played has to be found.
    #[test]
    fn every_event_in_every_hand_makes_cues_that_can_be_played() {
        let pos = Vec2::new(1.0, 2.0);
        let events = every_event();
        // What may stand before an event in its tick and change how it is
        // heard: a swing, a skill taking effect, and bodies and props
        // struck, more of them than are heard at once.
        let struck = EnemyKind::ALL.map(|kind| Event::Struck { kind, pos });
        let knocked = PropKind::ALL.map(|kind| Event::PropStruck { kind, pos });
        let mut before: Vec<Vec<Event>> = vec![
            vec![],
            vec![Event::SwingStarted],
            struck.to_vec(),
            knocked.to_vec(),
            [&struck[..], &knocked[..]].concat(),
        ];
        for skill in Skill::ALL {
            let landed = Event::SkillLanded { skill, pos };
            before.push(vec![landed]);
            before.push([&[landed], &struck[..], &knocked[..]].concat());
        }
        for hand in every_hand() {
            for event in &events {
                for before in &before {
                    // Several of it in one tick: the later ones are heard
                    // softer and after the first, or not at all.
                    for times in [1, 5] {
                        let mut tick = before.clone();
                        tick.extend(std::iter::repeat_n(*event, times));
                        for cue in cues_for(&tick, hand) {
                            assert_playable(cue, &format!("{hand:?} {event:?}"));
                        }
                    }
                }
            }
            // And the whole lot in one tick.
            for cue in cues_for(&events, hand) {
                assert_playable(cue, &format!("{hand:?}, everything at once"));
            }
        }
    }

    /// The sounds made outside the fight, and by every builder of a cue on
    /// its own. The builders are looked up in this file, so a new one has
    /// to be put here too.
    #[test]
    fn every_other_cue_can_be_played() {
        use crate::{items::ItemId, potions::Drink, town::Role, traits::Loosed};
        let pos = Vec2::new(1.0, 2.0);
        let roles = every!(Role: Merchant, Trainer, Jeweller, Smuggler);
        let loosed = every!(Loosed: Frenzy, TooLittle, Nothing);
        let drinks = every!(Drink {
            Drank: [Drink::Drank("Health Potion".into())],
            Refused: [Drink::Refused("You are not hurt")],
            Nothing: [Drink::Nothing],
        });
        let used = every!(Used {
            Nothing: [Used::Nothing],
            Took: [Used::Took(ItemId(1))],
            PackFull: [Used::PackFull],
            // One that is there, and one that is not.
            OpenedChest: [0, 9].map(Used::OpenedChest),
            Altar: [Used::Altar(0)],
            Sprung: [Used::Sprung],
            Stairs: [Used::Stairs],
            SecretDoor: [Used::SecretDoor(2, 2)],
            Sealed: [Used::Sealed],
            Portal: [Used::Portal],
            Dealt: roles.iter().map(|&role| Used::Dealt(role)),
            TurnedAway: roles.iter().map(|&role| Used::TurnedAway(role)),
            PulledLever: [Used::PulledLever(2, 2)],
            Unbarred: [Used::Unbarred(2, 2)],
            Held: [Used::Held(2, 2)],
            Snuffed: [Used::Snuffed(0)],
        });
        let refusals = every!(Refusal: Cooldown, Stamina, Mana, Weapon, Target);
        let chests = [Chest::new((3, 4), 0)];
        let hands = every_hand();
        let skilled = |cue: fn(Skill, Hand) -> Option<Cue>| {
            let of = |&hand: &Hand| Skill::ALL.map(|skill| cue(skill, hand));
            hands.iter().flat_map(of).flatten().collect()
        };
        let one = |cue: Cue| vec![cue];
        let maybe = |cue: Option<Cue>| cue.into_iter().collect::<Vec<_>>();
        let made: Vec<(&str, Vec<Cue>)> = vec![
            (
                "prop_cue",
                PropKind::ALL
                    .into_iter()
                    .flat_map(|kind| [false, true].map(|broken| prop_cue(kind, pos, broken)))
                    .collect(),
            ),
            (
                "swing_cue",
                hands
                    .iter()
                    .flat_map(|&hand| [false, true].map(|big| swing_cue(hand, big)))
                    .collect(),
            ),
            (
                "wound_up_cue",
                [SoundId::Whirl, SoundId::PalmStrike, SoundId::MasterStroke]
                    .into_iter()
                    .flat_map(|id| hands.iter().map(move |&hand| wound_up_cue(id, hand)))
                    .collect(),
            ),
            ("skill_started_cue", skilled(skill_started_cue)),
            ("skill_landed_cue", skilled(skill_landed_cue)),
            (
                "skill_ended_cue",
                Skill::ALL.into_iter().filter_map(skill_ended_cue).collect(),
            ),
            (
                "skill_blow_cue",
                [None, Some(EnemyKind::Ghoul), Some(EnemyKind::Skeleton)]
                    .into_iter()
                    .flat_map(|body| Skill::ALL.map(|s| skill_blow_cue(Some(s), body, Some(pos))))
                    .flatten()
                    .collect(),
            ),
            (
                "skill_refused_cue",
                refusals.into_iter().filter_map(skill_refused_cue).collect(),
            ),
            (
                "use_cue",
                used.into_iter()
                    .filter_map(|used| use_cue(used, &chests))
                    .collect(),
            ),
            (
                "handle_cue",
                things()
                    .iter()
                    .flat_map(|(item, _)| Handling::ALL.map(|how| handle_cue(item, how)))
                    .collect(),
            ),
            ("refused_cue", one(refused_cue())),
            (
                "drop_cue",
                Rarity::ALL
                    .into_iter()
                    .filter_map(|rarity| drop_cue(rarity, false, pos, pos))
                    .chain(drop_cue(Rarity::Legendary, true, pos, pos))
                    .collect(),
            ),
            (
                "gate_cue",
                [0.0, 3.0, 60.0]
                    .map(|far| gate_cue(pos + Vec2::X * far, pos))
                    .to_vec(),
            ),
            ("drink_cue", drinks.iter().filter_map(drink_cue).collect()),
            (
                "used_cue",
                [
                    Consumable::BlackCandle,
                    Consumable::FloorChart,
                    Consumable::BarbedOil,
                    Consumable::FightersTonic,
                ]
                .into_iter()
                .flat_map(|what| drinks.iter().filter_map(move |d| used_cue(Some(what), d)))
                .collect(),
            ),
            (
                "rest_cue",
                crate::rest::Kind::ALL
                    .into_iter()
                    .filter_map(rest_cue)
                    .collect(),
            ),
            (
                "rested_cue",
                crate::rest::Kind::ALL
                    .into_iter()
                    .filter_map(rested_cue)
                    .collect(),
            ),
            (
                "rest_worn_off_cue",
                crate::rest::Kind::ALL
                    .into_iter()
                    .filter_map(rest_worn_off_cue)
                    .collect(),
            ),
            ("level_up_cue", maybe(level_up_cue())),
            (
                "loose_cue",
                loosed.into_iter().filter_map(loose_cue).collect(),
            ),
            ("surge_cue", maybe(surge_cue())),
            ("flintlock_ready_cue", one(flintlock_ready_cue())),
            ("flintlock_dry_cue", one(flintlock_dry_cue())),
            (
                "enchant_cue",
                Enchant::ALL.into_iter().filter_map(enchant_cue).collect(),
            ),
            ("portal_open_cue", maybe(portal_open_cue(pos))),
            ("portal_cue", maybe(portal_cue())),
            (
                "coins_cue",
                [0, 1, 7, FEW_COINS - 1, FEW_COINS, HEAP_OF_COINS, u64::MAX]
                    .into_iter()
                    .filter_map(coins_cue)
                    .collect(),
            ),
            (
                "find_cue",
                FINDS
                    .into_iter()
                    .flat_map(|(least, _)| [least - 1, least])
                    .chain([GREATEST_FIND, u64::MAX])
                    .filter_map(find_cue)
                    .collect(),
            ),
            ("train_cue", maybe(train_cue())),
            (
                "greet_cue",
                roles
                    .iter()
                    .filter_map(|&role| greet_cue(role, pos))
                    .collect(),
            ),
            ("turned_away_cue", maybe(turned_away_cue(pos))),
            (
                "step_cue",
                every_ground().iter().map(|&g| step_cue(g, 9.0)).collect(),
            ),
            ("worn_cue", maybe(worn_cue(Some(Make::Leather), true))),
            ("worn_dodge_cue", maybe(worn_dodge_cue(Some(Make::Mail)))),
            ("heart_cue", maybe(heart_cue(0.01).map(|(cue, _)| cue))),
        ];
        let strokes = [
            Stroke::Light { step: 1 },
            Stroke::Light { step: 3 },
            Stroke::Finisher,
            Stroke::Heavy { charge: 1.0 },
        ];
        let made: Vec<(&str, Vec<Cue>)> = made
            .into_iter()
            .chain([
                (
                    "bite_cue",
                    every_hand()
                        .into_iter()
                        .flat_map(|hand| strokes.map(|stroke| bite_cue(hand, stroke)))
                        .flatten()
                        .collect(),
                ),
                (
                    "kill_cue",
                    EnemyKind::ALL
                        .iter()
                        .flat_map(|&kind| [false, true].map(|elite| kill_cue(kind, elite, pos)))
                        .collect(),
                ),
            ])
            .collect();
        for (name, cues) in &made {
            assert!(!cues.is_empty(), "{name} was not heard");
            for &cue in cues {
                assert_playable(cue, name);
            }
        }
        let source = include_str!("mod.rs");
        let (code, _) = source.split_once("mod tests {").expect("these tests");
        let builders: Vec<&str> = code
            .lines()
            .filter_map(|line| line.trim_start_matches("pub ").strip_prefix("fn "))
            .filter_map(|line| line.split('(').next())
            .filter(|name| name.ends_with("_cue"))
            .collect();
        assert_eq!(builders.len(), made.len(), "{builders:?}");
        for name in builders {
            assert!(made.iter().any(|m| m.0 == name), "{name} is not heard here");
        }
        // Every sound there is, as it is played with nothing said about it.
        for id in SoundId::ALL {
            assert_playable(Cue::new(id), "a plain cue");
        }
    }

    #[test]
    fn the_score_is_steered_at_the_gain_it_is_set_to() {
        let quiet = score::Scene {
            place: score::Place::Dungeon,
            depth: 1,
            pos: Vec2::ZERO,
            enemies: &[],
            health: 1.0,
        };
        let mut state = score::Score::default();
        state.tick(&quiet, 10.0);
        let at = |music| score_play(bank(), &state, music).map(|(_, _, play)| play.gain);
        for (half, full) in at(0.5).zip(at(1.0)) {
            assert!(full > 0.0 && half == 0.5 * full, "{half} {full}");
        }
        // Turned all the way down it is silent, and still keeps time.
        let mut mixer = Mixer::new(dsp::RATE);
        let mut buf = vec![0.0f32; 6 * dsp::RATE as usize];
        for (music, heard) in [(1.0, true), (0.0, false), (1.0, true)] {
            for (slot, clip, play) in score_play(bank(), &state, music) {
                mixer.bed(slot, clip.cloned(), play);
            }
            mixer.render(&mut buf);
            assert_eq!(mixer.beds(), 8, "at {music}");
            let last = dsp::peak(&buf[4 * dsp::RATE as usize..]);
            assert!(if heard { last > 1e-3 } else { last < 1e-6 }, "{last}");
        }
        // Without a device nothing is asked for, and nothing goes wrong.
        let mut sfx = Sfx::default();
        sfx.score(&quiet, 1.0);
        sfx.set_music(0.5);
        assert!(sfx.score.said().is_empty());
    }

    #[test]
    fn the_score_goes_through_a_fight_and_a_boss_and_back() {
        let music = score_scene(bank());
        assert_eq!(music.len(), 2 * dsp::samples(SCORE_SECONDS));
        assert!(music.iter().all(|x| x.is_finite()));
        assert!(dsp::peak(&music[..96]) < 1e-3, "it starts from silence");
    }

    /// The dungeon's own noise and the Town's, at any depth, with every
    /// kind of creature to be heard idling.
    #[test]
    fn everything_the_ambience_asks_for_can_be_played() {
        let near = Vec2::new(1.0, 2.0);
        let places = ambience::Places {
            torches: (0..6).map(|i| Vec2::new(i as f32, 1.0)).collect(),
            drips: vec![near, Vec2::new(-3.0, 1.0)],
            key: 1,
        };
        let portals = [near, Vec2::ZERO, Vec2::new(4.0, 0.0)];
        let mut dice = Rng::for_floor(1, 0, 2);
        for (i, kind) in EnemyKind::ALL.into_iter().enumerate() {
            for (elite, town) in [(false, false), (true, false), (false, true)] {
                let depth = 1 + 6 * i as u32;
                let enemies = [crate::combat::Enemy::new(kind, elite, depth, near)];
                let around = ambience::Around {
                    listener: Listener {
                        pos: Vec2::ZERO,
                        yaw: 0.0,
                    },
                    depth,
                    places: &places,
                    enemies: &enemies,
                    town,
                    portals: &portals,
                    fires: &[],
                };
                let whence = format!("{kind:?} at {depth}, town {town}");
                let mut state = ambience::Ambience::default();
                let mut heard = Vec::new();
                // Ticks long enough that something falls due on each.
                for _ in 0..40 {
                    let orders = state.tick(&around, 10.0, &mut dice, |_| false);
                    for bed in orders.beds {
                        assert!(bed.slot < engine::audio::BEDS, "{whence}: {bed:?}");
                        assert!(bed.gain.is_finite() && bed.gain >= 0.0, "{whence}: {bed:?}");
                        assert!(
                            bed.rate > 0.0 && bed.rate <= MAX_REPITCH,
                            "{whence}: {bed:?}"
                        );
                        if let Some((id, v)) = bed.what {
                            assert_eq!(LoopId::ALL.get(id.index()), Some(&id));
                            assert!(v < id.variants(), "{whence}: {bed:?}");
                        }
                    }
                    for spot in orders.spots {
                        assert_playable(spot.cue, &whence);
                        assert!(spot.heard.gain.is_finite(), "{whence}: {spot:?}");
                        heard.push(spot.cue.id);
                    }
                }
                assert_eq!(heard.contains(&kind.def().voice.idle.id), !town, "{whence}");
            }
        }
    }

    #[test]
    fn skills_make_their_own_sounds() {
        let p = Vec2::new(1.0, 2.0);
        let started = |skill, hand| ids(&cues_for(&[Event::SkillStarted { skill }], hand));
        let landed = |skill, hand| {
            ids(&cues_for(
                &[Event::SkillLanded {
                    skill,
                    pos: Vec2::ZERO,
                }],
                hand,
            ))
        };
        use SoundId::*;
        // As each starts, in place of a swing.
        assert_eq!(started(Skill::Whirl, Hand::Light), [Whirl]);
        assert_eq!(started(Skill::Whirl, Hand::Heavy), [Whirl]);
        assert_eq!(started(Skill::WarCry, Hand::Light), [Breath]);
        assert_eq!(started(Skill::WarCry, Hand::Wand), [Breath]);
        assert_eq!(started(Skill::Volley, Hand::Bow), [BowDraw]);
        assert_eq!(started(Skill::PiercingShot, Hand::Bow), [PiercingDraw]);
        assert_eq!(started(Skill::Nova, Hand::Staff), [NovaGather]);
        assert!(started(Skill::Blink, Hand::Staff).is_empty());
        // As each takes effect.
        assert!(landed(Skill::Whirl, Hand::Light).is_empty());
        assert_eq!(landed(Skill::WarCry, Hand::Bow), [WarCry]);
        assert_eq!(landed(Skill::Volley, Hand::Bow), [VolleyRelease]);
        assert_eq!(landed(Skill::PiercingShot, Hand::Bow), [PiercingRelease]);
        assert_eq!(landed(Skill::Nova, Hand::Staff), [NovaBurst]);
        assert_eq!(landed(Skill::Blink, Hand::Light), [Blink]);
        // The later classes': each its own, and nothing where the skill is
        // told of by what it does.
        for (skill, hand, starts, lands) in [
            (Skill::PalmStrike, Hand::Light, Some(PalmStrike), None),
            (
                Skill::IronBody,
                Hand::Fists,
                Some(IronBreath),
                Some(IronBody),
            ),
            (Skill::MasterStroke, Hand::Heavy, Some(MasterStroke), None),
            // Drawn and gathered as any shot is.
            (Skill::MasterStroke, Hand::Bow, Some(BowDraw), None),
            (Skill::MasterStroke, Hand::Staff, Some(Cast), None),
            (Skill::MasterStroke, Hand::Wand, Some(Cast), None),
            (Skill::SecondNature, Hand::Bow, None, Some(SecondNature)),
            (Skill::DeathMark, Hand::Staff, Some(DeathMark), None),
            (
                Skill::Unbind,
                Hand::Staff,
                Some(UnbindGather),
                Some(Unbound),
            ),
            (
                Skill::Lunge,
                Hand::Light,
                Some(LungeRush),
                Some(LungeThrust),
            ),
            (
                Skill::EnGarde,
                Hand::Light,
                Some(EnGarde),
                Some(GuardLowered),
            ),
            // No steel in bare hands.
            (
                Skill::EnGarde,
                Hand::Fists,
                Some(GuardLowered),
                Some(GuardLowered),
            ),
            (Skill::Shadowstep, Hand::Knife, None, Some(Shadowstep)),
            (Skill::CoupDeGrace, Hand::Knife, Some(SwingLight), None),
        ] {
            let one = |id: Option<SoundId>| id.into_iter().collect::<Vec<_>>();
            assert_eq!(started(skill, hand), one(starts), "{skill:?} {hand:?}");
            assert_eq!(landed(skill, hand), one(lands), "{skill:?} {hand:?}");
        }
        // A wand's nova is smaller than a staff's.
        let nova = |hand| {
            cues_for(
                &[Event::SkillLanded {
                    skill: Skill::Nova,
                    pos: p,
                }],
                hand,
            )[0]
        };
        assert!(nova(Hand::Wand).gain < nova(Hand::Staff).gain);
        // All of them the player's own.
        for skill in Skill::ALL {
            for hand in [
                Hand::Fists,
                Hand::Light,
                Hand::Heavy,
                Hand::Bow,
                Hand::Staff,
                Hand::Wand,
            ] {
                let both = [
                    Event::SkillStarted { skill },
                    Event::SkillLanded { skill, pos: p },
                ];
                assert!(cues_for(&both, hand).iter().all(|c| c.at.is_none()));
            }
        }

        // A refusal for a skill not ready, or the wrong thing in hand, is a
        // soft deny; for want of stamina or mana, only the bar's own sound.
        let refused = |why| {
            cues_for(
                &[Event::SkillRefused {
                    skill: Skill::Whirl,
                    why,
                }],
                Hand::Light,
            )
        };
        for why in [Refusal::Cooldown, Refusal::Weapon] {
            let deny = refused(why);
            assert_eq!(ids(&deny), [Deny], "{why:?}");
            assert!(deny[0].gain < base_gain(Deny), "{why:?}");
        }
        assert!(refused(Refusal::Stamina).is_empty());
        assert!(refused(Refusal::Mana).is_empty());
        let winded = cues_for(
            &[
                Event::OutOfStamina,
                Event::SkillRefused {
                    skill: Skill::Whirl,
                    why: Refusal::Stamina,
                },
            ],
            Hand::Light,
        );
        assert_eq!(ids(&winded), [Deny]);
        let dry = cues_for(
            &[
                Event::OutOfMana,
                Event::SkillRefused {
                    skill: Skill::Nova,
                    why: Refusal::Mana,
                },
            ],
            Hand::Staff,
        );
        assert_eq!(ids(&dry), [Fizzle]);

        // A volley's three arrows are one thick release, not three; a
        // piercing shot's one arrow is its own release.
        let arrow = Event::ShotFired {
            kind: ShotKind::Arrow,
        };
        let volley = cues_for(
            &[
                Event::SkillLanded {
                    skill: Skill::Volley,
                    pos: p,
                },
                arrow,
                arrow,
                arrow,
            ],
            Hand::Bow,
        );
        assert_eq!(ids(&volley), [VolleyRelease]);
        let piercing = cues_for(
            &[
                Event::SkillLanded {
                    skill: Skill::PiercingShot,
                    pos: p,
                },
                arrow,
            ],
            Hand::Bow,
        );
        assert_eq!(ids(&piercing), [PiercingRelease]);
        // A plain arrow in another tick is still a plain release.
        assert_eq!(ids(&cues_for(&[arrow], Hand::Bow)), [BowRelease]);

        // A whirl through five: three blows heard, spread wider than a plain
        // burst's, the later softer; no miss when it struck nothing.
        let pack: Vec<Event> = (0..5)
            .map(|_| Event::Struck {
                kind: EnemyKind::Ghoul,
                pos: p,
            })
            .collect();
        let mut whirl = vec![Event::SkillLanded {
            skill: Skill::Whirl,
            pos: p,
        }];
        whirl.extend(pack.iter().copied());
        whirl.push(Event::SwingHit {
            damage: 9.0,
            stroke: Stroke::Light { step: 1 },
        });
        let heard = cues_for(&whirl, Hand::Light);
        assert_eq!(heard.len(), MAX_BLOWS + 1, "{heard:?}");
        assert_eq!(heard[MAX_BLOWS].id, SoundId::BiteBlade, "one blade");
        assert!(heard[1].delay >= WHIRL_SPREAD - 1e-6 && heard[2].delay > heard[1].delay);
        assert!(heard[1].gain < heard[0].gain);
        let missed = [
            Event::SkillLanded {
                skill: Skill::Whirl,
                pos: p,
            },
            Event::SwingMissed,
        ];
        assert!(cues_for(&missed, Hand::Light).is_empty());

        // A nova among five: its burst, then three blows under it, softer
        // than a plain blow, as under a bolt's.
        let mut nova = vec![Event::SkillLanded {
            skill: Skill::Nova,
            pos: p,
        }];
        nova.extend(pack.iter().copied());
        let heard = cues_for(&nova, Hand::Staff);
        assert_eq!(heard.len(), 1 + MAX_BLOWS, "{heard:?}");
        assert_eq!(heard[0].id, NovaBurst);
        let plain = cues_for(&pack[..1], Hand::Staff)[0];
        assert!(heard[1].gain < plain.gain);

        // A war cry staggering five: three of them heard reeling, one after
        // another, after the bellow has begun; the later ones softer.
        let mut cry = vec![Event::SkillLanded {
            skill: Skill::WarCry,
            pos: p,
        }];
        cry.extend((0..5).map(|_| Event::EnemyStaggered {
            kind: EnemyKind::Brute,
            pos: p,
        }));
        let heard = cues_for(&cry, Hand::Light);
        assert_eq!(heard[0].id, WarCry);
        let thumps: Vec<&Cue> = heard.iter().filter(|c| c.id == Thump).collect();
        assert_eq!(thumps.len(), MAX_BLOWS);
        assert_eq!(heard.len(), 1 + 2 * MAX_BLOWS);
        assert!(thumps[0].delay >= AFTER_CRY);
        assert!(thumps[1].delay > thumps[0].delay && thumps[2].delay > thumps[1].delay);
        assert!(thumps[1].gain < thumps[0].gain);

        // Several felled in one tick fall one after another, the later
        // ones softer, and no more than a few of them are heard.
        let mut felled = whirl.clone();
        felled.extend((0..5).map(|_| Event::EnemyDied {
            kind: EnemyKind::Skeleton,
            elite: false,
            pos: p,
            loot_seed: 0,
        }));
        let heard = cues_for(&felled, Hand::Light);
        let deaths: Vec<&Cue> = heard.iter().filter(|c| c.id == DeathSkeleton).collect();
        assert_eq!(deaths.len(), MAX_BLOWS);
        assert!(deaths[0].delay >= DEATH_AFTER);
        assert!(deaths[1].delay > deaths[0].delay && deaths[2].delay > deaths[1].delay);
        assert!(deaths[1].gain < deaths[0].gain);
    }

    #[test]
    fn what_the_later_skills_do_is_heard_where_it_happens() {
        use SoundId::*;
        let p = Vec2::new(1.0, 2.0);
        let kind = EnemyKind::Ghoul;
        let heard = |events: &[Event], hand| cues_for(events, hand);
        let only = |event| {
            let cues = cues_for(&[event], Hand::Light);
            assert_eq!(cues.len(), 1, "{event:?}: {cues:?}");
            cues[0]
        };
        let landed = |skill| Event::SkillLanded {
            skill,
            pos: Vec2::ZERO,
        };
        let struck = Event::Struck { kind, pos: p };
        let hit = |stroke| Event::SwingHit {
            damage: 9.0,
            stroke,
        };

        // Out in the room, from where it happens.
        for (event, id) in [
            (Event::Slammed { kind, pos: p }, PalmSlam),
            (Event::Marked { kind, pos: p }, MarkSettles),
            (Event::AllyBurst { kind, pos: p }, RaisedBurst),
            (
                Event::PoisonSpent {
                    kind,
                    pos: p,
                    share: 0.5,
                },
                PoisonSpent,
            ),
        ] {
            let cue = only(event);
            assert_eq!((cue.id, cue.at), (id, Some(p)));
        }
        // The player's own, and nobody else's: an answer, force let go, and
        // each of the skills that last running out. No other says anything
        // as it ends.
        for (event, id) in [
            (Event::Countered { kind, pos: p }, Counter),
            (Event::ForceLoosed { damage: 9.0 }, ForceLoosed),
            (
                Event::SkillEnded {
                    skill: Skill::IronBody,
                },
                IronSpent,
            ),
            (
                Event::SkillEnded {
                    skill: Skill::SecondNature,
                },
                NatureFades,
            ),
            (
                Event::SkillEnded {
                    skill: Skill::Shadowstep,
                },
                ShadowLapses,
            ),
        ] {
            let cue = only(event);
            assert_eq!((cue.id, cue.at), (id, None));
        }
        let ending = Skill::ALL
            .into_iter()
            .filter(|&skill| skill_ended_cue(skill).is_some());
        assert_eq!(ending.count(), 3);

        // The Monk's breath is as loud with bare hands as with a staff.
        for hand in [Hand::Fists, Hand::Light, Hand::Heavy] {
            let breath = skill_started_cue(Skill::PalmStrike, hand).unwrap();
            assert_eq!(breath.gain, base_gain(PalmStrike), "{hand:?}");
        }

        // More force and more poison are heard as more, and nothing is
        // louder than all there can be.
        let force = |damage| only(Event::ForceLoosed { damage });
        assert!(force(3.0).gain < force(20.0).gain && force(3.0).rate > force(20.0).rate);
        assert_eq!(force(1e6), force(FULL_FORCE));
        assert_eq!(force(1e6).gain, base_gain(ForceLoosed));
        let poison = |share| {
            only(Event::PoisonSpent {
                kind,
                pos: p,
                share,
            })
        };
        assert!(poison(0.1).gain < poison(0.6).gain && poison(0.6).gain < poison(1.0).gain);
        assert_eq!(poison(1.0).gain, base_gain(PoisonSpent));

        // A Palm Strike cracks over the blow it is, from what it struck; a
        // prop too, and thin air not at all.
        let heavy = Stroke::Heavy { charge: 0.0 };
        let palm = heard(
            &[landed(Skill::PalmStrike), struck, hit(heavy)],
            Hand::Light,
        );
        assert_eq!(ids(&palm), [HitFlesh, Thump, PalmCrack]);
        assert!(palm.iter().all(|c| c.at == Some(p)), "{palm:?}");
        let urn = Event::PropStruck {
            kind: PropKind::Urn,
            pos: p,
        };
        let prop = heard(&[landed(Skill::PalmStrike), urn, hit(heavy)], Hand::Light);
        assert!(ids(&prop).contains(&PalmCrack), "{prop:?}");
        let missed = heard(
            &[landed(Skill::PalmStrike), Event::SwingMissed],
            Hand::Light,
        );
        assert_eq!(ids(&missed), [Miss]);
        // Any other blow has no crack in it.
        assert_eq!(
            ids(&heard(&[struck, hit(heavy)], Hand::Light)),
            [HitFlesh, BiteBlade, Thump]
        );

        // A Coup de Grace goes in, and the poison after it; bone gives it
        // less to turn in than flesh, and a prop nothing at all.
        let spent = Event::PoisonSpent {
            kind,
            pos: p,
            share: 1.0,
        };
        let coup = landed(Skill::CoupDeGrace);
        let finisher = hit(Stroke::Finisher);
        let stabbed = heard(&[coup, spent, struck, finisher], Hand::Knife);
        assert_eq!(ids(&stabbed), [PoisonSpent, HitFlesh, Thump, CoupStab]);
        assert_eq!(stabbed[3].at, Some(p));
        assert!(stabbed[0].delay > stabbed[3].delay, "{stabbed:?}");
        let bone = Event::Struck {
            kind: EnemyKind::Skeleton,
            pos: p,
        };
        let dry = heard(&[coup, bone, finisher], Hand::Knife);
        assert_eq!(dry[2].id, CoupStab);
        assert!(dry[2].gain < stabbed[3].gain, "{dry:?}");
        assert!(!ids(&heard(&[coup, urn, finisher], Hand::Knife)).contains(&CoupStab));

        // A Master Stroke's shot is let go in a release of its own, in its
        // own tick and no other.
        for (hand, shot, own, plain) in [
            (Hand::Bow, ShotKind::Arrow, MasterArrow, BowRelease),
            (Hand::Staff, ShotKind::Bolt, MasterBolt, BoltRelease),
            (Hand::Wand, ShotKind::Bolt, MasterBolt, BoltRelease),
        ] {
            let fired = Event::ShotFired { kind: shot };
            let stroke = heard(&[landed(Skill::MasterStroke), fired], hand);
            assert_eq!(ids(&stroke), [own], "{hand:?}");
            assert_eq!(ids(&heard(&[fired], hand)), [plain], "{hand:?}");
        }

        // En Garde's answer: the parry's ring, the thrust on its heels, and
        // then the blow it lands.
        let answered = heard(
            &[Event::Parried, Event::Countered { kind, pos: p }, struck],
            Hand::Light,
        );
        assert_eq!(ids(&answered), [Parry, Counter, HitFlesh]);
        assert!(answered[0].delay < answered[1].delay);
        assert!(answered[1].delay < answered[2].delay);

        // Three of the raised bursting go off one after another, every one
        // from its own place, and what they catch is heard under them.
        let mut unbind = vec![landed(Skill::Unbind)];
        for k in 0..3 {
            let pos = Vec2::new(k as f32, 2.0);
            unbind.push(Event::AllyBurst {
                kind: EnemyKind::Skeleton,
                pos,
            });
            unbind.push(struck);
        }
        let burst = heard(&unbind, Hand::Staff);
        assert_eq!(burst[0].id, Unbound);
        let raised: Vec<&Cue> = burst.iter().filter(|c| c.id == RaisedBurst).collect();
        assert_eq!(raised.len(), 3);
        for (k, cue) in raised.iter().enumerate() {
            assert_eq!(cue.at, Some(Vec2::new(k as f32, 2.0)));
        }
        assert!(raised[0].delay < raised[1].delay && raised[1].delay < raised[2].delay);
        assert!(raised[1].gain < raised[0].gain);
        let caught = burst.iter().find(|c| c.id == HitFlesh).unwrap();
        let plain = heard(&[struck], Hand::Staff)[0];
        assert!(caught.gain < plain.gain, "{caught:?} {plain:?}");
    }

    #[test]
    fn the_later_skills_sit_where_they_should_in_the_fight() {
        use SoundId::*;
        let heard = |id| heard_db(Cue::new(id));
        let all = [
            PalmStrike,
            PalmCrack,
            PalmSlam,
            IronBreath,
            IronBody,
            IronSpent,
            ForceLoosed,
            MasterStroke,
            MasterArrow,
            MasterBolt,
            SecondNature,
            NatureFades,
            DeathMark,
            MarkSettles,
            UnbindGather,
            Unbound,
            RaisedBurst,
            LungeRush,
            LungeThrust,
            EnGarde,
            GuardLowered,
            Counter,
            Shadowstep,
            ShadowLapses,
            CoupStab,
            PoisonSpent,
        ];
        let bell = heard(LevelUp);
        for id in all {
            // Under the bell of a new level, and so far under a boss; and
            // breath, steel and bone every one, never a cry.
            assert!(heard(id) < bell, "{id:?}: {} against {bell}", heard(id));
            assert!(!is_voice(id), "{id:?}");
        }
        // The raised bursting is the loudest of them out in the room, and
        // well under a bloat.
        let burst = heard(RaisedBurst);
        assert!(burst < heard(BurstBloat) - 3.0, "{burst}");
        assert!(burst > heard(BoltRelease) + 2.0, "{burst}");
        // The shots of a Master Stroke are harder than plain ones.
        assert!(heard(MasterArrow) > heard(BowRelease) + 1.0);
        assert!(heard(MasterBolt) > heard(BoltRelease) + 0.5);
        // A Shadowstep is quieter and darker than a Blink, and what it
        // leaves going by is all but nothing: with a foot's fall, and over
        // the quietest thing there is.
        assert!(heard(Shadowstep) < heard(Blink) - 1.5);
        assert!(heard(ShadowLapses) < heard(Breath) - 2.0);
        assert!(heard(ShadowLapses) > heard(RageShort));
        // What only says that something is over is under every blow.
        for id in [IronSpent, NatureFades, GuardLowered, ShadowLapses] {
            for over in [HitBone, HitFlesh, HitArmour, Block, PlayerHurt] {
                assert!(heard(id) < heard(over) - 2.0, "{id:?} {over:?}");
            }
        }
        // En Garde comes up well under the parry it hopes for.
        assert!(heard(EnGarde) < heard(Parry) - 4.0);
    }

    #[test]
    fn the_later_skills_mix_clean() {
        let scene = later_skill_scene(bank());
        assert!(scene.samples.iter().all(|x| x.is_finite()));
        let m = scene.meter;
        assert!(m.max_reduction_db() < 1.0, "{:?}", scene.summary());
        for moment in &scene.moments {
            assert!(moment.peak_db < -4.0, "{moment:?}");
        }
        let at = |label: &str| {
            let found = scene.moments.iter().find(|m| m.label == label);
            found
                .unwrap_or_else(|| panic!("no moment {label}"))
                .loudness
        };
        // Three bursting among six stand over the gathering of it.
        assert!(at("three burst among six") > at("unbind gathers") + 2.0);
        // Force let go in a light blow makes a big one of it.
        assert!(at("its force let go") > at("its thrust") - 1.5);
    }

    #[test]
    fn a_skill_s_swing_is_loudest_as_it_lands_whatever_the_weapon() {
        let mut kinds: Vec<Option<WeaponKind>> = WeaponKind::ALL
            .into_iter()
            .filter(|k| crate::combat::Weapon::of(*k, 1.0).attack == crate::combat::Attack::Melee)
            .map(Some)
            .collect();
        kinds.push(None);
        assert!(kinds.len() >= 3);
        for held in kinds {
            let weapon = held.map_or(crate::combat::FISTS, |k| crate::combat::Weapon::of(k, 1.0));
            for (skill, id, full) in [
                (Skill::Whirl, SoundId::Whirl, library::WHIRL_PEAK),
                (Skill::PalmStrike, SoundId::PalmStrike, library::PALM_PEAK),
                (
                    Skill::MasterStroke,
                    SoundId::MasterStroke,
                    library::MASTER_PEAK,
                ),
            ] {
                let windup = skill.def().windup.seconds(weapon.windup);
                let cue = skill_started_cue(skill, Hand::of(held)).expect("it is heard coming");
                assert_eq!(cue.id, id);
                let peak = full / cue.rate + cue.delay;
                assert!(
                    (peak - windup).abs() < 0.1,
                    "{skill:?}, {held:?}: loudest at {peak} s, lands at {windup} s"
                );
            }
        }
    }

    #[test]
    fn the_skills_mix_clean_among_a_pack() {
        let scene = skill_scene(bank());
        let s = &scene.samples;
        assert!(s.iter().all(|x| x.is_finite()));
        // Five struck, staggered or burst at once neither clip nor lean on
        // the limiter.
        let peak = scene.peak_db();
        assert!((-10.0..=-3.0).contains(&peak), "peak {peak} dB");
        let m = scene.meter;
        assert!(m.max_reduction_db() < 1.0, "{:?}", scene.summary());
        assert!(m.reducing_share() < 0.005, "{:?}", scene.summary());
        let at = |label: &str| {
            scene
                .moments
                .iter()
                .find(|m| m.label == label)
                .unwrap_or_else(|| panic!("no moment {label}"))
                .clone()
        };
        for label in [
            "whirl through five",
            "war cry staggers five",
            "nova among five",
        ] {
            assert!(at(label).peak_db < -4.0, "{:?}", at(label));
        }
        // A volley is thicker than one arrow, not three times as loud.
        let (one, three) = (at("one arrow loosed"), at("volley loosed"));
        assert!(
            three.loudness > one.loudness && three.loudness < one.loudness + 4.0,
            "{one:?} {three:?}"
        );
        // Piercing Shot's release is harder than a plain one.
        assert!(
            at("piercing shot loosed").loudness > one.loudness,
            "{one:?}"
        );
        // A nova is bigger than a bolt bursting close by.
        let (bolt, nova) = (at("bolt bursts, near"), at("nova among five"));
        assert!(nova.loudness > bolt.loudness, "{bolt:?} {nova:?}");
        // The war cry is heard plainly over its own breath drawn in.
        let (breath, cry) = (at("war cry drawn"), at("war cry staggers five"));
        assert!(cry.loudness > breath.loudness + 6.0, "{breath:?} {cry:?}");
        // Not ready: a quiet word, well under any of it.
        let deny = at("not ready");
        assert!(deny.loudness < one.loudness - 3.0, "{deny:?}");
    }

    #[test]
    fn using_things_makes_the_right_sounds() {
        let chests = [Chest::new((3, 4), 0)];
        assert_eq!(use_cue(Used::Nothing, &chests), None);
        let open = use_cue(Used::OpenedChest(0), &chests).unwrap();
        assert_eq!(open.id, SoundId::ChestOpen);
        assert_eq!(open.at, Some(Vec2::new(3.5, 4.5)));
        let id = |u| use_cue(u, &chests).map(|c| c.id);
        // What is taken is heard as what it is made of, not as a use.
        assert_eq!(id(Used::Took(crate::items::ItemId(1))), None);
        assert_eq!(id(Used::PackFull), Some(SoundId::Deny));
        assert_eq!(id(Used::Sealed), Some(SoundId::Deny));
        assert_eq!(id(Used::Stairs), Some(SoundId::Stairs));
        assert_eq!(id(Used::Altar(0)), Some(SoundId::AltarTouched));
        assert_eq!(id(Used::SecretDoor(2, 2)), Some(SoundId::SecretDoor));
        // A lever and a door unbarred are heard from where they are, a door
        // that will not open by whoever tries it.
        let here = Some(Vec2::new(2.5, 2.5));
        for used in [Used::PulledLever(2, 2), Used::Unbarred(2, 2)] {
            assert_eq!(use_cue(used, &chests).unwrap().at, here, "{used:?}");
        }
        assert_eq!(use_cue(Used::Held(2, 2), &chests).unwrap().at, None);
        assert_eq!(id(Used::Held(2, 2)), Some(SoundId::DoorHeld));
        assert_eq!(id(Used::PulledLever(2, 2)), Some(SoundId::LeverPull));
        assert_eq!(id(Used::Unbarred(2, 2)), Some(SoundId::DoorUnbar));
        use crate::potions::Drink;
        let drank = drink_cue(&Drink::Drank("Health Potion".into())).map(|c| c.id);
        assert_eq!(drank, Some(SoundId::Drink));
        let refused = drink_cue(&Drink::Refused("You are not hurt")).map(|c| c.id);
        assert_eq!(refused, Some(SoundId::Deny));
        assert_eq!(drink_cue(&Drink::Nothing), None);
    }

    #[test]
    fn what_is_used_from_the_belt_and_not_drunk_is_heard_as_itself() {
        use crate::potions::Drink;
        let used = |what| used_cue(Some(what), &Drink::Drank(String::new())).map(|c| c.id);
        assert_eq!(used(Consumable::FightersTonic), Some(SoundId::Drink));
        assert_eq!(used(Consumable::BarbedOil), Some(SoundId::OilWiped));
        assert_eq!(used(Consumable::FloorChart), Some(SoundId::ChartOpened));
        assert_eq!(used(Consumable::BlackCandle), Some(SoundId::CandleLit));
        // Heard by what they do, and refused as anything else is.
        for what in [
            Consumable::Waystone,
            Consumable::SmokeBomb,
            Consumable::FrostFlask,
        ] {
            assert_eq!(used(what), None, "{what:?}");
            let refused = used_cue(Some(what), &Drink::Refused("No")).map(|c| c.id);
            assert_eq!(refused, Some(SoundId::Deny), "{what:?}");
        }
        let pos = Vec2::new(1.0, 2.0);
        let burst = cues_for(&[Event::FrostBurst { pos }], Hand::Light);
        assert_eq!(burst, [Cue::new(SoundId::FrostBurst).at(pos)]);
        // The candle keeps under the toll of the mark it brings.
        let heard = |id| heard_db(Cue::new(id));
        assert!(heard(SoundId::CandleLit) < heard(SoundId::MarkSettles) - 4.0);
    }

    #[test]
    fn the_traps_are_as_loud_as_what_they_do() {
        use SoundId::*;
        let heard = |id| heard_db(Cue::new(id));
        // Gas going up is the biggest of them, and no boss's slam.
        assert!(heard(GasLit) < heard(Slam), "{}", heard(GasLit));
        assert!(heard(GasLit) > heard(SpikesUp) && heard(GasLit) > heard(JetLit));
        // What strikes is heard over the plate that gave, and a cloud let out
        // under what strikes.
        for id in [SpikesUp, JetLit] {
            assert!(heard(id) > heard(PlateSink), "{id:?}");
            assert!(heard(id) > heard(GasVented) + 3.0, "{id:?}");
        }
        assert!(heard(TorchSnuffed) < heard(ChestOpen) - 2.0);
        assert!(heard(TorchSnuffed) > heard(Footstep) + 3.0);
    }

    #[test]
    fn an_altar_and_a_grave_are_as_loud_as_what_they_mean() {
        use SoundId::*;
        let heard = |id| heard_db(Cue::new(id));
        // To touch one is a small thing beside striking a bargain at it.
        assert!(heard(AltarTouched) < heard(BargainStruck) - 2.0);
        assert!((heard(AltarTouched) - heard(ChestOpen)).abs() < 2.0);
        // Being given back is heard over the blow that killed, and is no
        // passive's glint.
        let grave = cues_for(&[Event::GraveRefused], Hand::Light);
        assert_eq!(grave, [Cue::new(GraveRefused)]);
        assert!(heard(GraveRefused) > heard(PlayerHurt));
        assert!(heard(GraveRefused) > heard_db(Cue::new(Surge).gain(PERK_GAIN)) + 10.0);
    }

    /// One of each kind of thing there is to handle, and its sound.
    fn things() -> Vec<(Item, SoundId)> {
        use crate::valuables::Valuable;
        use SoundId::*;
        let weapon = |kind| ItemKind::Weapon {
            kind,
            min_damage: 1,
            max_damage: 2,
        };
        let armour = |slot| ItemKind::Armour { slot, armour: 1 };
        let off_hand = |kind| ItemKind::OffHand { kind, armour: 1 };
        let back = |kind| ItemKind::Back { kind, armour: 1 };
        // A piece of armour is told by the base its name says.
        let base = |make| {
            Base::ALL
                .iter()
                .find(|b| b.def().make == Some(make))
                .expect("a base of every make")
        };
        let worn = |make| {
            let b = base(make);
            let crate::gear::Piece::Armour(slot) = b.def().piece else {
                panic!("{b:?} is not armour")
            };
            (b.def().name, armour(slot))
        };
        let (plate, mail) = (worn(Make::Plate), worn(Make::Mail));
        let (leather, cloth) = (worn(Make::Leather), worn(Make::Cloth));
        [
            (plate.0, plate.1, HandlePlate),
            (mail.0, mail.1, HandleMail),
            (leather.0, leather.1, HandleLeather),
            (cloth.0, cloth.1, HandleCloth),
            ("Sword", weapon(WeaponKind::Sword), HandleBlade),
            ("Mace", weapon(WeaponKind::Mace), HandleBlade),
            ("Bow", weapon(WeaponKind::Bow), HandleWood),
            ("Shield", off_hand(OffHandKind::Shield), HandleWood),
            ("Torch", off_hand(OffHandKind::Torch), HandleWood),
            ("Cloak", back(BackKind::Cloak), HandleCloth),
            ("Quiver", back(BackKind::Quiver), HandleLeather),
            ("Ring", ItemKind::Ring, HandleJewel),
            ("Comb", ItemKind::Valuable(Valuable::Comb), HandleJewel),
            ("Lantern", ItemKind::Lantern, HandleGlass),
            (
                "Health Potion",
                ItemKind::Consumable(Consumable::HealthPotion(5)),
                HandleGlass,
            ),
        ]
        .into_iter()
        .map(|(name, kind, id)| {
            let item = Item {
                id: crate::items::ItemId(1),
                name: name.to_string(),
                rarity: Rarity::Common,
                kind,
                bonuses: Default::default(),
                item_level: 1,
                enchants: Vec::new(),
                modifiers: Vec::new(),
            };
            (item, id)
        })
        .collect()
    }

    #[test]
    fn a_thing_is_heard_as_what_it_is_made_of_and_fullest_put_on() {
        for (item, id) in things() {
            let heard = |how| handle_cue(&item, how);
            for how in Handling::ALL {
                let cue = heard(how);
                assert_eq!((cue.id, cue.at), (id, None), "{}", item.name);
                if how != Handling::PutOn {
                    assert!(cue.gain < heard(Handling::PutOn).gain, "{how:?}");
                }
                if how != Handling::Dropped {
                    assert!(cue.rate > heard(Handling::Dropped).rate, "{how:?}");
                }
            }
            // About the pack it is hardly there; sold, it follows the coin.
            assert!(heard(Handling::Moved).gain < 0.5 * heard(Handling::Taken).gain);
            assert!((0.05..0.15).contains(&heard(Handling::Traded).delay));
        }
    }

    #[test]
    fn a_rare_find_carries_from_where_it_lies() {
        let me = Vec2::new(4.0, 4.0);
        let far = me + Vec2::new(10.0, 0.0);
        assert_eq!(drop_cue(Rarity::Common, false, far, me), None);
        assert_eq!(drop_cue(Rarity::Uncommon, false, far, me), None);
        let heard = [Rarity::Rare, Rarity::Epic, Rarity::Legendary]
            .map(|rarity| drop_cue(rarity, false, far, me).expect("heard"));
        use SoundId::*;
        assert_eq!(ids(&heard), [DropRare, DropEpic, DropLegendary]);
        for cue in heard {
            // From the way it lies, much nearer than it is, and clear of
            // the death that laid it.
            let at = cue.at.expect("placed");
            assert!(at.x > me.x && at.x < me.x + 3.0 && at.y == me.y, "{at:?}");
            assert!((0.25..=0.4).contains(&cue.delay) && cue.delay > DEATH_AFTER);
        }
        // Close by, exactly where it is.
        let near = me + Vec2::new(0.0, 1.0);
        assert_eq!(
            drop_cue(Rarity::Epic, false, near, me).unwrap().at,
            Some(near)
        );
        // Each better one is plainly more: louder, and over any coin.
        for w in heard.windows(2) {
            assert!(heard_db(w[1]) > heard_db(w[0]) + 1.5, "{w:?}");
        }
        assert!(heard_db(heard[2]) > heard_db(Cue::new(FindHoard)) + 1.5);
        // A relic is a deeper and a louder legendary.
        let relic = drop_cue(Rarity::Legendary, true, far, me).expect("heard");
        assert_eq!((relic.id, relic.at), (DropLegendary, heard[2].at));
        assert!(relic.rate < heard[2].rate && relic.gain > heard[2].gain);
        // From across a room a legendary is still well over footsteps.
        let listener = Listener { pos: me, yaw: 0.0 };
        let there = analysis::db(place(listener, heard[2].at, false).gain);
        assert!(heard_db(heard[2]) + there > heard_db(Cue::new(Footstep)) + 1.0);
    }

    /// The most there is to hear at once: a layer's lord falls, and leaves
    /// a legendary, a hoard, a level and the way home.
    #[test]
    fn a_legendary_mixes_clean_with_all_that_comes_with_it() {
        let me = Vec2::ZERO;
        let fell = Vec2::new(1.0, -3.0);
        let find = drop_cue(Rarity::Legendary, true, fell, me).expect("heard");
        let fall = Event::EnemyDied {
            kind: EnemyKind::Lord,
            elite: false,
            pos: fell,
            loot_seed: 1,
        };
        let mut all = cues_for(&[fall], Hand::Heavy);
        all.extend(find_cue(300).into_iter().chain(level_up_cue()));
        all.extend(portal_open_cue(fell));
        all.push(find);
        let mixed = |cues: Vec<Cue>| mix_script(bank(), "", vec![(0.0, "", cues)], 4.0, 5);
        let scene = mixed(all);
        assert!(
            scene.meter.max_reduction_db() < 1.5,
            "{:?}",
            scene.summary()
        );
        assert!(scene.peak_db() < -2.0, "{:?}", scene.summary());
        // Shot down across the room with a blow landing on the player, it
        // is what is heard: as it blooms it stands well over the fight.
        let away = Vec2::new(-2.0, -7.0);
        let fight = [
            Event::EnemyDied {
                kind: EnemyKind::Skeleton,
                elite: false,
                pos: away,
                loot_seed: 1,
            },
            Event::PlayerHit { damage: 5.0 },
        ];
        let mut fight = cues_for(&fight, Hand::Bow);
        fight.extend(find_cue(3));
        let without = mixed(fight.clone());
        fight.extend(drop_cue(Rarity::Legendary, true, away, me));
        let bloom = |s: &Scene| {
            let at = |t: f32| 2 * dsp::samples(DROP_DELAY + t);
            analysis::loudness_stereo(&s.samples[at(0.5)..at(1.2)])
        };
        let (under, over) = (bloom(&without), bloom(&mixed(fight)));
        assert!(over > under + 6.0 && over > -30.0, "{under} then {over}");
    }

    #[test]
    fn resting_is_heard_by_the_player_alone_and_quietly() {
        use crate::rest::Kind;
        use SoundId::*;
        let heard = |id| heard_db(Cue::new(id));
        let made = |cue: fn(Kind) -> Option<Cue>| Kind::ALL.map(|kind| cue(kind).unwrap());
        let (down, up, off) = (made(rest_cue), made(rested_cue), made(rest_worn_off_cue));
        assert_eq!(ids(&down), [RestShort, RestLong]);
        assert_eq!(ids(&up), [RiseShort, RiseLong]);
        assert_eq!(ids(&off), [FadeShort, FadeLong]);
        for cue in down.into_iter().chain(up).chain(off) {
            // The player's own, at once, at their own pitch (settling down
            // is timed to the rest) and level; a breath, never a cry.
            assert_eq!((cue.at, cue.rate, cue.delay), (None, 1.0, 0.0), "{cue:?}");
            assert_eq!(cue.gain, base_gain(cue.id));
            assert!(!is_voice(cue.id));
            // Well under the bell of a new level.
            assert!(heard_db(cue) < heard(LevelUp) - 4.0, "{cue:?}");
        }
        // Wearing off is quieter than any of the rest itself, and in a fight
        // lies under the blows, but over the quietest thing in it.
        for cue in off {
            for over in down.into_iter().chain(up) {
                assert!(heard_db(cue) < heard_db(over) - 2.0, "{cue:?} {over:?}");
            }
            for over in [HitBone, HitFlesh, HitArmour, Block, PlayerHurt] {
                assert!(
                    heard_db(cue) < heard(over) - 2.0
                        && peak_db(cue) < peak_db(Cue::new(over)) - 8.0,
                    "{cue:?} {over:?}"
                );
            }
            assert!(heard_db(cue) > heard(RageShort) + 3.0, "{cue:?}");
        }
    }

    #[test]
    fn a_new_level_rings_for_the_player_after_the_deed() {
        let cue = level_up_cue().expect("a new level is heard");
        assert_eq!(cue.id, SoundId::LevelUp);
        // Heard by the player, at full level wherever they stand.
        assert_eq!(cue.at, None);
        assert_eq!(cue.rate, 1.0);
        assert_eq!(cue.gain, base_gain(SoundId::LevelUp));
        let me = Listener {
            pos: Vec2::new(40.0, -7.0),
            yaw: 2.0,
        };
        assert_eq!(place(me, cue.at, false).gain, 1.0);
        // After the death cry that earned it has begun, not on top of it.
        assert!(cue.delay > DEATH_AFTER && cue.delay < 0.5, "{}", cue.delay);
        // Not a voice, and in the middle of the mix: as loud as a hit, under
        // the big moments that often come with it (a brute or lord dying).
        assert!(!is_voice(cue.id));
        assert_eq!(tier(SoundId::LevelUp), tier(SoundId::HitBone));
        assert!(tier(SoundId::LevelUp) < tier(SoundId::DeathBrute));
    }

    #[test]
    fn a_new_level_stands_clear_in_the_scene() {
        let scene = scene(bank());
        let bell = scene
            .moments
            .iter()
            .find(|m| m.label == "a new level")
            .expect("the scene has a new level");
        let kill = scene
            .moments
            .iter()
            .find(|m| m.label == "great axe kills brute")
            .unwrap();
        // Plainly heard, yet no louder than the kill that brought it.
        assert!(bell.loudness > -32.0, "{bell:?}");
        assert!(bell.peak_db < kill.peak_db, "{bell:?} {kill:?}");
    }

    #[test]
    fn the_traits_answer_the_player_alone() {
        use crate::traits::Loosed;
        let loosed = loose_cue(Loosed::Frenzy).expect("the rage loosed is heard");
        let short = loose_cue(Loosed::TooLittle).expect("too little rage is heard");
        assert_eq!(loose_cue(Loosed::Nothing), None);
        let surge = surge_cue().expect("a surge is heard");
        assert_eq!(loosed.id, SoundId::RageLoosed);
        assert_eq!(short.id, SoundId::RageShort);
        assert_eq!(surge.id, SoundId::Surge);
        for cue in [loosed, short, surge] {
            // The player's own, at their own pitch and level.
            assert_eq!((cue.at, cue.rate), (None, 1.0), "{cue:?}");
            assert_eq!(cue.gain, base_gain(cue.id));
            assert!(!is_voice(cue.id));
        }
        // The key's answer comes at once; the surge after the death cry of
        // the kill that brought it has begun, not on top of it.
        assert_eq!((loosed.delay, short.delay), (0.0, 0.0));
        assert!(surge.delay > DEATH_AFTER && surge.delay < 0.3);
    }

    #[test]
    fn the_traits_sit_where_they_should_in_the_fight() {
        let heard = |id| heard_db(Cue::new(id));
        use SoundId::*;
        let fight = [
            Footstep,
            SwingLight,
            SwingHeavy,
            Miss,
            HitBone,
            HitFlesh,
            HitArmour,
            Thump,
            BowDraw,
            BowRelease,
            ArrowImpact,
            ArrowWall,
            Cast,
            BoltRelease,
            BoltBurst,
            Fizzle,
            TellSkeleton,
            TellGhoul,
            TellHeavy,
            DeathSkeleton,
            DeathGhoul,
            PlayerHurt,
            Block,
            Parry,
            Deny,
            PickUp,
            Drink,
        ];
        // Too little rage is quieter than anything in the fight.
        let short = heard(RageShort);
        for id in fight {
            assert!(
                short < heard(id) - 0.5,
                "{id:?}: {} against {short}",
                heard(id)
            );
        }
        // The rage loosed surges over the swing, about where a blow lands.
        let loosed = heard(RageLoosed);
        let hit = (heard(HitBone) + heard(HitFlesh) + heard(HitArmour)) / 3.0;
        assert!(
            loosed > heard(SwingHeavy) + 1.0 && (loosed - hit).abs() < 2.2,
            "{loosed} against a hit at {hit}"
        );
        // A surge is small beside the kill it follows: heard twenty times
        // over, it never stands over the fight.
        let surge = heard(Surge);
        for kill in [DeathSkeleton, DeathGhoul] {
            assert!(surge < heard(kill) - 5.0, "{surge} against {kill:?}");
        }
        assert!(surge < heard(PickUp) && surge > short + 3.0, "{surge}");
    }

    /// The enchants that announce themselves, and the sound each makes.
    const ANNOUNCED: [(Enchant, SoundId); 14] = [
        (Enchant::Bracing, SoundId::Breath),
        (Enchant::Practised, SoundId::Riposte),
        (Enchant::Rimed, SoundId::Surge),
        (Enchant::Brittle, SoundId::Thorns),
        (Enchant::Feint, SoundId::Riposte),
        (Enchant::Resolve, SoundId::Flurry),
        (Enchant::Riposte, SoundId::Riposte),
        (Enchant::Thorns, SoundId::Thorns),
        (Enchant::Slipstream, SoundId::Breath),
        (Enchant::Ambush, SoundId::Ambush),
        (Enchant::Flurry, SoundId::Flurry),
        (Enchant::Reaver, SoundId::Breath),
        (Enchant::Siphoning, SoundId::Siphon),
        (Enchant::Plunder, SoundId::Plunder),
    ];

    #[test]
    fn worn_enchants_are_heard_by_the_player_alone_after_what_they_answer() {
        for enchant in Enchant::ALL {
            let cue = enchant_cue(enchant);
            let Some(&(_, id)) = ANNOUNCED.iter().find(|a| a.0 == enchant) else {
                // The steady ones say nothing, and nor does their event.
                assert_eq!(cue, None, "{enchant:?}");
                assert!(cues_for(&[Event::Proc { enchant }], Hand::Light).is_empty());
                continue;
            };
            let cue = cue.unwrap_or_else(|| panic!("{enchant:?} is heard"));
            assert_eq!(cue.id, id, "{enchant:?}");
            // The player's own, no louder than its own level, never a voice.
            assert_eq!(cue.at, None, "{enchant:?}");
            assert!(cue.gain <= base_gain(id), "{enchant:?}");
            assert!(!is_voice(id) && (0.9..=MAX_REPITCH).contains(&cue.rate));
            // What answers a kill waits for its death cry to begin.
            let on_kill = matches!(
                enchant,
                Enchant::Reaver | Enchant::Siphoning | Enchant::Plunder
            );
            if on_kill {
                assert!(cue.delay > DEATH_AFTER && cue.delay < 0.4, "{cue:?}");
            } else {
                assert!(cue.delay < DEATH_AFTER, "{cue:?}");
            }
            // The event makes the sound.
            let heard = cues_for(&[Event::Proc { enchant }], Hand::Light);
            assert_eq!(heard, vec![cue], "{enchant:?}");
        }
        // A kill giving mana, stamina and coin at once is three sounds, one
        // after another.
        let kill = [Enchant::Reaver, Enchant::Siphoning, Enchant::Plunder]
            .map(|e| enchant_cue(e).unwrap().delay);
        assert!(kill[0] < kill[1] && kill[1] < kill[2], "{kill:?}");
        // Each once a tick, however many did it: three kills plundered, or
        // a dodge and a kill both giving stamina, are heard once.
        let died = Event::EnemyDied {
            kind: EnemyKind::Skeleton,
            elite: false,
            pos: Vec2::ZERO,
            loot_seed: 0,
        };
        let proc = |enchant| Event::Proc { enchant };
        let mut events = Vec::new();
        for _ in 0..3 {
            events.extend([died, proc(Enchant::Plunder), proc(Enchant::Reaver)]);
        }
        events.push(proc(Enchant::Slipstream));
        let heard = ids(&cues_for(&events, Hand::Light));
        let count = |id| heard.iter().filter(|&&h| h == id).count();
        assert_eq!((count(SoundId::Plunder), count(SoundId::Breath)), (1, 1));
        assert_eq!(count(SoundId::DeathSkeleton), 3);
        // Two that borrow one sound are one sound, as the first has it.
        for pair in [
            [Enchant::Feint, Enchant::Riposte],
            [Enchant::Resolve, Enchant::Flurry],
            [Enchant::Brittle, Enchant::Thorns],
        ] {
            for [first, second] in [pair, [pair[1], pair[0]]] {
                let heard = cues_for(&[proc(first), proc(second)], Hand::Light);
                assert_eq!(heard, [enchant_cue(first).unwrap()], "{first:?}");
            }
        }
        // A Contagion is heard only as what it hands on taking hold.
        let (kind, pos) = (EnemyKind::Ghoul, Vec2::ZERO);
        let share = 0.4;
        for (caught, id) in [
            (Event::Poisoned { kind, pos, share }, SoundId::Drip),
            (Event::Marked { kind, pos }, SoundId::MarkSettles),
        ] {
            let events = [proc(Enchant::Contagion), caught];
            assert_eq!(ids(&cues_for(&events, Hand::Light)), [id]);
        }
    }

    /// The peak `cue` plays at at the master from close by, in dB: the
    /// mean over its variants.
    fn peak_db(cue: Cue) -> f32 {
        let n = cue.id.variants();
        (0..n)
            .map(|v| {
                let clip = &bank().variants(cue.id)[v];
                analysis::db(dsp::peak(clip.samples()))
                    + analysis::db(cue.gain * bank().trim(cue.id, v) * engine::audio::MASTER)
            })
            .sum::<f32>()
            / n as f32
    }

    #[test]
    fn passives_are_a_hint_now_and_then_and_a_blast_is_as_big_as_it_reaches() {
        let (kind, pos) = (EnemyKind::Ghoul, Vec2::new(2.0, 1.0));
        let perk = Event::Perk {
            sigil: crate::sigils::Sigil::Shatter,
            pos: Some(pos),
        };
        let bled = Event::Bled { kind, pos };
        // Several in every tenth of a second for six seconds are four of
        // each, and none is heard with the blows.
        let mut hints = Hints::default();
        let heard: Vec<Cue> = (0..60)
            .flat_map(|_| hints.tick(&[perk, bled, perk, bled], 0.1))
            .collect();
        let count = |id| heard.iter().filter(|c| c.id == id).count();
        assert_eq!(count(SoundId::Surge), 4);
        assert!((4..=5).contains(&count(SoundId::Drip)), "{heard:?}");
        assert!(cues_for(&[perk, bled], Hand::Light).is_empty());
        // A passive's is the player's own and under any blow; a drop falls
        // where they bleed, softer than one of poison.
        let (hint, drop) = (heard[0], heard[1]);
        assert_eq!((hint.at, drop.at), (None, Some(pos)));
        assert!(heard_db(hint) < heard_db(Cue::new(hit_of(kind))) - 6.0);
        let bit = cues_for(&[Event::PoisonBit { kind, pos }], Hand::Light)[0];
        assert!(drop.gain < bit.gain && drop.rate < bit.rate);

        let blast = |radius| cues_for(&[Event::Blast { pos, radius }], Hand::Light)[0];
        let (small, big) = (blast(1.0), blast(2.0));
        assert!(small.gain < big.gain && small.rate > big.rate);
        let raised = cues_for(&[Event::AllyBurst { kind, pos }], Hand::Light)[0];
        assert!(blast(100.0).gain < raised.gain);
    }

    #[test]
    fn the_enchants_sit_under_the_fight_they_answer() {
        let heard = |id| heard_db(Cue::new(id));
        let peak = |id| peak_db(Cue::new(id));
        use SoundId::*;
        // What they ride on: each enchant is under it however it is
        // measured, and its peak far under, so it is a hint laid over the
        // blow, never a sound that hides it. (A hit is a sharp crack, loud
        // for its peak and quick, so its loudness over a moment reads low.)
        let answered = [
            HitBone,
            HitFlesh,
            HitArmour,
            ArrowImpact,
            BoltBurst,
            Parry,
            Block,
            PlayerHurt,
            DeathSkeleton,
            DeathGhoul,
        ];
        for &(enchant, _) in &ANNOUNCED {
            let cue = enchant_cue(enchant).unwrap();
            let (me, top) = (heard_db(cue), peak_db(cue));
            for over in answered {
                assert!(
                    me < heard(over) - 2.0 && top < peak(over) - 6.0,
                    "{enchant:?} {me} ({top}) against {over:?} {} ({})",
                    heard(over),
                    peak(over)
                );
            }
            // Under the swing too, the coin and the level-up's bell.
            for over in [SwingLight, SwingHeavy, LevelUp, CoinSpill] {
                assert!(
                    me < heard(over) - 3.0,
                    "{enchant:?} {me} against {over:?} {}",
                    heard(over)
                );
            }
            // But there to be heard: over too little rage, the quietest
            // thing in the fight.
            assert!(me > heard(RageShort) + 3.0, "{enchant:?} {me}");
        }
    }

    #[test]
    fn the_towns_cues_are_what_they_should_be() {
        use crate::town::Role;
        let p = Vec2::new(3.0, -4.0);
        // A portal tears open where the lord fell, heard from there.
        let open = portal_open_cue(p).expect("a portal opening is heard");
        assert_eq!((open.id, open.at), (SoundId::PortalOpen, Some(p)));
        // A big moment, but under the lord's death that brings it.
        assert!(tier(SoundId::PortalOpen) > tier(SoundId::HitBone));
        assert!(tier(SoundId::PortalOpen) < tier(SoundId::DeathLord));
        // Going through, the lesson and the coin are the player's own.
        let through = portal_cue().expect("going through is heard");
        assert_eq!((through.id, through.at), (SoundId::PortalThrough, None));
        let lesson = train_cue().expect("a lesson is heard");
        assert_eq!((lesson.id, lesson.at), (SoundId::Train, None));
        assert_eq!(tier(SoundId::Train), tier(SoundId::LevelUp));
        assert_eq!(coins_cue(0), None);
        for amount in [1, 7, FEW_COINS - 1] {
            let c = coins_cue(amount).unwrap();
            assert_eq!((c.id, c.at), (SoundId::CoinClink, None), "{amount}");
        }
        for amount in [FEW_COINS, 60, HEAP_OF_COINS, u64::MAX] {
            let c = coins_cue(amount).unwrap();
            assert_eq!((c.id, c.at), (SoundId::CoinSpill, None), "{amount}");
        }
        // The townsfolk greet from where they stand, low in the mix, in
        // their own voices at their own pitch.
        let merchant = greet_cue(Role::Merchant, p).unwrap();
        assert_eq!(
            (merchant.id, merchant.at),
            (SoundId::GreetMerchant, Some(p))
        );
        let trainer = greet_cue(Role::Trainer, p).unwrap();
        assert_eq!((trainer.id, trainer.at), (SoundId::GreetTrainer, Some(p)));
        for cue in [merchant, trainer] {
            assert!(is_voice(cue.id) && VOICE_RATES.contains(&cue.rate));
            assert!(tier(cue.id) < tier(SoundId::PickUp), "{cue:?}");
        }
        let all = [open, through, lesson, merchant, trainer];
        assert!(all.iter().all(|c| c.rate <= MAX_REPITCH && c.delay == 0.0));
    }

    /// How loud `cue` plays at the master from close by: the mean over
    /// its variants, so no one variant decides it.
    fn heard_db(cue: Cue) -> f32 {
        let n = cue.id.variants();
        (0..n)
            .map(|v| {
                let clip = &bank().variants(cue.id)[v];
                analysis::loudness(clip.samples())
                    + analysis::db(cue.gain * bank().trim(cue.id, v) * engine::audio::MASTER)
            })
            .sum::<f32>()
            / n as f32
    }

    #[test]
    fn more_coin_is_never_quieter_than_less() {
        let amounts = [
            1,
            2,
            5,
            9,
            FEW_COINS - 1,
            FEW_COINS,
            50,
            HEAP_OF_COINS - 1,
            HEAP_OF_COINS,
            5000,
            u64::MAX,
        ];
        let heard: Vec<f32> = amounts
            .iter()
            .map(|&a| heard_db(coins_cue(a).unwrap()))
            .collect();
        for (w, a) in heard.windows(2).zip(amounts.windows(2)) {
            assert!(
                w[1] >= w[0] - 0.01,
                "{} coin at {} dB, {} at {}",
                a[1],
                w[1],
                a[0],
                w[0]
            );
        }
        // A fistful is plainly more than a coin, and a heap no louder than
        // the tells of a fight.
        assert!(heard[heard.len() - 1] > heard[0] + 4.0, "{heard:?}");
        assert!(heard[heard.len() - 1] <= MID_LOUDNESS + tier(SoundId::CoinSpill) + 0.05);
    }

    #[test]
    fn a_find_sounds_as_big_as_it_is() {
        use crate::{growth::Deed, purse};
        assert_eq!(find_cue(0), None);
        // Every amount up to well past the last size, one coin at a time:
        // never a smaller size than for less, and never quieter.
        let size = |id| FINDS.iter().position(|f| f.1 == id).expect("a find");
        let sizes: Vec<f32> = FINDS.iter().map(|f| heard_db(Cue::new(f.1))).collect();
        let mut last = (0, f32::MIN);
        for amount in (1..=GREATEST_FIND + 5).chain([5000, u64::MAX]) {
            let c = find_cue(amount).expect("coin found is heard");
            assert_eq!((c.at, c.rate), (None, 1.0), "{amount}");
            let k = size(c.id);
            let heard = sizes[k] + analysis::db(c.gain / base_gain(c.id));
            assert!(
                k >= last.0 && heard >= last.1 - 0.05,
                "{amount} coin: size {k} at {heard} dB, one less {last:?}"
            );
            last = (k, heard);
        }
        assert_eq!(last.0, FINDS.len() - 1);
        // A hoard is plainly more than a coin, yet under the level-up's
        // bell and the death of what paid it, and its peaks far under a
        // blow's: it rings through the fight and never knocks.
        assert!(last.1 > sizes[0] + 5.0, "{last:?} {sizes:?}");
        for over in [SoundId::LevelUp, SoundId::DeathBrute, SoundId::DeathLord] {
            assert!(last.1 < heard_db(Cue::new(over)) - 1.5, "{over:?}");
        }
        let greatest = find_cue(GREATEST_FIND).expect("heard");
        assert!(peak_db(greatest) < peak_db(Cue::new(SoundId::HitBone)) - 3.0);
        // After the blow and the start of the death cry, before the bell.
        const { assert!(FIND_DELAY > DEATH_AFTER && FIND_DELAY < LEVEL_UP_DELAY) };

        // What the dungeon pays falls where it should: the least and the
        // most `deed` pays at `depth`, by the size it is heard as.
        let heard_as = |deed: Deed, depth: u32| {
            let paid = (0..2000)
                .map(|key| purse::coins(deed, depth, &mut purse::rng_for(3, depth, key)))
                .filter(|&coins| coins > 0)
                .map(|coins| find_cue(coins).expect("heard").id);
            let ks: Vec<usize> = paid.map(size).collect();
            let (lo, hi) = (ks.iter().min().unwrap(), ks.iter().max().unwrap());
            (FINDS[*lo].1, FINDS[*hi].1)
        };
        let slew = |kind, elite| Deed::Slew { kind, elite };
        use SoundId::*;
        for (deed, depth, want) in [
            (slew(EnemyKind::Rat, false), 1, (FindCoin, FindPair)),
            (slew(EnemyKind::Skeleton, false), 1, (FindCoin, FindFew)),
            (Deed::OpenedChest, 1, (FindPair, FindFew)),
            (Deed::FoundSecretRoom, 1, (FindPair, FindFew)),
            (slew(EnemyKind::Skeleton, true), 1, (FindFew, FindHandful)),
            (slew(EnemyKind::Brute, false), 1, (FindPurse, FindPurse)),
            // The first layer's boss stands on its last floor.
            (slew(EnemyKind::Lord, false), 5, (FindHoard, FindHoard)),
        ] {
            assert_eq!(heard_as(deed, depth), want, "{deed:?} at {depth}");
        }
    }

    #[test]
    fn coin_found_is_heard_clean_through_the_fight() {
        let scene = coin_scene(bank());
        let peak = scene.peak_db();
        assert!((-12.0..=-4.0).contains(&peak), "peak {peak} dB");
        assert!(
            scene.meter.max_reduction_db() < 0.5,
            "{:?}",
            scene.summary()
        );
        // Each size on its own is louder than the one before it, through
        // the mixer and the room.
        let alone = &scene.moments[..FINDS.len()];
        for w in alone.windows(2) {
            assert!(w[1].loudness > w[0].loudness, "{:?} {:?}", w[0], w[1]);
        }
    }

    #[test]
    fn the_town_mixes_clean_and_calm() {
        let town = town_scene(bank());
        let s = &town.samples;
        assert!(s.iter().all(|x| x.is_finite()));
        let peak = town.peak_db();
        assert!((-16.0..=-4.0).contains(&peak), "peak {peak} dB");
        let m = town.meter;
        assert!(m.max_reduction_db() < 0.5, "{:?}", town.summary());
        // It starts from silence and comes up, never all at once.
        assert!(dsp::peak(&s[..96]) < 1e-3);
        // Left to itself the Town is there to be heard, and calmer than
        // the dungeon left to itself.
        let calm = &s[2 * dsp::samples(1.0)..2 * dsp::samples(TOWN_ALONE)];
        let loud = analysis::loudness_mean_stereo(calm);
        let dungeon = hush(bank(), TOWN_ALONE, 3);
        let below = analysis::loudness_mean_stereo(&dungeon[2 * dsp::samples(1.0)..]);
        assert!((-44.0..=-32.0).contains(&loud), "{loud} dB");
        assert!(loud < below, "the Town {loud} dB, the dungeon {below} dB");
        let at = |label: &str| {
            town.moments
                .iter()
                .find(|m| m.label == label)
                .unwrap_or_else(|| panic!("no moment {label}"))
                .loudness
        };
        // A greeting is low, under the coin, under the lesson; going
        // through the portal is a moment.
        let (merchant, trainer) = (at("the merchant greets"), at("the trainer greets"));
        let (sale, purchase) = (at("a sale (8 coin)"), at("a purchase (60 coin)"));
        let lesson = at("something learned");
        let through = at("through the portal");
        assert!(
            merchant < lesson - 4.0 && trainer < lesson - 4.0,
            "{merchant} {trainer} {lesson}"
        );
        assert!(sale < purchase, "{sale} {purchase}");
        assert!(
            merchant > loud + 3.0 && trainer > loud + 3.0,
            "{merchant} {trainer} {loud}"
        );
        assert!(through > purchase && through > lesson - 3.0, "{through}");
        // The portal is heard from across the square, and grows as it is
        // walked up to: standing by it is louder than standing by the
        // trainer, each by a fire.
        let still = |(a, b): (f32, f32)| {
            let (a, b) = (2 * dsp::samples(a + 0.15), 2 * dsp::samples(b - 0.05));
            analysis::loudness_mean_stereo(&s[a..b])
        };
        let (far, near) = (still(STAND_BY_TRAINER), still(STAND_BY_PORTAL));
        assert!(
            near > far + 3.0,
            "{far} dB by the trainer, {near} by the portal"
        );
    }

    #[test]
    fn footsteps_fall_with_the_stride() {
        let mut sfx = Sfx::default();
        let dt = 1.0 / 60.0;
        let walk = crate::player::WALK_SPEED * dt;
        let mut steps = 0;
        for _ in 0..600 {
            steps += usize::from(sfx.footstep(walk, dt));
        }
        // Ten seconds of walking: about two steps a second.
        assert!((17..=22).contains(&steps), "{steps}");
        let mut run = 0;
        for _ in 0..600 {
            run += usize::from(sfx.footstep(crate::player::RUN_SPEED * dt, dt));
        }
        // Ten seconds of sprinting: more steps, between two and a half and
        // three a second.
        assert!(run > steps && (25..=30).contains(&run), "{run} {steps}");
        // Standing still makes none.
        assert!((0..100).all(|_| !sfx.footstep(0.0, dt)));
    }

    #[test]
    fn every_floor_has_a_step_of_its_own_and_a_sprint_lands_harder() {
        use crate::{decor::Theme, strata::finish};
        let on = |depth, room| Ground::of(&finish(depth, room));
        let walk = crate::player::WALK_SPEED;
        let id = |ground| step_cue(ground, walk).id;
        assert_eq!(id(on(1, None)), SoundId::Footstep);
        assert_eq!(id(on(6, None)), SoundId::Footstep);
        assert_eq!(id(on(11, None)), SoundId::StepGrit);
        assert_eq!(id(on(16, None)), SoundId::StepCinder);
        // The dead lie under dressed stone in the caves too; a ruin's paving
        // has gone, and boards are boards anywhere.
        assert_eq!(on(11, Some(Theme::Crypt)), Ground::Stone);
        assert_eq!(on(1, Some(Theme::Ruin)), Ground::Grit);
        assert_eq!(on(16, Some(Theme::Quarters)), Ground::Boards);
        for ground in every_ground() {
            let slow = step_cue(ground, walk);
            let fast = step_cue(ground, crate::player::RUN_SPEED);
            assert!(fast.gain > 1.3 * slow.gain && fast.rate > slow.rate);
            assert_playable(fast, "a sprint");
            assert_playable(fast.rate(fast.rate * 1.015), "a sprint's right foot");
            // Under every swing, even at a sprint.
            assert!(heard_db(fast) < heard_db(Cue::new(SoundId::SwingLight)) - 2.0);
        }
    }

    fn every_ground() -> Vec<Ground> {
        every!(Ground: Stone, Boards, Grit, Cinder, Cobbles)
    }

    #[test]
    fn armour_is_heard_under_the_step_it_moves_with() {
        let step = heard_db(Cue::new(SoundId::Footstep));
        for make in [Make::Plate, Make::Mail, Make::Leather] {
            let worn = worn_cue(Some(make), true).expect("heard");
            assert!(heard_db(worn) < step - 2.5, "{make:?}");
            let dodge = worn_dodge_cue(Some(make)).expect("heard");
            assert!(heard_db(dodge) > heard_db(worn) + 6.0, "{make:?}");
            // And under the rush of the dodge itself.
            assert!(heard_db(dodge) < heard_db(Cue::new(SoundId::Miss)));
            assert_playable(worn, "worn");
            assert_playable(dodge, "worn in a dodge");
        }
        assert_eq!(worn_cue(Some(Make::Cloth), true), None);
        assert_eq!(worn_cue(None, true), None);
        assert_eq!(worn_cue(Some(Make::Leather), false), None);
    }

    #[test]
    fn the_heart_is_heard_only_near_death_and_quickens_to_it() {
        let dt = 1.0 / 60.0;
        let beats = |health: f32| {
            let mut sfx = Sfx::default();
            (0..1200)
                .filter(|_| sfx.heartbeat(health, dt).is_some())
                .count()
        };
        assert_eq!((beats(1.0), beats(FAINT), beats(0.0)), (0, 0, 0));
        let (some, little) = (beats(0.28), beats(0.03));
        assert!(some >= 16 && little > some + 6, "{some} {little}");
        // Healed, it stops at once; hurt again, it is there at once.
        let mut sfx = Sfx::default();
        assert!(sfx.heartbeat(0.1, dt).is_some());
        assert!(sfx.heartbeat(0.5, dt).is_none());
        assert!(sfx.heartbeat(0.1, dt).is_some());
        // Even the last of them is under the fight it warns of.
        let (last, _) = heart_cue(0.001).expect("a beat");
        assert_playable(last, "the heart");
        for over in [SoundId::HitFlesh, SoundId::PlayerHurt, SoundId::Block] {
            assert!(heard_db(last) < heard_db(Cue::new(over)) - 4.0, "{over:?}");
        }
    }

    #[test]
    fn each_race_cries_out_in_its_own_voice() {
        let heard = |event: Event, race: Race| -> Cue {
            let cues = cues_for(&[event], Hand::Light);
            voiced(cues[0], race)
        };
        let hurt = |race| heard(Event::PlayerHit { damage: 10.0 }, race);
        let death = |race| heard(Event::PlayerDied, race);
        for race in Race::ALL {
            for cue in [hurt(race), death(race)] {
                assert_eq!(cue.rate, race.def().voice, "{race:?}");
                assert!(cue.at.is_none() && cue.gain > 0.0);
            }
        }
        // Small ones high, the orc deep, and a man as he always was.
        assert_eq!(death(Race::Human), Cue::new(SoundId::PlayerDeath));
        assert!(hurt(Race::Gnome).rate > 1.2 && hurt(Race::Goblin).rate > 1.2);
        assert!(hurt(Race::Orc).rate < 0.85);
        // Bones, about as loud as a cry, and lower than any of the dungeon's
        // own: an elite's are the lowest of theirs, at 0.92.
        let bones = [hurt(Race::Skeleton), death(Race::Skeleton)];
        assert_eq!(
            bones.map(|c| c.id),
            [SoundId::HurtSkeleton, SoundId::DeathSkeleton]
        );
        for (bone, cry) in bones
            .into_iter()
            .zip([hurt(Race::Human), death(Race::Human)])
        {
            assert!(bone.rate < 0.88, "{bone:?}");
            assert!(
                (heard_db(bone) - heard_db(cry)).abs() < 3.0,
                "{} {}",
                heard_db(bone),
                heard_db(cry)
            );
        }
        // Nothing else of theirs is their voice.
        let swing = cues_for(&[Event::SwingStarted], Hand::Light)[0];
        assert_eq!(voiced(swing, Race::Gnome), swing);
    }

    #[test]
    fn a_silent_player_takes_everything_and_does_nothing() {
        let mut sfx = Sfx::default();
        let me = Listener {
            pos: Vec2::ZERO,
            yaw: 0.0,
        };
        sfx.hear(
            &[Event::SwingStarted, Event::PlayerDied],
            Hand::Light,
            me,
            &Body {
                walked: 0.1,
                ground: &|| Ground::Stone,
                worn: &|| Some(Make::Plate),
                health: 0.1,
                race: Race::Human,
            },
            1.0 / 60.0,
            |_| false,
        );
        sfx.play(Cue::new(SoundId::Thump), me, false);
        assert!(sfx.bank.is_none());
    }

    #[test]
    fn the_scene_mixes_clean() {
        let scene = scene(bank());
        let s = &scene.samples;
        assert!(s.iter().all(|x| x.is_finite()));
        // Real headroom: the loudest moment well under full scale but not
        // buried, and the limiter a safety net the fight barely touches.
        let peak = scene.peak_db();
        let top = scene
            .moments
            .iter()
            .max_by(|a, b| a.peak_db.total_cmp(&b.peak_db));
        assert!((-10.0..=-3.0).contains(&peak), "peak {peak} dB, {top:?}");
        let rms = analysis::rms_db(s);
        assert!((-40.0..=-26.0).contains(&rms), "rms {rms} dB");
        let m = scene.meter;
        assert!(m.max_reduction_db() < 1.0, "{:?}", scene.summary());
        assert!(m.reducing_share() < 0.005, "{:?}", scene.summary());
        // Stereo, and the two sides differ (panning and the room).
        let diff: f32 = s.chunks(2).map(|f| (f[0] - f[1]).abs()).sum();
        assert!(diff > 1.0);
    }

    #[test]
    fn the_scene_keeps_its_loudness_order() {
        let scene = scene(bank());
        let at = |label: &str| {
            let hits: Vec<&Moment> = scene.moments.iter().filter(|m| m.label == label).collect();
            assert!(!hits.is_empty(), "no moment {label}");
            let n = hits.len() as f32;
            (
                hits.iter().map(|m| m.peak_db).sum::<f32>() / n,
                hits.iter().map(|m| m.loudness).sum::<f32>() / n,
            )
        };
        let (step_peak, step) = at("footstep");
        let (_, swing) = at("swing, sword");
        let (hit_peak, hit) = at("sword hits skeleton");
        let (_, kill) = at("sword kills ghoul");
        let (_, big) = at("guard broken, hurt (22)");
        // An ordinary blow peaks around -11 to -5 dB, nothing comes near
        // full scale, and the small sounds of walking sit well under.
        assert!((-11.0..=-5.0).contains(&hit_peak), "hit {hit_peak}");
        for m in &scene.moments {
            assert!(m.peak_db < -4.0, "{m:?}");
        }
        assert!(step_peak < hit_peak - 8.0, "footstep {step_peak}");
        // Walking under swinging under striking under a kill under the
        // guard beaten down.
        assert!(
            step < swing - 3.0 && swing < hit - 2.0 && hit < kill - 1.0 && kill < big - 2.0,
            "{step} {swing} {hit} {kill} {big}"
        );
        // Smashing a prop sits about where a blow on a body does, well over
        // the swing; a knock on wood that holds sits between the two, and
        // a touch under the smash of the same table.
        for label in [
            "sword smashes the table",
            "sword smashes a barrel",
            "sword smashes an urn",
        ] {
            let (peak, smash) = at(label);
            assert!((smash - hit).abs() < 3.5, "{label}: {smash} against {hit}");
            assert!(smash > swing + 3.0, "{label}: {smash} against {swing}");
            assert!(peak > step_peak + 8.0, "{label}: peak {peak}");
        }
        let (_, knock) = at("sword knocks the table");
        let (_, smash) = at("sword smashes the table");
        assert!(knock > swing && knock < hit, "{knock} {swing} {hit}");
        assert!(smash > knock + 1.5, "{smash} {knock}");
    }

    #[test]
    fn the_dungeon_left_alone_is_heard_and_sits_under_the_fight() {
        let quiet = hush(bank(), 30.0, 1);
        assert!(quiet.iter().all(|x| x.is_finite()));
        // Once the beds are up: there to be heard, and no more.
        let settled = &quiet[2 * dsp::samples(1.0)..];
        let loud = analysis::loudness_mean_stereo(settled);
        assert!((-42.0..=-31.0).contains(&loud), "{loud} dB");
        // Nothing in it comes near a blow: its loudest moment is well
        // under an ordinary hit, and its peak far from the limiter.
        let fight = scene(bank());
        let hit = fight
            .moments
            .iter()
            .find(|m| m.label == "sword hits skeleton")
            .expect("a hit")
            .loudness;
        let most = analysis::loudness_stereo(settled);
        assert!(most < hit - 8.0, "{most} dB against a hit at {hit}");
        assert!(loud < hit - 13.0, "{loud} dB against a hit at {hit}");
        let peak = analysis::db(dsp::peak(&quiet));
        assert!(peak < -16.0, "peak {peak} dB");
        // It starts from silence and comes up, never all at once.
        assert!(dsp::peak(&quiet[..96]) < 1e-3);
        // Wide: the two sides are not the same sound.
        let (mut same, mut l2, mut r2) = (0.0f64, 0.0f64, 0.0f64);
        for f in settled.chunks(2) {
            same += f64::from(f[0]) * f64::from(f[1]);
            l2 += f64::from(f[0]) * f64::from(f[0]);
            r2 += f64::from(f[1]) * f64::from(f[1]);
        }
        let alike = same / (l2 * r2).sqrt();
        assert!(alike < 0.6, "the sides are {alike} alike");
        assert!((l2 / r2).log10().abs() < 0.5, "{l2} left, {r2} right");
        // Deeper down the drone has grown.
        let deep = hush(bank(), 30.0, 11);
        let deeper = analysis::loudness_mean_stereo(&deep[2 * dsp::samples(1.0)..]);
        assert!(deeper > loud + 0.5, "{deeper} dB deep, {loud} at the top");
    }

    #[test]
    fn every_bed_is_trimmed_to_its_tier() {
        for &id in &LoopId::ALL {
            let clips = bank().beds(id);
            assert_eq!(clips.len(), id.variants(), "{id:?}");
            for (v, clip) in clips.iter().enumerate() {
                assert_eq!(clip.rate(), LOOP_RATE);
                let full: Vec<f32> = clip.samples().iter().flat_map(|&x| [x, x]).collect();
                let at_master = analysis::loudness_mean(&full)
                    + analysis::db(bank().bed_trim(id, v) * engine::audio::MASTER);
                // Measured over its first seconds, so the whole of a long
                // one may stand a little off.
                assert!(
                    (at_master - MID_LOUDNESS).abs() < 1.5,
                    "{}_{}: {at_master} dB",
                    id.name(),
                    v + 1
                );
                // Every bed lies under the footsteps, a torch or a portal at
                // arm's length alone coming up to them.
                assert!(ambience::bed_tier(id) <= tier(SoundId::Footstep) + 2.5);
            }
        }
        assert_eq!(bed_trim_for(&[0.0; 100]), 0.0);
    }

    #[test]
    fn a_smash_plays_louder_than_a_knock() {
        // At the master, as heard from close by: the mean over the
        // variants, so no one variant decides it.
        let master = |id: SoundId| {
            let n = id.variants();
            (0..n)
                .map(|v| {
                    let clip = &bank().variants(id)[v];
                    analysis::loudness(clip.samples())
                        + analysis::db(bank().play_gain(id, v) * engine::audio::MASTER)
                })
                .sum::<f32>()
                / n as f32
        };
        let knock = master(SoundId::WoodKnock);
        for id in [SoundId::WoodSmash, SoundId::ClaySmash] {
            assert!(master(id) > knock + 2.0, "{id:?}: {} {knock}", master(id));
            // About where a blow on a body sits.
            let hits = [SoundId::HitBone, SoundId::HitFlesh, SoundId::HitArmour];
            let hit = hits.iter().map(|&h| master(h)).sum::<f32>() / 3.0;
            assert!(
                (master(id) - hit).abs() < 4.0,
                "{id:?}: {} {hit}",
                master(id)
            );
        }
    }

    #[test]
    fn every_clip_is_trimmed_to_its_tier_or_its_crest() {
        let master = engine::audio::MASTER;
        for &id in &SoundId::ALL {
            for (v, clip) in bank().variants(id).iter().enumerate() {
                let g = analysis::db(bank().play_gain(id, v) * master);
                let loud = analysis::loudness(clip.samples()) + g;
                let peak = analysis::db(dsp::peak(clip.samples())) + g;
                let want = MID_LOUDNESS + tier(id);
                let capped = (peak - (want + MAX_CREST)).abs() < 0.05;
                assert!(
                    (loud - want).abs() < 0.05 || (capped && loud < want),
                    "{}_{}: {loud} dB, peak {peak} dB, want {want} dB",
                    id.name(),
                    v + 1
                );
            }
        }
        // Silence gets no gain at all.
        assert_eq!(trim_for(&[0.0; 100]), 0.0);
    }
}
