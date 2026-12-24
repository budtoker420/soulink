//! Resting in the dungeon (spec 4.2a): a short rest once on each floor and
//! a long rest once in each layer.
//!
//! A rest gives back health and mana at once and leaves the character
//! rested for a while: every attribute a share higher (see [`RestDef`]).
//! What a character has used and what is still working on them is in
//! [`Rests`], which they carry ([`crate::items::Character::rests`]) and a
//! save keeps. The rules here are pure; what the keys do and what a rest
//! looks like from inside is [`crate::world::World`]'s side of it, at the
//! foot of this file.

use engine::{InputState, KeyCode};

use crate::{
    combat::{self, Mind},
    items::{Attribute, Attributes},
    run::FLOORS_PER_LAYER,
    sound::{self, Listener},
    world::{Phase, World},
};

/// Seconds a rest key is held before the rest begins: a brush against the
/// key spends nothing.
pub const HOLD_TIME: f32 = 0.8;

/// The two rests.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// Once on each floor.
    Short,
    /// Once in each layer.
    Long,
}

/// What a rest is and does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RestDef {
    /// What the rest is called, e.g. "Short rest".
    pub name: &'static str,
    /// What the character is called after it, e.g. "Rested".
    pub buff: &'static str,
    /// The key held to take it, and what the HUD calls that key.
    pub key: KeyCode,
    pub key_name: &'static str,
    /// How much of maximum health and of maximum mana it gives back at
    /// once, as a share: 1 is all of it. Stamina comes back whole.
    pub recovers: f32,
    /// How much higher every attribute is while its buff lasts, in
    /// hundredths: 10 is a tenth more.
    pub percent: u32,
    /// Seconds its buff lasts, counted in play in the dungeon.
    pub lasts: f32,
    /// Seconds the rest itself takes, the dungeon standing still.
    pub takes: f32,
}

/// The short rest: half of health and mana, and Rested for five minutes.
pub const SHORT: RestDef = RestDef {
    name: "Short rest",
    buff: "Rested",
    key: KeyCode::KeyT,
    key_name: "T",
    recovers: 0.5,
    percent: 10,
    lasts: 300.0,
    takes: 2.4,
};

/// The long rest: all of health and mana, and Well Rested for ten minutes.
pub const LONG: RestDef = RestDef {
    name: "Long rest",
    buff: "Well Rested",
    key: KeyCode::KeyB,
    key_name: "B",
    recovers: 1.0,
    percent: 20,
    lasts: 600.0,
    takes: 4.0,
};

impl Kind {
    pub const ALL: [Kind; 2] = [Kind::Short, Kind::Long];

    pub const fn def(self) -> &'static RestDef {
        match self {
            Kind::Short => &SHORT,
            Kind::Long => &LONG,
        }
    }

    /// 0 for the short rest and 1 for the long: its place in
    /// [`Kind::ALL`] and in anything kept one for each.
    pub const fn index(self) -> usize {
        self as usize
    }
}

/// The layer the floor at `depth` lies in, starting at 1 (as
/// [`crate::run::Run::layer`]).
pub fn layer_of(depth: u32) -> u32 {
    (depth.max(1) - 1) / FLOORS_PER_LAYER + 1
}

/// The rests a character has taken and what is left of them: which floor
/// the last short rest was on and which layer the last long one was in,
/// and how long each buff still has to run. The two buffs run side by side
/// and do not add up: the stronger one counts while it lasts.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rests {
    /// The depth of the floor the last short rest was taken on; 0 if none.
    short_on: u32,
    /// The layer the last long rest was taken in; 0 if none.
    long_in: u32,
    /// Seconds left of each buff, [`Kind::index`] first; 0 when it is off.
    left: [f32; 2],
}

/// What a tick of [`Rests::tick`] changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wore {
    /// The buff that counted before the tick, and no longer does.
    pub off: Kind,
    /// What counts now: the weaker one, if it still has time to run.
    pub now: Option<Kind>,
}

impl Rests {
    /// As a save had them: the floor and the layer last rested on (0 for
    /// none) and the seconds each buff had left, the short rest's first.
    /// Nonsense is none, and no buff has longer than its rest gives.
    pub fn restored(short_on: u32, long_in: u32, left: [f32; 2]) -> Self {
        let clamped = |kind: Kind| {
            let seconds = left[kind.index()];
            if seconds.is_finite() {
                seconds.clamp(0.0, kind.def().lasts)
            } else {
                0.0
            }
        };
        Self {
            short_on,
            long_in,
            left: [clamped(Kind::Short), clamped(Kind::Long)],
        }
    }

    /// The depth of the floor the last short rest was taken on; 0 if none.
    pub fn short_on(&self) -> u32 {
        self.short_on
    }

    /// The layer the last long rest was taken in; 0 if none.
    pub fn long_in(&self) -> u32 {
        self.long_in
    }

    /// Seconds left of `kind`'s buff, whether or not a stronger one is
    /// hiding it; 0 when it is off.
    pub fn left(&self, kind: Kind) -> f32 {
        self.left[kind.index()]
    }

    /// Whether `kind` of rest is still to be had on the floor at `depth`:
    /// no short rest has been taken on that floor, or no long one in its
    /// layer.
    pub fn available(&self, kind: Kind, depth: u32) -> bool {
        match kind {
            Kind::Short => self.short_on != depth.max(1),
            Kind::Long => self.long_in != layer_of(depth),
        }
    }

    /// Takes `kind` of rest on the floor at `depth`: it is used up there,
    /// and its buff starts (or starts again) with its whole time to run.
    pub fn take(&mut self, kind: Kind, depth: u32) {
        match kind {
            Kind::Short => self.short_on = depth.max(1),
            Kind::Long => self.long_in = layer_of(depth),
        }
        self.left[kind.index()] = kind.def().lasts;
    }

    /// The buff that counts, and the seconds it has left: Well Rested
    /// while it lasts, else Rested, else none.
    pub fn buff(&self) -> Option<(Kind, f32)> {
        [Kind::Long, Kind::Short]
            .into_iter()
            .map(|kind| (kind, self.left(kind)))
            .find(|&(_, left)| left > 0.0)
    }

    /// How much higher every attribute is, in hundredths: 0 with no buff.
    pub fn percent(&self) -> u32 {
        self.buff().map_or(0, |(kind, _)| kind.def().percent)
    }

    /// `attributes` as the buff that counts has them: each one above zero
    /// that share higher, to the nearest whole point (a half counts up).
    /// None is ever lowered, and without a buff nothing changes.
    pub fn boosted(&self, attributes: Attributes) -> Attributes {
        let percent = i64::from(self.percent());
        if percent == 0 {
            return attributes;
        }
        let mut out = attributes;
        for a in Attribute::ALL {
            let value = i64::from(attributes.get(a));
            if value > 0 {
                let more = value + (value * percent + 50) / 100;
                out.set(a, more.min(i64::from(i32::MAX)) as i32);
            }
        }
        out
    }

    /// Runs both buffs down by `dt` seconds of play. Returns what wore off,
    /// if the buff that counts is no longer the one it was: the character's
    /// numbers have changed.
    pub fn tick(&mut self, dt: f32) -> Option<Wore> {
        let before = self.buff().map(|(kind, _)| kind);
        for left in &mut self.left {
            *left = (*left - dt.max(0.0)).max(0.0);
        }
        let now = self.buff().map(|(kind, _)| kind);
        match before {
            Some(off) if now != before => Some(Wore { off, now }),
            _ => None,
        }
    }
}

/// What the HUD shows of resting (see [`crate::hud::draw_rest`]).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RestView {
    /// The buff that counts, and the seconds it has left.
    pub buff: Option<(Kind, f32)>,
    /// Whether each rest is still to be had where the player stands,
    /// [`Kind::index`] first. Neither is in [Town].
    pub ready: [bool; 2],
    /// A rest key held down in play: which rest, and how far the hold has
    /// come, 0 to 1.
    pub hold: Option<(Kind, f32)>,
    /// A rest under way: which, and how far through it is, 0 to 1.
    pub resting: Option<(Kind, f32)>,
}

/// Why a rest is refused in [Town].
pub const IN_TOWN: &str = "There is no need to rest in town";
/// Why a second short rest on a floor is refused.
pub const SHORT_TAKEN: &str = "You have rested on this floor already";
/// Why a second long rest in a layer is refused.
pub const LONG_TAKEN: &str = "You have slept in this layer already";
/// Why a rest is refused with something hunting the player, or in plain
/// view near by.
pub const NOT_SAFE: &str = "You cannot rest with enemies about";
/// How near, in tiles, an enemy that has not noticed the player may be
/// in plain view before there is no resting.
pub const WARY: f32 = 7.0;

/// Seconds the eyes take to close as a rest begins, and to open at its end.
pub const EYES_TIME: f32 = 0.6;
/// How bright the dungeon is through closed eyes, 0 (black) to 1.
pub const EYES_SHUT: f32 = 0.06;
/// How far the view sinks as the player sits down to rest, in tiles.
pub const SIT: f32 = 0.38;

/// How far through sitting down the player is `t` seconds into a rest of
/// `kind`: 0 standing, 1 sat with eyes shut. It eases down over
/// [`EYES_TIME`], stays, and eases back up over the last of the rest.
pub fn settled(kind: Kind, t: f32) -> f32 {
    let takes = kind.def().takes;
    let k = (t.min(takes - t) / EYES_TIME).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// How bright the scene is `t` seconds into a rest of `kind`, 0 to 1.
pub fn brightness(kind: Kind, t: f32) -> f32 {
    1.0 - (1.0 - EYES_SHUT) * settled(kind, t)
}

/// What the player is told as they get up from a rest of `kind`.
pub fn rested_notice(kind: Kind) -> String {
    let def = kind.def();
    format!(
        "{}  all attributes {}% higher for {} minutes",
        def.buff,
        def.percent,
        (def.lasts / 60.0).round() as u32
    )
}

/// What the player is told as a buff wears off.
pub fn wore_notice(wore: Wore) -> String {
    match wore.now {
        Some(now) => format!(
            "{} wears off: you are {} still",
            wore.off.def().buff,
            now.def().buff
        ),
        None => format!("{} wears off", wore.off.def().buff),
    }
}

impl World {
    /// Why `kind` of rest cannot be taken here and now, if it cannot: not
    /// in [Town], not twice on a floor (or in a layer, for the long one),
    /// and not with an enemy that has noticed the player anywhere on the
    /// floor or one in plain view within [`WARY`] tiles.
    pub fn rest_refused(&self, kind: Kind) -> Option<&'static str> {
        if self.combat.fighter.is_dead() {
            return Some("You are dead");
        }
        if self.town.is_some() {
            return Some(IN_TOWN);
        }
        if !self.character.rests.available(kind, self.run.depth) {
            return Some(match kind {
                Kind::Short => SHORT_TAKEN,
                Kind::Long => LONG_TAKEN,
            });
        }
        if self.disturbed() {
            return Some(NOT_SAFE);
        }
        None
    }

    /// Whether anything on the floor would not let the player rest: an
    /// enemy up and after them, or one that has not noticed them in plain
    /// view within [`WARY`] tiles. One gone back to where it waits has
    /// them in mind no longer.
    fn disturbed(&self) -> bool {
        let me = self.player.pos;
        self.combat.enemies.iter().any(|e| {
            if !e.is_alive() {
                return false;
            }
            match e.mind {
                Mind::Idle | Mind::Returning { .. } => {
                    e.pos.distance(me) <= WARY && combat::line_of_sight(&self.floor, me, e.pos)
                }
                _ => true,
            }
        })
    }

    /// What the HUD shows of resting right now.
    pub fn rest_view(&self) -> RestView {
        let rests = &self.character.rests;
        let here = self.town.is_none();
        RestView {
            buff: rests.buff(),
            ready: Kind::ALL.map(|kind| here && rests.available(kind, self.run.depth)),
            hold: self
                .rest_hold
                .map(|(kind, t)| (kind, (t / HOLD_TIME).clamp(0.0, 1.0))),
            resting: match self.phase {
                Phase::Resting { t, kind } => Some((kind, (t / kind.def().takes).clamp(0.0, 1.0))),
                _ => None,
            },
        }
    }

    /// The rest keys in normal play: one held for [`HOLD_TIME`] starts its
    /// rest. A press that can lead to nothing says why at once, and the
    /// key must be let go and pressed again to try again.
    pub(crate) fn tick_rest_keys(&mut self, input: &InputState, dt: f32) {
        let Some(kind) = Kind::ALL
            .into_iter()
            .find(|kind| input.is_held(kind.def().key))
        else {
            self.rest_hold = None;
            return;
        };
        match self.rest_hold {
            Some((held, t)) if held == kind => {
                let t = t + dt;
                if t < HOLD_TIME {
                    self.rest_hold = Some((kind, t));
                } else {
                    self.rest_hold = None;
                    self.begin_rest(kind);
                }
            }
            _ => {
                self.rest_hold = None;
                if !input.was_pressed(kind.def().key) {
                    return;
                }
                match self.rest_refused(kind) {
                    Some(why) => self.refuse_rest(why),
                    None => self.rest_hold = Some((kind, 0.0)),
                }
            }
        }
    }

    /// Tells the player why there is no resting.
    fn refuse_rest(&mut self, why: &'static str) {
        self.notify(why);
        let me = Listener::of(&self.player);
        self.sfx
            .play(sound::Cue::new(sound::SoundId::Deny), me, false);
    }

    /// Sits the player down to a rest of `kind`, if nothing forbids it
    /// (see [`World::rest_refused`]): the dungeon stands still until they
    /// are up again. False, and they are told why, if it is refused.
    pub fn begin_rest(&mut self, kind: Kind) -> bool {
        if self.phase != Phase::Playing {
            return false;
        }
        if let Some(why) = self.rest_refused(kind) {
            self.refuse_rest(why);
            return false;
        }
        self.phase = Phase::Resting { t: 0.0, kind };
        self.map_open = false;
        self.hold_still();
        if let Some(cue) = sound::rest_cue(kind) {
            self.sfx.play(cue, Listener::of(&self.player), false);
        }
        true
    }

    /// One tick of a rest under way, `t` seconds in: nothing in the
    /// dungeon moves. Half way through, with the eyes shut, the rest does
    /// its work ([`World::take_rest`]); at the end the player is up and
    /// told what they have, and the game is saved.
    pub(crate) fn tick_resting(&mut self, kind: Kind, t: f32, dt: f32) {
        self.hold_still();
        let takes = kind.def().takes;
        let next = t + dt;
        if t < takes / 2.0 && next >= takes / 2.0 {
            self.take_rest(kind);
        }
        if next < takes {
            self.phase = Phase::Resting { t: next, kind };
            return;
        }
        self.phase = Phase::Playing;
        self.notify(rested_notice(kind));
        if let Some(cue) = sound::rested_cue(kind) {
            self.sfx.play(cue, Listener::of(&self.player), false);
        }
        self.save_now();
    }

    /// What a rest of `kind` does, at once: it is used up on this floor
    /// (or in this layer), its buff starts, and with the attributes as the
    /// buff has them its share of maximum health and mana comes back, and
    /// all of stamina.
    pub(crate) fn take_rest(&mut self, kind: Kind) {
        let def = kind.def();
        self.character.rests.take(kind, self.run.depth);
        self.apply_gear();
        let fighter = &mut self.combat.fighter;
        fighter.health =
            (fighter.health + def.recovers * fighter.max_health).min(fighter.max_health);
        fighter.mana = (fighter.mana + def.recovers * fighter.max_mana).min(fighter.max_mana);
        fighter.stamina = fighter.max_stamina;
    }

    /// Runs the rests' buffs down by a tick of play. They stand still in
    /// [Town], during a rest and for the dead; when the one that counts
    /// wears off the character's numbers follow, and the player is told.
    pub(crate) fn tick_rest_clock(&mut self, dt: f32) {
        if self.town.is_some() || matches!(self.phase, Phase::Dead { .. } | Phase::Resting { .. }) {
            return;
        }
        let Some(wore) = self.character.rests.tick(dt) else {
            return;
        };
        self.apply_gear();
        self.notify(wore_notice(wore));
        if let Some(cue) = sound::rest_worn_off_cue(wore.off) {
            self.sfx.play(cue, Listener::of(&self.player), false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(value: i32) -> Attributes {
        Attributes([value; 6])
    }

    #[test]
    fn a_short_rest_is_once_a_floor_and_a_long_one_once_a_layer() {
        let mut rests = Rests::default();
        for depth in [1, 3, 5, 6, 12] {
            for kind in Kind::ALL {
                assert!(rests.available(kind, depth), "{kind:?} at {depth}");
            }
        }
        rests.take(Kind::Short, 2);
        assert!(!rests.available(Kind::Short, 2));
        // The next floor has its own, and the long rest is untouched.
        assert!(rests.available(Kind::Short, 3));
        assert!(rests.available(Kind::Long, 2));
        rests.take(Kind::Long, 2);
        for depth in 1..=5 {
            assert!(!rests.available(Kind::Long, depth), "floor {depth}");
        }
        // The layer below has its own.
        assert!(rests.available(Kind::Long, 6));
        rests.take(Kind::Long, 7);
        assert!(!rests.available(Kind::Long, 10));
        assert!(rests.available(Kind::Long, 11));
        // Depth 0 is the first floor, as for a run.
        let mut first = Rests::default();
        first.take(Kind::Short, 0);
        assert!(!first.available(Kind::Short, 1));
    }

    #[test]
    fn layers_are_counted_as_the_run_counts_them() {
        for depth in 1..40 {
            let run = crate::run::Run::at_depth(1, depth);
            assert_eq!(layer_of(depth), run.layer());
        }
        assert_eq!(layer_of(0), 1);
    }

    #[test]
    fn each_rest_leaves_its_buff_for_its_time() {
        let mut rests = Rests::default();
        assert_eq!((rests.buff(), rests.percent()), (None, 0));
        rests.take(Kind::Short, 1);
        assert_eq!(rests.buff(), Some((Kind::Short, 300.0)));
        assert_eq!(rests.percent(), 10);
        assert_eq!(rests.tick(299.0), None);
        assert_eq!(rests.buff().map(|(kind, _)| kind), Some(Kind::Short));
        let wore = rests.tick(1.5);
        assert_eq!(
            wore,
            Some(Wore {
                off: Kind::Short,
                now: None
            })
        );
        assert_eq!((rests.buff(), rests.percent()), (None, 0));
        // Nothing more to wear off.
        assert_eq!(rests.tick(10.0), None);

        rests.take(Kind::Long, 1);
        assert_eq!(rests.buff(), Some((Kind::Long, 600.0)));
        assert_eq!(rests.percent(), 20);
        assert_eq!(rests.tick(599.0), None);
        assert!(rests.tick(2.0).is_some());
    }

    #[test]
    fn the_stronger_buff_counts_and_the_weaker_runs_on_under_it() {
        let mut rests = Rests::default();
        rests.take(Kind::Long, 1);
        assert_eq!(rests.tick(400.0), None);
        // A short rest on a later floor, with 200 s of Well Rested left.
        rests.take(Kind::Short, 2);
        assert_eq!(rests.percent(), 20);
        assert_eq!(rests.buff(), Some((Kind::Long, 200.0)));
        let wore = rests.tick(200.0);
        assert_eq!(
            wore,
            Some(Wore {
                off: Kind::Long,
                now: Some(Kind::Short)
            })
        );
        // Rested has been running all the while: 100 s of its 300 left.
        assert_eq!(rests.buff(), Some((Kind::Short, 100.0)));
        assert_eq!(rests.percent(), 10);
        // A short rest that runs out under a long one is not news.
        let mut rests = Rests::default();
        rests.take(Kind::Short, 1);
        rests.take(Kind::Long, 1);
        assert_eq!(rests.tick(300.0), None);
        assert_eq!(rests.left(Kind::Short), 0.0);
        assert_eq!(rests.tick(299.0), None);
        assert_eq!(
            rests.tick(1.0),
            Some(Wore {
                off: Kind::Long,
                now: None
            })
        );
    }

    #[test]
    fn a_buff_raises_every_attribute_by_its_share() {
        let mut rests = Rests::default();
        assert_eq!(rests.boosted(all(10)), all(10));
        rests.take(Kind::Short, 1);
        assert_eq!(rests.boosted(all(10)), all(11));
        assert_eq!(rests.boosted(all(20)), all(22));
        // To the nearest point, a half counting up.
        assert_eq!(rests.boosted(all(14)), all(15));
        assert_eq!(rests.boosted(all(15)), all(17));
        assert_eq!(rests.boosted(all(5)), all(6));
        assert_eq!(rests.boosted(all(4)), all(4));
        rests.take(Kind::Long, 1);
        assert_eq!(rests.boosted(all(10)), all(12));
        assert_eq!(rests.boosted(all(15)), all(18));
        assert_eq!(rests.boosted(all(3)), all(4));
        // Each attribute by its own value.
        let mixed = Attributes([15, 14, 8, 9, 5, 6]);
        assert_eq!(rests.boosted(mixed), Attributes([18, 17, 10, 11, 6, 7]));
        // Nothing is lowered, and nothing overflows.
        assert_eq!(rests.boosted(all(0)), all(0));
        assert_eq!(rests.boosted(all(-12)), all(-12));
        assert_eq!(rests.boosted(all(i32::MAX)), all(i32::MAX));
        assert_eq!(rests.boosted(all(i32::MIN)), all(i32::MIN));
    }

    #[test]
    fn a_saved_buff_is_never_longer_than_its_rest_gives() {
        let rests = Rests::restored(3, 1, [1.0e9, f32::NAN]);
        assert_eq!(rests.left(Kind::Short), SHORT.lasts);
        assert_eq!(rests.left(Kind::Long), 0.0);
        assert_eq!((rests.short_on(), rests.long_in()), (3, 1));
        let rests = Rests::restored(0, 0, [-4.0, f32::INFINITY]);
        assert_eq!(rests, Rests::default());
        // What was kept comes back as it was.
        let mut kept = Rests::default();
        kept.take(Kind::Short, 7);
        kept.take(Kind::Long, 7);
        kept.tick(123.5);
        let back = Rests::restored(
            kept.short_on(),
            kept.long_in(),
            [kept.left(Kind::Short), kept.left(Kind::Long)],
        );
        assert_eq!(back, kept);
    }

    #[test]
    fn the_long_rest_is_the_better_of_the_two_in_every_way() {
        assert!(LONG.recovers > SHORT.recovers && LONG.recovers == 1.0);
        assert!(LONG.percent > SHORT.percent);
        assert!(LONG.lasts > SHORT.lasts);
        assert_ne!(LONG.key, SHORT.key);
        for kind in Kind::ALL {
            assert_eq!(Kind::ALL[kind.index()], kind);
        }
    }
}
