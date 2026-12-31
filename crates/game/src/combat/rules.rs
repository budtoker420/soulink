//! What a trained passive does in the fight (spec 4.6, docs/DESIGN.md).
//!
//! A passive's row ([`crate::training::PerkDef::rules`]) carries [`Rule`]s
//! beside its numbers. Most are data: when something happens
//! ([`When`], by which kind of blow [`By`], given what [`If`]), do something
//! ([`Does`]). What no such row can say is a [`Twist`], a named change that
//! the place it changes asks about ([`Fighter::has`]).
//!
//! The classes meet in the states the rules make and cash in, not in each
//! other: on the player Edge, Quickened and a Ward ([`Knack`]); on an enemy
//! Bleeding ([`crate::poison::Lasting::Bleed`]), Chilled
//! ([`Enemy::chilled`]) and all there was before.
//!
//! **Nothing a rule does sets off another.** Moments are told of only where
//! the player's own blow, guard or dodge is worked out ([`Fighter::moment`]
//! is never called from [`Fighter::act`]), and what reaches past the one
//! enemy at hand is put off as a [`Deed`] and lands through
//! [`Combat::strike_and_reap`], which tells of none. A shot a rule looses
//! lands as any other, but in silence ([`Shot::unbidden`]).

use super::*;
use crate::{poison::Lasting, relics::Relic, sigils::Sigil};

/// The most Edge adds to a blow, and seconds it keeps.
pub const EDGE_CAP: f32 = 0.6;
pub const EDGE_TIME: f32 = 4.0;
/// The most that being Quickened adds to attack and casting speed.
pub const QUICK_CAP: f32 = 0.3;
/// The most a Ward soaks, as a share of maximum health, and seconds it
/// keeps.
pub const WARD_CAP: f32 = 0.2;
pub const WARD_TIME: f32 = 6.0;
/// The share of its pace a Chilled enemy loses: an ordinary one, and a
/// sub-boss or a boss.
pub const CHILL: f32 = 0.3;
pub const CHILL_BOSS: f32 = 0.1;
/// A dose of Bleeding, a second, as a share of the weapon's damage a second.
pub const BLEED_DOSE: f32 = 0.03;
/// Seconds after the last hit before a row of hits is over.
pub const STREAK_WINDOW: f32 = 4.0;
/// Seconds in which the next blow finds its mark as if unaware
/// ([`Does::Opening`]).
pub const OPENING_TIME: f32 = 3.0;
/// How near an enemy has to be to count as near, in tiles: to
/// [`If::Alone`] and to a crowd's Bleeding, and to a brawl.
pub const NEAR: f32 = 5.0;
pub const PRESSED: f32 = 3.0;
/// The share of damage each enemy pressing the player is worth to a Brawler
/// ([`Twist::Brawler`]), and the most of it.
pub const BRAWL: f32 = 0.06;
pub const BRAWL_CAP: f32 = 0.24;
/// The most a block costs with [`Twist::Unbowed`], as a share of maximum
/// stamina.
pub const UNBOWED_COST: f32 = 1.0 / 3.0;

/// A moment in the fight that a rule may answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum When {
    /// A dodge began.
    Dodged,
    /// A blow passed through a dodge: once a dodge.
    Slipped,
    Blocked,
    Parried,
    /// A blow cost the player health, past the guard.
    Hurt,
    /// Such a blow took a tenth of their health or more.
    HardHit,
    /// The player's health fell below three tenths.
    Low,
    /// A blow would have killed the player. The first rule that answers
    /// with [`Does::Stand`] or [`Does::Scapegoat`] keeps them up.
    Brink,
    /// An enemy's own blow reached the player, on the guard or past it:
    /// that enemy is the foe.
    Struck,
    /// A blow of the player's reached this enemy, dead of it or not.
    Landed,
    /// It broke this enemy's footing.
    Broke,
    /// It killed this enemy.
    Slew,
    /// An attack reached anyone at all: once for a swing, a shot or a blast.
    Connected,
    /// Poison was the death of an enemy.
    Withered,
    /// A skill was begun.
    Used,
    /// One of the raised fell or ran out of time; it hit this enemy; it
    /// killed one.
    RaisedFell,
    RaisedHit,
    RaisedSlew,
}

/// Which of the player's blows a rule is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum By {
    Any,
    /// Any swing of a melee weapon or bare hands.
    Swing,
    Finisher,
    Heavy,
    /// An arrow, or a bolt, striking home, and not the edge of its blast.
    Arrow,
    Bolt,
    /// Anything of a staff's or a wand's: a bolt, its blast, a Nova.
    Magic,
    Skill(Skill),
}

/// What has to be so for a rule to count. Of an enemy it is as it stood
/// before the blow.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum If {
    Always,
    // The enemy.
    Staggered,
    Unaware,
    Bleeding,
    Chilled,
    Poisoned,
    /// Carrying all the poison it can, what this blow left counted.
    Steeped,
    Marked,
    /// At full health.
    Whole,
    /// Below this share of its health.
    Weak(f32),
    /// An elite, a sub-boss or a boss.
    Big,
    /// Struck from behind.
    Behind,
    // The player.
    /// Mana above this share.
    Mana(f32),
    /// Not hurt for this many seconds.
    Unhurt(f32),
    /// Just one enemy within [`NEAR`].
    Alone,
    /// This hit is the `n`th, or a multiple of it, in a row.
    Nth(u32),
    /// The Apprentice's own weapon in hand.
    Own,
    /// Iron Body is up.
    Iron,
    /// One of the raised stands.
    Attended,
}

/// What a rule does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Does {
    // For the player.
    /// The next blow to land deals this share more.
    Edge(f32),
    /// Attacks and casts this share faster, for this many seconds.
    Quicken(f32, f32),
    /// Soaks this share of maximum health.
    Ward(f32),
    /// Gives back this share of maximum health.
    Heal(f32),
    Stamina(f32),
    Mana(f32),
    /// Every skill waited for is ready this many seconds sooner.
    Hurry(f32),
    /// This skill is ready this many seconds sooner.
    Sooner(Skill, f32),
    /// This skill has at most this many seconds left to wait.
    Ready(Skill, f32),
    /// The next bolts, this many, cost no mana.
    Free(u8),
    /// The next blow finds whoever it strikes unaware.
    Opening,
    /// Every enemy near loses the player for this many seconds.
    Vanish(f32),
    /// This share of the blow goes into the next swing.
    Store(f32),
    /// Looses a shot of the weapon in hand at whoever struck.
    Loose,
    /// The answers to [`When::Brink`]: up at 1 health with a Ward of this
    /// share; and one of the raised falls in the player's place.
    Stand(f32),
    Scapegoat,
    /// A Master Stroke's echo ([`Combat::echo_master_stroke`]).
    Again,
    /// The same blow over again, through this many radians either side
    /// ([`crate::relics::Relic::Thirdfall`]).
    Fall(Blow, f32),
    // To the enemy at hand, if it lives.
    Bleed(u8),
    Poison(u8),
    Chill(f32),
    Mark(f32),
    Stagger,
    /// Driven back as by a Palm Strike, if not so far, and slammed by what
    /// it meets as hard as a finisher strikes.
    Hurl,
    // Round where it happened.
    /// A blast this wide, of this many seconds of the weapon's attacking.
    Burst(f32, f32),
    /// Wears at the footing of everyone this near, by this much.
    Shake(f32, f32),
    /// Staggers everyone this near, as a War Cry.
    Cow(f32),
    /// Poisons everyone this near, with this many doses.
    Spread(f32, u8),
}

/// One line of data: at a moment, by a kind of blow, if all is so, do
/// something; and then not again for a while.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reply {
    pub when: When,
    pub by: By,
    pub given: [If; 2],
    pub does: Does,
    /// Seconds before it answers again.
    pub every: f32,
}

/// One thing a trained passive does in the fight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Rule {
    On(Reply),
    /// Blows of a kind deal this share more, if all is so.
    More(By, [If; 2], f32),
    /// Blows of a kind kill outright, if all is so. Never a sub-boss or a
    /// boss.
    Slay(By, [If; 2]),
    Twist(Twist),
}

/// `when` it happens, `does`: the rest is added by the methods below.
pub const fn on(when: When, does: Does) -> Reply {
    Reply {
        when,
        by: By::Any,
        given: [If::Always; 2],
        does,
        every: 0.0,
    }
}

impl Reply {
    pub const fn by(mut self, by: By) -> Self {
        self.by = by;
        self
    }

    pub const fn given(mut self, given: If) -> Self {
        self.given = [given, self.given[0]];
        self
    }

    pub const fn every(mut self, seconds: f32) -> Self {
        self.every = seconds;
        self
    }
}

/// A change to one thing that no [`Reply`] can say. Each is asked about by
/// name where it does its work ([`Fighter::has`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Twist {
    /// The Barbarian's and the Monk's: no block costs more than
    /// [`UNBOWED_COST`].
    Unbowed,
    // The Barbarian's.
    BloodPrice,
    Avalanche,
    RedMist,
    // The Ranger's.
    CarryThrough,
    FullQuiver,
    ThroughAndThrough,
    Stillness,
    // The Mage's.
    GlassSkin,
    Echo,
    Overchannel,
    Afterimage,
    StillWaters,
    // The Monk's.
    ReturningTide,
    Rooted,
    FallingStones,
    EmptyVessel,
    // The Apprentice's.
    EchoingStroke,
    FlowState,
    // The Necromancer's.
    LastRites,
    Legion,
    Champion,
    BloodTithe,
    NoRest,
    SecondBurial,
    Procession,
    // The Swashbuckler's.
    SeaLegs,
    Brawler,
    BladeDance,
    // The Rogue's.
    SoftSoles,
    Festering,
    LongGoodbye,
    /// Whatever the relic worn does that its row cannot say.
    Relic(Relic),
}

/// A rule the character has, whose it is, and how long until it answers
/// again.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Trained {
    pub sigil: Sigil,
    pub rule: Rule,
    pub wait: f32,
}

/// Something a rule does past the one enemy at hand, put off until the
/// whole floor can be reached ([`Combat::do_deeds`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Deed {
    pub does: Does,
    /// Where: `None` is wherever the player then stands.
    pub at: Option<Vec2>,
    /// The way it goes, for one that goes a way.
    pub dir: Vec2,
    /// Seconds until it does.
    pub delay: f32,
}

/// Who is about, counted once a tick.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct About {
    /// Enemies after the player within [`NEAR`], and within [`PRESSED`].
    pub near: u32,
    pub pressed: u32,
    /// Bleeding enemies within [`NEAR`].
    pub bleeding: u32,
    /// The raised that stand.
    pub raised: u32,
}

/// What the rules keep on the player.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Knack {
    /// Every rule of every trained passive.
    pub rules: Vec<Trained>,
    /// Edge: the share the next blow to land adds, and seconds it keeps.
    pub edge: f32,
    pub edge_left: f32,
    /// Quickened: the share of speed added, and seconds left of it.
    pub quick: f32,
    pub quick_left: f32,
    /// Ward: health it still soaks, and seconds it keeps.
    pub ward: f32,
    pub ward_left: f32,
    /// Hits in a row, and seconds until the row is over.
    pub streak: u32,
    pub streak_left: f32,
    /// Seconds since the player was last hurt.
    pub unhurt: f32,
    /// Seconds in which the next blow finds its mark unaware.
    pub opening: f32,
    /// Bolts still free.
    pub free: u8,
    /// What a rule's dose of Bleeding, and of poison, is a share of (see
    /// [`crate::poison::dose`]).
    pub bleed: f32,
    pub toxin: f32,
    /// The skill whose blow is landing now, if it is one's.
    pub dealing: Option<Skill>,
    /// What is landing now a rule loosed, and it sets off no other
    /// ([`Shot::unbidden`]).
    pub hushed: bool,
    /// Seconds stood still since an arrow last went through everyone for
    /// it ([`Twist::Stillness`]).
    pub stood: f32,
    /// Bolts loosed, for the one in five that comes twice.
    pub casts: u32,
    /// Seconds Flow State has added to the Second Nature that is up.
    pub flowed: f32,
    pub about: About,
    pub deeds: Vec<Deed>,
}

impl Knack {
    /// Nothing of the fight is left at work; what is trained stays, and so
    /// does the wait of what has been used.
    pub fn settle(&mut self) {
        *self = Knack {
            rules: std::mem::take(&mut self.rules),
            bleed: self.bleed,
            toxin: self.toxin,
            ..Knack::default()
        };
    }
}

/// An enemy as it stood just before a blow of the player's.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Foe {
    pub staggered: bool,
    pub unaware: bool,
    pub bleeding: bool,
    pub chilled: bool,
    pub poisoned: bool,
    pub steeped: bool,
    pub marked: bool,
    /// The share of its health it has left.
    pub health: f32,
    pub big: bool,
    pub behind: bool,
}

impl Foe {
    /// `enemy`, about to be struck along the unit vector `dir`.
    pub fn of(enemy: &Enemy, dir: Vec2) -> Foe {
        let poison = enemy.ails.get(Lasting::Poison);
        Foe {
            staggered: enemy.is_staggered(),
            unaware: enemy.mind == Mind::Idle,
            bleeding: enemy.ails.get(Lasting::Bleed).is_some(),
            chilled: enemy.chilled > 0.0,
            poisoned: poison.is_some(),
            steeped: poison.is_some_and(|on| on.share > 0.99),
            marked: enemy.is_marked(),
            health: enemy.health / enemy.stats.max_health.max(1.0),
            big: enemy.elite || enemy.kind.is_boss_tier(),
            // Within sixty degrees of its back.
            behind: dir.dot(enemy.facing()) > 0.5,
        }
    }
}

impl If {
    /// Whether it is so. What asks about an enemy is never so without one.
    fn met(self, fighter: &Fighter, foe: Option<&Foe>) -> bool {
        let of = |ask: fn(&Foe) -> bool| foe.is_some_and(ask);
        let k = &fighter.knack;
        match self {
            If::Always => true,
            If::Staggered => of(|f| f.staggered),
            If::Unaware => of(|f| f.unaware) || foe.is_some() && k.opening > 0.0,
            If::Bleeding => of(|f| f.bleeding),
            If::Chilled => of(|f| f.chilled),
            If::Poisoned => of(|f| f.poisoned),
            If::Steeped => of(|f| f.steeped),
            If::Marked => of(|f| f.marked),
            If::Whole => of(|f| f.health >= 0.999),
            If::Weak(share) => foe.is_some_and(|f| f.health < share),
            If::Big => of(|f| f.big),
            If::Behind => of(|f| f.behind),
            If::Mana(share) => fighter.mana > share * fighter.max_mana,
            If::Unhurt(seconds) => k.unhurt >= seconds,
            If::Alone => k.about.near == 1,
            If::Nth(n) => (k.streak + 1).is_multiple_of(n.max(1)),
            If::Own => fighter.own,
            If::Iron => fighter.iron > 0.0,
            If::Attended => k.about.raised > 0,
        }
    }
}

impl By {
    /// Whether a blow of the player's that reached its mark as `how` is one
    /// of these.
    fn covers(self, how: Option<Hit>, fighter: &Fighter) -> bool {
        match self {
            By::Any => true,
            By::Swing => matches!(how, Some(Hit::Swing(_))),
            By::Finisher => matches!(how, Some(Hit::Swing(Stroke::Finisher))),
            By::Heavy => matches!(how, Some(Hit::Swing(Stroke::Heavy { .. }))),
            By::Arrow => how == Some(Hit::Shot) && fighter.weapon.attack == Attack::Ranged,
            By::Bolt => how == Some(Hit::Shot) && fighter.weapon.attack == Attack::Magic,
            By::Magic => {
                matches!(how, Some(Hit::Shot | Hit::Blast))
                    && fighter.weapon.attack == Attack::Magic
            }
            By::Skill(skill) => fighter.knack.dealing == Some(skill),
        }
    }
}

/// What a moment is about, for the rules that answer it.
#[derive(Debug)]
pub struct Told<'a> {
    /// Where it happened, if anywhere but at the player.
    pub at: Option<Vec2>,
    /// The enemy at hand, and how it stood before the blow.
    pub foe: Option<(&'a mut Enemy, Foe)>,
    /// How the player's blow reached it.
    pub how: Option<Hit>,
    /// The damage it was about.
    pub damage: f32,
    /// From the player, the way whoever struck them stands.
    pub from: Vec2,
}

impl Told<'_> {
    /// A moment that is the player's alone.
    pub const ALONE: Told<'static> = Told {
        at: None,
        foe: None,
        how: None,
        damage: 0.0,
        from: Vec2::ZERO,
    };
}

impl Fighter {
    /// Whether a trained passive has `twist` in it.
    pub fn has(&self, twist: Twist) -> bool {
        self.sigil_of(twist).is_some()
    }

    fn sigil_of(&self, twist: Twist) -> Option<Sigil> {
        let mut rules = self.knack.rules.iter();
        rules
            .find(|t| t.rule == Rule::Twist(twist))
            .map(|t| t.sigil)
    }

    /// Says that `twist` did its work, at `at` or by the player.
    pub fn tell(&self, twist: Twist, at: Option<Vec2>, events: &mut Vec<Event>) {
        if let Some(sigil) = self.sigil_of(twist) {
            events.push(Event::Perk { sigil, pos: at });
        }
    }

    /// Makes `rules` the ones the character has. One they had already keeps
    /// what is left of its wait.
    pub fn take_rules(&mut self, rules: impl Iterator<Item = (Sigil, Rule)>) {
        let had = std::mem::take(&mut self.knack.rules);
        self.knack.rules = rules
            .map(|(sigil, rule)| Trained {
                sigil,
                rule,
                wait: had
                    .iter()
                    .find(|t| t.sigil == sigil && t.rule == rule)
                    .map_or(0.0, |t| t.wait),
            })
            .collect();
    }

    /// The rules' clocks.
    pub(super) fn tick_knack(&mut self, dt: f32) {
        let k = &mut self.knack;
        for rule in &mut k.rules {
            rule.wait = (rule.wait - dt).max(0.0);
        }
        let run = |left: &mut f32, what: &mut f32| {
            *left = (*left - dt).max(0.0);
            if *left <= 0.0 {
                *what = 0.0;
            }
        };
        run(&mut k.edge_left, &mut k.edge);
        run(&mut k.quick_left, &mut k.quick);
        run(&mut k.ward_left, &mut k.ward);
        k.streak_left = (k.streak_left - dt).max(0.0);
        if k.streak_left <= 0.0 {
            k.streak = 0;
        }
        k.unhurt += dt;
        k.opening = (k.opening - dt).max(0.0);
    }

    /// The share of damage the rules add to a blow about to reach `foe` as
    /// `how`: Edge, every [`Rule::More`] that is so, a Brawler's for the
    /// press about them, the Red Mist's and Overchannel's. It adds with what
    /// the enchants give. None to a shot a rule loosed, which spends no Edge.
    pub(super) fn more(&self, foe: &Foe, how: Hit) -> f32 {
        if self.knack.hushed {
            return 0.0;
        }
        let mut share = self.knack.edge;
        for trained in &self.knack.rules {
            if let Rule::More(by, given, more) = trained.rule
                && by.covers(Some(how), self)
                && given.iter().all(|g| g.met(self, Some(foe)))
            {
                share += more;
            }
        }
        if self.has(Twist::Brawler) {
            share += (BRAWL * self.knack.about.pressed as f32).min(BRAWL_CAP);
        }
        share += self.mist() + self.overchannelled(how) + self.toll;
        share
    }

    /// Whether a blow about to reach `foe` as `how` is the death of it
    /// whatever it deals ([`Rule::Slay`]), and whose doing that is.
    pub(super) fn slays(&self, enemy: &Enemy, foe: &Foe, how: Hit) -> Option<Sigil> {
        if enemy.kind.is_boss_tier() || self.knack.hushed {
            return None;
        }
        let mut rules = self.knack.rules.iter();
        rules
            .find(|t| {
                matches!(t.rule, Rule::Slay(by, given)
                    if by.covers(Some(how), self)
                        && given.iter().all(|g| g.met(self, Some(foe))))
            })
            .map(|t| t.sigil)
    }

    /// `when` has come: every rule that answers it, and is not waiting, does
    /// what it does. Returns whether one of them keeps the player up, which
    /// only [`When::Brink`] asks.
    pub(crate) fn moment(
        &mut self,
        when: When,
        mut told: Told<'_>,
        events: &mut Vec<Event>,
    ) -> bool {
        if self.knack.hushed {
            return false;
        }
        for i in 0..self.knack.rules.len() {
            let Trained { sigil, rule, wait } = self.knack.rules[i];
            let Rule::On(reply) = rule else {
                continue;
            };
            let foe = told.foe.as_ref().map(|(_, foe)| foe);
            if reply.when != when
                || wait > 0.0
                || !reply.by.covers(told.how, self)
                || !reply.given.iter().all(|g| g.met(self, foe))
            {
                continue;
            }
            if self.act(reply.does, &mut told, events) {
                self.knack.rules[i].wait = reply.every;
                let at = told.foe.as_ref().map(|(e, _)| e.pos).or(told.at);
                events.push(Event::Perk { sigil, pos: at });
                if when == When::Brink {
                    return true;
                }
            }
        }
        false
    }

    /// Does `does`. Returns whether it came to anything: what gives to the
    /// full or harms the dead does not, and is neither told of nor waited
    /// for.
    fn act(&mut self, does: Does, told: &mut Told<'_>, events: &mut Vec<Event>) -> bool {
        let foe = told
            .foe
            .as_mut()
            .map(|(e, _)| &mut **e)
            .filter(|e| e.is_alive() && !e.is_beyond_harm());
        let at = foe.as_ref().map(|e| e.pos).or(told.at);
        match does {
            Does::Edge(share) => {
                self.sharpen(share);
                true
            }
            Does::Quicken(share, seconds) => {
                self.quicken(share, seconds);
                true
            }
            Does::Ward(share) => {
                self.ward(share);
                true
            }
            Does::Heal(share) => self.heal(share * self.max_health),
            Does::Stamina(points) => give(&mut self.stamina, points, self.max_stamina),
            Does::Mana(points) => give(&mut self.mana, points, self.max_mana),
            // Not while a skill that strengthens the player is up: it would
            // be ready again before it ran out. Nor as one is begun, when its
            // wait has started already.
            Does::Hurry(_)
                if self.iron > 0.0
                    || self.nature > 0.0
                    || matches!(self.acting, Some(Skill::IronBody | Skill::SecondNature)) =>
            {
                false
            }
            Does::Hurry(seconds) => {
                let mut any = false;
                for slot in 0..SLOTS {
                    any |= self.hasten(slot, seconds);
                }
                any
            }
            Does::Sooner(skill, seconds) => self
                .slot_of(skill)
                .is_some_and(|slot| self.hasten(slot, seconds)),
            Does::Ready(skill, left) => self.ready_in(skill, left),
            Does::Free(bolts) => {
                self.knack.free = bolts;
                true
            }
            Does::Opening => {
                self.knack.opening = OPENING_TIME;
                true
            }
            Does::Store(share) => {
                self.pent = (self.pent + told.damage * share).min(self.pent_most());
                self.pent_left = monk::PENT_TIME;
                true
            }
            Does::Stand(ward) => {
                self.health = 1.0;
                self.ward(ward);
                true
            }
            Does::Scapegoat => {
                self.health = 1.0;
                self.put_off(does, told, 0.0);
                true
            }
            Does::Loose if self.is_melee() => false,
            Does::Vanish(_) | Does::Loose | Does::Again | Does::Fall(..) => {
                self.put_off(does, told, 0.0);
                true
            }
            Does::Burst(..) | Does::Shake(..) | Does::Cow(_) | Does::Spread(..) => {
                told.at = at.or(told.foe.as_ref().map(|(e, _)| e.pos));
                self.put_off(does, told, 0.0);
                true
            }
            Does::Bleed(doses) => {
                foe.is_some_and(|e| self.lace(e, Lasting::Bleed, doses, 1.0, events))
            }
            Does::Poison(doses) => {
                foe.is_some_and(|e| self.lace(e, Lasting::Poison, doses, 1.0, events))
            }
            Does::Chill(seconds) => foe.is_some_and(|e| {
                let fresh = e.chilled <= 0.0;
                e.chilled = e.chilled.max(seconds);
                fresh
            }),
            Does::Mark(seconds) => foe.is_some_and(|e| {
                e.marked = e.marked.max(seconds);
                e.fresh_mark = true;
                events.push(Event::Marked {
                    kind: e.kind,
                    pos: e.pos,
                });
                true
            }),
            Does::Stagger => foe.is_some_and(|e| {
                let steady = !e.is_staggered();
                e.cowed(events);
                steady
            }),
            Does::Hurl => foe.is_some_and(|e| {
                if e.kind.is_boss_tier() || e.knock == Vec2::ZERO {
                    return false;
                }
                let dir = e.knock.normalize_or_zero();
                e.knock = dir * monk::HURL_DRIVE;
                e.knock_left = KNOCK_TIME;
                e.hurled = self.weapon.damage * Stroke::Finisher.damage() * monk::SLAM_DAMAGE;
                true
            }),
        }
    }

    /// Puts `does` off until the whole floor can be reached.
    fn put_off(&mut self, does: Does, told: &Told<'_>, delay: f32) {
        self.knack.deeds.push(Deed {
            does,
            at: told.at,
            dir: told.from,
            delay,
        });
    }

    /// Attacks and casts `share` faster for `seconds`: the better of what
    /// there was and this, not the two together.
    /// shortcut: a weaker one also keeps a stronger one going, worth 5% to a
    /// Mage; keep the two apart once a class has them further apart than that.
    pub(super) fn quicken(&mut self, share: f32, seconds: f32) {
        let k = &mut self.knack;
        k.quick = k.quick.max(share).min(QUICK_CAP);
        k.quick_left = k.quick_left.max(seconds);
    }

    /// An Edge of `share`, on top of what there is.
    pub(super) fn sharpen(&mut self, share: f32) {
        let k = &mut self.knack;
        k.edge = (k.edge + share).min(EDGE_CAP);
        k.edge_left = EDGE_TIME;
    }

    /// A Ward of `share` of maximum health, on top of what is up.
    pub(crate) fn ward(&mut self, share: f32) {
        let most = WARD_CAP * self.max_health;
        self.knack.ward = (self.knack.ward + share * self.max_health).min(most);
        self.knack.ward_left = WARD_TIME;
    }

    /// Gives back `health`, up to full. Whether there was any to give.
    pub(super) fn heal(&mut self, health: f32) -> bool {
        !self.is_dead() && give(&mut self.health, health * self.healing, self.max_health)
    }

    /// The slot `skill` is in, if it is trained.
    pub(super) fn slot_of(&self, skill: Skill) -> Option<usize> {
        self.skills.iter().position(|s| *s == Some(skill))
    }

    /// The skill in `slot` is ready `seconds` sooner. Whether it was waited
    /// for.
    pub(super) fn hasten(&mut self, slot: usize, seconds: f32) -> bool {
        if self.cooldowns[slot] <= 0.0 {
            return false;
        }
        self.cooldowns[slot] = (self.cooldowns[slot] - seconds).max(0.0);
        if self.cooldowns[slot] <= 0.0 {
            self.cooldown_lengths[slot] = 0.0;
        }
        true
    }

    /// `skill` has at most `left` seconds still to wait. Whether it had
    /// more.
    pub(super) fn ready_in(&mut self, skill: Skill, left: f32) -> bool {
        self.slot_of(skill).is_some_and(|slot| {
            let over = self.cooldowns[slot] - left;
            over > 0.0 && self.hasten(slot, over)
        })
    }

    /// Leaves `doses` of `what` on `enemy`, each `strength` times what a
    /// rule's dose is. Whether it took.
    pub(super) fn lace(
        &self,
        enemy: &mut Enemy,
        what: Lasting,
        doses: u8,
        strength: f32,
        events: &mut Vec<Event>,
    ) -> bool {
        let dose = match what {
            Lasting::Poison => crate::poison::DOSE * self.knack.toxin,
            Lasting::Bleed => BLEED_DOSE * self.knack.bleed,
        } * strength;
        if !enemy.is_alive() || enemy.is_beyond_harm() || dose <= 0.0 {
            return false;
        }
        for _ in 0..doses {
            self.dose(enemy, what, dose, events);
        }
        if what == Lasting::Poison {
            events.push(Event::Poisoned {
                kind: enemy.kind,
                pos: enemy.pos,
                share: enemy.ails.get(what).map_or(0.0, |on| on.share),
            });
        }
        true
    }

    /// A blow that has got past everything costs the player `damage`: first
    /// off a Ward, then off their health, and if that is the end of them
    /// whatever keeps them from it ([`When::Brink`], and last of all Second
    /// Grave) does. Returns what it took off their health.
    pub(super) fn suffer(&mut self, damage: f32, events: &mut Vec<Event>) -> f32 {
        let damage = damage * self.harm;
        let soaked = self.knack.ward.min(damage).max(0.0);
        self.knack.ward -= soaked;
        let damage = self.glass_skin(damage - soaked, events);
        if damage <= 0.0 {
            return 0.0;
        }
        let was = self.health;
        self.health -= damage;
        self.knack.unhurt = 0.0;
        let low = 0.3 * self.max_health;
        if self.health <= 0.0 && !self.moment(When::Brink, Told::ALONE, events) {
            self.rise_from_grave(events);
        }
        if was >= low && self.health < low && !self.is_dead() {
            self.moment(When::Low, Told::ALONE, events);
        }
        damage
    }

    /// An attack reached someone: one more in the row, and the edge it had
    /// is spent.
    pub(super) fn connected(&mut self, events: &mut Vec<Event>) {
        let k = &mut self.knack;
        k.streak = k.streak.wrapping_add(1);
        k.streak_left = STREAK_WINDOW;
        k.edge = 0.0;
        k.edge_left = 0.0;
        k.opening = 0.0;
        let About {
            pressed, bleeding, ..
        } = k.about;
        for (twist, about) in [(Twist::Brawler, pressed), (Twist::RedMist, bleeding)] {
            if about > 0 {
                self.tell(twist, None, events);
            }
        }
        self.moment(When::Connected, Told::ALONE, events);
    }

    /// The player has done something other than strike `enemy`, which stood
    /// as `foe` until then. If that threw it off its footing, it is broken
    /// as by a blow.
    pub(super) fn unfooted(&mut self, enemy: &mut Enemy, foe: Foe, events: &mut Vec<Event>) {
        if !foe.staggered && enemy.is_staggered() {
            let told = Told {
                foe: Some((enemy, foe)),
                ..Told::ALONE
            };
            self.moment(When::Broke, told, events);
        }
    }
}

/// Adds `points` to `what`, no further than `most`. Whether there was room.
fn give(what: &mut f32, points: f32, most: f32) -> bool {
    if *what >= most {
        return false;
    }
    *what = (*what + points).min(most);
    true
}

impl Enemy {
    /// The share of its own time that passes for it: less than all of it
    /// while it is Chilled and on its feet.
    pub(super) fn wakefulness(&self) -> f32 {
        if self.chilled <= 0.0 || self.is_staggered() {
            1.0
        } else if self.kind.is_boss_tier() {
            1.0 - CHILL_BOSS
        } else {
            1.0 - CHILL
        }
    }
}

impl Combat {
    /// Counts who is about ([`About`]), and runs down every chill.
    pub(super) fn look_about(&mut self, player_pos: Vec2, dt: f32) {
        let mut about = About::default();
        for e in self.enemies.iter_mut().filter(|e| e.is_alive()) {
            e.chilled = (e.chilled - dt).max(0.0);
            let far = e.pos.distance(player_pos) - e.stats.radius;
            if far > NEAR {
                continue;
            }
            about.bleeding += u32::from(e.ails.get(Lasting::Bleed).is_some());
            if e.is_after_the_player() {
                about.near += 1;
                about.pressed += u32::from(far <= PRESSED);
            }
        }
        about.raised = self
            .crew
            .allies
            .iter()
            .filter(|a| necromancer::bound(a))
            .count() as u32;
        self.fighter.knack.about = about;
    }

    /// One mark at a time: with one just put on by a rule, any other is
    /// gone. Of several put on by one blow the first alone stays.
    pub(super) fn settle_marks(&mut self) {
        if self.enemies.iter().any(|e| e.fresh_mark) {
            let mut kept = false;
            for e in &mut self.enemies {
                let fresh = std::mem::take(&mut e.fresh_mark);
                if e.is_alive() && !(fresh && !std::mem::replace(&mut kept, true)) {
                    e.marked = 0.0;
                }
            }
        }
    }

    /// Does everything the rules put off that is due.
    pub(super) fn do_deeds(
        &mut self,
        grid: &impl TileGrid,
        player_pos: Vec2,
        player_forward: Vec2,
        dt: f32,
        events: &mut Vec<Event>,
    ) {
        if self.fighter.knack.deeds.is_empty() {
            return;
        }
        let mut due = Vec::new();
        self.fighter.knack.deeds.retain_mut(|deed| {
            deed.delay -= dt;
            let now = deed.delay <= 0.0;
            if now {
                due.push(*deed);
            }
            !now
        });
        for deed in due {
            let at = deed.at.unwrap_or(player_pos);
            let near = |e: &Enemy, radius: f32| {
                e.is_alive()
                    && e.pos.distance(at) - e.stats.radius <= radius
                    && line_of_sight(grid, at, e.pos)
            };
            match deed.does {
                Does::Burst(radius, casting) => {
                    let damage = self.fighter.weapon_for(casting);
                    self.blast(grid, at, radius, damage, events);
                }
                Does::Shake(radius, impact) => {
                    for i in 0..self.enemies.len() {
                        if near(&self.enemies[i], radius) {
                            let blow = Blow {
                                damage: 0.0,
                                dir: (self.enemies[i].pos - at).normalize_or(Vec2::X),
                                knockback: 0.0,
                                impact,
                            };
                            self.strike_and_reap(grid, i, blow, events);
                        }
                    }
                }
                Does::Cow(radius) => {
                    for e in self.enemies.iter_mut().filter(|e| near(e, radius)) {
                        e.cowed(events);
                    }
                }
                Does::Spread(radius, doses) => {
                    let fighter = &self.fighter;
                    for e in self.enemies.iter_mut().filter(|e| near(e, radius)) {
                        fighter.lace(e, Lasting::Poison, doses, 1.0, events);
                    }
                }
                Does::Vanish(seconds) => {
                    for e in self.enemies.iter_mut() {
                        if e.is_after_the_player() && !e.kind.is_boss_tier() {
                            e.lose(seconds);
                        }
                    }
                }
                Does::Loose => {
                    let kind = match self.fighter.weapon.attack {
                        Attack::Ranged => ShotKind::Arrow,
                        Attack::Magic => ShotKind::Bolt,
                        Attack::Melee => continue,
                    };
                    let dir = deed.dir.try_normalize().unwrap_or(player_forward);
                    self.fire(grid, kind, player_pos, dir, events);
                    if let Some(shot) = self.shots.last_mut() {
                        shot.unbidden = true;
                    }
                }
                Does::Again => self.echo_master_stroke(grid, player_pos, player_forward, events),
                Does::Fall(blow, arc) => {
                    let twist = Twist::Relic(Relic::Thirdfall);
                    self.fighter.tell(twist, None, events);
                    self.strike_all_before(grid, player_pos, deed.dir, arc, blow, events);
                }
                Does::Scapegoat => self.crew.make_way(events),
                _ => {}
            }
        }
    }

    /// A blast of the player's at `at`, set off by a rule: every enemy
    /// within `radius` of it and in its plain sight takes `damage` and is
    /// driven off as by an Unbind. No enchant has a hand in it, and no rule
    /// answers it; what it kills the player has killed.
    pub(super) fn blast(
        &mut self,
        grid: &impl TileGrid,
        at: Vec2,
        radius: f32,
        damage: f32,
        events: &mut Vec<Event>,
    ) {
        for i in 0..self.enemies.len() {
            let e = &self.enemies[i];
            if !e.is_alive()
                || e.pos.distance(at) - e.stats.radius > radius
                || !line_of_sight(grid, at, e.pos)
            {
                continue;
            }
            let blow = Blow {
                damage,
                dir: (e.pos - at).normalize_or(Vec2::NEG_Y),
                knockback: necromancer::UNBIND_KNOCKBACK,
                impact: necromancer::UNBIND_IMPACT,
            };
            self.strike_and_reap(grid, i, blow, events);
        }
        events.push(Event::Blast { pos: at, radius });
    }
}

impl Fighter {
    /// What `seconds` of attacking with the weapon in hand would deal.
    pub(super) fn weapon_for(&self, seconds: f32) -> f32 {
        let attack = (self.weapon.windup + self.weapon.recover).max(0.05);
        self.weapon.damage / attack * seconds
    }
}

#[cfg(test)]
pub(crate) mod tests;
