//! Every sound in the game, each a recipe rendered from layers: a short
//! transient crack, a modelled body (struck bone, wood, metal and glass are
//! banks of decaying modes; strings are plucked; air is swept noise; magic is
//! FM and moving noise), and a filtered-noise tail. Heavy hits get a sine
//! falling from about 120 Hz to 45 Hz under them. Each sound has several
//! variants from different seeds; the dice also nudge pitches, timings and
//! balances, so no two variants are alike.

use super::dsp::{
    Dice, Layers, Partial, Shape, ad, band, bubble, bump, crack, filter, finish, fm, glide, modal,
    noise, pluck, samples, saturate, shape, strike, sweep, time, wander,
};

/// A sound the game can play.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SoundId {
    /// The player's swing with a quick weapon.
    SwingLight,
    /// The player's swing with a mace or a great axe.
    SwingHeavy,
    /// A swing that met nothing: the follow-through.
    Miss,
    /// A blow landing on a skeleton.
    HitBone,
    /// A blow landing on a ghoul.
    HitFlesh,
    /// A blow landing on a brute's or a lord's armour.
    HitArmour,
    /// The low end under a heavy blow.
    Thump,
    BowDraw,
    BowRelease,
    /// An arrow striking a body (played with the body's own hit).
    ArrowImpact,
    /// An arrow striking stone and clattering down.
    ArrowWall,
    /// Gathering a spell.
    Cast,
    /// A bolt leaving the hand.
    BoltRelease,
    /// A bolt bursting where it lands.
    BoltBurst,
    /// A cast with no mana behind it.
    Fizzle,
    NoticeSkeleton,
    NoticeGhoul,
    NoticeBrute,
    NoticeLord,
    /// A skeleton drawing back to strike.
    TellSkeleton,
    /// A ghoul drawing back to strike.
    TellGhoul,
    /// A brute or a lord drawing back to strike.
    TellHeavy,
    DeathSkeleton,
    DeathGhoul,
    DeathBrute,
    DeathLord,
    PlayerHurt,
    PlayerDeath,
    /// Drinking a potion.
    Drink,
    ChestOpen,
    /// Taking an item from the floor.
    PickUp,
    Footstep,
    /// Going down the stairs.
    Stairs,
    /// A secret door grinding open.
    SecretDoor,
    /// Something that cannot be done: the way down sealed, the pack full.
    Deny,
    /// A blow taken on the player's raised weapon or shield.
    Block,
    /// A blow parried: a bright, sharp ring of steel turning steel.
    Parry,
    /// The player's guard beaten down.
    GuardBreak,
}

impl SoundId {
    pub const ALL: [SoundId; 38] = [
        SoundId::SwingLight,
        SoundId::SwingHeavy,
        SoundId::Miss,
        SoundId::HitBone,
        SoundId::HitFlesh,
        SoundId::HitArmour,
        SoundId::Thump,
        SoundId::BowDraw,
        SoundId::BowRelease,
        SoundId::ArrowImpact,
        SoundId::ArrowWall,
        SoundId::Cast,
        SoundId::BoltRelease,
        SoundId::BoltBurst,
        SoundId::Fizzle,
        SoundId::NoticeSkeleton,
        SoundId::NoticeGhoul,
        SoundId::NoticeBrute,
        SoundId::NoticeLord,
        SoundId::TellSkeleton,
        SoundId::TellGhoul,
        SoundId::TellHeavy,
        SoundId::DeathSkeleton,
        SoundId::DeathGhoul,
        SoundId::DeathBrute,
        SoundId::DeathLord,
        SoundId::PlayerHurt,
        SoundId::PlayerDeath,
        SoundId::Drink,
        SoundId::ChestOpen,
        SoundId::PickUp,
        SoundId::Footstep,
        SoundId::Stairs,
        SoundId::SecretDoor,
        SoundId::Deny,
        SoundId::Block,
        SoundId::Parry,
        SoundId::GuardBreak,
    ];

    /// Its position in [`SoundId::ALL`].
    pub fn index(self) -> usize {
        self as usize
    }

    /// A file-friendly name.
    pub fn name(self) -> &'static str {
        match self {
            SoundId::SwingLight => "swing_light",
            SoundId::SwingHeavy => "swing_heavy",
            SoundId::Miss => "miss",
            SoundId::HitBone => "hit_bone",
            SoundId::HitFlesh => "hit_flesh",
            SoundId::HitArmour => "hit_armour",
            SoundId::Thump => "thump",
            SoundId::BowDraw => "bow_draw",
            SoundId::BowRelease => "bow_release",
            SoundId::ArrowImpact => "arrow_impact",
            SoundId::ArrowWall => "arrow_wall",
            SoundId::Cast => "cast",
            SoundId::BoltRelease => "bolt_release",
            SoundId::BoltBurst => "bolt_burst",
            SoundId::Fizzle => "fizzle",
            SoundId::NoticeSkeleton => "notice_skeleton",
            SoundId::NoticeGhoul => "notice_ghoul",
            SoundId::NoticeBrute => "notice_brute",
            SoundId::NoticeLord => "notice_lord",
            SoundId::TellSkeleton => "tell_skeleton",
            SoundId::TellGhoul => "tell_ghoul",
            SoundId::TellHeavy => "tell_heavy",
            SoundId::DeathSkeleton => "death_skeleton",
            SoundId::DeathGhoul => "death_ghoul",
            SoundId::DeathBrute => "death_brute",
            SoundId::DeathLord => "death_lord",
            SoundId::PlayerHurt => "player_hurt",
            SoundId::PlayerDeath => "player_death",
            SoundId::Drink => "drink",
            SoundId::ChestOpen => "chest_open",
            SoundId::PickUp => "pick_up",
            SoundId::Footstep => "footstep",
            SoundId::Stairs => "stairs",
            SoundId::SecretDoor => "secret_door",
            SoundId::Deny => "deny",
            SoundId::Block => "block",
            SoundId::Parry => "parry",
            SoundId::GuardBreak => "guard_break",
        }
    }

    /// How many variants are rendered.
    pub fn variants(self) -> usize {
        match self {
            SoundId::Footstep => 6,
            SoundId::NoticeLord | SoundId::DeathLord | SoundId::PlayerDeath => 4,
            _ => 5,
        }
    }

    /// The peak each variant is scaled to: the loud and the quiet are
    /// balanced here, before any playback gain.
    fn level(self) -> f32 {
        match self {
            SoundId::HitArmour
            | SoundId::BoltBurst
            | SoundId::DeathBrute
            | SoundId::DeathLord
            | SoundId::GuardBreak => 0.92,
            SoundId::Parry => 0.9,
            SoundId::HitBone
            | SoundId::HitFlesh
            | SoundId::Thump
            | SoundId::ArrowImpact
            | SoundId::DeathSkeleton
            | SoundId::DeathGhoul
            | SoundId::PlayerHurt
            | SoundId::PlayerDeath
            | SoundId::NoticeLord
            | SoundId::Block => 0.88,
            SoundId::SwingLight | SoundId::SwingHeavy | SoundId::BowRelease => 0.75,
            SoundId::NoticeSkeleton | SoundId::NoticeBrute | SoundId::SecretDoor => 0.8,
            SoundId::NoticeGhoul | SoundId::ArrowWall | SoundId::ChestOpen => 0.72,
            SoundId::Cast | SoundId::BoltRelease | SoundId::TellHeavy | SoundId::Drink => 0.65,
            SoundId::TellSkeleton | SoundId::TellGhoul | SoundId::Stairs => 0.6,
            SoundId::Miss | SoundId::Fizzle | SoundId::Deny | SoundId::Footstep => 0.5,
            SoundId::BowDraw | SoundId::PickUp => 0.45,
        }
    }

    /// The seed of one variant.
    fn seed(self, variant: usize) -> u64 {
        (self.index() as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ (variant as u64 + 1)
    }

    /// Renders variant `variant`, finished and ready to play at
    /// [`super::dsp::RATE`].
    pub fn render(self, variant: usize) -> Vec<f32> {
        let d = &mut Dice::new(self.seed(variant));
        let raw = match self {
            SoundId::SwingLight => swing_light(d),
            SoundId::SwingHeavy => swing_heavy(d),
            SoundId::Miss => miss(d),
            SoundId::HitBone => hit_bone(d),
            SoundId::HitFlesh => hit_flesh(d),
            SoundId::HitArmour => hit_armour(d),
            SoundId::Thump => thump(d),
            SoundId::BowDraw => bow_draw(d),
            SoundId::BowRelease => bow_release(d),
            SoundId::ArrowImpact => arrow_impact(d),
            SoundId::ArrowWall => arrow_wall(d),
            SoundId::Cast => cast(d),
            SoundId::BoltRelease => bolt_release(d),
            SoundId::BoltBurst => bolt_burst(d),
            SoundId::Fizzle => fizzle(d),
            SoundId::NoticeSkeleton => notice_skeleton(d),
            SoundId::NoticeGhoul => notice_ghoul(d),
            SoundId::NoticeBrute => notice_brute(d),
            SoundId::NoticeLord => notice_lord(d),
            SoundId::TellSkeleton => tell_skeleton(d),
            SoundId::TellGhoul => tell_ghoul(d),
            SoundId::TellHeavy => tell_heavy(d),
            SoundId::DeathSkeleton => death_skeleton(d),
            SoundId::DeathGhoul => death_ghoul(d),
            SoundId::DeathBrute => death_brute(d),
            SoundId::DeathLord => death_lord(d),
            SoundId::PlayerHurt => player_hurt(d),
            SoundId::PlayerDeath => player_death(d),
            SoundId::Drink => drink(d),
            SoundId::ChestOpen => chest_open(d),
            SoundId::PickUp => pick_up(d),
            SoundId::Footstep => footstep(d),
            SoundId::Stairs => stairs(d),
            SoundId::SecretDoor => secret_door(d),
            SoundId::Deny => deny(d),
            SoundId::Block => block(d),
            SoundId::Parry => parry(d),
            SoundId::GuardBreak => guard_break(d),
        };
        finish(raw, self.level())
    }
}

// ----- materials -------------------------------------------------------------

/// Ratios of a free bar's first modes: bone, a shaft, a small stick.
const BAR: [f32; 4] = [1.0, 2.756, 5.404, 8.933];
/// Ratios of a thick plate's modes: armour, a shield, iron. The upper ones
/// are faint and short, the ting on top of a clang.
const PLATE: [f32; 17] = [
    1.0, 1.59, 2.14, 2.30, 2.65, 2.92, 3.16, 3.50, 4.15, 4.56, 5.20, 5.85, 6.48, 7.25, 8.13, 9.07,
    10.2,
];
/// Ratios of a heavy bell's partials, hum first: the lord's iron.
const BELL: [f32; 10] = [
    0.5, 1.0, 1.183, 1.506, 2.0, 2.514, 2.662, 3.011, 4.166, 5.433,
];
/// Ratios of a wooden board's modes: a chest, a bow's limb.
const WOOD: [f32; 4] = [1.0, 2.32, 4.25, 6.63];

/// A small piece of bone struck: dry, bright, gone in tens of milliseconds.
fn bone(d: &mut Dice, freq: f32, t60: f32) -> Vec<f32> {
    let partials: Vec<Partial> = BAR
        .iter()
        .enumerate()
        .map(|(i, &r)| {
            let k = i as f32;
            (
                freq * r * d.vary(1.0, 0.03),
                t60 * 0.65f32.powf(k) * d.vary(1.0, 0.2),
                0.55f32.powf(k) * d.vary(1.0, 0.25),
            )
        })
        .collect();
    let hit = strike(d, 0.0009, 8000.0);
    modal(&hit, &partials, t60 * 1.4 + 0.01)
}

/// A hollow knock: a skull, a ribcage, a wooden lid.
fn knock(d: &mut Dice, freq: f32, t60: f32, width: f32, bright: f32) -> Vec<f32> {
    let partials: Vec<Partial> = WOOD
        .iter()
        .enumerate()
        .map(|(i, &r)| {
            let k = i as f32;
            (
                freq * r * d.vary(1.0, 0.04),
                t60 * 0.6f32.powf(k) * d.vary(1.0, 0.2),
                0.6f32.powf(k) * d.vary(1.0, 0.25),
            )
        })
        .collect();
    let hit = strike(d, width, bright);
    modal(&hit, &partials, t60 * 1.4 + 0.02)
}

/// Struck metal: a plate's inharmonic modes, each doubled with a slight
/// detune so it shimmers and beats. `damp` above 1 dulls the top.
fn metal(d: &mut Dice, freq: f32, t60: f32, damp: f32, width: f32) -> Vec<f32> {
    let mut partials = Vec::new();
    for &r in &PLATE {
        let f = freq * r * d.vary(1.0, 0.025);
        let t = t60 * r.powf(-0.6 * damp) * d.vary(1.0, 0.25);
        let a = r.powf(-0.7 * damp) * d.range(0.45, 1.0);
        partials.push((f, t, a));
        partials.push((f * d.range(1.002, 1.006), t * 0.9, a * 0.6));
    }
    let hit = strike(d, width, 10_000.0);
    modal(&hit, &partials, t60 * 1.3 + 0.02)
}

/// A bell-like strike of heavy iron: long, low, with a hum under it.
fn bell(d: &mut Dice, freq: f32, t60: f32) -> Vec<f32> {
    let amps = [0.7, 0.8, 0.6, 0.35, 0.55, 0.25, 0.2, 0.18, 0.12, 0.08];
    let mut partials = Vec::new();
    for (i, &r) in BELL.iter().enumerate() {
        let f = freq * r * d.vary(1.0, 0.01);
        let t = t60 * (1.0 - 0.09 * i as f32).max(0.12) * d.vary(1.0, 0.1);
        partials.push((f, t, amps[i]));
        partials.push((f * d.range(1.001, 1.004), t, amps[i] * 0.5));
    }
    let hit = strike(d, 0.003, 4000.0);
    modal(&hit, &partials, t60 + 0.1)
}

/// Air moved fast: noise through a band-pass that rises and falls with the
/// speed of what moves it, peaking at `peak` seconds.
fn whoosh(d: &mut Dice, seconds: f32, peak: f32, end: f32, lo: f32, hi: f32, q: f32) -> Vec<f32> {
    let raw = noise(d, samples(seconds));
    let speed = |t: f32| bump(t, 0.0, peak, end);
    let mut out = sweep(&raw, Shape::BandPass, |t| lo + (hi - lo) * speed(t), |_| q);
    shape(&mut out, |t| speed(t).powf(1.6));
    out
}

/// A low thud: a sine falling in pitch, saturated for weight.
fn thud(d: &mut Dice, f0: f32, f1: f32, tau: f32) -> Vec<f32> {
    let f0 = d.vary(f0, 0.06);
    let f1 = d.vary(f1, 0.05);
    let mut out = glide(tau * 4.0 + 0.05, f0, f1, tau * 0.6, |t| ad(t, 0.0025, tau));
    saturate(&mut out, 2.0);
    out
}

/// Crackle: sparse clicks at `density(t)` per second, through a band.
fn grit(d: &mut Dice, seconds: f32, density: impl Fn(f32) -> f32, lo: f32, hi: f32) -> Vec<f32> {
    let raw: Vec<f32> = (0..samples(seconds))
        .map(|i| {
            if d.chance(density(time(i)) / super::dsp::SR) {
                d.range(0.3, 1.0) * if d.chance(0.5) { 1.0 } else { -1.0 }
            } else {
                0.0
            }
        })
        .collect();
    band(&raw, lo, hi)
}

/// Stick-slip friction: a creak or a groan. Pulses at a rate gliding from
/// `rate0` to `rate1` per second, ringing the given resonances.
fn creak(
    d: &mut Dice,
    seconds: f32,
    rate0: f32,
    rate1: f32,
    resonances: &[(f32, f32)],
) -> Vec<f32> {
    let n = samples(seconds);
    let mut phase = 0.0f32;
    let jitter = wander(d, seconds, 0.02);
    let mut pulses = vec![0.0; n];
    for (i, p) in pulses.iter_mut().enumerate() {
        let t = time(i) / seconds;
        let rate = rate0 + (rate1 - rate0) * t;
        phase += rate * (1.0 + 0.25 * jitter[i]) / super::dsp::SR;
        if phase >= 1.0 {
            phase -= 1.0;
            *p = d.range(0.5, 1.0);
        }
    }
    let mut out = vec![0.0; n];
    for &(f, q) in resonances {
        let rung = filter(&pulses, Shape::BandPass, d.vary(f, 0.04), q);
        for (o, x) in out.iter_mut().zip(rung) {
            *o += x;
        }
    }
    out
}

/// Small metal bits shaken: mail, chain, buckles. `count` tiny strikes
/// spread between `from` and `to` seconds.
fn jingle(d: &mut Dice, count: u32, from: f32, to: f32, gain: f32) -> Vec<f32> {
    let mut l = Layers::new();
    for _ in 0..count {
        let f = d.range(2400.0, 6200.0);
        let partials = [
            (f, d.range(0.03, 0.08), 1.0),
            (f * d.range(1.4, 2.2), d.range(0.02, 0.05), 0.5),
        ];
        let hit = strike(d, 0.0004, 12_000.0);
        let grain = modal(&hit, &partials, 0.1);
        let at = d.range(from, to);
        l.add(&grain, at, gain * d.range(0.3, 1.0));
    }
    l.buf
}

/// Breath: noise in a band, with a little movement in it. No voice.
fn breath(d: &mut Dice, seconds: f32, lo: f32, hi: f32, env: impl Fn(f32) -> f32) -> Vec<f32> {
    let raw = band(&noise(d, samples(seconds)), lo, hi);
    let drift = wander(d, seconds, 0.04);
    raw.iter()
        .enumerate()
        .map(|(i, x)| x * env(time(i)) * (0.8 + 0.2 * drift[i]))
        .collect()
}

// ----- the player's weapons ----------------------------------------------------

fn swing_light(d: &mut Dice) -> Vec<f32> {
    let peak = d.vary(0.11, 0.1);
    let end = peak + d.vary(0.17, 0.1);
    let mut l = Layers::new();
    let (top, edge_top) = (d.vary(2000.0, 0.1), d.vary(4200.0, 0.1));
    let body = whoosh(d, end + 0.02, peak, end, 350.0, top, 1.3);
    // The blade's edge sings a little at the fastest point.
    let edge = whoosh(d, end + 0.02, peak, end, 900.0, edge_top, 6.0);
    let mut air = filter(&noise(d, samples(end)), Shape::LowPass, 420.0, 0.7);
    shape(&mut air, |t| bump(t, 0.0, peak, end).powi(2));
    l.add(&body, 0.0, 1.0)
        .add(&edge, 0.0, 0.22)
        .add(&air, 0.0, 0.45);
    l.buf
}

fn swing_heavy(d: &mut Dice) -> Vec<f32> {
    let peak = d.vary(0.26, 0.08);
    let end = peak + d.vary(0.3, 0.1);
    let mut l = Layers::new();
    let top = d.vary(1500.0, 0.1);
    let body = whoosh(d, end + 0.02, peak, end, 200.0, top, 1.0);
    let mut rumble = filter(&noise(d, samples(end)), Shape::LowPass, 260.0, 0.8);
    shape(&mut rumble, |t| bump(t, 0.0, peak, end).powi(2));
    // The weight of air pushed aside.
    let push = glide(end, 70.0, 95.0, 0.2, |t| bump(t, 0.0, peak, end).powi(2));
    l.add(&body, 0.0, 1.0)
        .add(&rumble, 0.0, 0.6)
        .add(&push, 0.0, 0.3);
    l.buf
}

fn miss(d: &mut Dice) -> Vec<f32> {
    let raw = noise(d, samples(0.34));
    let top = d.vary(1800.0, 0.15);
    let mut tail = sweep(
        &raw,
        Shape::BandPass,
        |t| 300.0 + top * (-t / 0.12).exp(),
        |_| 1.4,
    );
    shape(&mut tail, |t| ad(t, 0.012, 0.09));
    let mut l = Layers::new();
    l.add(&tail, 0.0, 1.0);
    // Cloth flapping as the arm comes through.
    for k in 0..2 {
        let mut flap = filter(&noise(d, samples(0.05)), Shape::LowPass, 1200.0, 0.7);
        shape(&mut flap, |t| ad(t, 0.002, 0.012));
        l.add(&flap, 0.02 + 0.05 * k as f32 + d.range(0.0, 0.02), 0.3);
    }
    l.buf
}

// ----- hits ----------------------------------------------------------------------

fn hit_bone(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&crack(d, 0.012, 0.0018, 1800.0, 12_000.0), 0.0, 0.8);
    let f = d.vary(720.0, 0.12);
    l.add(&bone(d, f, 0.075), 0.0, 1.0);
    // The hollow of a skull or a ribcage.
    let f = d.vary(280.0, 0.1);
    l.add(&knock(d, f, 0.09, 0.003, 2500.0), 0.0, 0.6);
    // Loose bones rattling after the blow.
    let rattles = d.int(3, 5);
    for k in 0..rattles {
        let f = d.range(1200.0, 2600.0);
        let at = d.range(0.02, 0.14);
        let click = bone(d, f, 0.03);
        l.add(&click, at, 0.3 * 0.8f32.powi(k as i32));
    }
    let tail = breath(d, 0.15, 1500.0, 5000.0, |t| ad(t, 0.001, 0.035));
    l.add(&tail, 0.0, 0.2);
    l.buf
}

fn hit_flesh(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&crack(d, 0.008, 0.002, 500.0, 5000.0), 0.0, 0.9);
    l.add(&thud(d, 170.0, 65.0, 0.045), 0.0, 0.7);
    // The wet of it: a resonant band falling fast, and a few bubbles.
    let top = d.vary(1100.0, 0.15);
    let raw = noise(d, samples(0.2));
    let mut squelch = sweep(
        &raw,
        Shape::BandPass,
        |t| 350.0 + top * (-t / 0.05).exp(),
        |_| 5.0,
    );
    let wet = wander(d, 0.2, 0.015);
    for (i, x) in squelch.iter_mut().enumerate() {
        *x *= ad(time(i), 0.004, 0.05) * (0.6 + 0.4 * wet[i]);
    }
    l.add(&squelch, 0.002, 0.8);
    for _ in 0..d.int(2, 3) {
        let b = bubble(d.range(350.0, 800.0), 0.06, d.range(2.0, 5.0), 0.02);
        let at = d.range(0.01, 0.08);
        l.add(&b, at, 0.25);
    }
    let tail = breath(d, 0.25, 80.0, 900.0, |t| ad(t, 0.002, 0.07));
    l.add(&tail, 0.0, 0.35);
    l.buf
}

fn hit_armour(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&crack(d, 0.01, 0.0015, 2500.0, 14_000.0), 0.0, 0.8);
    let f = d.vary(440.0, 0.1);
    l.add(&metal(d, f, 0.6, 0.8, 0.0015), 0.0, 1.0);
    l.add(&thud(d, 120.0, 45.0, 0.08), 0.0, 0.45);
    // A loose piece of the armour clanking a beat later.
    let f = f * d.range(1.5, 1.9);
    let at = d.range(0.03, 0.06);
    l.add(&metal(d, f, 0.15, 1.4, 0.001), at, 0.3);
    let tail = breath(d, 0.3, 2500.0, 7000.0, |t| ad(t, 0.001, 0.08));
    l.add(&tail, 0.0, 0.25);
    l.buf
}

fn thump(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&thud(d, 120.0, 45.0, 0.12), 0.0, 1.0);
    let click = filter(
        &crack(d, 0.015, 0.004, 30.0, 20_000.0),
        Shape::LowPass,
        300.0,
        0.7,
    );
    l.add(&click, 0.0, 0.35);
    l.buf
}

// ----- the bow ---------------------------------------------------------------------

fn bow_draw(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let (from, to) = (d.range(25.0, 35.0), d.range(80.0, 100.0));
    let res = [(420.0, 9.0), (1050.0, 10.0), (2300.0, 12.0)];
    let mut c = creak(d, 0.38, from, to, &res);
    shape(&mut c, |t| bump(t, 0.0, 0.25, 0.38));
    l.add(&c, 0.0, 0.7);
    let rub = breath(d, 0.38, 300.0, 2000.0, |t| bump(t, 0.0, 0.2, 0.38));
    l.add(&rub, 0.0, 0.3);
    l.buf
}

fn bow_release(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(118.0, 0.05);
    l.add(&pluck(d, f, 0.45, 0.4, 0.32), 0.0, 1.0);
    l.add(&crack(d, 0.006, 0.0012, 1200.0, 9000.0), 0.0, 0.4);
    let raw = noise(d, samples(0.06));
    let mut thwip = sweep(
        &raw,
        Shape::BandPass,
        |t| 1200.0 + 2300.0 * (t / 0.06),
        |_| 2.0,
    );
    shape(&mut thwip, |t| bump(t, 0.0, 0.012, 0.06));
    l.add(&thwip, 0.004, 0.35);
    let f = d.vary(210.0, 0.08);
    l.add(&knock(d, f, 0.06, 0.002, 3000.0), 0.0, 0.45);
    l.buf
}

fn arrow_impact(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&crack(d, 0.008, 0.0012, 2000.0, 12_000.0), 0.0, 0.9);
    let f = d.vary(1150.0, 0.1);
    l.add(&bone(d, f, 0.05), 0.0, 0.9);
    // The shaft quivering where it stuck.
    let rate = d.range(30.0, 40.0);
    let quiver = glide(0.18, 185.0, 175.0, 0.1, |t| {
        ad(t, 0.002, 0.05) * (0.5 + 0.5 * (std::f32::consts::TAU * rate * t).sin())
    });
    l.add(&quiver, 0.0, 0.12);
    l.add(&thud(d, 220.0, 110.0, 0.025), 0.0, 0.35);
    l.buf
}

fn arrow_wall(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&crack(d, 0.006, 0.001, 2500.0, 14_000.0), 0.0, 0.8);
    let f = d.vary(2300.0, 0.1);
    let stone = modal(
        &strike(d, 0.0006, 12_000.0),
        &[(f, 0.02, 1.0), (f * 1.7, 0.015, 0.6)],
        0.05,
    );
    l.add(&stone, 0.0, 0.4);
    // The shaft bouncing and clattering down.
    let mut at = d.range(0.07, 0.11);
    let mut gain = 0.5;
    for _ in 0..d.int(2, 3) {
        let f = d.range(950.0, 1400.0);
        let click = bone(d, f, 0.04);
        l.add(&click, at, gain);
        at += d.range(0.04, 0.08);
        gain *= 0.6;
    }
    let skitter = grit(d, 0.25, |t| 400.0 * (-t / 0.08).exp(), 2500.0, 8000.0);
    l.add(&skitter, at - 0.05, 0.12);
    l.buf
}

// ----- magic -------------------------------------------------------------------------

/// Seconds a cast takes to gather before it is let go.
const GATHER: f32 = 0.3;

fn cast(d: &mut Dice) -> Vec<f32> {
    let seconds = GATHER + 0.14;
    let swell = |t: f32| {
        if t < GATHER {
            (t / GATHER).powi(2)
        } else {
            (-(t - GATHER) / 0.04).exp()
        }
    };
    let mut l = Layers::new();
    let raw = noise(d, samples(seconds));
    let mut rush = sweep(
        &raw,
        Shape::BandPass,
        |t| (300.0 * (1.0 + 8.0 * (t / GATHER).powi(2))).min(4000.0),
        |_| 3.0,
    );
    shape(&mut rush, swell);
    l.add(&rush, 0.0, 0.6);
    let (lo, hi) = (d.vary(180.0, 0.08), d.vary(520.0, 0.08));
    let ratio = d.range(1.99, 2.02);
    let tone = fm(
        seconds,
        |t| lo + (hi - lo) * (t / GATHER).min(1.0),
        ratio,
        |t| 0.5 + 3.0 * (t / GATHER).min(1.0),
        swell,
    );
    l.add(&tone, 0.0, 0.5);
    // Sparks gathering faster as the spell builds.
    for _ in 0..d.int(22, 34) {
        let u: f32 = d.range(0.0, 1.0);
        let at = GATHER * u.sqrt();
        let f = d.range(2500.0, 7000.0);
        let spark = glide(0.02, f, f * 1.05, 0.01, |t| ad(t, 0.001, 0.004));
        l.add(&spark, at, 0.25 * (0.3 + 0.7 * u));
    }
    let hum = glide(seconds, 55.0, 80.0, 0.2, swell);
    l.add(&hum, 0.0, 0.2);
    l.buf
}

fn bolt_release(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let top = d.vary(900.0, 0.1);
    let zap = fm(
        0.35,
        |t| 250.0 + (top - 250.0) * (-t / 0.06).exp(),
        1.41,
        |t| 0.5 + 5.5 * (-t / 0.05).exp(),
        |t| ad(t, 0.002, 0.08),
    );
    l.add(&zap, 0.0, 0.7);
    let raw = noise(d, samples(0.25));
    let mut rush = sweep(
        &raw,
        Shape::BandPass,
        |t| 800.0 + 2200.0 * (-t / 0.06).exp(),
        |_| 1.5,
    );
    shape(&mut rush, |t| bump(t, 0.0, 0.03, 0.25));
    l.add(&rush, 0.0, 0.5);
    l.add(&thud(d, 90.0, 50.0, 0.05), 0.0, 0.4);
    l.buf
}

fn bolt_burst(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&crack(d, 0.012, 0.002, 1200.0, 12_000.0), 0.0, 0.8);
    let top = d.vary(700.0, 0.1);
    let ratio = d.range(1.7, 1.76);
    let zap = fm(
        0.5,
        |t| 110.0 + (top - 110.0) * (-t / 0.08).exp(),
        ratio,
        |t| 0.3 + 8.7 * (-t / 0.12).exp(),
        |t| ad(t, 0.001, 0.12),
    );
    l.add(&zap, 0.0, 0.75);
    l.add(&thud(d, 120.0, 42.0, 0.18), 0.0, 0.6);
    let raw = noise(d, samples(1.0));
    let mut roar = sweep(
        &raw,
        Shape::LowPass,
        |t| 350.0 + 7000.0 * (-t / 0.12).exp(),
        |_| 0.8,
    );
    shape(&mut roar, |t| ad(t, 0.002, 0.22));
    l.add(&roar, 0.0, 0.7);
    let mut embers = grit(d, 1.0, |t| 20.0 + 300.0 * (-t / 0.3).exp(), 2500.0, 9000.0);
    shape(&mut embers, |t| (-t / 0.35).exp());
    l.add(&embers, 0.02, 0.4);
    l.buf
}

fn fizzle(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let choke = fm(
        0.12,
        |t| 300.0 + 1200.0 * t,
        2.0,
        |_| 2.0,
        |t| ad(t, 0.003, 0.03),
    );
    l.add(&choke, 0.0, 0.4);
    let bursts = d.int(5, 8);
    for k in 0..bursts {
        let len = d.range(0.008, 0.02);
        let f = d.range(1500.0, 4000.0);
        let mut spit = filter(&noise(d, samples(len)), Shape::BandPass, f, 3.0);
        shape(&mut spit, |t| ad(t, 0.001, len * 0.3));
        let at = d.range(0.02, 0.3);
        l.add(&spit, at, 0.6 * (1.0 - 0.08 * k as f32));
    }
    let puff = breath(d, 0.3, 100.0, 900.0, |t| ad(t, 0.005, 0.07));
    l.add(&puff, 0.0, 0.4);
    l.buf
}

// ----- enemies noticing ------------------------------------------------------------

fn notice_skeleton(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    // The jaw chattering.
    let rate = d.vary(16.0, 0.15);
    let clacks = d.int(6, 9);
    let base = d.vary(950.0, 0.15);
    for k in 0..clacks {
        let u = k as f32 / (clacks - 1) as f32;
        let at = k as f32 / rate * d.vary(1.0, 0.08);
        let f = base * d.vary(1.0, 0.08);
        let click = bone(d, f, 0.035);
        l.add(&click, at, 0.4 + 0.6 * (std::f32::consts::PI * u).sin());
    }
    // Bones shifting about it.
    for _ in 0..d.int(4, 8) {
        let f = d.range(1500.0, 3200.0);
        let at = d.range(0.1, 0.6);
        let click = bone(d, f, 0.025);
        l.add(&click, at, d.range(0.2, 0.4));
    }
    let mut c = creak(d, 0.4, 60.0, 25.0, &[(600.0, 12.0), (1400.0, 12.0)]);
    shape(&mut c, |t| bump(t, 0.0, 0.15, 0.4));
    l.add(&c, 0.0, 0.25);
    l.buf
}

fn notice_ghoul(d: &mut Dice) -> Vec<f32> {
    let seconds = 0.95;
    let env = |t: f32| {
        if t < 0.06 {
            t / 0.06
        } else if t < 0.45 {
            1.0
        } else {
            (-(t - 0.45) / 0.15).exp()
        }
    };
    let mut l = Layers::new();
    // The hiss, rasping as it moves.
    let centre = wander(d, seconds, 0.12);
    let raw = noise(d, samples(seconds));
    let lo = d.vary(2800.0, 0.1);
    let mut hiss = sweep(
        &raw,
        Shape::BandPass,
        |t| lo + 700.0 * (1.0 + centre[samples(t).min(centre.len() - 1)]),
        |_| 2.5,
    );
    let texture = wander(d, seconds, 0.03);
    for (i, x) in hiss.iter_mut().enumerate() {
        *x *= env(time(i)) * (0.75 + 0.25 * texture[i]);
    }
    l.add(&hiss, 0.0, 0.8);
    // A rasp deeper in the throat: noise pulsed at a low rate.
    let pulse = d.range(32.0, 42.0);
    let raw = noise(d, samples(seconds));
    let mut rasp = filter(&raw, Shape::BandPass, d.vary(900.0, 0.1), 4.0);
    let upper = filter(&raw, Shape::BandPass, d.vary(1700.0, 0.1), 5.0);
    for (i, (x, u)) in rasp.iter_mut().zip(upper).enumerate() {
        let t = time(i);
        let beat = (0.5 + 0.5 * (std::f32::consts::TAU * pulse * t).sin()).powi(3);
        *x = (*x + u) * env(t) * beat;
    }
    l.add(&rasp, 0.0, 0.35);
    // Gurgling.
    for _ in 0..d.int(6, 12) {
        let b = bubble(
            d.range(180.0, 520.0),
            0.08,
            d.range(2.0, 6.0),
            d.range(0.015, 0.04),
        );
        let at = d.range(0.05, 0.75);
        l.add(&b, at, d.range(0.35, 0.6));
    }
    let mut murk = filter(&noise(d, samples(seconds)), Shape::LowPass, 350.0, 0.8);
    let swell = wander(d, seconds, 0.05);
    for (i, x) in murk.iter_mut().enumerate() {
        *x *= env(time(i)) * (0.5 + 0.5 * swell[i]).max(0.0);
    }
    l.add(&murk, 0.0, 0.4);
    l.buf
}

fn notice_brute(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(240.0, 0.08);
    l.add(&metal(d, f, 0.7, 1.0, 0.003), 0.0, 0.9);
    let n = d.int(14, 24);
    let chain = jingle(d, n, 0.05, 0.6, 1.0);
    l.add(&chain, 0.0, 0.55);
    // A groan of strained iron: slow stick-slip through plate modes.
    let base = d.vary(150.0, 0.06);
    let res: Vec<(f32, f32)> = PLATE[..4].iter().map(|&r| (base * r, 25.0)).collect();
    let mut groan = creak(d, 1.3, 18.0, 12.0, &res);
    shape(&mut groan, |t| bump(t, 0.1, 0.5, 1.3));
    l.add(&groan, 0.0, 0.5);
    let sub = glide(1.4, 55.0, 48.0, 0.5, |t| bump(t, 0.0, 0.35, 1.3));
    l.add(&sub, 0.0, 0.2);
    l.buf
}

fn notice_lord(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(150.0, 0.05);
    l.add(&bell(d, f, 2.6), 0.0, 1.0);
    // The clang of the strike, high over the toll.
    l.add(&metal(d, f * 3.1, 0.5, 0.9, 0.002), 0.0, 0.6);
    let drone = glide(2.8, 41.0, 41.0, 1.0, |t| bump(t, 0.0, 0.6, 2.8));
    let fifth = glide(2.8, 61.5, 61.5, 1.0, |t| bump(t, 0.0, 0.8, 2.8));
    l.add(&drone, 0.0, 0.15).add(&fifth, 0.0, 0.07);
    let n = d.int(10, 16);
    let chain = jingle(d, n, 0.2, 1.0, 1.0);
    l.add(&chain, 0.0, 0.25);
    let base = d.vary(120.0, 0.06);
    let res: Vec<(f32, f32)> = PLATE[..4].iter().map(|&r| (base * r, 25.0)).collect();
    let mut scrape = creak(d, 1.6, 14.0, 9.0, &res);
    shape(&mut scrape, |t| bump(t, 0.2, 0.8, 1.6));
    l.add(&scrape, 0.0, 0.2);
    l.buf
}

// ----- enemies drawing back to strike ----------------------------------------------

fn tell_skeleton(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let base = d.vary(1000.0, 0.12);
    let snap = d.range(0.05, 0.07);
    for k in 0..d.int(2, 3) {
        let f = base * d.vary(1.0, 0.06);
        let click = bone(d, f, 0.03);
        l.add(&click, k as f32 * snap, 0.8);
    }
    let mut c = creak(
        d,
        0.42,
        40.0,
        80.0,
        &[(700.0, 10.0), (1600.0, 12.0), (2800.0, 12.0)],
    );
    shape(&mut c, |t| bump(t, 0.02, 0.25, 0.42));
    l.add(&c, 0.0, 0.5);
    let raw = noise(d, samples(0.45));
    let mut draw = sweep(
        &raw,
        Shape::BandPass,
        |t| 300.0 + 900.0 * (t / 0.45),
        |_| 1.2,
    );
    shape(&mut draw, |t| bump(t, 0.05, 0.3, 0.45));
    l.add(&draw, 0.0, 0.3);
    l.buf
}

fn tell_ghoul(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let raw = noise(d, samples(0.32));
    let lo = d.vary(1500.0, 0.1);
    let mut hiss = sweep(&raw, Shape::BandPass, |t| lo + 2500.0 * (t / 0.32), |_| 2.0);
    shape(&mut hiss, |t| bump(t, 0.0, 0.22, 0.32));
    l.add(&hiss, 0.0, 0.8);
    for _ in 0..2 {
        let b = bubble(d.range(800.0, 1100.0), 0.04, 3.0, 0.01);
        let at = d.range(0.0, 0.1);
        l.add(&b, at, 0.3);
    }
    l.buf
}

fn tell_heavy(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let base = d.vary(260.0, 0.08);
    let res: Vec<(f32, f32)> = PLATE[..5].iter().map(|&r| (base * r, 20.0)).collect();
    let mut c = creak(d, 0.7, 25.0, 60.0, &res);
    shape(&mut c, |t| bump(t, 0.0, 0.4, 0.7));
    l.add(&c, 0.0, 0.6);
    let raw = noise(d, samples(0.75));
    let mut draw = sweep(
        &raw,
        Shape::BandPass,
        |t| 150.0 + 550.0 * (t / 0.75),
        |_| 1.0,
    );
    shape(&mut draw, |t| bump(t, 0.1, 0.55, 0.75));
    l.add(&draw, 0.0, 0.6);
    let n = d.int(4, 7);
    let chain = jingle(d, n, 0.0, 0.5, 1.0);
    l.add(&chain, 0.0, 0.25);
    l.buf
}

// ----- enemies dying ----------------------------------------------------------------

fn death_skeleton(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(260.0, 0.1);
    l.add(&knock(d, f, 0.1, 0.003, 2500.0), 0.05, 0.7);
    // The frame coming apart: dense at first, thinning as it settles.
    for _ in 0..d.int(14, 24) {
        let u: f32 = d.range(0.0, 1.0);
        let at = 0.05 + 0.9 * u.powf(1.7);
        let f = d.range(600.0, 2600.0);
        let t60 = d.range(0.025, 0.06);
        let click = bone(d, f, t60);
        l.add(&click, at, d.range(0.2, 0.8) * (1.0 - 0.5 * at));
    }
    // The pelvis or the ribcage hitting the floor.
    let at = d.range(0.3, 0.4);
    let f = d.vary(180.0, 0.1);
    l.add(&knock(d, f, 0.12, 0.004, 2000.0), at, 0.6);
    l.add(&thud(d, 110.0, 55.0, 0.06), at, 0.35);
    for _ in 0..d.int(3, 4) {
        let f = d.range(1800.0, 3000.0);
        let at = d.range(0.9, 1.1);
        let click = bone(d, f, 0.02);
        l.add(&click, at, 0.15);
    }
    l.buf
}

fn death_ghoul(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let raw = noise(d, samples(1.0));
    let mut out = sweep(
        &raw,
        Shape::BandPass,
        |t| 350.0 + 850.0 * (-t / 0.4).exp(),
        |_| 3.0,
    );
    let wet = wander(d, 1.0, 0.02);
    for (i, x) in out.iter_mut().enumerate() {
        *x *= ad(time(i), 0.03, 0.35) * (0.6 + 0.4 * wet[i]);
    }
    l.add(&out, 0.0, 0.6);
    for _ in 0..d.int(8, 14) {
        let b = bubble(
            d.range(150.0, 450.0),
            0.1,
            d.range(1.0, 4.0),
            d.range(0.02, 0.05),
        );
        let at = d.range(0.0, 0.7);
        l.add(&b, at, d.range(0.25, 0.45));
    }
    let fall = d.vary(0.38, 0.15);
    l.add(&thud(d, 110.0, 48.0, 0.09), fall, 0.6);
    l.add(&crack(d, 0.008, 0.002, 500.0, 5000.0), fall, 0.4);
    let raw = noise(d, samples(0.2));
    let mut splat = sweep(
        &raw,
        Shape::BandPass,
        |t| 300.0 + 900.0 * (-t / 0.04).exp(),
        |_| 4.0,
    );
    shape(&mut splat, |t| ad(t, 0.003, 0.05));
    l.add(&splat, fall + 0.01, 0.3);
    l.buf
}

fn death_brute(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let mut at = 0.0;
    let mut gain = 1.0;
    for _ in 0..d.int(3, 4) {
        let f = d.range(300.0, 600.0);
        let t60 = d.range(0.4, 0.9);
        let plate = metal(d, f, t60, 1.1, 0.002);
        l.add(&plate, at, gain);
        at += d.range(0.07, 0.18);
        gain *= 0.72;
    }
    l.add(&thud(d, 95.0, 35.0, 0.2), 0.15, 0.6);
    let n = d.int(16, 26);
    let chain = jingle(d, n, 0.0, 0.9, 1.0);
    l.add(&chain, 0.0, 0.35);
    let rumble = breath(d, 1.4, 30.0, 180.0, |t| ad(t, 0.01, 0.35));
    l.add(&rumble, 0.1, 0.2);
    // The helmet rolling to a stop.
    let f = d.vary(380.0, 0.1);
    let mut wobble = metal(d, f, 0.5, 1.5, 0.002);
    let rate = d.range(6.0, 9.0);
    shape(&mut wobble, |t| {
        0.6 + 0.4 * (std::f32::consts::TAU * rate * t).sin()
    });
    let at = d.range(0.9, 1.3);
    l.add(&wobble, at, 0.25);
    l.buf
}

fn death_lord(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(120.0, 0.05);
    l.add(&bell(d, f, 3.2), 0.0, 0.8);
    l.add(&metal(d, f * 3.6, 0.6, 0.9, 0.002), 0.0, 0.6);
    l.add(&thud(d, 85.0, 28.0, 0.4), 0.0, 0.55);
    let mut at = 0.1;
    for _ in 0..3 {
        let f = d.range(200.0, 360.0);
        let t60 = d.range(0.5, 0.9);
        let plate = metal(d, f, t60, 1.0, 0.002);
        l.add(&plate, at, 0.75);
        at += d.range(0.1, 0.25);
    }
    let rumble = breath(d, 3.0, 25.0, 140.0, |t| ad(t, 0.02, 0.9));
    l.add(&rumble, 0.0, 0.2);
    let raw = noise(d, samples(2.6));
    let mut leaving = sweep(
        &raw,
        Shape::BandPass,
        |t| 200.0 + 1800.0 * (-t / 0.8).exp(),
        |_| 2.0,
    );
    shape(&mut leaving, |t| bump(t, 0.0, 0.5, 2.6));
    l.add(&leaving, 0.2, 0.2);
    l.buf
}

// ----- the player ---------------------------------------------------------------------

fn player_hurt(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&crack(d, 0.007, 0.0015, 400.0, 4500.0), 0.0, 0.8);
    l.add(&thud(d, 150.0, 58.0, 0.05), 0.0, 0.8);
    // The wind knocked out: a short, sharp breath.
    let gasp = breath(d, 0.3, 500.0, 3000.0, |t| ad(t, 0.008, 0.09));
    l.add(&gasp, 0.015, 0.6);
    // The thwack of the blow on leather and body.
    let thwack = breath(d, 0.06, 200.0, 1200.0, |t| ad(t, 0.001, 0.025));
    l.add(&thwack, 0.0, 0.6);
    let gear = breath(d, 0.08, 1000.0, 5000.0, |t| ad(t, 0.001, 0.02));
    l.add(&gear, 0.0, 0.2);
    l.buf
}

fn player_death(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&thud(d, 110.0, 40.0, 0.12), 0.0, 1.0);
    l.add(&crack(d, 0.008, 0.002, 500.0, 5000.0), 0.0, 0.5);
    // Falling to the floor.
    let fall = d.vary(0.45, 0.1);
    l.add(&thud(d, 90.0, 40.0, 0.09), fall, 0.7);
    let rustle = breath(d, 0.25, 600.0, 4000.0, |t| ad(t, 0.005, 0.05));
    l.add(&rustle, fall - 0.02, 0.45);
    let n = d.int(4, 7);
    let gear = jingle(d, n, fall, fall + 0.15, 1.0);
    l.add(&gear, 0.0, 0.35);
    // The last breath out.
    let raw = noise(d, samples(1.8));
    let mut last = sweep(
        &raw,
        Shape::LowPass,
        |t| 300.0 + 1500.0 * (-t / 0.5).exp(),
        |_| 0.7,
    );
    shape(&mut last, |t| bump(t, 0.0, 0.2, 1.6));
    l.add(&last, 0.6, 0.6);
    // A heart, slowing.
    let beats = [(1.0, 0.6), (1.75, 0.45), (2.65, 0.3)];
    for (at, gain) in beats {
        let at = d.vary(at, 0.03);
        l.add(&thud(d, 62.0, 40.0, 0.04), at, gain);
        l.add(&thud(d, 58.0, 38.0, 0.035), at + 0.16, gain * 0.6);
    }
    l.buf
}

// ----- things in the world ----------------------------------------------------------

fn drink(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&crack(d, 0.004, 0.0008, 800.0, 6000.0), 0.0, 0.5);
    let f = d.vary(650.0, 0.1);
    let pop = modal(
        &strike(d, 0.001, 5000.0),
        &[(f, 0.03, 1.0), (f * 2.3, 0.02, 0.4)],
        0.05,
    );
    l.add(&pop, 0.0, 0.7);
    let f = d.vary(2100.0, 0.08);
    let glass = modal(
        &strike(d, 0.0006, 9000.0),
        &[(f, 0.35, 1.0), (f * 2.43, 0.25, 0.5), (f * 4.1, 0.18, 0.3)],
        0.4,
    );
    l.add(&glass, 0.0, 0.25);
    let mut at = d.range(0.2, 0.24);
    for _ in 0..3 {
        l.add(&thud(d, 210.0, 120.0, 0.035), at, 0.4);
        let b = bubble(d.range(400.0, 560.0), 0.08, 4.0, 0.025);
        l.add(&b, at + 0.01, 0.35);
        let swallow = breath(d, 0.08, 100.0, 500.0, |t| ad(t, 0.005, 0.02));
        l.add(&swallow, at, 0.2);
        at += d.range(0.22, 0.27);
    }
    let after = breath(d, 0.3, 400.0, 2000.0, |t| bump(t, 0.0, 0.05, 0.3));
    l.add(&after, at + 0.05, 0.15);
    l.buf
}

fn chest_open(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(2400.0, 0.08);
    let latch = modal(
        &strike(d, 0.0005, 12_000.0),
        &[(f, 0.04, 1.0), (f * 2.1, 0.03, 0.6), (f * 3.7, 0.02, 0.3)],
        0.06,
    );
    l.add(&latch, 0.0, 0.7);
    l.add(&crack(d, 0.005, 0.001, 2000.0, 10_000.0), 0.0, 0.4);
    let (from, to) = (d.range(22.0, 30.0), d.range(60.0, 80.0));
    let res = [(380.0, 12.0), (820.0, 12.0), (1650.0, 14.0)];
    let mut hinge = creak(d, 0.45, from, to, &res);
    shape(&mut hinge, |t| bump(t, 0.0, 0.2, 0.45));
    l.add(&hinge, 0.06, 0.8);
    let at = d.vary(0.5, 0.06);
    let f = d.vary(140.0, 0.1);
    l.add(&knock(d, f, 0.14, 0.004, 1500.0), at, 0.6);
    l.add(&thud(d, 110.0, 55.0, 0.07), at, 0.25);
    l.buf
}

fn pick_up(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let raw = band(&noise(d, samples(0.2)), 600.0, 5000.0);
    let crinkle = wander(d, 0.2, 0.012);
    let rustle: Vec<f32> = raw
        .iter()
        .enumerate()
        .map(|(i, x)| x * ad(time(i), 0.004, 0.06) * crinkle[i].abs())
        .collect();
    l.add(&rustle, 0.0, 0.5);
    let f = d.vary(3300.0, 0.12);
    let clink = modal(
        &strike(d, 0.0004, 12_000.0),
        &[(f, 0.09, 1.0), (f * 1.53, 0.07, 0.6), (f * 2.8, 0.05, 0.3)],
        0.12,
    );
    l.add(&clink, d.range(0.03, 0.05), 0.35);
    let pat = breath(d, 0.05, 60.0, 700.0, |t| ad(t, 0.002, 0.02));
    l.add(&pat, 0.06, 0.35);
    l.buf
}

/// One step on stone: heel, scuff, grit, toe.
fn step(d: &mut Dice, weight: f32) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(
        &thud(d, 95.0 * weight.recip().sqrt(), 55.0, 0.025),
        0.0,
        0.35 * weight,
    );
    let scuff = breath(d, 0.06, 200.0, 2500.0, |t| ad(t, 0.002, 0.018));
    l.add(&scuff, 0.0, 0.8);
    let g = grit(d, 0.08, |t| 600.0 * (-t / 0.02).exp(), 3000.0, 9000.0);
    l.add(&g, 0.005, 0.35);
    let toe = breath(d, 0.04, 200.0, 2200.0, |t| ad(t, 0.001, 0.012));
    let at = d.range(0.03, 0.05);
    l.add(&toe, at, 0.45);
    l.buf
}

fn footstep(d: &mut Dice) -> Vec<f32> {
    step(d, 1.0)
}

fn stairs(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let gap = d.range(0.25, 0.29);
    for k in 0..3 {
        let s = step(d, 1.2 + 0.1 * k as f32);
        l.add(&s, k as f32 * gap, 1.0 - 0.2 * k as f32);
    }
    let rustle = breath(d, 0.7, 500.0, 3000.0, |t| bump(t, 0.0, 0.3, 0.7));
    l.add(&rustle, 0.0, 0.15);
    l.buf
}

fn secret_door(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&crack(d, 0.008, 0.0015, 800.0, 8000.0), 0.0, 0.5);
    let f = d.vary(420.0, 0.1);
    l.add(&knock(d, f, 0.05, 0.002, 4000.0), 0.0, 0.5);
    l.add(&thud(d, 100.0, 50.0, 0.06), 0.0, 0.7);
    let raw = noise(d, samples(1.6));
    let low = filter(&raw, Shape::LowPass, 300.0, 0.7);
    let mid = band(&raw, 300.0, 2000.0);
    let judder = wander(d, 1.6, 0.03);
    let grind: Vec<f32> = low
        .iter()
        .zip(&mid)
        .enumerate()
        .map(|(i, (a, b))| {
            (a + b) * bump(time(i), 0.08, 0.5, 1.5) * (0.5 + 0.5 * judder[i]).max(0.0)
        })
        .collect();
    l.add(&grind, 0.0, 0.7);
    let g = grit(d, 1.6, |t| 150.0 * bump(t, 0.1, 0.5, 1.5), 2000.0, 8000.0);
    l.add(&g, 0.0, 0.6);
    let rumble = glide(1.6, 42.0, 42.0, 1.0, |t| bump(t, 0.05, 0.6, 1.6));
    l.add(&rumble, 0.0, 0.2);
    let end = d.vary(1.5, 0.04);
    l.add(&thud(d, 90.0, 45.0, 0.09), end, 0.7);
    let f = d.vary(380.0, 0.1);
    l.add(&knock(d, f, 0.06, 0.003, 3000.0), end, 0.4);
    l.buf
}

fn deny(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    let f = d.vary(160.0, 0.08);
    l.add(&knock(d, f, 0.06, 0.004, 1200.0), 0.0, 1.0);
    let dull = breath(d, 0.05, 40.0, 400.0, |t| ad(t, 0.001, 0.02));
    l.add(&dull, 0.0, 0.4);
    l.buf
}

// ----- the player's guard -------------------------------------------------------------

/// A blow taken on the guard: a hard, short clack of steel on steel (or on a
/// shield's boss), damped at once by the grip, the wood of a haft or a shield
/// knocking under it, and the weight of the blow in the arms.
fn block(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&crack(d, 0.01, 0.0012, 2200.0, 13_000.0), 0.0, 0.85);
    // Held steel rings short: the hand on it kills the ring.
    let f = d.vary(620.0, 0.1);
    l.add(&metal(d, f, 0.22, 1.2, 0.0012), 0.0, 0.9);
    let f = d.vary(210.0, 0.1);
    l.add(&knock(d, f, 0.08, 0.003, 2200.0), 0.0, 0.55);
    l.add(&thud(d, 135.0, 55.0, 0.06), 0.0, 0.6);
    // The edges grinding as the blow is turned.
    let raw = noise(d, samples(0.12));
    let lo = d.vary(2600.0, 0.1);
    let mut grind = sweep(&raw, Shape::BandPass, |t| lo + 1800.0 * (t / 0.12), |_| 4.0);
    shape(&mut grind, |t| ad(t, 0.004, 0.03));
    l.add(&grind, 0.01, 0.25);
    l.buf
}

/// A parry: a bright, clean ring of steel meeting steel at the right moment,
/// left to sing, with a quick scrape of the blades sliding apart. Little low
/// end: it is all edge.
fn parry(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&crack(d, 0.008, 0.0012, 3500.0, 16_000.0), 0.0, 0.75);
    let f = d.vary(1350.0, 0.06);
    l.add(&metal(d, f, 0.9, 0.7, 0.0008), 0.0, 1.0);
    // A second, higher ring a hair later: the other blade.
    let g = f * d.range(1.45, 1.6);
    l.add(&metal(d, g, 0.6, 0.8, 0.0005), d.range(0.004, 0.009), 0.45);
    let raw = noise(d, samples(0.1));
    let mut scrape = sweep(
        &raw,
        Shape::BandPass,
        |t| 3500.0 + 3500.0 * (t / 0.1),
        |_| 6.0,
    );
    shape(&mut scrape, |t| bump(t, 0.0, 0.015, 0.1));
    l.add(&scrape, 0.005, 0.35);
    l.buf
}

/// The guard beaten down: a heavy, dull clang, the weapon knocked aside and
/// rattling, and the blow's weight thudding through.
fn guard_break(d: &mut Dice) -> Vec<f32> {
    let mut l = Layers::new();
    l.add(&crack(d, 0.014, 0.002, 900.0, 9000.0), 0.0, 0.8);
    let f = d.vary(310.0, 0.08);
    l.add(&metal(d, f, 0.45, 1.3, 0.0025), 0.0, 0.85);
    l.add(&thud(d, 115.0, 38.0, 0.16), 0.0, 0.85);
    // The weapon knocked loose in the hand, clattering.
    let mut at = d.range(0.06, 0.09);
    let mut gain = 0.45;
    for _ in 0..d.int(2, 3) {
        let f = d.range(700.0, 1100.0);
        l.add(&metal(d, f, 0.12, 1.5, 0.001), at, gain);
        at += d.range(0.05, 0.09);
        gain *= 0.6;
    }
    let n = d.int(5, 8);
    let gear = jingle(d, n, 0.02, 0.25, 1.0);
    l.add(&gear, 0.0, 0.3);
    l.buf
}
